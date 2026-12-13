<div align="center">

# AgentStudio

[English](README.md) | **Português (Brasil)**

**Widget de área de trabalho leve com estúdio pixel-art 16-bit para agentes de IA locais. Monitoramento determinístico a partir de sinais reais de sessão (JSONL, SQLite, travas), sem adivinhar por CPU.**

[![CI](https://github.com/Cambrith/agent-studio/actions/workflows/ci.yml/badge.svg)](https://github.com/Cambrith/agent-studio/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)
[![Plataforma](https://img.shields.io/badge/Plataforma-Windows%2011%20%7C%2010-0078D4.svg)](#plataformas-suportadas)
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
- **Testes de regressão dos detectores:** [`crates/agent-core/tests/detector_tests.rs`](crates/agent-core/tests/detector_tests.rs) tem 6 testes de integração que criam arquivos reais de fixture (bancos SQLite, transcripts JSONL, arquivos de sessão) e conferem cada adaptador: títulos antigos do Antigravity nunca aparecem como trabalho ativo, Claude CLI e Desktop coexistem e uma interrupção limpa o estado, o Codex ignora o app server, Cursor CLI e IDE não mostram turnos encerrados como ativos, e o Copilot detecta espera por aprovação e fim de turno. [`crates/agent-studio/tests/studio_tests.rs`](crates/agent-studio/tests/studio_tests.rs) soma 6 testes de ordem das mesas, travas das estações e renderização. Os 12 rodam a cada push no CI no Windows.
- **Interface bilíngue e modo CLI:** Workspace nativo em Rust puro em português do Brasil e inglês, com troca instantânea nos Ajustes, e binário `agent-core-cli` para exportar JSON para scripts, barras de status e skins do Rainmeter.

---

## Conheça os 5 Agentes

Cada agente aprovado ocupa sua **mesa fixa reservada** da esquerda para a direita e segue uma rotina limpa e calma pelo estúdio, sem jamais sobrepor os colegas:

| Mascote | Mesa | Agente | Sinal Real Monitorado | Rotina Calma no Estúdio |
|---|---|---|---|---|
| <img src="assets/mascots/claude.png" width="38" alt="Mascote Claude" /> | **Mesa 1** | **Claude** *(Code e Desktop)* | `~/.claude/sessions/<pid>.json` + `.jsonl` | Rabisca na mesa (`Sketch`), toma café (`Sip`), lê na estante (`Read`), pensa no tapete (`Ponder`), observa a janela (`Look`) |
| <img src="assets/mascots/antigravity.png" width="38" alt="Mascote Antigravity" /> | **Mesa 2** | **Antigravity** | `conversation_summaries.db` + locks de presença + transcripts | Flutua acima do chão (`Hover`), circula a própria mesa (`Orbit`), olha pela janela (`Stargaze`), rega a planta (`Water`) |
| <img src="assets/mascots/codex.png" width="38" alt="Mascote Codex" /> | **Mesa 3** | **Codex** *(CLI / App / Ext)* | Rollouts `~/.codex/sessions` + `state_5.sqlite` | Compila com código em cascata (`Compile`), cochila na mesa (`Nap`), se alonga (`Stretch`), escaneia os manuais (`ScanShelf`) |
| <img src="assets/mascots/cursor.png" width="38" alt="Mascote Cursor" /> | **Mesa 4** | **Cursor** *(App Oficial e Agent CLI)* | Árvore de processos (`cursor`, `cursor-agent`, `agent`) + transcripts | Mascote limpo de dois olhos; corre pelo tapete (`DashPace`), observa o estúdio (`LaserScan`), lê na estante (`Read`), toma café (`Sip`) |
| <img src="assets/mascots/copilot.png" width="38" alt="Mascote GitHub Copilot" /> | **Mesa 5** | **GitHub Copilot** *(Desktop e CLI)* | `~/.copilot/session-state/*/events.jsonl` + `workspace.yaml` | Paleta monocromática fiel à logo oficial; varredura de radar (`RadarPing`), dança (`Dance`), comemora (`Cheer`), rega a planta (`Water`) |

---

## Tour Visual

### Telemetria de Trabalho vs. Estações Ociosas Calmas

| Estados Ativos nas Mesas Fixas | Estações Ociosas sem Sobreposição |
|---|---|
| ![Mesas ativas no AgentStudio](assets/studio-active.png) | ![Agentes nas estações do estúdio sem sobreposição](assets/studio-idle.png) |

### Coreografia Orgânica Sem Repetição (GIF Animado)

![Animação das rotinas calmas pelo estúdio](assets/demo-idle-routines.gif)

Cada ator usa um seletor ponderado independente (`xorshift64` em `sim.rs`) com memória anti-repetição, corredor em duas faixas (`y=54` para a esquerda, `y=59` para a direita) e bloqueio exclusivo nas 11 estações do piso. Estações vizinhas são bloqueadas juntas, então dois personagens parados nunca ficam um em cima do outro.

### Iluminação Automática por Horário do Dia

A janela do estúdio acompanha automaticamente o relógio local do computador (`06:00-11:59`, `12:00-16:59`, `17:00-19:59`, `20:00-05:59`):

| Manhã (`06:00-11:59`) | Tarde (`12:00-16:59`) | Entardecer (`17:00-19:59`) | Noite (`20:00-05:59`) |
|---|---|---|---|
| ![Janela de manhã](assets/day-morning.png) | ![Janela de tarde](assets/day-afternoon.png) | ![Janela ao entardecer](assets/day-dusk.png) | ![Janela à noite](assets/day-night.png) |

---

## Guia de Instalação

### Plataformas Suportadas

O AgentStudio tem suporte oficial ao Windows.

| Plataforma | Situação |
|---|---|
| **Windows 11** (x64) | Suporte oficial. Toda mudança é compilada e testada no Windows pelo CI ([`ci.yml`](.github/workflows/ci.yml)) |
| **Windows 10** (x64) | Suportado. Usa o mesmo build e os mesmos instaladores do Windows 11 |

**Próximas plataformas:** o suporte oficial a Linux está previsto para uma versão futura. O suporte a macOS está em avaliação; ainda não foi confirmado e será anunciado aqui caso aconteça. Sugestões e pedidos de plataforma são bem-vindos nas [Issues](https://github.com/Cambrith/agent-studio/issues).

### Download (instaladores prontos)

**[Baixar a última release](https://github.com/Cambrith/agent-studio/releases/latest)**. Os arquivos são gerados pelo workflow de release ([`release.yml`](.github/workflows/release.yml)) no GitHub Actions:

| Arquivo | O que é |
|---|---|
| `agent-studio_<versão>_x64-setup.exe` | **Recomendado.** Instala só para o seu usuário e não pede permissão de administrador |
| `agent-studio_<versão>_x64_en-US.msi` | Instala para todos os usuários do PC e pede permissão de administrador |
| `agent-studio-<versão>-windows-x86_64.zip` | Portátil: descompacte e execute o `agent-studio.exe` |
| `SHA256SUMS-windows-x86_64.txt` | Checksums para conferir os downloads |

#### Os instaladores não são assinados

O AgentStudio ainda não tem certificado pago de assinatura de código, então o Windows pode mostrar um aviso na primeira abertura. Isso é esperado em apps open source sem assinatura. Antes de liberar, confira se o arquivo veio da aba Releases deste repositório e se o checksum bate com a linha em `SHA256SUMS-windows-x86_64.txt`:

```powershell
Get-FileHash .\agent-studio_<versão>_x64-setup.exe -Algorithm SHA256
```

- **SmartScreen:** se aparecer a janela azul "O Windows protegeu o computador", clique em **Mais informações**, confira se o editor aparece como "Editor desconhecido" e se o nome do arquivo é o que você baixou, e clique em **Executar assim mesmo**.

### Usando o widget no Windows

Quando o instalador terminar, deixe marcada a opção **Run AgentStudio** e clique em **Finish**. O AgentStudio abre como um widget na sua área de trabalho, no canto superior direito:

- **Ele fica na área de trabalho.** Fica atrás das outras janelas, continua visível quando você aperta `Win+D` ou clica em **Mostrar área de trabalho**, e não ocupa botão na barra de tarefas. A cada dois segundos ele confere se continua na área de trabalho, então reinícios do Explorer e apps de papel de parede animado (como o Lively Wallpaper) não o escondem.
- **Mover:** segure o widget em qualquer ponto fora dos botões e arraste para qualquer lugar da área de trabalho. **Redimensionar:** arraste a alça no canto inferior direito. Posição e tamanho ficam salvos para a próxima vez.
- **Layout minimalista:** uma linha fina no topo reúne as abas **Estúdio** e **Histórico** à esquerda e o status, o ícone de ajustes (três controles deslizantes) e o `×` à direita. Abaixo dela, o estúdio fica em um quadro próprio e, embaixo, uma lista separada mostra cada agente que está trabalhando, uma linha para cada com o seu mascote, então todos aparecem sem rolar. Clique em uma linha para ver detalhes como o checklist e o comando para retomar a sessão. Quando ninguém está trabalhando, a aba Estúdio mostra só o estúdio; as sessões anteriores, com o mascote de cada agente, ficam na aba **Histórico**.
- **Ajustes:** clique no ícone de ajustes (três controles deslizantes) no canto superior direito; clique de novo para voltar. Os ajustes são salvos automaticamente.
- **Idioma:** em **Ajustes > Idioma**, escolha **English** ou **Português (BR)**. **Auto** segue o idioma de exibição do Windows. Esses são os dois idiomas suportados por enquanto.
- **Fechar:** clique no `×` no canto superior direito. Para abrir de novo, use o menu Iniciar ou o atalho da área de trabalho. Abrir com ele já aberto não cria uma segunda cópia.
- **Inicia com o Windows:** ligado por padrão, então o widget volta poucos segundos depois que você entra no Windows, no mesmo lugar e com o mesmo tamanho em que ficou. O AgentStudio registra uma tarefa de logon no Agendador de Tarefas (por usuário, sem precisar de administrador), então não espera na fila dos outros aplicativos de inicialização. Desligue em **Ajustes > Iniciar com o Windows**.
- **Prefere uma janela comum?** Em **Ajustes > Janela**, escolha **Normal** (com barra de título e botão na barra de tarefas) ou **Sempre no topo**.
- **Desinstalar:** **Configurações > Aplicativos > Aplicativos instalados > AgentStudio > Desinstalar**. O desinstalador fecha o widget, remove a entrada de inicialização e oferece apagar suas configurações (`%APPDATA%\agent-studio`).

### Compilar do código-fonte

Execute os comandos na ordem indicada, no Windows 11 ou 10.

#### Windows 11 / 10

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

<details>
<summary><strong>Solução Rápida de Problemas</strong></summary>

- **Conferir versão do Rust:** Rode `rustc --version` e confirme que está em `1.88.0` ou superior (`rustup update stable` atualiza).
- **Testar saída JSON sem interface:** Rode `.\target\release\agent-core-cli.exe --lang pt-BR` para validar os agentes detectados direto no terminal.
- **Sem aceleração de GPU (máquina virtual ou área de trabalho remota):** O `iced` ativa fallback automático por software (`tiny-skia`) sem precisar configurar nada.

</details>

Veja [docs/PACKAGING.md](docs/PACKAGING.md) para detalhes técnicos de empacotamento.

---

## Arquitetura e Destaques de Engenharia

```mermaid
flowchart LR
    S["Sinais Locais\nProcessos · SQLite · JSONL · Locks"] --> Core["agent-core\nDetector Determinístico + CLI"]
    Core --> Studio["agent-studio\nMotor Pixel-Art 176x68 + Sim"]
    Core --> CLI["agent-core-cli\nSaída JSON (scripts / barras de status)"]
    Studio --> App["agent-app\nInterface Nativa iced 0.14"]
    Core --> App
```

### Estrutura das Crates

| Crate / Pasta | Responsabilidade | Destaques Técnicos |
|---|---|---|
| [`crates/agent-core`](crates/agent-core) | Detectores e CLI | Árvore de processos `sysinfo`, SQLite WAL embutido (`rusqlite`), tail incremental JSONL, i18n EN/PT-BR e testes de integração |
| [`crates/agent-studio`](crates/agent-studio) | Motor 16-bit | Canvas RGBA puro (`176x68` nativos), escala inteira exata, ordenação Y em 4 camadas, `StudioSim` |
| [`crates/agent-app`](crates/agent-app) | GUI nativa + exportação | `iced 0.14` (`wgpu` / `tiny-skia`), abas `Estúdio` e `Histórico`, tela de `Ajustes` pelo ícone de controles deslizantes, troca ao vivo EN/PT-BR e exportadores `--snapshot-demo` |
| [`packaging/`](packaging) e [`.github/`](.github) | CI e empacotamento | CI no Windows (`windows-latest` com smoke tests dos binários), o modelo do instalador NSIS e o workflow de release com `cargo-packager` para tags `v*` |
| [`scripts/generate_media.py`](scripts/generate_media.py) | Mídia reprodutível | Gera todas as imagens brutas, miniaturas dos mascotes, GIFs, card social e vídeo HD MP4 direto do binário release |

---

## Modo CLI (`agent-core-cli`)

Exporte telemetria JSON estruturada para barras de status, skins do Rainmeter ou scripts próprios em PowerShell:

```powershell
agent-core-cli --lang pt-BR
agent-core-cli --lang en
```

## Configuração (`config.toml`)

As preferências são salvas automaticamente em:

`%APPDATA%\agent-studio\config.toml`

No `config.toml`, você pode desativar adaptadores, ajustar intervalo de leitura, definir o idioma padrão (`PT-BR` / `EN`) ou registrar processos personalizados. O modo da janela (`window_layer`: `desktop`, `normal` ou `on-top`), a posição e o tamanho salvos (`[window_geometry]`) e `start_with_system` também ficam nesse arquivo. Para voltar o widget ao lugar padrão, feche o app e apague a seção `[window_geometry]`.

---

## Desenvolvimento e Testes

```powershell
# Formatação, Clippy rigoroso e todas as suítes de testes
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Regenerar fotos, miniaturas dos mascotes, GIFs e vídeo MP4 HD (Python 3 + Pillow + ffmpeg)
cargo build --release --workspace
python scripts/generate_media.py
```

---

## Como Este Projeto Foi Construído

Este projeto nasceu como uma ferramenta pessoal para eliminar falsos positivos ao monitorar vários agentes de IA ao mesmo tempo. Foi construído com **engenharia assistida por IA**: definição clara dos contratos determinísticos de estado, invariantes geométricas pixel-art, corredor anti-sobreposição e validação contínua com testes unitários, testes de integração e inspeção visual quadro a quadro.

## Roadmap

- [x] Publicar a primeira release tagueada `v0.1.0` com instaladores prontos
- [x] Modo widget de área de trabalho no Windows (fica na área de trabalho, pode ser arrastado, inicia com o Windows)
- [ ] Suporte oficial a Linux
- [ ] Suporte a macOS (em avaliação)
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
