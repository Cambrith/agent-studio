use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::DetectOptions;
use crate::adapters::tr_ready;
use crate::model::{AdapterResult, AgentSession, AgentState, Lang};
use crate::platform::{ProcessInfo, file_mtime, short_path_name, tail_lines};

fn latest_gemini_session_state(
    gemini_dir: &Path,
    now: f64,
    lang: Lang,
) -> (AgentState, String, f64) {
    let tmp_root = gemini_dir.join("tmp");
    let Ok(dirs) = std::fs::read_dir(tmp_root) else {
        return (AgentState::Idle, tr_ready(lang).to_string(), 0.0);
    };
    let mut best: Option<(f64, PathBuf)> = None;
    for d in dirs.flatten() {
        let chats = d.path().join("chats");
        if let Ok(files) = std::fs::read_dir(chats) {
            for f in files.flatten() {
                let p = f.path();
                if p.extension().and_then(|e| e.to_str()) == Some("jsonl") {
                    let mt = file_mtime(&p);
                    if best.as_ref().map(|(b, _)| mt > *b).unwrap_or(true) {
                        best = Some((mt, p));
                    }
                }
            }
        }
    }

    let Some((mt, path)) = best else {
        return (AgentState::Idle, tr_ready(lang).to_string(), 0.0);
    };
    let age = (now - mt).max(0.0);
    if age > 45.0 {
        return (AgentState::Idle, tr_ready(lang).to_string(), mt);
    }

    let (lines, _) = tail_lines(&path, 32_768);
    let mut last_msg_type = "";
    for line in &lines {
        if let Ok(v) = serde_json::from_str::<Value>(line)
            && let Some(t) = v.get("type").and_then(|x| x.as_str())
        {
            last_msg_type = match t {
                "user" => "user",
                "gemini" => "gemini",
                _ => last_msg_type,
            };
        }
    }

    if last_msg_type == "user" && age <= 45.0 {
        (
            AgentState::Think,
            match lang {
                Lang::En => "Generating response",
                Lang::PtBr => "Gerando resposta",
            }
            .to_string(),
            mt,
        )
    } else {
        (AgentState::Idle, tr_ready(lang).to_string(), mt)
    }
}

pub fn collect(procs: &[ProcessInfo], opts: &DetectOptions, _midnight_ts: f64) -> AdapterResult {
    let mut res = AdapterResult::default();
    for p in procs {
        let stem = p.argv0_stem();
        let is_gemini = stem == "gemini"
            || p.name.eq_ignore_ascii_case("gemini")
            || p.cmdline.contains("@google/gemini-cli");
        if !is_gemini {
            continue;
        }
        let (st, task, mt) =
            latest_gemini_session_state(&opts.paths.gemini_dir, opts.now, opts.lang);
        let proj = {
            let s = short_path_name(&p.cwd);
            if s.is_empty() {
                "Gemini".to_string()
            } else {
                s
            }
        };
        res.sessions.push(AgentSession {
            agent_id: "gemini".to_string(),
            agent_name: "Gemini CLI".to_string(),
            mascot: "gemini".to_string(),
            priority: 7,
            uptime_min: p.uptime_min,
            mtime: mt,
            key: format!("gemini:{}", p.pid),
            state: st,
            state_label: st.label(opts.lang).to_string(),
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
    res
}
