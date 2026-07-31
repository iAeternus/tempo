use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub enum Request {
    /// 今日统计
    Today,

    /// 最近7天
    Last7Days,

    /// 当前状态
    Status,

    /// Ping
    Ping,
}
