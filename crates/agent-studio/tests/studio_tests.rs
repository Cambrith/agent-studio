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
fn fixed_desks_pin_claude_antigravity_codex_cursor_in_exact_order() {
    // Even when only Codex and Cursor are active, they MUST occupy desks 2 and 3 (never 0 or 1).
    let mut sim_partial = StudioSim::new();
    sim_partial.sync_agents(&[
        dummy_agent("cursor", AgentState::Edit),
        dummy_agent("codex", AgentState::Run),
    ]);
    assert!(sim_partial.actors[0].is_none());
    assert!(sim_partial.actors[1].is_none());
    assert_eq!(sim_partial.actors[2].as_ref().unwrap().agent_id, "codex");
    assert_eq!(sim_partial.actors[3].as_ref().unwrap().agent_id, "cursor");

    // Full 4-agent lineup: 0=Claude, 1=Antigravity, 2=Codex, 3=Cursor
    let mut sim_all = StudioSim::new();
    sim_all.sync_agents(&[
        dummy_agent("cursor", AgentState::Edit),
        dummy_agent("claude", AgentState::Run),
        dummy_agent("codex", AgentState::Think),
        dummy_agent("antigravity", AgentState::Wait),
    ]);
    assert_eq!(sim_all.actors[0].as_ref().unwrap().agent_id, "claude");
    assert_eq!(sim_all.actors[1].as_ref().unwrap().agent_id, "antigravity");
    assert_eq!(sim_all.actors[2].as_ref().unwrap().agent_id, "codex");
    assert_eq!(sim_all.actors[3].as_ref().unwrap().agent_id, "cursor");
}

#[test]
fn exclusive_spots_never_stack_multiple_idle_agents() {
    let mut sim = StudioSim::new();
    let agents = vec![
        dummy_agent("claude", AgentState::Idle),
        dummy_agent("antigravity", AgentState::Idle),
        dummy_agent("codex", AgentState::Idle),
        dummy_agent("cursor", AgentState::Idle),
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
fn official_four_mascots_exist_and_anchors_are_aligned() {
    let lib = build_library();
    for id in ["claude", "antigravity", "codex", "cursor", "generic"] {
        assert!(lib.contains_key(id), "missing mascot {id}");
        assert_eq!(lib[id].native_facing, FaceDir::Front);
    }
    assert_eq!(lib.len(), 5); // claude, antigravity, codex, cursor, generic

    let plant = anchor_for(SpotId::Plant);
    assert_eq!(plant.face, FaceDir::Right);
    assert!(plant.x >= 150.0 && plant.x <= 155.0);

    let coffee = anchor_for(SpotId::Coffee);
    assert_eq!(coffee.face, FaceDir::Left);
    assert!(coffee.x >= 27.0 && coffee.x <= 32.0);
}
