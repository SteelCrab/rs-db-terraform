use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPoolOptions;
use sqlx::{FromRow, PgPool};
use std::env;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, FromRow)]
struct User {
    id: Uuid,
    name: String,
    email: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
struct CreateUserRequest {
    name: String,
    email: String,
}

#[derive(Debug, Deserialize)]
struct UpdateUserRequest {
    name: Option<String>,
    email: Option<String>,
}

struct Database {
    pool: PgPool,
}

impl Database {
    async fn new(database_url: &str) -> Result<Self> {
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(database_url)
            .await?;

        Ok(Self { pool })
    }

    async fn init_schema(&self) -> Result<()> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS users (
                id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
                name VARCHAR(255) NOT NULL,
                email VARCHAR(255) NOT NULL UNIQUE,
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        println!("✓ Database schema initialized");
        Ok(())
    }

    async fn create_user(&self, req: CreateUserRequest) -> Result<User> {
        let user = sqlx::query_as::<_, User>(
            r#"
            INSERT INTO users (name, email)
            VALUES ($1, $2)
            RETURNING id, name, email, created_at, updated_at
            "#,
        )
        .bind(&req.name)
        .bind(&req.email)
        .fetch_one(&self.pool)
        .await?;

        println!("✓ User created: {} ({})", user.name, user.id);
        Ok(user)
    }

    async fn get_user(&self, id: Uuid) -> Result<Option<User>> {
        let user = sqlx::query_as::<_, User>(
            r#"
            SELECT id, name, email, created_at, updated_at
            FROM users
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        match &user {
            Some(u) => println!("✓ User found: {} ({})", u.name, u.id),
            None => println!("✗ User not found: {}", id),
        }

        Ok(user)
    }

    async fn list_users(&self) -> Result<Vec<User>> {
        let users = sqlx::query_as::<_, User>(
            r#"
            SELECT id, name, email, created_at, updated_at
            FROM users
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        println!("✓ Found {} users", users.len());
        Ok(users)
    }

    async fn update_user(&self, id: Uuid, req: UpdateUserRequest) -> Result<Option<User>> {
        let mut query = String::from("UPDATE users SET updated_at = NOW()");
        let mut params: Vec<String> = vec![];

        if let Some(name) = &req.name {
            params.push(name.clone());
            query.push_str(&format!(", name = ${}", params.len()));
        }

        if let Some(email) = &req.email {
            params.push(email.clone());
            query.push_str(&format!(", email = ${}", params.len()));
        }

        query.push_str(&format!(" WHERE id = ${}", params.len() + 1));
        query.push_str(" RETURNING id, name, email, created_at, updated_at");

        let mut sqlx_query = sqlx::query_as::<_, User>(&query);

        for param in params {
            sqlx_query = sqlx_query.bind(param);
        }
        sqlx_query = sqlx_query.bind(id);

        let user = sqlx_query.fetch_optional(&self.pool).await?;

        match &user {
            Some(u) => println!("✓ User updated: {} ({})", u.name, u.id),
            None => println!("✗ User not found: {}", id),
        }

        Ok(user)
    }

    async fn delete_user(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;

        let deleted = result.rows_affected() > 0;
        if deleted {
            println!("✓ User deleted: {}", id);
        } else {
            println!("✗ User not found: {}", id);
        }

        Ok(deleted)
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenv::dotenv().ok();

    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| {
            "postgres://postgres:postgres@localhost:5432/rdsdb".to_string()
        });

    println!("🚀 Connecting to database...");
    let db = Database::new(&database_url).await?;

    println!("🔧 Initializing schema...");
    db.init_schema().await?;

    println!("\n📝 CRUD Operations Demo:\n");

    println!("=== CREATE ===");
    let user1 = db
        .create_user(CreateUserRequest {
            name: "홍길동".to_string(),
            email: "hong@example.com".to_string(),
        })
        .await?;

    let user2 = db
        .create_user(CreateUserRequest {
            name: "김철수".to_string(),
            email: "kim@example.com".to_string(),
        })
        .await?;

    println!("\n=== READ (단건 조회) ===");
    db.get_user(user1.id).await?;

    println!("\n=== READ (전체 조회) ===");
    let users = db.list_users().await?;
    for user in &users {
        println!("  - {} ({}) - {}", user.name, user.email, user.id);
    }

    println!("\n=== UPDATE ===");
    db.update_user(
        user1.id,
        UpdateUserRequest {
            name: Some("홍길동(수정됨)".to_string()),
            email: None,
        },
    )
    .await?;

    println!("\n=== DELETE ===");
    db.delete_user(user2.id).await?;

    println!("\n=== 최종 사용자 목록 ===");
    let final_users = db.list_users().await?;
    for user in &final_users {
        println!("  - {} ({}) - {}", user.name, user.email, user.id);
    }

    println!("\n✅ All CRUD operations completed successfully!");

    Ok(())
}
