//! Cardputer ADV pin map (Stamp-S3A).
//! https://docs.m5stack.com/en/core/Cardputer-Adv

pub const DISPLAY_BL: u8 = 38;
pub const DISPLAY_RST: u8 = 33;
pub const DISPLAY_DC: u8 = 34;
pub const DISPLAY_MOSI: u8 = 35;
pub const DISPLAY_SCK: u8 = 36;
pub const DISPLAY_CS: u8 = 37;

pub const I2C_SDA: u8 = 8;
pub const I2C_SCL: u8 = 9;
pub const KB_INT: u8 = 11;

pub const HOME_BUTTON: u8 = 0;
pub const BATTERY_ADC: u8 = 10;

pub const DISPLAY_WIDTH: u16 = 240;
pub const DISPLAY_HEIGHT: u16 = 135;
