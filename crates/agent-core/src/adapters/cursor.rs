use std::path::Path;

use serde_json::Value;

use crate::DetectOptions;
use crate::adapters::tr_ready;
use crate::model::{AdapterResult, AgentSession, AgentState, Lang, RecentItem};
use crate::platform::{ProcessInfo, clip_str, file_mtime, format_ago, short_path_name};

struct CursorMeta {
    title: String,
    cwd: String,
    mtime: f64,
}

fn scan_cursor_chats(cursor_dir: &Path) -> Vec<CursorMeta> {
    let chats = cursor_dir.join("chats");
    let mut out = Vec::new();
    let Ok(hashes) = std::fs::read_dir(chats) else {
        return out;
    };
    for h in hashes.flatten() {
        let hp = h.path();
        if !hp.is_dir() {
            continue;
        }
        let Ok(sessions) = std::fs::read_dir(hp) else {
            continue;
        };
        for s in sessions.flatten() {
            let sp = s.path();
            let meta_path = sp.join("meta.json");
            if !meta_path.is_file() {
                continue;
            }
            let Ok(raw) = std::fs::read_to_string(&meta_path) else {
                continue;
            };
            let Ok(v) = serde_json::from_str::<Value>(&raw) else {
                continue;
            };
            let title = v
                .get("title")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let cwd = v
                .get("cwd")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let updated_ms = v.get("updatedAtMs").and_then(|x| x.as_f64()).unwrap_or(0.0);
            let mt = if updated_ms > 0.0 {
                updated_ms / 1000.0
            } else {
                file_mtime(&meta_path)
            };
            out.push(CursorMeta {
                title,
                cwd,
                mtime: mt,
            });
        }
    }
    out.sort_by(|a, b| {
        b.mtime
            .partial_cmp(&a.mtime)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}

pub fn collect(procs: &[ProcessInfo], opts: &DetectOptions, midnight_ts: f64) -> AdapterResult {
    let mut res = AdapterResult::default();
    let mut cli_procs: Vec<&ProcessInfo> = Vec::new();
    let mut ide_proc: Option<&ProcessInfo> = None;

    for p in procs {
        if p.cmdline.contains(" mcp") || p.cmdline.contains("--mcp") {
            continue;
        }
        let stem = p.argv0_stem();
        if stem == "cursor-agent" || p.name.eq_ignore_ascii_case("cursor-agent") {
            cli_procs.push(p);
        } else if (stem == "cursor"
            || p.name.eq_ignore_ascii_case("cursor")
            || p.cmdline.contains("Cursor.app"))
            && ide_proc.is_none()
        {
            ide_proc = Some(p);
        }
    }

    let chats = scan_cursor_chats(&opts.paths.cursor_dir);
    for c in chats.iter().take(4) {
        if midnight_ts > 0.0 && c.mtime >= midnight_ts {
            res.sessions_today += 1;
        }
        res.recent.push(RecentItem {
            id: "cursor".to_string(),
            agent: "Cursor".to_string(),
            mascot: "cursor".to_string(),
            title: if c.title.is_empty() {
                "Cursor".to_string()
            } else {
                clip_str(&c.title, 64)
            },
            project: short_path_name(&c.cwd),
            ago: format_ago((opts.now - c.mtime).max(0.0), opts.lang),
            mtime: c.mtime,
            running: false,
            meta: String::new(),
            resume_cmd: String::new(),
            cwd: c.cwd.clone(),
        });
    }

    // Check if Cursor's workspace storage DB was actively written in the last 8s (real composer turn)
    let ws_storage = opts.paths.cursor_app_data.join("User/workspaceStorage");
    let latest_chat_age = chats
        .first()
        .map(|c| (opts.now - c.mtime).max(0.0))
        .unwrap_or(999_999.0);

    for p in &cli_procs {
        let proj = {
            let s = short_path_name(&p.cwd);
            if s.is_empty() {
                "Cursor".to_string()
            } else {
                s
            }
        };
        let active_chat = latest_chat_age <= 10.0;
        let (state, task) = if active_chat {
            (
                AgentState::Think,
                match opts.lang {
                    Lang::En => "Working in Cursor",
                    Lang::PtBr => "Trabalhando no Cursor",
                }
                .to_string(),
            )
        } else {
            (AgentState::Idle, tr_ready(opts.lang).to_string())
        };
        res.sessions.push(AgentSession {
            agent_id: "cursor".to_string(),
            agent_name: "Cursor".to_string(),
            mascot: "cursor".to_string(),
            priority: 7,
            uptime_min: p.uptime_min,
            mtime: 0.0,
            key: format!("cursor:cli:{}", p.pid),
            state,
            state_label: state.label(opts.lang).to_string(),
            project: proj,
            title: String::new(),
            task: task.clone(),
            focus: task,
            meta: String::new(),
            resume_cmd: String::new(),
            cwd: p.cwd.clone(),
            subagents: 0,
            steps_done: 0,
            steps_total: 0,
            steps: Vec::new(),
        });
    }

    if cli_procs.is_empty()
        && let Some(ide) = ide_proc
    {
        let _ = ws_storage;
        let ready = tr_ready(opts.lang).to_string();
        res.sessions.push(AgentSession {
            agent_id: "cursor".to_string(),
            agent_name: "Cursor".to_string(),
            mascot: "cursor".to_string(),
            priority: 7,
            uptime_min: ide.uptime_min,
            mtime: 0.0,
            key: "cursor:ide".to_string(),
            state: AgentState::Idle,
            state_label: AgentState::Idle.label(opts.lang).to_string(),
            project: short_path_name(&ide.cwd),
            title: String::new(),
            task: ready.clone(),
            focus: ready,
            meta: String::new(),
            resume_cmd: String::new(),
            cwd: ide.cwd.clone(),
            subagents: 0,
            steps_done: 0,
            steps_total: 0,
            steps: Vec::new(),
        });
    }

    res
}
