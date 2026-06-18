use cardputer_adv_keyboard::{KeyInput, Keyboard};
use embedded_hal::i2c::I2c;

pub use cardputer_adv_keyboard::{KeyboardEvent, PhysicalKey};

pub struct KeyboardDriver<I2C> {
    inner: Keyboard<I2C>,
}

impl<I2C, E> KeyboardDriver<I2C>
where
    I2C: I2c<Error = E>,
{
    pub fn new(i2c: I2C) -> Result<Self, tca8418::Error<E>> {
        Ok(Self {
            inner: Keyboard::new(i2c)?,
        })
    }

    pub fn poll_inputs(&mut self) -> Result<heapless::Vec<KeyInput, 16>, tca8418::Error<E>> {
        let mut out = heapless::Vec::new();
        for input in self.inner.inputs()? {
            let _ = out.push(input);
        }
        Ok(out)
    }

    pub fn poll_events(&mut self) -> Result<heapless::Vec<KeyboardEvent, 16>, tca8418::Error<E>> {
        let mut out = heapless::Vec::new();
        for event in self.inner.events()? {
            let _ = out.push(event);
        }
        Ok(out)
    }
}
