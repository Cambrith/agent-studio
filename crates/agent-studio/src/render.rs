use std::collections::HashMap;
use std::path::Path;

use agent_core::model::AgentState;
use image::{ImageBuffer, Rgba as ImgRgba};

use crate::scene::{Canvas, DESK_CENTERS, DayPeriod, NATIVE_H, NATIVE_W, draw_background};
use crate::sim::{Actor, IdleAct, StudioSim};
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
                        c.fill_rect(cx - 10, 49, 20, 1, [col[0], col[1], col[2], 190]);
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
                c.fill_rect(cx - 5, 24, 10, 6, [col[0], col[1], col[2], pulse_alpha]);
                // Subtle screen light bounce onto desk top
                c.fill_rect(cx - 6, 34, 12, 1, [col[0], col[1], col[2], 55]);
            } else if a.seated() && a.act == IdleAct::Sit {
                c.fill_rect(cx - 5, 24, 10, 6, [30, 58, 95, 160]);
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
                // Rising spark pixel beside the monitor
                let ph = (sim.tick / 2 + d * 2) % 8;
                if ph < 4 {
                    let col = state_rgba(a.state);
                    c.set_px(
                        cx + 7,
                        28 - ph as isize,
                        [col[0], col[1], col[2], (230 - ph * 45) as u8],
                    );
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

        // Contact shadow under feet (keeps crossing agents visually distinct!)
        for sx in (px - 4)..=(px + 4) {
            c.set_px(sx, fy, [4, 7, 15, 140]);
        }
        for sx in (px - 3)..=(px + 3) {
            c.set_px(sx, fy + 1, [4, 7, 15, 85]);
        }

        let bob: isize = if actor.float_bob && !actor.seated() {
            if ((tick / 3) + actor.desk_idx) % 4 < 2 {
                -1
            } else {
                0
            }
        } else if actor.state == AgentState::Wait && (tick / 4) % 2 == 1 {
            -1
        } else {
            0
        };

        let pose = if actor.moving {
            if actor.hop {
                AnimPose::Jump
            } else {
                AnimPose::Walk
            }
        } else if actor.state.is_active() && actor.state != AgentState::Wait {
            AnimPose::Work
        } else if actor.act == IdleAct::Nap {
            AnimPose::Sleep
        } else if matches!(actor.act, IdleAct::Stretch | IdleAct::Dance) {
            AnimPose::Jump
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

        // Props anchored directly at the actor's real hand/destination coordinates
        if !actor.moving {
            match actor.act {
                IdleAct::Sip => {
                    // Held mug right at hand height facing the counter (left)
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
                    // Open book held in front of actor next to bookshelf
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
                    ][actor.desk_idx];
                    c.fill_rect(bx, by, 5, 4, cover);
                    c.fill_rect(bx + 2, by, 1, 4, [248, 250, 252, 210]);
                }
                IdleAct::Water => {
                    // Water droplets arc from actor's watering can directly onto plant foliage (x=159..164, y=34..39)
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
                    // Subtle floating zzz
                    let z_x = px + 4;
                    let z_y = top_y - 2 - ((tick / 3) % 2) as isize;
                    c.set_px(z_x, z_y, hex("#94a3b8"));
                    c.set_px(z_x + 1, z_y, hex("#94a3b8"));
                    c.set_px(z_x + 1, z_y + 1, hex("#94a3b8"));
                    c.set_px(z_x, z_y + 2, hex("#94a3b8"));
                    c.set_px(z_x + 1, z_y + 2, hex("#94a3b8"));
                }
                _ => {}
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
