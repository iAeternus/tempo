use std::os::windows::io::AsRawHandle;

use tempo_core::{ActivityProvider, AppRecord};
use windows::Win32::{
    Foundation::HANDLE,
    System::{
        ProcessStatus::GetModuleBaseNameW,
        SystemInformation::GetTickCount,
        Threading::{OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ},
    },
    UI::{
        Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
        WindowsAndMessaging::{GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId},
    },
};

use crate::provider::windows::handle::ProcessHandle;

pub struct WindowsActivityProvider;

impl WindowsActivityProvider {
    pub fn new() -> Self {
        Self
    }
}

impl ActivityProvider for WindowsActivityProvider {
    fn current_application(&self) -> Option<AppRecord> {
        unsafe {
            // 获取窗口句柄
            let hwnd = GetForegroundWindow();
            if hwnd.0.is_null() {
                return None;
            }

            // 获取窗口标题
            let mut title = [0u16; 512];
            let title_len = GetWindowTextW(hwnd, &mut title);
            let title = String::from_utf16_lossy(&title[..title_len as usize]);

            // 获取窗口所属进程pid
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid == 0 {
                return None;
            }

            // 打开进程
            let raw_handle =
                OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, pid).ok()?;
            let process = ProcessHandle::new(raw_handle)?;

            // 获取进程名称
            let mut name = [0u16; 260];
            let name_len = GetModuleBaseNameW(HANDLE(process.as_raw_handle()), None, &mut name);
            if name_len == 0 {
                return None;
            }
            let name = String::from_utf16_lossy(&name[..name_len as usize]);

            Some(AppRecord::new(name, title))
        }
    }

    fn idle_seconds(&self) -> u64 {
        unsafe {
            let mut info = LASTINPUTINFO {
                cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
                dwTime: 0,
            };

            if !GetLastInputInfo(&mut info).as_bool() {
                return 0;
            }

            let now = GetTickCount();
            let idle_ms = now.wrapping_sub(info.dwTime);

            idle_ms as u64 / 1000
        }
    }
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::*;

    #[test]
    fn test_current_application() {
        let provider = WindowsActivityProvider;
        let app = provider.current_application();
        assert!(app.is_some());
        let app = app.unwrap();
        println!("process={}, title={}", app.name, app.title);
    }

    // Start-Sleep -Seconds 10; cargo test -- --nocapture
    #[test]
    fn test_idle_seconds() {
        let provider = WindowsActivityProvider;
        let idle = provider.idle_seconds();
        println!("idle={} seconds", idle);
        assert!(idle < 86400);
    }
}
