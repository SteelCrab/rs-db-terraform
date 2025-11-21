use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing::{info, Level};
use tracing_subscriber;

mod db;
mod config;

#[derive(Parser)]
#[command(name = "rs-db-terraform")]
#[command(about = "A database management tool with Terraform integration", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Connect to database and run health check
    HealthCheck {
        /// Database type (postgres, mysql, sqlite)
        #[arg(short, long, default_value = "postgres")]
        db_type: String,
    },
    /// Initialize database schema
    InitSchema {
        /// Database type (postgres, mysql, sqlite)
        #[arg(short, long, default_value = "postgres")]
        db_type: String,
    },
    /// List all tables in the database
    ListTables {
        /// Database type (postgres, mysql, sqlite)
        #[arg(short, long, default_value = "postgres")]
        db_type: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    // Load environment variables
    dotenv::dotenv().ok();

    info!("Starting rs-db-terraform application");

    let cli = Cli::parse();

    match cli.command {
        Commands::HealthCheck { db_type } => {
            info!("Running health check for {} database", db_type);
            db::health_check(&db_type).await?;
            info!("Health check completed successfully");
        }
        Commands::InitSchema { db_type } => {
            info!("Initializing schema for {} database", db_type);
            db::init_schema(&db_type).await?;
            info!("Schema initialized successfully");
        }
        Commands::ListTables { db_type } => {
            info!("Listing tables for {} database", db_type);
            let tables = db::list_tables(&db_type).await?;
            println!("\nTables in database:");
            for table in tables {
                println!("  - {}", table);
            }
        }
    }

    Ok(())
}
