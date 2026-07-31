use std::collections::HashMap;

use anyhow::Result;
use chrono::{DateTime, Duration, Local, NaiveDate};
use tempo_core::ActivityRecord;

use crate::{storage::Storage, utils};

#[allow(dead_code)]
#[derive(Debug)]
pub struct AppUsage {
    pub app_name: String,
    /// 秒
    pub duration: i64,
    /// 百分比
    pub percentage: f64,
}

#[allow(dead_code)]
#[derive(Debug)]
pub struct HourUsage {
    /// 0-23
    pub hour: u32,
    /// 秒
    pub duration: u32,
}

#[allow(dead_code)]
#[derive(Debug)]
pub struct DailyStat {
    pub date: NaiveDate,
    /// 当天总秒数
    pub total_seconds: i64,
    /// 软件排行
    pub apps: Vec<AppUsage>,
    /// 小时分布
    pub histogram: Vec<HourUsage>,
}

pub struct StatService {
    storage: Storage,
}

#[allow(dead_code)]
impl StatService {
    pub fn new(storage: Storage) -> Self {
        Self { storage }
    }

    /// 今日统计
    pub async fn today(&self) -> Result<DailyStat> {
        let now = Local::now();
        self.calculate(utils::day_start(now.date_naive()), now)
            .await
    }

    /// 最近7天
    pub async fn last_7_days(&self) -> Result<Vec<DailyStat>> {
        let today = utils::today();
        let mut result = Vec::with_capacity(7);
        for offset in (0..7).rev() {
            let date = today - Duration::days(offset);
            result.push(
                self.calculate(utils::day_start(date), utils::day_end(date))
                    .await?,
            );
        }
        Ok(result)
    }

    async fn calculate(&self, start: DateTime<Local>, end: DateTime<Local>) -> Result<DailyStat> {
        let records = self.storage.query_activity(start, end).await?;
        let total_seconds = records.iter().map(|r| r.duration_seconds()).sum();
        let apps = Self::group_apps(&records, total_seconds);
        let histogram = Self::build_histogram(&records);
        Ok(DailyStat {
            date: start.date_naive(),
            total_seconds,
            apps,
            histogram,
        })
    }

    fn group_apps(records: &[ActivityRecord], total: i64) -> Vec<AppUsage> {
        let mut map = HashMap::new();

        for record in records {
            *map.entry(record.app.name.clone()).or_insert(0) += record.duration_seconds();
        }

        let mut result = map
            .into_iter()
            .map(|(name, duration)| AppUsage {
                app_name: name,
                duration,
                percentage: if total == 0 {
                    0.0
                } else {
                    duration as f64 / total as f64 * 100.0
                },
            })
            .collect::<Vec<_>>();

        result.sort_by(|a, b| b.duration.cmp(&a.duration));
        result
    }

    pub fn build_histogram(records: &[ActivityRecord]) -> Vec<HourUsage> {
        let mut hours = [0i64; 24];

        for record in records {
            for (hour, seconds) in utils::split_by_hour(record.start, record.end) {
                hours[hour] += seconds;
            }
        }

        hours
            .into_iter()
            .enumerate()
            .map(|(hour, duration)| HourUsage {
                hour: hour as u32,
                duration: duration as u32,
            })
            .collect()
    }
}
