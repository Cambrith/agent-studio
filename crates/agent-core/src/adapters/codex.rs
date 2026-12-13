use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use chrono::DateTime;
use rusqlite::{Connection, OpenFlags};
use serde_json::Value;

use crate::DetectOptions;
use crate::adapters::tr_ready;
use crate::model::{AdapterResult, AgentSession, AgentState, Lang, RecentItem};
use crate::platform::{
    ProcessInfo, clip_str, file_mtime, format_ago, is_scratch_workspace, short_path_name,
    tail_lines,
};

const CODEX_IGNORED_SUBCMDS: &[&str] = &[
    "app-server",
    "mcp-server",
    "mcp",
    "login",
    "logout",
    "completion",
    "debug",
    "sandbox",
    "features",
    "apply",
    "a",
    "cloud",
    "help",
    "responses-api-proxy",
    "proto",
    "stdio-to-uds",
    "generate-ts",
    "generate-json-schema",
];

fn codex_subcmd(argv: &[String]) -> &str {
    for a in argv.iter().skip(1) {
        if CODEX_IGNORED_SUBCMDS.contains(&a.as_str())
            || matches!(a.as_str(), "exec" | "e" | "resume" | "fork" | "review")
        {
            return a.as_str();
        }
        if matches!(a.as_str(), "--version" | "-V" | "--help" | "-h") {
            return "help";
        }
    }
    ""
}

#[derive(Debug, Clone)]
struct Rollout {
    id: String,
    mtime: f64,
    age: f64,
    cwd: String,
    origin: String,
    started: f64,
    open: bool,
    state: AgentState,
    task: String,
    title: String,
}

