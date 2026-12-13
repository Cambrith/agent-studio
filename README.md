<div align="center">

# AgentStudio

**English** | [Português (Brasil)](README.pt-BR.md)

**Lightweight desktop widget and 16-bit pixel-art studio for local AI coding agents. Deterministic monitoring from real local session signals (JSONL, SQLite, file locks), without CPU guesswork.**

[![CI](https://github.com/Cambrith/agent-studio/actions/workflows/ci.yml/badge.svg)](https://github.com/Cambrith/agent-studio/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)
[![Tested in CI](https://img.shields.io/badge/Tested%20in%20CI-Windows%20%7C%20macOS%20%7C%20Linux-slate.svg)](.github/workflows/ci.yml)
[![Community recipes](https://img.shields.io/badge/Community%20recipes%20%28untested%29-BSD%20%7C%20Gentoo-lightgrey.svg)](#gentoo-freebsd-and-other-systems-community-recipes-not-tested)
[![Rust](https://img.shields.io/badge/Rust-1.88%2B-orange.svg)](https://www.rust-lang.org/)

[Install Guide](#installation-guide) · [The 5 Agents](#meet-the-5-agents) · [Visual Tour](#visual-tour) · [Architecture](#architecture--engineering-highlights) · [CLI Mode](#cli-telemetry-mode-agent-core-cli)

<br />

![AgentStudio live pixel-art studio demo](assets/demo-studio.gif)

<p>
  <a href="assets/demo-studio.mp4"><strong>Watch HD MP4 Video (1056x416)</strong></a>
  · Rendered directly from the Rust engine at exact integer pixel scale
</p>

</div>

---

## What AgentStudio Does

AgentStudio reads local session files, databases, file locks, and process trees directly on your machine to display what each AI coding agent is doing right now.

- **Exact live state per agent:** Separates active file edits, file reads, command execution, reasoning, approval waits, and idle standby cleanly without showing old conversation titles as active tasks.
- **16-bit pixel-art studio (`176x68` scaled 2x):** Gives each approved agent a fixed desk, custom spritesheet animations, non-overlapping floor routines, and automatic time-of-day window lighting.
- **Native session cards and history:** Inspect active tools, checklist progress, resume commands, subagent counts, and past sessions cleanly separated from live work.
- **Detector regression tests:** [`crates/agent-core/tests/detector_tests.rs`](crates/agent-core/tests/detector_tests.rs) has 6 integration tests that build real fixture files (SQLite databases, JSONL transcripts, session files) and check each adapter: stale Antigravity titles never leak as active work, Claude CLI and Desktop coexist and an interrupt clears state, Codex ignores its app server, Cursor CLI and IDE do not report finished turns as active, and Copilot detects approval waits and turn ends. [`crates/agent-studio/tests/studio_tests.rs`](crates/agent-studio/tests/studio_tests.rs) adds 6 tests for desk order, station locks, and rendering. All 12 run on every push in CI on Windows, macOS, and Linux.
- **Bilingual UI & headless CLI:** Built as a pure-Rust native workspace (`EN` / `PT-BR` live toggle) alongside `agent-core-cli` for JSON bar integrations (`Waybar`, `tmux`, Plasma widgets, scripts).

---

## Meet the 5 Agents

Each approved coding agent occupies a **reserved fixed desk** (left to right) and follows a calm, clean studio routine with exclusive station locks so sprites never stack on top of each other:

| Mascot | Desk | Agent | Signal Detected | Calm Idle Routine |
|---|---|---|---|---|
| <img src="assets/mascots/claude.png" width="38" alt="Claude pixel mascot" /> | **Desk 1** | **Claude** *(Code & Desktop)* | `~/.claude/sessions/<pid>.json` + `.jsonl` | Sketches at desk (`Sketch`), sips coffee (`Sip`), reads bookshelf (`Read`), gazes out window (`Look`) |
| <img src="assets/mascots/antigravity.png" width="38" alt="Antigravity pixel mascot" /> | **Desk 2** | **Antigravity** | `conversation_summaries.db` + presence locks + transcripts | Looks out window (`Look`), waters plant (`Water`), strolls left rug (`Stroll`), reads bookshelf (`Read`) |
| <img src="assets/mascots/codex.png" width="38" alt="Codex pixel mascot" /> | **Desk 3** | **Codex** *(CLI / App / Ext)* | `~/.codex/sessions` rollouts + `state_5.sqlite` | Relaxes at desk (`Nap`, `Sit`), stretches at center rug (`Stretch`), reads manuals (`Read`) |
| <img src="assets/mascots/cursor.png" width="38" alt="Cursor pixel mascot" /> | **Desk 4** | **Cursor** *(App & Agent CLI)* | Process tree (`cursor`, `cursor-agent`, `agent`) + transcripts | Strolls right rug (`Stroll`), sips coffee (`Sip`), reads bookshelf (`Read`), stretches center (`Stretch`) |
| <img src="assets/mascots/copilot.png" width="38" alt="GitHub Copilot pixel mascot" /> | **Desk 5** | **GitHub Copilot** *(Desktop & CLI)* | `~/.copilot/session-state/*/events.jsonl` + `workspace.yaml` | Monochrome aviator palette matched to the official logo; waters plant (`Water`), stretches, sips coffee (`Sip`) |

---

## Visual Tour

### Active Coding Telemetry vs. Calm Idle Routines

| Active Turn Telemetry | Calm Non-Overlapping Idle Stations |
|---|---|
| ![Active agent desks in AgentStudio](assets/studio-active.png) | ![Idle stations with clean sprite spacing](assets/studio-idle.png) |

### Organic Studio Choreography (Animated GIF)

![Clean idle studio routines without sprite overlap](assets/demo-idle-routines.gif)

Each actor uses an independent weighted selector (`xorshift64` in `sim.rs`) with anti-repeat memory, dual-lane corridor walking (`y=54` leftward, `y=59` rightward), exclusive locks on all 7 shared floor stations (`Coffee`, `Window`, `Shelf`, `Plant`, `RugLeft`, `RugCenter`, `RugRight`), and minimum `16 px` spacing so characters never walk into each other.

### Automatic Time-of-Day Lighting

The studio window updates automatically according to your system clock (`06:00-11:59`, `12:00-16:59`, `17:00-19:59`, `20:00-05:59`):

| Morning (`06:00-11:59`) | Afternoon (`12:00-16:59`) | Dusk (`17:00-19:59`) | Night (`20:00-05:59`) |
|---|---|---|---|
| ![Morning sky window](assets/day-morning.png) | ![Afternoon sky window](assets/day-afternoon.png) | ![Dusk sunset window](assets/day-dusk.png) | ![Night moon and stars window](assets/day-night.png) |

---

## Installation Guide

**Platform support:** Windows, macOS, and Linux are built and tested in CI on every push ([`ci.yml`](.github/workflows/ci.yml): `windows-latest`, `macos-latest`, `ubuntu-latest`). BSD and Gentoo are community recipes that are not tested.

### Download (prebuilt installers)

**[Download the latest release](https://github.com/Cambrith/agent-studio/releases/latest)** (current version: `v0.1.0`). The files are built by the release workflow ([`release.yml`](.github/workflows/release.yml)) on GitHub Actions:

| System | Files | How to install |
|---|---|---|
| **Windows 10 / 11** (x64) | `agent-studio_0.1.0_x64-setup.exe` (NSIS, recommended), `agent-studio_0.1.0_x64_en-US.msi` (WiX), portable `.zip` | Run the `setup.exe`: it installs for your user only and needs no administrator rights. The `.msi` installs for every user and asks for administrator rights |
| **macOS 12+** (Apple Silicon and Intel, universal) | `AgentStudio_0.1.0_universal.dmg`, portable `.tar.gz` | Open the `.dmg` and drag **AgentStudio** to **Applications** |
| **Linux** (x86_64) | `agent-studio_0.1.0_amd64.deb`, `agent-studio_0.1.0_x86_64.AppImage`, portable `.tar.gz` | `sudo apt install ./agent-studio_0.1.0_amd64.deb`, or `chmod +x agent-studio_0.1.0_x86_64.AppImage` and run it |

Each platform also gets a `SHA256SUMS-<platform>.txt` file. There is no `.rpm` package: on Fedora, RHEL, and similar systems use the `.AppImage` or build from source.

#### The installers are not signed

AgentStudio has no paid code signing certificate yet, so Windows and macOS will warn you on first launch. This is expected for unsigned open source apps. Before you allow it, check that the file came from this repository's Releases page and that its checksum matches the `SHA256SUMS` file:

```bash
# Linux
sha256sum -c SHA256SUMS-linux-x86_64.txt --ignore-missing
# macOS
shasum -a 256 -c SHA256SUMS-macos-universal.txt --ignore-missing
```

```powershell
# Windows (compare the result with the line in SHA256SUMS-windows-x86_64.txt)
Get-FileHash .\<file>.exe -Algorithm SHA256
```

- **Windows (SmartScreen):** A blue "Windows protected your PC" window appears. Click **More info**, confirm the publisher line says "Unknown publisher" and the file name is the one you downloaded, then click **Run anyway**.
- **macOS (Gatekeeper):** macOS says the app "cannot be opened because Apple cannot check it for malicious software". Open **System Settings > Privacy & Security**, scroll to the message about AgentStudio, click **Open Anyway**, and confirm. If macOS instead says the app "is damaged", the quarantine flag is blocking an unsigned app; after checking the checksum, run `xattr -dr com.apple.quarantine /Applications/AgentStudio.app` once.
- **Linux:** No system prompt. The checksum check above is the integrity check.

### Using the widget on Windows

When the installer finishes, leave **Run AgentStudio** checked and click **Finish**. AgentStudio opens as a widget on your desktop, in the top right corner:

- **It lives on the desktop.** It stays behind your other windows, it stays visible when you press `Win+D` or click **Show desktop**, and it has no taskbar button.
- **Move it:** drag the **AgentStudio** title to any spot on your desktop. **Resize it:** drag the grip in the bottom right corner. Position and size are saved for the next start.
- **Close it:** click the `×` next to the status pill. Open it again from the Start menu or the desktop shortcut. Opening it while it is already running does not start a second copy.
- **Starts with Windows:** on by default, so the widget is back after a restart. Turn it off in **Settings > Start with Windows**.
- **Prefer a normal window?** In **Settings > Window**, pick **Normal** (title bar and taskbar button) or **Always on top**.
- **Uninstall:** **Settings > Apps > Installed apps > AgentStudio > Uninstall**. The uninstaller closes the widget, removes the startup entry, and offers to delete your settings (`%APPDATA%\agent-studio`).

### Build from source

Select your operating system below and follow the steps in order.

#### 1. Windows 10 / 11

1. **Install Git for Windows:** Download and run the installer from [git-scm.com/download/win](https://git-scm.com/download/win) (keep default options).
2. **Install Microsoft C++ Build Tools:** Open **PowerShell** and run:
   ```powershell
   winget install Microsoft.VisualStudio.2022.BuildTools
   ```
   When the Visual Studio Installer window opens, check **"Desktop development with C++"** and finish installing.
3. **Install Rust (1.88 or newer):** Download [rustup-init.exe](https://win.rustup.rs/x86_64), run it, press `Enter` for default installation, then close and reopen **PowerShell**.
4. **Download, compile, and launch AgentStudio:**
   ```powershell
   git clone https://github.com/Cambrith/agent-studio.git
   cd agent-studio
   cargo build --release --workspace
   .\target\release\agent-studio.exe
   ```
5. *(Optional)* **Install globally so you can launch `agent-studio` from anywhere:**
   ```powershell
   cargo install --path crates\agent-app
   cargo install --path crates\agent-core
   ```

> **Prebuilt installers:** see [Download (prebuilt installers)](#download-prebuilt-installers) if you do not need to compile.

---

#### 2. macOS (Apple Silicon & Intel)

1. **Install Apple Command Line Tools and Rust:**
   ```bash
   xcode-select --install
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
2. **Clone, build, and run:**
   ```bash
   git clone https://github.com/Cambrith/agent-studio.git
   cd agent-studio
   cargo build --release --workspace
   ./target/release/agent-studio
   ```
3. *(Optional)* A Homebrew Cask template is included at [`packaging/homebrew/agent-studio.rb`](packaging/homebrew/agent-studio.rb). It points to the `v0.1.0` `.dmg` with its checksum filled in, but it is not published in a Homebrew tap yet, so `brew install` does not find it.

---

#### 3. Linux (`.deb` Distributions: Ubuntu, Debian, Linux Mint, Pop!_OS)

1. **Install build dependencies and Rust:**
   ```bash
   sudo apt update
   sudo apt install -y git build-essential pkg-config libxkbcommon-dev libwayland-dev curl
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
2. **Clone, build, and run:**
   ```bash
   git clone https://github.com/Cambrith/agent-studio.git
   cd agent-studio
   cargo build --release --workspace
   ./target/release/agent-studio
   ```
3. *(Optional)* Desktop launcher entry is available at [`packaging/linux/agent-studio.desktop`](packaging/linux/agent-studio.desktop).

---

#### 4. Linux (`.rpm` Distributions: Fedora, RHEL, Rocky Linux, AlmaLinux)

1. **Install build dependencies and Rust:**
   ```bash
   sudo dnf install -y git gcc pkgconf-pkg-config libxkbcommon-devel wayland-devel curl
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
2. **Clone, build, and run:**
   ```bash
   git clone https://github.com/Cambrith/agent-studio.git
   cd agent-studio
   cargo build --release --workspace
   ./target/release/agent-studio
   ```

---

#### 5. Arch Linux / Manjaro / EndeavourOS

```bash
sudo pacman -S --needed git base-devel pkgconf libxkbcommon wayland rustup
rustup default stable
git clone https://github.com/Cambrith/agent-studio.git
cd agent-studio
cargo build --release --workspace
./target/release/agent-studio
```

A `PKGBUILD` template is included at [`packaging/arch/PKGBUILD`](packaging/arch/PKGBUILD). It is not tested in CI and builds from the `v0.1.0` source tag.

---

#### Gentoo, FreeBSD and other systems (community recipes, not tested)

These recipes are templates for community maintainers. They are not built or tested in CI, and both build from the `v0.1.0` source tag.

<details>
<summary><strong>Expand commands for Gentoo Linux and FreeBSD</strong></summary>

- **Gentoo Linux:**
  ```bash
  sudo emerge --ask dev-vcs/git dev-util/pkgconf x11-libs/libxkbcommon dev-libs/wayland
  ```
  An untested ebuild template is provided at [`packaging/gentoo/agent-studio-0.1.0.ebuild`](packaging/gentoo/agent-studio-0.1.0.ebuild).

- **FreeBSD:**
  ```bash
  sudo pkg install git rust pkgconf libxkbcommon wayland
  ```
  An untested ports Makefile template is provided at [`packaging/freebsd/Makefile`](packaging/freebsd/Makefile).

</details>

<details>
<summary><strong>Troubleshooting First Run</strong></summary>

- **Verify Rust version:** Run `rustc --version` and make sure it is `1.88.0` or newer (`rustup update stable` updates it).
- **Check headless JSON output:** Run `agent-core-cli --lang en` (or `.\target\release\agent-core-cli.exe --lang en` on Windows) to inspect detected sessions directly in your terminal.
- **Linux desktops without GPU acceleration:** `iced` automatically falls back to `tiny-skia` software rendering with no manual flags needed.

</details>

See [docs/PACKAGING.md](docs/PACKAGING.md) for maintainer packaging details.

---

## Architecture & Engineering Highlights

```mermaid
flowchart LR
    S["Local Signals\nOS Processes · SQLite · JSONL · Locks"] --> Core["agent-core\nDeterministic Detector + CLI"]
    Core --> Studio["agent-studio\n176x68 Pixel Engine & Sim"]
    Core --> CLI["agent-core-cli\nJSON Telemetry (Waybar / tmux)"]
    Studio --> App["agent-app\nNative iced 0.14 Desktop UI"]
    Core --> App
```

### Workspace Crates

| Crate / Path | Responsibility | Key Engineering Details |
|---|---|---|
| [`crates/agent-core`](crates/agent-core) | OS detectors & CLI | `sysinfo` process tree scanning, bundled `rusqlite` SQLite WAL readers, incremental JSONL tailing, EN/PT-BR i18n, integration tests |
| [`crates/agent-studio`](crates/agent-studio) | 16-bit scene engine | Pure RGBA CPU canvas (`176x68` native), nearest-neighbor integer scaling, Y-sorted 4-layer depth, `StudioSim` |
| [`crates/agent-app`](crates/agent-app) | Native GUI + exporters | `iced 0.14` (`wgpu` / `tiny-skia`), `Live` / `History` / `Settings` views, live EN/PT-BR toggle, `--snapshot-demo` and frame exporters |
| [`packaging/`](packaging) & [`.github/`](.github) | CI and packaging | Cross-platform CI (`ubuntu-latest`, `macos-latest`, `windows-latest` with release smoke tests) and a `cargo-packager` release workflow for `v*` tags (used for `v0.1.0`) |
| [`scripts/generate_media.py`](scripts/generate_media.py) | Reproducible visuals | Generates all mascot thumbnails, raw PNGs, animated GIFs, social preview, and HD MP4 video directly from the release binary |

---

## CLI Telemetry Mode (`agent-core-cli`)

Export structured JSON telemetry for `Waybar`, `tmux`, Polybar, KDE Plasma widgets, or custom automation scripts:

```bash
agent-core-cli --lang en
agent-core-cli --lang pt-BR
```

## Configuration (`config.toml`)

Settings persist automatically in your OS config folder:

- **Windows:** `%APPDATA%\agent-studio\config.toml`
- **macOS:** `~/Library/Application Support/agent-studio/config.toml`
- **Linux / BSD:** `~/.config/agent-studio/config.toml`

You can disable built-in adapters, change refresh intervals, set language preferences (`EN` / `PT-BR`), or register custom local CLI process rules. The window mode (`window_layer`: `desktop`, `normal` or `on-top`), the saved position and size (`[window_geometry]`) and `start_with_system` are stored here too. To put the widget back in its default spot, close it and delete the `[window_geometry]` section.

---

## Development & Verification

```bash
# Formatting, strict Clippy lints, and all unit/integration tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Regenerate authentic screenshots, GIFs, mascot thumbnails, and HD MP4 video (Python 3 + Pillow + ffmpeg)
cargo build --release --workspace
python3 scripts/generate_media.py
```

---

## How This Project Was Built

This project started as a personal desktop tool to eliminate false positives while monitoring several local AI coding agents at once. It was developed through **AI-assisted engineering**: defining strict deterministic state rules, pixel-art geometry invariants, anti-overlap corridor navigation, and automated verification through unit tests, integration tests, and frame-by-frame visual inspection.

## Roadmap

- [x] Publish first tagged `v0.1.0` binary installers (`.exe`, `.msi`, `.dmg`, `.deb`, `.AppImage`)
- [x] Fill in the Homebrew Cask checksum after the first release
- [x] Desktop widget mode on Windows (stays on the desktop, draggable, starts with Windows)
- [ ] Optional system tray integration and compact always-on-top mini mode
- [ ] Additional IDE/CLI agent adapters requested by the community
- [ ] Selectable studio themes and desk customization

## Contributing, Security & License

- Contributions & new agent adapters: [CONTRIBUTING.md](CONTRIBUTING.md)
- Community expectations: [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)
- Local-only security model & private reporting: [SECURITY.md](SECURITY.md)
- Architecture & pixel-art spec: [DESIGN.md](DESIGN.md)
- Release history: [CHANGELOG.md](CHANGELOG.md)

Licensed under the **Apache License 2.0**. See [LICENSE](LICENSE).
