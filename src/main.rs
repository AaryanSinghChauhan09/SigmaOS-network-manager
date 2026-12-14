//! sigma-net — SigmaOS network manager CLI
#![forbid(unsafe_code)]
//! Declarative interface/route management backed by `sigmaos_network_manager`.
//! State persists as JSON under `$XDG_STATE_HOME/sigmaos/` (default
//! `~/.local/state/sigmaos/network-manager.json`).

use serde::{Deserialize, Serialize};
use sigmaos_network_manager::{LinkState, NetInterface, NetworkManager, Route};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;
use tracing_subscriber::EnvFilter;

#[derive(Serialize, Deserialize, Default)]
struct State {
    interfaces: Vec<NetInterface>,
    routes: Vec<Route>,
}

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/network-manager.json")
}

fn load() -> NetworkManager {
    let mut nm = NetworkManager::new();
    let path = state_path();
    if let Ok(text) = fs::read_to_string(&path) {
        if let Ok(state) = serde_json::from_str::<State>(&text) {
            for iface in state.interfaces {
                let _ = nm.add_interface(iface);
            }
            for route in state.routes {
                let _ = nm.add_route(route);
            }
        }
    }
    nm
}

fn save(nm: &NetworkManager) -> Result<(), String> {
    let state = State {
        interfaces: nm.interfaces(),
        routes: nm.routes().to_vec(),
    };
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(&state).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn usage() -> ! {
    eprintln!("usage: sigma-net <command> [args]");
    eprintln!("commands:");
    eprintln!("  list                          list interfaces and routes");
    eprintln!("  add <name> <addr/prefix> <mtu>  add interface (state=down)");
    eprintln!("  up|down <name>                set link state");
    eprintln!("  route-add <dest/prefix> <gw> <iface> <metric>   add route");
    eprintln!("  route-remove <dest/prefix>    remove route");
    eprintln!("  status                        show counts and state path");
    exit(2);
}

fn main() {
    // Initialize tracing with SIGMAOS_LOG env var (defaults to "info")
    let env_filter = EnvFilter::try_from_default_env()
        .or_else(|_| EnvFilter::try_new(env::var("SIGMAOS_LOG").as_deref().unwrap_or("info")))
        .unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::fmt().with_env_filter(env_filter).init();

    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut nm = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "list" => {
                let ifaces = nm.interfaces();
                if ifaces.is_empty() {
                    println!("no interfaces configured");
                } else {
                    for i in &ifaces {
                        println!(
                            "{}  {}  mtu={}  state={:?}",
                            i.name, i.address, i.mtu, i.state
                        );
                    }
                }
                let routes = nm.routes();
                if !routes.is_empty() {
                    println!("routes:");
                    for r in routes {
                        println!(
                            "  {} via {} dev {} metric {}",
                            r.destination, r.gateway, r.interface, r.metric
                        );
                    }
                }
            }
            "add" => {
                if args.len() != 4 {
                    return Err("usage: sigma-net add <name> <addr/prefix> <mtu>".into());
                }
                let mtu: u16 = args[3].parse().map_err(|_| "invalid mtu".to_string())?;
                nm.add_interface(NetInterface {
                    name: args[1].clone(),
                    address: args[2].clone(),
                    state: LinkState::Down,
                    mtu,
                })
                .map_err(|e| e.to_string())?;
                save(&nm)?;
                tracing::info!("added interface {}", args[1]);
                println!("added interface {}", args[1]);
            }
            "up" | "down" => {
                if args.len() != 2 {
                    return Err(format!("usage: sigma-net {} <name>", args[0]));
                }
                let state = if args[0] == "up" {
                    LinkState::Up
                } else {
                    LinkState::Down
                };
                let label = format!("{:?}", state);
                nm.set_link_state(&args[1], state)
                    .map_err(|e| e.to_string())?;
                save(&nm)?;
                tracing::info!(interface = %args[1], state = %label, "link state changed");
                println!("{} -> {}", args[1], label);
            }
            "route-add" => {
                if args.len() != 5 {
                    return Err(
                        "usage: sigma-net route-add <dest/prefix> <gw> <iface> <metric>".into(),
                    );
                }
                let metric: u32 = args[4].parse().map_err(|_| "invalid metric".to_string())?;
                nm.add_route(Route {
                    destination: args[1].clone(),
                    gateway: args[2].clone(),
                    interface: args[3].clone(),
                    metric,
                })
                .map_err(|e| e.to_string())?;
                save(&nm)?;
                tracing::info!(destination = %args[1], gateway = %args[2], interface = %args[3], metric = %metric, "route added");
                println!(
                    "route {} via {} dev {} metric {}",
                    args[1], args[2], args[3], metric
                );
            }
            "route-remove" => {
                if args.len() != 2 {
                    return Err("usage: sigma-net route-remove <dest/prefix>".into());
                }
                nm.remove_route(&args[1]).map_err(|e| e.to_string())?;
                save(&nm)?;
                tracing::info!(destination = %args[1], "route removed");
                println!("removed route {}", args[1]);
            }
            "status" => {
                println!("interfaces: {}", nm.interface_count());
                println!("routes: {}", nm.route_count());
                println!("state: {}", state_path().display());
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigma-net: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
