use board::BoardDisplay;

use crate::draw::{clear_screen, draw_text_medium, draw_text_small, COLOR_ACCENT, COLOR_FG, CONTENT_H, HEADER_H};
use crate::header::{draw_header, HeaderState};

pub fn draw_menu(display: &mut BoardDisplay, header: &HeaderState) {
    clear_screen(display);
    draw_header(display, header);
    let y0 = HEADER_H as i32 + 4;
    draw_text_medium(display, 8, y0, "Production Tools", COLOR_ACCENT);
    draw_text_small(display, 8, y0 + 18, "1 Timer", COLOR_FG);
    draw_text_small(display, 8, y0 + 30, "2 vMix", COLOR_FG);
    draw_text_small(display, 8, y0 + 42, "3 ATEM", COLOR_FG);
    draw_text_small(display, 8, y0 + 54, "4 Settings", COLOR_FG);
    draw_text_small(
        display,
        8,
        HEADER_H as i32 + CONTENT_H as i32 - 12,
        "Home: G0",
        COLOR_FG,
    );
}
