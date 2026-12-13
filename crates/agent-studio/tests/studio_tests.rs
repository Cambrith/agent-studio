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
fn exclusive_spots_never_stack_multiple_idle_agents() {
    let mut sim = StudioSim::new();
    let agents = vec![
        dummy_agent("claude", AgentState::Idle),
        dummy_agent("antigravity", AgentState::Idle),
        dummy_agent("codex", AgentState::Idle),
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
        dummy_agent("deepseek", AgentState::Run),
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
fn deepseek_whale_natively_faces_left_and_plant_anchor_is_aligned() {
    let lib = build_library();
    assert_eq!(lib["deepseek"].native_facing, FaceDir::Left);
    assert_eq!(lib["claude"].native_facing, FaceDir::Front);

    let plant = anchor_for(SpotId::Plant);
    assert_eq!(plant.face, FaceDir::Right);
    assert!(plant.x >= 150.0 && plant.x <= 155.0);

    let coffee = anchor_for(SpotId::Coffee);
    assert_eq!(coffee.face, FaceDir::Left);
    assert!(coffee.x >= 27.0 && coffee.x <= 32.0);
}
