use cardputer_adv_keyboard::KeyInput;
use embassy_time::{Duration, Timer};
use heapless::String;
use prodtools_storage::nvs;

use crate::state::{with_settings, with_settings_mut, WIFI_RECONNECT};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Ssid,
    Password,
}

pub struct SettingsApp {
    ssid: String<32>,
    password: String<64>,
    field: Field,
    status: String<32>,
}

impl SettingsApp {
    pub fn new() -> Self {
        with_settings(|settings| Self {
            ssid: settings.wifi.ssid.clone(),
            password: settings.wifi.password.clone(),
            field: Field::Ssid,
            status: String::new(),
        })
    }

    pub async fn tick(&mut self, key: Option<KeyInput>) {
        if let Some(input) = key {
            match input {
                KeyInput::Enter => self.save(),
                KeyInput::Tab => {
                    self.field = match self.field {
                        Field::Ssid => Field::Password,
                        Field::Password => Field::Ssid,
                    };
                }
                KeyInput::Char('\x1b') => {}
                KeyInput::Char(c) => self.push_char(c),
                KeyInput::Backspace => self.backspace(),
                _ => {}
            }
        }
        Timer::after(Duration::from_millis(50)).await;
    }

    fn push_char(&mut self, c: char) {
        match self.field {
            Field::Ssid => {
                let _ = self.ssid.push(c);
            }
            Field::Password => {
                let _ = self.password.push(c);
            }
        }
    }

    fn backspace(&mut self) {
        match self.field {
            Field::Ssid => {
                self.ssid.pop();
            }
            Field::Password => {
                self.password.pop();
            }
        }
    }

    fn save(&mut self) {
        with_settings_mut(|settings| {
            settings.wifi.ssid = self.ssid.clone();
            settings.wifi.password = self.password.clone();
            nvs::save(settings);
        });
        self.status.clear();
        let _ = self.status.push_str("Saved");
        WIFI_RECONNECT.store(true, core::sync::atomic::Ordering::Relaxed);
    }

    pub fn ssid(&self) -> &str {
        self.ssid.as_str()
    }

    pub fn editing_password(&self) -> bool {
        self.field == Field::Password
    }

    pub fn cursor_line(&self) -> String<32> {
        let mut line = String::new();
        match self.field {
            Field::Ssid => {
                let _ = line.push_str(self.ssid.as_str());
            }
            Field::Password => {
                for _ in self.password.chars() {
                    let _ = line.push('*');
                }
            }
        }
        if !self.status.is_empty() {
            line.clear();
            let _ = line.push_str(self.status.as_str());
        }
        line
    }
}

impl Default for SettingsApp {
    fn default() -> Self {
        Self::new()
    }
}
