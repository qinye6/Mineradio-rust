# Mineradio Rust Native

Rust-native rewrite of Mineradio.

This directory is the only location for new Rust rewrite code. The parent Electron project is read-only reference material during the rewrite.

## First Commands

```powershell
cd D:\Mineradio-plus\Mineradio-rust
cargo test --workspace
cargo run -p mineradio-app
```

If this machine needs a Cargo mirror, configure it in the user-level Cargo config such as `C:\Users\22535\.cargo\config.toml`. Do not commit registry mirror settings under this project.

## Architecture

- `mineradio-core`: shared baseline schemas, scene contracts, and timing/UI primitives.
- `mineradio-ui`: retained UI state, layout, hit testing, and scene snapshot generation.
- `mineradio-renderer`: renderer primitives and GPU-facing types.
- `mineradio-app`: native window/event-loop executable.
- `baseline-freeze`: visual baseline validation tool.
