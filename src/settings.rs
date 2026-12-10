// 全局设置：外观、语言、AI 提供商、权限模式、扩展开关。

use eframe::egui;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Serialize, Deserialize)]
pub struct Provider {
    pub name: String,
    pub protocol: String,
    pub base_url: String,
    pub api_key: String,
    pub models: Vec<String>,
}

impl Provider {
    pub fn openai() -> Self {
        Provider {
            name: "OpenAI".into(),
            protocol: "openai".into(),
            base_url: "https://api.openai.com/v1".into(),
            api_key: String::new(),
            models: vec!["gpt-4.1".into(), "gpt-4.1-mini".into(), "o4-mini".into()],
        }
    }
    pub fn anthropic() -> Self {
        Provider {
            name: "Anthropic".into(),
            protocol: "anthropic".into(),
            base_url: "https://api.anthropic.com/v1".into(),
            api_key: String::new(),
            models: vec!["claude-sonnet-4-5".into(), "claude-opus-4-1".into(), "claude-haiku-4-5".into()],
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Settings {
    pub lang: String,
    pub theme: String,
    pub bg_style: String,
    pub bg_image: String,
    pub blur: f32,
    pub glass: bool,
    pub shadow: bool,
    pub rounding: u8,
    pub accent: String,
    pub permission: String,
    pub providers: Vec<Provider>,
    pub active_provider: usize,
    pub extensions_enabled: bool,
    pub thinking: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            lang: "zh".into(),
            theme: "dark".into(),
            bg_style: "gradient".into(),
            bg_image: String::new(),
            blur: 6.0,
            glass: true,
            shadow: true,
            rounding: 8,
            accent: "#4da8ff".into(),
            permission: "normal".into(),
            providers: vec![Provider::openai(), Provider::anthropic()],
            active_provider: 0,
            extensions_enabled: true,
            thinking: 2,
        }
    }
}

pub fn config_dir() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("rustx")
}

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("rustx")
}

impl Settings {
    pub fn path() -> PathBuf {
        config_dir().join("settings.json")
    }

    pub fn load() -> Self {
        std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let dir = config_dir();
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(Self::path(), text);
        }
    }

    pub fn lang(&self) -> crate::i18n::Lang {
        crate::i18n::Lang::from_code(&self.lang)
    }

    pub fn accent_color(&self) -> egui::Color32 {
        parse_hex(&self.accent).unwrap_or(egui::Color32::from_rgb(0x4D, 0xA8, 0xFF))
    }

    pub fn provider(&self) -> Option<&Provider> {
        self.providers.get(self.active_provider)
    }
}

pub fn parse_hex(s: &str) -> Option<egui::Color32> {
    let s = s.trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()?;
    let g = u8::from_str_radix(&s[2..4], 16).ok()?;
    let b = u8::from_str_radix(&s[4..6], 16).ok()?;
    Some(egui::Color32::from_rgb(r, g, b))
}

pub fn hex_of(c: egui::Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}
