pub mod adapters;
pub mod config;
pub mod model;
pub mod platform;

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{Local, TimeZone};
use config::AppConfig;
use model::{
    AgentGroup, AgentSession, AgentState, DetectorSnapshot, Lang, LauncherInfo, RecentItem, Summary,
};
use platform::{AgentPaths, ProcessInfo};

/// Options controlling a detection pass (supports deterministic testing with temp fixtures).
#[derive(Debug, Clone)]
pub struct DetectOptions {
    pub now: f64,
    pub lang: Lang,
    pub paths: AgentPaths,
    pub processes: Option<Vec<ProcessInfo>>,
    pub config: AppConfig,
}

impl Default for DetectOptions {
    fn default() -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0);
        let config = AppConfig::load();
        let lang = config.effective_lang();
        Self {
            now,
            lang,
            paths: AgentPaths::detect(),
            processes: None,
            config,
        }
    }
}

pub fn collect_snapshot(opts: &DetectOptions) -> DetectorSnapshot {
    let all_procs = match &opts.processes {
        Some(list) => list.clone(),
        None => platform::list_processes(),
    };
    let clean_procs = platform::filter_clean_processes(&all_procs);

    let midnight_ts = Local
        .timestamp_opt(opts.now as i64, 0)
        .single()
        .and_then(|dt| {
            dt.date_naive()
                .and_hms_opt(0, 0, 0)
                .and_then(|naive| Local.from_local_datetime(&naive).single())
        })
        .map(|dt| dt.timestamp() as f64)
        .unwrap_or(0.0);

    let mut sessions: Vec<AgentSession> = Vec::new();
    let mut recent: Vec<RecentItem> = Vec::new();
    let mut sessions_today: usize = 0;

    // 1. Claude Code + Claude Desktop (independent, never mutually exclusive)
    if opts.config.is_agent_enabled("claude") {
        let res = adapters::claude::collect(&clean_procs, opts, midnight_ts);
        sessions.extend(res.sessions);
        recent.extend(res.recent);
        sessions_today += res.sessions_today;
    }

    // 2. Antigravity
    if opts.config.is_agent_enabled("antigravity") {
        let res = adapters::antigravity::collect(&clean_procs, opts, midnight_ts);
        sessions.extend(res.sessions);
        recent.extend(res.recent);
        sessions_today += res.sessions_today;
    }

    // 3. Codex (CLI, ChatGPT/Codex desktop app, IDE extension)
    if opts.config.is_agent_enabled("codex") {
        let res = adapters::codex::collect(&clean_procs, opts, midnight_ts);
        sessions.extend(res.sessions);
        recent.extend(res.recent);
        sessions_today += res.sessions_today;
    }

    // 4. Cursor (IDE + Agent CLI)
    if opts.config.is_agent_enabled("cursor") {
        let res = adapters::cursor::collect(&clean_procs, opts, midnight_ts);
        sessions.extend(res.sessions);
        recent.extend(res.recent);
        sessions_today += res.sessions_today;
    }

    // 5. GitHub Copilot (CLI + Desktop)
    if opts.config.is_agent_enabled("copilot") {
        let res = adapters::copilot::collect(&clean_procs, opts, midnight_ts);
        sessions.extend(res.sessions);
        recent.extend(res.recent);
        sessions_today += res.sessions_today;
    }

    // 6. Gemini CLI
    if opts.config.is_agent_enabled("gemini") {
        let res = adapters::gemini::collect(&clean_procs, opts, midnight_ts);
        sessions.extend(res.sessions);
        recent.extend(res.recent);
        sessions_today += res.sessions_today;
    }

    // 7. Generic CLI agents (Windsurf, DeepSeek Harness, Aider, OpenCode, Cline, Goose, Qwen, Kiro, Nod, etc.)
    let gen_res = adapters::generic::collect(&clean_procs, opts, midnight_ts);
    sessions.extend(gen_res.sessions);
    recent.extend(gen_res.recent);
    sessions_today += gen_res.sessions_today;

    // 8. User-configured custom adapters (optional local plugins e.g. Minerva)
    if !opts.config.custom_agents.is_empty() {
        let custom_res = adapters::custom::collect(&clean_procs, opts);
        sessions.extend(custom_res.sessions);
    }

    // Deduplicate sessions by key keeping highest priority state
    let mut by_key: HashMap<String, AgentSession> = HashMap::new();
    for s in sessions {
        match by_key.get(&s.key) {
            Some(prev) if prev.state.rank() >= s.state.rank() => {}
            _ => {
                by_key.insert(s.key.clone(), s);
            }
        }
    }
    let all_sessions: Vec<AgentSession> = by_key.into_values().collect();

    let waiting = all_sessions
        .iter()
        .filter(|s| s.state == AgentState::Wait)
        .count();
    let working = all_sessions.iter().filter(|s| s.state.is_working()).count();
    let idle = all_sessions
        .iter()
        .filter(|s| s.state == AgentState::Idle)
        .count();

    let agents = group_sessions(all_sessions, opts.lang);

    recent.sort_by(|a, b| {
        b.mtime
            .partial_cmp(&a.mtime)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    recent.truncate(12);

    let launchers: Vec<LauncherInfo> = platform::available_launchers()
        .into_iter()
        .filter(|l| opts.config.is_agent_enabled(&l.id))
        .collect();

    DetectorSnapshot {
        ok: true,
        agents,
        recent,
        total: 0, // updated below
        waiting,
        launchers,
        summary: Summary {
            sessions: working + waiting + idle,
            sessions_today,
            working,
            waiting,
            idle,
            ts: opts.now as i64,
        },
    }
    .with_total()
}

fn group_sessions(sessions: Vec<AgentSession>, lang: Lang) -> Vec<AgentGroup> {
    let mut groups: HashMap<String, Vec<AgentSession>> = HashMap::new();
    for s in sessions {
        groups.entry(s.agent_id.clone()).or_default().push(s);
    }
    let mut out: Vec<AgentGroup> = Vec::with_capacity(groups.len());
    for (aid, mut items) in groups {
        items.sort_by(|a, b| {
            b.state
                .rank()
                .cmp(&a.state.rank())
                .then_with(|| {
                    b.mtime
                        .partial_cmp(&a.mtime)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .then_with(|| a.project.cmp(&b.project))
        });
        let lead = items[0].clone();
        let active_count = items.iter().filter(|s| s.state != AgentState::Idle).count();
        let subagents = items.iter().map(|s| s.subagents).sum();
        let uptime_min = items.iter().map(|s| s.uptime_min).max().unwrap_or(0);
        let count = items.len();
        out.push(AgentGroup {
            id: aid.clone(),
            key: aid.clone(),
            name: lead.agent_name,
            mascot: lead.mascot,
            state: lead.state,
            state_label: lead.state.label(lang).to_string(),
            project: lead.project,
            task: lead.task,
            focus: lead.focus,
            title: lead.title,
            meta: lead.meta,
            resume_cmd: lead.resume_cmd,
            cwd: lead.cwd,
            subagents,
            uptime_min,
            priority: lead.priority,
            steps_done: lead.steps_done,
            steps_total: lead.steps_total,
            steps: lead.steps,
            can_focus: platform::is_focusable(&aid),
            sessions: items,
            count,
            active_count,
        });
    }
    out.sort_by(|a, b| {
        (a.state == AgentState::Idle)
            .cmp(&(b.state == AgentState::Idle))
            .then_with(|| a.priority.cmp(&b.priority))
            .then_with(|| a.name.cmp(&b.name))
    });
    out
}

pub fn config_path() -> PathBuf {
    AppConfig::path()
}
