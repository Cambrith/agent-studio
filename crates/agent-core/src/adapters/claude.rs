use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::DetectOptions;
use crate::adapters::{clean_json_str, normalize_steps, tr_ready};
use crate::model::{AdapterResult, AgentSession, AgentState, Lang, RecentItem, StepItem};
use crate::platform::{
    ProcessInfo, clip_str, file_mtime, format_ago, format_tokens, is_scratch_workspace,
    short_model, short_path_name, tail_lines,
};

#[derive(Debug, Clone)]
struct ClaudeRegEntry {
    session_id: String,
    cwd: String,
    name: String,
    status: String,
    entrypoint: String,
}

fn read_registry(claude_dir: &Path, alive_pids: &HashSet<u32>) -> HashMap<u32, ClaudeRegEntry> {
    let mut map = HashMap::new();
    let sess_dir = claude_dir.join("sessions");
    let Ok(entries) = std::fs::read_dir(sess_dir) else {
        return map;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Some(stem) = p.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let Ok(pid) = stem.parse::<u32>() else {
            continue;
        };
        if !alive_pids.contains(&pid) {
            continue;
        }
        let Ok(raw) = std::fs::read_to_string(&p) else {
            continue;
        };
        let Ok(v) = serde_json::from_str::<Value>(&raw) else {
            continue;
        };
        if let Some(obj) = v.as_object() {
            map.insert(
                pid,
                ClaudeRegEntry {
                    session_id: obj
                        .get("sessionId")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string(),
                    cwd: obj
                        .get("cwd")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string(),
                    name: obj
                        .get("name")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string(),
                    status: obj
                        .get("status")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string(),
                    entrypoint: obj
                        .get("entrypoint")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string(),
                },
            );
        }
    }
    map
}

