use std::collections::HashMap;

use agent_core::model::{AgentGroup, AgentState};

use crate::scene::{DESK_CENTERS, LANE_LEFT_Y, LANE_RIGHT_Y, SEATED_FOOT_Y, SpotId, anchor_for};
use crate::sprites::FaceDir;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdleAct {
    None,
    Sit,
    Sip,
    Look,
    Read,
    Water,
    Stretch,
    Nap,
    Dance,
}

#[derive(Debug, Clone, Copy)]
struct Beat {
    spot: Option<SpotId>,
    dx: f32,
    act: IdleAct,
    ticks: u16,
}

#[derive(Debug, Clone, Copy)]
struct Persona {
    speed: f32,
    tempo: usize,
    hop: bool,
    float_bob: bool,
    beats: &'static [Beat],
}

const CLAUDE_BEATS: &[Beat] = &[
    Beat {
        spot: None,
        dx: 0.0,
        act: IdleAct::Sit,
        ticks: 14,
    },
    Beat {
        spot: Some(SpotId::Coffee),
        dx: 0.0,
        act: IdleAct::Sip,
        ticks: 10,
    },
    Beat {
        spot: Some(SpotId::Window),
        dx: 0.0,
        act: IdleAct::Look,
        ticks: 8,
    },
    Beat {
        spot: None,
        dx: 0.0,
        act: IdleAct::Sit,
        ticks: 12,
    },
    Beat {
        spot: Some(SpotId::Shelf),
        dx: 0.0,
        act: IdleAct::Read,
        ticks: 12,
    },
];
const ANTIGRAVITY_BEATS: &[Beat] = &[
    Beat {
        spot: None,
        dx: 0.0,
        act: IdleAct::Sit,
        ticks: 8,
    },
    Beat {
        spot: Some(SpotId::Window),
        dx: 0.0,
        act: IdleAct::Look,
        ticks: 8,
    },
    Beat {
        spot: Some(SpotId::Shelf),
        dx: 0.0,
        act: IdleAct::Read,
        ticks: 8,
    },
    Beat {
        spot: Some(SpotId::Plant),
        dx: 0.0,
        act: IdleAct::Water,
        ticks: 8,
    },
    Beat {
        spot: Some(SpotId::LoungeRight),
        dx: 0.0,
        act: IdleAct::Stretch,
        ticks: 6,
    },
];
const CODEX_BEATS: &[Beat] = &[
    Beat {
        spot: None,
        dx: 0.0,
        act: IdleAct::Sit,
        ticks: 10,
    },
    Beat {
        spot: Some(SpotId::LoungeLeft),
        dx: 0.0,
        act: IdleAct::Stretch,
        ticks: 6,
    },
    Beat {
        spot: Some(SpotId::Window),
        dx: 0.0,
        act: IdleAct::Look,
        ticks: 12,
    },
    Beat {
        spot: None,
        dx: 0.0,
        act: IdleAct::Nap,
        ticks: 16,
    },
];
const CURSOR_BEATS: &[Beat] = &[
    Beat {
        spot: None,
        dx: 0.0,
        act: IdleAct::Sit,
        ticks: 14,
    },
    Beat {
        spot: Some(SpotId::Plant),
        dx: 0.0,
        act: IdleAct::Water,
        ticks: 8,
    },
    Beat {
        spot: Some(SpotId::Coffee),
        dx: 0.0,
        act: IdleAct::Sip,
        ticks: 8,
    },
    Beat {
        spot: Some(SpotId::Shelf),
        dx: 0.0,
        act: IdleAct::Read,
        ticks: 8,
    },
];
const COPILOT_BEATS: &[Beat] = &[
    Beat {
        spot: Some(SpotId::LoungeLeft),
        dx: 0.0,
        act: IdleAct::Look,
        ticks: 4,
    },
    Beat {
        spot: Some(SpotId::LoungeRight),
        dx: 0.0,
        act: IdleAct::Look,
        ticks: 4,
    },
    Beat {
        spot: None,
        dx: 0.0,
        act: IdleAct::Sit,
        ticks: 10,
    },
    Beat {
        spot: Some(SpotId::Coffee),
        dx: 0.0,
        act: IdleAct::Sip,
        ticks: 8,
    },
    Beat {
        spot: Some(SpotId::Plant),
        dx: 0.0,
        act: IdleAct::Water,
        ticks: 8,
    },
];
const GEMINI_BEATS: &[Beat] = &[
    Beat {
        spot: Some(SpotId::Window),
        dx: 0.0,
        act: IdleAct::Look,
        ticks: 14,
    },
    Beat {
        spot: None,
        dx: 0.0,
        act: IdleAct::Sit,
        ticks: 10,
    },
    Beat {
        spot: Some(SpotId::LoungeRight),
        dx: 0.0,
        act: IdleAct::Dance,
        ticks: 8,
    },
];
const DEEPSEEK_BEATS: &[Beat] = &[
    Beat {
        spot: Some(SpotId::Plant),
        dx: 0.0,
        act: IdleAct::Water,
        ticks: 10,
    },
    Beat {
        spot: None,
        dx: 0.0,
        act: IdleAct::Sit,
        ticks: 12,
    },
    Beat {
        spot: Some(SpotId::Coffee),
        dx: 0.0,
        act: IdleAct::Sip,
        ticks: 8,
    },
    Beat {
        spot: None,
        dx: 0.0,
        act: IdleAct::Nap,
        ticks: 14,
    },
];
const GENERIC_BEATS: &[Beat] = &[
    Beat {
        spot: None,
        dx: 0.0,
        act: IdleAct::Sit,
        ticks: 12,
    },
    Beat {
        spot: Some(SpotId::LoungeLeft),
        dx: 0.0,
        act: IdleAct::Dance,
        ticks: 6,
    },
    Beat {
        spot: Some(SpotId::Coffee),
        dx: 0.0,
        act: IdleAct::Sip,
        ticks: 8,
    },
];

