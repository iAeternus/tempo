use std::sync::Mutex;

use tempo_core::{ActivityProvider, AppRecord};
use x11rb::protocol::screensaver::ConnectionExt as _;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt};
use x11rb::rust_connection::RustConnection;

/// Linux 活动窗口检测器
///
/// 通过 X11 协议获取当前活跃窗口的进程名和标题，以及用户空闲时间。
/// 内部使用 `Mutex<RustConnection>` 以满足 `Send + Sync` 要求。
pub struct LinuxActivityProvider {
    conn: Mutex<RustConnection>,
    screen: usize,
    net_active_window: u32,
    net_wm_name: u32,
    net_wm_pid: u32,
}

impl LinuxActivityProvider {
    pub fn new() -> Self {
        let (conn, screen) =
            x11rb::connect(None).expect("Failed to connect to X11 display (DISPLAY not set?)");

        // Intern commonly used atoms
        let net_active_window = conn
            .intern_atom(false, b"_NET_ACTIVE_WINDOW")
            .expect("Failed to intern _NET_ACTIVE_WINDOW")
            .reply()
            .expect("Failed to get _NET_ACTIVE_WINDOW atom")
            .atom;

        let net_wm_name = conn
            .intern_atom(false, b"_NET_WM_NAME")
            .expect("Failed to intern _NET_WM_NAME")
            .reply()
            .expect("Failed to get _NET_WM_NAME atom")
            .atom;

        let net_wm_pid = conn
            .intern_atom(false, b"_NET_WM_PID")
            .expect("Failed to intern _NET_WM_PID")
            .reply()
            .expect("Failed to get _NET_WM_PID atom")
            .atom;

        Self {
            conn: Mutex::new(conn),
            screen,
            net_active_window,
            net_wm_name,
            net_wm_pid,
        }
    }
}

impl ActivityProvider for LinuxActivityProvider {
    fn current_application(&self) -> Option<AppRecord> {
        let conn = self.conn.lock().ok()?;
        let root = conn.setup().roots.get(self.screen)?.root;

        // 1. Get active window via _NET_ACTIVE_WINDOW
        let active = conn
            .get_property(
                false,
                root,
                self.net_active_window,
                AtomEnum::WINDOW,
                0,
                1,
            )
            .ok()?
            .reply()
            .ok()?;

        let window = if active.value.len() == 4 {
            let bytes: [u8; 4] = active.value[..4].try_into().ok()?;
            u32::from_ne_bytes(bytes)
        } else {
            return None;
        };

        if window == 0 {
            return None;
        }

        // 2. Get window title via _NET_WM_NAME (UTF-8), fallback to WM_NAME
        let title = conn
            .get_property(false, window, self.net_wm_name, AtomEnum::STRING, 0, 512)
            .ok()
            .and_then(|r| r.reply().ok())
            .map(|r| String::from_utf8_lossy(&r.value).to_string())
            .or_else(|| {
                // Fallback: WM_NAME
                conn.get_property(
                    false,
                    window,
                    AtomEnum::WM_NAME,
                    AtomEnum::STRING,
                    0,
                    512,
                )
                .ok()
                .and_then(|r| r.reply().ok())
                .map(|r| String::from_utf8_lossy(&r.value).to_string())
            })
            .unwrap_or_default();

        // 3. Get PID via _NET_WM_PID
        let pid = conn
            .get_property(false, window, self.net_wm_pid, AtomEnum::CARDINAL, 0, 1)
            .ok()
            .and_then(|r| r.reply().ok())
            .and_then(|r| {
                if r.value.len() >= 4 {
                    let bytes: [u8; 4] = r.value[..4].try_into().ok()?;
                    Some(u32::from_ne_bytes(bytes))
                } else {
                    None
                }
            });

        // 4. Get process name from /proc/<pid>/comm
        let name = pid
            .and_then(|p| {
                std::fs::read_to_string(format!("/proc/{}/comm", p)).ok()
            })
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "unknown".to_string());

        Some(AppRecord::new(name, title))
    }

    fn idle_seconds(&self) -> u64 {
        let conn = match self.conn.lock() {
            Ok(c) => c,
            Err(_) => return 0,
        };

        let info = match conn.screensaver_query_info(conn.setup().roots[0].root) {
            Ok(r) => match r.reply() {
                Ok(info) => info,
                Err(_) => return 0,
            },
            Err(_) => return 0,
        };

        // ms_since_user_input → seconds
        info.ms_since_user_input as u64 / 1000
    }
}
