# Phase 0-1 Verification

## Environment

- `rustc --version` must report Rust 1.87.0 or newer.
- Active toolchain must be `stable-x86_64-pc-windows-msvc`.
- `cargo fmt`, `cargo clippy`, and `cargo test` must run from `D:\Mineradio-plus\Mineradio-rust`.
- Any Cargo registry mirror must live in the user's Cargo home config, not `Mineradio-rust\.cargo\config.toml`.

## Required Commands

```powershell
cd D:\Mineradio-plus\Mineradio-rust
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p baseline-freeze -- --source-root D:\Mineradio-plus --baseline-dir D:\Mineradio-plus\Mineradio-rust\assets\visual-baselines
cargo run -p mineradio-app
```

## Verification Evidence

- `cargo run -p mineradio-app` is verified through a controlled background run, with stdout captured in `docs\superpowers\sdd\artifacts\task-8-cargo-run.20260626-191019.stdout.log`.
- That log shows Cargo finishing the dev build, launching `target\debug\mineradio-app.exe`, and the app logging `created native window WindowId(3147332)`.

## Expected Result

- Workspace compiles.
- Tests pass.
- Baseline tool writes `assets\visual-baselines\manifest.json`.
- Baseline manifest reports missing captures until screenshots are added.
- Native app opens a `Mineradio Rust Native` window.
- App renders a dark `wgpu` clear frame and survives resize.

## Non-Goals

- No audio playback in Phase 0-1.
- No provider integration in Phase 0-1.
- No Electron removal in Phase 0-1.
- No visual parity claim in Phase 0-1 beyond the initial dark clear frame.
