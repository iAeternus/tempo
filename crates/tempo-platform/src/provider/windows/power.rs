use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

use tempo_core::{PowerEvent, PowerEventProvider};

pub struct WindowsPowerEventProvider {
    events: Arc<Mutex<VecDeque<PowerEvent>>>,
}

impl WindowsPowerEventProvider {
    pub fn new() -> Self {
        Self {
            events: Arc::new(Mutex::new(VecDeque::new())),
        }
    }

    /// Windows消息回调入口，由Windows窗口过程调用
    #[allow(dead_code)]
    pub fn handle_power_message(&self, event: u32) {
        let power_event = match event {
            // PBT_APMSUSPEND
            0x0004 => Some(PowerEvent::Sleep),

            // PBT_APMRESUMEAUTOMATIC
            0x0012 => Some(PowerEvent::Wake),

            // PBT_APMRESUMEUSER
            0x0007 => Some(PowerEvent::Wake),

            _ => None,
        };

        if let Some(event) = power_event {
            self.events.lock().unwrap().push_back(event);
        }
    }
}

impl PowerEventProvider for WindowsPowerEventProvider {
    fn poll_event(&mut self) -> Option<PowerEvent> {
        self.events.lock().unwrap().pop_front()
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use tempo_core::{PowerEvent, PowerEventProvider};

    #[test]
    fn test_sleep_event() {
        let mut provider = WindowsPowerEventProvider::new();
        provider.handle_power_message(0x0004);
        let event = provider.poll_event();
        assert_eq!(event, Some(PowerEvent::Sleep));
    }

    #[test]
    fn test_wake_event() {
        let mut provider = WindowsPowerEventProvider::new();
        provider.handle_power_message(0x0012);
        assert_eq!(provider.poll_event(), Some(PowerEvent::Wake));
        provider.handle_power_message(0x0007);
        assert_eq!(provider.poll_event(), Some(PowerEvent::Wake));
    }

    #[test]
    fn test_unknown_event_ignored() {
        let mut provider = WindowsPowerEventProvider::new();
        provider.handle_power_message(9999);
        assert_eq!(provider.poll_event(), None);
    }

    #[test]
    fn test_event_queue_order() {
        let mut provider = WindowsPowerEventProvider::new();
        provider.handle_power_message(0x0004);
        provider.handle_power_message(0x0012);
        provider.handle_power_message(0x0004);

        assert_eq!(provider.poll_event(), Some(PowerEvent::Sleep));
        assert_eq!(provider.poll_event(), Some(PowerEvent::Wake));
        assert_eq!(provider.poll_event(), Some(PowerEvent::Sleep));
        assert_eq!(provider.poll_event(), None);
    }
}
