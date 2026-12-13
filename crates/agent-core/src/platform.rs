use std::collections::HashSet;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use fs4::FileExt;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use crate::model::LauncherInfo;

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub ppid: u32,
    pub name: String,
    pub exe: String,
    pub argv: Vec<String>,
    pub cmdline: String,
    pub cwd: String,
    pub start_time: u64,
    pub uptime_min: u64,
}

impl ProcessInfo {
    pub fn argv0_name(&self) -> &str {
        if let Some(first) = self.argv.first() {
            Path::new(first)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(&self.name)
        } else {
            &self.name
        }
    }

    pub fn argv0_stem(&self) -> String {
        let base = self.argv0_name();
        let low = base.to_ascii_lowercase();
        low.strip_suffix(".exe").unwrap_or(&low).to_string()
    }
}

#[derive(Debug, Clone)]
pub struct AgentPaths {
    pub home: PathBuf,
    pub claude_dir: PathBuf,
    pub antigravity_dir: PathBuf,
    pub codex_dir: PathBuf,
    pub copilot_dir: PathBuf,
    pub gemini_dir: PathBuf,
    pub cursor_dir: PathBuf,
    pub cursor_app_data: PathBuf,
    pub dsh_dir: PathBuf,
    pub nod_dir: PathBuf,
}

impl AgentPaths {
    pub fn detect() -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        let config = dirs::config_dir().unwrap_or_else(|| home.join(".config"));
        let data_local = dirs::data_local_dir().unwrap_or_else(|| home.join(".local/share"));

        let cursor_app_data = if cfg!(target_os = "macos") {
            home.join("Library/Application Support/Cursor")
        } else {
            config.join("Cursor")
        };

        let nod_dir = if cfg!(target_os = "linux") {
            let flatpak = home.join(".var/app/io.n8n.Nod");
            if flatpak.exists() {
                flatpak
            } else {
                config.join("nod")
            }
        } else {
            config.join("nod")
        };

        let _ = data_local;
        Self {
            claude_dir: home.join(".claude"),
            antigravity_dir: home.join(".gemini/antigravity"),
            codex_dir: home.join(".codex"),
            copilot_dir: home.join(".copilot"),
            gemini_dir: home.join(".gemini"),
            cursor_dir: home.join(".cursor"),
            cursor_app_data,
            dsh_dir: home.join(".dsh"),
            nod_dir,
            home,
        }
    }
}

pub fn list_processes() -> Vec<ProcessInfo> {
    let Ok(mut sys) = System::new() else {
        return Vec::new();
    };
    let kind = ProcessRefreshKind::nothing()
        .with_cmd(UpdateKind::Always)
        .with_cwd(UpdateKind::Always)
        .with_exe(UpdateKind::Always);
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);

    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let current_uid = current_user_id(&sys);

    let mut out = Vec::new();
    for (pid, proc_) in sys.processes() {
        if proc_.thread_kind().is_some() {
            continue;
        }
        if let Some(ref uid) = current_uid
            && let Some(puid) = proc_.user_id()
            && puid != uid
        {
            continue;
        }
        let argv: Vec<String> = proc_
            .cmd()
            .iter()
            .map(|s| s.to_string_lossy().into_owned())
            .filter(|s| !s.is_empty())
            .collect();
        let name = proc_.name().to_string_lossy().into_owned();
        if argv.is_empty() && name.is_empty() {
            continue;
        }
        let exe = proc_
            .exe()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        let cwd = proc_
            .cwd()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        let cmdline = if argv.is_empty() {
            name.clone()
        } else {
            argv.join(" ")
        };
        let start_time = proc_.start_time();
        let uptime_min = if start_time > 0 && now_secs >= start_time {
            (now_secs - start_time) / 60
        } else {
            proc_.run_time() / 60
        };
        out.push(ProcessInfo {
            pid: pid.as_u32(),
            ppid: proc_.parent().map(|p| p.as_u32()).unwrap_or(0),
            name,
            exe,
            argv,
            cmdline,
            cwd,
            start_time,
            uptime_min,
        });
    }
    out
}