fn collect_rollouts(
    codex_dir: &Path,
    now: f64,
    lang: Lang,
    max_age: f64,
    limit: usize,
) -> Vec<Rollout> {
    let root = codex_dir.join("sessions");
    let mut files: Vec<(f64, PathBuf)> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    // Scan recent YYYY/MM/DD directories
    if let Ok(years) = std::fs::read_dir(&root) {
        let mut y_dirs: Vec<PathBuf> = years
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        y_dirs.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
        for yd in y_dirs.into_iter().take(2) {
            if let Ok(months) = std::fs::read_dir(&yd) {
                let mut m_dirs: Vec<PathBuf> = months
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| p.is_dir())
                    .collect();
                m_dirs.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
                for md in m_dirs.into_iter().take(2) {
                    if let Ok(days) = std::fs::read_dir(&md) {
                        let mut d_dirs: Vec<PathBuf> = days
                            .flatten()
                            .map(|e| e.path())
                            .filter(|p| p.is_dir())
                            .collect();
                        d_dirs.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
                        for dd in d_dirs.into_iter().take(3) {
                            if let Ok(entries) = std::fs::read_dir(&dd) {
                                for e in entries.flatten() {
                                    let p = e.path();
                                    if p.extension().and_then(|s| s.to_str()) == Some("jsonl") {
                                        let mt = file_mtime(&p);
                                        if now - mt <= max_age {
                                            seen.insert(p.to_string_lossy().into_owned());
                                            files.push((mt, p));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Also inspect SQLite threads table for resumed old rollouts
    let db = codex_dir.join("state_5.sqlite");
    if db.exists() {
        let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        if let Ok(conn) = Connection::open_with_flags(&db, flags) {
            let cutoff = (now - max_age) as i64;
            if let Ok(mut stmt) = conn.prepare(
                "SELECT rollout_path FROM threads WHERE updated_at >= ?1 ORDER BY updated_at DESC LIMIT ?2",
            )
                && let Ok(rows) = stmt.query_map([cutoff, limit as i64], |r| r.get::<_, String>(0)) {
                    for rp in rows.flatten() {
                        if rp.is_empty() || seen.contains(&rp) {
                            continue;
                        }
                        let p = PathBuf::from(&rp);
                        let mt = file_mtime(&p);
                        if mt > 0.0 && now - mt <= max_age {
                            seen.insert(rp);
                            files.push((mt, p));
                        }
                    }
                }
        }
    }

    files.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    let mut out = Vec::new();
    for (mtime, path) in files.into_iter().take(limit) {
        let mut meta_cwd = String::new();
        let mut meta_origin = String::new();
        let mut meta_id = String::new();
        let mut meta_ts = String::new();

        if let Ok(f) = File::open(&path) {
            let mut reader = BufReader::new(f);
            let mut first = String::new();
            if reader.read_line(&mut first).is_ok()
                && let Ok(v) = serde_json::from_str::<Value>(&first)
                && v.get("type").and_then(|t| t.as_str()) == Some("session_meta")
                && let Some(pl) = v.get("payload").and_then(|p| p.as_object())
            {
                meta_cwd = pl
                    .get("cwd")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string();
                meta_origin = pl
                    .get("originator")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string();
                meta_id = pl
                    .get("id")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string();
                meta_ts = pl
                    .get("timestamp")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string();
            }
        }

        let mut lines = Vec::new();
        for span in [65_536usize, 524_288, 4_194_304] {
            let (cand, _) = tail_lines(&path, span);
            lines = cand;
            if lines.iter().any(|ln| {
                ln.contains("\"task_started\"")
                    || ln.contains("\"task_complete\"")
                    || ln.contains("\"turn_aborted\"")
            }) {
                break;
            }
        }

        let mut open_turn = false;
        let mut state = AgentState::Think;
        let mut task = match lang {
            Lang::En => "Reasoning",
            Lang::PtBr => "Raciocinando",
        }
        .to_string();
        let mut title = String::new();

        for line in &lines {
            let Ok(d) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let t = d.get("type").and_then(|v| v.as_str()).unwrap_or("");
            let pl = d.get("payload").and_then(|v| v.as_object());
            let pt = pl
                .and_then(|m| m.get("type"))
                .and_then(|v| v.as_str())
                .unwrap_or("");

            if t == "event_msg" {
                match pt {
                    "task_started" => {
                        open_turn = true;
                        state = AgentState::Think;
                        task = match lang {
                            Lang::En => "Reading prompt",
                            Lang::PtBr => "Analisando pedido",
                        }
                        .to_string();
                    }
                    "task_complete" | "turn_aborted" => {
                        open_turn = false;
                    }
                    "exec_approval_request"
                    | "apply_patch_approval_request"
                    | "request_user_input" => {
                        state = AgentState::Wait;
                        task = match lang {
                            Lang::En => "Waiting for approval",
                            Lang::PtBr => "Aguardando aprovação",
                        }
                        .to_string();
                    }
                    "user_message" => {
                        if let Some(msg) =
                            pl.and_then(|m| m.get("message")).and_then(|v| v.as_str())
                        {
                            let cleaned = msg.trim();
                            if !cleaned.is_empty() && !cleaned.starts_with('<') {
                                title = cleaned.lines().next().unwrap_or("").to_string();
                            }
                        }
                    }
                    _ => {}
                }
            } else if t == "response_item" {
                match pt {
                    "function_call" | "custom_tool_call" | "local_shell_call" => {
                        let name = pl
                            .and_then(|m| m.get("name"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("");
                        if name.contains("apply_patch")
                            || name.contains("edit")
                            || name.contains("write")
                        {
                            state = AgentState::Edit;
                            task = match lang {
                                Lang::En => "Editing files",
                                Lang::PtBr => "Editando arquivos",
                            }
                            .to_string();
                        } else if name.contains("exec")
                            || name.contains("shell")
                            || name.contains("bash")
                            || pt == "local_shell_call"
                        {
                            state = AgentState::Run;
                            task = match lang {
                                Lang::En => "Running command",
                                Lang::PtBr => "Executando comando",
                            }
                            .to_string();
                        } else {
                            state = AgentState::Read;
                            task = if name.is_empty() {
                                match lang {
                                    Lang::En => "Analyzing project",
                                    Lang::PtBr => "Analisando projeto",
                                }
                                .to_string()
                            } else {
                                let raw = match lang {
                                    Lang::En => format!("Using {name}"),
                                    Lang::PtBr => format!("Usando {name}"),
                                };
                                clip_str(&raw, 34)
                            };
                        }
                    }
                    "reasoning" => {
                        state = AgentState::Think;
                        task = match lang {
                            Lang::En => "Reasoning",
                            Lang::PtBr => "Raciocinando",
                        }
                        .to_string();
                    }
                    "message"
                        if pl.and_then(|m| m.get("role")).and_then(|v| v.as_str())
                            == Some("assistant") =>
                    {
                        state = AgentState::Think;
                        task = match lang {
                            Lang::En => "Writing response",
                            Lang::PtBr => "Respondendo",
                        }
                        .to_string();
                    }
                    _ => {}
                }
            }
        }

        let started = DateTime::parse_from_rfc3339(&meta_ts)
            .map(|dt| dt.timestamp() as f64)
            .unwrap_or(0.0);
        let id = if meta_id.is_empty() {
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string()
        } else {
            meta_id
        };

        out.push(Rollout {
            id,
            mtime,
            age: (now - mtime).max(0.0),
            cwd: meta_cwd,
            origin: meta_origin,
            started,
            open: open_turn,
            state,
            task,
            title,
        });
    }
    out
}

fn read_titles(codex_dir: &Path, ids: &[String]) -> HashMap<String, String> {
    let mut out = HashMap::new();
    if ids.is_empty() {
        return out;
    }
    let db = codex_dir.join("state_5.sqlite");
    if !db.exists() {
        return out;
    }
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let Ok(conn) = Connection::open_with_flags(&db, flags) else {
        return out;
    };
    let placeholders: Vec<String> = (1..=ids.len()).map(|i| format!("?{i}")).collect();
    let sql = format!(
        "SELECT id, COALESCE(NULLIF(name,''), NULLIF(title,''), first_user_message) \
         FROM threads WHERE id IN ({})",
        placeholders.join(",")
    );
    if let Ok(mut stmt) = conn.prepare(&sql) {
        let params: Vec<&dyn rusqlite::ToSql> =
            ids.iter().map(|s| s as &dyn rusqlite::ToSql).collect();
        if let Ok(rows) = stmt.query_map(params.as_slice(), |row| {
            let id: String = row.get::<_, Option<String>>(0)?.unwrap_or_default();
            let ttl: String = row.get::<_, Option<String>>(1)?.unwrap_or_default();
            Ok((id, ttl))
        }) {
            for (id, ttl) in rows.flatten() {
                let first = ttl.trim().lines().next().unwrap_or("").to_string();
                if !first.is_empty() {
                    out.insert(id, first);
                }
            }
        }
    }
    out
}

pub fn collect(procs: &[ProcessInfo], opts: &DetectOptions, midnight_ts: f64) -> AdapterResult {
    let mut res = AdapterResult::default();
    let codex_dir = &opts.paths.codex_dir;

    let mut codex_procs: Vec<&ProcessInfo> = Vec::new();
    let mut codex_host_alive = false;
    let mut chatgpt_proc: Option<&ProcessInfo> = None;

    for p in procs {
        let stem = p.argv0_stem();
        if stem == "codex" || p.name.eq_ignore_ascii_case("codex") {
            let sub = codex_subcmd(&p.argv);
            if CODEX_IGNORED_SUBCMDS.contains(&sub) {
                if sub == "app-server" {
                    codex_host_alive = true;
                }
                continue;
            }
            codex_procs.push(p);
        } else if stem == "chatgpt"
            || p.cmdline.contains("/opt/chatgpt/ChatGPT")
            || p.cmdline.contains("ChatGPT.app")
        {
            chatgpt_proc = Some(p);
        }
    }

    if codex_procs.is_empty() && !codex_host_alive && chatgpt_proc.is_none() {
        return res;
    }

    let rollouts = collect_rollouts(codex_dir, opts.now, opts.lang, 6.0 * 3600.0, 24);
    let ids: Vec<String> = rollouts.iter().take(12).map(|r| r.id.clone()).collect();
    let titles = read_titles(codex_dir, &ids);
    let mut used = HashSet::new();

    let resolve_title = |r: &Rollout| -> String {
        titles
            .get(&r.id)
            .cloned()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| r.title.clone())
    };

    let rollout_state = |r: &Rollout| -> (AgentState, String) {
        if r.open && r.age <= 900.0 {
            (r.state, r.task.clone())
        } else {
            (AgentState::Idle, tr_ready(opts.lang).to_string())
        }
    };

    codex_procs.sort_by_key(|a| std::cmp::Reverse(a.start_time));
    for p in codex_procs {
        let matched = rollouts.iter().find(|r| {
            !used.contains(&r.id)
                && r.cwd == p.cwd
                && (p.start_time == 0
                    || r.started == 0.0
                    || r.started >= (p.start_time as f64) - 120.0)
        });
        let proj = {
            let s = short_path_name(&p.cwd);
            if s.is_empty() { "Codex".to_string() } else { s }
        };
        if let Some(m) = matched {
            used.insert(m.id.clone());
            let (st, task) = rollout_state(m);
            let ttl = if st.is_active() {
                clip_str(&resolve_title(m), 64)
            } else {
                String::new()
            };
            res.sessions.push(AgentSession {
                agent_id: "codex".to_string(),
                agent_name: "Codex".to_string(),
                mascot: "codex".to_string(),
                priority: 6,
                uptime_min: p.uptime_min,
                mtime: m.mtime,
                key: format!("codex:{}", m.id),
                state: st,
                state_label: st.label(opts.lang).to_string(),
                project: proj,
                title: ttl,
                task: task.clone(),
                focus: task,
                meta: String::new(),
                resume_cmd: format!("codex resume {}", m.id),
                cwd: p.cwd.clone(),
                subagents: 0,
                steps_done: 0,
                steps_total: 0,
                steps: Vec::new(),
            });
        } else {
            let ready = tr_ready(opts.lang).to_string();
            res.sessions.push(AgentSession {
                agent_id: "codex".to_string(),
                agent_name: "Codex".to_string(),
                mascot: "codex".to_string(),
                priority: 6,
                uptime_min: p.uptime_min,
                mtime: 0.0,
                key: format!("codex:pid{}", p.pid),
                state: AgentState::Idle,
                state_label: AgentState::Idle.label(opts.lang).to_string(),
                project: proj,
                title: String::new(),
                task: ready.clone(),
                focus: ready,
                meta: String::new(),
                resume_cmd: String::new(),
                cwd: p.cwd.clone(),
                subagents: 0,
                steps_done: 0,
                steps_total: 0,
                steps: Vec::new(),
            });
        }
    }

    if codex_host_alive || chatgpt_proc.is_some() {
        for r in &rollouts {
            if used.contains(&r.id) || r.origin == "codex_exec" {
                continue;
            }
            let (st, task) = rollout_state(r);
            if st == AgentState::Idle && !(chatgpt_proc.is_some() && r.age <= 300.0) {
                continue;
            }
            used.insert(r.id.clone());
            let proj = if is_scratch_workspace(&r.cwd) {
                "Desktop".to_string()
            } else {
                let s = short_path_name(&r.cwd);
                if s.is_empty() { "Codex".to_string() } else { s }
            };
            let ttl = if st.is_active() {
                clip_str(&resolve_title(r), 64)
            } else {
                String::new()
            };
            res.sessions.push(AgentSession {
                agent_id: "codex".to_string(),
                agent_name: "Codex".to_string(),
                mascot: "codex".to_string(),
                priority: 6,
                uptime_min: chatgpt_proc.map(|p| p.uptime_min).unwrap_or(0),
                mtime: r.mtime,
                key: format!("codex:{}", r.id),
                state: st,
                state_label: st.label(opts.lang).to_string(),
                project: proj,
                title: ttl,
                task: task.clone(),
                focus: task,
                meta: String::new(),
                resume_cmd: String::new(),
                cwd: r.cwd.clone(),
                subagents: 0,
                steps_done: 0,
                steps_total: 0,
                steps: Vec::new(),
            });
        }
    }

    for r in rollouts.iter().take(4) {
        if midnight_ts > 0.0 && r.mtime >= midnight_ts {
            res.sessions_today += 1;
        }
        let ttl = resolve_title(r);
        res.recent.push(RecentItem {
            id: "codex".to_string(),
            agent: "Codex".to_string(),
            mascot: "codex".to_string(),
            title: if ttl.is_empty() {
                "Codex".to_string()
            } else {
                clip_str(&ttl, 64)
            },
            project: short_path_name(&r.cwd),
            ago: format_ago(r.age, opts.lang),
            mtime: r.mtime,
            running: r.open && r.age <= 900.0,
            meta: String::new(),
            resume_cmd: format!("codex resume {}", r.id),
            cwd: r.cwd.clone(),
        });
    }

    res
}
