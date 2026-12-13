use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use chrono::DateTime;
use rusqlite::{Connection, OpenFlags};
use serde_json::Value;

use crate::DetectOptions;
use crate::adapters::{clean_json_str, normalize_steps, tr_ready};
use crate::model::{AdapterResult, AgentSession, AgentState, Lang, RecentItem, StepItem};
use crate::platform::{
    ProcessInfo, clip_str, format_ago, format_tokens, is_file_locked, is_scratch_workspace,
    short_model, short_path_name, tail_lines,
};

#[derive(Debug, Clone)]
struct AgySummary {
    id: String,
    title: String,
    steps: usize,
    mtime: f64,
    status: String,
    running: bool,
    cwd: String,
    project: String,
    subagents: usize,
}

fn active_locks(agy_dir: &Path, limit: usize) -> HashSet<String> {
    let pres_dir = agy_dir.join("presence");
    let Ok(entries) = std::fs::read_dir(&pres_dir) else {
        return HashSet::new();
    };
    let mut files: Vec<(f64, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) == Some("lock") && p.is_file() {
            let mt = crate::platform::file_mtime(&p);
            files.push((mt, p));
        }
    }
    files.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut locked = HashSet::new();
    for (_, lp) in files.into_iter().take(limit) {
        if is_file_locked(&lp)
            && let Some(stem) = lp.file_stem().and_then(|s| s.to_str())
        {
            locked.insert(stem.to_string());
        }
    }
    locked
}

