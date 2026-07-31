use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct DailyStatDto {
    pub date: String,
    pub total_seconds: i64,
    pub apps: Vec<AppUsageDto>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AppUsageDto {
    pub name: String,
    pub seconds: i64,
}
