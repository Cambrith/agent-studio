use std::collections::HashMap;
use std::path::Path;

use agent_core::model::AgentState;
use image::{ImageBuffer, Rgba as ImgRgba};

use crate::scene::{Canvas, DESK_CENTERS, DayPeriod, NATIVE_H, NATIVE_W, draw_background};
use crate::sim::{Actor, IdleAct, MoveStyle, StudioSim};
use crate::sprites::{AnimPose, CELL_H, CELL_W, FaceDir, MascotSprites, Rgba, build_library, hex};

pub struct StudioRenderer {
    sprites: HashMap<&'static str, MascotSprites>,
}

impl Default for StudioRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl StudioRenderer {
    pub fn new() -> Self {
        Self {
            sprites: build_library(),
        }
    }

    pub fn render_rgba(&self, sim: &StudioSim, period: DayPeriod) -> Vec<u8> {
        let mut c = Canvas::new(NATIVE_W, NATIVE_H, hex("#090e18"));

        let holding_mug = sim
            .actors
            .iter()
            .flatten()
            .any(|a| !a.moving && a.act == IdleAct::Sip);
        let watering_plant = sim
            .actors
            .iter()
            .flatten()
            .any(|a| !a.moving && a.act == IdleAct::Water);

        // Layer 0 + 1: Background, chairs, plant, desks
        draw_background(&mut c, period, holding_mug, watering_plant, sim.tick);

        // Selected desk subtle floor highlight
        if let Some(ref sel) = sim.selected_key {
            for (d, k) in sim.desk_keys.iter().enumerate() {
                if k.as_deref() == Some(sel.as_str()) {
                    let cx = DESK_CENTERS[d] as isize;
                    if let Some(ref a) = sim.actors[d] {
                        let col = state_rgba(a.state);
                        c.fill_rect(cx - 9, 49, 18, 1, [col[0], col[1], col[2], 190]);
                    }
                }
            }
        }

        // Monitor screen glow + subtle desk reflection (Layer 1/3)
        for (d, cx_f) in DESK_CENTERS.iter().enumerate() {
            let Some(ref a) = sim.actors[d] else {
                continue;
            };
            let cx = *cx_f as isize;
            if a.state.is_active() {
                let col = state_rgba(a.state);
                let pulse_alpha = if (sim.tick / 3).is_multiple_of(2) {
                    145
                } else {
                    205
                };
                c.fill_rect(cx - 4, 24, 8, 6, [col[0], col[1], col[2], pulse_alpha]);
                // Subtle screen light bounce onto desk top
                c.fill_rect(cx - 5, 34, 10, 1, [col[0], col[1], col[2], 55]);
            } else if a.seated() && a.act != IdleAct::Nap {
                let col = match a.act {
                    IdleAct::Compile => [20, 83, 45, 190],
                    IdleAct::Orbit => [30, 64, 175, 185],
                    IdleAct::Cheer => [17, 94, 89, 185],
                    _ => [30, 58, 95, 160],
                };
                c.fill_rect(cx - 4, 24, 8, 6, col);
            }
        }

        // Layer 2: Collect active actors and sort dynamically by foot_y (Painter's Algorithm!)
        let mut draw_order: Vec<&Actor> = sim.actors.iter().flatten().collect();
        draw_order.sort_by(|a, b| {
            a.foot_y
                .partial_cmp(&b.foot_y)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.desk_idx.cmp(&b.desk_idx))
        });

        for actor in draw_order {
            self.draw_actor(&mut c, actor, sim.tick);
        }

