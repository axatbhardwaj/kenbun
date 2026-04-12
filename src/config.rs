use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct Config {
    pub refresh_ms: u64,
    pub temp: TempThresholds,
    pub power: PowerLimits,
    pub logging: LoggingConfig,
    pub colors: ColorScheme,
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct LoggingConfig {
    pub enabled: bool,
    pub interval_secs: u64,
    pub max_size_mb: u64,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PowerLimits {
    pub cpu_tdp: Option<f32>,
    pub gpu_tdp: Option<f32>,
    pub nvidia: Option<VendorPowerConfig>,
    pub amd: Option<VendorPowerConfig>,
    pub intel: Option<VendorPowerConfig>,
    pub apple: Option<VendorPowerConfig>,
}

#[derive(Debug, Deserialize, Clone)]
#[allow(dead_code)]
pub struct VendorPowerConfig {
    pub tdp: Option<f32>,
    pub temp_warn: Option<f32>,
    pub temp_critical: Option<f32>,
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct TempThresholds {
    pub warn: f32,
    pub critical: f32,
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct ColorScheme {
    pub accent: String,
    pub cpu: String,
    pub gpu: String,
    pub ram: String,
    pub network_rx: String,
    pub network_tx: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            refresh_ms: 500,
            temp: TempThresholds::default(),
            power: PowerLimits::default(),
            logging: LoggingConfig::default(),
            colors: ColorScheme::default(),
        }
    }
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            interval_secs: 5,
            max_size_mb: 50,
        }
    }
}

impl Default for TempThresholds {
    fn default() -> Self {
        Self {
            warn: 60.0,
            critical: 80.0,
        }
    }
}

impl Default for ColorScheme {
    fn default() -> Self {
        Self {
            accent: "cyan".to_string(),
            cpu: "cyan".to_string(),
            gpu: "magenta".to_string(),
            ram: "green".to_string(),
            network_rx: "green".to_string(),
            network_tx: "blue".to_string(),
        }
    }
}

#[derive(Debug)]
pub enum ConfigError {
    Read(PathBuf, std::io::Error),
    Parse(PathBuf, toml::de::Error),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(path, e) => write!(f, "cannot read config at {}: {e}", path.display()),
            Self::Parse(path, e) => write!(f, "invalid config at {}: {e}", path.display()),
        }
    }
}

impl Config {
    pub fn load_from(path_override: Option<&Path>) -> Result<Self, ConfigError> {
        let path = match path_override {
            Some(p) => p.to_path_buf(),
            None => config_path(),
        };
        match fs::read_to_string(&path) {
            Ok(contents) => toml::from_str(&contents)
                .map_err(|e| ConfigError::Parse(path, e)),
            Err(e) if path_override.is_some() => {
                // User explicitly passed a config path — fail hard
                Err(ConfigError::Read(path, e))
            }
            Err(_) => Ok(Config::default()),
        }
    }
}

pub fn parse_color(name: &str) -> ratatui::style::Color {
    use ratatui::style::Color;
    match name.to_lowercase().as_str() {
        "black" => Color::Black,
        "red" => Color::Red,
        "green" => Color::Green,
        "yellow" => Color::Yellow,
        "blue" => Color::Blue,
        "magenta" => Color::Magenta,
        "cyan" => Color::Cyan,
        "white" => Color::White,
        "darkgray" | "dark_gray" => Color::DarkGray,
        "lightred" | "light_red" => Color::LightRed,
        "lightgreen" | "light_green" => Color::LightGreen,
        "lightyellow" | "light_yellow" => Color::LightYellow,
        "lightblue" | "light_blue" => Color::LightBlue,
        "lightmagenta" | "light_magenta" => Color::LightMagenta,
        "lightcyan" | "light_cyan" => Color::LightCyan,
        _ => Color::White,
    }
}

fn config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("kenbun")
        .join("config.toml")
}
