<div align="center">

# AgentStudio

[English](README.md) | **Português (Brasil)**

Widget leve e multiplataforma com estúdio pixel-art 16-bit que monitora agentes de IA locais de forma determinística, sem falsos positivos.

[![CI](https://github.com/Cambrith/agent-studio/actions/workflows/ci.yml/badge.svg)](https://github.com/Cambrith/agent-studio/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Linux%20%7C%20macOS%20%7C%20Windows%20%7C%20BSD-slate.svg)](#instalação)
[![Rust](https://img.shields.io/badge/Rust-1.88%2B-orange.svg)](https://www.rust-lang.org/)

<br />

![Demonstração animada do estúdio pixel-art AgentStudio](assets/demo-studio.gif)

</div>

---

## Principais Recursos

- **Detecção determinística:** Lê árvore de processos (`sysinfo` filtrando threads do SO), bancos SQLite WAL, logs de turno JSONL e travas de arquivo em vez de chutar atividade por pico de CPU.
- **Sem vazamento de tarefas antigas:** Agentes ociosos mostram claramente **Pronto · aguardando pedido**. Conversas anteriores ficam isoladas na aba **Histórico**.
- **Motor pixel-art `176x68`:** Escala inteira exata (`2x` = `352x136`), janela sincronizada com o horário do dia, ordenação por profundidade em 4 camadas, corredor de duas faixas para evitar sobreposição de sprites, trava exclusiva de pontos de interesse (café, janela, estante, planta) e orientação direcional correta.
- **Animações únicas por agente e rotinas orgânicas:** Cada um dos 5 agentes possui animações próprias no sprite, locomoção distinta (`Trot`, levitação `ZeroG`, `Float`, rastro rápido `Dash`, `Bounce`) e ações exclusivas (`Sketch`/`Ponder`, `Hover`/`Orbit`/`Stargaze`, `Compile`/`ScanShelf`, `DashPace`/`LaserScan`, `RadarPing`/`Cheer`) agendadas organicamente sem repetições engessadas.
- **Interface bilíngue (`PT-BR` / `EN`):** Detecta o idioma do sistema automaticamente e permite alternar em tempo real no cabeçalho ou em Ajustes.
- **Binário nativo em Rust puro:** Construído com `iced` (`wgpu` / fallback via software `tiny-skia`) e SQLite embutido. Roda em Linux, macOS, Windows e BSD sem Chromium nem WebKitGTK.

---

## Agentes Suportados (5 Mesas Fixas)

| Mesa | Agente | Sinal Real Monitorado | Recursos Extras |
|---|---|---|---|
| **1 (Esq.)** | **Claude (Code e Desktop)** | `~/.claude/sessions/<pid>.json` + `.jsonl` | Ações de ferramentas, contagem de subagentes, checklist `TodoWrite`, cópia de `claude --resume` |
| **2** | **Antigravity** | `conversation_summaries.db` + locks de presença + transcripts | Múltiplas conversas, etapas ao vivo, separação estrita entre ativo e ocioso |
| **3** | **Codex (CLI / App / Extensão)** | Rollouts em `~/.codex/sessions` + `state_5.sqlite` | Marcadores `task_started` / `task_complete`, espera por aprovação, filtra `app-server` |
| **4** | **Cursor (App Oficial e Agent CLI)** | Processos (`cursor`, `cursor-agent`, `agent`) + `agent-transcripts/*.jsonl` + `chats/*/meta.json` | Leitura de turnos (`Write`, `Shell`, `Read`), reset em `turn_ended`, cópia de `cursor-agent --resume` |
| **5 (Dir.)** | **GitHub Copilot (Desktop e CLI)** | `~/.copilot/session-state/*/events.jsonl` + `workspace.yaml` | Estado de execução de ferramentas, espera por aprovação e reset ao encerrar sessão |
| — | **Agentes Locais Personalizados (opcional)** | Regras do usuário no `config.toml` | Nomes de processo personalizados e telemetria JSON por socket Unix |

---

## Arquitetura

```mermaid
flowchart LR
    S["Sinais Locais\nProcessos · SQLite · JSONL · Locks"] --> Core["agent-core\nDetector Determinístico"]
    Core --> Studio["agent-studio\nMotor Pixel-Art 176x68"]
    Core --> CLI["agent-core-cli\nSaída JSON (Waybar / tmux)"]
    Studio --> App["agent-app\nInterface Nativa iced 0.14"]
    Core --> App
```

### Por que Rust Puro?

- **Consumo previsível:** Sem motor de navegador embutido, runtime Node ou sobrecarga de memória Electron rodando em segundo plano.
- **Portabilidade real:** Leitura de processos (`sysinfo`), SQLite embutido (`rusqlite`), travas de arquivo (`fs4`) e renderização (`iced`) compilam nativamente em Linux, macOS, Windows e BSD.
- **Reuso headless:** O `agent-core` é independente da interface gráfica, permitindo que barras de status (`agent-core-cli`) e widgets externos consumam exatamente o mesmo estado.

---

## Instalação

### Compilar do Código-Fonte (Recomendado Agora)

Funciona em **Linux, macOS, Windows e BSD** com [Rust 1.88+](https://rustup.rs/).

No Linux/BSD, instale os cabeçalhos de janela antes de compilar:
- **Debian / Ubuntu:** `sudo apt install pkg-config libxkbcommon-dev libwayland-dev`
- **Fedora:** `sudo dnf install pkgconf-pkg-config libxkbcommon-devel wayland-devel`
- **Arch Linux:** `sudo pacman -S pkgconf libxkbcommon wayland`

Clone, compile e execute:

```bash
git clone https://github.com/Cambrith/agent-studio.git
cd agent-studio
cargo build --release --workspace
./target/release/agent-studio
```

Ou instale ambos os binários (`agent-studio` e `agent-core-cli`) em `~/.cargo/bin`:

```bash
cargo install --path crates/agent-app
cargo install --path crates/agent-core
```

### Instaladores Prontos e Receitas de Distribuição

Tags de versão (`v*`) disparam [`.github/workflows/release.yml`](.github/workflows/release.yml) para empacotar `.deb`, `.rpm`, `.AppImage`, `.dmg` universal (macOS) e instaladores `.msi`/`.exe` (Windows) na aba **Releases**.

Receitas incluídas no repositório:
- **Arch Linux (`makepkg` / AUR):** [`packaging/arch/PKGBUILD`](packaging/arch/PKGBUILD)
- **Gentoo Linux (`ebuild`):** [`packaging/gentoo/agent-studio-0.1.0.ebuild`](packaging/gentoo/agent-studio-0.1.0.ebuild)
- **FreeBSD (`USES=cargo`):** [`packaging/freebsd/Makefile`](packaging/freebsd/Makefile)
- **macOS Homebrew Cask:** [`packaging/homebrew/agent-studio.rb`](packaging/homebrew/agent-studio.rb)

Veja [docs/PACKAGING.md](docs/PACKAGING.md) para detalhes técnicos do empacotamento.

---

## Modo CLI (`agent-core-cli`)

Exporte telemetria JSON estruturada para `Waybar`, `tmux`, Polybar, widgets do KDE Plasma ou scripts próprios:

```bash
agent-core-cli --lang pt-BR
agent-core-cli --lang en
```

## Configuração

As preferências são salvas automaticamente no diretório de configuração do sistema:

- **Linux / BSD:** `~/.config/agent-studio/config.toml`
- **macOS:** `~/Library/Application Support/agent-studio/config.toml`
- **Windows:** `%APPDATA%\agent-studio\config.toml`

No `config.toml`, você pode desativar adaptadores, ajustar intervalo de atualização, definir idioma padrão ou registrar agentes locais personalizados.

---

## Como Este Projeto Foi Construído

Este projeto nasceu como uma ferramenta pessoal para eliminar falsos positivos ao monitorar vários agentes de IA ao mesmo tempo. Ele foi desenvolvido com **engenharia assistida por IA**: definição clara do problema, arquitetura de estados determinísticos, restrições de geometria pixel-art e revisão contínua apoiada por testes unitários, testes de integração e inspeção visual quadro a quadro.

---

## Roadmap

- [ ] Publicar a primeira release tagueada `v0.1.0` com binários prontos (`.deb`, `.rpm`, `.AppImage`, `.dmg`, `.msi`)
- [ ] Ícone opcional na bandeja do sistema e modo compacto sempre no topo
- [ ] Novos adaptadores de agentes de IDE/CLI pedidos pela comunidade
- [ ] Paletas selecionáveis de estúdio e pacotes extras de mascotes pixel-art

---

## Contribuição, Segurança e Licença

- Contribuições e novos adaptadores: [CONTRIBUTING.md](CONTRIBUTING.md)
- Código de conduta: [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)
- Modelo local-only e reporte de vulnerabilidades: [SECURITY.md](SECURITY.md)
- Arquitetura e coordenadas pixel-art: [DESIGN.md](DESIGN.md)
- Histórico de versões: [CHANGELOG.md](CHANGELOG.md)

Distribuído sob a licença **Apache 2.0**. Veja [LICENSE](LICENSE).