        // Layer 3: Crisp pixel-aligned micro-indicators above desk/monitor (no jarring UI boxes)
        for (d, cx_f) in DESK_CENTERS.iter().enumerate() {
            let Some(ref a) = sim.actors[d] else {
                continue;
            };
            let cx = *cx_f as isize;
            if a.state == AgentState::Wait && a.at_desk() {
                // Soft harmonious amber 5x7 notification pip gently bobbing above the monitor
                let bob = if (sim.tick / 3).is_multiple_of(2) {
                    0
                } else {
                    -1
                };
                let py = 14 + bob;
                c.fill_rect(cx - 2, py, 5, 6, hex("#fbbf24"));
                c.fill_rect(cx - 1, py + 1, 3, 4, hex("#fef3c7"));
                c.fill_rect(cx, py + 1, 1, 2, hex("#78350f"));
                c.set_px(cx, py + 4, hex("#78350f"));
            } else if a.state == AgentState::Think && a.at_desk() {
                // 3 pixel-aligned animated thinking dots above the monitor
                let phase = (sim.tick / 2) % 4;
                for i in 0..3isize {
                    let dy = if phase as isize == i { -1 } else { 0 };
                    let col = if phase as isize == i {
                        hex("#e9d5ff")
                    } else {
                        hex("#a855f7")
                    };
                    c.set_px(cx - 2 + i * 2, 20 + dy, col);
                }
            } else if a.state.is_active() && a.at_desk() {
                // Per-agent signature work spark rising beside monitor
                let ph = (sim.tick / 2 + d * 2) % 8;
                if ph < 4 {
                    let spark_col = match a.agent_id.as_str() {
                        "claude" => hex("#f3a688"),
                        "antigravity" => hex("#38bdf8"),
                        "codex" => hex("#4ade80"),
                        "cursor" => hex("#e2e8f0"),
                        "copilot" => {
                            if (sim.tick / 3).is_multiple_of(2) {
                                hex("#6ee7b7")
                            } else {
                                hex("#c4b5fd")
                            }
                        }
                        _ => state_rgba(a.state),
                    };
                    let alpha = (235 - ph * 45) as u8;
                    let sx = cx + 6;
                    let sy = 28 - ph as isize;
                    c.set_px(sx, sy, [spark_col[0], spark_col[1], spark_col[2], alpha]);
                    if a.agent_id == "antigravity" {
                        c.set_px(
                            sx + 1,
                            sy + 1,
                            [spark_col[0], spark_col[1], spark_col[2], alpha / 2],
                        );
                    } else if a.agent_id == "codex" && ph < 2 {
                        c.set_px(
                            sx + 1,
                            sy,
                            [spark_col[0], spark_col[1], spark_col[2], alpha],
                        );
                    }
                }
            }
        }

