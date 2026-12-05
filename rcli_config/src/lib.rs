#![allow(dead_code)]
use std::env::home_dir;
use std::fs::read_to_string;
use std::path::PathBuf;

use serde::Deserialize;

const CONFIG_PATH: &str = ".config/rcli/rcli.toml";

#[derive(Debug, Deserialize)]
pub struct Config {
    pub prem: PremConfig,
    pub default: DefaultConfig,
}

#[derive(Debug, Deserialize)]
pub struct PremConfig {
    pub api_key: String,
}

#[derive(Debug, Deserialize)]
pub struct DefaultConfig {
    pub api_key: String,
}

fn parse_config(config_path: PathBuf) -> Result<Config, Box<dyn std::error::Error>> {
    let text = read_to_string(config_path).expect("rcli.toml file doesn't exist!");
    let config: Config =
        toml::from_str(&text).expect("Config seems malformed, not compatable TOML format.");
    Ok(config)
}

pub fn get_rcli_config() -> Result<Config, Box<dyn std::error::Error>> {
    let home_dir: Option<PathBuf> = home_dir();
    match home_dir {
        Some(mut path) => {
            path.push(CONFIG_PATH);
            parse_config(path)
        }
        None => panic!("Problem finding HOME environment"),
    }
}
