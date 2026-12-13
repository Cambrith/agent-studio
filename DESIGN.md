# Design System — Agent Studio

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

## Typography
- System sans-serif UI font with clean hierarchy:
  - Header title: `14px` SemiBold
  - Card agent name: `12.5px` Medium
  - Active task / focus: `11.5px` Regular
  - Metadata / step counts / timestamps: `10.5px` tabular numerals
- Strict rule: **never** display stale conversation titles as an active task when state is `Idle`.

## Pixel-Art Studio Grid (`176x68` native -> `352x136` at 2x nearest-neighbor)
- **Zero cropping:** native viewport fits inside container at exact `2x` integer scale (`176 * 2 = 352`, `68 * 2 = 136`).
- **4 Layered Depth Passes:**
  1. **Background:** wall, time-of-day window (`x=8..32`), floor tiles, central rug (`x=40..142`), bookshelf (`x=156..168`), coffee counter (`x=6..26`).
  2. **Midground:** desk chairs, potted plant (`x=158..166`), counter mug (hidden while held).
  3. **Y-Sorted Actors:** contact shadow (`10x2`) + sprite sorted by `foot_y`. Dual-lane walkway (`y=50` left, `y=55` right) prevents visual tangling when crossing.
  4. **Foreground:** desk tops (`y=38..42`), monitors (`y=27..35`), state-colored screen glow, desk light reflection, and crisp pixel-aligned micro-indicators (no chunky floating UI boxes).
