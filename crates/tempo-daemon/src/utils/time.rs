use chrono::{DateTime, Duration, Local, NaiveDate, Timelike};

/// 获取某一天的开始时间
///
/// 例如:
/// 2026-07-31
/// =>
/// 2026-07-31 00:00:00 +08:00
///
/// # Panics
/// `and_hms_opt(0,0,0)` 对任意有效日期总是成功；
/// `LocalResult::unwrap()` 仅在 DST gap 恰好发生于午夜时 panic（极罕见）。
pub fn day_start(date: NaiveDate) -> DateTime<Local> {
    date.and_hms_opt(0, 0, 0)
        .expect("00:00:00 is always a valid clock time")
        .and_local_timezone(Local)
        .unwrap()
}

/// 获取某一天的结束时间
///
/// 返回下一天零点
///
/// 例如:
/// 2026-07-31
/// =>
/// 2026-08-01 00:00:00 +08:00
pub fn day_end(date: NaiveDate) -> DateTime<Local> {
    day_start(date) + Duration::days(1)
}

/// 获取当前日期
pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

/// 获取下一个小时整点
///
/// 例如:
/// 10:23:30 -> 11:00:00
/// 23:40:00 -> 次日00:00:00
///
/// # Panics
/// `and_hms_opt` 对 `hour∈[0,23]` 总是成功；
/// `LocalResult::unwrap()` 仅在 DST gap 恰好发生于整点时 panic（极罕见）。
pub fn next_hour(time: DateTime<Local>) -> DateTime<Local> {
    let hour_start = time
        .date_naive()
        .and_hms_opt(time.hour(), 0, 0)
        .expect("hour:min:sec with valid hour is always constructible")
        .and_local_timezone(Local)
        .unwrap();

    hour_start + Duration::hours(1)
}

/// 将一个时间段拆分到小时桶
///
/// 例如:
/// 09:30 - 11:20
/// =>
/// [
///     (9,1800),
///     (10,3600),
///     (11,1200)
/// ]
pub fn split_by_hour(start: DateTime<Local>, end: DateTime<Local>) -> Vec<(usize, i64)> {
    let mut result = vec![];
    let mut current = start;
    while current < end {
        let hour = current.hour() as usize;
        let boundary = next_hour(current);
        let segment_end = boundary.min(end);
        result.push((hour, (segment_end - current).num_seconds()));
        current = segment_end;
    }
    result
}

#[cfg(test)]
mod tests {

    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_split_by_hour() {
        let start = Local.with_ymd_and_hms(2026, 7, 31, 9, 30, 0).unwrap();
        let end = Local.with_ymd_and_hms(2026, 7, 31, 11, 20, 0).unwrap();
        let result = split_by_hour(start, end);
        assert_eq!(result, vec![(9, 1800), (10, 3600), (11, 1200)]);
    }
}
