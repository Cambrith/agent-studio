# Changelog

All notable changes to **AgentStudio** are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-13

### Added
- **`agent-core`**: Cross-platform deterministic AI coding agent detector (`sysinfo`, bundled SQLite via `rusqlite`, JSONL tailing, `fs4` locks) with zero CPU guesswork and OS thread filtering.
- **Adapters**: Official support for **Claude** (Code + Desktop), **Antigravity**, **Codex** (CLI + App + Extension), **Cursor** (Official App + Agent CLI), and **GitHub Copilot** (Desktop + CLI, monochrome aviator palette matched to the official logo), with deterministic turn tracking and 5 reserved desk slots (`0: Claude`, `1: Antigravity`, `2: Codex`, `3: Cursor`, `4: Copilot`), plus optional custom `config.toml` rules.
- **`agent-studio`**: Pure-Rust `176x68` pixel-art studio engine with integer scaling, time-of-day window lighting, Y-sorted 4-layer depth, contact shadows, dual-lane anti-overlap navigation, exclusive spot locks, directional facing, and distinct per-agent sprite animations, locomotion styles (`Trot`, `ZeroG`, `Float`, `Dash`, `Bounce`), signature idle props/effects, and weighted non-repeating routines.
- **`agent-app`**: Native cross-platform widget built with `iced 0.14`, featuring `Live`, `History`, and `Settings` tabs, live English (`EN`) and Brazilian Portuguese (`PT-BR`) switching, plus `--snapshot-demo`, `--export-gif-frames`, and `--export-idle-gif-frames` generators powering `scripts/generate_media.py` (screenshots, GIFs, showcase cards, and HD MP4 demo).
- **`agent-core-cli`**: Machine-readable JSON telemetry mode for custom bars (`Waybar`, `tmux`, status scripts).
- **Packaging & CI/CD**: Apache-2.0 license, cross-platform GitHub Actions (`ubuntu-latest`, `macos-latest`, `windows-latest`), release bundling (`cargo-packager`), and distribution recipes for Arch Linux, Gentoo, FreeBSD, and Homebrew.
