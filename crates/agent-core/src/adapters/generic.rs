use std::path::Path;

use serde_json::Value;

use crate::DetectOptions;
use crate::adapters::tr_ready;
use crate::model::{AdapterResult, AgentSession, AgentState, Lang, RecentItem};
use crate::platform::{ProcessInfo, clip_str, file_mtime, format_ago, short_path_name, tail_lines};

struct GenericCliSpec {
    names: &'static [&'static str],
    needle: &'static str,
    id: &'static str,
    label: &'static str,
    mascot: &'static str,
}

const GENERIC_SPECS: &[GenericCliSpec] = &[
    GenericCliSpec {
        names: &["opencode"],
        needle: "/opencode",
        id: "opencode",
        label: "OpenCode",
        mascot: "opencode",
    },
    GenericCliSpec {
        names: &["aider"],
        needle: "/aider",
        id: "aider",
        label: "Aider",
        mascot: "aider",
    },
    GenericCliSpec {
        names: &["goose"],
        needle: "",
        id: "goose",
        label: "Goose",
        mascot: "goose",
    },
    GenericCliSpec {
        names: &["hermes"],
        needle: "",
        id: "hermes",
        label: "Hermes",
        mascot: "hermes",
    },
    GenericCliSpec {
        names: &["qwen"],
        needle: "@qwen-code/",
        id: "qwen",
        label: "Qwen Code",
        mascot: "qwen",
    },
    GenericCliSpec {
        names: &["kiro-cli", "kiro"],
        needle: "",
        id: "kiro",
        label: "Kiro",
        mascot: "kiro",
    },
    GenericCliSpec {
        names: &["grok"],
        needle: "@vibe-kit/grok",
        id: "grok",
        label: "Grok CLI",
        mascot: "grok",
    },
    GenericCliSpec {
        names: &["cline"],
        needle: "/cline/",
        id: "cline",
        label: "Cline",
        mascot: "cline",
    },
    GenericCliSpec {
        names: &["amp"],
        needle: "@sourcegraph/amp",
        id: "amp",
        label: "Amp",
        mascot: "amp",
    },
    GenericCliSpec {
        names: &["windsurf"],
        needle: "",
        id: "windsurf",
        label: "Windsurf",
        mascot: "windsurf",
    },
    GenericCliSpec {
        names: &["mistral-vibe", "vibe"],
        needle: "mistral_vibe",
        id: "mistral",
        label: "Mistral Vibe",
        mascot: "mistral",
    },
    GenericCliSpec {
        names: &["pplx", "perplexity"],
        needle: "",
        id: "perplexity",
        label: "Perplexity",
        mascot: "perplexity",
    },
    GenericCliSpec {
        names: &["pi"],
        needle: "@mariozechner/pi",
        id: "pi",
        label: "Pi",
        mascot: "pi",
    },
];