fn encode_claude_project(path_str: &str) -> String {
    path_str
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

fn find_session_file(
    claude_dir: &Path,
    resume_id: &str,
    project_dir: &str,
    exclude: &HashSet<String>,
) -> Option<PathBuf> {
    let proj_root = claude_dir.join("projects");
    if !proj_root.exists() {
        return None;
    }
    if !resume_id.is_empty() {
        if let Ok(dirs) = std::fs::read_dir(&proj_root) {
            for d in dirs.flatten() {
                let candidate = d.path().join(format!("{resume_id}.jsonl"));
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        return None;
    }
    if !project_dir.is_empty() {
        let enc = encode_claude_project(project_dir);
        let cand_dir = proj_root.join(enc);
        if cand_dir.is_dir() {
            let mut files: Vec<(f64, PathBuf)> = Vec::new();
            if let Ok(rd) = std::fs::read_dir(&cand_dir) {
                for f in rd.flatten() {
                    let p = f.path();
                    if p.extension().and_then(|e| e.to_str()) == Some("jsonl") {
                        let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
                        if !exclude.contains(stem) {
                            files.push((file_mtime(&p), p));
                        }
                    }
                }
            }
            files.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
            if let Some((_, p)) = files.into_iter().next() {
                return Some(p);
            }
        }
    }
    None
}

fn map_claude_tool(name: &str, lang: Lang) -> (AgentState, String) {
    match name {
        "Edit" | "MultiEdit" | "NotebookEdit" => (
            AgentState::Edit,
            match lang {
                Lang::En => "Editing",
                Lang::PtBr => "Editando",
            }
            .to_string(),
        ),
        "Write" => (
            AgentState::Edit,
            match lang {
                Lang::En => "Creating",
                Lang::PtBr => "Criando",
            }
            .to_string(),
        ),
        "Read" => (
            AgentState::Read,
            match lang {
                Lang::En => "Reading",
                Lang::PtBr => "Lendo",
            }
            .to_string(),
        ),
        "Grep" => (
            AgentState::Read,
            match lang {
                Lang::En => "Searching code",
                Lang::PtBr => "Buscando no código",
            }
            .to_string(),
        ),
        "Glob" => (
            AgentState::Read,
            match lang {
                Lang::En => "Exploring files",
                Lang::PtBr => "Explorando arquivos",
            }
            .to_string(),
        ),
        "Bash" => (
            AgentState::Run,
            match lang {
                Lang::En => "Running command",
                Lang::PtBr => "Executando comando",
            }
            .to_string(),
        ),
        "Agent" | "Task" => (
            AgentState::Think,
            match lang {
                Lang::En => "Coordinating subagent",
                Lang::PtBr => "Coordenando subagente",
            }
            .to_string(),
        ),
        "TodoWrite" => (
            AgentState::Think,
            match lang {
                Lang::En => "Updating tasks",
                Lang::PtBr => "Atualizando tarefas",
            }
            .to_string(),
        ),
        "AskUserQuestion" => (
            AgentState::Wait,
            match lang {
                Lang::En => "Waiting for choice",
                Lang::PtBr => "Aguardando escolha",
            }
            .to_string(),
        ),
        "WebSearch" => (
            AgentState::Read,
            match lang {
                Lang::En => "Searching web",
                Lang::PtBr => "Pesquisando na web",
            }
            .to_string(),
        ),
        "WebFetch" => (
            AgentState::Read,
            match lang {
                Lang::En => "Reading web page",
                Lang::PtBr => "Lendo página web",
            }
            .to_string(),
        ),
        _ if name.starts_with("mcp__") => {
            let short = name.split("__").last().unwrap_or(name).replace('_', " ");
            let prefix = match lang {
                Lang::En => format!("Using {short}"),
                Lang::PtBr => format!("Usando {short}"),
            };
            (AgentState::Run, clip_str(&prefix, 34))
        }
        _ => {
            let prefix = if name.is_empty() {
                match lang {
                    Lang::En => "Working".to_string(),
                    Lang::PtBr => "Trabalhando".to_string(),
                }
            } else {
                match lang {
                    Lang::En => format!("Using {name}"),
                    Lang::PtBr => format!("Usando {name}"),
                }
            };
            (AgentState::Run, clip_str(&prefix, 34))
        }
    }
}

struct ParsedClaudeJsonl {
    state: AgentState,
    task: String,
    focus: String,
    subagents: usize,
    project: String,
    title: String,
    meta: String,
    session_id: String,
    cwd: String,
    mtime: f64,
    steps_done: usize,
    steps_total: usize,
    steps: Vec<StepItem>,
}

fn analyze_claude_jsonl(
    path: &Path,
    now: f64,
    lang: Lang,
    has_live_child: bool,
) -> ParsedClaudeJsonl {
    let (lines, mtime) = tail_lines(path, 49_152);
    let age = (now - mtime).max(0.0);

    let mut state = AgentState::Idle;
    let mut task = tr_ready(lang).to_string();
    let mut project = String::new();
    let mut title = String::new();
    let mut model = String::new();
    let mut ctx_tokens: u64 = 0;
    let mut cwd_full = String::new();
    let mut steps: Vec<StepItem> = Vec::new();
    let mut steps_done = 0usize;
    let mut steps_total = 0usize;
    let mut current_step = String::new();

    let mut active_subagents: HashSet<String> = HashSet::new();
    let mut last_kind = "";
    let mut last_stop_reason: Option<String> = None;

    for line in &lines {
        let Ok(d) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if let Some(cwd) = d.get("cwd").and_then(|v| v.as_str())
            && !cwd.is_empty()
        {
            cwd_full = cwd.to_string();
            project = short_path_name(cwd);
        }
        let dtype = d.get("type").and_then(|v| v.as_str()).unwrap_or("");
        if dtype == "custom-title" {
            if let Some(ct) = d.get("customTitle").and_then(|v| v.as_str()) {
                title = ct.trim().to_string();
            }
        } else if title.is_empty() && dtype == "last-prompt" {
            if let Some(lp) = d.get("lastPrompt").and_then(|v| v.as_str()) {
                title = lp.trim().lines().next().unwrap_or("").to_string();
            }
        } else if dtype == "api-request" {
            last_kind = "thinking";
            last_stop_reason = None;
            state = AgentState::Think;
            task = match lang {
                Lang::En => "Generating response",
                Lang::PtBr => "Gerando resposta",
            }
            .to_string();
        }

        let Some(msg) = d.get("message").and_then(|v| v.as_object()) else {
            continue;
        };
        if let Some(m) = msg.get("model").and_then(|v| v.as_str())
            && !m.is_empty()
        {
            model = short_model(m);
        }
        if let Some(usage) = msg.get("usage").and_then(|v| v.as_object()) {
            let tot = usage
                .get("input_tokens")
                .and_then(|v| v.as_u64())
                .unwrap_or(0)
                + usage
                    .get("cache_read_input_tokens")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0)
                + usage
                    .get("cache_creation_input_tokens")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
            if tot > 0 {
                ctx_tokens = tot;
            }
        }

        let role = msg.get("role").and_then(|v| v.as_str()).unwrap_or("");
        if role == "assistant" {
            last_stop_reason = msg
                .get("stop_reason")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
        }

        let Some(content) = msg.get("content") else {
            continue;
        };
        if let Some(s) = content.as_str() {
            if role == "user" {
                let cleaned = s.trim();
                if cleaned.contains("[Request interrupted by user]") {
                    last_kind = "interrupted";
                    last_stop_reason = Some("end_turn".to_string());
                    state = AgentState::Idle;
                    task = tr_ready(lang).to_string();
                } else if !cleaned.is_empty() && !cleaned.starts_with('<') {
                    if title.is_empty() {
                        title = cleaned.lines().next().unwrap_or("").to_string();
                    }
                    last_kind = "user_prompt";
                    last_stop_reason = None;
                    state = AgentState::Think;
                    task = match lang {
                        Lang::En => "Reading prompt",
                        Lang::PtBr => "Analisando pedido",
                    }
                    .to_string();
                }
            }
            continue;
        }

        let Some(items) = content.as_array() else {
            continue;
        };
        let mut has_tool_result = false;
        let mut user_text = String::new();
        let mut interrupted = false;

        for item in items {
            let Some(obj) = item.as_object() else {
                continue;
            };
            let itype = obj.get("type").and_then(|v| v.as_str()).unwrap_or("");
            match itype {
                "tool_use" => {
                    let tname = obj.get("name").and_then(|v| v.as_str()).unwrap_or("");
                    let tid = obj.get("id").and_then(|v| v.as_str()).unwrap_or("");
                    if matches!(tname, "Agent" | "Task") && !tid.is_empty() {
                        active_subagents.insert(tid.to_string());
                    }
                    let inp = obj.get("input").and_then(|v| v.as_object());
                    if tname == "TodoWrite"
                        && let Some(todos) = inp.and_then(|m| m.get("todos"))
                    {
                        let (st, sd, stot, cur) = normalize_steps(Some(todos), "content");
                        steps = st;
                        steps_done = sd;
                        steps_total = stot;
                        current_step = cur;
                    }
                    let (mapped_state, prefix) = map_claude_tool(tname, lang);
                    let target = inp
                        .and_then(|m| {
                            m.get("file_path")
                                .or_else(|| m.get("path"))
                                .or_else(|| m.get("description"))
                        })
                        .map(|v| clean_json_str(Some(v)))
                        .unwrap_or_default();
                    task = if matches!(mapped_state, AgentState::Edit | AgentState::Read)
                        && !target.is_empty()
                    {
                        format!("{prefix} {}", short_path_name(&target))
                    } else if tname == "TodoWrite" && !current_step.is_empty() {
                        current_step.clone()
                    } else {
                        prefix
                    };
                    state = mapped_state;
                    last_kind = "tool_use";
                }
                "tool_result" => {
                    has_tool_result = true;
                    if let Some(tid) = obj.get("tool_use_id").and_then(|v| v.as_str()) {
                        active_subagents.remove(tid);
                    }
                    last_kind = "tool_result";
                    last_stop_reason = None;
                }
                "thinking" if role == "assistant" => {
                    state = AgentState::Think;
                    task = match lang {
                        Lang::En => "Reasoning",
                        Lang::PtBr => "Raciocinando",
                    }
                    .to_string();
                    last_kind = "thinking";
                }
                "text" => {
                    if role == "assistant" {
                        last_kind = "text";
                    } else if role == "user"
                        && let Some(txt) = obj.get("text").and_then(|v| v.as_str())
                    {
                        let t = txt.trim();
                        if t.contains("[Request interrupted by user]") {
                            interrupted = true;
                        } else if !t.is_empty() && !t.starts_with('<') {
                            user_text = t.to_string();
                        }
                    }
                }
                _ => {}
            }
        }

        if interrupted {
            last_kind = "interrupted";
            last_stop_reason = Some("end_turn".to_string());
            state = AgentState::Idle;
            task = tr_ready(lang).to_string();
        } else if role == "user" && !user_text.is_empty() && !has_tool_result {
            if title.is_empty() {
                title = user_text.lines().next().unwrap_or("").to_string();
            }
            last_kind = "user_prompt";
            last_stop_reason = None;
            state = AgentState::Think;
            task = match lang {
                Lang::En => "Reading prompt",
                Lang::PtBr => "Analisando pedido",
            }
            .to_string();
        }
    }

    let subagents = active_subagents.len();

    if state == AgentState::Wait {
        if age > 300.0 {
            state = AgentState::Idle;
            task = tr_ready(lang).to_string();
        }
    } else if matches!(
        last_stop_reason.as_deref(),
        Some("end_turn" | "stop_sequence")
    ) {
        state = AgentState::Idle;
        task = tr_ready(lang).to_string();
    } else if last_kind == "tool_use" {
        if !has_live_child && age > 45.0 {
            state = AgentState::Idle;
            task = tr_ready(lang).to_string();
        }
    } else if last_kind == "tool_result" {
        if age <= 25.0 {
            state = AgentState::Think;
            task = match lang {
                Lang::En => "Analyzing output",
                Lang::PtBr => "Analisando resultado",
            }
            .to_string();
        } else {
            state = AgentState::Idle;
            task = tr_ready(lang).to_string();
        }
    } else if matches!(last_kind, "user_prompt" | "thinking") {
        if age > 60.0 {
            state = AgentState::Idle;
            task = tr_ready(lang).to_string();
        }
    } else if last_kind == "text" && age > 12.0 {
        state = AgentState::Idle;
        task = tr_ready(lang).to_string();
    }

    if is_scratch_workspace(&cwd_full)
        || path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .map(is_scratch_workspace)
            .unwrap_or(false)
    {
        project = "Desktop".to_string();
        cwd_full.clear();
    } else if project.is_empty() {
        project = "Claude".to_string();
    }

    let mut meta_parts = Vec::new();
    if !model.is_empty() {
        meta_parts.push(model);
    }
    let tok = format_tokens(ctx_tokens);
    if !tok.is_empty() {
        meta_parts.push(tok);
    }

    let focus = if state == AgentState::Idle {
        tr_ready(lang).to_string()
    } else if !current_step.is_empty() {
        current_step
    } else {
        task.clone()
    };

    ParsedClaudeJsonl {
        state,
        task,
        focus: clip_str(&focus, 64),
        subagents: if state.is_active() { subagents } else { 0 },
        project,
        title: clip_str(&title, 64),
        meta: meta_parts.join(" · "),
        session_id: path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string(),
        cwd: cwd_full,
        mtime,
        steps_done,
        steps_total,
        steps,
    }
}

fn has_active_cli_child(pid: u32, children_by_ppid: &HashMap<u32, Vec<&ProcessInfo>>) -> bool {
    let ignored = [
        "mcp",
        "hevy-mcp-bridge",
        "computer-use-linux",
        "resource_tracker",
        "chrome_crashpad",
        "disclaimer",
    ];
    let mut visited = HashSet::from([pid]);
    let mut queue: Vec<&ProcessInfo> = children_by_ppid.get(&pid).cloned().unwrap_or_default();
    while let Some(ch) = queue.pop() {
        let cl = ch.cmdline.to_ascii_lowercase();
        let nm = ch.name.to_ascii_lowercase();
        if !ignored.iter().any(|ig| cl.contains(ig) || nm.contains(ig)) {
            return true;
        }
        if visited.insert(ch.pid)
            && let Some(more) = children_by_ppid.get(&ch.pid)
        {
            queue.extend(more.iter().copied());
        }
    }
    false
}

fn is_minerva_proxy_child(p: &ProcessInfo, by_pid: &HashMap<u32, &ProcessInfo>) -> bool {
    let mut cur_ppid = p.ppid;
    let mut seen = HashSet::new();
    for _ in 0..12 {
        let Some(&parent) = by_pid.get(&cur_ppid) else {
            break;
        };
        if !seen.insert(parent.pid) {
            break;
        }
        let cl = parent.cmdline.as_str();
        let stem = parent.argv0_stem();
        if cl.contains("-m minerva_dev")
            || cl.contains("-m minerva_voice")
            || cl.contains("jarvis serve")
            || cl.contains("open_webui.main:app")
            || stem.starts_with("fcc-")
            || parent
                .argv
                .iter()
                .skip(1)
                .any(|a| a.ends_with("auren_app.py"))
        {
            return true;
        }
        cur_ppid = parent.ppid;
    }
    false
}

fn extract_flag_val(cmdline: &str, flag: &str) -> String {
    let needle_eq = format!("{flag}=");
    if let Some(pos) = cmdline.find(&needle_eq) {
        let rest = &cmdline[pos + needle_eq.len()..];
        return rest.split_whitespace().next().unwrap_or("").to_string();
    }
    let needle_sp = format!("{flag} ");
    if let Some(pos) = cmdline.find(&needle_sp) {
        let rest = &cmdline[pos + needle_sp.len()..];
        return rest.split_whitespace().next().unwrap_or("").to_string();
    }
    String::new()
}

pub fn collect(procs: &[ProcessInfo], opts: &DetectOptions, midnight_ts: f64) -> AdapterResult {
    let mut res = AdapterResult::default();
    let claude_dir = &opts.paths.claude_dir;

    let mut by_pid: HashMap<u32, &ProcessInfo> = HashMap::new();
    let mut children_by_ppid: HashMap<u32, Vec<&ProcessInfo>> = HashMap::new();
    let mut alive_pids: HashSet<u32> = HashSet::new();

    for p in procs {
        alive_pids.insert(p.pid);
        by_pid.insert(p.pid, p);
        children_by_ppid.entry(p.ppid).or_default().push(p);
    }

    let mut claude_clis: Vec<&ProcessInfo> = Vec::new();
    let mut claude_desktop_proc: Option<&ProcessInfo> = None;
    for p in procs {
        let stem = p.argv0_stem();
        if (stem == "claude" || p.name.eq_ignore_ascii_case("claude"))
            && !p.cmdline.contains("--handle-uri")
        {
            claude_clis.push(p);
        } else if stem == "claude-desktop"
            || p.name.eq_ignore_ascii_case("claude-desktop")
            || p.cmdline.contains("Claude.app")
            || stem == "claude.exe"
        {
            claude_desktop_proc = Some(p);
        }
    }

    let reg = read_registry(claude_dir, &alive_pids);
    let mut claimed_sids: HashSet<String> = HashSet::new();
    let mut has_desktop_session_via_cli = false;

    // Sort CLIs that have registry entries first
    claude_clis.sort_by_key(|p| if reg.contains_key(&p.pid) { 0 } else { 1 });

    for p in claude_clis {
        if is_minerva_proxy_child(p, &by_pid) {
            continue;
        }
        let r_entry = reg.get(&p.pid);
        if r_entry
            .map(|r| r.entrypoint == "claude-desktop")
            .unwrap_or(false)
        {
            has_desktop_session_via_cli = true;
        }
        let rid = r_entry
            .map(|r| r.session_id.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                let r = extract_flag_val(&p.cmdline, "--resume");
                if !r.is_empty() {
                    r
                } else {
                    extract_flag_val(&p.cmdline, "--session-id")
                }
            });
        let reg_cwd = r_entry.map(|r| r.cwd.as_str()).unwrap_or("");
        let add_dir = extract_flag_val(&p.cmdline, "--add-dir");
        let proj_path = if !add_dir.is_empty() {
            add_dir.as_str()
        } else if !reg_cwd.is_empty() {
            reg_cwd
        } else {
            p.cwd.as_str()
        };

        let search_cwd = if !reg_cwd.is_empty() {
            reg_cwd
        } else {
            p.cwd.as_str()
        };
        let sfile = find_session_file(claude_dir, &rid, search_cwd, &claimed_sids);
        let has_child = has_active_cli_child(p.pid, &children_by_ppid);

        let (
            mut state,
            mut task,
            mut focus,
            subagents,
            mut proj_name,
            mut title,
            meta,
            sid,
            mut cwd_full,
            steps_done,
            steps_total,
            steps,
            s_mtime,
        ) = if let Some(sf) = sfile {
            if let Some(stem) = sf.file_stem().and_then(|s| s.to_str()) {
                claimed_sids.insert(stem.to_string());
            }
            let info = analyze_claude_jsonl(&sf, opts.now, opts.lang, has_child);
            (
                info.state,
                info.task,
                info.focus,
                info.subagents,
                info.project,
                info.title,
                info.meta,
                info.session_id,
                info.cwd,
                info.steps_done,
                info.steps_total,
                info.steps,
                info.mtime,
            )
        } else {
            let st = if has_child {
                AgentState::Think
            } else {
                AgentState::Idle
            };
            let tk = if st.is_active() {
                match opts.lang {
                    Lang::En => "Active session",
                    Lang::PtBr => "Sessão ativa",
                }
                .to_string()
            } else {
                tr_ready(opts.lang).to_string()
            };
            let proj = if is_scratch_workspace(proj_path) {
                "Desktop".to_string()
            } else {
                let s = short_path_name(proj_path);
                if s.is_empty() {
                    "Claude".to_string()
                } else {
                    s
                }
            };
            let cwd_val = if is_scratch_workspace(proj_path) {
                String::new()
            } else {
                proj_path.to_string()
            };
            (
                st,
                tk.clone(),
                tk,
                0,
                proj,
                String::new(),
                String::new(),
                rid,
                cwd_val,
                0,
                0,
                Vec::new(),
                0.0,
            )
        };

        // Official Claude Code session registry status takes precedence
        if let Some(re) = r_entry {
            let rs = re.status.to_ascii_lowercase();
            if rs == "busy" && state == AgentState::Idle {
                state = AgentState::Think;
                task = match opts.lang {
                    Lang::En => "Working",
                    Lang::PtBr => "Trabalhando",
                }
                .to_string();
                focus = task.clone();
            } else if matches!(rs.as_str(), "idle" | "ready") && state != AgentState::Wait {
                state = AgentState::Idle;
                task = tr_ready(opts.lang).to_string();
                focus = task.clone();
            } else if rs.contains("wait")
                || rs.contains("permission")
                || rs.contains("input")
                || rs.contains("approval")
            {
                state = AgentState::Wait;
                task = match opts.lang {
                    Lang::En => "Waiting for your reply",
                    Lang::PtBr => "Aguardando sua resposta",
                }
                .to_string();
                focus = task.clone();
            }
            if !re.name.is_empty() && state.is_active() {
                title = clip_str(&re.name, 64);
            }
        }

        if !add_dir.is_empty() && !is_scratch_workspace(&add_dir) {
            proj_name = short_path_name(&add_dir);
        } else if is_scratch_workspace(proj_path) {
            proj_name = "Desktop".to_string();
            cwd_full.clear();
        }

        if state == AgentState::Idle {
            title.clear();
            focus = tr_ready(opts.lang).to_string();
            task = focus.clone();
        }

        let key = if sid.is_empty() {
            format!("claude:pid{}", p.pid)
        } else {
            format!("claude:{sid}")
        };
        res.sessions.push(AgentSession {
            agent_id: "claude".to_string(),
            agent_name: "Claude".to_string(),
            mascot: "claude".to_string(),
            priority: 1,
            uptime_min: p.uptime_min,
            mtime: s_mtime,
            key,
            state,
            state_label: state.label(opts.lang).to_string(),
            project: proj_name,
            title,
            task,
            focus,
            meta,
            resume_cmd: if sid.is_empty() {
                String::new()
            } else {
                format!("claude --resume {sid}")
            },
            cwd: cwd_full,
            subagents,
            steps_done,
            steps_total,
            steps,
        });
    }

    // Independent Claude Desktop detection (NOT in an `else if` branch!)
    if let Some(desk) = claude_desktop_proc
        && !has_desktop_session_via_cli
    {
        let ready = tr_ready(opts.lang).to_string();
        res.sessions.push(AgentSession {
            agent_id: "claude".to_string(),
            agent_name: "Claude".to_string(),
            mascot: "claude".to_string(),
            priority: 1,
            uptime_min: desk.uptime_min,
            mtime: 0.0,
            key: "claude:desktop".to_string(),
            state: AgentState::Idle,
            state_label: AgentState::Idle.label(opts.lang).to_string(),
            project: "Desktop".to_string(),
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

    // Recent Claude sessions
    let proj_root = claude_dir.join("projects");
    if proj_root.is_dir() {
        let mut proj_dirs: Vec<(f64, PathBuf)> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&proj_root) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    proj_dirs.push((file_mtime(&p), p));
                }
            }
        }
        proj_dirs.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        let mut c_files: Vec<(f64, PathBuf)> = Vec::new();
        for (_, pd) in proj_dirs.into_iter().take(10) {
            if let Ok(rd) = std::fs::read_dir(&pd) {
                for f in rd.flatten() {
                    let p = f.path();
                    if p.extension().and_then(|e| e.to_str()) == Some("jsonl") {
                        let mt = file_mtime(&p);
                        if midnight_ts > 0.0 && mt >= midnight_ts {
                            res.sessions_today += 1;
                        }
                        c_files.push((mt, p));
                    }
                }
            }
        }
        c_files.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        for (mt, p) in c_files.into_iter().take(4) {
            let info = analyze_claude_jsonl(&p, opts.now, opts.lang, false);
            res.recent.push(RecentItem {
                id: "claude".to_string(),
                agent: "Claude".to_string(),
                mascot: "claude".to_string(),
                title: if !info.title.is_empty() {
                    info.title
                } else if !info.project.is_empty() {
                    info.project.clone()
                } else {
                    "Claude".to_string()
                },
                project: info.project,
                ago: format_ago((opts.now - mt).max(0.0), opts.lang),
                mtime: mt,
                running: info.state.is_active(),
                meta: info.meta,
                resume_cmd: format!("claude --resume {}", info.session_id),
                cwd: info.cwd,
            });
        }
    }

    res
}
