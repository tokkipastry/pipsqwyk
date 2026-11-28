use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Config {
    server_name: String,
    database: String,
    root_password: String,
}

impl Config {
    pub(crate) fn database(&self) -> &str {
        &self.database
    }

    pub(crate) fn root_password(&self) -> &str {
        &self.root_password
    }
}

impl Config {
    pub fn new() -> Self {
        #[cfg(not(debug_assertions))]
        let config = std::fs::read_to_string("/etc/sqker/config.toml").unwrap();
        #[cfg(debug_assertions)]
        let config = std::fs::read_to_string("./config.toml").unwrap();

        toml::from_str(&config).unwrap()
    }
}
