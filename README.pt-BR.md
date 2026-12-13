<div align="center">

# AgentStudio

[English](README.md) | **Português (Brasil)**

**Widget de área de trabalho leve com estúdio pixel-art 16-bit para agentes de IA locais. Monitoramento determinístico a partir de sinais reais de sessão (JSONL, SQLite, travas), sem adivinhar por CPU.**

[![CI](https://github.com/Cambrith/agent-studio/actions/workflows/ci.yml/badge.svg)](https://github.com/Cambrith/agent-studio/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)
[![Testado no CI](https://img.shields.io/badge/Testado%20no%20CI-Windows%20%7C%20macOS%20%7C%20Linux-slate.svg)](.github/workflows/ci.yml)
[![Receitas da comunidade](https://img.shields.io/badge/Receitas%20da%20comunidade%20%28n%C3%A3o%20testadas%29-BSD%20%7C%20Gentoo-lightgrey.svg)](#gentoo-freebsd-e-outros-sistemas-receitas-da-comunidade-não-testadas)
[![Rust](https://img.shields.io/badge/Rust-1.88%2B-orange.svg)](https://www.rust-lang.org/)

[Como Instalar](#guia-de-instalação) · [Os 5 Agentes](#conheça-os-5-agentes) · [Tour Visual](#tour-visual) · [Arquitetura](#arquitetura-e-destaques-de-engenharia) · [Modo CLI](#modo-cli-agent-core-cli)

<br />

![Demonstração ao vivo do estúdio pixel-art AgentStudio](assets/demo-studio.gif)

<p>
  <a href="assets/demo-studio.mp4"><strong>Assistir Vídeo Demo em HD MP4 (1056x416)</strong></a>
  · Renderização direta do motor em Rust com escala inteira exata
</p>

</div>

---

## O que o AgentStudio Faz

O AgentStudio lê arquivos locais de sessão, bancos de estado, locks de presença e árvore de processos diretamente na sua máquina para mostrar o que cada agente de IA está fazendo em tempo real.

- **Estado exato de cada agente:** Separa edição de arquivos, leitura, execução de comandos, raciocínio, espera por aprovação e repouso sem exibir títulos de conversas antigas como tarefa ativa.
- **Estúdio pixel-art 16-bit (`176x68` em escala 2x):** Reserva uma mesa fixa para cada agente oficial, com spritesheets próprias, rotinas sem sobreposição e iluminação da janela sincronizada com o horário do dia.
- **Cartões ao vivo e histórico isolado:** Mostra ferramentas em uso, checklist de etapas, comando de retomada (`--resume`), contagem de subagentes e histórico separado do estado atual.
- **Testes de regressão dos detectores:** [`crates/agent-core/tests/detector_tests.rs`](crates/agent-core/tests/detector_tests.rs) tem 6 testes de integração que criam arquivos reais de fixture (bancos SQLite, transcripts JSONL, arquivos de sessão) e conferem cada adaptador: títulos antigos do Antigravity nunca aparecem como trabalho ativo, Claude CLI e Desktop coexistem e uma interrupção limpa o estado, o Codex ignora o app server, Cursor CLI e IDE não mostram turnos encerrados como ativos, e o Copilot detecta espera por aprovação e fim de turno. [`crates/agent-studio/tests/studio_tests.rs`](crates/agent-studio/tests/studio_tests.rs) soma 6 testes de ordem das mesas, travas das estações e renderização. Os 12 rodam a cada push no CI em Windows, macOS e Linux.
- **Interface bilíngue e modo CLI:** Workspace nativo em Rust puro com troca instantânea `PT-BR` / `EN` e binário `agent-core-cli` para exportar JSON para `Waybar`, `tmux`, widgets e scripts.

---

## Conheça os 5 Agentes

Cada agente aprovado ocupa sua **mesa fixa reservada** da esquerda para a direita e segue uma rotina limpa e calma pelo estúdio, sem jamais sobrepor os colegas:

| Mascote | Mesa | Agente | Sinal Real Monitorado | Rotina Calma no Estúdio |
|---|---|---|---|---|
| <img src="assets/mascots/claude.png" width="38" alt="Mascote Claude" /> | **Mesa 1** | **Claude** *(Code e Desktop)* | `~/.claude/sessions/<pid>.json` + `.jsonl` | Rabisca na mesa (`Sketch`), toma café (`Sip`), lê na estante (`Read`), observa a janela (`Look`) |
| <img src="assets/mascots/antigravity.png" width="38" alt="Mascote Antigravity" /> | **Mesa 2** | **Antigravity** | `conversation_summaries.db` + locks de presença + transcripts | Olha a janela (`Look`), rega a planta (`Water`), passeia no tapete esquerdo (`Stroll`), lê na estante (`Read`) |
| <img src="assets/mascots/codex.png" width="38" alt="Mascote Codex" /> | **Mesa 3** | **Codex** *(CLI / App / Ext)* | Rollouts `~/.codex/sessions` + `state_5.sqlite` | Descansa na mesa (`Nap`, `Sit`), se alonga no centro (`Stretch`), lê manuais (`Read`) |
| <img src="assets/mascots/cursor.png" width="38" alt="Mascote Cursor" /> | **Mesa 4** | **Cursor** *(App Oficial e Agent CLI)* | Árvore de processos (`cursor`, `cursor-agent`, `agent`) + transcripts | Mascote limpo de dois olhos; passeia no tapete direito (`Stroll`), toma café (`Sip`), lê na estante (`Read`) |
| <img src="assets/mascots/copilot.png" width="38" alt="Mascote GitHub Copilot" /> | **Mesa 5** | **GitHub Copilot** *(Desktop e CLI)* | `~/.copilot/session-state/*/events.jsonl` + `workspace.yaml` | Paleta monocromática fiel à logo oficial; rega a planta (`Water`), se alonga (`Stretch`), toma café (`Sip`) |

---

## Tour Visual

### Telemetria de Trabalho vs. Estações Ociosas Calmas

| Estados Ativos nas Mesas Fixas | Estações Ociosas sem Sobreposição |
|---|---|
| ![Mesas ativas no AgentStudio](assets/studio-active.png) | ![Agentes nas estações do estúdio sem sobreposição](assets/studio-idle.png) |

### Coreografia Orgânica Sem Repetição (GIF Animado)

![Animação das rotinas calmas pelo estúdio](assets/demo-idle-routines.gif)

Cada ator usa um seletor ponderado independente (`xorshift64` em `sim.rs`) com memória anti-repetição, corredor em duas faixas (`y=54` para a esquerda, `y=59` para a direita), bloqueio exclusivo em todas as 7 estações do piso (`Coffee`, `Window`, `Shelf`, `Plant`, `RugLeft`, `RugCenter`, `RugRight`) e distância mínima de `16 px` entre mascotes.

### Iluminação Automática por Horário do Dia

A janela do estúdio acompanha automaticamente o relógio local do computador (`06:00-11:59`, `12:00-16:59`, `17:00-19:59`, `20:00-05:59`):

| Manhã (`06:00-11:59`) | Tarde (`12:00-16:59`) | Entardecer (`17:00-19:59`) | Noite (`20:00-05:59`) |
|---|---|---|---|
| ![Janela de manhã](assets/day-morning.png) | ![Janela de tarde](assets/day-afternoon.png) | ![Janela ao entardecer](assets/day-dusk.png) | ![Janela à noite](assets/day-night.png) |

---

## Guia de Instalação

**Plataformas suportadas:** Windows, macOS e Linux são compilados e testados no CI a cada push ([`ci.yml`](.github/workflows/ci.yml): `windows-latest`, `macos-latest`, `ubuntu-latest`). BSD e Gentoo são receitas da comunidade, sem testes.

### Download (instaladores prontos)

**[Baixar a última release](https://github.com/Cambrith/agent-studio/releases/latest)** (versão atual: `v0.1.0`). Os arquivos são gerados pelo workflow de release ([`release.yml`](.github/workflows/release.yml)) no GitHub Actions:

| Sistema | Arquivos | Como instalar |
|---|---|---|
| **Windows 10 / 11** (x64) | `agent-studio_0.1.0_x64-setup.exe` (NSIS, recomendado), `agent-studio_0.1.0_x64_en-US.msi` (WiX), `.zip` portátil | Execute o `setup.exe` (recomendado): ele instala só para o seu usuário e não pede permissão de administrador. O `.msi` instala para todos os usuários e pede permissão de administrador |
| **macOS 12+** (Apple Silicon e Intel, universal) | `AgentStudio_0.1.0_universal.dmg`, `.tar.gz` portátil | Abra o `.dmg` e arraste o **AgentStudio** para **Aplicativos** |
| **Linux** (x86_64) | `agent-studio_0.1.0_amd64.deb`, `agent-studio_0.1.0_x86_64.AppImage`, `.tar.gz` portátil | `sudo apt install ./agent-studio_0.1.0_amd64.deb`, ou `chmod +x agent-studio_0.1.0_x86_64.AppImage` e execute |

Cada plataforma também recebe um arquivo `SHA256SUMS-<plataforma>.txt`. Não há pacote `.rpm`: no Fedora, RHEL e similares use o `.AppImage` ou compile do código-fonte.

#### Os instaladores não são assinados

O AgentStudio ainda não tem certificado pago de assinatura de código, então Windows e macOS vão mostrar um aviso na primeira abertura. Isso é esperado em apps open source sem assinatura. Antes de liberar, confira se o arquivo veio da aba Releases deste repositório e se o checksum bate com o arquivo `SHA256SUMS`:

```bash
# Linux
sha256sum -c SHA256SUMS-linux-x86_64.txt --ignore-missing
# macOS
shasum -a 256 -c SHA256SUMS-macos-universal.txt --ignore-missing
```

```powershell
# Windows (compare o resultado com a linha em SHA256SUMS-windows-x86_64.txt)
Get-FileHash .\<arquivo>.exe -Algorithm SHA256
```

- **Windows (SmartScreen):** Aparece a janela azul "O Windows protegeu o computador". Clique em **Mais informações**, confira se o editor aparece como "Editor desconhecido" e se o nome do arquivo é o que você baixou, e clique em **Executar assim mesmo**.
- **macOS (Gatekeeper):** O macOS avisa que não pode verificar se o app contém software malicioso. Abra **Ajustes do Sistema > Privacidade e Segurança**, role até a mensagem sobre o AgentStudio, clique em **Abrir Mesmo Assim** e confirme. Se o macOS disser que o app "está danificado", é a marca de quarentena bloqueando um app sem assinatura; depois de conferir o checksum, rode uma vez `xattr -dr com.apple.quarantine /Applications/AgentStudio.app`.
- **Linux:** Não há aviso do sistema. A conferência do checksum acima é a verificação de integridade.

### Usando o widget no Windows

Quando o instalador terminar, deixe marcada a opção **Run AgentStudio** e clique em **Finish**. O AgentStudio abre como um widget na sua área de trabalho, no canto superior direito:

- **Ele fica na área de trabalho.** Fica atrás das outras janelas, continua visível quando você aperta `Win+D` ou clica em **Mostrar área de trabalho**, e não ocupa botão na barra de tarefas.
- **Mover:** arraste o título **AgentStudio** para qualquer lugar da área de trabalho. **Redimensionar:** arraste a alça no canto inferior direito. Posição e tamanho ficam salvos para a próxima vez.
- **Fechar:** clique no `×` ao lado do indicador de status. Para abrir de novo, use o menu Iniciar ou o atalho da área de trabalho. Abrir com ele já aberto não cria uma segunda cópia.
- **Inicia com o Windows:** ligado por padrão, então o widget volta depois de reiniciar o PC. Desligue em **Ajustes > Iniciar com o Windows**.
- **Prefere uma janela comum?** Em **Ajustes > Janela**, escolha **Normal** (com barra de título e botão na barra de tarefas) ou **Sempre no topo**.
- **Desinstalar:** **Configurações > Aplicativos > Aplicativos instalados > AgentStudio > Desinstalar**. O desinstalador fecha o widget, remove a entrada de inicialização e oferece apagar suas configurações (`%APPDATA%\agent-studio`).

### Compilar do código-fonte

Escolha seu sistema operacional abaixo e execute os comandos na ordem indicada.

#### 1. Windows 10 / 11

1. **Instale o Git:** Baixe e instale pelo site oficial [git-scm.com/download/win](https://git-scm.com/download/win) mantendo as opções padrão.
2. **Instale as ferramentas C++ da Microsoft:** Abra o menu Iniciar, pesquise por **PowerShell**, clique para abrir e execute:
   ```powershell
   winget install Microsoft.VisualStudio.2022.BuildTools
   ```
   Na janela que abrir, marque a caixa **"Desenvolvimento para desktop com C++"** (*Desktop development with C++*) e conclua a instalação.
3. **Instale o Rust (versão 1.88 ou superior):** Baixe [rustup-init.exe](https://win.rustup.rs/x86_64), abra o arquivo, aperte `Enter` para aceitar o padrão e depois **feche e abra novamente o PowerShell**.
4. **Baixe, compile e abra o AgentStudio:**
   ```powershell
   git clone https://github.com/Cambrith/agent-studio.git
   cd agent-studio
   cargo build --release --workspace
   .\target\release\agent-studio.exe
   ```
5. *(Opcional)* **Instalar no sistema para abrir de qualquer pasta:**
   ```powershell
   cargo install --path crates\agent-app
   cargo install --path crates\agent-core
   ```

> **Instaladores prontos:** veja [Download (instaladores prontos)](#download-instaladores-prontos) se você não precisa compilar.

---

#### 2. macOS (Apple Silicon e Intel)

1. **Instale as ferramentas de linha de comando da Apple e o Rust:**
   ```bash
   xcode-select --install
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
2. **Clone, compile e execute:**
   ```bash
   git clone https://github.com/Cambrith/agent-studio.git
   cd agent-studio
   cargo build --release --workspace
   ./target/release/agent-studio
   ```
3. *(Opcional)* Há um modelo de Homebrew Cask em [`packaging/homebrew/agent-studio.rb`](packaging/homebrew/agent-studio.rb). Ele aponta para o `.dmg` da `v0.1.0` com o checksum preenchido, mas ainda não está publicado em um tap do Homebrew, então o `brew install` não o encontra.

---

#### 3. Linux (Distribuições `.deb`: Ubuntu, Debian, Linux Mint, Pop!_OS)

1. **Instale os pré-requisitos e o Rust:**
   ```bash
   sudo apt update
   sudo apt install -y git build-essential pkg-config libxkbcommon-dev libwayland-dev curl
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
2. **Clone, compile e execute:**
   ```bash
   git clone https://github.com/Cambrith/agent-studio.git
   cd agent-studio
   cargo build --release --workspace
   ./target/release/agent-studio
   ```
3. *(Opcional)* Atalho `.desktop` incluído em [`packaging/linux/agent-studio.desktop`](packaging/linux/agent-studio.desktop).

---

#### 4. Linux (Distribuições `.rpm`: Fedora, RHEL, Rocky Linux, AlmaLinux)

1. **Instale os pré-requisitos e o Rust:**
   ```bash
   sudo dnf install -y git gcc pkgconf-pkg-config libxkbcommon-devel wayland-devel curl
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
2. **Clone, compile e execute:**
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

Há um modelo de `PKGBUILD` em [`packaging/arch/PKGBUILD`](packaging/arch/PKGBUILD). Ele não é testado no CI e compila a partir da tag de código-fonte `v0.1.0`.

---

#### Gentoo, FreeBSD e outros sistemas (receitas da comunidade, não testadas)

Estas receitas são modelos para mantenedores da comunidade. Elas não são compiladas nem testadas no CI, e as duas compilam a partir da tag de código-fonte `v0.1.0`.

<details>
<summary><strong>Abrir comandos para Gentoo Linux e FreeBSD</strong></summary>

- **Gentoo Linux:**
  ```bash
  sudo emerge --ask dev-vcs/git dev-util/pkgconf x11-libs/libxkbcommon dev-libs/wayland
  ```
  Modelo de ebuild não testado disponível em [`packaging/gentoo/agent-studio-0.1.0.ebuild`](packaging/gentoo/agent-studio-0.1.0.ebuild).

- **FreeBSD:**
  ```bash
  sudo pkg install git rust pkgconf libxkbcommon wayland
  ```
  Modelo de Makefile de ports não testado disponível em [`packaging/freebsd/Makefile`](packaging/freebsd/Makefile).

</details>

<details>
<summary><strong>Solução Rápida de Problemas</strong></summary>

- **Conferir versão do Rust:** Rode `rustc --version` e confirme que está em `1.88.0` ou superior (`rustup update stable` atualiza).
- **Testar saída JSON sem interface:** Rode `agent-core-cli --lang pt-BR` (ou `.\target\release\agent-core-cli.exe --lang pt-BR` no Windows) para validar os agentes detectados direto no terminal.
- **Linux sem aceleração 3D:** O `iced` ativa fallback automático por software (`tiny-skia`) sem precisar configurar nada.

</details>

Veja [docs/PACKAGING.md](docs/PACKAGING.md) para detalhes técnicos de empacotamento.

---

## Arquitetura e Destaques de Engenharia

```mermaid
flowchart LR
    S["Sinais Locais\nProcessos · SQLite · JSONL · Locks"] --> Core["agent-core\nDetector Determinístico + CLI"]
    Core --> Studio["agent-studio\nMotor Pixel-Art 176x68 + Sim"]
    Core --> CLI["agent-core-cli\nSaída JSON (Waybar / tmux)"]
    Studio --> App["agent-app\nInterface Nativa iced 0.14"]
    Core --> App
```

### Estrutura das Crates

| Crate / Pasta | Responsabilidade | Destaques Técnicos |
|---|---|---|
| [`crates/agent-core`](crates/agent-core) | Detectores e CLI | Árvore de processos `sysinfo`, SQLite WAL embutido (`rusqlite`), tail incremental JSONL, i18n EN/PT-BR e testes de integração |
| [`crates/agent-studio`](crates/agent-studio) | Motor 16-bit | Canvas RGBA puro (`176x68` nativos), escala inteira exata, ordenação Y em 4 camadas, `StudioSim` |
| [`crates/agent-app`](crates/agent-app) | GUI nativa + exportação | `iced 0.14` (`wgpu` / `tiny-skia`), abas `Ao Vivo`, `Histórico` e `Ajustes`, troca ao vivo EN/PT-BR e exportadores `--snapshot-demo` |
| [`packaging/`](packaging) e [`.github/`](.github) | CI e empacotamento | Matriz no GitHub Actions (`ubuntu-latest`, `macos-latest`, `windows-latest` com smoke tests dos binários) e workflow de release com `cargo-packager` para tags `v*` (usado na `v0.1.0`) |
| [`scripts/generate_media.py`](scripts/generate_media.py) | Mídia reprodutível | Gera todas as imagens brutas, miniaturas dos mascotes, GIFs, card social e vídeo HD MP4 direto do binário release |

---

## Modo CLI (`agent-core-cli`)

Exporte telemetria JSON estruturada para `Waybar`, `tmux`, Polybar, widgets do KDE Plasma ou scripts próprios:

```bash
agent-core-cli --lang pt-BR
agent-core-cli --lang en
```

## Configuração (`config.toml`)

As preferências são salvas automaticamente na pasta padrão de configuração do sistema:

- **Windows:** `%APPDATA%\agent-studio\config.toml`
- **macOS:** `~/Library/Application Support/agent-studio/config.toml`
- **Linux / BSD:** `~/.config/agent-studio/config.toml`

No `config.toml`, você pode desativar adaptadores, ajustar intervalo de leitura, definir o idioma padrão (`PT-BR` / `EN`) ou registrar processos personalizados. O modo da janela (`window_layer`: `desktop`, `normal` ou `on-top`), a posição e o tamanho salvos (`[window_geometry]`) e `start_with_system` também ficam nesse arquivo. Para voltar o widget ao lugar padrão, feche o app e apague a seção `[window_geometry]`.

---

## Desenvolvimento e Testes

```bash
# Formatação, Clippy rigoroso e todas as suítes de testes
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Regenerar fotos, miniaturas dos mascotes, GIFs e vídeo MP4 HD (Python 3 + Pillow + ffmpeg)
cargo build --release --workspace
python3 scripts/generate_media.py
```

---

## Como Este Projeto Foi Construído

Este projeto nasceu como uma ferramenta pessoal para eliminar falsos positivos ao monitorar vários agentes de IA ao mesmo tempo. Foi construído com **engenharia assistida por IA**: definição clara dos contratos determinísticos de estado, invariantes geométricas pixel-art, corredor anti-sobreposição e validação contínua com testes unitários, testes de integração e inspeção visual quadro a quadro.

## Roadmap

- [x] Publicar a primeira release tagueada `v0.1.0` com instaladores prontos (`.exe`, `.msi`, `.dmg`, `.deb`, `.AppImage`)
- [x] Preencher o checksum do Homebrew Cask depois da primeira release
- [x] Modo widget de área de trabalho no Windows (fica na área de trabalho, pode ser arrastado, inicia com o Windows)
- [ ] Ícone opcional na bandeja do sistema e modo compacto sempre no topo
- [ ] Novos adaptadores de agentes de IDE/CLI pedidos pela comunidade
- [ ] Temas selecionáveis e novos adereços no estúdio

## Contribuição, Segurança e Licença

- Contribuições e novos adaptadores: [CONTRIBUTING.md](CONTRIBUTING.md)
- Código de conduta: [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)
- Modelo local-only e reporte de vulnerabilidades: [SECURITY.md](SECURITY.md)
- Arquitetura e coordenadas pixel-art: [DESIGN.md](DESIGN.md)
- Histórico de versões: [CHANGELOG.md](CHANGELOG.md)

Distribuído sob a licença **Apache 2.0**. Veja [LICENSE](LICENSE).
