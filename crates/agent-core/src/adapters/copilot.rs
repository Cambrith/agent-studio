use std::fs;
use std::path::Path;

use crate::DetectOptions;
use crate::adapters::tr_ready;
use crate::model::{AdapterResult, AgentSession, AgentState, Lang, RecentItem};
use crate::platform::{ProcessInfo, clip_str, file_mtime, format_ago, short_path_name, tail_lines};
use serde_json::Value;

struct CopilotSessionMeta {
    id: String,
    name: String,
    cwd: String,
    mtime: f64,
    busy: bool,
    shutdown: bool,
    state: AgentState,
    task: String,
}

fn parse_workspace_yaml(path: &Path) -> (String, String, Option<f64>) {
    let Ok(raw) = fs::read_to_string(path) else {
        return (String::new(), String::new(), None);
    };
    let mut name = String::new();
    let mut cwd = String::new();
    let mut updated_ts = None;
    for line in raw.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("name:") {
            name = rest.trim().trim_matches(['"', '\'']).to_string();
        } else if let Some(rest) = trimmed.strip_prefix("cwd:") {
            cwd = rest.trim().trim_matches(['"', '\'']).to_string();
        } else if let Some(rest) = trimmed.strip_prefix("updated_at:") {
            let iso = rest.trim().trim_matches(['"', '\'']);
            if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(iso) {
                updated_ts = Some(dt.timestamp() as f64);
            }
        }
    }
    (name, cwd, updated_ts)
}

fn classify_copilot_tool(tool_name: &str, lang: Lang) -> (AgentState, String) {
    let low = tool_name.to_ascii_lowercase();
    if low.contains("edit")
        || low.contains("write")
        || low.contains("create")
        || low.contains("patch")
    {
        let verb = match lang {
            Lang::En => "Editing",
            Lang::PtBr => "Editando",
        };
        (AgentState::Edit, format!("{verb} ({tool_name})"))
    } else if low.contains("read")
        || low.contains("view")
        || low.contains("grep")
        || low.contains("glob")
        || low.contains("search")
    {
        let verb = match lang {
            Lang::En => "Reading",
            Lang::PtBr => "Lendo",
        };
        (AgentState::Read, format!("{verb} ({tool_name})"))
    } else if low.contains("ask") || low.contains("confirm") {
        (
            AgentState::Wait,
            match lang {
                Lang::En => "Waiting for your input",
                Lang::PtBr => "Aguardando você",
            }
            .to_string(),
        )
    } else {
        let verb = match lang {
            Lang::En => "Running",
            Lang::PtBr => "Executando",
        };
        (AgentState::Run, format!("{verb} ({tool_name})"))
    }
}

