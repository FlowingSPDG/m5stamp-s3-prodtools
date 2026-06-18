use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_text::alignment::{HorizontalAlignment, VerticalAlignment};
use embedded_text::style::TextBoxStyleBuilder;
use embedded_text::TextBox;
use profont::{PROFONT_18_POINT, PROFONT_9_POINT};

use board::{BoardDisplay, DISPLAY_HEIGHT, DISPLAY_WIDTH};

pub const HEADER_H: u32 = 16;
pub const CONTENT_H: u32 = DISPLAY_HEIGHT as u32 - HEADER_H;

pub const COLOR_BG: Rgb565 = Rgb565::new(0, 0, 0);
pub const COLOR_FG: Rgb565 = Rgb565::new(31, 63, 31);
pub const COLOR_HEADER: Rgb565 = Rgb565::new(4, 8, 16);
pub const COLOR_ACCENT: Rgb565 = Rgb565::new(0, 31, 31);
pub const COLOR_WARN: Rgb565 = Rgb565::new(31, 16, 0);
pub const COLOR_PGM: Rgb565 = Rgb565::new(31, 0, 0);
pub const COLOR_PVW: Rgb565 = Rgb565::new(0, 31, 0);

pub fn clear_screen(display: &mut BoardDisplay) {
    display.clear(COLOR_BG).ok();
}

pub fn draw_text_small(
    display: &mut BoardDisplay,
    x: i32,
    y: i32,
    text: &str,
    color: Rgb565,
) {
    let area = embedded_graphics::primitives::Rectangle::new(
        Point::new(x, y),
        Size::new(DISPLAY_WIDTH as u32, 12),
    );
    let character_style = MonoTextStyle::new(&PROFONT_9_POINT, color);
    let textbox_style = TextBoxStyleBuilder::new()
        .alignment(HorizontalAlignment::Left)
        .vertical_alignment(VerticalAlignment::Top)
        .build();
    TextBox::with_textbox_style(text, area, character_style, textbox_style)
        .draw(display)
        .ok();
}

pub fn draw_text_large(
    display: &mut BoardDisplay,
    x: i32,
    y: i32,
    text: &str,
    color: Rgb565,
) {
    let style = MonoTextStyle::new(&PROFONT_18_POINT, color);
    embedded_graphics::text::Text::new(text, Point::new(x, y), style)
        .draw(display)
        .ok();
}

pub fn draw_text_medium(
    display: &mut BoardDisplay,
    x: i32,
    y: i32,
    text: &str,
    color: Rgb565,
) {
    let style = MonoTextStyle::new(&PROFONT_9_POINT, color);
    embedded_graphics::text::Text::new(text, Point::new(x, y), style)
        .draw(display)
        .ok();
}
