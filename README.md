# SigmaOS-webapp-manager

Turn websites into desktop webapps

- **Category:** Utilities
- **Engine:** webapp_manager
- **Language:** Rust

## Build & Test

```sh
cargo build
cargo test
```

Part of the SigmaOS multi-repository component ecosystem.

## Commands

`sigmaos-webapp` — Web app (PWA) launcher registry.

- `add/remove/list/get/launch`
- `path` — print state file location

State persists as JSON under `$XDG_STATE_HOME/sigmaos/`.

## See Also

- [SigmaOS-system](https://github.com/AaryanSinghChauhan09/SigmaOS-system) — Base system orchestration, process supervision, and resource management
