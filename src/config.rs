use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub model: ModelConfig,
    pub audio: AudioConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub enable_cors: bool,
    pub max_concurrent_requests: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelConfig {
    pub name: String,
    pub path: PathBuf,
    pub load_on_startup: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConfig {
    pub sample_rate: u32,
    pub channels: u16,
    pub device: String,
    pub vad_threshold: f32,
    pub silence_duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub log_to_file: bool,
    pub log_file: PathBuf,
    pub log_to_event_log: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: ServerConfig {
                host: "127.0.0.1".to_string(),
                port: 9876,
                enable_cors: false,
                max_concurrent_requests: 4,
            },
            model: ModelConfig {
                name: "parakeet-v2-int8".to_string(),
                path: PathBuf::from(r"C:\ProgramData\HandySTT\models\parakeet-tdt-0.6b-v2-int8"),
                load_on_startup: true,
            },
            audio: AudioConfig {
                sample_rate: 16000,
                channels: 1,
                device: "default".to_string(),
                vad_threshold: 0.5,
                silence_duration_ms: 1500,
            },
            logging: LoggingConfig {
                level: "info".to_string(),
                log_to_file: true,
                log_file: PathBuf::from(r"C:\ProgramData\HandySTT\logs\handystt.log"),
                log_to_event_log: true,
            },
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let config_path = PathBuf::from(r"C:\ProgramData\HandySTT\config.json");

        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)
                .context("Failed to read config file")?;
            let config: Config = serde_json::from_str(&content)
                .context("Failed to parse config file")?;
            Ok(config)
        } else {
            // Create default config
            let config = Config::default();
            config.save()?;
            Ok(config)
        }
    }

    pub fn save(&self) -> Result<()> {
        let config_path = PathBuf::from(r"C:\ProgramData\HandySTT\config.json");

        // Create parent directory if it doesn't exist
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)
                .context("Failed to create config directory")?;
        }

        let content = serde_json::to_string_pretty(self)
            .context("Failed to serialize config")?;
        std::fs::write(&config_path, content)
            .context("Failed to write config file")?;

        Ok(())
    }
}
