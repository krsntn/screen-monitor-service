use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize, Clone)]
pub struct Region {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub region: Region,
    pub interval_ms: u64,
    pub cooldown_ms: u64,
    pub webhook: String,
}

pub fn load_config() -> anyhow::Result<Config> {
    let config_path = Path::new("config.json");
    let content = fs::read_to_string(config_path)?;
    let config: Config = serde_json::from_str(&content)?;

    if config.region.width == 0 || config.region.height == 0 {
        anyhow::bail!("Config error: region width and height must be greater than 0");
    }

    if config.interval_ms < 100 {
        anyhow::bail!("Config error: intervalMs must be at least 100ms");
    }

    Ok(config)
}

