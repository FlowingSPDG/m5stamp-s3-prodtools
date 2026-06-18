use board::BoardDisplay;

use crate::draw::{draw_text_large, draw_text_medium, clear_screen, COLOR_ACCENT, COLOR_FG};

pub fn draw_splash(display: &mut BoardDisplay) {
    clear_screen(display);
    draw_text_large(display, 24, 40, "M5 PRODTOOLS", COLOR_ACCENT);
    draw_text_medium(display, 20, 80, "Press any key", COLOR_FG);
    draw_text_medium(display, 36, 96, "to continue", COLOR_FG);
}
