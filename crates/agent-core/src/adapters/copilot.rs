use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::DetectOptions;
use crate::adapters::tr_ready;
use crate::model::{AdapterResult, AgentSession, AgentState, Lang, RecentItem};
use crate::platform::{ProcessInfo, clip_str, file_mtime, format_ago, short_path_name, tail_lines};

#[derive(Debug, Clone)]
struct CopilotSession {
    id: String,
    mtime: f64,
    age: f64,
    title: String,
    cwd: String,
    busy: bool,
    shutdown: bool,
    state: AgentState,
    task: String,
}

fn scan_sessions(
    copilot_dir: &Path,
    now: f64,
    lang: Lang,
    max_age: f64,
    limit: usize,
) -> Vec<CopilotSession> {
    let root = copilot_dir.join("session-state");
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut cands: Vec<(f64, PathBuf)> = Vec::new();
    for e in entries.flatten() {
        let p = e.path();
        if !p.is_dir() {
            continue;
        }
        let ev = p.join("events.jsonl");
        if ev.is_file() {
            let mt = file_mtime(&ev);
            if now - mt <= max_age {
                cands.push((mt, p));
            }
        }
    }
    cands.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    let mut out = Vec::new();
    for (mtime, sdir) in cands.into_iter().take(limit) {
        let mut name = String::new();
        let mut cwd = String::new();
        if let Ok(ws) = std::fs::read_to_string(sdir.join("workspace.yaml")) {
            for ln in ws.lines() {
                if let Some(v) = ln.strip_prefix("name:") {
                    name = v.trim().trim_matches('"').to_string();
                } else if let Some(v) = ln.strip_prefix("cwd:") {
                    cwd = v.trim().trim_matches('"').to_string();
                }
            }
        }
        if cwd.contains("/.copilot/chats/") {
            cwd.clear();
        }

        let (lines, _) = tail_lines(&sdir.join("events.jsonl"), 65_536);
        let mut busy = false;
        let mut shut = false;
        let mut state = AgentState::Think;
        let mut task = match lang {
            Lang::En => "Thinking",
            Lang::PtBr => "Pensando",
        }
        .to_string();

        for line in &lines {
            let Ok(d) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let t = d.get("type").and_then(|v| v.as_str()).unwrap_or("");
            let data = d.get("data").and_then(|v| v.as_object());
            match t {
                "assistant.turn_start" | "user.message" => {
                    busy = true;
                    shut = false;
                    state = AgentState::Think;
                    task = match lang {
                        Lang::En => "Thinking",
                        Lang::PtBr => "Pensando",
                    }
                    .to_string();
                }
                "tool.execution_start" => {
                    busy = true;
                    let tn = data
                        .and_then(|m| m.get("toolName").or_else(|| m.get("name")))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let low = tn.to_ascii_lowercase();
                    if low.contains("edit") || low.contains("write") || low.contains("create") {
                        state = AgentState::Edit;
                        task = match lang {
                            Lang::En => "Editing files",
                            Lang::PtBr => "Editando arquivos",
                        }
                        .to_string();
                    } else if low.contains("bash")
                        || low.contains("shell")
                        || low.contains("command")
                    {
                        state = AgentState::Run;
                        task = match lang {
                            Lang::En => "Running command",
                            Lang::PtBr => "Executando comando",
                        }
                        .to_string();
                    } else if !tn.is_empty() {
                        state = AgentState::Read;
                        let raw = match lang {
                            Lang::En => format!("Using {tn}"),
                            Lang::PtBr => format!("Usando {tn}"),
                        };
                        task = clip_str(&raw, 34);
                    }
                }
                "permission.requested" | "user_input.requested" | "external_tool.requested" => {
                    busy = true;
                    state = AgentState::Wait;
                    task = match lang {
                        Lang::En => "Waiting for your reply",
                        Lang::PtBr => "Aguardando sua resposta",
                    }
                    .to_string();
                }
                "assistant.turn_end" | "session.idle" => {
                    busy = false;
                }
                "session.shutdown" => {
                    busy = false;
                    shut = true;
                }
                _ => {}
            }
        }

        out.push(CopilotSession {
            id: sdir
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string(),
            mtime,
            age: (now - mtime).max(0.0),
            title: name,
            cwd,
            busy,
            shutdown: shut,
            state,
            task,
        });
    }
    out
}

