#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::client::LinuxIpcClient as PlatformIpcClient;
#[cfg(target_os = "windows")]
pub use windows::client::WindowsIpcClient as PlatformIpcClient;

// IPC Server — implemented in Phase 4
#[cfg(target_os = "linux")]
pub use linux::server::LinuxIpcServer as PlatformIpcServer;
#[cfg(target_os = "windows")]
pub use windows::server::WindowsIpcServer as PlatformIpcServer;
