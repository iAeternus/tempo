use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppRecord {
    pub name: String,
    pub title: String,
}

impl AppRecord {
    pub fn new(name: String, title: String) -> Self {
        Self { name, title }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityRecord {
    pub app: AppRecord,
    pub start: DateTime<Local>,
    pub end: DateTime<Local>,
}

impl ActivityRecord {
    pub fn new(app: AppRecord, start: DateTime<Local>, end: DateTime<Local>) -> Self {
        Self { app, start, end }
    }

    pub fn duration_seconds(&self) -> i64 {
        (self.end - self.start).num_seconds()
    }
}
