use tempo_core::Tracker;
use tempo_platform::provider::PlatformActivityProvider;
use tracing::info;

pub struct ActivityService {
    tracker: Tracker<PlatformActivityProvider>,
}

impl ActivityService {
    pub fn new() -> Self {
        let provider = PlatformActivityProvider::new();

        Self {
            tracker: Tracker::new(provider),
        }
    }

    pub fn tick(&mut self) {
        if let Some(record) = self.tracker.tick() {
            info!(?record, "activity changed");
        }
    }
}
