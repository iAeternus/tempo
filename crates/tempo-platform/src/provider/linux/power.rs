use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use tempo_core::{PowerEvent, PowerEventProvider};

/// Linux 电源事件检测器
///
/// 通过 `/proc/uptime` 的轮询检测系统挂起/恢复事件。
///
/// 原理：每次 poll 读取当前 uptime。若两次 poll 之间 uptime 增量远超轮询间隔
/// （>30s 而非正常的 5s），说明系统在此期间曾被挂起，返回 `PowerEvent::Wake`。
///
/// # 局限性
/// - 仅能检测"唤醒"事件，无法实时捕获"睡眠"事件
/// - 若系统在两次 poll 之间恰好挂起并恢复，可能漏检
///
/// # 未来增强
/// TODO: 通过 D-Bus systemd-logind `PrepareForSleep` 信号实现实时检测
pub struct LinuxPowerEventProvider {
    events: Arc<Mutex<VecDeque<PowerEvent>>>,
    last_uptime: f64,
}

impl LinuxPowerEventProvider {
    pub fn new() -> Self {
        Self {
            events: Arc::new(Mutex::new(VecDeque::new())),
            last_uptime: read_uptime().unwrap_or(0.0),
        }
    }
}

impl PowerEventProvider for LinuxPowerEventProvider {
    fn poll_event(&mut self) -> Option<PowerEvent> {
        // First check for externally pushed events (reserved for future D-Bus integration)
        if let Some(event) = self.events.lock().unwrap().pop_front() {
            return Some(event);
        }

        // Detect wake via uptime gap
        let current = read_uptime().unwrap_or(self.last_uptime);
        let diff = current - self.last_uptime;
        self.last_uptime = current;

        // Normal uptime increases ~5s between polls (5s interval).
        // If diff > 30s, the system must have been suspended.
        if diff > 30.0 {
            tracing::info!(
                uptime_gap = diff,
                "detected system wake (uptime gap > 30s)"
            );
            return Some(PowerEvent::Wake);
        }

        None
    }
}

/// 读取系统运行时间（秒）
fn read_uptime() -> Option<f64> {
    let content = std::fs::read_to_string("/proc/uptime").ok()?;
    content
        .split_whitespace()
        .next()?
        .parse::<f64>()
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_uptime() {
        // This test only runs on Linux
        if cfg!(target_os = "linux") {
            let uptime = read_uptime();
            assert!(uptime.is_some());
            assert!(uptime.unwrap() > 0.0);
        }
    }
}
