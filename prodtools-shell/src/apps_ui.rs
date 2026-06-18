use board::BoardDisplay;

use crate::draw::{clear_screen, draw_text_medium, draw_text_small, COLOR_ACCENT, COLOR_FG, COLOR_PGM, COLOR_PVW, HEADER_H};
use crate::header::{draw_header, HeaderState};

pub fn draw_timer_app(
    display: &mut BoardDisplay,
    header: &HeaderState,
    elapsed: &str,
    running: bool,
) {
    clear_screen(display);
    draw_header(display, header);
    let y = HEADER_H as i32 + 8;
    draw_text_medium(display, 8, y, "Production Timer", COLOR_ACCENT);
    draw_text_medium(display, 8, y + 24, elapsed, COLOR_FG);
    let status = if running { "RUN" } else { "STOP" };
    draw_text_small(display, 8, y + 48, status, COLOR_FG);
    draw_text_small(display, 8, y + 72, "Space start/stop", COLOR_FG);
    draw_text_small(display, 8, y + 84, "Bksp reset", COLOR_FG);
}

pub fn draw_vmix_app(
    display: &mut BoardDisplay,
    header: &HeaderState,
    ip: &str,
    connected: bool,
    tally_line: &str,
    acts_line: &str,
) {
    clear_screen(display);
    draw_header(display, header);
    let y = HEADER_H as i32 + 4;
    let mut title = heapless::String::<48>::new();
    let _ = core::fmt::write(
        &mut title,
        format_args!(
            "vMix {} {}",
            ip,
            if connected { "OK" } else { "--" }
        ),
    );
    draw_text_small(display, 4, y, title.as_str(), COLOR_ACCENT);
    draw_text_small(display, 4, y + 14, tally_line, COLOR_PGM);
    draw_text_small(display, 4, y + 26, acts_line, COLOR_PVW);
    draw_text_small(display, 4, y + 100, "c=cut r=reconn", COLOR_FG);
}

pub fn draw_atem_app(
    display: &mut BoardDisplay,
    header: &HeaderState,
    ip: &str,
    connected: bool,
    me_lines: &[&str],
    stub: bool,
) {
    clear_screen(display);
    draw_header(display, header);
    let y = HEADER_H as i32 + 4;
    if stub {
        draw_text_medium(display, 8, y + 20, "ATEM", COLOR_ACCENT);
        draw_text_small(display, 8, y + 44, "Coming soon", COLOR_FG);
        return;
    }
    let mut title = heapless::String::<48>::new();
    let _ = core::fmt::write(
        &mut title,
        format_args!(
            "ATEM {} {}",
            ip,
            if connected { "OK" } else { "--" }
        ),
    );
    draw_text_small(display, 4, y, title.as_str(), COLOR_ACCENT);
    for (i, line) in me_lines.iter().take(4).enumerate() {
        draw_text_small(display, 4, y + 16 + (i as i32 * 12), line, COLOR_FG);
    }
}

pub fn draw_settings_app(
    display: &mut BoardDisplay,
    header: &HeaderState,
    ssid: &str,
    editing_password: bool,
    cursor_line: &str,
) {
    clear_screen(display);
    draw_header(display, header);
    let y = HEADER_H as i32 + 4;
    draw_text_medium(display, 8, y, "Settings / WiFi", COLOR_ACCENT);
    draw_text_small(display, 8, y + 20, "SSID:", COLOR_FG);
    draw_text_small(display, 48, y + 20, ssid, COLOR_ACCENT);
    let pw_label = if editing_password { "PASS*:" } else { "PASS:" };
    draw_text_small(display, 8, y + 36, pw_label, COLOR_FG);
    draw_text_small(display, 8, y + 52, cursor_line, COLOR_FG);
    draw_text_small(display, 8, y + 80, "Enter save  Esc back", COLOR_FG);
}
