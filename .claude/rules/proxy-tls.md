---
paths:
  - "src/client.rs"
  - "src/config.rs"
  - "src/amb.rs"
  - "tests/proxy_tls.rs"
  - "tests/env_var_isolation.rs"
---

# Proxy and TLS

For proxy and CA settings: CLI flag > env var > profile config file. `insecure` is an exception: flag, environment, and profile values are ORed, so remove every enabled setting to restore verification.

| CLI flag | Env var | config.toml field | Description |
|---|---|---|---|
| `--proxy <URL>` | `SN_PROXY` | `proxy` | HTTP/HTTPS/SOCKS5 proxy URL |
| `--no-proxy` | — | — | Bypass proxy for this invocation |
| — | `SN_NO_PROXY` | `no_proxy` | Comma-separated hosts to bypass |
| `--insecure` | `SN_INSECURE=1` | `insecure` | Disable TLS cert verification (off by default) |
| — | `SN_NO_POST_QUANTUM=1` | `no_post_quantum` | Offer only classical TLS key exchange (off by default) |
| `--ca-cert <PATH>` | `SN_CA_CERT` | `ca_cert` | Custom CA cert for ServiceNow |
| `--proxy-ca-cert <PATH>` | `SN_PROXY_CA_CERT` | `proxy_ca_cert` | Custom CA cert for the proxy |

Proxy auth is stored per-profile in `credentials.toml` (`proxy_username`, `proxy_password`).

## Crypto provider and post-quantum key exchange

HTTP (reqwest) and the AMB websocket both run on rustls with the **aws-lc-rs** provider (`src/tls.rs`). reqwest is built `-no-provider` and panics without a process default, so `ClientBuilder::build` calls `tls::install` first; the websocket takes `tls::provider` directly. `jwt.rs` and `oauth.rs` use the same aws-lc-rs for signing, the PKCE digest and random bytes, so `ring` is no longer built (it survives in `Cargo.lock` only as rustls-webpki's unactivated optional dependency).

The hybrid `X25519MLKEM768` group is offered first. `no_post_quantum` (env or profile, ORed like `insecure`; no flag, like `no_proxy`) removes every ML-KEM group. It exists because the hybrid key share makes the ClientHello about a kilobyte larger, which some TLS-inspecting proxies are known to mishandle — not measured here against any proxy.

Measured 2026-12-08:

- `dev477311.service-now.com` negotiates `X25519MLKEM768` over TLS 1.3 (OpenSSL 4.1 `s_client` offering only that group).
- Against a local `openssl s_server -groups X25519MLKEM768`, the default build completes the handshake, and `SN_NO_POST_QUANTUM=1` or `no_post_quantum = true` fails it with the server logging "no suitable key share".
- Against `s_server -groups X25519`, both settings complete the handshake, so the classical fallback works.

**Windows ARM64 needs `clang-cl`** to build aws-lc-sys (its build script refuses otherwise). `release-targets.yml` builds all six release targets on any PR that touches the manifest or lockfile, because PR CI's test matrix covers only three of them.

