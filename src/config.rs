use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_true")]
    pub kernel_version: bool,
    #[serde(default = "default_true")]
    pub uptime: bool,
    #[serde(default = "default_true")]
    pub cpu_model: bool,
    #[serde(default = "default_true")]
    pub cpu_cores: bool,
    #[serde(default = "default_true")]
    pub cpu_usage: bool,
    #[serde(default = "default_true")]
    pub ram_total: bool,
    #[serde(default = "default_true")]
    pub ram_used: bool,
    #[serde(default = "default_true")]
    pub disk_usage: bool,
    #[serde(default = "default_true")]
    pub gpu_model: bool,
    #[serde(default = "default_true")]
    pub package_count: bool,
    #[serde(default = "default_true")]
    pub process_count: bool,
    #[serde(default = "default_true")]
    pub load_average: bool,
}

fn default_true() -> bool {
    true
}

impl Default for Config {
    fn default() -> Self {
        Self {
            kernel_version: true,
            uptime: true,
            cpu_model: true,
            cpu_cores: true,
            cpu_usage: true,
            ram_total: true,
            ram_used: true,
            disk_usage: true,
            gpu_model: true,
            package_count: true,
            process_count: true,
            load_average: true,
        }
    }
}

fn get_config_dir() -> PathBuf {
    let mut path = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push("zenquote");
    fs::create_dir_all(&path).ok();
    path
}

pub fn get_config_path() -> PathBuf {
    let mut path = get_config_dir();
    path.push("config.toml");
    path
}

pub fn load_config() -> Config {
    let path = get_config_path();
    if let Ok(content) = fs::read_to_string(&path) {
        toml::from_str(&content).unwrap_or_default()
    } else {
        Config::default()
    }
}
