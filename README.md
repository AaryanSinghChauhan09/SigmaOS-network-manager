# SigmaOS-network-manager

Kernel-network state manager for SigmaOS — tracks interfaces, routes,
and link state in a SigmaOS-side registry (pure state model; no
netlink/syscall I/O in the library).

- **Category:** System
- **Language:** Rust
- **Provides:** `sigma-net`

## CLI

```
sigma-net list                                   # interfaces + routes
sigma-net add <name> <addr/prefix> <mtu>         # add interface (down)
sigma-net up|down <name>                         # set link state
sigma-net route-add <dest/prefix> <gw> <iface> <metric>
sigma-net route-remove <dest/prefix>
sigma-net status                                 # counts + state path
```

State persists via `status`-reported state path. Logging honours
`SIGMAOS_LOG` (default `info`).

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Part of the SigmaOS multi-repository component ecosystem.

## See Also

- [SigmaOS-network](https://github.com/AaryanSinghChauhan09/SigmaOS-network) — NetworkManager model
- [SigmaOS-netplan](https://github.com/AaryanSinghChauhan09/SigmaOS-netplan) — netplan config rendering
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
