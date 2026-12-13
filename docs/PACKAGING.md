# Universal GitHub Packaging Guide

This document summarizes the recommended strategy for distributing **Agent Studio** across Windows, macOS, Linux distributions, and BSD from a single GitHub repository.

## Why Pure Rust (`iced` + `wgpu`/`tiny-skia`) Simplifies Distribution

Unlike Electron or Tauri apps, `agent-studio` does **not** bundle Chromium or require `webkit2gtk-4.1` on Linux:
- **Linux:** Only `libxkbcommon` and `wayland-client` (or X11) are needed at runtime. No hour-long WebKit compilation on Gentoo, no DMA-BUF/NVIDIA WebView crashes on Wayland.
- **Windows & macOS:** Single self-contained binary (~8 to 12 MB stripped), with bundled SQLite (`rusqlite` `bundled` feature).

## Release Pipeline (`.github/workflows/release.yml`)

Pushing a version tag (e.g. `git tag v0.1.0 && git push origin v0.1.0`) builds and attaches, to a draft release:
1. **Debian / Ubuntu / Mint / Pop!_OS:** `.deb`
2. **Universal Linux:** `.AppImage` + `.tar.gz`
3. **Windows:** `.msi` (WiX) + `.exe` (NSIS) + `.zip`
4. **macOS:** Universal `.dmg` (`aarch64` Apple Silicon + `x86_64` Intel) + `.tar.gz`
5. **Checksums:** `SHA256SUMS-*.txt` for every platform.

`v0.1.0` was the first release built this way: [Releases](https://github.com/Cambrith/agent-studio/releases/latest). The workflow creates a draft release; a maintainer reviews it and publishes it. `cargo-packager` (pinned to 0.11.8 in CI) has no `.rpm` format; Fedora and RHEL users can use the `.AppImage` or build from source.

Local check on Linux: `cargo install cargo-packager --version 0.11.8 --locked`, then `cargo packager --release --formats deb,appimage`. If the AppImage step fails with an `AppRun` permission error, run `chmod 755 ~/.cache/.cargo-packager/AppImage/*` and package again (the release workflow does the same).

## Package Managers Worth Integrating

| Ecosystem | Format / Mechanism | Priority | Notes |
|---|---|---|---|
| **GitHub Releases** | `cargo-packager` + `softprops/action-gh-release` | Essential (Day 1) | Covers 90% of users out of the box. |
| **Arch Linux (AUR)** | `packaging/arch/PKGBUILD` | High | Publish `agent-studio` (from source) or `agent-studio-bin` (from AppImage/tarball). |
| **Gentoo** | `packaging/gentoo/agent-studio-0.1.0.ebuild` | High | Uses `cargo.eclass`; host in a personal Gentoo overlay. |
| **macOS Homebrew** | `packaging/homebrew/agent-studio.rb` | Medium | Create a `homebrew-tap` repo (`brew install --cask cambrith/tap/agent-studio`). |
| **Windows Winget** | `microsoft/winget-pkgs` + `winget-create` | Medium | Automate PRs on each release once installer URLs stabilize. |
| **FreeBSD Ports** | `packaging/freebsd/Makefile` | Best-effort | `USES=cargo` builds cleanly from source tarball. |

## Code Signing & Trust (When Ready for Broad Public Adoption)

- **Windows SmartScreen:** Without an EV/OV Authenticode certificate (or Azure Trusted Signing), Windows displays an "Unknown publisher" prompt on first run. Worth adding once the project grows.
- **macOS Gatekeeper:** Unsigned `.dmg` files require right-click -> Open (or `xattr -cr`). Adding an Apple Developer ID certificate + `notarytool` in CI removes this warning.
- **Linux:** `.deb`, `.rpm`, and source packages (`PKGBUILD`, `ebuild`) do not trigger OS Gatekeeper prompts; publishing `SHA256SUMS.txt` provides integrity verification.
