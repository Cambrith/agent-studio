use serde::{Deserialize, Serialize};

/// Whether Windows itself is displayed in Portuguese: the display language the
/// user picked in Settings > Time & language, not the regional format.
#[cfg(windows)]
fn windows_ui_is_portuguese() -> bool {
    use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
    const LANG_PORTUGUESE: u16 = 0x16;
    // SAFETY: takes no arguments and only reads the user's settings.
    let lang_id = unsafe { GetUserDefaultUILanguage() };
    lang_id & 0x3ff == LANG_PORTUGUESE
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Lang {
    #[default]
    En,
    PtBr,
}

impl Lang {
    pub fn from_env() -> Self {
        // On Windows, follow the language Windows is displayed in. Terminals
        // such as Git Bash set LANG too, so it must not win over the system.
        #[cfg(windows)]
        {
            if windows_ui_is_portuguese() {
                Lang::PtBr
            } else {
                Lang::En
            }
        }
        #[cfg(not(windows))]
        Self::from_locale_vars()
    }

    #[cfg(not(windows))]
    fn from_locale_vars() -> Self {
        for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(val) = std::env::var(var) {
                let low = val.to_lowercase();
                if low.starts_with("pt") {
                    return Lang::PtBr;
                }
                if !low.is_empty() && low != "c" && low != "posix" {
                    return Lang::En;
                }
            }
        }
        Lang::En
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::PtBr => "pt-BR",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AgentState {
    Edit,
    Read,
    Run,
    Think,
    Wait,
    #[default]
    Idle,
}

impl AgentState {
    pub fn rank(self) -> u8 {
        match self {
            AgentState::Wait => 5,
            AgentState::Edit => 4,
            AgentState::Run => 3,
            AgentState::Read => 2,
            AgentState::Think => 1,
            AgentState::Idle => 0,
        }
    }

    pub fn is_working(self) -> bool {
        !matches!(self, AgentState::Idle | AgentState::Wait)
    }

    pub fn is_active(self) -> bool {
        self != AgentState::Idle
    }

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (AgentState::Edit, Lang::En) => "Editing code",
            (AgentState::Edit, Lang::PtBr) => "Editando código",
            (AgentState::Read, Lang::En) => "Reading files",
            (AgentState::Read, Lang::PtBr) => "Lendo arquivos",
            (AgentState::Run, Lang::En) => "Running command",
            (AgentState::Run, Lang::PtBr) => "Executando comando",
            (AgentState::Think, Lang::En) => "Thinking",
            (AgentState::Think, Lang::PtBr) => "Pensando",
            (AgentState::Wait, Lang::En) => "Waiting for you",
            (AgentState::Wait, Lang::PtBr) => "Aguardando você",
            (AgentState::Idle, Lang::En) => "Ready",
            (AgentState::Idle, Lang::PtBr) => "Pronto",
        }
    }

    pub fn badge(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (AgentState::Edit, Lang::En) => "Editing",
            (AgentState::Edit, Lang::PtBr) => "Editando",
            (AgentState::Read, Lang::En) => "Reading",
            (AgentState::Read, Lang::PtBr) => "Lendo",
            (AgentState::Run, Lang::En) => "Running",
            (AgentState::Run, Lang::PtBr) => "Executando",
            (AgentState::Think, Lang::En) => "Thinking",
            (AgentState::Think, Lang::PtBr) => "Pensando",
            (AgentState::Wait, Lang::En) => "Waiting",
            (AgentState::Wait, Lang::PtBr) => "Aguardando",
            (AgentState::Idle, Lang::En) => "Ready",
            (AgentState::Idle, Lang::PtBr) => "Pronto",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepStatus {
    Pending,
    InProgress,
    Done,
    Skipped,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepItem {
    pub title: String,
    pub status: StepStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentSession {
    #[serde(skip_serializing)]
    pub agent_id: String,
    #[serde(skip_serializing)]
    pub agent_name: String,
    #[serde(skip_serializing)]
    pub mascot: String,
    #[serde(skip_serializing)]
    pub priority: u8,
    #[serde(skip_serializing)]
    pub uptime_min: u64,
    #[serde(skip_serializing)]
    pub mtime: f64,

    pub key: String,
    pub state: AgentState,
    pub state_label: String,
    pub project: String,
    pub title: String,
    pub task: String,
    pub focus: String,
    pub meta: String,
    pub resume_cmd: String,
    pub cwd: String,
    pub subagents: usize,
    pub steps_done: usize,
    pub steps_total: usize,
    #[serde(default)]
    pub steps: Vec<StepItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentGroup {
    pub id: String,
    pub key: String,
    pub name: String,
    pub mascot: String,
    pub state: AgentState,
    pub state_label: String,
    pub project: String,
    pub task: String,
    pub focus: String,
    pub title: String,
    pub meta: String,
    pub resume_cmd: String,
    pub cwd: String,
    pub subagents: usize,
    pub uptime_min: u64,
    pub priority: u8,
    pub steps_done: usize,
    pub steps_total: usize,
    pub steps: Vec<StepItem>,
    pub can_focus: bool,
    pub sessions: Vec<AgentSession>,
    pub count: usize,
    pub active_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentItem {
    pub id: String,
    pub agent: String,
    pub mascot: String,
    pub title: String,
    pub project: String,
    pub ago: String,
    pub mtime: f64,
    pub running: bool,
    pub meta: String,
    pub resume_cmd: String,
    pub cwd: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LauncherInfo {
    pub id: String,
    pub name: String,
    pub mascot: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Summary {
    pub sessions: usize,
    pub sessions_today: usize,
    pub working: usize,
    pub waiting: usize,
    pub idle: usize,
    pub ts: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectorSnapshot {
    pub ok: bool,
    pub agents: Vec<AgentGroup>,
    pub recent: Vec<RecentItem>,
    pub total: usize,
    pub waiting: usize,
    pub launchers: Vec<LauncherInfo>,
    pub summary: Summary,
}

impl DetectorSnapshot {
    pub fn with_total(mut self) -> Self {
        self.total = self.agents.len();
        self
    }
}

#[derive(Default)]
pub struct AdapterResult {
    pub sessions: Vec<AgentSession>,
    pub recent: Vec<RecentItem>,
    pub sessions_today: usize,
}
