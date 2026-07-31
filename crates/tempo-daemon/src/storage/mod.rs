use std::path::PathBuf;

use anyhow::{Context, Result, anyhow};
use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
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
            tokio::fs::create_dir_all(parent).await.with_context(|| {
                format!("failed to create data directory: {}", parent.display())
            })?;
        }

        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(&path)
                    .create_if_missing(true),
            )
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
            record.start.timestamp(),
            record.end.timestamp(),
            duration,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn save_power_event(&self, event: tempo_core::PowerEvent) -> Result<()> {
        let event_str = match event {
            tempo_core::PowerEvent::Sleep => "sleep",
            tempo_core::PowerEvent::Wake => "wake",
        };
        sqlx::query!(
            "INSERT INTO power_events(event, time) VALUES (?, ?)",
            event_str,
            chrono::Local::now().timestamp(),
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
/// Linux:   ~/.local/share/Tempo/tempo.db
fn database_path() -> Result<PathBuf> {
    let dirs = directories::ProjectDirs::from("com.github.iAeternus", "Tempo", "Tempo")
        .ok_or_else(|| anyhow!("cannot determine system data directory (HOME not set?)"))?;
    Ok(dirs.data_dir().join("tempo.db"))
}
