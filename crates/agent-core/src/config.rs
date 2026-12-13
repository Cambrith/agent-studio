use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::model::Lang;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum LanguagePreference {
    #[default]
    Auto,
    En,
    PtBr,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomAgentRule {
    pub id: String,
    pub name: String,
    #[serde(default = "default_mascot")]
    pub mascot: String,
    pub process_needle: String,
    #[serde(default)]
    pub unix_socket: Option<String>,
}

fn default_mascot() -> String {
    "generic".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub language: LanguagePreference,
    pub compact_mode: bool,
    pub always_on_top: bool,
    pub poll_interval_ms: u64,
    pub hide_idle_agents: bool,
    pub disabled_agents: HashSet<String>,
    pub custom_agents: Vec<CustomAgentRule>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            language: LanguagePreference::Auto,
            compact_mode: false,
            always_on_top: false,
            poll_interval_ms: 2500,
            hide_idle_agents: false,
            disabled_agents: HashSet::new(),
            custom_agents: Vec::new(),
        }
    }
}

impl AppConfig {
    pub fn path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("agent-studio")
            .join("config.toml")
    }

    pub fn load() -> Self {
        let p = Self::path();
        if let Ok(raw) = fs::read_to_string(&p)
            && let Ok(cfg) = toml::from_str::<AppConfig>(&raw)
        {
            return cfg;
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), String> {
        let p = Self::path();
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let body = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = p.with_extension("toml.tmp");
        fs::write(&tmp, body).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &p).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn effective_lang(&self) -> Lang {
        match self.language {
            LanguagePreference::Auto => Lang::from_env(),
            LanguagePreference::En => Lang::En,
            LanguagePreference::PtBr => Lang::PtBr,
        }
    }

    pub fn is_agent_enabled(&self, id: &str) -> bool {
        !self.disabled_agents.contains(id)
    }
}
