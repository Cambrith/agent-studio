<div align="center">

# AgentStudio

**English** | [Português (Brasil)](README.pt-BR.md)

**Lightweight, cross-platform desktop widget and 16-bit pixel-art studio that monitors local AI coding agents deterministically — zero false positives.**

[![CI](https://github.com/Cambrith/agent-studio/actions/workflows/ci.yml/badge.svg)](https://github.com/Cambrith/agent-studio/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Linux%20%7C%20macOS%20%7C%20Windows%20%7C%20BSD-slate.svg)](#prerequisites--installation)
[![Rust](https://img.shields.io/badge/Rust-1.88%2B-orange.svg)](https://www.rust-lang.org/)

[Quickstart](#prerequisites--installation) · [Agent Lineup](#meet-the-5-agents) · [Visual Tour](#visual-tour) · [Architecture](#architecture--engineering-highlights) · [CLI Telemetry](#cli-telemetry-mode-agent-core-cli)

<br />

![AgentStudio pixel-art studio demo](assets/demo-studio.gif)

<sub>🎬 <a href="assets/demo-studio.mp4"><strong>Watch HD MP4 Demo (1056×416)</strong></a> · Real native engine output at exact integer pixel scale</sub>

</div>

---

## Why AgentStudio?

Most "AI activity monitors" guess whether an agent is working by polling CPU usage spikes or scraping Electron window titles — causing constant **false positives** whenever a background language server indexes files or an idle window stays open.

| Problem in Typical Monitors | How **AgentStudio** Solves It |
|---|---|
| **False positives** on Electron CPU spikes or OS threads | Reads real deterministic turn markers (`JSONL` tailing, `SQLite` WAL reads, `fs4` presence locks) and filters kernel/OS worker threads |
| **Stale task titles** leaked while the agent is idle | Strictly resets idle agents to `Ready · waiting for prompt`; historical conversations stay isolated in the **History** tab |
| **Repetitive robotic animations** | Each agent owns custom spritesheet frames, distinct locomotion styles (`Trot`, `ZeroG`, `Float`, `Dash`, `Bounce`), exclusive floor props, and non-repeating weighted routines |
| **Heavy webview/Node overhead** | Single pure-Rust workspace (`agent-core` + `agent-studio` + `iced 0.14`) compiled natively for Linux, macOS, Windows, and BSD |

---

## Meet the 5 Agents

Every approved coding agent has a **reserved fixed desk** from left to right and a distinct pixel-art personality:

![AgentStudio 5 Reserved Desks & Mascots](assets/cast-gallery.png)

| Desk | Agent | Deterministic Signal Used | Locomotion & Signature Animations |
|---|---|---|---|
| **1 (Left)** | **Claude** *(Code & Desktop)* | `~/.claude/sessions/<pid>.json` + `.jsonl` turn logs | **Trot (4-paw):** sketches on a terracotta notepad (`Sketch`), paces thoughtfully on the rug (`Ponder`), sips espresso (`Sip`), reads (`Read`) |
| **2** | **Antigravity** | `conversation_summaries.db` (SQLite) + presence locks + transcripts | **Zero-G Float:** cyan thruster glow, levitates with floor propulsion ring (`Hover`), orbits particles (`Orbit`), stargazes (`Stargaze`), waters plant (`Water`) |
| **3** | **Codex** *(CLI / App / Extension)* | `~/.codex/sessions` rollouts + `state_5.sqlite` | **Float (CRT):** live blinking cursor, Matrix emerald code droplets (`Compile`), green bookshelf laser scan (`ScanShelf`), screensaver nap (`Nap`) |
| **4** | **Cursor** *(App & Agent CLI)* | Process tree (`cursor`, `cursor-agent`, `agent`) + `agent-transcripts/*.jsonl` + `chats/*/meta.json` | **Hyper-Dash:** silver motion afterimages, fast side-dashes (`DashPace`), wireframe target laser scan (`LaserScan`), prism specular glint |
| **5 (Right)** | **GitHub Copilot** *(Desktop & CLI)* | `~/.copilot/session-state/*/events.jsonl` + `workspace.yaml` | **Monochrome Bounce:** aviator goggles shimmer, sonar visor sweeps (`RadarPing`), upbeat cheer (`Cheer`), pixel music dance (`Dance`) |
| — | **Custom Agents** *(optional)* | User rules in `config.toml` | Custom OS process matchers + Unix socket JSON state telemetry |

---

## Visual Tour

### Active States vs. Organic Idle Routines

![Active turn telemetry and signature idle animations](assets/showcase-states.png)

### Non-Repeating Choreography in Motion

![Organic non-repeating idle choreography across all 5 desks](assets/demo-idle-routines.gif)

<sub>Each actor runs an independent per-agent `xorshift64` weighted selector (`sim.rs`) with anti-repeat memory, randomized durations, dual-lane corridor pathing (`y=54` / `y=59`), and exclusive spot locks (`Coffee`, `Window`, `Shelf`, `Plant`) plus `>= 16 px` floor spacing so sprites never overlap.</sub>

### Automatic Time-of-Day Studio Lighting

![Morning, Afternoon, Dusk, and Night window lighting synced to local OS time](assets/showcase-daycycle.png)

---

## Architecture & Engineering Highlights

> Designed with clean separation of concerns between headless OS telemetry, pure framebuffer pixel rendering, and cross-platform UI presentation.

```mermaid
flowchart LR
    S["Local Signals\nOS Processes · SQLite · JSONL · Locks"] --> Core["agent-core\nDeterministic Detector + CLI"]
    Core --> Studio["agent-studio\n176x68 Pixel Engine & Sim"]
    Core --> CLI["agent-core-cli\nJSON Telemetry (Waybar / tmux)"]
    Studio --> App["agent-app\nNative iced 0.14 Desktop UI"]
    Core --> App
```

### Workspace Crates & Structure

| Crate / Path | Responsibility | Key Implementation Highlights |
|---|---|---|
| [`crates/agent-core`](crates/agent-core) | OS detectors & CLI | `sysinfo` process tree inspection, bundled `rusqlite` SQLite WAL readers, incremental JSONL tailing, EN/PT-BR i18n, integration test suite |
| [`crates/agent-studio`](crates/agent-studio) | 16-bit scene engine | Pure RGBA CPU canvas (`176×68` native), integer scaling, Y-sorted 4-layer painter rendering, custom per-mascot animation generator, `StudioSim` |
| [`crates/agent-app`](crates/agent-app) | Native GUI + snapshot CLI | `iced 0.14` (`wgpu` / `tiny-skia` software fallback), `Live` / `History` / `Settings` views, live EN↔PT-BR toggle, `--snapshot-demo` & frame exporters |
| [`packaging/`](packaging) & [`.github/`](.github) | Universal distribution | Multi-OS CI matrix (`ubuntu-latest`, `macos-latest`, `windows-latest`), tagged release bundling (`cargo-packager`), Arch, Gentoo, FreeBSD, Homebrew |
| [`scripts/generate_media.py`](scripts/generate_media.py) | Reproducible showcase | Rebuilds every PNG, GIF, social preview, and HD MP4 video directly from the compiled release binary |

<details>
<summary><strong>Browse Full Repository Layout</strong></summary>

```text
agent-studio/
├── .github/
│   ├── workflows/ci.yml           # fmt, clippy (-D warnings), test, release build on Linux/macOS/Windows
│   ├── workflows/release.yml      # Tagged installer bundling (.deb, .rpm, .AppImage, .dmg, .msi/.exe)
│   └── ISSUE_TEMPLATE/            # Bug report & new agent adapter request forms
├── assets/                        # Screenshots, demo GIFs, HD MP4 video, social card, app icons
├── crates/
│   ├── agent-core/                # Deterministic detectors + agent-core-cli + detector integration tests
│   ├── agent-studio/              # scene.rs, sprites.rs, sim.rs, render.rs + studio integration tests
│   └── agent-app/                 # Native iced desktop application + snapshot/GIF frame exporters
├── docs/PACKAGING.md              # Maintainer guide for native packages & releases
├── packaging/                     # Arch PKGBUILD, Gentoo ebuild, FreeBSD Makefile, Homebrew Cask, .desktop
├── scripts/generate_media.py      # End-to-end visual asset & MP4 generator
├── CHANGELOG.md
├── CONTRIBUTING.md
├── DESIGN.md
├── LICENSE                        # Apache License 2.0
└── Packager.toml
```

</details>

---

## Prerequisites & Installation

### 1. System Prerequisites

Install the Rust toolchain (**1.88+** via [rustup.rs](https://rustup.rs/)) plus the native windowing dependencies for your operating system:

| Operating System | Required Prerequisites | Install Command |
|---|---|---|
| **Debian / Ubuntu** | C compiler, `pkg-config`, Wayland & `xkbcommon` headers | `sudo apt update && sudo apt install -y build-essential pkg-config libxkbcommon-dev libwayland-dev` |
| **Fedora / RHEL** | GCC, `pkgconf`, Wayland & `xkbcommon` dev headers | `sudo dnf install -y gcc pkgconf-pkg-config libxkbcommon-devel wayland-devel` |
| **Arch Linux / Manjaro** | `base-devel`, `pkgconf`, `libxkbcommon`, `wayland` | `sudo pacman -S --needed base-devel pkgconf libxkbcommon wayland` |
| **Gentoo Linux** | `rust`, `pkgconf`, `libxkbcommon`, `wayland` | `sudo emerge --ask dev-util/pkgconf x11-libs/libxkbcommon dev-libs/wayland` |
| **FreeBSD** | Rust, `pkgconf`, `libxkbcommon`, `wayland` | `sudo pkg install rust pkgconf libxkbcommon wayland` |
| **macOS** | Xcode Command Line Tools | `xcode-select --install` |
| **Windows 10 / 11** | Visual Studio **Build Tools** ("Desktop development with C++") | `winget install Microsoft.VisualStudio.2022.BuildTools` |

> **Check Rust version:** `rustc --version` should report **1.88.0** or newer. Run `rustup update stable` if needed.

### 2. Build & Run from Source (Recommended)

```bash
# 1. Clone the repository
git clone https://github.com/Cambrith/agent-studio.git
cd agent-studio

# 2. Build optimized workspace binaries (GUI + CLI)
cargo build --release --workspace

# 3. Launch the desktop widget
./target/release/agent-studio
```

### 3. Install Binaries to System PATH

To make `agent-studio` and `agent-core-cli` available globally in `~/.cargo/bin`:

```bash
cargo install --path crates/agent-app
cargo install --path crates/agent-core
```

### 4. Prebuilt Releases & Distro Recipes

- **Prebuilt Installers:** Tagged releases (`v*`) trigger [`.github/workflows/release.yml`](.github/workflows/release.yml) to build `.deb`, `.rpm`, `.AppImage`, macOS `.dmg`, and Windows `.msi`/`.exe` installers on the **Releases** page.
- **Arch Linux (`makepkg` / AUR):** [`packaging/arch/PKGBUILD`](packaging/arch/PKGBUILD)
- **Gentoo Linux (`ebuild`):** [`packaging/gentoo/agent-studio-0.1.0.ebuild`](packaging/gentoo/agent-studio-0.1.0.ebuild)
- **FreeBSD Ports (`USES=cargo`):** [`packaging/freebsd/Makefile`](packaging/freebsd/Makefile)
- **macOS Homebrew Cask:** [`packaging/homebrew/agent-studio.rb`](packaging/homebrew/agent-studio.rb)

See [docs/PACKAGING.md](docs/PACKAGING.md) for bundle details.

<details>
<summary><strong>Troubleshooting Quick Fixes</strong></summary>

- **Linux (`xkbcommon` or `wayland` link error):** Re-verify the OS prerequisites table above and re-run `cargo build --release --workspace`. On X11-only desktops without GPU drivers, `iced` automatically falls back to `tiny-skia` software rendering.
- **Windows (`link.exe` not found):** Ensure the *"Desktop development with C++"* workload and Windows SDK are selected inside Visual Studio Installer, then open a new terminal.
- **No agent detected yet:** Run `./target/release/agent-core-cli --lang en` to inspect raw JSON detection output and confirm your active local agent directories (`~/.claude`, `~/.codex`, `~/.cursor`, `~/.copilot`, `~/.gemini/antigravity`).

</details>

---

## CLI Telemetry Mode (`agent-core-cli`)

Export structured JSON telemetry for `Waybar`, `tmux`, Polybar, KDE Plasma widgets, or custom automation scripts:

```bash
agent-core-cli --lang en
agent-core-cli --lang pt-BR
```

<details>
<summary><strong>Example JSON Telemetry Output</strong></summary>

```json
{
  "ok": true,
  "agents": [
    {
      "id": "claude",
      "name": "Claude",
      "state": "edit",
      "state_label": "Editing",
      "project": "agent-studio",
      "task": "Editing crates/agent-studio/src/sprites.rs",
      "steps_done": 2,
      "steps_total": 4
    }
  ],
  "launchers": [
    { "id": "claude", "name": "Claude" },
    { "id": "antigravity", "name": "Antigravity" },
    { "id": "codex", "name": "Codex" },
    { "id": "cursor", "name": "Cursor" },
    { "id": "copilot", "name": "Copilot" }
  ],
  "summary": { "sessions": 1, "sessions_today": 3, "working": 1, "waiting": 0, "idle": 0 }
}
```

</details>

## Configuration

Settings persist automatically in your OS config directory:

- **Linux / BSD:** `~/.config/agent-studio/config.toml`
- **macOS:** `~/Library/Application Support/agent-studio/config.toml`
- **Windows:** `%APPDATA%\agent-studio\config.toml`

You can toggle adapters, tune polling intervals, set `EN` / `PT-BR`, or add custom process rules in `config.toml`.

---

## Development & Verification

```bash
# Formatting, strict Clippy lints, and full unit/integration test suites
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Regenerate all screenshots, animated GIFs, and HD MP4 video (requires Python 3 + Pillow + ffmpeg)
cargo build --release --workspace
python3 scripts/generate_media.py
```

---

## How This Project Was Built

This project started as a personal desktop tool to solve real false-positive issues while running multiple AI coding agents side by side. It was built through **AI-assisted engineering**: defining deterministic state contracts, strict pixel geometry invariants, anti-overlap corridor navigation, and automated verification across unit tests, integration tests, and visual frame inspection.

## Roadmap

- [ ] Publish first tagged `v0.1.0` binary releases (`.deb`, `.rpm`, `.AppImage`, `.dmg`, `.msi`)
- [ ] Optional system tray integration and compact always-on-top mini mode
- [ ] Community-requested IDE/CLI agent adapters
- [ ] Selectable studio themes and extra pixel-art desk props

## Contributing, Security & License

- Contributions & new agent adapters: [CONTRIBUTING.md](CONTRIBUTING.md)
- Community expectations: [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)
- Local-only security model & private reporting: [SECURITY.md](SECURITY.md)
- Architecture & pixel-art spec: [DESIGN.md](DESIGN.md)
- Release history: [CHANGELOG.md](CHANGELOG.md)

Licensed under the **Apache License 2.0**. See [LICENSE](LICENSE).
