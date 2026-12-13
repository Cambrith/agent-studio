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

/// Where the main window lives relative to other windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WindowLayer {
    /// Borderless widget pinned to the desktop, below every app window.
    Desktop,
    /// A regular window with the system title bar.
    Normal,
    /// A regular window that stays above other windows.
    OnTop,
}

impl Default for WindowLayer {
    fn default() -> Self {
        // On Windows AgentStudio behaves like a desktop widget out of the box.
        // Elsewhere the regular window stays the default, because desktop
        // integration there is done by the desktop shell (for example KDE).
        if cfg!(windows) {
            WindowLayer::Desktop
        } else {
            WindowLayer::Normal
        }
    }
}

/// Last known window geometry, in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WindowGeometry {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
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
    /// Legacy flag from v0.1.0. Read only to migrate old files to `window_layer`.
    pub always_on_top: bool,
    /// Where the window lives. `None` means "not chosen yet": see [`AppConfig::layer`].
    pub window_layer: Option<WindowLayer>,
    /// Last window position and size, restored on the next launch.
    pub window_geometry: Option<WindowGeometry>,
    /// Start AgentStudio when the user signs in (Windows only for now).
    pub start_with_system: bool,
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
            window_layer: None,
            window_geometry: None,
            start_with_system: cfg!(windows),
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

    /// The effective window layer, migrating the v0.1.0 `always_on_top` flag.
    pub fn layer(&self) -> WindowLayer {
        match self.window_layer {
            Some(layer) => layer,
            None if self.always_on_top => WindowLayer::OnTop,
            None => WindowLayer::default(),
        }
    }

    pub fn set_layer(&mut self, layer: WindowLayer) {
        self.window_layer = Some(layer);
        self.always_on_top = layer == WindowLayer::OnTop;
    }

    pub fn is_agent_enabled(&self, id: &str) -> bool {
        !self.disabled_agents.contains(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v010_config_still_loads_and_keeps_always_on_top() {
        let old = "language = \"auto\"\ncompact_mode = false\nalways_on_top = true\npoll_interval_ms = 2500\n";
        let cfg: AppConfig = toml::from_str(old).expect("v0.1.0 config must parse");
        assert_eq!(cfg.layer(), WindowLayer::OnTop);
        assert!(cfg.window_geometry.is_none());
    }

    #[test]
    fn layer_round_trips_through_toml() {
        let mut cfg = AppConfig::default();
        cfg.set_layer(WindowLayer::Desktop);
        cfg.window_geometry = Some(WindowGeometry {
            x: 10.0,
            y: 20.0,
            width: 392.0,
            height: 480.0,
        });
        let body = toml::to_string_pretty(&cfg).unwrap();
        let back: AppConfig = toml::from_str(&body).unwrap();
        assert_eq!(back.layer(), WindowLayer::Desktop);
        assert!(!back.always_on_top);
        assert_eq!(back.window_geometry.map(|g| g.x), Some(10.0));
    }
}
