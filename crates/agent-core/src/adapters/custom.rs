use crate::DetectOptions;
use crate::adapters::tr_ready;
use crate::model::{AdapterResult, AgentSession, AgentState, Lang};
use crate::platform::ProcessInfo;

#[cfg(unix)]
fn read_unix_socket_state(sock_path: &str) -> Option<(AgentState, String)> {
    use std::io::Read;
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    let mut stream = UnixStream::connect(sock_path).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
    let mut buf = [0u8; 4096];
    let n = stream.read(&mut buf).ok()?;
    let line = std::str::from_utf8(&buf[..n]).ok()?.lines().next()?;
    let v: serde_json::Value = serde_json::from_str(line).ok()?;
    let st_raw = v.get("state").and_then(|s| s.as_str()).unwrap_or("");
    let detail = v
        .get("detail")
        .and_then(|s| s.as_str())
        .unwrap_or("")
        .to_string();
    let st = match st_raw {
        "thinking" => AgentState::Think,
        "tool_call" | "speaking" => AgentState::Run,
        "wait" | "waiting" => AgentState::Wait,
        _ => AgentState::Idle,
    };
    Some((st, detail))
}

#[cfg(not(unix))]
fn read_unix_socket_state(_sock_path: &str) -> Option<(AgentState, String)> {
    None
}

pub fn collect(procs: &[ProcessInfo], opts: &DetectOptions) -> AdapterResult {
    let mut res = AdapterResult::default();
    for rule in &opts.config.custom_agents {
        let Some(p) = procs
            .iter()
            .find(|proc_| proc_.cmdline.contains(&rule.process_needle))
        else {
            continue;
        };
        let (st, detail) = rule
            .unix_socket
            .as_deref()
            .and_then(read_unix_socket_state)
            .unwrap_or_else(|| (AgentState::Idle, String::new()));
        let task = if !detail.is_empty() {
            detail
        } else if st == AgentState::Idle {
            tr_ready(opts.lang).to_string()
        } else {
            match opts.lang {
                Lang::En => "Working",
                Lang::PtBr => "Trabalhando",
            }
            .to_string()
        };
        res.sessions.push(AgentSession {
            agent_id: rule.id.clone(),
            agent_name: rule.name.clone(),
            mascot: rule.mascot.clone(),
            priority: 9,
            uptime_min: p.uptime_min,
            mtime: 0.0,
            key: format!("custom:{}:{}", rule.id, p.pid),
            state: st,
            state_label: st.label(opts.lang).to_string(),
            project: String::new(),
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
