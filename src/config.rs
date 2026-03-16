use serde::Deserialize;
use std::fs;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("Configuration file not found: {0}")]
    NotFound(String),

    #[error("File read error: {0}")]
    ReadError(#[from] std::io::Error),

    #[error("Invalid TOML format: {0}")]
    InvalidFormat(#[from] toml::de::Error),
}
pub type ConfigResult<T> = Result<T, ConfigError>;

impl Config {
    pub fn load(path: &str) -> ConfigResult<Self> {
        if !std::path::Path::new(path).exists() {
            return Err(ConfigError::NotFound(path.to_string()));
        }

        let content = fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;

        Ok(config)
    }
}
#[derive(Debug, Deserialize)]
pub struct Config {
    pub clusters: Vec<Cluster>,
}
#[derive(Debug, Deserialize)]
pub struct Cluster {
    pub name: String,
    pub kubeconfig_path: String,
    pub paths: Vec<Path>,
}
#[derive(Debug, Deserialize)]
pub struct Path {
    pub override_command: Option<String>,
    #[serde(flatten)]
    pub path_type: PathType,
}
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum PathType {
    Ssh {
        host: String,
        user: String,
        port: u16,
    },
    Custom {},
}
