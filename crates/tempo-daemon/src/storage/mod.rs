use std::path::PathBuf;

use anyhow::{Result, anyhow};
use sqlx::{
    SqlitePool,
    sqlite::SqlitePoolOptions,
    types::chrono::{DateTime, Local},
};
use tempo_core::ActivityRecord;

use crate::storage::schema::ActivityRow;

pub mod schema;

#[derive(Clone)]
pub struct Storage {
    pool: SqlitePool,
}

impl Storage {
    pub async fn new() -> Result<Self> {
        let path = database_path()?;
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        let url = format!("sqlite://{}", path.display());
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect(&url)
            .await?;
        let storage = Self { pool };
        storage.init().await?;
        Ok(storage)
    }

    async fn init(&self) -> Result<()> {
        sqlx::migrate!("./migrations").run(&self.pool).await?;
        Ok(())
    }

    pub async fn save_activity(&self, record: &ActivityRecord) -> Result<()> {
        let duration = record.duration_seconds();
        sqlx::query!(
            r#"
            INSERT INTO activity_records(app_name, title, start_time, end_time, duration)
            VALUES (?, ?, ?, ?, ?)
            "#,
            record.app.name,
            record.app.title,
            record.start.to_rfc3339(),
            record.end.to_rfc3339(),
            duration,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn query_activity(
        &self,
        start: DateTime<Local>,
        end: DateTime<Local>,
    ) -> Result<Vec<ActivityRecord>> {
        let rows = sqlx::query_as!(
            ActivityRow,
            r#"
            SELECT app_name, title, start_time, end_time, duration
            FROM activity_records
            WHERE start_time >= ? AND end_time <= ?
            ORDER BY start_time ASC
            "#,
            start.timestamp(),
            end.timestamp()
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(Into::into).collect())
    }
}

/// Windows: C:\Users\xxx\AppData\Roaming\Tempo\tempo.db
/// Linux: ~/.local/share/Tempo/tempo.db
fn database_path() -> Result<PathBuf> {
    let dirs = directories::ProjectDirs::from("", "", "Tempo")
        .ok_or_else(|| anyhow!("cannot find data directory"))?;
    Ok(dirs.data_dir().join("tempo.db"))
}
