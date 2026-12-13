use std::collections::HashMap;
use std::path::Path;

use serde_json::Value;

use crate::DetectOptions;
use crate::adapters::tr_ready;
use crate::model::{AdapterResult, AgentSession, AgentState, Lang, RecentItem};
use crate::platform::{ProcessInfo, clip_str, file_mtime, format_ago, short_path_name, tail_lines};

struct CursorMeta {
    session_id: String,
    title: String,
    cwd: String,
    mtime: f64,
}

#[derive(Clone)]
struct CursorTranscript {
    session_id: String,
    slug: String,
    mtime: f64,
    state: AgentState,
    task: String,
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
            if !sp.is_dir() {
                continue;
            }
            let sid = sp
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string();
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
                session_id: sid,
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

fn classify_cursor_tool(
    tool_name: &str,
    input: Option<&Value>,
    lang: Lang,
) -> (AgentState, String) {
    let target = input
        .and_then(|v| v.get("path").or_else(|| v.get("file_path")))
        .and_then(|x| x.as_str())
        .map(short_path_name)
        .unwrap_or_default();

    let (st, en_verb, pt_verb) = match tool_name {
        "Write" | "StrReplace" | "Edit" | "EditNotebook" | "Delete" => {
            (AgentState::Edit, "Editing", "Editando")
        }
        "Read" | "Glob" | "Grep" | "LS" | "SemanticSearch" | "WebSearch" | "ReadFile" => {
            (AgentState::Read, "Reading", "Lendo")
        }
        "AskQuestion" | "AskUserQuestion" => (
            AgentState::Wait,
            "Waiting for your answer",
            "Aguardando sua resposta",
        ),
        _ => (AgentState::Run, "Running", "Executando"),
    };

    if st == AgentState::Wait {
        return (
            st,
            match lang {
                Lang::En => en_verb.to_string(),
                Lang::PtBr => pt_verb.to_string(),
            },
        );
    }

    let verb = match lang {
        Lang::En => en_verb,
        Lang::PtBr => pt_verb,
    };
    let label = if !target.is_empty() {
        format!("{verb} {target}")
    } else {
        format!("{verb} ({tool_name})")
    };
    (st, label)
}

fn parse_transcript_tail(path: &Path, now: f64, lang: Lang) -> Option<(f64, AgentState, String)> {
    let (lines, mtime) = tail_lines(path, 32768);
    if lines.is_empty() {
        return None;
    }
    let age = (now - mtime).max(0.0);
    let mut last_event: Option<(AgentState, String)> = None;

    for raw in lines {
        let Ok(v) = serde_json::from_str::<Value>(&raw) else {
            continue;
        };
        let ev_type = v.get("type").and_then(|x| x.as_str()).unwrap_or("");
        if ev_type == "turn_ended" {
            last_event = Some((AgentState::Idle, tr_ready(lang).to_string()));
            continue;
        }
        let role = v.get("role").and_then(|x| x.as_str()).unwrap_or("");
        if role == "user" {
            if age <= 120.0 {
                let msg = match lang {
                    Lang::En => "Generating reply",
                    Lang::PtBr => "Gerando resposta",
                };
                last_event = Some((AgentState::Think, msg.to_string()));
            } else {
                last_event = Some((AgentState::Idle, tr_ready(lang).to_string()));
            }
            continue;
        }
        if role == "assistant" {
            let content = v
                .get("message")
                .and_then(|m| m.get("content"))
                .and_then(|c| c.as_array());
            let mut handled = false;
            if let Some(items) = content {
                for item in items.iter().rev() {
                    let kind = item.get("type").and_then(|x| x.as_str()).unwrap_or("");
                    if kind == "tool_use" {
                        if age <= 120.0 {
                            let name = item.get("name").and_then(|x| x.as_str()).unwrap_or("Tool");
                            last_event = Some(classify_cursor_tool(name, item.get("input"), lang));
                        } else {
                            last_event = Some((AgentState::Idle, tr_ready(lang).to_string()));
                        }
                        handled = true;
                        break;
                    }
                }
                if !handled {
                    if age <= 15.0 {
                        let msg = match lang {
                            Lang::En => "Thinking",
                            Lang::PtBr => "Pensando",
                        };
                        last_event = Some((AgentState::Think, msg.to_string()));
                    } else {
                        last_event = Some((AgentState::Idle, tr_ready(lang).to_string()));
                    }
                }
            }
        }
    }

    last_event.map(|(st, task)| (mtime, st, task))
}

fn scan_cursor_transcripts(
    cursor_dir: &Path,
    now: f64,
    lang: Lang,
) -> HashMap<String, CursorTranscript> {
    let mut map = HashMap::new();
    let projects = cursor_dir.join("projects");
    let Ok(proj_dirs) = std::fs::read_dir(projects) else {
        return map;
    };
    for pdir in proj_dirs.flatten() {
        let pp = pdir.path();
        if !pp.is_dir() {
            continue;
        }
        let slug = pp
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let transcripts_dir = pp.join("agent-transcripts");
        let Ok(sessions) = std::fs::read_dir(transcripts_dir) else {
            continue;
        };
        for sdir in sessions.flatten() {
            let sp = sdir.path();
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
            let jsonl = sp.join(format!("{sid}.jsonl"));
            if !jsonl.is_file() {
                continue;
            }
            if let Some((mtime, state, task)) = parse_transcript_tail(&jsonl, now, lang) {
                map.insert(
                    sid.clone(),
                    CursorTranscript {
                        session_id: sid,
                        slug: slug.clone(),
                        mtime,
                        state,
                        task,
                    },
                );
            }
        }
    }
    map
}

fn slug_from_cwd(cwd: &str) -> String {
    cwd.trim()
        .trim_start_matches(['/', '\\'])
        .replace(['/', '\\', ':'], "-")
}

fn is_cursor_cli_proc(p: &ProcessInfo) -> bool {
    let low_cl = p.cmdline.to_ascii_lowercase();
    if low_cl.contains(" mcp")
        || low_cl.contains("--mcp")
        || low_cl.contains("--version")
        || low_cl.contains("--help")
        || low_cl.contains("worker.")
    {
        return false;
    }
    let stem = p.argv0_stem();
    if stem == "cursor-agent" || p.name.eq_ignore_ascii_case("cursor-agent") {
        return true;
    }
    if low_cl.contains("/cursor-agent/") || low_cl.contains("\\cursor-agent\\") {
        return true;
    }
    if stem == "cursor"
        && p.argv
            .get(1)
            .is_some_and(|arg| arg.eq_ignore_ascii_case("agent"))
    {
        return true;
    }
    if stem == "agent"
        && (p.exe.to_ascii_lowercase().contains("cursor") || low_cl.contains("cursor"))
    {
        return true;
    }
    false
}

fn is_cursor_ide_proc(p: &ProcessInfo) -> bool {
    if is_cursor_cli_proc(p) {
        return false;
    }
    let low_cl = p.cmdline.to_ascii_lowercase();
    if low_cl.contains(" mcp")
        || low_cl.contains("--mcp")
        || low_cl.contains("--version")
        || low_cl.contains("--help")
        || low_cl.contains("crashpad")
    {
        return false;
    }
    let stem = p.argv0_stem();
    stem == "cursor"
        || stem == "cursor.exe"
        || p.name.eq_ignore_ascii_case("cursor")
        || p.cmdline.contains("Cursor.app")
        || p.cmdline.contains("Cursor.exe")
}

fn extract_resume_id(cmdline: &str) -> String {
    for flag in ["--resume=", "--resume "] {
        if let Some(pos) = cmdline.find(flag) {
            let rest = &cmdline[pos + flag.len()..];
            let val = rest.split_whitespace().next().unwrap_or("");
            if !val.is_empty() && !val.starts_with('-') {
                return val.to_string();
            }
        }
    }
    String::new()
}

pub fn collect(procs: &[ProcessInfo], opts: &DetectOptions, midnight_ts: f64) -> AdapterResult {
    let mut res = AdapterResult::default();
    let mut cli_procs: Vec<&ProcessInfo> = Vec::new();
    let mut ide_proc: Option<&ProcessInfo> = None;

    for p in procs {
        if is_cursor_cli_proc(p) {
            cli_procs.push(p);
        } else if ide_proc.is_none() && is_cursor_ide_proc(p) {
            ide_proc = Some(p);
        }
    }

    let chats = scan_cursor_chats(&opts.paths.cursor_dir);
    let transcripts = scan_cursor_transcripts(&opts.paths.cursor_dir, opts.now, opts.lang);

    for c in chats.iter().take(4) {
        if midnight_ts > 0.0 && c.mtime >= midnight_ts {
            res.sessions_today += 1;
        }
        let resume_cmd = if !c.session_id.is_empty() {
            format!("cursor-agent --resume {}", c.session_id)
        } else {
            String::new()
        };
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
            resume_cmd,
            cwd: c.cwd.clone(),
        });
    }

    let mut matched_sids = std::collections::HashSet::new();

    for p in &cli_procs {
        let proj = {
            let s = short_path_name(&p.cwd);
            if s.is_empty() {
                "Cursor".to_string()
            } else {
                s
            }
        };
        let explicit_sid = extract_resume_id(&p.cmdline);
        let p_slug = slug_from_cwd(&p.cwd);

        let transcript = if !explicit_sid.is_empty() {
            transcripts.get(&explicit_sid).cloned()
        } else {
            // Find the newest matching transcript for this workspace if active
            transcripts
                .values()
                .filter(|t| {
                    !matched_sids.contains(&t.session_id)
                        && (t.slug == p_slug
                            || chats
                                .iter()
                                .any(|c| c.session_id == t.session_id && c.cwd == p.cwd))
                })
                .max_by(|a, b| {
                    a.mtime
                        .partial_cmp(&b.mtime)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .cloned()
        };

        let (state, task, resume_cmd, title) = if let Some(ref tr) = transcript {
            matched_sids.insert(tr.session_id.clone());
            let ttl = chats
                .iter()
                .find(|c| c.session_id == tr.session_id)
                .map(|c| clip_str(&c.title, 64))
                .unwrap_or_default();
            (
                tr.state,
                tr.task.clone(),
                format!("cursor-agent --resume {}", tr.session_id),
                ttl,
            )
        } else {
            (
                AgentState::Idle,
                tr_ready(opts.lang).to_string(),
                String::new(),
                String::new(),
            )
        };

        res.sessions.push(AgentSession {
            agent_id: "cursor".to_string(),
            agent_name: "Cursor".to_string(),
            mascot: "cursor".to_string(),
            priority: 4,
            uptime_min: p.uptime_min,
            mtime: 0.0,
            key: format!("cursor:cli:{}", p.pid),
            state,
            state_label: state.label(opts.lang).to_string(),
            project: proj,
            title,
            task: task.clone(),
            focus: task,
            meta: String::new(),
            resume_cmd,
            cwd: p.cwd.clone(),
            subagents: 0,
            steps_done: 0,
            steps_total: 0,
            steps: Vec::new(),
        });
    }

    if let Some(ide) = ide_proc {
        // Also attach active IDE transcript if running recently
        let active_tr = transcripts
            .values()
            .filter(|t| !matched_sids.contains(&t.session_id) && t.state != AgentState::Idle)
            .max_by(|a, b| {
                a.mtime
                    .partial_cmp(&b.mtime)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });

        let (state, task) = if let Some(tr) = active_tr {
            (tr.state, tr.task.clone())
        } else {
            (AgentState::Idle, tr_ready(opts.lang).to_string())
        };

        let proj = {
            let s = short_path_name(&ide.cwd);
            if s.is_empty() {
                "Cursor".to_string()
            } else {
                s
            }
        };

        res.sessions.push(AgentSession {
            agent_id: "cursor".to_string(),
            agent_name: "Cursor".to_string(),
            mascot: "cursor".to_string(),
            priority: 4,
            uptime_min: ide.uptime_min,
            mtime: 0.0,
            key: "cursor:ide".to_string(),
            state,
            state_label: state.label(opts.lang).to_string(),
            project: proj,
            title: String::new(),
            task: task.clone(),
            focus: task,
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
