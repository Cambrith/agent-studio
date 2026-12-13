<div align="center">

# AgentStudio

**English** | [Português (Brasil)](README.pt-BR.md)

Lightweight, cross-platform desktop widget and 16-bit pixel-art studio that monitors local AI coding agents deterministically, with zero false positives.

[![CI](https://github.com/Cambrith/agent-studio/actions/workflows/ci.yml/badge.svg)](https://github.com/Cambrith/agent-studio/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Linux%20%7C%20macOS%20%7C%20Windows%20%7C%20BSD-slate.svg)](#installation)
[![Rust](https://img.shields.io/badge/Rust-1.88%2B-orange.svg)](https://www.rust-lang.org/)

<br />

![AgentStudio pixel-art studio demo](assets/demo-studio.gif)

<!--
  MEDIA TIP FOR MAINTAINER:
  When you record a full desktop widget video (.mp4, 15-30s, <= 10 MB),
  drag and drop the .mp4 directly into the GitHub README editor so GitHub renders
  an interactive HTML5 video player with controls above or next to the GIF.
-->

</div>

---

## Core Capabilities

- **Deterministic state detection:** Reads process trees (`sysinfo` excluding OS threads), SQLite WAL state, JSONL turn logs, and file locks instead of guessing activity from Electron CPU spikes.
- **No leaked historical tasks:** Idle agents always report **Ready · waiting for prompt**. Past conversations remain isolated in the **History** tab.
- **176x68 pixel-art engine:** Exact integer scaling (`2x` = `352x136`), time-of-day window lighting, Y-sorted 4-layer depth, dual-lane walking paths to avoid sprite tangling, exclusive spot locks (coffee, window, bookshelf, plant), and directional sprite orientation.
- **Unique per-agent animations & organic routines:** Each of the 5 agents has custom sprite animations, distinct movement (`Trot`, `ZeroG` levitation, `Float`, hyper-fast `Dash` afterimages, `Bounce`), and signature idle behaviors (`Sketch`/`Ponder`, `Hover`/`Orbit`/`Stargaze`, `Compile`/`ScanShelf`, `DashPace`/`LaserScan`, `RadarPing`/`Cheer`) scheduled organically without repetitive loops.
- **Bilingual interface (`EN` / `PT-BR`):** Auto-detects the OS locale at startup and switches languages live from the header or Settings.
- **Native pure Rust binary:** Built on `iced` (`wgpu` / `tiny-skia` software fallback) and bundled SQLite. Runs on Linux, macOS, Windows, and BSD without Chromium or WebKitGTK.

---

## Supported Agents (5 Reserved Desks)

| Desk | Agent | Deterministic Signal Used | Extra Features |
|---|---|---|---|
| **1 (Left)** | **Claude (Code & Desktop)** | `~/.claude/sessions/<pid>.json` + `.jsonl` | Active tool labels, subagent count, `TodoWrite` progress, `claude --resume` copy |
| **2** | **Antigravity** | `conversation_summaries.db` + presence locks + transcripts | Multi-conversation tracking, live steps, strict active vs idle separation |
| **3** | **Codex (CLI / App / Extension)** | `~/.codex/sessions` rollouts + `state_5.sqlite` | `task_started` / `task_complete` turn markers, approval waits, filters `app-server` |
| **4** | **Cursor (Official App & Agent CLI)** | Process tree (`cursor`, `cursor-agent`, `agent`) + `agent-transcripts/*.jsonl` + `chats/*/meta.json` | Tool turn tracking (`Write`, `Shell`, `Read`), `turn_ended` idle reset, `cursor-agent --resume` copy |
| **5 (Right)** | **GitHub Copilot (Desktop & CLI)** | `~/.copilot/session-state/*/events.jsonl` + `workspace.yaml` | Tool execution status, approval/input waits, clean shutdown reset |
| — | **Custom Local Agents (optional)** | User rules in `config.toml` | Custom process names and Unix socket JSON telemetry |

---

## Architecture

```mermaid
flowchart LR
    S["Local Signals\nOS Processes · SQLite · JSONL · File Locks"] --> Core["agent-core\nDeterministic Detector"]
    Core --> Studio["agent-studio\n176x68 Pixel-Art Engine"]
    Core --> CLI["agent-core-cli\nJSON Output (Waybar / tmux)"]
    Studio --> App["agent-app\nNative iced 0.14 Desktop UI"]
    Core --> App
```

### Why Pure Rust?

- **Predictable footprint:** No bundled browser engine, Node runtime, or Electron memory overhead sitting idle on the desktop.
- **Single-codebase portability:** Process inspection (`sysinfo`), SQLite (`rusqlite` bundled), file locks (`fs4`), and GPU/software rendering (`iced`) compile natively across Windows, macOS, Linux, and BSD.
- **Headless reuse:** `agent-core` stays decoupled from the GUI so CLI bars (`agent-core-cli`) and alternative frontends share the exact same state machine.

---

## Installation

### Build from Source (Recommended Today)

Works on **Linux, macOS, Windows, and BSD** with [Rust 1.88+](https://rustup.rs/).

On Linux/BSD, install client windowing headers first:
- **Debian / Ubuntu:** `sudo apt install pkg-config libxkbcommon-dev libwayland-dev`
- **Fedora:** `sudo dnf install pkgconf-pkg-config libxkbcommon-devel wayland-devel`
- **Arch Linux:** `sudo pacman -S pkgconf libxkbcommon wayland`

Then clone, compile, and run:

```bash
git clone https://github.com/Cambrith/agent-studio.git
cd agent-studio
cargo build --release --workspace
./target/release/agent-studio
```

Or install both binaries (`agent-studio` and `agent-core-cli`) to `~/.cargo/bin`:

```bash
cargo install --path crates/agent-app
cargo install --path crates/agent-core
```

### Prebuilt Installers & Distribution Recipes

Tagged releases (`v*`) trigger [`.github/workflows/release.yml`](.github/workflows/release.yml) to build `.deb`, `.rpm`, `.AppImage`, universal macOS `.dmg`, and Windows `.msi`/`.exe` installers on the **Releases** page.

Distribution packaging recipes included in this repository:
- **Arch Linux (`makepkg` / AUR):** [`packaging/arch/PKGBUILD`](packaging/arch/PKGBUILD)
- **Gentoo Linux (`ebuild`):** [`packaging/gentoo/agent-studio-0.1.0.ebuild`](packaging/gentoo/agent-studio-0.1.0.ebuild)
- **FreeBSD (`USES=cargo`):** [`packaging/freebsd/Makefile`](packaging/freebsd/Makefile)
- **macOS Homebrew Cask:** [`packaging/homebrew/agent-studio.rb`](packaging/homebrew/agent-studio.rb)

See [docs/PACKAGING.md](docs/PACKAGING.md) for bundle details.

---

## CLI Mode (`agent-core-cli`)

Export structured JSON telemetry for `Waybar`, `tmux`, Polybar, KDE Plasma widgets, or custom scripts:

```bash
agent-core-cli --lang en
agent-core-cli --lang pt-BR
```

## Configuration

Settings persist automatically in your OS config directory:

- **Linux / BSD:** `~/.config/agent-studio/config.toml`
- **macOS:** `~/Library/Application Support/agent-studio/config.toml`
- **Windows:** `%APPDATA%\agent-studio\config.toml`

You can disable built-in adapters, change refresh intervals, set language preferences, or define custom local agents in `config.toml`.

---

## How This Project Was Built

This project started as a personal desktop tool to solve real false-positive issues while running multiple AI coding agents side by side. It was built through **AI-assisted engineering**: defining the deterministic detection rules, sprite geometry constraints, anti-overlap corridor logic, and verification checklist in collaboration with generative AI tools, then validating every adapter and pixel scene with unit tests, integration tests, and visual frame inspection.

---

## Roadmap

- [ ] Publish first tagged `v0.1.0` binary releases (`.deb`, `.rpm`, `.AppImage`, `.dmg`, `.msi`)
- [ ] Optional system tray integration and compact always-on-top mini mode
- [ ] Additional IDE/CLI agent adapters requested by the community
- [ ] Selectable studio palettes and community pixel-art mascot packs

---

## Contributing, Security & License

- Contributions & new agent adapters: [CONTRIBUTING.md](CONTRIBUTING.md)
- Community expectations: [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)
- Local-only security model & private reporting: [SECURITY.md](SECURITY.md)
- Architecture & pixel-art coordinates spec: [DESIGN.md](DESIGN.md)
- Release history: [CHANGELOG.md](CHANGELOG.md)

Licensed under the **Apache License 2.0**. See [LICENSE](LICENSE).
