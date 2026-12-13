# Agent Studio

**English** | [Português (Brasil)](README.pt-BR.md)

A lightweight, cross-platform desktop widget and **16-bit pixel-art studio** that monitors your local AI coding agents in real time — with **zero false positives**.

![Pixel-art studio preview](assets/preview-studio.png)

## Why Agent Studio?

- **Truthful, deterministic detection:** Never guesses activity from Electron CPU spikes or stale file timestamps. Distinguishes **Editing**, **Reading**, **Running**, **Thinking**, **Waiting for your input**, and **Ready (Idle)**.
- **Never leaks old tasks as active:** When an agent is idle, it clearly says *Ready · waiting for prompt*. Previous conversations live strictly in the **History** tab.
- **Layered 2D pixel-art studio:** `176×68` native canvas scaled at an exact `2×` nearest-neighbor integer ratio (`352×136`, zero cropping). Includes time-of-day window lighting, Y-sorted depth, contact shadows, dual-lane crossing (agents pass cleanly without tangling), exclusive spot locks (coffee, window, bookshelf, plant), and accurate directional facing.
- **Bilingual UI (`EN` / `PT-BR`):** Auto-detects your system language and lets you toggle between English and Brazilian Portuguese with one click.
- **Universal & lightweight:** Built in pure Rust (`iced` + `sysinfo` + bundled SQLite). Runs natively on **Linux** (`.deb`, `.rpm`, `.AppImage`, Arch, Gentoo), **Windows**, **macOS**, and **BSD** without Chromium or WebKitGTK.

---

## Supported Agents

| Agent | Signal Used | Extra Features |
|---|---|---|
| **Claude Code & Claude Desktop** | `~/.claude/sessions/<pid>.json` + `.jsonl` | Tool actions, subagents, TodoWrite checklist, `claude --resume` copy |
| **Antigravity** | `conversation_summaries.db` + presence locks + transcripts | Multi-conversation support, live steps, strict `RUNNING` vs `IDLE` state |
| **Codex (CLI / App / Extension)** | `~/.codex/sessions` rollouts + `state_5.sqlite` | `task_started` / `task_complete` / approval wait, ignores `app-server` |
| **Cursor (IDE & Agent CLI)** | Process + `~/.cursor/chats` metadata | Coexists cleanly with IDE & CLI |
| **GitHub Copilot** | `~/.copilot/session-state/*/events.jsonl` | Tool calls, permission requests, turn end |
| **Gemini CLI** | `~/.gemini/tmp/*/chats/*.jsonl` | Structured message turn tracking |
| **Windsurf, DeepSeek, Aider, OpenCode, Cline, Goose, Qwen, Kiro, Mistral, Nod** | Process & session adapters | Clean open/ready detection |
| **Custom Local Agents** | Optional rules in `config.toml` | Process + Unix socket JSON state support |

---

## Installation

### Option 1: Prebuilt Packages (GitHub Releases)

Download the latest release for your OS from the **Releases** page:

- **Windows:** Run the `.msi` or `.exe` installer (or extract the portable `.zip`).
- **macOS (Apple Silicon & Intel):** Open the universal `.dmg` and drag **Agent Studio** into `Applications`.
- **Debian / Ubuntu / Linux Mint / Pop!_OS:**
  ```bash
  sudo apt install ./agent-studio_*_amd64.deb
  ```
- **Fedora / RHEL / openSUSE:**
  ```bash
  sudo dnf install ./agent-studio-*.x86_64.rpm
  ```
- **Any Linux Distro (AppImage):**
  ```bash
  chmod +x Agent-Studio-*.AppImage
  ./Agent-Studio-*.AppImage
  ```

### Option 2: Distribution Recipes

- **Arch Linux (`makepkg` / AUR):**
  ```bash
  cd packaging/arch
  makepkg -si
  ```
- **Gentoo Linux (`ebuild`):**
  Copy [`packaging/gentoo/agent-studio-0.1.0.ebuild`](packaging/gentoo/agent-studio-0.1.0.ebuild) to your local overlay (`app-misc/agent-studio`), generate the manifest with `ebuild ... manifest`, and `emerge app-misc/agent-studio`.
- **FreeBSD:**
  See [`packaging/freebsd/Makefile`](packaging/freebsd/Makefile) (`USES=cargo`).

### Option 3: Build from Source (Works on Linux, macOS, Windows & BSD)

**Prerequisites:** [Rust toolchain](https://rustup.rs/) (`rustc >= 1.88`). On Linux/BSD, ensure `pkg-config`, `libxkbcommon-dev` (or `x11-libs/libxkbcommon`), and Wayland/X11 client dev headers are installed.

```bash
git clone https://github.com/Cambrith/agent-studio.git
cd agent-studio
cargo build --release --workspace
```

Run the desktop widget:

```bash
./target/release/agent-studio
```

Or install both binaries (`agent-studio` and `agent-core-cli`) into `~/.cargo/bin`:

```bash
cargo install --path crates/agent-app
cargo install --path crates/agent-core
```

---

## CLI Mode (`agent-core-cli`)

Need JSON telemetry for your own bar, tmux, Waybar, or KDE Plasma widget?

```bash
agent-core-cli --lang en
agent-core-cli --lang pt-BR
```

## Configuration

Settings are saved automatically in your OS config directory:
- **Linux / BSD:** `~/.config/agent-studio/config.toml`
- **macOS:** `~/Library/Application Support/agent-studio/config.toml`
- **Windows:** `%APPDATA%\agent-studio\config.toml`

You can also disable specific agents or register custom local agents in `config.toml`.

## Contributing & Packaging

- See [CONTRIBUTING.md](CONTRIBUTING.md) to add new agent adapters or pixel-art mascots.
- See [docs/PACKAGING.md](docs/PACKAGING.md) for CI/CD release and package manager automation details.

## License

Licensed under the **Apache License 2.0**. See [LICENSE](LICENSE) for details.
