use sqlx::types::chrono::{DateTime, Local};
use tempo_core::{ActivityRecord, AppRecord};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ActivityRow {
    pub app_name: String,
    pub title: String,
    pub start_time: i64,
    pub end_time: i64,
    pub duration: i64,
}

impl From<ActivityRow> for ActivityRecord {
    fn from(row: ActivityRow) -> Self {
        Self {
            app: AppRecord::new(row.app_name, row.title),
            start: parse_time(row.start_time),
            end: parse_time(row.end_time),
        }
    }
}

fn parse_time(value: i64) -> DateTime<Local> {
    DateTime::from_timestamp(value, 0)
        .unwrap_or_else(|| {
            tracing::warn!(
                timestamp = value,
                "timestamp out of valid range, using epoch"
            );
            DateTime::UNIX_EPOCH
        })
        .with_timezone(&Local)
}