        c.pixels
    }

    fn draw_actor(&self, c: &mut Canvas, actor: &Actor, tick: usize) {
        let lib_key = actor.mascot.as_str();
        let sprites = self
            .sprites
            .get(lib_key)
            .or_else(|| self.sprites.get("generic"))
            .expect("generic sprite missing");

        let px = actor.pos_x.round() as isize;
        let fy = actor.foot_y.round() as isize;

        // Motion trail for hyper-fast Dash locomotion & DashPace
        if actor.move_style == MoveStyle::Dash && (actor.moving || actor.act == IdleAct::DashPace) {
            for (idx, &(tx, ty)) in actor.trail.iter().enumerate() {
                let tpx = tx.round() as isize;
                let tfy = ty.round() as isize;
                if (tpx - px).abs() >= 1 || (tfy - fy).abs() >= 1 {
                    let alpha = if idx == 0 { 115 } else { 55 };
                    let ghost = [186, 230, 253, alpha];
                    c.fill_rect(tpx - 2, tfy - 10, 4, 6, ghost);
                }
            }
        }

        // Contact shadow under feet (shrinks gracefully when hovering/jumping high!)
        let is_hover = !actor.moving && actor.act == IdleAct::Hover;
        let shadow_half = if is_hover { 2 } else { 4 };
        for sx in (px - shadow_half)..=(px + shadow_half) {
            c.set_px(sx, fy, [4, 7, 15, if is_hover { 95 } else { 140 }]);
        }
        if !is_hover {
            for sx in (px - 3)..=(px + 3) {
                c.set_px(sx, fy + 1, [4, 7, 15, 85]);
            }
        }

        // Zero-G ground propulsion ring when hovering or gliding
        if actor.move_style == MoveStyle::ZeroG && (actor.moving || actor.act == IdleAct::Hover) {
            let pulse = (tick / 2) % 3;
            let rw = if pulse == 0 { 3 } else { 2 };
            for rx in (px - rw)..=(px + rw) {
                if (rx - px).abs() != 1 || pulse != 1 {
                    c.set_px(rx, fy + 1, [56, 189, 248, 175]);
                }
            }
        }

        let hover_lift: isize = if !actor.moving && actor.act == IdleAct::Hover {
            match (tick / 3) % 4 {
                0 => -3,
                1 | 2 => -4,
                _ => -3,
            }
        } else if !actor.moving && actor.act == IdleAct::Stargaze {
            -2
        } else {
            0
        };

        let bob: isize = if hover_lift != 0 {
            hover_lift
        } else if actor.float_bob() && !actor.seated() {
            if ((tick / 3) + actor.desk_idx) % 4 < 2 {
                -1
            } else {
                0
            }
        } else if actor.move_style == MoveStyle::Bounce && actor.moving {
            if (tick / 2).is_multiple_of(2) { -1 } else { 0 }
        } else if actor.state == AgentState::Wait && (tick / 4) % 2 == 1 {
            -1
        } else {
            0
        };

        let pose = if actor.moving {
            if actor.hop() && actor.move_style != MoveStyle::ZeroG {
                AnimPose::Jump
            } else {
                AnimPose::Walk
            }
        } else if actor.state.is_active() && actor.state != AgentState::Wait {
            AnimPose::Work
        } else if actor.act == IdleAct::Nap {
            AnimPose::Sleep
        } else if matches!(
            actor.act,
            IdleAct::Stretch | IdleAct::Dance | IdleAct::Cheer | IdleAct::Hover
        ) {
            AnimPose::Jump
        } else if matches!(
            actor.act,
            IdleAct::Sketch | IdleAct::Compile | IdleAct::RadarPing
        ) {
            AnimPose::Work
        } else if actor.facing == FaceDir::Back {
            AnimPose::Back
        } else {
            AnimPose::Idle
        };

        let anim_idx = match pose {
            AnimPose::Walk => (tick + actor.desk_idx * 2) / 2,
            AnimPose::Work => (tick + actor.desk_idx) / actor.tempo.max(1),
            AnimPose::Sleep => (tick + actor.desk_idx) / 5,
            AnimPose::Jump => (tick + actor.desk_idx) / 2,
            AnimPose::Idle | AnimPose::Back => (tick + actor.desk_idx * 3) / 3,
        };

        // Determine horizontal mirror based on sprite's native facing!
        let flip_x = match (sprites.native_facing, actor.facing) {
            (FaceDir::Left, FaceDir::Right) => true,
            (FaceDir::Left, _) => false,
            (_, FaceDir::Left) => true,
            _ => false,
        };

        // Pick frame (handling directional eye gaze relative to mirroring)
        let frame_dir = if flip_x && actor.facing == FaceDir::Left {
            FaceDir::Right // mirrored gaze_right -> eyes shift left
        } else {
            actor.facing
        };
        let frame = sprites.frame(pose, frame_dir, anim_idx);

        let top_y = fy - 16 + bob;
        let left_x = px - 8;

        for sy in 0..CELL_H {
            for sx in 0..CELL_W {
                let src_x = if flip_x { CELL_W - 1 - sx } else { sx };
                let p = frame[sy * CELL_W + src_x];
                if p[3] > 0 {
                    c.set_px(left_x + sx as isize, top_y + sy as isize, p);
                }
            }
        }

        // Props & signature micro-effects anchored at real actor coordinates
        if !actor.moving {
            match actor.act {
                IdleAct::Sip => {
                    let mx = if actor.facing == FaceDir::Left {
                        px - 7
                    } else {
                        px + 4
                    };
                    let my = top_y + 9 + if (tick / 3).is_multiple_of(2) { 0 } else { 1 };
                    c.fill_rect(mx, my, 3, 3, hex("#e2e8f0"));
                    c.set_px(
                        mx + 1,
                        my - 1,
                        [148, 163, 184, if tick.is_multiple_of(2) { 200 } else { 80 }],
                    );
                }
                IdleAct::Read => {
                    let bx = if actor.facing == FaceDir::Right {
                        px + 4
                    } else {
                        px - 8
                    };
                    let by = top_y + 9;
                    let cover = [
                        hex("#d97757"),
                        hex("#60a5fa"),
                        hex("#fbbf24"),
                        hex("#a78bfa"),
                        hex("#2dd4bf"),
                    ][actor.desk_idx % 5];
                    c.fill_rect(bx, by, 5, 4, cover);
                    c.fill_rect(bx + 2, by, 1, 4, [248, 250, 252, 215]);
                    if (tick / 5).is_multiple_of(2) {
                        c.set_px(bx + 3, by, [248, 250, 252, 220]);
                    }
                }
                IdleAct::Water => {
                    let can_x = px + 6;
                    let can_y = top_y + 7;
                    c.fill_rect(can_x, can_y, 3, 2, hex("#94a3b8"));
                    for i in 0..3isize {
                        let phase = ((tick / 2) as isize + i) % 4;
                        let dx = can_x + 2 + i;
                        let dy = can_y + 1 + phase;
                        c.set_px(dx, dy, hex("#67e8f9"));
                    }
                }
                IdleAct::Nap => {
                    let z_x = px + 4;
                    let z_y = top_y - 2 - ((tick / 3) % 2) as isize;
                    c.set_px(z_x, z_y, hex("#94a3b8"));
                    c.set_px(z_x + 1, z_y, hex("#94a3b8"));
                    c.set_px(z_x + 1, z_y + 1, hex("#94a3b8"));
                    c.set_px(z_x, z_y + 2, hex("#94a3b8"));
                    c.set_px(z_x + 1, z_y + 2, hex("#94a3b8"));
                }
                IdleAct::Sketch => {
                    // Warm terracotta notepad + animated amber stylus dot on desk
                    let pad_x = px - 2;
                    let pad_y = top_y + 9;
                    c.fill_rect(pad_x, pad_y, 5, 3, hex("#f8fafc"));
                    c.fill_rect(pad_x, pad_y, 5, 1, hex("#d97757"));
                    let pen_dx = ((tick / 2) % 3) as isize + 1;
                    c.set_px(pad_x + pen_dx, pad_y + 1, hex("#f59e0b"));
                }
                IdleAct::Ponder => {
                    // Rotating terracotta 3x3 asterisk above Claude while pacing
                    let cx_p = px + 5;
                    let cy_p = top_y - 3 - ((tick / 4) % 2) as isize;
                    let warm = hex("#f3a688");
                    c.set_px(cx_p, cy_p, warm);
                    if (tick / 3).is_multiple_of(2) {
                        c.set_px(cx_p - 1, cy_p, warm);
                        c.set_px(cx_p + 1, cy_p, warm);
                        c.set_px(cx_p, cy_p - 1, warm);
                        c.set_px(cx_p, cy_p + 1, warm);
                    } else {
                        c.set_px(cx_p - 1, cy_p - 1, warm);
                        c.set_px(cx_p + 1, cy_p - 1, warm);
                        c.set_px(cx_p - 1, cy_p + 1, warm);
                        c.set_px(cx_p + 1, cy_p + 1, warm);
                    }
                }
                IdleAct::Hover => {
                    // Two orbiting cyan/amber starlight particles around levitating Antigravity
                    let offsets: [(isize, isize); 4] = [(-8, 6), (0, 2), (8, 6), (0, 11)];
                    let p0 = offsets[(tick / 2) % 4];
                    let p1 = offsets[(tick / 2 + 2) % 4];
                    c.set_px(px + p0.0, top_y + p0.1, hex("#38bdf8"));
                    c.set_px(px + p1.0, top_y + p1.1, hex("#fde047"));
                }
                IdleAct::Stargaze => {
                    // Shimmering starlight near window glass
                    let star = if (tick / 2).is_multiple_of(2) {
                        hex("#fef08a")
                    } else {
                        hex("#7dd3fc")
                    };
                    c.set_px(px - 6, top_y - 1, star);
                    c.set_px(px - 7, top_y, [star[0], star[1], star[2], 140]);
                    c.set_px(px - 5, top_y, [star[0], star[1], star[2], 140]);
                }
                IdleAct::Orbit => {
                    // Twin planetary pixels orbiting above head at desk
                    let ox = match (tick / 2) % 4 {
                        0 => -6,
                        1 => 0,
                        2 => 6,
                        _ => 0,
                    };
                    let oy = if ((tick / 2) % 4) == 1 { -4 } else { -2 };
                    c.set_px(px + ox, top_y + oy, hex("#60a5fa"));
                    c.set_px(px - ox, top_y - oy - 3, hex("#c084fc"));
                }
                IdleAct::Compile => {
                    // 3-column cascading emerald/cyan code droplets in front of Codex
                    for col_i in 0..3isize {
                        let drop_y = top_y + 4 + ((tick as isize / 2 + col_i * 2) % 7);
                        let dx = px - 3 + col_i * 3;
                        c.set_px(dx, drop_y, hex("#4ade80"));
                        c.set_px(dx, drop_y - 1, [34, 197, 94, 130]);
                    }
                }
                IdleAct::ScanShelf => {
                    // Sweeping emerald laser line scanning books on the shelf
                    let sy = top_y + 2 + ((tick / 2) % 9) as isize;
                    c.fill_rect(px + 6, sy, 5, 1, hex("#4ade80"));
                    c.set_px(px + 5, sy, [74, 222, 128, 120]);
                }
                IdleAct::LaserScan => {
                    // Silver-cyan wireframe brackets & sweeping scan pixel
                    let bx = px + if actor.facing == FaceDir::Left { -8 } else { 5 };
                    let by = top_y + 4;
                    let ice = hex("#7dd3fc");
                    c.set_px(bx, by, ice);
                    c.set_px(bx + 1, by, ice);
                    c.set_px(bx, by + 1, ice);
                    c.set_px(bx + 4, by + 5, ice);
                    c.set_px(bx + 3, by + 5, ice);
                    c.set_px(bx + 4, by + 4, ice);
                    let diag = (tick % 4) as isize;
                    c.set_px(bx + 1 + diag, by + 1 + diag, hex("#f8fafc"));
                }
                IdleAct::DashPace => {
                    // Crisp blinking caret alongside Cursor during dashes
                    if (tick / 2).is_multiple_of(2) {
                        c.fill_rect(px + 6, top_y + 3, 1, 3, hex("#f8fafc"));
                    }
                }
                IdleAct::RadarPing => {
                    // Expanding sonar ring pixels pulsing from Copilot's aviator visor
                    let wave = (tick / 2) % 4;
                    let dir: isize = if actor.facing == FaceDir::Left { -1 } else { 1 };
                    let rx = px + dir * (6 + wave as isize * 2);
                    let ry = top_y + 4;
                    let col = if wave < 2 {
                        hex("#67e8f9")
                    } else {
                        hex("#c4b5fd")
                    };
                    let alpha = (230 - wave * 50) as u8;
                    c.set_px(rx, ry - 1, [col[0], col[1], col[2], alpha]);
                    c.set_px(rx + dir, ry, [col[0], col[1], col[2], alpha]);
                    c.set_px(rx, ry + 1, [col[0], col[1], col[2], alpha]);
                }
                IdleAct::Cheer => {
                    // Mint-teal and violet celebration confetti sparks
                    let pop = ((tick / 2) % 3) as isize;
                    c.set_px(px - 6 - pop, top_y + 1 - pop, hex("#6ee7b7"));
                    c.set_px(px + 6 + pop, top_y + 1 - pop, hex("#c4b5fd"));
                    c.set_px(px - 5, top_y - 2 - pop, hex("#67e8f9"));
                    c.set_px(px + 5, top_y - 2 - pop, hex("#fde047"));
                }
                IdleAct::Dance => {
                    // Floating 3x4 pixel musical note above Copilot / dancers
                    let nx = px + 5;
                    let ny = top_y - 3 - ((tick / 2) % 3) as isize;
                    let note = hex("#6ee7b7");
                    c.set_px(nx + 1, ny, note);
                    c.set_px(nx + 2, ny, note);
                    c.set_px(nx + 1, ny + 1, note);
                    c.set_px(nx, ny + 2, note);
                    c.set_px(nx + 1, ny + 2, note);
                }
                IdleAct::Stretch => {
                    // Gentle teal breathing aura at both sides
                    let aura = [
                        45,
                        212,
                        191,
                        if (tick / 2).is_multiple_of(2) {
                            170
                        } else {
                            80
                        },
                    ];
                    c.set_px(px - 7, top_y + 6, aura);
                    c.set_px(px + 7, top_y + 6, aura);
                }
                IdleAct::Sit | IdleAct::Look | IdleAct::None => {}
            }
        }
    }
}

