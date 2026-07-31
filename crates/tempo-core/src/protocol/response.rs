use serde::{Deserialize, Serialize};

use crate::protocol::dto::{DailyStatDto, StatusDto};

#[derive(Debug, Serialize, Deserialize)]
pub enum Response {
    Ok(ResponseData),
    Err(String),
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ResponseData {
    Today(DailyStatDto),
    Last7Days(Vec<DailyStatDto>),
    Status(StatusDto),
    Pong,
}
