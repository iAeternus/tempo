#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

// pub use platform::*;
#[cfg(target_os = "windows")]
pub use windows::activity::WindowsActivityProvider as PlatformActivityProvider;
#[cfg(target_os = "linux")]
pub use linux::activity::LinuxActivityProvider as PlatformActivityProvider;

#[cfg(target_os = "windows")]
pub use windows::power::WindowsPowerEventProvider as PlatformPowerProvider;
#[cfg(target_os = "linux")]
pub use linux::power::LinuxPowerEventProvider as PlatformPowerProvider;