fn collect_nod(procs: &[ProcessInfo], opts: &DetectOptions, midnight_ts: f64) -> AdapterResult {
    let mut res = AdapterResult::default();
    let profiles = opts.paths.nod_dir.join("config/nod/profiles");
    let mut sess_files = Vec::new();
    if let Ok(profs) = std::fs::read_dir(&profiles) {
        for prof in profs.flatten() {
            let sroot = prof.path().join("sessions");
            if let Ok(sdirs) = std::fs::read_dir(sroot) {
                for sdir in sdirs.flatten() {
                    if let Ok(files) = std::fs::read_dir(sdir.path()) {
                        for jf in files.flatten() {
                            let p = jf.path();
                            if p.extension().and_then(|e| e.to_str()) == Some("jsonl") {
                                sess_files.push((file_mtime(&p), p));
                            }
                        }
                    }
                }
            }
        }
    }
    sess_files.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    for (mt, _) in &sess_files {
        if midnight_ts > 0.0 && *mt >= midnight_ts {
            res.sessions_today += 1;
        }
    }

    let parse_nod = |path: &Path, mt: f64| -> (AgentState, String, String, f64) {
        let (lines, _) = tail_lines(path, 32_768);
        let age = (opts.now - mt).max(0.0);
        let mut last_event = "";
        let mut last_tool = String::new();
        let mut title = String::new();

        for line in &lines {
            let Ok(d) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let t = d.get("type").and_then(|v| v.as_str()).unwrap_or("");
            let ct = d.get("customType").and_then(|v| v.as_str()).unwrap_or("");
            if t == "custom" && ct == "nod-request" {
                last_event = "request";
            } else if t == "message"
                && let Some(msg) = d.get("message").and_then(|v| v.as_object())
            {
                let role = msg.get("role").and_then(|v| v.as_str()).unwrap_or("");
                match role {
                    "user" => {
                        last_event = "user";
                        if let Some(s) = msg.get("content").and_then(|v| v.as_str()) {
                            title = clip_str(s.lines().next().unwrap_or(""), 56);
                        }
                    }
                    "toolResult" => last_event = "tool_result",
                    "assistant" => {
                        let stop = msg
                            .get("stopReason")
                            .or_else(|| msg.get("stop_reason"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("");
                        if stop == "toolUse" {
                            last_event = "tool_use";
                            if let Some(arr) = msg.get("content").and_then(|v| v.as_array()) {
                                for item in arr {
                                    if item.get("type").and_then(|v| v.as_str()) == Some("toolCall")
                                    {
                                        last_tool = item
                                            .get("name")
                                            .or_else(|| item.get("toolName"))
                                            .and_then(|v| v.as_str())
                                            .unwrap_or("")
                                            .to_string();
                                    }
                                }
                            }
                        } else if matches!(stop, "stop" | "end_turn" | "error" | "aborted") {
                            last_event = "done";
                        }
                    }
                    _ => {}
                }
            }
        }
        let (st, task) = if last_event == "done" {
            (AgentState::Idle, tr_ready(opts.lang).to_string())
        } else if last_event == "tool_use" && age <= 180.0 {
            (
                AgentState::Run,
                if last_tool.is_empty() {
                    match opts.lang {
                        Lang::En => "Running workflow",
                        Lang::PtBr => "Executando fluxo",
                    }
                    .to_string()
                } else {
                    clip_str(&last_tool, 30)
                },
            )
        } else if matches!(last_event, "request" | "user" | "tool_result") && age <= 120.0 {
            (
                AgentState::Think,
                match lang_ref(opts.lang) {
                    Lang::En => "Processing workflow",
                    Lang::PtBr => "Processando fluxo",
                }
                .to_string(),
            )
        } else {
            (AgentState::Idle, tr_ready(opts.lang).to_string())
        };
        (st, task, title, age)
    };

    for (mt, p) in sess_files.iter().take(3) {
        let (st, _, title, _) = parse_nod(p, *mt);
        res.recent.push(RecentItem {
            id: "nod".to_string(),
            agent: "Nod".to_string(),
            mascot: "nod".to_string(),
            title: if title.is_empty() {
                "Nod".to_string()
            } else {
                title
            },
            project: "Fluxos".to_string(),
            ago: format_ago((opts.now - mt).max(0.0), opts.lang),
            mtime: *mt,
            running: st.is_active(),
            meta: String::new(),
            resume_cmd: String::new(),
            cwd: String::new(),
        });
    }

    let nod_proc = procs.iter().find(|p| {
        p.name.eq_ignore_ascii_case("nod")
            || p.cmdline.contains("io.n8n.Nod")
            || p.argv0_stem() == "nod"
    });
    if let Some(proc_) = nod_proc
        && let Some((mt, p)) = sess_files.first()
    {
        let (st, task, title, age) = parse_nod(p, *mt);
        if st.is_active() || age <= 1800.0 {
            res.sessions.push(AgentSession {
                agent_id: "nod".to_string(),
                agent_name: "Nod".to_string(),
                mascot: "nod".to_string(),
                priority: 3,
                uptime_min: proc_.uptime_min,
                mtime: *mt,
                key: "nod".to_string(),
                state: st,
                state_label: st.label(opts.lang).to_string(),
                project: "Workflows".to_string(),
                title: if st.is_active() { title } else { String::new() },
                task: task.clone(),
                focus: task,
                meta: String::new(),
                resume_cmd: String::new(),
                cwd: String::new(),
                subagents: 0,
                steps_done: 0,
                steps_total: 0,
                steps: Vec::new(),
            });
        }
    }
    res
}

fn lang_ref(l: Lang) -> Lang {
    l
}

pub fn collect(procs: &[ProcessInfo], opts: &DetectOptions, midnight_ts: f64) -> AdapterResult {
    let mut res = AdapterResult::default();

    if opts.config.is_agent_enabled("nod") {
        let nod = collect_nod(procs, opts, midnight_ts);
        res.sessions.extend(nod.sessions);
        res.recent.extend(nod.recent);
        res.sessions_today += nod.sessions_today;
    }

    // DeepSeek Harness CLI (exclude background `dsh web`)
    if opts.config.is_agent_enabled("deepseek") {
        let dsh_cli: Vec<&ProcessInfo> = procs
            .iter()
            .filter(|p| p.argv0_stem() == "dsh" && !p.cmdline.contains(" web"))
            .collect();
        for p in dsh_cli {
            let ready = tr_ready(opts.lang).to_string();
            res.sessions.push(AgentSession {
                agent_id: "deepseek".to_string(),
                agent_name: "DeepSeek".to_string(),
                mascot: "deepseek".to_string(),
                priority: 8,
                uptime_min: p.uptime_min,
                mtime: 0.0,
                key: format!("deepseek:{}", p.pid),
                state: AgentState::Idle,
                state_label: AgentState::Idle.label(opts.lang).to_string(),
                project: short_path_name(&p.cwd),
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

    // Other CLI agents: deterministic open detection (clean Idle without CPU false positives)
    for p in procs {
        if p.cmdline.contains(" mcp") || p.cmdline.contains("--mcp") || p.cmdline.contains(" acp") {
            continue;
        }
        let stem = p.argv0_stem();
        let matched = GENERIC_SPECS.iter().find(|sp| {
            sp.names.contains(&stem.as_str())
                || sp.names.iter().any(|n| p.name.eq_ignore_ascii_case(n))
                || (!sp.needle.is_empty()
                    && p.cmdline.contains(sp.needle)
                    && matches!(
                        stem.as_str(),
                        "node" | "bun" | "python3" | "python" | "deno"
                    ))
        });
        let Some(spec) = matched else {
            continue;
        };
        if !opts.config.is_agent_enabled(spec.id) {
            continue;
        }
        let proj = {
            let s = short_path_name(&p.cwd);
            if s.is_empty() {
                spec.label.to_string()
            } else {
                s
            }
        };
        let ready = tr_ready(opts.lang).to_string();
        res.sessions.push(AgentSession {
            agent_id: spec.id.to_string(),
            agent_name: spec.label.to_string(),
            mascot: spec.mascot.to_string(),
            priority: 10,
            uptime_min: p.uptime_min,
            mtime: 0.0,
            key: format!("{}:{}", spec.id, p.pid),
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

    res
}
