use sqlx::{Pool, Postgres, postgres::PgPoolOptions, query};
use std::{env, fmt::Display};

pub type DbPool = Pool<Postgres>;

pub async fn init_db() -> Result<DbPool, sqlx::Error> {
    dotenvy::from_path(std::path::Path::new("../.env")).ok();

    let database_url =
        env::var("DATABASE_URL").expect("DATABASE_URL should be defined in the .env file");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(std::time::Duration::from_secs(5))
        .connect(&database_url)
        .await?;

    println!("Connected to PostgreSQL");
    Ok(pool)
}

pub async fn add_user(pubkey: String, db: &DbPool) -> Result<DbResults, DbErrors> {
    match query!(
        r#"
        INSERT INTO users (pubkey)
        VALUES ($1)
        "#,
        pubkey
    )
    .execute(db)
    .await
    {
        Ok(_e) => Ok(DbResults::UserCreated(pubkey)),
        Err(_e) => Err(DbErrors::UserAlreadyExists(pubkey)),
    }
}

#[derive(Debug)]
pub enum DbErrors {
    UserAlreadyExists(String),
}

impl Display for DbErrors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UserAlreadyExists(pubkey) => write!(f, "User {} already exists", pubkey),
        }
    }
}

#[derive(Debug)]
pub enum DbResults {
    UserCreated(String),
}

impl Display for DbResults {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UserCreated(pubkey) => write!(f, "User {} added", pubkey),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_init_db() {
        init_db().await.ok();
    }
}
