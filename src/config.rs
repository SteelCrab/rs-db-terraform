use anyhow::{anyhow, Result};
use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub postgres_url: String,
    pub mysql_url: String,
    pub sqlite_url: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        Ok(Config {
            postgres_url: env::var("POSTGRES_URL")
                .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost:5432/testdb".to_string()),
            mysql_url: env::var("MYSQL_URL")
                .unwrap_or_else(|_| "mysql://root:root@localhost:3306/testdb".to_string()),
            sqlite_url: env::var("SQLITE_URL")
                .unwrap_or_else(|_| "sqlite://data/test.db".to_string()),
        })
    }
}
