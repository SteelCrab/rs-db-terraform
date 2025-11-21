use anyhow::{anyhow, Result};
use sqlx::{Pool, Postgres, MySql, Sqlite, Row};
use tracing::info;

use crate::config::Config;

pub async fn health_check(db_type: &str) -> Result<()> {
    match db_type {
        "postgres" => {
            let config = Config::from_env()?;
            let pool = sqlx::postgres::PgPoolOptions::new()
                .max_connections(5)
                .connect(&config.postgres_url)
                .await?;

            let row: (i32,) = sqlx::query_as("SELECT 1")
                .fetch_one(&pool)
                .await?;

            info!("PostgreSQL connection successful, result: {}", row.0);
        }
        "mysql" => {
            let config = Config::from_env()?;
            let pool = sqlx::mysql::MySqlPoolOptions::new()
                .max_connections(5)
                .connect(&config.mysql_url)
                .await?;

            let row: (i32,) = sqlx::query_as("SELECT 1")
                .fetch_one(&pool)
                .await?;

            info!("MySQL connection successful, result: {}", row.0);
        }
        "sqlite" => {
            let config = Config::from_env()?;
            let pool = sqlx::sqlite::SqlitePoolOptions::new()
                .max_connections(5)
                .connect(&config.sqlite_url)
                .await?;

            let row: (i32,) = sqlx::query_as("SELECT 1")
                .fetch_one(&pool)
                .await?;

            info!("SQLite connection successful, result: {}", row.0);
        }
        _ => return Err(anyhow!("Unsupported database type: {}", db_type)),
    }

    Ok(())
}

pub async fn init_schema(db_type: &str) -> Result<()> {
    match db_type {
        "postgres" => {
            let config = Config::from_env()?;
            let pool = sqlx::postgres::PgPoolOptions::new()
                .max_connections(5)
                .connect(&config.postgres_url)
                .await?;

            sqlx::query(
                r#"
                CREATE TABLE IF NOT EXISTS users (
                    id SERIAL PRIMARY KEY,
                    username VARCHAR(255) NOT NULL UNIQUE,
                    email VARCHAR(255) NOT NULL UNIQUE,
                    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
                )
                "#,
            )
            .execute(&pool)
            .await?;

            info!("PostgreSQL schema initialized");
        }
        "mysql" => {
            let config = Config::from_env()?;
            let pool = sqlx::mysql::MySqlPoolOptions::new()
                .max_connections(5)
                .connect(&config.mysql_url)
                .await?;

            sqlx::query(
                r#"
                CREATE TABLE IF NOT EXISTS users (
                    id INT AUTO_INCREMENT PRIMARY KEY,
                    username VARCHAR(255) NOT NULL UNIQUE,
                    email VARCHAR(255) NOT NULL UNIQUE,
                    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
                )
                "#,
            )
            .execute(&pool)
            .await?;

            info!("MySQL schema initialized");
        }
        "sqlite" => {
            let config = Config::from_env()?;
            let pool = sqlx::sqlite::SqlitePoolOptions::new()
                .max_connections(5)
                .connect(&config.sqlite_url)
                .await?;

            sqlx::query(
                r#"
                CREATE TABLE IF NOT EXISTS users (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    username TEXT NOT NULL UNIQUE,
                    email TEXT NOT NULL UNIQUE,
                    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
                )
                "#,
            )
            .execute(&pool)
            .await?;

            info!("SQLite schema initialized");
        }
        _ => return Err(anyhow!("Unsupported database type: {}", db_type)),
    }

    Ok(())
}

pub async fn list_tables(db_type: &str) -> Result<Vec<String>> {
    let mut tables = Vec::new();

    match db_type {
        "postgres" => {
            let config = Config::from_env()?;
            let pool = sqlx::postgres::PgPoolOptions::new()
                .max_connections(5)
                .connect(&config.postgres_url)
                .await?;

            let rows = sqlx::query(
                "SELECT table_name FROM information_schema.tables WHERE table_schema = 'public'"
            )
            .fetch_all(&pool)
            .await?;

            for row in rows {
                tables.push(row.try_get::<String, _>("table_name")?);
            }
        }
        "mysql" => {
            let config = Config::from_env()?;
            let pool = sqlx::mysql::MySqlPoolOptions::new()
                .max_connections(5)
                .connect(&config.mysql_url)
                .await?;

            let rows = sqlx::query("SHOW TABLES")
                .fetch_all(&pool)
                .await?;

            for row in rows {
                tables.push(row.try_get::<String, _>(0)?);
            }
        }
        "sqlite" => {
            let config = Config::from_env()?;
            let pool = sqlx::sqlite::SqlitePoolOptions::new()
                .max_connections(5)
                .connect(&config.sqlite_url)
                .await?;

            let rows = sqlx::query(
                "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'"
            )
            .fetch_all(&pool)
            .await?;

            for row in rows {
                tables.push(row.try_get::<String, _>("name")?);
            }
        }
        _ => return Err(anyhow!("Unsupported database type: {}", db_type)),
    }

    Ok(tables)
}
