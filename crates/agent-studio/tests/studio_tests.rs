use agent_core::model::{AgentGroup, AgentState};
use agent_studio::scene::{DESK_CENTERS, DayPeriod, NATIVE_H, NATIVE_W, SpotId, anchor_for};
use agent_studio::sprites::{FaceDir, build_library};
use agent_studio::{IdleAct, StudioRenderer, StudioSim};

fn dummy_agent(id: &str, state: AgentState) -> AgentGroup {
    AgentGroup {
        id: id.to_string(),
        key: id.to_string(),
        name: id.to_string(),
        mascot: id.to_string(),
        state,
        state_label: "State".to_string(),
        project: "Proj".to_string(),
        task: "Task".to_string(),
        focus: "Focus".to_string(),
        title: String::new(),
        meta: String::new(),
        resume_cmd: String::new(),
        cwd: String::new(),
        subagents: 0,
        uptime_min: 1,
        priority: 1,
        steps_done: 0,
        steps_total: 0,
        steps: Vec::new(),
        can_focus: true,
        sessions: Vec::new(),
        count: 1,
        active_count: usize::from(state.is_active()),
    }
}

#[test]
fn fixed_desks_pin_claude_antigravity_codex_cursor_copilot_in_exact_order() {
    // Partial lineup: Cursor and Copilot MUST occupy desks 3 and 4 (never 0, 1, or 2).
    let mut sim_partial = StudioSim::new();
    sim_partial.sync_agents(&[
        dummy_agent("copilot", AgentState::Edit),
        dummy_agent("cursor", AgentState::Run),
    ]);
    assert!(sim_partial.actors[0].is_none());
    assert!(sim_partial.actors[1].is_none());
    assert!(sim_partial.actors[2].is_none());
    assert_eq!(sim_partial.actors[3].as_ref().unwrap().agent_id, "cursor");
    assert_eq!(sim_partial.actors[4].as_ref().unwrap().agent_id, "copilot");

    // Full 5-agent lineup: 0=Claude, 1=Antigravity, 2=Codex, 3=Cursor, 4=Copilot
    let mut sim_all = StudioSim::new();
    sim_all.sync_agents(&[
        dummy_agent("copilot", AgentState::Run),
        dummy_agent("cursor", AgentState::Edit),
        dummy_agent("claude", AgentState::Read),
        dummy_agent("codex", AgentState::Think),
        dummy_agent("antigravity", AgentState::Wait),
    ]);
    assert_eq!(sim_all.actors[0].as_ref().unwrap().agent_id, "claude");
    assert_eq!(sim_all.actors[1].as_ref().unwrap().agent_id, "antigravity");
    assert_eq!(sim_all.actors[2].as_ref().unwrap().agent_id, "codex");
    assert_eq!(sim_all.actors[3].as_ref().unwrap().agent_id, "cursor");
    assert_eq!(sim_all.actors[4].as_ref().unwrap().agent_id, "copilot");
}

#[test]
fn exclusive_spots_never_stack_multiple_idle_agents() {
    let mut sim = StudioSim::new();
    let agents = vec![
        dummy_agent("claude", AgentState::Idle),
        dummy_agent("antigravity", AgentState::Idle),
        dummy_agent("codex", AgentState::Idle),
        dummy_agent("cursor", AgentState::Idle),
        dummy_agent("copilot", AgentState::Idle),
    ];
    sim.sync_agents(&agents);

    for _ in 0..400 {
        sim.step();
        let mut at_plant = 0;
        let mut at_coffee = 0;
        let mut at_window = 0;
        let mut at_shelf = 0;
        for a in sim.actors.iter().flatten() {
            if !a.moving {
                match a.act {
                    IdleAct::Water => at_plant += 1,
                    IdleAct::Sip => at_coffee += 1,
                    IdleAct::Look => {
                        if (a.pos_x - anchor_for(SpotId::Window).x).abs() < 1.0 {
                            at_window += 1;
                        }
                    }
                    IdleAct::Read => at_shelf += 1,
                    _ => {}
                }
            }
        }
        assert!(at_plant <= 1, "two agents stacked at plant");
        assert!(at_coffee <= 1, "two agents stacked at coffee");
        assert!(at_window <= 1, "two agents stacked at window");
        assert!(at_shelf <= 1, "two agents stacked at shelf");
    }
}

#[test]
fn working_agents_return_to_exact_desk_center_and_render() {
    let mut sim = StudioSim::new();
    let agents = vec![
        dummy_agent("claude", AgentState::Edit),
        dummy_agent("antigravity", AgentState::Wait),
        dummy_agent("codex", AgentState::Run),
        dummy_agent("cursor", AgentState::Think),
        dummy_agent("copilot", AgentState::Read),
    ];
    sim.sync_agents(&agents);
    for _ in 0..160 {
        sim.step();
    }
    for (d, cx) in DESK_CENTERS.iter().enumerate() {
        let act = sim.actors[d].as_ref().unwrap();
        assert!(act.at_desk(), "actor at desk {d} did not reach desk");
        assert!((act.pos_x - cx).abs() < 0.1);
    }

    let renderer = StudioRenderer::new();
    let rgba = renderer.render_rgba(&sim, DayPeriod::Night);
    assert_eq!(rgba.len(), NATIVE_W * NATIVE_H * 4);
}

