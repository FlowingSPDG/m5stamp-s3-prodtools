use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::signal::Signal;
use esp_hal::gpio::{Input, InputConfig, Level, Pull};

pub static HOME_SIGNAL: Signal<CriticalSectionRawMutex, ()> = Signal::new();

pub struct HomeButton {
    pin: Input<'static>,
    debounce_until_ms: u64,
    armed: bool,
}

impl HomeButton {
    pub fn new(pin: impl esp_hal::gpio::InputPin + 'static, boot_grace_ms: u64) -> Self {
        let pin = Input::new(pin, InputConfig::default().with_pull(Pull::Up));
        Self {
            pin,
            debounce_until_ms: boot_grace_ms,
            armed: false,
        }
    }

    pub fn tick(&mut self, now_ms: u64) {
        if now_ms < self.debounce_until_ms {
            return;
        }
        let pressed = self.pin.level() == Level::Low;
        if pressed && !self.armed {
            self.armed = true;
            HOME_SIGNAL.signal(());
        } else if !pressed {
            self.armed = false;
        }
    }
}
