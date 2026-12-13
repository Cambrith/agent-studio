# Packaging Guide (Windows)

AgentStudio is officially supported on **Windows 11** and **Windows 10** (same build). Official Linux support is planned for a future release; macOS support is under evaluation. Until then, only Windows packages are built, tested and released.

## Why Pure Rust (`iced` + `wgpu`) Simplifies Distribution

AgentStudio does not bundle Chromium or a WebView. The release is a single self-contained executable with bundled SQLite (`rusqlite` `bundled` feature), plus `agent-core-cli.exe`.

## Release Pipeline (`.github/workflows/release.yml`)

Pushing a version tag (e.g. `git tag v0.2.0 && git push origin v0.2.0`) runs on `windows-latest` and attaches, to a draft release:
1. `agent-studio_<version>_x64-setup.exe` (NSIS, per-user, recommended)
2. `agent-studio_<version>_x64_en-US.msi` (WiX, per-machine, needs administrator rights)
3. `agent-studio-<tag>-windows-x86_64.zip` (portable)
4. `SHA256SUMS-windows-x86_64.txt`

The workflow creates a draft release; a maintainer reviews it and publishes it.

The NSIS installer uses `packaging/windows/installer.nsi`, a copy of the cargo-packager 0.11.8 template whose uninstaller also removes the "Start with Windows" registry value.

Local check: `cargo install cargo-packager --version 0.11.8 --locked`, then `cargo packager --release --formats nsis`.

## Package Managers Worth Integrating

| Ecosystem | Mechanism | Priority | Notes |
|---|---|---|---|
| **GitHub Releases** | `cargo-packager` + `softprops/action-gh-release` | Essential | Already in place. |
| **Windows Winget** | `microsoft/winget-pkgs` + `winget-create` | Medium | Automate PRs on each release once installer URLs stabilize. |

## Code Signing

Without an Authenticode certificate (or Azure Trusted Signing), Windows SmartScreen can show "Windows protected your PC" with "Unknown publisher" on first run. Worth adding once the project grows; until then the README explains how to check the `SHA256SUMS` file.