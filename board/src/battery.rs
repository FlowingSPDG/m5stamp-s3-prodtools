use esp_hal::analog::adc::{Adc, AdcChannel, AdcConfig, AdcPin, Attenuation};
use esp_hal::gpio::AnalogPin;
use esp_hal::peripherals::ADC1;

/// Battery voltage monitor (GPIO10, 1/2 divider).
pub struct BatteryMonitor<PIN> {
    adc: Adc<'static, ADC1<'static>, esp_hal::Blocking>,
    pin: AdcPin<PIN, ADC1<'static>>,
}

impl<PIN> BatteryMonitor<PIN>
where
    PIN: AdcChannel + AnalogPin,
{
    pub fn new(adc1: ADC1<'static>, pin: PIN) -> Self
    where
        PIN: AdcChannel + AnalogPin,
    {
        let mut config = AdcConfig::new();
        let adc_pin = config.enable_pin(pin, Attenuation::_11dB);
        let adc = Adc::new(adc1, config);
        Self { adc, pin: adc_pin }
    }

    pub fn read_raw(&mut self) -> u16 {
        self.adc.read_oneshot(&mut self.pin).unwrap_or(0)
    }

    pub fn percent(&mut self) -> u8 {
        let raw = self.read_raw();
        let pin_mv = (raw as u32 * 3300) / 4095;
        let battery_mv = pin_mv.saturating_mul(2);
        let min = 3300u32;
        let max = 4200u32;
        if battery_mv <= min {
            0
        } else if battery_mv >= max {
            100
        } else {
            ((battery_mv - min) * 100 / (max - min)) as u8
        }
    }
}
