use tempo_core::{ActivityProvider, AppRecord, PowerEventProvider};

pub struct PlatformActivityProvider {
    inner: Box<dyn ActivityProvider>,
}

impl PlatformActivityProvider {
    pub fn new() -> Self {
        #[cfg(target_os = "windows")]
        {
            use crate::provider::windows::activity::WindowsActivityProvider;

            Self {
                inner: Box::new(WindowsActivityProvider),
            }
        }
        #[cfg(target_os = "linux")]
        {
            use crate::provider::linux::activity::LinuxActivityProvider;

            Self {
                inner: Box::new(LinuxActivityProvider::new()),
            }
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        {
            compile_error!("tempo-platform: unsupported target OS");
        }
    }
}

impl Default for PlatformActivityProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl ActivityProvider for PlatformActivityProvider {
    fn current_application(&self) -> Option<AppRecord> {
        self.inner.current_application()
    }

    fn idle_seconds(&self) -> u64 {
        self.inner.idle_seconds()
    }
}

pub struct PlatformPowerProvider {
    inner: Box<dyn PowerEventProvider>,
}

impl PlatformPowerProvider {
    pub fn new() -> Self {
        #[cfg(target_os = "windows")]
        {
            use crate::provider::windows::power::WindowsPowerEventProvider;

            Self {
                inner: Box::new(WindowsPowerEventProvider::new()),
            }
        }
        #[cfg(target_os = "linux")]
        {
            use crate::provider::linux::power::LinuxPowerEventProvider;

            Self {
                inner: Box::new(LinuxPowerEventProvider::new()),
            }
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        {
            compile_error!("tempo-platform: unsupported target OS");
        }
    }
}

impl Default for PlatformPowerProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl PowerEventProvider for PlatformPowerProvider {
    fn poll_event(&mut self) -> Option<tempo_core::PowerEvent> {
        self.inner.poll_event()
    }
}
