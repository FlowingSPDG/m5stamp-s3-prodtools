use core::cell::RefCell;

use display_interface_spi::SPIInterface;
use embedded_hal_bus::spi::{ExclusiveDevice, NoDelay};
use esp_hal::gpio::{Level, Output, OutputConfig};
use esp_hal::spi::master::{Config as SpiConfig, Spi};
use esp_hal::time::Rate;
use mipidsi::{
    Builder,
    error::InitError,
    models::ST7789,
    options::{ColorInversion, ColorOrder, Orientation, Rotation},
};

use crate::pins::{DISPLAY_HEIGHT, DISPLAY_WIDTH};

type SpiBus = Spi<'static, esp_hal::Blocking>;
type SpiDev = ExclusiveDevice<SpiBus, Output<'static>, NoDelay>;
type DisplayInterface = SPIInterface<SpiDev, Output<'static>>;
pub type BoardDisplay = mipidsi::Display<DisplayInterface, ST7789, Output<'static>>;

pub fn init_display_pins(
    spi2: esp_hal::peripherals::SPI2<'static>,
    sck: impl esp_hal::gpio::OutputPin + 'static,
    mosi: impl esp_hal::gpio::OutputPin + 'static,
    dc_pin: impl esp_hal::gpio::OutputPin + 'static,
    cs_pin: impl esp_hal::gpio::OutputPin + 'static,
    rst_pin: impl esp_hal::gpio::OutputPin + 'static,
    bl_pin: impl esp_hal::gpio::OutputPin + 'static,
) -> Result<(BoardDisplay, Output<'static>), InitError<core::convert::Infallible>> {
    let spi_config = SpiConfig::default().with_frequency(Rate::from_mhz(20));
    let spi = Spi::new(spi2, spi_config)
        .unwrap()
        .with_sck(sck)
        .with_mosi(mosi);

    let cs = Output::new(cs_pin, Level::High, OutputConfig::default());
    let dc = Output::new(dc_pin, Level::Low, OutputConfig::default());
    let rst = Output::new(rst_pin, Level::High, OutputConfig::default());
    let mut bl = Output::new(bl_pin, Level::Low, OutputConfig::default());

    let spi_device = ExclusiveDevice::new_no_delay(spi, cs);
    let di = SPIInterface::new(spi_device, dc);
    let mut delay = esp_hal::delay::Delay::new();

    let display = Builder::new(ST7789, di)
        .display_size(DISPLAY_WIDTH, DISPLAY_HEIGHT)
        .orientation(Orientation::new().rotate(Rotation::Deg90))
        .color_order(ColorOrder::Bgr)
        .invert_colors(ColorInversion::Inverted)
        .reset_pin(rst)
        .init(&mut delay)?;

    bl.set_high();
    Ok((display, bl))
}

/// Shared display wrapper for single-threaded main loop.
pub struct DisplayRef<'a>(pub RefCell<&'a mut BoardDisplay>);

impl<'a> DisplayRef<'a> {
    pub fn new(inner: RefCell<&'a mut BoardDisplay>) -> Self {
        Self(inner)
    }

    pub fn with<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&mut BoardDisplay) -> R,
    {
        f(&mut *self.0.borrow_mut())
    }
}
