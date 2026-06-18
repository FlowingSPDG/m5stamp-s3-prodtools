use embassy_time::{Duration, Timer};

use crate::net::vmix_task::{queue_vmix_command, start_vmix_session, vmix_enter, vmix_exit};
use crate::state::{with_settings, with_vmix_ui};
use edge_studiocoast_vmix::commands;

pub struct VmixApp;

impl VmixApp {
    pub fn on_enter() {
        vmix_enter();
        start_vmix_session();
    }

    pub fn on_exit() {
        vmix_exit();
    }

    pub async fn tick(key: Option<char>) {
        if let Some(c) = key {
            match c {
                'c' => queue_vmix_command(commands::cut()),
                'r' => start_vmix_session(),
                '0'..='9' => {
                    let n = (c as u8 - b'0') as u16;
                    if n > 0 {
                        queue_vmix_command(commands::preview_input(n));
                    }
                }
                _ => {}
            }
        }
        Timer::after(Duration::from_millis(50)).await;
    }

    pub fn ui_snapshot() -> (
        heapless::String<16>,
        bool,
        heapless::String<128>,
        heapless::String<64>,
    ) {
        with_vmix_ui(|ui| {
            let ip = with_settings(|settings| settings.vmix.display());
            (
                ip,
                ui.connected,
                ui.tally_line.clone(),
                ui.acts_line.clone(),
            )
        })
    }
}
