use sqlx::{sqlite::SqlitePool, SqliteConnection, Connection};
use std::path::Path;
use anyhow::Result;
use tracing::info;

pub struct Database {
    pub pool: SqlitePool,
}

impl Database {
    pub async fn new(database_url: &str) -> Result<Self> {
        // Create database file and parent directories if they don't exist
        if database_url.starts_with("sqlite:") {
            let path_str = database_url.strip_prefix("sqlite://").unwrap_or(database_url);
            let path = Path::new(path_str);
            if let Some(parent) = path.parent() {
                if !parent.exists() {
                     std::fs::create_dir_all(parent)?;
                }
            }
            
            if !path.exists() {
                std::fs::File::create(path)?;
            }
        }

        // Create connection pool
        let pool = SqlitePool::connect(database_url).await?;
        
        info!("✅ Database connected: {}", database_url);
        
        Ok(Database { pool })
    }

    pub async fn run_migrations(&self) -> Result<()> {
        info!("🔄 Running database migrations...");
        
        // Read migration file
        let migration_sql = include_str!("../../migrations/001_initial_schema.sql");
        
        // Execute migration
        sqlx::raw_sql(migration_sql)
            .execute(&self.pool)
            .await?;
        
        info!("✅ Migrations completed");
        
        Ok(())
    }

    pub async fn check_health(&self) -> Result<bool> {
        let result: (i32,) = sqlx::query_as("SELECT 1")
            .fetch_one(&self.pool)
            .await?;
        
        Ok(result.0 == 1)
    }
}

// Models
#[derive(Debug, sqlx::FromRow)]
pub struct LibraryItem {
    pub id: String,
    pub r#type: String,
    pub name: String,
    pub poster: Option<String>,
    pub background: Option<String>,
    pub imdb_id: Option<String>,
    pub tmdb_id: Option<i32>,
    pub watched: bool,
    pub times_watched: i32,
    pub overall_time_watched: i32,
    pub last_watched_at: Option<String>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct MediaFile {
    pub id: i32,
    pub file_path: String,
    pub file_size: Option<i64>,
    pub media_type: Option<String>,
    pub title: Option<String>,
    pub year: Option<i32>,
    pub season: Option<i32>,
    pub episode: Option<i32>,
    pub tmdb_id: Option<i32>,
    pub imdb_id: Option<String>,
    pub scanned: bool,
    pub metadata_fetched: bool,
}

#[derive(Debug, sqlx::FromRow)]
pub struct WatchProgress {
    pub id: i32,
    pub library_id: String,
    pub video_id: String,
    pub position: i32,
    pub duration: i32,
}
