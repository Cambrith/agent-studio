use std::collections::HashMap;

pub const CELL_W: usize = 16;
pub const CELL_H: usize = 18;
const TOP_PAD: usize = 2;

pub type Rgba = [u8; 4];
pub const CLEAR: Rgba = [0, 0, 0, 0];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceDir {
    Front,
    Left,
    Right,
    Back,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimStyle {
    ClaudeTrot,
    AntigravityFloat,
    CodexTerminal,
    CursorPrism,
    CopilotAviator,
    Generic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimPose {
    Idle,
    Walk,
    Work,
    Sleep,
    Jump,
    Back,
}

#[derive(Debug, Clone)]
pub struct MascotSprites {
    pub native_facing: FaceDir,
    pub idle: Vec<[Rgba; CELL_W * CELL_H]>,
    pub walk: Vec<[Rgba; CELL_W * CELL_H]>,
    pub work: Vec<[Rgba; CELL_W * CELL_H]>,
    pub sleep: Vec<[Rgba; CELL_W * CELL_H]>,
    pub jump: Vec<[Rgba; CELL_W * CELL_H]>,
    pub gaze_left: [Rgba; CELL_W * CELL_H],
    pub gaze_right: [Rgba; CELL_W * CELL_H],
    pub back: [Rgba; CELL_W * CELL_H],
}

impl MascotSprites {
    pub fn frame(&self, pose: AnimPose, dir: FaceDir, tick: usize) -> &[Rgba; CELL_W * CELL_H] {
        match pose {
            AnimPose::Back => &self.back,
            AnimPose::Idle => {
                // Occasional directional glance when idle facing left/right
                if matches!(dir, FaceDir::Left) && (tick % 16) < 10 {
                    if self.native_facing == FaceDir::Left {
                        // When mirrored later, gaze_right becomes left if flipped; handle cleanly in renderer
                        &self.gaze_left
                    } else {
                        &self.gaze_left
                    }
                } else if matches!(dir, FaceDir::Right) && (tick % 16) < 10 {
                    &self.gaze_right
                } else {
                    &self.idle[tick % self.idle.len()]
                }
            }
            AnimPose::Walk => &self.walk[tick % self.walk.len()],
            AnimPose::Work => &self.work[tick % self.work.len()],
            AnimPose::Sleep => &self.sleep[tick % self.sleep.len()],
            AnimPose::Jump => &self.jump[tick % self.jump.len()],
        }
    }
}

pub fn hex(s: &str) -> Rgba {
    let h = s.trim_start_matches('#');
    let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(0);
    let a = if h.len() >= 8 {
        u8::from_str_radix(&h[6..8], 16).unwrap_or(255)
    } else {
        255
    };
    [r, g, b, a]
}

fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let lerp = |x: u8, y: u8| -> u8 {
        ((x as f32) * (1.0 - t) + (y as f32) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    [lerp(a[0], b[0]), lerp(a[1], b[1]), lerp(a[2], b[2]), 255]
}

type Grid16 = [[Rgba; 16]; 16];

fn parse_grid(rows: &[&str; 16], pal: &[(char, Rgba)]) -> Grid16 {
    let mut out = [[CLEAR; 16]; 16];
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().take(16).enumerate() {
            if ch != '.'
                && let Some((_, col)) = pal.iter().find(|(k, _)| *k == ch)
            {
                out[y][x] = *col;
            }
        }
    }
    out
}

fn opaque(p: Rgba) -> bool {
    p[3] > 127
}

fn leg_groups(base: &Grid16, legs_y: usize) -> [Option<u8>; 16] {
    let mut segs: Vec<(usize, usize)> = Vec::new();
    let row = base[legs_y.min(15)];
    let mut x = 0;
    while x < 16 {
        if opaque(row[x]) {
            let start = x;
            while x < 16 && opaque(row[x]) {
                x += 1;
            }
            segs.push((start, x - 1));
        }
        x += 1;
    }
    let mut group = [None; 16];
    if segs.is_empty() {
        return group;
    }
    for (xx, slot) in group.iter_mut().enumerate() {
        let best = (0..segs.len())
            .min_by_key(|&i| {
                if segs[i].0 <= xx && xx <= segs[i].1 {
                    0
                } else {
                    xx.abs_diff(segs[i].0).min(xx.abs_diff(segs[i].1))
                }
            })
            .unwrap_or(0);
        if segs.len() <= 2 {
            let mid = (segs[best].0 + segs[best].1) as f32 / 2.0;
            *slot = Some(if mid < 8.0 { 0 } else { 1 });
        } else {
            *slot = Some((best % 2) as u8);
        }
    }
    group
}

fn closed_eyes(base: &Grid16, eyes: &[(usize, usize)]) -> Grid16 {
    let mut out = *base;
    if eyes.is_empty() {
        return out;
    }
    let bottom = eyes.iter().map(|&(_, y)| y).max().unwrap_or(0);
    let distinct_rows: usize = {
        let mut ys: Vec<usize> = eyes.iter().map(|&(_, y)| y).collect();
        ys.sort_unstable();
        ys.dedup();
        ys.len()
    };
    let mut min_y_by_x: [Option<usize>; 16] = [None; 16];
    for &(x, y) in eyes {
        if x < 16 {
            min_y_by_x[x] = Some(min_y_by_x[x].map(|m| m.min(y)).unwrap_or(y));
        }
    }
    for &(x, y) in eyes {
        if x >= 16 || y >= 16 {
            continue;
        }
        if distinct_rows > 1 && y == bottom {
            continue;
        }
        let top = min_y_by_x[x].unwrap_or(y);
        let lid = if top > 0 && opaque(base[top - 1][x]) {
            base[top - 1][x]
        } else {
            base[top][x]
        };
        out[y][x] = lid;
    }
    out
}

fn shifted_eyes(base: &Grid16, eyes: &[(usize, usize)], dx: isize) -> Grid16 {
    let mut out = *base;
    if eyes.is_empty() {
        return out;
    }
    // Fill original eye slots with nearest body skin/shell pixel above/side
    let mut eye_colors: Vec<(usize, usize, Rgba)> = Vec::new();
    for &(x, y) in eyes {
        if x < 16 && y < 16 {
            eye_colors.push((x, y, base[y][x]));
            let fill = if y > 0 && opaque(base[y - 1][x]) && !eyes.contains(&(x, y - 1)) {
                base[y - 1][x]
            } else if x > 0 && opaque(base[y][x - 1]) && !eyes.contains(&(x - 1, y)) {
                base[y][x - 1]
            } else if x + 1 < 16 && opaque(base[y][x + 1]) && !eyes.contains(&(x + 1, y)) {
                base[y][x + 1]
            } else {
                base[y][x]
            };
            out[y][x] = fill;
        }
    }
    for (x, y, col) in eye_colors {
        let nx = x as isize + dx;
        if (0..16).contains(&nx) && opaque(base[y][nx as usize]) {
            out[y][nx as usize] = col;
        }
    }
    out
}

fn back_pose_grid(base: &Grid16, eyes: &[(usize, usize)]) -> Grid16 {
    let mut out = *base;
    for &(x, y) in eyes {
        if x < 16 && y < 16 {
            let body_col = if y > 0 && opaque(base[y - 1][x]) && !eyes.contains(&(x, y - 1)) {
                base[y - 1][x]
            } else if x > 0 && opaque(base[y][x - 1]) && !eyes.contains(&(x - 1, y)) {
                base[y][x - 1]
            } else if x + 1 < 16 && opaque(base[y][x + 1]) && !eyes.contains(&(x + 1, y)) {
                base[y][x + 1]
            } else {
                base[y][x]
            };
            // Slightly darkened back-of-head shading
            out[y][x] = mix(body_col, [10, 14, 24, 255], 0.16);
        }
    }
    out
}

fn hands(base: &Grid16, legs_y: usize, up_left: bool) -> Vec<(usize, usize, Rgba)> {
    let row = base[legs_y.saturating_sub(1).min(15)];
    let xs: Vec<usize> = (0..16).filter(|&x| opaque(row[x])).collect();
    if xs.len() < 2 {
        return Vec::new();
    }
    let xl = (xs[0] + 1).min(15);
    let xr = xs[xs.len() - 1].saturating_sub(1);
    let mut dark = [15, 23, 42, 255];
    let mut dark_sum = 999u16;
    let mut light = [248, 250, 252, 255];
    let mut light_sum = 0u16;
    for (y, row_px) in base.iter().enumerate() {
        for &p in row_px {
            if opaque(p) {
                let s = p[0] as u16 + p[1] as u16 + p[2] as u16;
                if s < dark_sum {
                    dark_sum = s;
                    dark = p;
                }
                if y < legs_y && s > light_sum {
                    light_sum = s;
                    light = p;
                }
            }
        }
    }
    let yl = legs_y - usize::from(up_left);
    let yr = legs_y - usize::from(!up_left);
    vec![
        (xl, yl, light),
        (xl, yl + 1, dark),
        (xr, yr, light),
        (xr, yr + 1, dark),
    ]
}

fn compose(
    base: &Grid16,
    legs_y: usize,
    body_dy: isize,
    all_dy: isize,
    lift: Option<u8>,
    groups: &[Option<u8>; 16],
    hand_px: &[(usize, usize, Rgba)],
) -> [Rgba; CELL_W * CELL_H] {
    let mut cell = [CLEAR; CELL_W * CELL_H];
    for (y, row_px) in base.iter().enumerate().skip(legs_y) {
        for (x, &p) in row_px.iter().enumerate() {
            if !opaque(p) {
                continue;
            }
            let dy = if lift.is_some() && groups[x] == lift {
                -1
            } else {
                0
            };
            let yy = y as isize + TOP_PAD as isize + dy + all_dy;
            if yy >= 0 && (yy as usize) < CELL_H {
                cell[yy as usize * CELL_W + x] = p;
            }
        }
    }
    for (y, row_px) in base.iter().enumerate().take(legs_y) {
        for (x, &p) in row_px.iter().enumerate() {
            if opaque(p) {
                let yy = y as isize + TOP_PAD as isize + body_dy + all_dy;
                if yy >= 0 && (yy as usize) < CELL_H {
                    cell[yy as usize * CELL_W + x] = p;
                }
            }
        }
    }
    for &(hx, hy, col) in hand_px {
        let yy = hy as isize + TOP_PAD as isize + all_dy;
        if hx < CELL_W && yy >= 0 && (yy as usize) < CELL_H {
            cell[yy as usize * CELL_W + hx] = col;
        }
    }
    cell
}

fn set_if_opaque(grid: &mut Grid16, x: usize, y: usize, col: Rgba) {
    if x < 16 && y < 16 && opaque(grid[y][x]) {
        grid[y][x] = col;
    }
}

fn build_mascot(
    base: Grid16,
    legs_y: usize,
    eyes: &[(usize, usize)],
    native_facing: FaceDir,
    style: AnimStyle,
) -> MascotSprites {
    let groups = leg_groups(&base, legs_y);
    let closed = closed_eyes(&base, eyes);
    let g_left = shifted_eyes(&base, eyes, -1);
    let g_right = shifted_eyes(&base, eyes, 1);
    let back_g = back_pose_grid(&base, eyes);

    let h_l = hands(&base, legs_y, true);
    let h_r = hands(&base, legs_y, false);

    let (idle, walk, work, sleep, jump) = match style {
        AnimStyle::ClaudeTrot => {
            // Claude: 4-paw crisp diagonal trot, expressive squash-breathe, alternating claw taps
            let wide_eyes = shifted_eyes(&base, eyes, 0);
            let idle = vec![
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
                compose(&base, legs_y, 1, 0, None, &groups, &[]),
                compose(&base, legs_y, 1, 0, None, &groups, &[]),
                compose(&wide_eyes, legs_y, 0, 0, None, &groups, &[]),
                compose(&closed, legs_y, 0, 0, None, &groups, &[]),
                compose(&base, legs_y, 1, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
            ];
            let walk = vec![
                compose(&base, legs_y, 0, 0, Some(0), &groups, &[]),
                compose(&base, legs_y, 1, 0, Some(1), &groups, &[]),
                compose(&base, legs_y, 0, 0, Some(1), &groups, &[]),
                compose(&base, legs_y, 1, 0, Some(0), &groups, &[]),
            ];
            let work = vec![
                compose(&base, legs_y, 1, 0, None, &groups, &h_l),
                compose(&base, legs_y, 0, 0, None, &groups, &h_r),
                compose(&closed, legs_y, 1, 0, None, &groups, &h_l),
                compose(&base, legs_y, 1, 0, None, &groups, &h_r),
            ];
            let sleep = vec![
                compose(&closed, legs_y, 1, 0, None, &groups, &[]),
                compose(&closed, legs_y, 1, 0, None, &groups, &[]),
                compose(&closed, legs_y, 0, 0, None, &groups, &[]),
                compose(&closed, legs_y, 0, 0, None, &groups, &[]),
            ];
            let jump = vec![
                compose(&base, legs_y, 1, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, -1, None, &groups, &[]),
                compose(&base, legs_y, 0, -2, None, &groups, &[]),
                compose(&base, legs_y, 0, -1, None, &groups, &[]),
            ];
            (idle, walk, work, sleep, jump)
        }
        AnimStyle::AntigravityFloat => {
            // Antigravity: weightless float bob in idle, thruster cyan boot glint in jump, swift work
            let mut thrust = base;
            let cyan = hex("#67e8f9");
            set_if_opaque(&mut thrust, 3, 13, cyan);
            set_if_opaque(&mut thrust, 12, 13, cyan);
            let idle = vec![
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, -1, None, &groups, &[]),
                compose(&base, legs_y, 0, -1, None, &groups, &[]),
                compose(&closed, legs_y, 0, -1, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, -1, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
            ];
            let walk = vec![
                compose(&base, legs_y, 0, -1, Some(0), &groups, &[]),
                compose(&thrust, legs_y, 0, -1, None, &groups, &[]),
                compose(&base, legs_y, 0, -1, Some(1), &groups, &[]),
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
            ];
            let mut h_l_cyan = h_l.clone();
            h_l_cyan.push((5, 9, cyan));
            let mut h_r_cyan = h_r.clone();
            h_r_cyan.push((10, 9, cyan));
            let work = vec![
                compose(&base, legs_y, 1, 0, None, &groups, &h_l_cyan),
                compose(&base, legs_y, 1, 0, None, &groups, &h_r_cyan),
                compose(&thrust, legs_y, 0, 0, None, &groups, &h_l_cyan),
                compose(&closed, legs_y, 1, 0, None, &groups, &h_r_cyan),
            ];
            let sleep = vec![
                compose(&closed, legs_y, 1, 0, None, &groups, &[]),
                compose(&closed, legs_y, 1, -1, None, &groups, &[]),
                compose(&closed, legs_y, 0, -1, None, &groups, &[]),
                compose(&closed, legs_y, 0, 0, None, &groups, &[]),
            ];
            let jump = vec![
                compose(&base, legs_y, 1, 0, None, &groups, &[]),
                compose(&thrust, legs_y, 0, -1, None, &groups, &[]),
                compose(&thrust, legs_y, 0, -2, None, &groups, &[]),
                compose(&base, legs_y, 0, -1, None, &groups, &[]),
            ];
            (idle, walk, work, sleep, jump)
        }
        AnimStyle::CodexTerminal => {
            // Codex: CRT cursor blink in idle, live scrolling emerald code on screen in work, dim sleep dot
            let mut code1 = closed;
            let mut code2 = closed;
            let emerald = hex("#4ade80");
            let cyan = hex("#67efff");
            let dim_screen = hex("#3957c3");
            for (x, y) in [(5, 5), (6, 5), (7, 5), (4, 6), (5, 6), (8, 6), (9, 6)] {
                code1[y][x] = emerald;
            }
            for (x, y) in [
                (4, 5),
                (5, 5),
                (8, 5),
                (6, 6),
                (7, 6),
                (9, 6),
                (5, 7),
                (6, 7),
            ] {
                code2[y][x] = if y == 7 { cyan } else { emerald };
            }
            let mut sleep_g = closed;
            sleep_g[6][7] = dim_screen;

            let idle = vec![
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
                compose(&closed, legs_y, 0, 0, None, &groups, &[]),
                compose(&closed, legs_y, 1, 0, None, &groups, &[]),
                compose(&base, legs_y, 1, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
                compose(&closed, legs_y, 0, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
            ];
            let walk = vec![
                compose(&base, legs_y, 0, -1, Some(0), &groups, &[]),
                compose(&closed, legs_y, 0, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, -1, Some(1), &groups, &[]),
                compose(&base, legs_y, 1, 0, None, &groups, &[]),
            ];
            let work = vec![
                compose(&code1, legs_y, 1, 0, None, &groups, &h_l),
                compose(&code2, legs_y, 1, 0, None, &groups, &h_r),
                compose(&base, legs_y, 1, 0, None, &groups, &h_l),
                compose(&code1, legs_y, 1, 0, None, &groups, &h_r),
            ];
            let sleep = vec![
                compose(&closed, legs_y, 1, 0, None, &groups, &[]),
                compose(&sleep_g, legs_y, 1, 0, None, &groups, &[]),
                compose(&closed, legs_y, 0, 0, None, &groups, &[]),
                compose(&sleep_g, legs_y, 0, 0, None, &groups, &[]),
            ];
            let jump = vec![
                compose(&base, legs_y, 1, 0, None, &groups, &[]),
                compose(&code1, legs_y, 0, -1, None, &groups, &[]),
                compose(&code2, legs_y, 0, -2, None, &groups, &[]),
                compose(&base, legs_y, 0, -1, None, &groups, &[]),
            ];
            (idle, walk, work, sleep, jump)
        }
        AnimStyle::CursorPrism => {
            // Cursor: sharp prism specular glint sweeping across obsidian prism + icy caret pulse
            let mut glint_a = base;
            let mut glint_b = base;
            let ice = hex("#bae6fd");
            let glint = hex("#e2e8f0");
            for (x, y) in [(5, 2), (6, 2), (4, 3)] {
                set_if_opaque(&mut glint_a, x, y, glint);
            }
            for (x, y) in [(10, 6), (11, 7), (10, 8)] {
                set_if_opaque(&mut glint_b, x, y, ice);
            }
            let idle = vec![
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
                compose(&glint_a, legs_y, 0, 0, None, &groups, &[]),
                compose(&glint_b, legs_y, 0, 0, None, &groups, &[]),
                compose(&base, legs_y, 1, 0, None, &groups, &[]),
                compose(&closed, legs_y, 0, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
                compose(&closed, legs_y, 0, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
            ];
            let walk = vec![
                compose(&base, legs_y, 0, 0, Some(0), &groups, &[]),
                compose(&glint_b, legs_y, 1, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, Some(1), &groups, &[]),
                compose(&glint_a, legs_y, 0, 0, None, &groups, &[]),
            ];
            let work = vec![
                compose(&glint_a, legs_y, 1, 0, None, &groups, &h_l),
                compose(&glint_b, legs_y, 1, 0, None, &groups, &h_r),
                compose(&base, legs_y, 1, 0, None, &groups, &h_l),
                compose(&closed, legs_y, 1, 0, None, &groups, &h_r),
            ];
            let sleep = vec![
                compose(&closed, legs_y, 1, 0, None, &groups, &[]),
                compose(&closed, legs_y, 1, 0, None, &groups, &[]),
                compose(&closed, legs_y, 0, 0, None, &groups, &[]),
                compose(&closed, legs_y, 0, 0, None, &groups, &[]),
            ];
            let jump = vec![
                compose(&base, legs_y, 1, 0, None, &groups, &[]),
                compose(&glint_a, legs_y, 0, -1, None, &groups, &[]),
                compose(&glint_b, legs_y, 0, -2, None, &groups, &[]),
                compose(&base, legs_y, 0, -1, None, &groups, &[]),
            ];
            (idle, walk, work, sleep, jump)
        }
        AnimStyle::CopilotAviator => {
            // Copilot: gleaming cobalt goggles shimmer + happy bright "^ ^" eyes in jump/cheer
            let mut gleam = base;
            let g_hi = hex("#f8fafc");
            set_if_opaque(&mut gleam, 4, 3, g_hi);
            set_if_opaque(&mut gleam, 11, 3, g_hi);

            let mut happy = base;
            let visor = hex("#0b1020");
            let glow = hex("#a5f3fc");
            happy[7][5] = visor;
            happy[7][6] = visor;
            happy[7][9] = visor;
            happy[7][10] = visor;
            happy[6][5] = glow;
            happy[6][6] = glow;
            happy[6][9] = glow;
            happy[6][10] = glow;

            let idle = vec![
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
                compose(&gleam, legs_y, 0, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
                compose(&base, legs_y, 1, 0, None, &groups, &[]),
                compose(&happy, legs_y, 1, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
                compose(&closed, legs_y, 0, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
            ];
            let walk = vec![
                compose(&base, legs_y, 0, 0, Some(0), &groups, &[]),
                compose(&gleam, legs_y, 1, -1, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, Some(1), &groups, &[]),
                compose(&base, legs_y, 1, 0, None, &groups, &[]),
            ];
            let work = vec![
                compose(&gleam, legs_y, 1, 0, None, &groups, &h_l),
                compose(&base, legs_y, 1, 0, None, &groups, &h_r),
                compose(&happy, legs_y, 1, 0, None, &groups, &h_l),
                compose(&closed, legs_y, 1, 0, None, &groups, &h_r),
            ];
            let sleep = vec![
                compose(&closed, legs_y, 1, 0, None, &groups, &[]),
                compose(&closed, legs_y, 1, 0, None, &groups, &[]),
                compose(&closed, legs_y, 0, 0, None, &groups, &[]),
                compose(&closed, legs_y, 0, 0, None, &groups, &[]),
            ];
            let jump = vec![
                compose(&base, legs_y, 1, 0, None, &groups, &[]),
                compose(&happy, legs_y, 0, -1, None, &groups, &[]),
                compose(&happy, legs_y, 0, -2, None, &groups, &[]),
                compose(&gleam, legs_y, 0, -1, None, &groups, &[]),
            ];
            (idle, walk, work, sleep, jump)
        }
        AnimStyle::Generic => {
            let idle = vec![
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
                compose(&base, legs_y, 1, 0, None, &groups, &[]),
                compose(&base, legs_y, 1, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
                compose(&closed, legs_y, 0, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, None, &groups, &[]),
            ];
            let walk = vec![
                compose(&base, legs_y, 0, 0, Some(0), &groups, &[]),
                compose(&base, legs_y, 1, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, 0, Some(1), &groups, &[]),
                compose(&base, legs_y, 1, 0, None, &groups, &[]),
            ];
            let work = vec![
                compose(&base, legs_y, 1, 0, None, &groups, &h_l),
                compose(&base, legs_y, 1, 0, None, &groups, &h_r),
                compose(&base, legs_y, 1, 0, None, &groups, &h_l),
                compose(&closed, legs_y, 1, 0, None, &groups, &h_r),
            ];
            let sleep = vec![
                compose(&closed, legs_y, 1, 0, None, &groups, &[]),
                compose(&closed, legs_y, 1, 0, None, &groups, &[]),
                compose(&closed, legs_y, 0, 0, None, &groups, &[]),
                compose(&closed, legs_y, 0, 0, None, &groups, &[]),
            ];
            let jump = vec![
                compose(&base, legs_y, 1, 0, None, &groups, &[]),
                compose(&base, legs_y, 0, -1, None, &groups, &[]),
                compose(&base, legs_y, 0, -2, None, &groups, &[]),
                compose(&base, legs_y, 0, -1, None, &groups, &[]),
            ];
            (idle, walk, work, sleep, jump)
        }
    };

    MascotSprites {
        native_facing,
        idle,
        walk,
        work,
        sleep,
        jump,
        gaze_left: compose(&g_left, legs_y, 0, 0, None, &groups, &[]),
        gaze_right: compose(&g_right, legs_y, 0, 0, None, &groups, &[]),
        back: compose(&back_g, legs_y, 0, 0, None, &groups, &[]),
    }
}

fn brand_robot(color_hex: &str) -> MascotSprites {
    let b = hex(color_hex);
    let white = [255, 255, 255, 255];
    let black = [10, 14, 26, 255];
    let pal = [
        ('L', mix(b, white, 0.55)),
        ('M', mix(b, black, 0.18)),
        ('D', mix(b, black, 0.55)),
        ('A', mix(b, white, 0.35)),
        ('V', hex("#0f172a")),
    ];
    let rows = [
        ".......AA.......",
        "....LLLLLLLL....",
        "...MMMMMMMMMM...",
        "...MMVVVVVVMM...",
        "...MMVAVVAVMM...",
        "...MMVVVVVVMM...",
        "...MMMMMMMMMM...",
        "....DDDDDDDD....",
        "..LMMMMMMMMMML..",
        "..DMMAAAAAAMMD..",
        "...DDMMMMMMDD...",
        "....DDDDDDDD....",
        "....DD....DD....",
        "....MM....MM....",
        "...LL......LL...",
        "................",
    ];
    build_mascot(
        parse_grid(&rows, &pal),
        12,
        &[(6, 4), (9, 4)],
        FaceDir::Front,
        AnimStyle::Generic,
    )
}

pub fn build_library() -> HashMap<&'static str, MascotSprites> {
    let mut m = HashMap::new();

    // 1. Claude (Claw'd)
    m.insert(
        "claude",
        build_mascot(
            parse_grid(
                &[
                    "................",
                    "..aaaaaaaaaaaa..",
                    "..abbbbbbbbbbc..",
                    "..bbddbbbbddbc..",
                    "..bbddbbbbddbc..",
                    "..bbbbbbbbbbbc..",
                    "aabbbbbbbbbbbbcc",
                    "eebbbbbbbbbbbbee",
                    "..bbbbbbbbbbbc..",
                    "..cccccccccccc..",
                    "..bb.bb..bb.bb..",
                    "..bb.bb..bb.bb..",
                    "..ee.ee..ee.ee..",
                    "..ff.ff..ff.ff..",
                    "................",
                    "................",
                ],
                &[
                    ('a', hex("#f3a688")),
                    ('b', hex("#d97757")),
                    ('c', hex("#c46345")),
                    ('d', hex("#0f172a")),
                    ('e', hex("#9e472d")),
                    ('f', hex("#5c2617")),
                ],
            ),
            10,
            &[
                (4, 3),
                (5, 3),
                (4, 4),
                (5, 4),
                (10, 3),
                (11, 3),
                (10, 4),
                (11, 4),
            ],
            FaceDir::Front,
            AnimStyle::ClaudeTrot,
        ),
    );

    // 2. Antigravity
    m.insert(
        "antigravity",
        build_mascot(
            parse_grid(
                &[
                    "......RRRR......",
                    ".....RRRRRR.....",
                    "....RAAAAAAR....",
                    "....AAAGGGAA....",
                    "...GGGCCCCGGG...",
                    "...CCEECCEECC...",
                    "...CCEWCCEWCC...",
                    "...CCCCCCCCCC...",
                    "..BBBBBBBBBBBB..",
                    "..BBBB....BBBB..",
                    "..DDD......DDD..",
                    "..DDD......DDD..",
                    "..BBB......BBB..",
                    "..DDD......DDD..",
                    "................",
                    "................",
                ],
                &[
                    ('R', hex("#ef4444")),
                    ('A', hex("#f59e0b")),
                    ('G', hex("#22c55e")),
                    ('C', hex("#06b6d4")),
                    ('B', hex("#3b82f6")),
                    ('D', hex("#1d4ed8")),
                    ('E', hex("#0b1220")),
                    ('W', hex("#f8fafc")),
                ],
            ),
            10,
            &[
                (5, 5),
                (6, 5),
                (9, 5),
                (10, 5),
                (5, 6),
                (6, 6),
                (9, 6),
                (10, 6),
            ],
            FaceDir::Front,
            AnimStyle::AntigravityFloat,
        ),
    );

    // 3. Codex (cloud bot with ">_" screen)
    m.insert(
        "codex",
        build_mascot(
            parse_grid(
                &[
                    "....KKK..KKK....",
                    "..KKHHHKKHBBKK..",
                    ".KHHBBBBBBBBBMK.",
                    "KHBBBBBBBBBBBBMK",
                    "KBBKKKKKKKKKKBMK",
                    "KBKNCNNNNNNNNKMK",
                    "KBKNNCNNNNNNNKMK",
                    "KBKNCNNNNCCCNKMK",
                    "KMBKKKKKKKKKKMSK",
                    ".KMMBBBBBBBBMSK.",
                    "..KKSMMMMMMSKK..",
                    "....KBBCCBBK....",
                    "...KBBBBBBBBK...",
                    "...KSMBBBBMSK...",
                    "....KMMKKMMK....",
                    "....KKK..KKK....",
                ],
                &[
                    ('K', hex("#111939")),
                    ('H', hex("#7dabf9")),
                    ('B', hex("#5884f5")),
                    ('M', hex("#4e76ec")),
                    ('S', hex("#3957c3")),
                    ('N', hex("#222d66")),
                    ('C', hex("#86efff")),
                ],
            ),
            14,
            &[(9, 7), (10, 7), (11, 7)],
            FaceDir::Front,
            AnimStyle::CodexTerminal,
        ),
    );

    // 4. Cursor (obsidian hexagon + iconic white pointer + blinking cyan caret)
    m.insert(
        "cursor",
        build_mascot(
            parse_grid(
                &[
                    ".......HH.......",
                    ".....HHBBHH.....",
                    "...HHBBBBBBHH...",
                    ".KHBBBBBBBBBBHK.",
                    ".KBWWWWWWWWWWBK.",
                    ".KBBBWWWWWWWWBK.",
                    ".KBBBBBWWWWGBBK.",
                    ".KBCCBBBWWGBBBK.",
                    ".KBBBBBBWWBBBBK.",
                    "...SSBBBWWBSS...",
                    ".....SSSSSS.....",
                    "....KBBBBBBK....",
                    "....KHHBBHHK....",
                    "....KBBKKBBK....",
                    "....KBB..BBK....",
                    "....KKK..KKK....",
                ],
                &[
                    ('K', hex("#07090e")),
                    ('B', hex("#11151e")),
                    ('H', hex("#64748b")),
                    ('S', hex("#334155")),
                    ('W', hex("#f8fafc")),
                    ('G', hex("#cbd5e1")),
                    ('C', hex("#7dd3fc")),
                ],
            ),
            14,
            &[(3, 7), (4, 7)],
            FaceDir::Front,
            AnimStyle::CursorPrism,
        ),
    );

    // 5. GitHub Copilot (violet helmet, cobalt aviator goggles, cyan eyes, mint-teal body)
    m.insert(
        "copilot",
        build_mascot(
            parse_grid(
                &[
                    "....KKKKKKKK....",
                    "..KKLLPPPPPLKK..",
                    ".KBBBBBKKBBBBBK.",
                    ".KBWGGBKKBWGGBK.",
                    ".KBBBBBKKBBBBBK.",
                    "KPKVVVVVVVVVVKPK",
                    "KDKVVEEVVEEVVKDK",
                    "KDKVVEEVVEEVVKDK",
                    ".KPVVVVVVVVVVPK.",
                    "..KKPPPPPPPPKK..",
                    "...KKTTTTTTKK...",
                    "....KTMMMMTK....",
                    "....KMMMMMMK....",
                    "....KSSKKSSK....",
                    "....KMM..MMK....",
                    "....KKK..KKK....",
                ],
                &[
                    ('K', hex("#130b2e")),
                    ('L', hex("#c4b5fd")),
                    ('P', hex("#8b5cf6")),
                    ('D', hex("#5b21b6")),
                    ('B', hex("#4f46e5")),
                    ('G', hex("#1e1b4b")),
                    ('W', hex("#e0e7ff")),
                    ('V', hex("#0b1020")),
                    ('E', hex("#67e8f9")),
                    ('T', hex("#6ee7b7")),
                    ('M', hex("#2dd4bf")),
                    ('S', hex("#0d9488")),
                ],
            ),
            14,
            &[
                (5, 6),
                (6, 6),
                (9, 6),
                (10, 6),
                (5, 7),
                (6, 7),
                (9, 7),
                (10, 7),
            ],
            FaceDir::Front,
            AnimStyle::CopilotAviator,
        ),
    );

    // 6. Generic fallback for user-configured custom agents
    m.insert("generic", brand_robot("#7fc4ff"));

    m
}
