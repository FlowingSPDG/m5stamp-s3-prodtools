use board::BoardDisplay;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{PrimitiveStyle, Rectangle};

use crate::draw::{draw_text_small, COLOR_ACCENT, COLOR_FG, COLOR_HEADER, HEADER_H};

#[derive(Clone, Copy, Debug, Default)]
pub struct HeaderState {
    pub wifi_connected: bool,
    pub wifi_rssi: i8,
    pub battery_percent: u8,
    pub time_hms: [u8; 3],
}

impl HeaderState {
    pub fn wifi_bars(&self) -> u8 {
        if !self.wifi_connected {
            return 0;
        }
        match self.wifi_rssi {
            ..=-80 => 1,
            -79..=-70 => 2,
            -69..=-60 => 3,
            _ => 4,
        }
    }
}

pub fn draw_header(display: &mut BoardDisplay, state: &HeaderState) {
    Rectangle::new(Point::zero(), Size::new(240, HEADER_H))
        .into_styled(PrimitiveStyle::with_fill(COLOR_HEADER))
        .draw(display)
        .ok();

    let mut wifi = heapless::String::<12>::new();
    if state.wifi_connected {
        let bars = state.wifi_bars();
        let _ = core::fmt::write(&mut wifi, format_args!("WiFi{}", bars));
    } else {
        let _ = wifi.push_str("WiFi-");
    }
    draw_text_small(display, 2, 2, wifi.as_str(), COLOR_FG);

    let mut bat = heapless::String::<8>::new();
    let _ = core::fmt::write(&mut bat, format_args!("{}%", state.battery_percent));
    draw_text_small(display, 56, 2, bat.as_str(), COLOR_FG);

    let mut clock = heapless::String::<12>::new();
    let _ = core::fmt::write(
        &mut clock,
        format_args!(
            "{:02}:{:02}:{:02}",
            state.time_hms[0],
            state.time_hms[1],
            state.time_hms[2]
        ),
    );
    draw_text_small(display, 170, 2, clock.as_str(), COLOR_ACCENT);
}
