use std::fs;
use std::path::Path;

use crate::error::Result;

/// Holds information about detected I2C buses.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct I2cInfo {
    pub bus_count: usize,
    pub bus_names: Vec<String>,
}

impl I2cInfo {
    /// Detects I2C buses by scanning /dev/i2c-*.
    pub fn detect() -> Result<Self> {
        let dev_path = Path::new("/dev");
        let mut bus_names = Vec::new();

        if dev_path.exists() {
            for entry in fs::read_dir(dev_path)? {
                let entry = entry?;
                let file_name = entry.file_name();
                let name = file_name.to_string_lossy();

                if name.starts_with("i2c-") {
                    bus_names.push(name.to_string());
                }
            }
        }

        Ok(I2cInfo {
            bus_count: bus_names.len(),
            bus_names,
        })
    }
}