fn parse_workspace_uri(raw: &str) -> (String, String) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return (String::new(), String::new());
    }
    let first = if let Ok(Value::Array(arr)) = serde_json::from_str::<Value>(trimmed) {
        arr.first()
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string()
    } else {
        return (String::new(), String::new());
    };
    if first.is_empty() {
        return (String::new(), String::new());
    }
    let stripped = first.strip_prefix("file://").unwrap_or(&first);
    let decoded = percent_decode(stripped);
    let clean = decoded.trim_end_matches(['/', '\\']).to_string();
    if clean.is_empty() || is_scratch_workspace(&clean) {
        return (String::new(), String::new());
    }
    let proj = short_path_name(&clean);
    (clean, proj)
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2]))
        {
            out.push((h << 4) | l);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn parse_iso_ts(raw: &str) -> f64 {
    let s = raw.trim().replace(' ', "T");
    if let Ok(dt) = DateTime::parse_from_rfc3339(&s) {
        return dt.timestamp() as f64 + (dt.timestamp_subsec_nanos() as f64 / 1e9);
    }
    // Handle timestamps like "2026-12-13T11:54:34.670734669+00:00"
    if let Some(plus_pos) = s.find(['+', 'Z']) {
        let (main, tz) = s.split_at(plus_pos);
        if let Some(dot) = main.find('.') {
            let frac = &main[dot + 1..];
            let clamped = &frac[..frac.len().min(6)];
            let normalized = format!("{}.{}{}", &main[..dot], clamped, tz);
            if let Ok(dt) = DateTime::parse_from_rfc3339(&normalized) {
                return dt.timestamp() as f64 + (dt.timestamp_subsec_nanos() as f64 / 1e9);
            }
        }
    }
    0.0
}

fn read_summaries(agy_dir: &Path, limit: usize) -> Vec<AgySummary> {
    let db_path = agy_dir.join("conversation_summaries.db");
    if !db_path.exists() {
        return Vec::new();
    }
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let Ok(conn) = Connection::open_with_flags(&db_path, flags) else {
        return Vec::new();
    };
    let _ = conn.busy_timeout(std::time::Duration::from_millis(250));

    let query_ext = "SELECT conversation_id, title, step_count, last_modified_time, status, \
                     workspace_uris, parent_conversation_id, killed \
                     FROM conversation_summaries \
                     ORDER BY last_modified_time DESC LIMIT ?1";
    let fetch_lim = (limit * 3).max(24) as i64;

    let mut rows_out: Vec<AgySummary> = Vec::new();
    let mut running_subagents: HashMap<String, usize> = HashMap::new();

    if let Ok(mut stmt) = conn.prepare(query_ext) {
        if let Ok(iter) = stmt.query_map([fetch_lim], |row| {
            let cid: String = row.get::<_, Option<String>>(0)?.unwrap_or_default();
            let title: String = row.get::<_, Option<String>>(1)?.unwrap_or_default();
            let steps: i64 = row.get::<_, Option<i64>>(2)?.unwrap_or(0);
            let lm: String = row.get::<_, Option<String>>(3)?.unwrap_or_default();
            let status: String = row.get::<_, Option<String>>(4)?.unwrap_or_default();
            let ws_uris: String = row.get::<_, Option<String>>(5)?.unwrap_or_default();
            let parent_cid: String = row.get::<_, Option<String>>(6)?.unwrap_or_default();
            let killed: i64 = row.get::<_, Option<i64>>(7)?.unwrap_or(0);
            Ok((cid, title, steps, lm, status, ws_uris, parent_cid, killed))
        }) {
            for r in iter.flatten() {
                let (cid, title, steps, lm, status, ws_uris, parent_cid, killed) = r;
                if killed != 0 {
                    continue;
                }
                // STRICT: Only CASCADE_RUN_STATUS_RUNNING or WAITING counts as active;
                // never treat bare not_fully_idle as running.
                let is_running =
                    status == "CASCADE_RUN_STATUS_RUNNING" || status.contains("WAITING");
                let pcid = parent_cid.trim();
                if !pcid.is_empty() {
                    if is_running {
                        *running_subagents.entry(pcid.to_string()).or_insert(0) += 1;
                    }
                    continue;
                }
                let (cwd, project) = parse_workspace_uri(&ws_uris);
                rows_out.push(AgySummary {
                    id: cid,
                    title: title.trim().to_string(),
                    steps: steps.max(0) as usize,
                    mtime: parse_iso_ts(&lm),
                    status,
                    running: is_running,
                    cwd,
                    project,
                    subagents: 0,
                });
            }
        }
    } else if let Ok(mut stmt) = conn.prepare(
        "SELECT conversation_id, title, step_count, last_modified_time, status \
         FROM conversation_summaries ORDER BY last_modified_time DESC LIMIT ?1",
    ) && let Ok(iter) = stmt.query_map([limit as i64], |row| {
        let cid: String = row.get::<_, Option<String>>(0)?.unwrap_or_default();
        let title: String = row.get::<_, Option<String>>(1)?.unwrap_or_default();
        let steps: i64 = row.get::<_, Option<i64>>(2)?.unwrap_or(0);
        let lm: String = row.get::<_, Option<String>>(3)?.unwrap_or_default();
        let status: String = row.get::<_, Option<String>>(4)?.unwrap_or_default();
        Ok((cid, title, steps, lm, status))
    }) {
        for r in iter.flatten() {
            let (cid, title, steps, lm, status) = r;
            let is_running = status == "CASCADE_RUN_STATUS_RUNNING" || status.contains("WAITING");
            rows_out.push(AgySummary {
                id: cid,
                title: title.trim().to_string(),
                steps: steps.max(0) as usize,
                mtime: parse_iso_ts(&lm),
                status,
                running: is_running,
                cwd: String::new(),
                project: String::new(),
                subagents: 0,
            });
        }
    }

    for item in &mut rows_out {
        if let Some(&cnt) = running_subagents.get(&item.id) {
            item.subagents = cnt;
        }
    }
    rows_out.truncate(limit);
    rows_out
}

fn map_agy_tool(name: &str, lang: Lang) -> (AgentState, &'static str) {
    match name {
        "edit_file"
        | "write_file"
        | "write_to_file"
        | "replace_file_content"
        | "multi_replace_file_content" => (
            AgentState::Edit,
            match lang {
                Lang::En => "Editing",
                Lang::PtBr => "Editando",
            },
        ),
        "read_file" | "view_file" | "view_file_outline" | "view_code_item" => (
            AgentState::Read,
            match lang {
                Lang::En => "Reading",
                Lang::PtBr => "Lendo",
            },
        ),
        "grep_search" => (
            AgentState::Read,
            match lang {
                Lang::En => "Searching code",
                Lang::PtBr => "Buscando no código",
            },
        ),
        "find_by_name" => (
            AgentState::Read,
            match lang {
                Lang::En => "Exploring files",
                Lang::PtBr => "Explorando arquivos",
            },
        ),
        "list_dir" => (
            AgentState::Read,
            match lang {
                Lang::En => "Listing folder",
                Lang::PtBr => "Listando pasta",
            },
        ),
        "search_web" => (
            AgentState::Read,
            match lang {
                Lang::En => "Searching web",
                Lang::PtBr => "Pesquisando na web",
            },
        ),
        "read_url_content" | "read_resource" | "list_resources" => (
            AgentState::Read,
            match lang {
                Lang::En => "Reading web/resource",
                Lang::PtBr => "Lendo recurso",
            },
        ),
        "run_command" | "command_status" | "send_command_input" | "run_workflow"
        | "call_mcp_tool" => (
            AgentState::Run,
            match lang {
                Lang::En => "Running command",
                Lang::PtBr => "Executando comando",
            },
        ),
        "invoke_subagent" | "define_subagent" => (
            AgentState::Think,
            match lang {
                Lang::En => "Coordinating subagent",
                Lang::PtBr => "Coordenando subagente",
            },
        ),
        "enter_plan_mode" | "exit_plan_mode" => (
            AgentState::Think,
            match lang {
                Lang::En => "Planning",
                Lang::PtBr => "Planejando",
            },
        ),
        "ask_question" | "notify_user" => (
            AgentState::Wait,
            match lang {
                Lang::En => "Waiting for your reply",
                Lang::PtBr => "Aguardando sua resposta",
            },
        ),
        _ => (
            AgentState::Run,
            match lang {
                Lang::En => "Working",
                Lang::PtBr => "Trabalhando",
            },
        ),
    }
}

fn analyze_conversation(
    agy_dir: &Path,
    summary: &AgySummary,
    has_lock: bool,
    now: f64,
    lang: Lang,
    uptime_min: u64,
) -> AgentSession {
    let transcript = agy_dir
        .join("brain")
        .join(&summary.id)
        .join(".system_generated")
        .join("logs")
        .join("transcript.jsonl");

    let (lines, mtime) = if transcript.exists() {
        tail_lines(&transcript, 163_840)
    } else {
        (Vec::new(), summary.mtime)
    };
    let effective_mtime = if mtime > 0.0 { mtime } else { summary.mtime };
    let age = if effective_mtime > 0.0 {
        (now - effective_mtime).max(0.0)
    } else {
        999_999.0
    };

    // Guard against stale DB rows left in RUNNING after a crash:
    // require either an active presence lock OR fresh activity (< 180s).
    let truly_running = summary.running && (has_lock || age <= 180.0);

    let mut state = AgentState::Idle;
    let mut task = String::new();
    let mut subagents = summary.subagents;
    let mut model = String::new();
    let mut ctx_tokens: u64 = 0;
    let mut live_focus = String::new();
    let mut steps: Vec<StepItem> = Vec::new();
    let mut steps_done = 0usize;
    let mut steps_total = 0usize;
    let mut current_step = String::new();
    let mut last_type = String::new();
    let mut had_tool_calls = false;
    let mut last_tool_was_wait = false;
    let mut turn_subagents = 0usize;

    for line in &lines {
        let Ok(d) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let t = d.get("type").and_then(|v| v.as_str()).unwrap_or("");
        last_type = t.to_string();

        if let Some(m) = d.get("model").and_then(|v| v.as_str())
            && !m.is_empty()
        {
            model = short_model(m);
        }
        let in_tok = d.get("input_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
        let cache_tok = d
            .get("cache_read_tokens")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        if in_tok + cache_tok > 0 {
            ctx_tokens = in_tok + cache_tok;
        }

        match t {
            "USER_INPUT" => {
                state = AgentState::Think;
                task = match lang {
                    Lang::En => "Reading prompt",
                    Lang::PtBr => "Analisando pedido",
                }
                .to_string();
                had_tool_calls = false;
                last_tool_was_wait = false;
                turn_subagents = 0;
            }
            "PLANNER_RESPONSE" => {
                let tc = d
                    .get("tool_calls")
                    .or_else(|| d.get("toolCalls"))
                    .and_then(|v| v.as_array());
                if let Some(calls) = tc {
                    if !calls.is_empty() {
                        had_tool_calls = true;
                        for call in calls {
                            let name = call.get("name").and_then(|v| v.as_str()).unwrap_or("");
                            let args_val = call.get("arguments").or_else(|| call.get("args"));
                            let args_obj: Option<serde_json::Map<String, Value>> = match args_val {
                                Some(Value::Object(m)) => Some(m.clone()),
                                Some(Value::String(s)) => {
                                    serde_json::from_str::<Value>(s).ok().and_then(|v| {
                                        if let Value::Object(m) = v {
                                            Some(m)
                                        } else {
                                            None
                                        }
                                    })
                                }
                                _ => None,
                            };

                            if name == "invoke_subagent" {
                                turn_subagents += 1;
                            }
                            if name == "update_focus" {
                                if let Some(ref m) = args_obj {
                                    let fv = clean_json_str(m.get("focus"));
                                    if !fv.is_empty() {
                                        live_focus = fv;
                                    }
                                }
                                continue;
                            }
                            if name == "update_steps" {
                                let (st_items, sd, stot, cur) = normalize_steps(
                                    args_obj.as_ref().and_then(|m| m.get("steps")),
                                    "title",
                                );
                                steps = st_items;
                                steps_done = sd;
                                steps_total = stot;
                                current_step = cur;
                                continue;
                            }

                            let (mapped_state, prefix) = map_agy_tool(name, lang);
                            state = mapped_state;
                            last_tool_was_wait = mapped_state == AgentState::Wait;

                            if let Some(ref m) = args_obj {
                                if matches!(mapped_state, AgentState::Edit | AgentState::Read) {
                                    let target = clean_json_str(
                                        m.get("Path")
                                            .or_else(|| m.get("AbsolutePath"))
                                            .or_else(|| m.get("TargetFile"))
                                            .or_else(|| m.get("DirectoryPath")),
                                    );
                                    if !target.is_empty() {
                                        task = format!("{prefix} {}", short_path_name(&target));
                                    } else if name == "search_web" {
                                        let q = clean_json_str(m.get("query"));
                                        if !q.is_empty() {
                                            task = format!("{prefix}: {}", clip_str(&q, 24));
                                        } else {
                                            task = prefix.to_string();
                                        }
                                    } else {
                                        task = prefix.to_string();
                                    }
                                } else if name == "run_command" {
                                    let sum = clean_json_str(m.get("toolSummary"));
                                    task = if sum.is_empty() {
                                        prefix.to_string()
                                    } else {
                                        clip_str(&sum, 42)
                                    };
                                } else if name == "invoke_subagent" {
                                    let role = clean_json_str(m.get("Role"));
                                    task = if role.is_empty() {
                                        prefix.to_string()
                                    } else {
                                        format!("Subagent: {}", clip_str(&role, 28))
                                    };
                                } else {
                                    task = prefix.to_string();
                                }
                            } else {
                                task = prefix.to_string();
                            }
                        }
                    } else {
                        had_tool_calls = false;
                        last_tool_was_wait = false;
                    }
                } else {
                    had_tool_calls = false;
                    last_tool_was_wait = false;
                }
            }
            _ => {}
        }
    }

    if summary.status.contains("WAITING") {
        state = AgentState::Wait;
        if task.is_empty() {
            task = match lang {
                Lang::En => "Waiting for your reply",
                Lang::PtBr => "Aguardando sua resposta",
            }
            .to_string();
        }
    } else if truly_running {
        subagents = subagents.max(turn_subagents);
        if state == AgentState::Idle || last_type == "GENERIC" || last_type == "USER_INPUT" {
            state = AgentState::Think;
            task = if !current_step.is_empty() {
                current_step.clone()
            } else if !live_focus.is_empty() {
                live_focus.clone()
            } else if last_type == "GENERIC" {
                match lang {
                    Lang::En => "Analyzing results",
                    Lang::PtBr => "Analisando resultados",
                }
                .to_string()
            } else {
                match lang {
                    Lang::En => "Analyzing request",
                    Lang::PtBr => "Analisando pedido",
                }
                .to_string()
            };
        } else if last_type == "PLANNER_RESPONSE" && !had_tool_calls {
            state = AgentState::Think;
            task = if !current_step.is_empty() {
                current_step.clone()
            } else if !live_focus.is_empty() {
                live_focus.clone()
            } else {
                match lang {
                    Lang::En => "Writing response",
                    Lang::PtBr => "Respondendo",
                }
                .to_string()
            };
        }
    } else {
        // DB says IDLE (or stale). Only preserve Wait if last tool call was ask_question/notify_user
        // AND it's locked + very fresh; otherwise drop immediately to Idle.
        if !(last_tool_was_wait && has_lock && age <= 120.0) {
            state = AgentState::Idle;
            task = tr_ready(lang).to_string();
            subagents = 0;
            steps.clear();
            steps_done = 0;
            steps_total = 0;
        }
    }

    // CRITICAL ANTI-FALSE-POSITIVE RULE:
    // When Idle, NEVER copy the last conversation title into `focus` or `task`.
    let focus = if state == AgentState::Wait {
        if summary.title.is_empty() {
            task.clone()
        } else {
            format!("{task} · {}", clip_str(&summary.title, 36))
        }
    } else if state.is_active() {
        if !current_step.is_empty() {
            current_step
        } else if !live_focus.is_empty() {
            live_focus
        } else {
            task.clone()
        }
    } else {
        tr_ready(lang).to_string()
    };

    let mut meta_parts = Vec::new();
    if !model.is_empty() {
        meta_parts.push(model);
    }
    let tok_str = format_tokens(ctx_tokens);
    if !tok_str.is_empty() {
        meta_parts.push(tok_str);
    } else if summary.steps > 0 && state.is_active() {
        meta_parts.push(match lang {
            Lang::En => format!("{} steps", summary.steps),
            Lang::PtBr => format!("{} passos", summary.steps),
        });
    }

    let proj = if state == AgentState::Idle {
        String::new()
    } else {
        summary.project.clone()
    };

    AgentSession {
        agent_id: "antigravity".to_string(),
        agent_name: "Antigravity".to_string(),
        mascot: "antigravity".to_string(),
        priority: 2,
        uptime_min,
        mtime: effective_mtime,
        key: format!("antigravity:{}", summary.id),
        state,
        state_label: state.label(lang).to_string(),
        project: proj,
        title: if state.is_active() {
            clip_str(&summary.title, 64)
        } else {
            String::new()
        },
        task: clip_str(&task, 46),
        focus: clip_str(&focus, 64),
        meta: meta_parts.join(" · "),
        resume_cmd: String::new(),
        cwd: if state.is_active() {
            summary.cwd.clone()
        } else {
            String::new()
        },
        subagents,
        steps_done,
        steps_total,
        steps,
    }
}

pub fn collect(procs: &[ProcessInfo], opts: &DetectOptions, midnight_ts: f64) -> AdapterResult {
    let mut res = AdapterResult::default();
    let agy_dir = &opts.paths.antigravity_dir;
    let summaries = read_summaries(agy_dir, 12);
    let locks = active_locks(agy_dir, 12);

    let agy_proc = procs
        .iter()
        .find(|p| {
            let stem = p.argv0_stem();
            (stem == "antigravity" || stem == "agy" || p.name.eq_ignore_ascii_case("antigravity"))
                && p.argv.get(1).map(|a| !a.starts_with("--")).unwrap_or(true)
        })
        .or_else(|| {
            procs.iter().find(|p| {
                p.name.eq_ignore_ascii_case("antigravity")
                    || p.cmdline.contains("/Antigravity")
                    || p.cmdline.contains("\\Antigravity")
            })
        });

    let uptime_min = agy_proc.map(|p| p.uptime_min).unwrap_or(0);

    // Recent history (strictly from summaries, running reflects verified status)
    for s in &summaries {
        if midnight_ts > 0.0 && s.mtime >= midnight_ts {
            res.sessions_today += 1;
        }
    }
    for s in summaries.iter().take(4) {
        let has_lock = locks.contains(&s.id);
        let age = (opts.now - s.mtime).max(0.0);
        let actually_running = s.running && (has_lock || age <= 180.0);
        res.recent.push(RecentItem {
            id: "antigravity".to_string(),
            agent: "Antigravity".to_string(),
            mascot: "antigravity".to_string(),
            title: if s.title.is_empty() {
                "Antigravity".to_string()
            } else {
                clip_str(&s.title, 64)
            },
            project: s.project.clone(),
            ago: format_ago(age, opts.lang),
            mtime: s.mtime,
            running: actually_running,
            meta: if s.steps > 0 {
                match opts.lang {
                    Lang::En => format!("{} steps", s.steps),
                    Lang::PtBr => format!("{} passos", s.steps),
                }
            } else {
                String::new()
            },
            resume_cmd: String::new(),
            cwd: s.cwd.clone(),
        });
    }

    // Live sessions: collect ALL actively running/waiting conversations
    let mut active_sessions = Vec::new();
    for s in &summaries {
        let has_lock = locks.contains(&s.id);
        let session = analyze_conversation(agy_dir, s, has_lock, opts.now, opts.lang, uptime_min);
        if session.state.is_active() {
            active_sessions.push(session);
        }
    }

    if !active_sessions.is_empty() {
        res.sessions = active_sessions;
    } else if agy_proc.is_some() {
        // App is open, no conversation actively running -> clean Idle state without stale title
        let ready = tr_ready(opts.lang).to_string();
        res.sessions.push(AgentSession {
            agent_id: "antigravity".to_string(),
            agent_name: "Antigravity".to_string(),
            mascot: "antigravity".to_string(),
            priority: 2,
            uptime_min,
            mtime: 0.0,
            key: "antigravity:idle".to_string(),
            state: AgentState::Idle,
            state_label: AgentState::Idle.label(opts.lang).to_string(),
            project: String::new(),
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