#[test]
fn official_five_mascots_exist_and_anchors_are_aligned() {
    let lib = build_library();
    for id in [
        "claude",
        "antigravity",
        "codex",
        "cursor",
        "copilot",
        "generic",
    ] {
        assert!(lib.contains_key(id), "missing mascot {id}");
        assert_eq!(lib[id].native_facing, FaceDir::Front);
    }
    assert_eq!(lib.len(), 6);

    let plant = anchor_for(SpotId::Plant);
    assert_eq!(plant.face, FaceDir::Right);
    assert!(plant.x >= 151.0 && plant.x <= 156.0);

    let coffee = anchor_for(SpotId::Coffee);
    assert_eq!(coffee.face, FaceDir::Left);
    assert!(coffee.x >= 22.0 && coffee.x <= 26.0);
}

#[test]
fn each_official_agent_uses_distinct_signature_actions_and_never_repeats_identically() {
    let mut sim = StudioSim::with_seed(4242);
    let agents = vec![
        dummy_agent("claude", AgentState::Idle),
        dummy_agent("antigravity", AgentState::Idle),
        dummy_agent("codex", AgentState::Idle),
        dummy_agent("cursor", AgentState::Idle),
        dummy_agent("copilot", AgentState::Idle),
    ];
    sim.sync_agents(&agents);

    let mut seen: [Vec<IdleAct>; 5] = Default::default();
    let mut prev: [Option<IdleAct>; 5] = [None; 5];

    for _ in 0..900 {
        sim.step();
        // Two agents resting away from their desks never overlap: a mascot
        // is 16 px wide, so their spots must stay further apart than that
        // allows for an overlap.
        let mut parked: Vec<(f32, f32)> = Vec::new();
        for a in sim.actors.iter().flatten() {
            if !a.moving && !a.at_desk() {
                for &(x, y) in &parked {
                    assert!(
                        (a.pos_x - x).abs() >= 14.0 || (a.foot_y - y).abs() >= 8.0,
                        "two agents overlap near ({x}, {y}) and ({}, {})",
                        a.pos_x,
                        a.foot_y
                    );
                }
                parked.push((a.pos_x, a.foot_y));
            }
        }
        for d in 0..5 {
            if let Some(ref a) = sim.actors[d]
                && !a.moving
                && a.act != IdleAct::None
                && prev[d] != Some(a.act)
            {
                if let Some(last) = seen[d].last().copied() {
                    assert_ne!(
                        last, a.act,
                        "agent at desk {d} repeated {:?} back-to-back",
                        a.act
                    );
                }
                seen[d].push(a.act);
                prev[d] = Some(a.act);
            } else if sim.actors[d].as_ref().is_some_and(|a| a.moving) {
                prev[d] = None;
            }
        }
    }

    assert!(
        seen[0]
            .iter()
            .any(|act| matches!(act, IdleAct::Sketch | IdleAct::Ponder | IdleAct::Sip)),
        "claude signature act missing: {:?}",
        seen[0]
    );
    assert!(
        seen[1]
            .iter()
            .any(|act| matches!(act, IdleAct::Hover | IdleAct::Orbit | IdleAct::Stargaze)),
        "antigravity signature act missing: {:?}",
        seen[1]
    );
    assert!(
        seen[2]
            .iter()
            .any(|act| matches!(act, IdleAct::Compile | IdleAct::ScanShelf | IdleAct::Nap)),
        "codex signature act missing: {:?}",
        seen[2]
    );
    assert!(
        seen[3]
            .iter()
            .any(|act| matches!(act, IdleAct::LaserScan | IdleAct::DashPace)),
        "cursor signature act missing: {:?}",
        seen[3]
    );
    assert!(
        seen[4]
            .iter()
            .any(|act| matches!(act, IdleAct::RadarPing | IdleAct::Cheer | IdleAct::Dance)),
        "copilot signature act missing: {:?}",
        seen[4]
    );
}

#[test]
fn all_idle_acts_render_safely_on_all_five_desks() {
    let all_acts = [
        IdleAct::None,
        IdleAct::Sit,
        IdleAct::Sip,
        IdleAct::Read,
        IdleAct::Water,
        IdleAct::Look,
        IdleAct::Stretch,
        IdleAct::Nap,
        IdleAct::Dance,
        IdleAct::Sketch,
        IdleAct::Ponder,
        IdleAct::Hover,
        IdleAct::Stargaze,
        IdleAct::Orbit,
        IdleAct::Compile,
        IdleAct::ScanShelf,
        IdleAct::LaserScan,
        IdleAct::DashPace,
        IdleAct::RadarPing,
        IdleAct::Cheer,
    ];
    let renderer = StudioRenderer::new();
    let mut sim = StudioSim::new();
    sim.sync_agents(&[
        dummy_agent("claude", AgentState::Idle),
        dummy_agent("antigravity", AgentState::Idle),
        dummy_agent("codex", AgentState::Idle),
        dummy_agent("cursor", AgentState::Idle),
        dummy_agent("copilot", AgentState::Idle),
    ]);
    for act in all_acts {
        for (d, &cx) in DESK_CENTERS.iter().enumerate() {
            if let Some(ref mut a) = sim.actors[d] {
                a.moving = false;
                a.act = act;
                a.pos_x = cx;
                a.foot_y = 47.0;
            }
        }
        let rgba = renderer.render_rgba(&sim, DayPeriod::Night);
        assert_eq!(rgba.len(), NATIVE_W * NATIVE_H * 4);
    }
}