pub fn state_rgba(st: AgentState) -> Rgba {
    match st {
        AgentState::Edit => hex("#4ade80"),
        AgentState::Read => hex("#60a5fa"),
        AgentState::Run => hex("#2dd4bf"),
        AgentState::Think => hex("#c084fc"),
        AgentState::Wait => hex("#fbbf24"),
        AgentState::Idle => hex("#64748b"),
    }
}

/// Saves a crisp nearest-neighbor scaled PNG for visual verification or docs.
pub fn save_scaled_png(rgba: &[u8], scale: u32, path: &Path) -> Result<(), String> {
    let out_w = NATIVE_W as u32 * scale;
    let out_h = NATIVE_H as u32 * scale;
    let mut img: ImageBuffer<ImgRgba<u8>, Vec<u8>> = ImageBuffer::new(out_w, out_h);
    for y in 0..out_h {
        let sy = (y / scale) as usize;
        for x in 0..out_w {
            let sx = (x / scale) as usize;
            let idx = (sy * NATIVE_W + sx) * 4;
            img.put_pixel(
                x,
                y,
                ImgRgba([rgba[idx], rgba[idx + 1], rgba[idx + 2], rgba[idx + 3]]),
            );
        }
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    img.save(path).map_err(|e| e.to_string())
}