fn persona_for(id: &str) -> Persona {
    match id {
        "claude" => Persona {
            speed: 1.0,
            tempo: 1,
            hop: false,
            float_bob: false,
            beats: CLAUDE_BEATS,
        },
        "antigravity" => Persona {
            speed: 1.6,
            tempo: 1,
            hop: true,
            float_bob: false,
            beats: ANTIGRAVITY_BEATS,
        },
        "codex" => Persona {
            speed: 1.2,
            tempo: 2,
            hop: false,
            float_bob: true,
            beats: CODEX_BEATS,
        },
        "cursor" => Persona {
            speed: 1.4,
            tempo: 1,
            hop: false,
            float_bob: false,
            beats: CURSOR_BEATS,
        },
        "copilot" => Persona {
            speed: 1.8,
            tempo: 1,
            hop: false,
            float_bob: false,
            beats: COPILOT_BEATS,
        },
        "gemini" => Persona {
            speed: 0.9,
            tempo: 2,
            hop: false,
            float_bob: false,
            beats: GEMINI_BEATS,
        },
        "deepseek" => Persona {
            speed: 0.85,
            tempo: 2,
            hop: false,
            float_bob: true,
            beats: DEEPSEEK_BEATS,
        },
        _ => Persona {
            speed: 1.3,
            tempo: 1,
            hop: false,
            float_bob: false,
            beats: GENERIC_BEATS,
        },
    }
}

fn preferred_desk(id: &str) -> usize {
    match id {
        "claude" => 0,
        "antigravity" => 1,
        "codex" => 2,
        "cursor" => 3,
        _ => id
            .bytes()
            .fold(7usize, |acc, b| (acc * 31 + b as usize) % 4),
    }
}

#[derive(Debug, Clone)]
pub struct Actor {
    pub desk_idx: usize,
    pub key: String,
    pub agent_id: String,
    pub mascot: String,
    pub state: AgentState,
    pub subagents: usize,
    pub pos_x: f32,
    pub foot_y: f32,
    pub facing: FaceDir,
    pub moving: bool,
    pub act: IdleAct,
    pub tempo: usize,
    pub hop: bool,
    pub float_bob: bool,
    beat_idx: usize,
    arrived_beat: Option<usize>,
    beat_left: u16,
    reserved_spot: Option<SpotId>,
}

impl Actor {
    pub fn at_desk(&self) -> bool {
        !self.moving
            && (self.pos_x - DESK_CENTERS[self.desk_idx]).abs() < 0.6
            && (self.foot_y - SEATED_FOOT_Y).abs() < 0.6
    }

    pub fn seated(&self) -> bool {
        self.at_desk()
            && (self.state.is_active() || matches!(self.act, IdleAct::Sit | IdleAct::Nap))
    }
}

pub struct StudioSim {
    pub desk_keys: [Option<String>; 4],
    pub actors: [Option<Actor>; 4],
    pub tick: usize,
    pub selected_key: Option<String>,
    pub hovered_slot: Option<usize>,
}

impl Default for StudioSim {
    fn default() -> Self {
        Self::new()
    }
}

impl StudioSim {
    pub fn new() -> Self {
        Self {
            desk_keys: [None, None, None, None],
            actors: [None, None, None, None],
            tick: 0,
            selected_key: None,
            hovered_slot: None,
        }
    }

