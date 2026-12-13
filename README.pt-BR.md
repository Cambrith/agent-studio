# Estúdio de Agentes (Agent Studio)

[English](README.md) | **Português (Brasil)**

Widget leve e multiplataforma com um **estúdio pixel-art 16-bit** que monitora seus agentes de IA locais em tempo real — **sem falsos positivos**.

![Prévia do estúdio pixel-art](assets/preview-studio.png)

## Por que usar?

- **Detecção determinística e honesta:** Nunca chuta atividade por pico de CPU ou arquivo antigo. Diferencia **Editando**, **Lendo**, **Executando**, **Pensando**, **Aguardando você** e **Pronto (Ocioso)**.
- **Nunca exibe tarefa antiga como ativa:** Quando um agente está ocioso, mostra claramente *Pronto · aguardando pedido*. Conversas passadas ficam apenas na aba **Histórico**.
- **Estúdio pixel-art em camadas 2D:** Cenário nativo `176×68` exibido em escala inteira exata `2×` (`352×136`, sem cortes). Inclui janela sincronizada com a hora do dia, ordenação por profundidade (Y-sorting), sombras de contato, cruzamento em duas faixas sem emaranhar sprites, trava de ocupação exclusiva (café, janela, estante, planta) e direção correta do olhar.
- **Bilíngue (`PT-BR` / `EN`):** Detecta o idioma do sistema automaticamente e alterna com 1 clique no cabeçalho ou nos Ajustes.
- **Universal e leve:** Escrito em Rust puro (`iced` + `sysinfo` + SQLite embutido). Roda nativamente em **Linux** (`.deb`, `.rpm`, `.AppImage`, Arch, Gentoo), **Windows**, **macOS** e **BSD**, sem Chromium nem WebKitGTK.

---

## Agentes Suportados

| Agente | Sinal Real Monitorado | Recursos Extras |
|---|---|---|
| **Claude Code e Claude Desktop** | `~/.claude/sessions/<pid>.json` + `.jsonl` | Ações de ferramentas, subagentes, checklist `TodoWrite`, comando `claude --resume` |
| **Antigravity** | `conversation_summaries.db` + locks + transcripts | Múltiplas conversas simultâneas, etapas ao vivo, separação estrita `RUNNING` vs `IDLE` |
| **Codex (CLI / App / Extensão)** | Rollouts em `~/.codex/sessions` + `state_5.sqlite` | Turnos `task_started` / `task_complete`, aprovação pendente, ignora `app-server` |
| **Cursor (IDE e Agent CLI)** | Processos + metadados em `~/.cursor/chats` | Convivência limpa entre IDE e CLI |
| **GitHub Copilot** | `~/.copilot/session-state/*/events.jsonl` | Execução de ferramentas, pedido de permissão, fim de turno |
| **Gemini CLI** | `~/.gemini/tmp/*/chats/*.jsonl` | Leitura estruturada dos turnos |
| **Windsurf, DeepSeek, Aider, OpenCode, Cline, Goose, Qwen, Kiro, Mistral, Nod** | Adaptadores de processo e sessão | Estado limpo sem falsos positivos |
| **Agentes Locais Personalizados** | Regras opcionais no `config.toml` | Suporte a processo + socket Unix JSON |

---

## Instalação

### Opção 1: Pacotes Prontos (GitHub Releases)

Baixe o pacote do seu sistema na página de **Releases**:

- **Windows:** Execute o instalador `.msi` ou `.exe` (ou extraia o `.zip` portátil).
- **macOS (Apple Silicon e Intel):** Abra o `.dmg` universal e arraste o **Agent Studio** para `Applications`.
- **Debian / Ubuntu / Linux Mint / Pop!_OS:**
  ```bash
  sudo apt install ./agent-studio_*_amd64.deb
  ```
- **Fedora / RHEL / openSUSE:**
  ```bash
  sudo dnf install ./agent-studio-*.x86_64.rpm
  ```
- **Qualquer distro Linux (AppImage):**
  ```bash
  chmod +x Agent-Studio-*.AppImage
  ./Agent-Studio-*.AppImage
  ```

### Opção 2: Receitas por Distribuição

- **Arch Linux (`makepkg` / AUR):**
  ```bash
  cd packaging/arch
  makepkg -si
  ```
- **Gentoo Linux (`ebuild`):**
  Copie [`packaging/gentoo/agent-studio-0.1.0.ebuild`](packaging/gentoo/agent-studio-0.1.0.ebuild) para seu overlay local (`app-misc/agent-studio`), gere o manifest com `ebuild ... manifest` e instale via `emerge app-misc/agent-studio`.
- **FreeBSD:**
  Veja [`packaging/freebsd/Makefile`](packaging/freebsd/Makefile) (`USES=cargo`).

### Opção 3: Compilar do Código-Fonte (Linux, macOS, Windows e BSD)

**Pré-requisitos:** [Rust](https://rustup.rs/) (`rustc >= 1.88`). No Linux/BSD, garanta `pkg-config`, `libxkbcommon` e cabeçalhos de desenvolvimento Wayland/X11.

```bash
git clone https://github.com/Cambrith/agent-studio.git
cd agent-studio
cargo build --release --workspace
./target/release/agent-studio
```

## Licença

Distribuído sob a licença **Apache 2.0**. Veja [LICENSE](LICENSE).