fn current_user_id(sys: &System) -> Option<sysinfo::Uid> {
    let my_pid = sysinfo::Pid::from_u32(std::process::id());
    sys.process(my_pid).and_then(|p| p.user_id().cloned())
}

const HELPER_SUBSTRINGS: &[&str] = &[
    "--type=renderer",
    "--type=gpu-process",
    "--type=zygote",
    "--type=utility",
    "--type=crashpad",
    "chrome_crashpad_handler",
    "crashpad_handler",
    "resource_tracker",
    "cowork-linux-helper",
    "computer-use-linux mcp",
    "minerva_os_mcp.py",
];

pub fn filter_clean_processes(procs: &[ProcessInfo]) -> Vec<ProcessInfo> {
    procs
        .iter()
        .filter(|p| {
            let cl = p.cmdline.as_str();
            let low_cl = cl.to_ascii_lowercase();
            if HELPER_SUBSTRINGS.iter().any(|h| low_cl.contains(h)) {
                return false;
            }
            let stem = p.argv0_stem();
            if stem == "disclaimer" || p.name.eq_ignore_ascii_case("disclaimer") {
                return false;
            }
            if low_cl.contains("antigravity")
                && low_cl.contains("main.mjs")
                && low_cl.contains("--import=")
            {
                return false;
            }
            if p.name == "language_server"
                || low_cl.contains("resources/bin/language_server")
                || low_cl.contains("resources\\bin\\language_server")
            {
                return false;
            }
            true
        })
        .cloned()
        .collect()
}

/// Cross-platform non-blocking check whether another process currently holds an advisory/exclusive lock.
pub fn is_file_locked(path: &Path) -> bool {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .or_else(|_| File::open(path));
    let Ok(file) = file else {
        return false;
    };
    match FileExt::try_lock(&file) {
        Ok(()) => {
            let _ = FileExt::unlock(&file);
            false
        }
        Err(_) => true,
    }
}

pub fn tail_lines(path: &Path, max_bytes: usize) -> (Vec<String>, f64) {
    let Ok(meta) = std::fs::metadata(path) else {
        return (Vec::new(), 0.0);
    };
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);
    let size = meta.len() as usize;
    let Ok(mut f) = File::open(path) else {
        return (Vec::new(), mtime);
    };
    let mut buf = Vec::new();
    if size > max_bytes {
        let _ = f.seek(SeekFrom::Start((size - max_bytes) as u64));
        if f.read_to_end(&mut buf).is_err() {
            return (Vec::new(), mtime);
        }
        if let Some(pos) = buf.iter().position(|&b| b == b'\n') {
            buf.drain(..=pos);
        }
    } else if f.read_to_end(&mut buf).is_err() {
        return (Vec::new(), mtime);
    }
    let text = String::from_utf8_lossy(&buf);
    let lines = text.lines().map(|s| s.to_string()).collect();
    (lines, mtime)
}

