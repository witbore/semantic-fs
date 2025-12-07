use semantic_fs_core::utils::default_path;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Deserialize, Clone, Default, Debug)]
pub struct Config {
    pub data: DataConfig,
    pub server: ServerConfig,
}

#[derive(Deserialize, Clone, Debug)]
pub struct DataConfig {
    pub index_path: PathBuf,
    pub poll_interval_sec: u64,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ServerConfig {
    pub listen_addr: String,
}

impl Default for DataConfig {
    fn default() -> Self {
        DataConfig {
            index_path: default_path(),
            poll_interval_sec: 300,
        }
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        ServerConfig {
            listen_addr: "127.0.0.1:7777".to_string(),
        }
    }
}

pub fn load_or_default() -> Config {
    let path: PathBuf = dirs::config_dir()
        .map(|dir| dir.join("semanticd/config.toml"))
        .unwrap_or_else(|| PathBuf::from("/etc/semanticd/config.toml"));

    if !path.exists() {
        return Config::default();
    }

    match std::fs::read_to_string(&path) {
        Ok(text) => match toml::from_str(&text) {
            Ok(cfg) => cfg,
            Err(e) => {
                eprintln!("semanticd: Failed to parse TOML at {:?}: {}", path, e);
                Config::default()
            }
        },
        Err(e) => {
            eprintln!("semanticd: Failed to read {:?}: {}", path, e);
            Config::default()
        }
    }
}
