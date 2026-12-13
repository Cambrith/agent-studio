use std::collections::HashMap;

use agent_core::model::{AgentGroup, AgentState};

use crate::scene::{
    DESK_CENTERS, DESK_COUNT, LANE_LEFT_Y, LANE_RIGHT_Y, SEATED_FOOT_Y, SpotId, anchor_for,
};
use crate::sprites::FaceDir;

const DEFAULT_SEED: u64 = 0xA6E4_7570_D101;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdleAct {
    None,
    Sit,
    Sip,
    Read,
    Water,
    Look,
    Stretch,
    Nap,
    Dance,
    Sketch,
    Ponder,
    Hover,
    Stargaze,
    Orbit,
    Compile,
    ScanShelf,
    LaserScan,
    DashPace,
    RadarPing,
    Cheer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveStyle {
    Trot,
    ZeroG,
    Float,
    Dash,
    Bounce,
    Standard,
}

#[derive(Debug, Clone, Copy)]
struct ActionChoice {
    spot: Option<SpotId>,
    dx: f32,
    act: IdleAct,
    min_ticks: u16,
    max_ticks: u16,
    weight: u8,
}

#[derive(Debug, Clone, Copy)]
struct Persona {
    speed: f32,
    tempo: usize,
    move_style: MoveStyle,
    choices: &'static [ActionChoice],
}

const fn act_choice(
    spot: Option<SpotId>,
    dx: f32,
    act: IdleAct,
    min_ticks: u16,
    max_ticks: u16,
    weight: u8,
) -> ActionChoice {
    ActionChoice {
        spot,
        dx,
        act,
        min_ticks,
        max_ticks,
        weight,
    }
}

// Claude: warm craftsman — sketches ideas at desk, sips espresso, reads philosophy, ponders on rug
const CLAUDE_CHOICES: &[ActionChoice] = &[
    act_choice(None, 0.0, IdleAct::Sketch, 10, 16, 4),
    act_choice(Some(SpotId::Coffee), 0.0, IdleAct::Sip, 8, 12, 4),
    act_choice(Some(SpotId::Shelf), 0.0, IdleAct::Read, 9, 14, 3),
    act_choice(Some(SpotId::RugLeft), 0.0, IdleAct::Ponder, 8, 12, 3),
    act_choice(None, 0.0, IdleAct::Sit, 8, 13, 2),
    act_choice(Some(SpotId::Window), 0.0, IdleAct::Look, 7, 10, 1),
];

// Antigravity: zero-G explorer — levitates center-floor, orbits own desk, stargazes at window, tends plant
const ANTIGRAVITY_CHOICES: &[ActionChoice] = &[
    act_choice(Some(SpotId::CenterAir), 0.0, IdleAct::Hover, 7, 11, 4),
    act_choice(None, 0.0, IdleAct::Orbit, 8, 12, 4),
    act_choice(Some(SpotId::Window), 0.0, IdleAct::Stargaze, 7, 11, 3),
    act_choice(Some(SpotId::Plant), 0.0, IdleAct::Water, 6, 9, 2),
    act_choice(Some(SpotId::LoungeLeft), 0.0, IdleAct::Hover, 6, 9, 2),
    act_choice(None, 0.0, IdleAct::Sit, 6, 10, 1),
];

// Codex: retro terminal sage — runs cascading terminal compiles, naps with screensaver, stretches center, scans manuals
const CODEX_CHOICES: &[ActionChoice] = &[
    act_choice(None, 0.0, IdleAct::Compile, 10, 15, 4),
    act_choice(None, 0.0, IdleAct::Nap, 12, 18, 3),
    act_choice(Some(SpotId::LoungeCenter), 0.0, IdleAct::Stretch, 6, 9, 3),
    act_choice(Some(SpotId::Shelf), 0.0, IdleAct::ScanShelf, 8, 12, 3),
    act_choice(None, 0.0, IdleAct::Sit, 8, 12, 2),
    act_choice(Some(SpotId::Window), 0.0, IdleAct::Look, 7, 10, 1),
];

// Cursor: hyper-fast geometric prism — rapid dash-pacing, wireframe laser scanning, quick book lookups
const CURSOR_CHOICES: &[ActionChoice] = &[
    act_choice(Some(SpotId::RugRight), 0.0, IdleAct::DashPace, 7, 11, 4),
    act_choice(Some(SpotId::LoungeRight), 0.0, IdleAct::LaserScan, 7, 11, 4),
    act_choice(Some(SpotId::Plant), 0.0, IdleAct::LaserScan, 6, 9, 2),
    act_choice(Some(SpotId::Shelf), 0.0, IdleAct::Read, 6, 10, 3),
    act_choice(None, 0.0, IdleAct::Sit, 7, 11, 3),
    act_choice(Some(SpotId::Coffee), 0.0, IdleAct::Sip, 5, 8, 1),
];

// GitHub Copilot: energetic aviator — radar sweeps across studio, upbeat dances, cheers at desk, waters plant
const COPILOT_CHOICES: &[ActionChoice] = &[
    act_choice(Some(SpotId::RadarSpot), 0.0, IdleAct::RadarPing, 7, 11, 4),
    act_choice(Some(SpotId::LoungeRight), 0.0, IdleAct::Dance, 6, 9, 4),
    act_choice(None, 0.0, IdleAct::Cheer, 7, 10, 4),
    act_choice(Some(SpotId::Coffee), 0.0, IdleAct::Sip, 6, 9, 2),
    act_choice(Some(SpotId::Plant), 0.0, IdleAct::Water, 6, 9, 2),
    act_choice(Some(SpotId::Window), 0.0, IdleAct::RadarPing, 5, 8, 2),
];

const GENERIC_CHOICES: &[ActionChoice] = &[
    act_choice(None, 0.0, IdleAct::Sit, 9, 14, 3),
    act_choice(Some(SpotId::LoungeLeft), 0.0, IdleAct::Dance, 6, 8, 2),
    act_choice(Some(SpotId::Coffee), 0.0, IdleAct::Sip, 6, 10, 2),
];

fn persona_for(id: &str) -> Persona {
    match id {
        "claude" => Persona {
            speed: 0.95,
            tempo: 2,
            move_style: MoveStyle::Trot,
            choices: CLAUDE_CHOICES,
        },
        "antigravity" => Persona {
            speed: 1.55,
            tempo: 1,
            move_style: MoveStyle::ZeroG,
            choices: ANTIGRAVITY_CHOICES,
        },
        "codex" => Persona {
            speed: 1.15,
            tempo: 2,
            move_style: MoveStyle::Float,
            choices: CODEX_CHOICES,
        },
        "cursor" => Persona {
            speed: 1.75,
            tempo: 1,
            move_style: MoveStyle::Dash,
            choices: CURSOR_CHOICES,
        },
        "copilot" => Persona {
            speed: 1.45,
            tempo: 1,
            move_style: MoveStyle::Bounce,
            choices: COPILOT_CHOICES,
        },
        _ => Persona {
            speed: 1.3,
            tempo: 1,
            move_style: MoveStyle::Standard,
            choices: GENERIC_CHOICES,
        },
    }
}

fn preferred_desk(id: &str) -> usize {
    match id {
        "claude" => 0,
        "antigravity" => 1,
        "codex" => 2,
        "cursor" => 3,
        "copilot" => 4,
        _ => id
            .bytes()
            .fold(7usize, |acc, b| (acc * 31 + b as usize) % DESK_COUNT),
    }
}

fn xorshift64(state: &mut u64) -> u64 {
    let mut x = if *state == 0 { DEFAULT_SEED } else { *state };
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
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
    pub move_style: MoveStyle,
    pub act_phase: u16,
    pub trail: [(f32, f32); 2],
    goal_x: f32,
    anchor_x: f32,
    planned: ActionChoice,
    has_planned: bool,
    arrived_here: bool,
    beat_left: u16,
    reserved_spot: Option<SpotId>,
    last_act: IdleAct,
    prev_act: IdleAct,
    last_spot: Option<SpotId>,
    rng_state: u64,
}

impl Actor {
    pub fn at_desk(&self) -> bool {
        !self.moving
            && (self.pos_x - DESK_CENTERS[self.desk_idx]).abs() < 0.6
            && (self.foot_y - SEATED_FOOT_Y).abs() < 0.6
    }

    pub fn seated(&self) -> bool {
        self.at_desk()
            && (self.state.is_active()
                || matches!(
                    self.act,
                    IdleAct::Sit
                        | IdleAct::Nap
                        | IdleAct::Sketch
                        | IdleAct::Compile
                        | IdleAct::Orbit
                        | IdleAct::Cheer
                ))
    }

    pub fn hop(&self) -> bool {
        matches!(self.move_style, MoveStyle::ZeroG | MoveStyle::Bounce)
    }

    pub fn float_bob(&self) -> bool {
        matches!(self.move_style, MoveStyle::Float | MoveStyle::ZeroG)
    }
}

pub struct StudioSim {
    pub desk_keys: [Option<String>; DESK_COUNT],
    pub actors: [Option<Actor>; DESK_COUNT],
    pub tick: usize,
    pub selected_key: Option<String>,
    pub hovered_slot: Option<usize>,
    seed: u64,
}

impl Default for StudioSim {
    fn default() -> Self {
        Self::new()
    }
}

impl StudioSim {
    pub fn new() -> Self {
        Self::with_seed(DEFAULT_SEED)
    }

    pub fn with_seed(seed: u64) -> Self {
        Self {
            desk_keys: std::array::from_fn(|_| None),
            actors: std::array::from_fn(|_| None),
            tick: 0,
            selected_key: None,
            hovered_slot: None,
            seed: seed.max(1),
        }
    }

    pub fn sync_agents(&mut self, agents: &[AgentGroup]) {
        let visible: Vec<&AgentGroup> = agents.iter().take(DESK_COUNT).collect();
        let active_keys: Vec<&str> = visible.iter().map(|a| a.key.as_str()).collect();

        // Clear departed agents
        for d in 0..DESK_COUNT {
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
            for offset in 0..DESK_COUNT {
                let d = (pref + offset) % DESK_COUNT;
                if self.desk_keys[d].is_none() {
                    self.desk_keys[d] = Some(a.key.clone());
                    let p = persona_for(&a.id);
                    let enter_x = if d < 2 { -8.0 } else { 184.0 };
                    let enter_y = if d < 2 { LANE_RIGHT_Y } else { LANE_LEFT_Y };
                    let enter_face = if d < 2 { FaceDir::Right } else { FaceDir::Left };
                    let key_hash = a
                        .key
                        .bytes()
                        .fold(13u64, |acc, b| acc.wrapping_mul(131).wrapping_add(b as u64));
                    let mut rng =
                        self.seed ^ ((d as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)) ^ key_hash;
                    if rng == 0 {
                        rng = DEFAULT_SEED;
                    }
                    let first_idx = (xorshift64(&mut rng) as usize) % p.choices.len();
                    let first_choice = p.choices[first_idx];
                    self.actors[d] = Some(Actor {
                        desk_idx: d,
                        key: a.key.clone(),
                        agent_id: a.id.clone(),
                        mascot: a.mascot.clone(),
                        state: a.state,
                        subagents: a.subagents,
                        pos_x: enter_x,
                        foot_y: enter_y,
                        facing: enter_face,
                        moving: true,
                        act: IdleAct::None,
                        tempo: p.tempo,
                        move_style: p.move_style,
                        act_phase: 0,
                        trail: [(enter_x, enter_y), (enter_x, enter_y)],
                        goal_x: enter_x,
                        anchor_x: enter_x,
                        planned: first_choice,
                        has_planned: false,
                        arrived_here: false,
                        beat_left: 0,
                        reserved_spot: None,
                        last_act: IdleAct::None,
                        prev_act: IdleAct::None,
                        last_spot: None,
                        rng_state: rng,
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

        // Snapshot X positions and idle goals for walkway separation and floor spacing
        let xs: [Option<f32>; DESK_COUNT] =
            std::array::from_fn(|i| self.actors[i].as_ref().map(|a| a.pos_x));
        let idle_locs: [(Option<f32>, Option<f32>); DESK_COUNT] =
            std::array::from_fn(|i| match &self.actors[i] {
                Some(a) if !a.state.is_active() => (Some(a.pos_x), Some(a.goal_x)),
                _ => (None, None),
            });

        for d in 0..DESK_COUNT {
            if self.hovered_slot == Some(d) {
                continue;
            }
            let Some(mut actor) = self.actors[d].take() else {
                continue;
            };
            let pers = persona_for(&actor.agent_id);

            if actor.state.is_active() {
                if let Some(sp) = actor.reserved_spot.take() {
                    occupied.remove(&sp);
                }
                actor.has_planned = false;
                actor.arrived_here = false;
                let anchor = anchor_for(SpotId::Desk(d));
                let speed = pers.speed.max(1.8);
                actor.goal_x = anchor.x;
                let prev_pos = (actor.pos_x, actor.foot_y);
                let arrived = move_2d(&mut actor, anchor.x, anchor.foot_y, speed, d, &xs);
                actor.trail = [prev_pos, actor.trail[0]];
                actor.act = IdleAct::None;
                actor.act_phase = 0;
                if arrived {
                    actor.moving = false;
                    actor.facing = anchor.face;
                } else {
                    actor.moving = true;
                }
            } else {
                // Verify whether current planned exclusive spot was claimed before arrival
                if actor.has_planned
                    && let Some(sp) = actor.planned.spot
                {
                    let anch = anchor_for(sp);
                    if anch.exclusive && spot_taken(sp, d, &occupied) {
                        actor.has_planned = false;
                        actor.arrived_here = false;
                    }
                }

                if !actor.has_planned {
                    let chosen =
                        pick_next_choice(&mut actor, pers.choices, d, &occupied, &idle_locs);
                    actor.planned = chosen;
                    actor.has_planned = true;
                    actor.arrived_here = false;
                    if let Some(prev) = actor.reserved_spot.take() {
                        occupied.remove(&prev);
                    }
                    if let Some(sp) = chosen.spot {
                        let anch = anchor_for(sp);
                        if anch.exclusive {
                            occupied.insert(sp, d);
                            actor.reserved_spot = Some(sp);
                        }
                    }
                }

                let chosen = actor.planned;
                let target_spot = chosen.spot.unwrap_or(SpotId::Desk(d));
                let target_anchor = anchor_for(target_spot);
                let goal_x = target_anchor.x + chosen.dx;
                actor.goal_x = goal_x;

                let arrived = if actor.arrived_here {
                    true
                } else {
                    let prev_pos = (actor.pos_x, actor.foot_y);
                    let reached =
                        move_2d(&mut actor, goal_x, target_anchor.foot_y, pers.speed, d, &xs);
                    actor.trail = [prev_pos, actor.trail[0]];
                    reached
                };

                if !arrived {
                    actor.moving = true;
                    actor.act = IdleAct::None;
                } else {
                    actor.moving = false;
                    if !actor.arrived_here {
                        actor.arrived_here = true;
                        actor.anchor_x = goal_x;
                        let span = chosen.max_ticks.saturating_sub(chosen.min_ticks) + 1;
                        let dur_units =
                            chosen.min_ticks + (xorshift64(&mut actor.rng_state) as u16 % span);
                        actor.beat_left = dur_units * 3;
                        actor.act = chosen.act;
                        actor.act_phase = 0;
                        actor.facing = target_anchor.face;
                        actor.prev_act = actor.last_act;
                        actor.last_act = chosen.act;
                        actor.last_spot = chosen.spot;
                    } else {
                        actor.act_phase = actor.act_phase.wrapping_add(1);
                        run_idle_choreography(&mut actor);
                        actor.beat_left = actor.beat_left.saturating_sub(1);
                        if actor.beat_left == 0 {
                            actor.has_planned = false;
                            actor.arrived_here = false;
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
        for (d, slot) in self.actors.iter().enumerate() {
            if let Some(a) = slot
                && (nx - a.pos_x).abs() <= 9.0
                && ny >= a.foot_y - 16.0
                && ny <= a.foot_y + 2.0
            {
                return Some(d);
            }
        }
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

/// Whether another agent holds this spot, or one so close that the two
/// mascots (16 px wide) would overlap, such as the shelf and the plant.
fn spot_taken(spot: SpotId, self_idx: usize, occupied: &HashMap<SpotId, usize>) -> bool {
    let here = anchor_for(spot);
    occupied.iter().any(|(&other, &owner)| {
        let there = anchor_for(other);
        owner != self_idx
            && (other == spot
                || ((here.x - there.x).abs() < 14.0 && (here.foot_y - there.foot_y).abs() < 8.0))
    })
}

fn pick_next_choice(
    actor: &mut Actor,
    choices: &[ActionChoice],
    self_idx: usize,
    occupied: &HashMap<SpotId, usize>,
    idle_locs: &[(Option<f32>, Option<f32>); DESK_COUNT],
) -> ActionChoice {
    let mut scored: Vec<(usize, u32)> = Vec::new();

    for (idx, c) in choices.iter().enumerate() {
        let spot = c.spot.unwrap_or(SpotId::Desk(self_idx));
        let anch = anchor_for(spot);

        // Hard exclusion 1: exclusive station (or one right next to it)
        // currently claimed by another agent
        if anch.exclusive && spot_taken(spot, self_idx, occupied) {
            continue;
        }

        // Hard exclusion 2: non-desk floor spot too close (< 16px) to another idle agent
        let cand_x = anch.x + c.dx;
        if c.spot.is_some() {
            let crowded = idle_locs.iter().enumerate().any(|(other_i, &(ox, ogx))| {
                other_i != self_idx
                    && (ox.map(|x| (x - cand_x).abs() < 16.0).unwrap_or(false)
                        || ogx.map(|gx| (gx - cand_x).abs() < 16.0).unwrap_or(false))
            });
            if crowded {
                continue;
            }
        }

        let mut w = u32::from(c.weight.max(1)) * 12;
        if c.act == actor.prev_act || c.spot == actor.last_spot {
            w = (w / 3).max(1);
        }
        scored.push((idx, w));
    }

    if scored.is_empty() {
        // Fallback ignoring floor spacing if room is crowded, still respecting exclusive locks
        for (idx, c) in choices.iter().enumerate() {
            let spot = c.spot.unwrap_or(SpotId::Desk(self_idx));
            let anch = anchor_for(spot);
            if anch.exclusive && spot_taken(spot, self_idx, occupied) {
                continue;
            }
            scored.push((idx, u32::from(c.weight.max(1)) * 12));
        }
    }

    if scored.is_empty() {
        return act_choice(None, 0.0, IdleAct::Sit, 8, 12, 1);
    }

    // Never repeat the exact same IdleAct consecutively if any alternative exists
    let has_different_act = scored
        .iter()
        .any(|&(idx, _)| choices[idx].act != actor.last_act);
    if has_different_act {
        scored.retain(|&(idx, _)| choices[idx].act != actor.last_act);
    }

    let total: u32 = scored.iter().map(|&(_, w)| w).sum();
    if total == 0 {
        return choices[scored[0].0];
    }
    let mut roll = (xorshift64(&mut actor.rng_state) % u64::from(total)) as u32;
    for &(idx, w) in &scored {
        if roll < w {
            return choices[idx];
        }
        roll -= w;
    }
    choices[scored[0].0]
}

fn run_idle_choreography(actor: &mut Actor) {
    let prev = (actor.pos_x, actor.foot_y);
    match actor.act {
        IdleAct::Ponder => {
            // Slow thoughtful +/-2px pacing around anchor with calm turns
            let cycle = (actor.act_phase / 10) % 4;
            let (target_dx, dir) = match cycle {
                0 => (-2.0, FaceDir::Left),
                1 => (0.0, FaceDir::Front),
                2 => (2.0, FaceDir::Right),
                _ => (0.0, FaceDir::Front),
            };
            let tx = actor.anchor_x + target_dx;
            if (actor.pos_x - tx).abs() > 0.25 {
                actor.pos_x += if tx > actor.pos_x { 0.35 } else { -0.35 };
            }
            actor.facing = dir;
        }
        IdleAct::DashPace => {
            // Snappy +/-4px micro-dashes with quick turns + speed trail update
            let cycle = (actor.act_phase / 6) % 4;
            let (target_dx, dir) = match cycle {
                0 => (4.0, FaceDir::Right),
                1 => (4.0, FaceDir::Front),
                2 => (-4.0, FaceDir::Left),
                _ => (-4.0, FaceDir::Front),
            };
            let tx = actor.anchor_x + target_dx;
            if (actor.pos_x - tx).abs() > 0.5 {
                actor.pos_x += if tx > actor.pos_x { 1.4 } else { -1.4 };
            } else {
                actor.pos_x = tx;
            }
            actor.facing = dir;
            actor.trail = [prev, actor.trail[0]];
        }
        IdleAct::Dance | IdleAct::Cheer => {
            if actor.act_phase.is_multiple_of(4) {
                actor.facing = match actor.facing {
                    FaceDir::Left => FaceDir::Right,
                    _ => FaceDir::Left,
                };
            }
        }
        IdleAct::RadarPing => {
            // Sweep radar gaze left -> front -> right -> front
            actor.facing = match (actor.act_phase / 6) % 4 {
                0 => FaceDir::Left,
                2 => FaceDir::Right,
                _ => FaceDir::Front,
            };
        }
        _ => {}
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
    all_xs: &[Option<f32>; DESK_COUNT],
) -> bool {
    let dx = goal_x - actor.pos_x;
    let dy = goal_y - actor.foot_y;

    if dx.abs() < 0.25 && dy.abs() < 0.25 {
        actor.pos_x = goal_x;
        actor.foot_y = goal_y;
        return true;
    }

    if dx.abs() > 2.0 {
        let base_lane = if dx < 0.0 { LANE_LEFT_Y } else { LANE_RIGHT_Y };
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

    actor.pos_x = goal_x;
    if dy.abs() > 0.25 {
        let step_y = speed.min(dy.abs());
        actor.foot_y += if dy > 0.0 { step_y } else { -step_y };
        return false;
    }
    actor.foot_y = goal_y;
    true
}
