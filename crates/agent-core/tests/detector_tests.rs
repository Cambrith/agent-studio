use std::fs;
use std::path::Path;

use agent_core::config::AppConfig;
use agent_core::model::{AgentState, Lang};
use agent_core::platform::{AgentPaths, ProcessInfo};
use agent_core::{DetectOptions, collect_snapshot};
use rusqlite::Connection;

fn temp_dir(name: &str) -> std::path::PathBuf {
    let base =
        std::env::temp_dir().join(format!("agent_studio_test_{}_{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    base
}

fn empty_paths(root: &Path) -> AgentPaths {
    AgentPaths {
        home: root.to_path_buf(),
        claude_dir: root.join(".claude"),
        antigravity_dir: root.join(".gemini/antigravity"),
        codex_dir: root.join(".codex"),
        copilot_dir: root.join(".copilot"),
        gemini_dir: root.join(".gemini"),
        cursor_dir: root.join(".cursor"),
        cursor_app_data: root.join("cursor_app"),
        dsh_dir: root.join(".dsh"),
        nod_dir: root.join(".nod"),
    }
}

fn make_proc(pid: u32, ppid: u32, name: &str, argv: &[&str], cwd: &str) -> ProcessInfo {
    ProcessInfo {
        pid,
        ppid,
        name: name.to_string(),
        exe: argv.first().copied().unwrap_or(name).to_string(),
        argv: argv.iter().map(|s| s.to_string()).collect(),
        cmdline: argv.join(" "),
        cwd: cwd.to_string(),
        start_time: 1000,
        uptime_min: 10,
    }
}

fn setup_agy_db(agy_dir: &Path, rows: &[(&str, &str, &str, i64, &str)]) {
    fs::create_dir_all(agy_dir).unwrap();
    let db_path = agy_dir.join("conversation_summaries.db");
    let conn = Connection::open(&db_path).unwrap();
    conn.execute(
        "CREATE TABLE conversation_summaries (
            conversation_id TEXT PRIMARY KEY,
            title TEXT,
            step_count INTEGER,
            last_modified_time TEXT,
            status TEXT,
            workspace_uris TEXT,
            not_fully_idle INTEGER,
            parent_conversation_id TEXT,
            killed INTEGER
        )",
        [],
    )
    .unwrap();
    for (cid, title, status, nfi, lm) in rows {
        conn.execute(
            "INSERT INTO conversation_summaries VALUES (?1, ?2, 12, ?3, ?4, '[\"file:///home/user/proj\"]', ?5, '', 0)",
            rusqlite::params![cid, title, lm, status, nfi],
        )
        .unwrap();
    }
}

#[test]
fn antigravity_idle_never_leaks_stale_title_or_not_fully_idle() {
    let root = temp_dir("agy_stale");
    let paths = empty_paths(&root);
    setup_agy_db(
        &paths.antigravity_dir,
        &[(
            "conv-redragon",
            "Ajustar Texto App Redragon",
            "CASCADE_RUN_STATUS_IDLE",
            1, // even if not_fully_idle=1, IDLE status must NOT trigger working
            "2026-12-12T02:13:53Z",
        )],
    );
    let tr_dir = paths
        .antigravity_dir
        .join("brain/conv-redragon/.system_generated/logs");
    fs::create_dir_all(&tr_dir).unwrap();
    fs::write(
        tr_dir.join("transcript.jsonl"),
        "{\"type\":\"PLANNER_RESPONSE\",\"tool_calls\":[{\"name\":\"edit_file\",\"arguments\":{\"Path\":\"/tmp/a.rs\"}}]}\n",
    )
    .unwrap();

    let now = chrono::Utc::now().timestamp() as f64;
    let opts = DetectOptions {
        now,
        lang: Lang::PtBr,
        paths,
        processes: Some(vec![make_proc(
            100,
            1,
            "antigravity",
            &["/opt/antigravity/antigravity"],
            "/home/user/proj",
        )]),
        config: AppConfig::default(),
    };

    let snap = collect_snapshot(&opts);
    let agy = snap
        .agents
        .iter()
        .find(|a| a.id == "antigravity")
        .expect("antigravity must appear as Idle when open");
    assert_eq!(agy.state, AgentState::Idle);
    assert!(!agy.focus.contains("Redragon"));
    assert!(!agy.task.contains("Redragon"));
    assert_eq!(snap.summary.working, 0);
    // Recent tab still holds the historical title
    assert!(snap.recent.iter().any(|r| r.title.contains("Redragon")));
}

#[test]
fn antigravity_running_tracks_multiple_conversations_and_exact_tools() {
    let root = temp_dir("agy_multi");
    let paths = empty_paths(&root);
    let now_iso = chrono::Utc::now().to_rfc3339();
    setup_agy_db(
        &paths.antigravity_dir,
        &[
            (
                "conv-1",
                "Refactor UI",
                "CASCADE_RUN_STATUS_RUNNING",
                1,
                &now_iso,
            ),
            (
                "conv-2",
                "Need confirmation",
                "CASCADE_RUN_STATUS_RUNNING",
                1,
                &now_iso,
            ),
        ],
    );
    for (cid, line) in [
        (
            "conv-1",
            "{\"type\":\"PLANNER_RESPONSE\",\"tool_calls\":[{\"name\":\"edit_file\",\"arguments\":{\"Path\":\"/app/main.rs\"}}]}\n",
        ),
        (
            "conv-2",
            "{\"type\":\"PLANNER_RESPONSE\",\"tool_calls\":[{\"name\":\"ask_question\",\"arguments\":{}}]}\n",
        ),
    ] {
        let tr_dir = paths
            .antigravity_dir
            .join("brain")
            .join(cid)
            .join(".system_generated/logs");
        fs::create_dir_all(&tr_dir).unwrap();
        fs::write(tr_dir.join("transcript.jsonl"), line).unwrap();
    }

    let now = chrono::Utc::now().timestamp() as f64;
    let opts = DetectOptions {
        now,
        lang: Lang::En,
        paths,
        processes: Some(vec![make_proc(
            100,
            1,
            "antigravity",
            &["antigravity"],
            "/app",
        )]),
        config: AppConfig::default(),
    };

    let snap = collect_snapshot(&opts);
    let agy = snap.agents.iter().find(|a| a.id == "antigravity").unwrap();
    assert_eq!(agy.count, 2);
    assert_eq!(agy.state, AgentState::Wait); // Wait outranks Edit
    assert_eq!(snap.waiting, 1);
    assert_eq!(snap.summary.working, 1);
}

#[test]
fn claude_cli_and_desktop_coexist_and_interrupt_clears_state() {
    let root = temp_dir("claude_both");
    let paths = empty_paths(&root);
    let sid = "11111111-2222-3333-4444-555555555555";
    let pdir = paths.claude_dir.join("projects/-tmp-app");
    fs::create_dir_all(&pdir).unwrap();
    fs::write(
        pdir.join(format!("{sid}.jsonl")),
        concat!(
            "{\"cwd\":\"/tmp/app\",\"message\":{\"role\":\"assistant\",\"content\":[{\"type\":\"tool_use\",\"name\":\"Edit\",\"input\":{\"file_path\":\"/tmp/app/lib.rs\"}}]}}\n",
            "{\"message\":{\"role\":\"user\",\"content\":[{\"type\":\"text\",\"text\":\"[Request interrupted by user]\"}]}}\n"
        ),
    )
    .unwrap();

    let now = chrono::Utc::now().timestamp() as f64;
    let opts = DetectOptions {
        now,
        lang: Lang::En,
        paths,
        processes: Some(vec![
            make_proc(10, 1, "claude-desktop", &["/usr/bin/claude-desktop"], "/"),
            make_proc(
                11,
                1,
                "claude",
                &["claude", &format!("--resume={sid}")],
                "/tmp/app",
            ),
        ]),
        config: AppConfig::default(),
    };

    let snap = collect_snapshot(&opts);
    let cl = snap.agents.iter().find(|a| a.id == "claude").unwrap();
    // Both CLI session and Desktop session coexist without suppressing Desktop
    assert_eq!(cl.count, 2);
    // Interrupted session immediately returns to Idle (zero false positives)
    assert_eq!(cl.state, AgentState::Idle);
    assert_eq!(snap.summary.working, 0);
}

#[test]
fn codex_ignores_app_server_and_parses_rollout_turns() {
    let root = temp_dir("codex_turn");
    let paths = empty_paths(&root);
    let day_dir = paths.codex_dir.join("sessions/2026/12/13");
    fs::create_dir_all(&day_dir).unwrap();
    fs::write(
        day_dir.join("rollout-abc.jsonl"),
        concat!(
            "{\"type\":\"session_meta\",\"payload\":{\"id\":\"abc\",\"cwd\":\"/repo\",\"originator\":\"codex_cli_rs\",\"timestamp\":\"2026-12-13T10:00:00Z\"}}\n",
            "{\"type\":\"event_msg\",\"payload\":{\"type\":\"task_started\"}}\n",
            "{\"type\":\"response_item\",\"payload\":{\"type\":\"local_shell_call\",\"name\":\"shell\"}}\n"
        ),
    )
    .unwrap();

    let now = chrono::Utc::now().timestamp() as f64;
    let opts = DetectOptions {
        now,
        lang: Lang::En,
        paths,
        processes: Some(vec![
            make_proc(20, 1, "codex", &["codex", "app-server"], "/"),
            make_proc(21, 1, "codex", &["codex"], "/repo"),
        ]),
        config: AppConfig::default(),
    };

    let snap = collect_snapshot(&opts);
    let cx = snap.agents.iter().find(|a| a.id == "codex").unwrap();
    assert_eq!(cx.count, 1); // app-server did not create a fake second session
    assert_eq!(cx.state, AgentState::Run);
}

#[test]
fn copilot_detects_wait_and_turn_end() {
    let root = temp_dir("copilot_ev");
    let paths = empty_paths(&root);
    let sdir = paths.copilot_dir.join("session-state/s-1");
    fs::create_dir_all(&sdir).unwrap();
    fs::write(sdir.join("workspace.yaml"), "name: Fix tests\ncwd: /repo\n").unwrap();
    fs::write(
        sdir.join("events.jsonl"),
        concat!(
            "{\"type\":\"assistant.turn_start\",\"data\":{}}\n",
            "{\"type\":\"permission.requested\",\"data\":{}}\n"
        ),
    )
    .unwrap();

    let now = chrono::Utc::now().timestamp() as f64;
    let opts = DetectOptions {
        now,
        lang: Lang::PtBr,
        paths,
        processes: Some(vec![make_proc(30, 1, "copilot", &["copilot"], "/repo")]),
        config: AppConfig::default(),
    };

    let snap = collect_snapshot(&opts);
    let cp = snap.agents.iter().find(|a| a.id == "copilot").unwrap();
    assert_eq!(cp.state, AgentState::Wait);
    assert_eq!(snap.waiting, 1);
}
