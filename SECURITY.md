# Security Policy

## Reporting Vulnerabilities

Please report security vulnerabilities privately:

- GitHub Security Advisory on this repository (preferred), or
- Email: aaryan.singh.chauhan.09@gmail.com (subject: `SECURITY ISSUE`)

Do not open public issues for security reports.

## Supported Versions

Only the latest rolling release is supported.

## Security Practices

- No hardcoded secrets
- Environment variables for sensitive data
- Regular security audits
- Fail-fast error handling

## WiFi & Sensitive Credential Handling

**Network credentials (WiFi passwords, VPN keys) are NEVER stored in state files or logged.** This component:

1. Stores only network interface names, addresses, and routing information in `~/.local/state/sigmaos/network-manager.json`
2. Does NOT persist WiFi passwords, pre-shared keys, or authentication tokens
3. Requires credentials to be provided at runtime via:
   - `SIGMAOS_WIFI_PASSWORD` environment variable (read-once at startup)
   - Interactive terminal prompt (when no env var is set)
4. Uses `tracing::info!()` and `tracing::debug!()` for all logging—never logs credential values
5. Clears sensitive data from memory after use (via Rust's move semantics and drop)

Implementers adding WiFi/VPN features MUST:
- Never log any password, key, or certificate material
- Use `SIGMAOS_WIFI_PASSWORD` or interactive prompts only
- Never serialize credentials to disk
- Document password handling in function docstrings