    pub fn sync_agents(&mut self, agents: &[AgentGroup]) {
        let visible: Vec<&AgentGroup> = agents.iter().take(4).collect();
        let active_keys: Vec<&str> = visible.iter().map(|a| a.key.as_str()).collect();

        // Clear departed agents
        for d in 0..4 {
            if let Some(ref k) = self.desk_keys[d]
                && !active_keys.contains(&k.as_str())
            {
                self.desk_keys[d] = None;
                self.actors[d] = None;
            }
        }

        // Assign stable desks to newly arrived agents
        for a in &visible {
            if self
                .desk_keys
                .iter()
                .any(|k| k.as_deref() == Some(a.key.as_str()))
            {
                // Update existing actor state
                if let Some(d) = self
                    .desk_keys
                    .iter()
                    .position(|k| k.as_deref() == Some(a.key.as_str()))
                    && let Some(ref mut act) = self.actors[d]
                {
                    act.state = a.state;
                    act.subagents = a.subagents;
                    act.mascot = a.mascot.clone();
                }
                continue;
            }
            let pref = preferred_desk(&a.id);
            for offset in 0..4 {
                let d = (pref + offset) % 4;
                if self.desk_keys[d].is_none() {
                    self.desk_keys[d] = Some(a.key.clone());
                    let p = persona_for(&a.id);
                    let enter_x = if d < 2 { -8.0 } else { 184.0 };
                    let enter_face = if d < 2 { FaceDir::Right } else { FaceDir::Left };
                    let start_beat =
                        a.key.bytes().fold(0usize, |acc, b| acc + b as usize) % p.beats.len();
                    self.actors[d] = Some(Actor {
                        desk_idx: d,
                        key: a.key.clone(),
                        agent_id: a.id.clone(),
                        mascot: a.mascot.clone(),
                        state: a.state,
                        subagents: a.subagents,
                        pos_x: enter_x,
                        foot_y: if d < 2 { LANE_RIGHT_Y } else { LANE_LEFT_Y },
                        facing: enter_face,
                        moving: true,
                        act: IdleAct::None,
                        tempo: p.tempo,
                        hop: p.hop,
                        float_bob: p.float_bob,
                        beat_idx: start_beat,
                        arrived_beat: None,
                        beat_left: 0,
                        reserved_spot: None,
                    });
                    break;
                }
            }
        }
    }

    pub fn step(&mut self) {
        self.tick = (self.tick + 1) % 10_000;

        // Collect currently reserved exclusive spots
        let mut occupied: HashMap<SpotId, usize> = HashMap::new();
        for (d, slot) in self.actors.iter().enumerate() {
            if let Some(a) = slot
                && !a.state.is_active()
                && let Some(sp) = a.reserved_spot
            {
                occupied.insert(sp, d);
            }
        }

        // Snapshot X positions for subtle vertical crossing separation
        let xs: [Option<f32>; 4] = [
            self.actors[0].as_ref().map(|a| a.pos_x),
            self.actors[1].as_ref().map(|a| a.pos_x),
            self.actors[2].as_ref().map(|a| a.pos_x),
            self.actors[3].as_ref().map(|a| a.pos_x),
        ];

        for d in 0..4 {
            if self.hovered_slot == Some(d) {
                continue;
            }
            let Some(mut actor) = self.actors[d].take() else {
                continue;
            };
            let pers = persona_for(&actor.agent_id);

            if actor.state.is_active() {
                // Release any idle spot reservation immediately when work begins
                if let Some(sp) = actor.reserved_spot.take() {
                    occupied.remove(&sp);
                }
                let anchor = anchor_for(SpotId::Desk(d));
                let speed = pers.speed.max(1.8);
                let arrived = move_2d(&mut actor, anchor.x, anchor.foot_y, speed, d, &xs);
                actor.act = IdleAct::None;
                if arrived {
                    actor.moving = false;
                    actor.facing = anchor.face;
                } else {
                    actor.moving = true;
                }
            } else {
                // Idle persona choreography with occupancy locks
                let mut chosen = pers.beats[actor.beat_idx % pers.beats.len()];
                let mut target_spot = chosen.spot.unwrap_or(SpotId::Desk(d));
                let mut target_anchor = anchor_for(target_spot);

                if target_anchor.exclusive {
                    let taken_by_other = occupied
                        .get(&target_spot)
                        .map(|&owner| owner != d)
                        .unwrap_or(false);
                    if taken_by_other {
                        // Advance to a free beat so agents NEVER stack at Coffee/Plant/Window/Shelf
                        for advance in 1..=pers.beats.len() {
                            let cand_idx = (actor.beat_idx + advance) % pers.beats.len();
                            let cand = pers.beats[cand_idx];
                            let cand_spot = cand.spot.unwrap_or(SpotId::Desk(d));
                            let cand_anchor = anchor_for(cand_spot);
                            let busy = cand_anchor.exclusive
                                && occupied
                                    .get(&cand_spot)
                                    .map(|&owner| owner != d)
                                    .unwrap_or(false);
                            if !busy {
                                actor.beat_idx = cand_idx;
                                actor.arrived_beat = None;
                                chosen = cand;
                                target_spot = cand_spot;
                                target_anchor = cand_anchor;
                                break;
                            }
                        }
                    }
                    if target_anchor.exclusive
                        && !occupied
                            .get(&target_spot)
                            .map(|&owner| owner != d)
                            .unwrap_or(false)
                    {
                        occupied.insert(target_spot, d);
                        actor.reserved_spot = Some(target_spot);
                    }
                } else if let Some(prev) = actor.reserved_spot.take() {
                    occupied.remove(&prev);
                }

                let goal_x = target_anchor.x + chosen.dx;
                let arrived = move_2d(&mut actor, goal_x, target_anchor.foot_y, pers.speed, d, &xs);
                if !arrived {
                    actor.moving = true;
                    actor.act = IdleAct::None;
                } else {
                    actor.moving = false;
                    if actor.arrived_beat != Some(actor.beat_idx) {
                        actor.arrived_beat = Some(actor.beat_idx);
                        actor.beat_left = chosen.ticks * 3; // 125ms ticks (~0.375s per beat unit)
                        actor.act = chosen.act;
                        actor.facing = target_anchor.face;
                    } else {
                        if actor.act == IdleAct::Dance && self.tick.is_multiple_of(4) {
                            actor.facing = match actor.facing {
                                FaceDir::Left => FaceDir::Right,
                                _ => FaceDir::Left,
                            };
                        }
                        actor.beat_left = actor.beat_left.saturating_sub(1);
                        if actor.beat_left == 0 {
                            actor.beat_idx = (actor.beat_idx + 1) % pers.beats.len();
                            if let Some(prev) = actor.reserved_spot.take() {
                                occupied.remove(&prev);
                            }
                        }
                    }
                }
            }

            self.actors[d] = Some(actor);
        }
    }

