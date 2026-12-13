<div align="center">

# AgentStudio

**English** | [Português (Brasil)](README.pt-BR.md)

**Lightweight desktop widget and 16-bit pixel-art studio for local AI coding agents. Deterministic monitoring from real local session signals (JSONL, SQLite, file locks), without CPU guesswork.**

[![CI](https://github.com/Cambrith/agent-studio/actions/workflows/ci.yml/badge.svg)](https://github.com/Cambrith/agent-studio/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2011%20%7C%2010-0078D4.svg)](#platform-support)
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
- **Detector regression tests:** [`crates/agent-core/tests/detector_tests.rs`](crates/agent-core/tests/detector_tests.rs) has 6 integration tests that build real fixture files (SQLite databases, JSONL transcripts, session files) and check each adapter: stale Antigravity titles never leak as active work, Claude CLI and Desktop coexist and an interrupt clears state, Codex ignores its app server, Cursor CLI and IDE do not report finished turns as active, and Copilot detects approval waits and turn ends. [`crates/agent-studio/tests/studio_tests.rs`](crates/agent-studio/tests/studio_tests.rs) adds 6 tests for desk order, station locks, and rendering. All 12 run on every push in CI on Windows.
- **Bilingual UI & headless CLI:** Built as a pure-Rust native workspace (English and Brazilian Portuguese, switchable live in Settings) alongside `agent-core-cli` for JSON integrations (scripts, status bars, Rainmeter skins).

---

## Meet the 5 Agents

Each approved coding agent occupies a **reserved fixed desk** (left to right) and follows a calm, clean studio routine with exclusive station locks so sprites never stack on top of each other:

| Mascot | Desk | Agent | Signal Detected | Calm Idle Routine |
|---|---|---|---|---|
| <img src="assets/mascots/claude.png" width="38" alt="Claude pixel mascot" /> | **Desk 1** | **Claude** *(Code & Desktop)* | `~/.claude/sessions/<pid>.json` + `.jsonl` | Sketches at desk (`Sketch`), sips coffee (`Sip`), reads bookshelf (`Read`), ponders on the rug (`Ponder`), gazes out window (`Look`) |
| <img src="assets/mascots/antigravity.png" width="38" alt="Antigravity pixel mascot" /> | **Desk 2** | **Antigravity** | `conversation_summaries.db` + presence locks + transcripts | Floats above the floor (`Hover`), circles its desk (`Orbit`), looks out the window (`Stargaze`), waters plant (`Water`) |
| <img src="assets/mascots/codex.png" width="38" alt="Codex pixel mascot" /> | **Desk 3** | **Codex** *(CLI / App / Ext)* | `~/.codex/sessions` rollouts + `state_5.sqlite` | Runs cascading compiles (`Compile`), naps at desk (`Nap`), stretches (`Stretch`), scans the manuals (`ScanShelf`) |
| <img src="assets/mascots/cursor.png" width="38" alt="Cursor pixel mascot" /> | **Desk 4** | **Cursor** *(App & Agent CLI)* | Process tree (`cursor`, `cursor-agent`, `agent`) + transcripts | Clean two-eyed mascot; dashes across the rug (`DashPace`), looks around the room (`LaserScan`), reads bookshelf (`Read`), sips coffee (`Sip`) |
| <img src="assets/mascots/copilot.png" width="38" alt="GitHub Copilot pixel mascot" /> | **Desk 5** | **GitHub Copilot** *(Desktop & CLI)* | `~/.copilot/session-state/*/events.jsonl` + `workspace.yaml` | Monochrome aviator palette matched to the official logo; radar sweeps (`RadarPing`), dances (`Dance`), cheers (`Cheer`), waters plant (`Water`) |

---

## Visual Tour

### Active Coding Telemetry vs. Calm Idle Routines

| Active Turn Telemetry | Calm Non-Overlapping Idle Stations |
|---|---|
| ![Active agent desks in AgentStudio](assets/studio-active.png) | ![Idle stations with clean sprite spacing](assets/studio-idle.png) |

### Organic Studio Choreography (Animated GIF)

![Clean idle studio routines without sprite overlap](assets/demo-idle-routines.gif)

Each actor uses an independent weighted selector (`xorshift64` in `sim.rs`) with anti-repeat memory, dual-lane corridor walking (`y=54` leftward, `y=59` rightward), and exclusive locks on all 11 floor stations. Stations next to each other are locked together, so two resting characters never stand on top of each other.

### Automatic Time-of-Day Lighting

The studio window updates automatically according to your system clock (`06:00-11:59`, `12:00-16:59`, `17:00-19:59`, `20:00-05:59`):

| Morning (`06:00-11:59`) | Afternoon (`12:00-16:59`) | Dusk (`17:00-19:59`) | Night (`20:00-05:59`) |
|---|---|---|---|
| ![Morning sky window](assets/day-morning.png) | ![Afternoon sky window](assets/day-afternoon.png) | ![Dusk sunset window](assets/day-dusk.png) | ![Night moon and stars window](assets/day-night.png) |

---

## Installation Guide

### Platform Support

AgentStudio is officially supported on Windows.

| Platform | Status |
|---|---|
| **Windows 11** (x64) | Officially supported. Every change is built and tested on Windows in CI ([`ci.yml`](.github/workflows/ci.yml)) |
| **Windows 10** (x64) | Supported. Uses the same build and installers as Windows 11 |

**Future platforms:** official Linux support is planned for a future release. macOS support is being evaluated; it has not been confirmed yet and will be announced here if it is. Feedback and platform requests are welcome in [Issues](https://github.com/Cambrith/agent-studio/issues).

### Download (prebuilt installers)

**[Download the latest release](https://github.com/Cambrith/agent-studio/releases/latest)**. The files are built by the release workflow ([`release.yml`](.github/workflows/release.yml)) on GitHub Actions:

| File | What it is |
|---|---|
| `agent-studio_<version>_x64-setup.exe` | **Recommended.** Installs for your user only, needs no administrator rights |
| `agent-studio_<version>_x64_en-US.msi` | Installs for every user on the PC, asks for administrator rights |
| `agent-studio-<version>-windows-x86_64.zip` | Portable: unzip and run `agent-studio.exe` |
| `SHA256SUMS-windows-x86_64.txt` | Checksums to verify the downloads |

#### The installers are not signed

AgentStudio has no paid code signing certificate yet, so Windows may warn you on first launch. This is expected for unsigned open source apps. Before you allow it, check that the file came from this repository's Releases page and that its checksum matches the line in `SHA256SUMS-windows-x86_64.txt`:

```powershell
Get-FileHash .\agent-studio_<version>_x64-setup.exe -Algorithm SHA256
```

- **SmartScreen:** if a blue "Windows protected your PC" window appears, click **More info**, confirm the publisher line says "Unknown publisher" and the file name is the one you downloaded, then click **Run anyway**.

### Using the widget on Windows

When the installer finishes, leave **Run AgentStudio** checked and click **Finish**. AgentStudio opens as a widget on your desktop, in the top right corner:

- **It lives on the desktop.** It stays behind your other windows, it stays visible when you press `Win+D` or click **Show desktop**, and it has no taskbar button. It checks every two seconds that it is still on the desktop, so Explorer restarts and animated wallpaper apps (such as Lively Wallpaper) do not hide it.
- **Move it:** hold the widget anywhere outside its buttons and drag it to any spot on your desktop. **Resize it:** drag the grip in the bottom right corner. Position and size are saved for the next start.
- **Minimal layout:** one slim row at the top holds the **Studio** and **History** tabs on the left and the status, the settings icon (three sliders) and `×` on the right. Below it, the studio sits in its own frame, and under it a separate list shows each agent that is working, one line each with its mascot, so they all show without scrolling. Click a line to see details such as the checklist and the resume command. When nobody is working, the Studio tab shows only the studio; past sessions, with each agent's mascot, are in the **History** tab.
- **Settings:** click the settings icon (three sliders) in the top right corner; click it again to go back. Settings are saved automatically.
- **Language:** in **Settings > Language**, choose **English** or **Português (BR)**. **Auto** follows the Windows display language. These are the two languages supported for now.
- **Close it:** click the `×` in the top right corner. Open it again from the Start menu or the desktop shortcut. Opening it while it is already running does not start a second copy.
- **Starts with Windows:** on by default, so the widget is back a few seconds after you sign in, in the same spot and at the same size you left it. AgentStudio registers a sign-in task in Task Scheduler (per user, no administrator rights), so it does not wait in line behind the other startup apps. Turn it off in **Settings > Start with Windows**.
- **Prefer a normal window?** In **Settings > Window**, pick **Normal** (title bar and taskbar button) or **Always on top**.
- **Uninstall:** **Settings > Apps > Installed apps > AgentStudio > Uninstall**. The uninstaller closes the widget, removes the startup entry, and offers to delete your settings (`%APPDATA%\agent-studio`).

### Build from source

Follow the steps in order on Windows 11 or 10.

#### Windows 11 / 10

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

<details>
<summary><strong>Troubleshooting First Run</strong></summary>

- **Verify Rust version:** Run `rustc --version` and make sure it is `1.88.0` or newer (`rustup update stable` updates it).
- **Check headless JSON output:** Run `.\target\release\agent-core-cli.exe --lang en` to inspect detected sessions directly in your terminal.
- **No GPU acceleration (VM or remote desktop):** `iced` automatically falls back to `tiny-skia` software rendering with no manual flags needed.

</details>

See [docs/PACKAGING.md](docs/PACKAGING.md) for maintainer packaging details.

---

## Architecture & Engineering Highlights

```mermaid
flowchart LR
    S["Local Signals\nOS Processes · SQLite · JSONL · Locks"] --> Core["agent-core\nDeterministic Detector + CLI"]
    Core --> Studio["agent-studio\n176x68 Pixel Engine & Sim"]
    Core --> CLI["agent-core-cli\nJSON Telemetry (scripts / status bars)"]
    Studio --> App["agent-app\nNative iced 0.14 Desktop UI"]
    Core --> App
```

### Workspace Crates

| Crate / Path | Responsibility | Key Engineering Details |
|---|---|---|
| [`crates/agent-core`](crates/agent-core) | OS detectors & CLI | `sysinfo` process tree scanning, bundled `rusqlite` SQLite WAL readers, incremental JSONL tailing, EN/PT-BR i18n, integration tests |
| [`crates/agent-studio`](crates/agent-studio) | 16-bit scene engine | Pure RGBA CPU canvas (`176x68` native), nearest-neighbor integer scaling, Y-sorted 4-layer depth, `StudioSim` |
| [`crates/agent-app`](crates/agent-app) | Native GUI + exporters | `iced 0.14` (`wgpu` / `tiny-skia`), `Studio` / `History` tabs and a `Settings` view behind the sliders icon, live EN/PT-BR switch, `--snapshot-demo` and frame exporters |
| [`packaging/`](packaging) & [`.github/`](.github) | CI and packaging | Windows CI (`windows-latest` with release smoke tests), the NSIS installer template, and a `cargo-packager` release workflow for `v*` tags |
| [`scripts/generate_media.py`](scripts/generate_media.py) | Reproducible visuals | Generates all mascot thumbnails, raw PNGs, animated GIFs, social preview, and HD MP4 video directly from the release binary |

---

## CLI Telemetry Mode (`agent-core-cli`)

Export structured JSON telemetry for status bars, Rainmeter skins, or custom PowerShell automation scripts:

```powershell
agent-core-cli --lang en
agent-core-cli --lang pt-BR
```

## Configuration (`config.toml`)

Settings persist automatically in:

`%APPDATA%\agent-studio\config.toml`

You can disable built-in adapters, change refresh intervals, set language preferences (`EN` / `PT-BR`), or register custom local CLI process rules. The window mode (`window_layer`: `desktop`, `normal` or `on-top`), the saved position and size (`[window_geometry]`) and `start_with_system` are stored here too. To put the widget back in its default spot, close it and delete the `[window_geometry]` section.

---

## Development & Verification

```powershell
# Formatting, strict Clippy lints, and all unit/integration tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Regenerate authentic screenshots, GIFs, mascot thumbnails, and HD MP4 video (Python 3 + Pillow + ffmpeg)
cargo build --release --workspace
python scripts/generate_media.py
```

---

## How This Project Was Built

This project started as a personal desktop tool to eliminate false positives while monitoring several local AI coding agents at once. It was developed through **AI-assisted engineering**: defining strict deterministic state rules, pixel-art geometry invariants, anti-overlap corridor navigation, and automated verification through unit tests, integration tests, and frame-by-frame visual inspection.

## Roadmap

- [x] Publish first tagged `v0.1.0` binary installers
- [x] Desktop widget mode on Windows (stays on the desktop, draggable, starts with Windows)
- [ ] Official Linux support
- [ ] macOS support (under evaluation)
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