fn scan_copilot_sessions(copilot_dir: &Path, now: f64, lang: Lang) -> Vec<CopilotSessionMeta> {
    let root = copilot_dir.join("session-state");
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(root) else {
        return out;
    };
    for ent in entries.flatten() {
        let sp = ent.path();
        if !sp.is_dir() {
            continue;
        }
        let sid = sp
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        if sid.is_empty() {
            continue;
        }
        let events_path = sp.join("events.jsonl");
        if !events_path.is_file() {
            continue;
        }
        let (ws_name, ws_cwd, ws_ts) = parse_workspace_yaml(&sp.join("workspace.yaml"));
        let (lines, ev_mtime) = tail_lines(&events_path, 32768);
        let mtime = ev_mtime
            .max(ws_ts.unwrap_or(0.0))
            .max(file_mtime(&events_path));
        let age = (now - mtime).max(0.0);

        let mut busy = false;
        let mut shutdown = false;
        let mut state = AgentState::Idle;
        let mut task = tr_ready(lang).to_string();

        for raw in lines {
            let Ok(v) = serde_json::from_str::<Value>(&raw) else {
                continue;
            };
            let ev_type = v.get("type").and_then(|x| x.as_str()).unwrap_or("");
            match ev_type {
                "assistant.turn_start" | "user.message" => {
                    busy = true;
                    shutdown = false;
                    state = AgentState::Think;
                    task = match lang {
                        Lang::En => "Thinking",
                        Lang::PtBr => "Pensando",
                    }
                    .to_string();
                }
                "tool.execution_start" => {
                    busy = true;
                    shutdown = false;
                    let tool = v
                        .get("data")
                        .and_then(|d| d.get("toolName").or_else(|| d.get("name")))
                        .and_then(|x| x.as_str())
                        .unwrap_or("tool");
                    (state, task) = classify_copilot_tool(tool, lang);
                }
                "permission.requested" | "user_input.requested" => {
                    busy = true;
                    shutdown = false;
                    state = AgentState::Wait;
                    task = match lang {
                        Lang::En => "Waiting for approval",
                        Lang::PtBr => "Aguardando aprovação",
                    }
                    .to_string();
                }
                "assistant.turn_end" | "session.error" => {
                    busy = false;
                    state = AgentState::Idle;
                    task = tr_ready(lang).to_string();
                }
                "session.shutdown" => {
                    busy = false;
                    shutdown = true;
                    state = AgentState::Idle;
                    task = tr_ready(lang).to_string();
                }
                _ => {}
            }
        }

        if age > 900.0 || shutdown {
            busy = false;
            state = AgentState::Idle;
            task = tr_ready(lang).to_string();
        }

        out.push(CopilotSessionMeta {
            id: sid,
            name: ws_name,
            cwd: ws_cwd,
            mtime,
            busy,
            shutdown,
            state,
            task,
        });
    }

    out.sort_by(|a, b| {
        b.mtime
            .partial_cmp(&a.mtime)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}

fn is_copilot_proc(p: &ProcessInfo) -> bool {
    let low_cl = p.cmdline.to_ascii_lowercase();
    if low_cl.contains(" mcp")
        || low_cl.contains("--mcp")
        || low_cl.contains("--version")
        || low_cl.contains("--help")
    {
        return false;
    }
    let stem = p.argv0_stem();
    stem == "github-copilot-desktop"
        || stem == "copilot"
        || stem == "copilot.exe"
        || p.name.eq_ignore_ascii_case("github-copilot-desktop")
        || p.name.eq_ignore_ascii_case("copilot")
        || low_cl.contains("@github/copilot")
        || p.cmdline.contains("GitHub Copilot.app")
        || p.cmdline.contains("GitHub Copilot.exe")
}

pub fn collect(procs: &[ProcessInfo], opts: &DetectOptions, midnight_ts: f64) -> AdapterResult {
    let mut res = AdapterResult::default();
    let copilot_procs: Vec<&ProcessInfo> = procs.iter().filter(|p| is_copilot_proc(p)).collect();
    let sessions = scan_copilot_sessions(&opts.paths.copilot_dir, opts.now, opts.lang);

    for cs in &sessions {
        if midnight_ts > 0.0 && cs.mtime >= midnight_ts {
            res.sessions_today += 1;
        }
    }
    for cs in sessions.iter().take(4) {
        res.recent.push(RecentItem {
            id: "copilot".to_string(),
            agent: "Copilot".to_string(),
            mascot: "copilot".to_string(),
            title: if cs.name.is_empty() {
                "Copilot".to_string()
            } else {
                clip_str(&cs.name, 64)
            },
            project: short_path_name(&cs.cwd),
            ago: format_ago((opts.now - cs.mtime).max(0.0), opts.lang),
            mtime: cs.mtime,
            running: cs.busy && !cs.shutdown,
            meta: String::new(),
            resume_cmd: String::new(),
            cwd: cs.cwd.clone(),
        });
    }

    if let Some(proc_ref) = copilot_procs.first() {
        let any_working = sessions
            .iter()
            .any(|cs| cs.busy && !cs.shutdown && (opts.now - cs.mtime).max(0.0) <= 900.0);
        let mut shown = 0usize;
        for cs in &sessions {
            let age = (opts.now - cs.mtime).max(0.0);
            let working = cs.busy && !cs.shutdown && age <= 900.0;
            if !working && (any_working || shown > 0 || age > 1800.0) {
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
                priority: 5,
                uptime_min: proc_ref.uptime_min,
                mtime: cs.mtime,
                key: format!("copilot:{}", cs.id),
                state: st,
                state_label: st.label(opts.lang).to_string(),
                project: proj,
                title: clip_str(&cs.name, 64),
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
            let proj = {
                let s = short_path_name(&proc_ref.cwd);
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
                priority: 5,
                uptime_min: proc_ref.uptime_min,
                mtime: 0.0,
                key: "copilot:app".to_string(),
                state: AgentState::Idle,
                state_label: AgentState::Idle.label(opts.lang).to_string(),
                project: proj,
                title: String::new(),
                task: ready.clone(),
                focus: ready,
                meta: String::new(),
                resume_cmd: String::new(),
                cwd: proc_ref.cwd.clone(),
                subagents: 0,
                steps_done: 0,
                steps_total: 0,
                steps: Vec::new(),
            });
        }
    }

    res
}
