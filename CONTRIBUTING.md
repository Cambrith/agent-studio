# Contributing to Agent Studio

Thank you for your interest in contributing! This repository is intentionally modular so adding a new AI agent detector or pixel-art mascot takes only a few small changes.

## Workspace Layout

- `crates/agent-core`: Cross-platform deterministic agent detection (`sysinfo`, SQLite, JSONL tailing, `fs4` locks). Zero UI dependencies.
- `crates/agent-studio`: Pure-Rust 2D pixel-art office engine (`176x68` native resolution, 4 depth layers, dual-lane anti-overlap navigation, directional sprites).
- `crates/agent-app`: Native cross-platform desktop widget built with `iced 0.14` (supports English and Brazilian Portuguese).

## Adding a New Agent Adapter

1. Add a detector module under `crates/agent-core/src/adapters/` (or add an entry to `GENERIC_SPECS` in `generic.rs` for standard CLI tools).
2. Follow the **zero-false-positive rule**:
   - Never infer active work from CPU spikes of background daemons or Electron apps.
   - Use structured turn state (`task_started` / `task_complete`, active locks, JSONL event markers).
   - When `Idle`, return a clean ready state — **never** display a past conversation title as the active task.
3. Add a unit test in `crates/agent-core/tests/detector_tests.rs` with fixture files.

## Adding or Refining a Pixel-Art Mascot

1. Add your `16x16` base grid and palette in `crates/agent-studio/src/sprites.rs`.
2. Specify `native_facing` (`FaceDir::Front` for symmetrical mascots, `FaceDir::Left` or `FaceDir::Right` for asymmetrical sprites so they never walk backwards).
3. Run `cargo test --workspace` and `cargo run -p agent-app -- --snapshot-demo /tmp/shots` to visually verify your mascot at desks and interaction spots.

## Code Quality Checks

Before opening a pull request:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
