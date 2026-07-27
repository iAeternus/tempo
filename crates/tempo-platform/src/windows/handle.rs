use std::os::windows::io::{AsRawHandle, RawHandle};

use windows::Win32::Foundation::{CloseHandle, HANDLE};

/// 支持RAII的windows handle
pub struct ProcessHandle {
    handle: HANDLE,
}

impl ProcessHandle {
    pub fn new(handle: HANDLE) -> Option<Self> {
        if handle.is_invalid() {
            None
        } else {
            Some(Self { handle })
        }
    }
}

impl Drop for ProcessHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.handle);
        }
    }
}

impl AsRawHandle for ProcessHandle {
    fn as_raw_handle(&self) -> RawHandle {
        self.handle.0 as RawHandle
    }
}
