use serde::{Deserialize, Serialize};

use crate::dto::DailyStatDto;

#[derive(Debug, Serialize, Deserialize)]
pub enum Response {
    Ok(ResponseData),
    Err(String),
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ResponseData {
    Today(DailyStatDto),
    Pong,
    Empty,
}
