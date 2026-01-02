use crate::error::Result;

pub mod gpio;
pub mod i2c;
pub mod spi;
pub mod uart;

use gpio::GpioInfo;
use i2c::I2cInfo;
use spi::SpiInfo;
use uart::UartInfo;

/// Holds information about detected peripherals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeripheralInfo {
    pub gpio: GpioInfo,
    pub i2c: I2cInfo,
    pub spi: SpiInfo,
    pub uart: UartInfo,
}

impl PeripheralInfo {
    /// Detects all peripheral information.
    pub fn detect() -> Result<Self> {
        Ok(PeripheralInfo {
            gpio: GpioInfo::detect()?,
            i2c: I2cInfo::detect()?,
            spi: SpiInfo::detect()?,
            uart: UartInfo::detect()?,
        })
    }
}
