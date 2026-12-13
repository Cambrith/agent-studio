# Design System — AgentStudio

## Visual Direction
Compact, quiet desktop telemetry companion paired with an integer-scaled 16-bit pixel-art studio. No generic neon gradients, no frosted-glass clutter, no decorative badges without real signal.

## Palette
- **App Background:** `#0B101B` (deep slate)
- **Card Surface:** `#121928` (`border: rgba(255, 255, 255, 0.08)`, `radius: 10`)
- **Card Hover / Expanded:** `#172034` (`border: rgba(255, 255, 255, 0.14)`)
- **Primary Ink:** `#F1F5F9`
- **Secondary Ink:** `#94A3B8`
- **Muted Ink:** `#64748B`
- **Primary Accent:** `#38BDF8` (sky)

### Semantic State Colors (Used Strictly for Real Agent States)
- `Edit` (writing/modifying files): `#4ADE80` (emerald)
- `Read` (reading/searching/web): `#60A5FA` (blue)
- `Run` (executing commands/tools): `#2DD4BF` (teal)
- `Think` (reasoning/planning): `#C084FC` (violet)
- `Wait` (needs user input/approval): `#FBBF24` (amber)
- `Idle` (open & ready, no active turn): `#64748B` (slate)

### GitHub Copilot Monochrome Palette
Styled directly after the official monochrome GitHub Copilot aviator logo against the `#0E1526` studio wall:
- `#0D1117` obsidian outline · `#1F2328` charcoal helmet & goggles · `#424A53` slate edge rim · `#6E7781` graphite shadow · `#D0D7DE` silver collar/trim · `#F6F8FA` / `#FFFFFF` visor & goggle highlights.

## Typography
- System sans-serif UI font with clean hierarchy:
  - Header title: `14px` SemiBold
  - Card agent name: `12.5px` Medium
  - Active task / focus: `11.5px` Regular
  - Metadata / step counts / timestamps: `10.5px` tabular numerals
- Strict rule: **never** display stale conversation titles as an active task when state is `Idle`.

## Pixel-Art Studio Grid (`176x68` native -> `352x136` at 2x nearest-neighbor)
- **Zero cropping:** native viewport fits inside container at exact `2x` integer scale (`176 * 2 = 352`, `68 * 2 = 136`).
- **5 Reserved Desks:** `[40, 64, 88, 112, 136]` (`0: Claude`, `1: Antigravity`, `2: Codex`, `3: Cursor`, `4: Copilot`), seated baseline `foot_y = 47`.
- **4 Layered Depth Passes:**
  1. **Background:** wall, time-of-day window (`x=6..26, y=5..24`), coffee counter (`x=4..20, y=27..46`), checkered floor (`y=47..68`), central rug (`x=32..144, y=51..64`), bookshelf (`x=158..170, y=10..30`).
  2. **Midground:** desk chairs, potted plant (`x=160..168, y=33..46`), counter mug (hidden while held).
  3. **Y-Sorted Actors:** contact shadow + sprite sorted dynamically by `foot_y`. Dual-lane walkway (`y=54` leftward, `y=59` rightward) prevents visual tangling when crossing.
  4. **Foreground:** desk tops (`y=34..46`), monitors (`y=23..33`), state-colored screen glow, desk light reflection, and crisp pixel-aligned micro-indicators & signature idle effects.
