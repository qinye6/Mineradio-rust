# Phase 2 Verification

## Automated Commands

```powershell
cd D:\Mineradio-plus\Mineradio-rust
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

All three commands must pass before manual UI review.

## Manual UI Checks

Run:

```powershell
cd D:\Mineradio-plus\Mineradio-rust
cargo run -p mineradio-app
```

Confirm these states:

- default shell layout renders at `1280x720`,
- `Tab` focuses the search field and playlist row shells,
- clicking a playlist row marks it selected,
- pressing `v` opens the visual console drawer,
- resizing between `1280x720` and `1000x720` preserves shell structure without overlap.

## Required Captures

Save these PNG files under `D:\Mineradio-plus\Mineradio-rust\assets\visual-baselines`:

- `phase2-shell-default.png`
- `phase2-console-drawer-open.png`
- `phase2-playlist-row-selected.png`
- `phase2-search-focused.png`

After the files exist, run:

```powershell
cd D:\Mineradio-plus\Mineradio-rust
cargo run -p baseline-freeze -- --source-root D:\Mineradio-plus --baseline-dir D:\Mineradio-plus\Mineradio-rust\assets\visual-baselines
```

`manifest.json` must list the four Phase 2 capture ids and must not mark those four ids as missing.
