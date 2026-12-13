<div align="center">

# AgentStudio

[English](README.md) | **Português (Brasil)**

**Widget de área de trabalho leve, multiplataforma e com estúdio pixel-art 16-bit que monitora agentes de IA locais de forma determinística — sem falsos positivos.**

[![CI](https://github.com/Cambrith/agent-studio/actions/workflows/ci.yml/badge.svg)](https://github.com/Cambrith/agent-studio/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Linux%20%7C%20macOS%20%7C%20Windows%20%7C%20BSD-slate.svg)](#pré-requisitos-e-instalação)
[![Rust](https://img.shields.io/badge/Rust-1.88%2B-orange.svg)](https://www.rust-lang.org/)

[Instalação Rápida](#pré-requisitos-e-instalação) · [Os 5 Agentes](#conheça-os-5-agentes) · [Tour Visual](#tour-visual) · [Arquitetura](#arquitetura-e-destaques-de-engenharia) · [Modo CLI](#modo-cli-agent-core-cli)

<br />

![Demonstração animada do estúdio pixel-art AgentStudio](assets/demo-studio.gif)

<sub>🎬 <a href="assets/demo-studio.mp4"><strong>Assistir Demo em Vídeo HD MP4 (1056×416)</strong></a> · Renderização real do motor nativo em escala inteira exata</sub>

</div>

---

## Por que o AgentStudio?

A maioria dos monitores de agentes de IA "adivinha" se o agente está trabalhando olhando picos de CPU ou títulos de janela Electron — gerando **falsos positivos** constantes sempre que um servidor de linguagem indexa arquivos em segundo plano ou uma janela antiga fica aberta.

| Problema nos Monitores Comuns | Como o **AgentStudio** Resolve |
|---|---|
| **Falsos positivos** por picos de CPU ou threads do sistema | Lê sinais determinísticos reais (logs `JSONL`, bancos `SQLite` WAL, travas `fs4`) e filtra threads do kernel/SO |
| **Vazamento de tarefas antigas** quando o agente está parado | Zera estritamente para `Pronto · aguardando pedido`; conversas anteriores ficam isoladas na aba **Histórico** |
| **Animações repetitivas e engessadas** | Cada agente tem quadros próprios na spritesheet, estilo único de movimento (`Trot`, `ZeroG`, `Float`, `Dash`, `Bounce`), adereços exclusivos e rotinas ponderadas sem repetição |
| **Consumo pesado de navegador embutido** | Workspace em Rust puro (`agent-core` + `agent-studio` + `iced 0.14`) compilado nativamente para Linux, macOS, Windows e BSD |

---

## Conheça os 5 Agentes

Cada agente aprovado tem sua **mesa fixa reservada** da esquerda para a direita e personalidade visual própria em pixel art:

![Galeria dos 5 Mascotes e Mesas Reservadas do AgentStudio](assets/cast-gallery.png)

| Mesa | Agente | Sinal Real Monitorado | Locomoção e Animações Exclusivas |
|---|---|---|---|
| **1 (Esq.)** | **Claude** *(Code e Desktop)* | `~/.claude/sessions/<pid>.json` + `.jsonl` | **Trote (4 patas):** desenha em bloco terracota (`Sketch`), pondera andando no tapete com faísca `✻` (`Ponder`), toma café (`Sip`), lê livro (`Read`) |
| **2** | **Antigravity** | `conversation_summaries.db` (SQLite) + locks de presença + transcripts | **Zero-G:** brilho ciano nos propulsores, levita com anel no chão (`Hover`), orbita partículas (`Orbit`), observa estrelas (`Stargaze`), rega a planta (`Water`) |
| **3** | **Codex** *(CLI / App / Extensão)* | Rollouts `~/.codex/sessions` + `state_5.sqlite` | **Flutuação (CRT):** cursor piscante, gotas estilo Matrix esmeralda (`Compile`), varredura laser na estante (`ScanShelf`), soneca (`Nap`) |
| **4** | **Cursor** *(App Oficial e Agent CLI)* | Árvore de processos (`cursor`, `cursor-agent`, `agent`) + `agent-transcripts/*.jsonl` + `chats/*/meta.json` | **Hyper-Dash:** rastro fantasma prateado, arranques rápidos (`DashPace`), mira wireframe laser (`LaserScan`), brilho prismático no rosto |
| **5 (Dir.)** | **GitHub Copilot** *(Desktop e CLI)* | `~/.copilot/session-state/*/events.jsonl` + `workspace.yaml` | **Bounce Monocromático:** reflexo nos óculos escuros/brancos, ondas de sonar (`RadarPing`), comemoração (`Cheer`), dança musical (`Dance`) |
| — | **Agentes Locais Extras** *(opcional)* | Regras do usuário em `config.toml` | Matchers de processo personalizados + telemetria JSON por socket Unix |

---

## Tour Visual

### Estados Ativos vs. Rotinas Orgânicas Ociosas

![Telemetria de trabalho ativa e ações exclusivas em modo ocioso](assets/showcase-states.png)

### Coreografia Sem Repetição em Movimento

![Animação das rotinas orgânicas exclusivas dos 5 agentes](assets/demo-idle-routines.gif)

<sub>Cada ator usa um seletor ponderado independente (`xorshift64` em `sim.rs`) com memória anti-repetição, durações aleatorizadas, corredor em duas faixas (`y=54` / `y=59`), trava exclusiva de estações (`Café`, `Janela`, `Estante`, `Planta`) e espaçamento mínimo de `16 px` no chão para os sprites nunca se encavalarem.</sub>

### Iluminação Sincronizada com o Horário do Dia

![Iluminação automática para Manhã, Tarde, Entardecer e Noite](assets/showcase-daycycle.png)

---

## Arquitetura e Destaques de Engenharia

> Estruturado com separação clara entre detecção determinística headless, renderização pixel-art em CPU e interface gráfica nativa multiplataforma.

```mermaid
flowchart LR
    S["Sinais Locais\nProcessos · SQLite · JSONL · Locks"] --> Core["agent-core\nDetector Determinístico + CLI"]
    Core --> Studio["agent-studio\nMotor Pixel-Art 176x68 + Sim"]
    Core --> CLI["agent-core-cli\nSaída JSON (Waybar / tmux)"]
    Studio --> App["agent-app\nInterface Nativa iced 0.14"]
    Core --> App
```

### Crates e Estrutura do Workspace

| Crate / Pasta | Responsabilidade | Destaques de Implementação |
|---|---|---|
| [`crates/agent-core`](crates/agent-core) | Detectores e CLI | Inspeção via `sysinfo`, leitura SQLite WAL embutida (`rusqlite`), tail incremental JSONL, tradução EN/PT-BR e testes de integração |
| [`crates/agent-studio`](crates/agent-studio) | Motor 16-bit | Canvas RGBA puro (`176×68` nativos), escala inteira exata, ordenação por profundidade em 4 camadas, animações customizadas por mascote |
| [`crates/agent-app`](crates/agent-app) | App desktop + exportação | `iced 0.14` (`wgpu` / fallback `tiny-skia`), abas `Ao Vivo`, `Histórico` e `Ajustes`, troca instantânea EN↔PT-BR e flags `--snapshot-demo` |
| [`packaging/`](packaging) e [`.github/`](.github) | Empacotamento universal | Matriz CI em `ubuntu-latest`, `macos-latest` e `windows-latest`, releases via `cargo-packager`, Arch, Gentoo, FreeBSD e Homebrew |
| [`scripts/generate_media.py`](scripts/generate_media.py) | Mídia reprodutível | Gera todas as imagens, GIFs, card social e vídeo HD MP4 diretamente a partir do binário compilado |

<details>
<summary><strong>Ver Árvore Completa do Repositório</strong></summary>

```text
agent-studio/
├── .github/
│   ├── workflows/ci.yml           # fmt, clippy (-D warnings), test e build no Linux/macOS/Windows
│   ├── workflows/release.yml      # Empacotamento de instaladores em tags (.deb, .rpm, .AppImage, .dmg, .msi)
│   └── ISSUE_TEMPLATE/            # Templates de bug e sugestão de novo agente
├── assets/                        # Screenshots, GIFs animados, vídeo MP4 HD, social card e ícones
├── crates/
│   ├── agent-core/                # Detectores determinísticos + agent-core-cli + detector_tests
│   ├── agent-studio/              # scene.rs, sprites.rs, sim.rs, render.rs + studio_tests
│   └── agent-app/                 # App nativo iced + exportadores de snapshots e frames
├── docs/PACKAGING.md              # Guia de empacotamento e geração de releases
├── packaging/                     # Arch PKGBUILD, Gentoo ebuild, FreeBSD Makefile, Homebrew Cask, .desktop
├── scripts/generate_media.py      # Script reprodutível para atualizar fotos, GIFs e vídeo MP4
├── CHANGELOG.md
├── CONTRIBUTING.md
├── DESIGN.md
├── LICENSE                        # Licença Apache 2.0
└── Packager.toml
```

</details>

---

## Pré-requisitos e Instalação

### 1. Pré-requisitos do Sistema

Instale o toolchain **Rust 1.88+** pelo [rustup.rs](https://rustup.rs/) e os pacotes nativos de janela do seu sistema operacional:

| Sistema Operacional | Dependências Necessárias | Comando de Instalação |
|---|---|---|
| **Debian / Ubuntu** | Compilador C, `pkg-config`, Wayland e `xkbcommon` | `sudo apt update && sudo apt install -y build-essential pkg-config libxkbcommon-dev libwayland-dev` |
| **Fedora / RHEL** | GCC, `pkgconf`, cabeçalhos Wayland e `xkbcommon` | `sudo dnf install -y gcc pkgconf-pkg-config libxkbcommon-devel wayland-devel` |
| **Arch Linux / Manjaro** | `base-devel`, `pkgconf`, `libxkbcommon`, `wayland` | `sudo pacman -S --needed base-devel pkgconf libxkbcommon wayland` |
| **Gentoo Linux** | `rust`, `pkgconf`, `libxkbcommon`, `wayland` | `sudo emerge --ask dev-util/pkgconf x11-libs/libxkbcommon dev-libs/wayland` |
| **FreeBSD** | Rust, `pkgconf`, `libxkbcommon`, `wayland` | `sudo pkg install rust pkgconf libxkbcommon wayland` |
| **macOS** | Xcode Command Line Tools | `xcode-select --install` |
| **Windows 10 / 11** | Visual Studio **Build Tools** ("Desenvolvimento para desktop com C++") | `winget install Microsoft.VisualStudio.2022.BuildTools` |

> **Conferir versão do Rust:** `rustc --version` deve exibir **1.88.0** ou superior. Se precisar atualizar, execute `rustup update stable`.

### 2. Compilar e Executar do Código-Fonte (Passo a Passo)

```bash
# 1. Clonar o repositório
git clone https://github.com/Cambrith/agent-studio.git
cd agent-studio

# 2. Compilar os binários otimizados (interface gráfica + CLI)
cargo build --release --workspace

# 3. Abrir o widget na área de trabalho
./target/release/agent-studio
```

### 3. Instalar no PATH do Sistema

Para usar `agent-studio` e `agent-core-cli` de qualquer terminal (`~/.cargo/bin`):

```bash
cargo install --path crates/agent-app
cargo install --path crates/agent-core
```

### 4. Instaladores Prontos e Receitas Nativas

- **Instaladores Prontos:** Tags de versão (`v*`) disparam [`.github/workflows/release.yml`](.github/workflows/release.yml) para empacotar `.deb`, `.rpm`, `.AppImage`, `.dmg` (macOS) e `.msi`/`.exe` (Windows) na aba **Releases**.
- **Arch Linux (`makepkg` / AUR):** [`packaging/arch/PKGBUILD`](packaging/arch/PKGBUILD)
- **Gentoo Linux (`ebuild`):** [`packaging/gentoo/agent-studio-0.1.0.ebuild`](packaging/gentoo/agent-studio-0.1.0.ebuild)
- **FreeBSD (`USES=cargo`):** [`packaging/freebsd/Makefile`](packaging/freebsd/Makefile)
- **macOS Homebrew Cask:** [`packaging/homebrew/agent-studio.rb`](packaging/homebrew/agent-studio.rb)

Veja [docs/PACKAGING.md](docs/PACKAGING.md) para detalhes de empacotamento.

<details>
<summary><strong>Solução Rápida de Problemas</strong></summary>

- **Linux (erro de link com `xkbcommon` ou `wayland`):** Confira a tabela de pré-requisitos acima e rode `cargo build --release --workspace` novamente. Em desktops sem aceleração 3D, o `iced` usa fallback automático via software (`tiny-skia`).
- **Windows (`link.exe` não encontrado):** Verifique se o pacote *"Desenvolvimento para desktop com C++"* e o SDK do Windows estão marcados no Visual Studio Installer e abra um novo terminal.
- **Nenhum agente apareceu:** Execute `./target/release/agent-core-cli --lang pt-BR` para inspecionar a saída JSON bruta e validar suas pastas locais (`~/.claude`, `~/.codex`, `~/.cursor`, `~/.copilot`, `~/.gemini/antigravity`).

</details>

---

## Modo CLI (`agent-core-cli`)

Exporte telemetria JSON estruturada para `Waybar`, `tmux`, Polybar, widgets do KDE Plasma ou scripts próprios:

```bash
agent-core-cli --lang pt-BR
agent-core-cli --lang en
```

<details>
<summary><strong>Exemplo de Saída JSON da CLI</strong></summary>

```json
{
  "ok": true,
  "agents": [
    {
      "id": "claude",
      "name": "Claude",
      "state": "edit",
      "state_label": "Editando",
      "project": "agent-studio",
      "task": "Editando crates/agent-studio/src/sprites.rs",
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

## Configuração

As preferências são salvas automaticamente no diretório de configuração do sistema:

- **Linux / BSD:** `~/.config/agent-studio/config.toml`
- **macOS:** `~/Library/Application Support/agent-studio/config.toml`
- **Windows:** `%APPDATA%\agent-studio\config.toml`

No `config.toml`, você pode desativar adaptadores, ajustar intervalo de atualização, definir idioma padrão ou registrar agentes locais personalizados.

---

## Desenvolvimento e Testes

```bash
# Formatação, Clippy rigoroso e todas as suítes de testes
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Regenerar todas as fotos, GIFs animados e vídeo MP4 HD (requer Python 3 + Pillow + ffmpeg)
cargo build --release --workspace
python3 scripts/generate_media.py
```

---

## Como Este Projeto Foi Construído

Este projeto nasceu como uma ferramenta pessoal para eliminar falsos positivos ao monitorar vários agentes de IA ao mesmo tempo. Ele foi desenvolvido com **engenharia assistida por IA**: definição clara dos contratos de estado, restrições rígidas de geometria pixel-art, corredor anti-sobreposição e validação contínua por meio de testes unitários, testes de integração e inspeção visual quadro a quadro.

## Roadmap

- [ ] Publicar a primeira release tagueada `v0.1.0` com binários prontos (`.deb`, `.rpm`, `.AppImage`, `.dmg`, `.msi`)
- [ ] Ícone opcional na bandeja do sistema e modo compacto sempre no topo
- [ ] Novos adaptadores de agentes de IDE/CLI pedidos pela comunidade
- [ ] Paletas selecionáveis de estúdio e novos adereços pixel-art

## Contribuição, Segurança e Licença

- Contribuições e novos adaptadores: [CONTRIBUTING.md](CONTRIBUTING.md)
- Código de conduta: [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)
- Modelo local-only e reporte de vulnerabilidades: [SECURITY.md](SECURITY.md)
- Arquitetura e coordenadas pixel-art: [DESIGN.md](DESIGN.md)
- Histórico de versões: [CHANGELOG.md](CHANGELOG.md)

Distribuído sob a licença **Apache 2.0**. Veja [LICENSE](LICENSE).