    pub fn slot_at_native(&self, nx: f32, ny: f32) -> Option<usize> {
        // Check actor bodies first (in front-to-back order)
        for (d, slot) in self.actors.iter().enumerate() {
            if let Some(a) = slot
                && (nx - a.pos_x).abs() <= 9.0
                && ny >= a.foot_y - 16.0
                && ny <= a.foot_y + 2.0
            {
                return Some(d);
            }
        }
        // Then check desk area
        if (22.0..=48.0).contains(&ny) {
            for (d, &cx) in DESK_CENTERS.iter().enumerate() {
                if self.actors[d].is_some() && (nx - cx).abs() <= 11.0 {
                    return Some(d);
                }
            }
        }
        None
    }
}

/// 2D waypoint pathing using dual-lane walkway (leftward on upper lane, rightward on lower lane)
/// plus soft vertical anti-overlap nudge when two walkers are horizontally close.
fn move_2d(
    actor: &mut Actor,
    goal_x: f32,
    goal_y: f32,
    speed: f32,
    self_idx: usize,
    all_xs: &[Option<f32>; 4],
) -> bool {
    let dx = goal_x - actor.pos_x;
    let dy = goal_y - actor.foot_y;

    if dx.abs() < 0.25 && dy.abs() < 0.25 {
        actor.pos_x = goal_x;
        actor.foot_y = goal_y;
        return true;
    }

    // If horizontally separated (> 2 px), travel along the appropriate corridor lane
    if dx.abs() > 2.0 {
        let base_lane = if dx < 0.0 { LANE_LEFT_Y } else { LANE_RIGHT_Y };
        // Soft vertical offset if another actor is within 14 px horizontally
        let nearby = all_xs.iter().enumerate().any(|(i, ox)| {
            i != self_idx && ox.map(|x| (x - actor.pos_x).abs() < 14.0).unwrap_or(false)
        });
        let lane_y = if nearby {
            base_lane
                + if self_idx.is_multiple_of(2) {
                    -1.5
                } else {
                    1.5
                }
        } else {
            base_lane
        };

        let ldy = lane_y - actor.foot_y;
        if ldy.abs() > 0.5 {
            let step_y = speed.min(ldy.abs());
            actor.foot_y += if ldy > 0.0 { step_y } else { -step_y };
            actor.facing = if dx < 0.0 {
                FaceDir::Left
            } else {
                FaceDir::Right
            };
            return false;
        }
        let step_x = speed.min(dx.abs());
        actor.pos_x += if dx > 0.0 { step_x } else { -step_x };
        actor.facing = if dx < 0.0 {
            FaceDir::Left
        } else {
            FaceDir::Right
        };
        return false;
    }

    // Horizontally aligned: move directly to destination (x, goal_y)
    actor.pos_x = goal_x;
    if dy.abs() > 0.25 {
        let step_y = speed.min(dy.abs());
        actor.foot_y += if dy > 0.0 { step_y } else { -step_y };
        return false;
    }
    actor.foot_y = goal_y;
    true
}