pub fn file_mtime(path: &Path) -> f64 {
    std::fs::metadata(path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

pub fn short_path_name(val: &str) -> String {
    let trimmed = val.trim().trim_end_matches(['/', '\\']);
    if trimmed.is_empty() {
        return String::new();
    }
    Path::new(trimmed)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(trimmed)
        .to_string()
}

pub fn is_scratch_workspace(path_or_slug: &str) -> bool {
    let low = path_or_slug.to_ascii_lowercase();
    low.contains("claude-scratch")
        || low.contains("claude_scratch")
        || low.contains("claude/scratch")
        || low.contains("scratch-20")
        || low.contains("scratch_20")
}

pub fn clip_str(txt: &str, limit: usize) -> String {
    let s = txt.trim();
    if s.chars().count() <= limit {
        return s.to_string();
    }
    let take_n = limit.saturating_sub(1).max(1);
    let mut cut: String = s.chars().take(take_n).collect();
    cut = cut.trim_end().to_string();
    if limit >= 20
        && let Some(pos) = cut.rfind(' ')
        && pos > 0
    {
        cut.truncate(pos);
    }
    format!("{cut}…")
}

pub fn format_ago(age_sec: f64, lang: crate::model::Lang) -> String {
    let s = age_sec.max(0.0) as u64;
    if s < 60 {
        return match lang {
            crate::model::Lang::En => "now".to_string(),
            crate::model::Lang::PtBr => "agora".to_string(),
        };
    }
    let m = s / 60;
    if m < 60 {
        return format!("{m}m");
    }
    let h = m / 60;
    if h < 24 {
        return format!("{h}h");
    }
    format!("{}d", h / 24)
}

pub fn short_model(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let m = trimmed.to_ascii_lowercase();
    for family in ["opus", "sonnet", "haiku"] {
        if let Some(idx) = m.find(family) {
            let rest = &m[idx + family.len()..];
            let cap = match family {
                "opus" => "Opus",
                "sonnet" => "Sonnet",
                _ => "Haiku",
            };
            if let Some(ver) = extract_two_nums(rest) {
                return format!("{cap} {ver}");
            }
            return cap.to_string();
        }
    }
    if m.contains("gemini") {
        if let Some(idx) = m.find("gemini") {
            let rest = m[idx + 6..].trim_start_matches(['-', ' ']);
            let parts: Vec<&str> = rest.split(['-', ' ']).filter(|s| !s.is_empty()).collect();
            if let Some(first) = parts.first()
                && first.chars().all(|c| c.is_ascii_digit() || c == '.')
            {
                if let Some(second) = parts.get(1)
                    && !matches!(*second, "high" | "low" | "medium")
                {
                    let mut cs = second.chars();
                    let cap = cs
                        .next()
                        .map(|c| c.to_uppercase().collect::<String>() + cs.as_str())
                        .unwrap_or_default();
                    return format!("Gemini {first} {cap}");
                }
                return format!("Gemini {first}");
            }
        }
        return "Gemini".to_string();
    }
    if m.contains("gpt-") || m.contains("codex") {
        return trimmed.chars().take(20).collect();
    }
    if m.contains("deepseek") {
        return "DeepSeek".to_string();
    }
    trimmed.chars().take(18).collect()
}

fn extract_two_nums(s: &str) -> Option<String> {
    let s = s.trim_start_matches(['-', ' ']);
    let parts: Vec<&str> = s.split(['-', '.', ' ']).collect();
    if parts.len() >= 2
        && !parts[0].is_empty()
        && !parts[1].is_empty()
        && parts[0].chars().all(|c| c.is_ascii_digit())
        && parts[1].chars().all(|c| c.is_ascii_digit())
    {
        return Some(format!("{}.{}", parts[0], parts[1]));
    }
    None
}

pub fn format_tokens(n: u64) -> String {
    if n == 0 {
        return String::new();
    }
    if n >= 1_000_000 {
        return format!("{:.1}M ctx", n as f64 / 1_000_000.0);
    }
    if n >= 1000 {
        return format!("{}k ctx", (n as f64 / 1000.0).round() as u64);
    }
    format!("{n} ctx")
}

pub fn is_focusable(agent_id: &str) -> bool {
    matches!(
        agent_id,
        "antigravity" | "claude" | "nod" | "codex" | "copilot" | "deepseek" | "cursor" | "gemini"
    )
}

fn find_executable(candidates: &[&str]) -> Option<String> {
    let home = dirs::home_dir();
    for cand in candidates {
        let p = Path::new(cand);
        if p.is_absolute() && p.exists() {
            return Some(cand.to_string());
        }
        if let Some(ref h) = home {
            let local = h.join(".local/bin").join(cand);
            if local.exists() {
                return Some(local.to_string_lossy().into_owned());
            }
        }
        if let Some(found) = which_in_path(cand) {
            return Some(found.to_string_lossy().into_owned());
        }
    }
    None
}

pub fn which_in_path(bin: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let full = dir.join(bin);
        if full.is_file() {
            return Some(full);
        }
        #[cfg(target_os = "windows")]
        {
            for ext in ["exe", "cmd", "bat"] {
                let with_ext = dir.join(format!("{bin}.{ext}"));
                if with_ext.is_file() {
                    return Some(with_ext);
                }
            }
        }
    }
    None
}

struct LauncherSpec {
    id: &'static str,
    name: &'static str,
    mascot: &'static str,
    cmd: Vec<String>,
}

fn launcher_specs() -> Vec<LauncherSpec> {
    let mut specs = Vec::new();
    let mut seen: HashSet<&'static str> = HashSet::new();

    let candidates: &[(&'static str, &'static str, &'static str, &[&str])] = &[
        (
            "antigravity",
            "Antigravity",
            "antigravity",
            &[
                "antigravity",
                "agy",
                "/Applications/Antigravity.app/Contents/MacOS/Antigravity",
            ],
        ),
        (
            "claude",
            "Claude",
            "claude",
            &[
                "/usr/bin/claude-desktop",
                "claude-desktop",
                "claude",
                "/Applications/Claude.app/Contents/MacOS/Claude",
            ],
        ),
        (
            "cursor",
            "Cursor",
            "cursor",
            &["cursor", "/Applications/Cursor.app/Contents/MacOS/Cursor"],
        ),
        (
            "codex",
            "Codex",
            "codex",
            &[
                "codex",
                "chatgpt",
                "/Applications/ChatGPT.app/Contents/MacOS/ChatGPT",
            ],
        ),
        (
            "copilot",
            "Copilot",
            "copilot",
            &["github-copilot-desktop", "copilot"],
        ),
        ("gemini", "Gemini CLI", "gemini", &["gemini"]),
        (
            "deepseek",
            "DeepSeek",
            "deepseek",
            &["deepseek-harness-app", "dsh"],
        ),
        ("windsurf", "Windsurf", "windsurf", &["windsurf"]),
    ];

    for (id, name, mascot, bins) in candidates {
        if seen.contains(id) {
            continue;
        }
        if let Some(cmd) = find_executable(bins) {
            seen.insert(id);
            specs.push(LauncherSpec {
                id,
                name,
                mascot,
                cmd: vec![cmd],
            });
        }
    }

    #[cfg(target_os = "linux")]
    if !seen.contains("nod")
        && let (Some(flatpak), Some(home)) = (which_in_path("flatpak"), dirs::home_dir())
        && (home.join(".var/app/io.n8n.Nod").exists()
            || home
                .join(".local/share/applications/io.n8n.Nod.desktop")
                .exists())
    {
        specs.push(LauncherSpec {
            id: "nod",
            name: "Nod",
            mascot: "nod",
            cmd: vec![
                flatpak.to_string_lossy().into_owned(),
                "run".to_string(),
                "io.n8n.Nod".to_string(),
            ],
        });
    }

    specs
}

pub fn available_launchers() -> Vec<LauncherInfo> {
    launcher_specs()
        .into_iter()
        .map(|s| LauncherInfo {
            id: s.id.to_string(),
            name: s.name.to_string(),
            mascot: s.mascot.to_string(),
        })
        .collect()
}

pub fn launch_agent(agent_id: &str) -> Result<(), String> {
    let low = agent_id.trim().to_ascii_lowercase();
    let spec = launcher_specs()
        .into_iter()
        .find(|s| s.id == low)
        .ok_or_else(|| format!("Unknown or unavailable agent: {low}"))?;
    let mut cmd = Command::new(&spec.cmd[0]);
    if spec.cmd.len() > 1 {
        cmd.args(&spec.cmd[1..]);
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

pub fn open_folder(path: &str) -> Result<(), String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("Empty path".to_string());
    }
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = Command::new("explorer");
        c.arg(trimmed);
        c
    };
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = Command::new("open");
        c.arg(trimmed);
        c
    };
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let mut cmd = {
        let mut c = Command::new("xdg-open");
        c.arg(trimmed);
        c
    };
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}
