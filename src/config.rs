use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use tracing::{debug, info};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub refresh_rate: u64,
    pub duckdns_token: String,
    pub duckdns_url: String,
    pub domains: Vec<String>,
}

static CONFIG: OnceLock<Config> = OnceLock::new();

pub fn get_config() -> &'static Config {
    CONFIG.get_or_init(|| Config::load_from_file())
}

impl Config {
    // pub fn new() -> Self {
    //     Self {
    //         refresh_rate: 3600,
    //         duckdns_token: String::new(),
    //         domains: Vec::new(),
    //         duckdns_url: String::new(),
    //     }
    // }

    pub fn load_from_file() -> Self {
        let config_path = if std::path::Path::new("config.toml").exists() {
            "config.toml"
        } else if std::path::Path::new("/etc/duckdns/config.toml").exists() {
            "/etc/duckdns/config.toml"
        } else {
            "/etc/duckdns"
        };
        let config = std::fs::read_to_string(config_path).unwrap();
        info!("Config loaded from file: {}", config_path);
        debug!("Cofig: {}", config);
        toml::from_str(&config).unwrap()
    }
}

#[cfg(test)]
mod tests {
    #[cfg(test)]
    use super::*;

    #[cfg(test)]
    fn init_tracing() {
        tracing_subscriber::fmt::SubscriberBuilder::default()
            .with_target(true)
            .with_max_level(tracing::Level::DEBUG)
            .with_thread_ids(true)
            .with_thread_names(true)
            .with_ansi(true)
            .with_writer(std::io::stdout)
            .init();
    }
    #[test]
    fn test_load_config() {
        init_tracing();

        let config = Config::load_from_file();
        debug!("config: {:#?}", config);
        assert_eq!(config.refresh_rate, 3600);
    }
}
