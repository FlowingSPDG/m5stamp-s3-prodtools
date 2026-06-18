use embassy_time::{Duration, Timer};

use crate::net::atem_task::{atem_enter, atem_exit};
use crate::state::{with_atem_ui_mut, with_settings};

pub struct AtemApp;

impl AtemApp {
    pub fn on_enter() {
        atem_enter();
    }

    pub fn on_exit() {
        atem_exit();
    }

    pub async fn tick(_key: Option<char>) {
        Timer::after(Duration::from_millis(50)).await;
    }

    pub fn ui_snapshot() -> (heapless::String<16>, bool, bool, u16, u16) {
        with_atem_ui_mut(|ui| {
            let ip = with_settings(|settings| settings.atem.display());
            (ip, ui.connected, ui.stub, ui.me0_pgm, ui.me0_pvw)
        })
    }
}
