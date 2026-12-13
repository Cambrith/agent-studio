# Changelog

All notable changes to **AgentStudio** are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed
- **Supported platforms:** AgentStudio is now officially supported on Windows 11 and Windows 10. CI and the release workflow run on Windows only, and the Linux, macOS, Homebrew, Arch, Gentoo and FreeBSD packaging files were removed. Official Linux support is planned for a future release; macOS support is under evaluation.

### Added
- **Minimal widget layout:** no title; one slim row with the Studio and History tabs, the status, a gear icon for Settings and `×`. The studio fills the width at a whole-pixel scale and working agents show one line each, so they fit without scrolling. Language is chosen in **Settings > Language** (Auto, English, Português (BR)).
- **Windows desktop widget mode** (new default on Windows): borderless window that stays behind other windows and survives `Win+D` / Show desktop, has no taskbar button, is moved by holding and dragging it anywhere outside its buttons and resized from a corner grip, and closes with a `×` button. Position and size are saved in `config.toml` (`[window_geometry]`) and checked against the connected monitors on start.
- **Settings > Window**: `On desktop`, `Normal` or `Always on top` (`window_layer` in `config.toml`; the v0.1.0 `always_on_top = true` setting is migrated to `Always on top`).
- **Start with Windows** toggle (on by default), stored as an `HKCU\...\Run` entry. The NSIS uninstaller removes it and offers to delete `%APPDATA%\agent-studio`.
- Single instance: opening AgentStudio again shows the running copy instead of starting a second one.

### Fixed
- **Windows:** the widget could disappear behind the desktop (it was sent to the very bottom of the window order, which on Windows 11 is below the desktop window). It now sits directly above the desktop icons window and checks its place every two seconds.
- **Studio:** Claude no longer shows a white patch over his body while he sits at his desk.
- **Windows:** no console window opens next to the app anymore (GUI subsystem); CLI flags such as `--help` still print to the terminal that launched them.
- **Windows:** the executable, taskbar and Alt+Tab now show the AgentStudio icon and version information.
- **Windows:** language `Auto` follows the Windows display language (`pt-*` shows PT-BR) when `LANG` / `LC_*` are not set.
- **Windows:** the Cursor launcher no longer fails with `os error 193` (it ran the extensionless shell script); launchers resolve only `.exe` / `.cmd` / `.bat` and also look in the default per-user install folders of Claude, Antigravity and Cursor. Launched apps no longer inherit a console.

## [0.1.0] - 2026-12-13

### Added
- **Minimal widget layout:** no title; one slim row with the Studio and History tabs, the status, a gear icon for Settings and `×`. The studio fills the width at a whole-pixel scale and working agents show one line each, so they fit without scrolling. Language is chosen in **Settings > Language** (Auto, English, Português (BR)).
- **`agent-core`**: Cross-platform deterministic AI coding agent detector (`sysinfo`, bundled SQLite via `rusqlite`, JSONL tailing, `fs4` locks) with zero CPU guesswork and OS thread filtering.
- **Adapters**: Official support for **Claude** (Code + Desktop), **Antigravity**, **Codex** (CLI + App + Extension), **Cursor** (Official App + Agent CLI with clean two-eyed pixel mascot), and **GitHub Copilot** (Desktop + CLI, monochrome aviator palette matched to the official logo), with deterministic turn tracking and 5 reserved desk slots (`0: Claude`, `1: Antigravity`, `2: Codex`, `3: Cursor`, `4: Copilot`), plus optional custom `config.toml` rules.
- **`agent-studio`**: Pure-Rust `176x68` pixel-art studio engine with integer scaling, time-of-day window lighting, Y-sorted 4-layer depth, contact shadows, dual-lane anti-overlap navigation, exclusive station and rug locks, directional facing, and calm non-repeating idle choreography.
- **`agent-app`**: Native cross-platform widget built with `iced 0.14`, featuring `Live`, `History`, and `Settings` tabs, live English (`EN`) and Brazilian Portuguese (`PT-BR`) switching, plus `--snapshot-demo`, `--export-gif-frames`, and `--export-idle-gif-frames` exporters powering `scripts/generate_media.py` (screenshots, GIFs, transparent mascot assets, and HD MP4 demo).
- **`agent-core-cli`**: Machine-readable JSON telemetry mode for custom status bars (`Waybar`, `tmux`, scripts).
- **Packaging & CI/CD**: Apache-2.0 license, cross-platform GitHub Actions (`ubuntu-latest`, `macos-latest`, `windows-latest` with release smoke tests), release bundling (`cargo-packager`), and distribution recipes for Windows, macOS Homebrew, Ubuntu/Debian, Fedora, Arch Linux, Gentoo, and FreeBSD.
