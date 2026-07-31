use tempo_core::{ActivityProvider, AppRecord, PowerEventProvider};

pub struct PlatformActivityProvider {
    inner: Box<dyn ActivityProvider>,
}

impl PlatformActivityProvider {
    pub fn new() -> Self {
        #[cfg(windows)]
        {
            use crate::provider::windows::activity::WindowsActivityProvider;

            Self {
                inner: Box::new(WindowsActivityProvider),
            }
        }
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
        #[cfg(windows)]
        {
            use crate::provider::windows::power::WindowsPowerEventProvider;

            Self {
                inner: Box::new(WindowsPowerEventProvider::new()),
            }
        }
    }
}

impl PowerEventProvider for PlatformPowerProvider {
    fn poll_event(&mut self) -> Option<tempo_core::PowerEvent> {
        self.inner.poll_event()
    }
}