pub fn collect(procs: &[ProcessInfo], opts: &DetectOptions, midnight_ts: f64) -> AdapterResult {
    let mut res = AdapterResult::default();
    let copilot_proc = procs.iter().find(|p| {
        let stem = p.argv0_stem();
        matches!(stem.as_str(), "github-copilot-desktop" | "copilot")
            || p.cmdline.contains("@github/copilot")
    });

    let sessions = scan_sessions(
        &opts.paths.copilot_dir,
        opts.now,
        opts.lang,
        6.0 * 3600.0,
        8,
    );
    for cs in sessions.iter().take(4) {
        if midnight_ts > 0.0 && cs.mtime >= midnight_ts {
            res.sessions_today += 1;
        }
        let working = cs.busy && !cs.shutdown && cs.age <= 900.0;
        res.recent.push(RecentItem {
            id: "copilot".to_string(),
            agent: "Copilot".to_string(),
            mascot: "copilot".to_string(),
            title: if cs.title.is_empty() {
                "Copilot".to_string()
            } else {
                clip_str(&cs.title, 64)
            },
            project: short_path_name(&cs.cwd),
            ago: format_ago(cs.age, opts.lang),
            mtime: cs.mtime,
            running: working,
            meta: String::new(),
            resume_cmd: String::new(),
            cwd: cs.cwd.clone(),
        });
    }

    let Some(proc_) = copilot_proc else {
        return res;
    };

    let mut shown = 0usize;
    for cs in &sessions {
        let working = cs.busy && !cs.shutdown && cs.age <= 900.0;
        if !working && (shown > 0 || cs.age > 1800.0) {
            continue;
        }
        let (st, task) = if working {
            (cs.state, cs.task.clone())
        } else {
            (AgentState::Idle, tr_ready(opts.lang).to_string())
        };
        let proj = {
            let s = short_path_name(&cs.cwd);
            if s.is_empty() {
                "Copilot".to_string()
            } else {
                s
            }
        };
        res.sessions.push(AgentSession {
            agent_id: "copilot".to_string(),
            agent_name: "Copilot".to_string(),
            mascot: "copilot".to_string(),
            priority: 7,
            uptime_min: proc_.uptime_min,
            mtime: cs.mtime,
            key: format!("copilot:{}", cs.id),
            state: st,
            state_label: st.label(opts.lang).to_string(),
            project: proj,
            title: if st.is_active() {
                clip_str(&cs.title, 64)
            } else {
                String::new()
            },
            task: task.clone(),
            focus: task,
            meta: String::new(),
            resume_cmd: String::new(),
            cwd: cs.cwd.clone(),
            subagents: 0,
            steps_done: 0,
            steps_total: 0,
            steps: Vec::new(),
        });
        shown += 1;
    }

    if shown == 0 {
        let ready = tr_ready(opts.lang).to_string();
        res.sessions.push(AgentSession {
            agent_id: "copilot".to_string(),
            agent_name: "Copilot".to_string(),
            mascot: "copilot".to_string(),
            priority: 7,
            uptime_min: proc_.uptime_min,
            mtime: 0.0,
            key: "copilot:app".to_string(),
            state: AgentState::Idle,
            state_label: AgentState::Idle.label(opts.lang).to_string(),
            project: "Copilot".to_string(),
            title: String::new(),
            task: ready.clone(),
            focus: ready,
            meta: String::new(),
            resume_cmd: String::new(),
            cwd: String::new(),
            subagents: 0,
            steps_done: 0,
            steps_total: 0,
            steps: Vec::new(),
        });
    }

    res
}
