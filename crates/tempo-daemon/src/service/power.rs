use tempo_core::PowerEventProvider;
use tempo_platform::provider::PlatformPowerProvider;

pub struct PowerService {
    provider: PlatformPowerProvider,
}

impl PowerService {
    pub fn new() -> Self {
        Self {
            provider: PlatformPowerProvider::new(),
        }
    }

    pub fn poll(&mut self) {
        while let Some(event) = self.provider.poll_event() {
            tracing::info!(?event, "power event");
        }
    }
}
