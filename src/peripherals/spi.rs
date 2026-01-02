use std::fs;
use std::path::Path;

use crate::error::Result;

/// Holds information about detected SPI devices.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SpiInfo {
    pub device_count: usize,
    pub device_names: Vec<String>,
}

impl SpiInfo {
    /// Detects SPI devices by scanning /dev/spidev*.
    pub fn detect() -> Result<Self> {
        let dev_path = Path::new("/dev");
        let mut device_names = Vec::new();

        if dev_path.exists() {
            for entry in fs::read_dir(dev_path)? {
                let entry = entry?;
                let file_name = entry.file_name();
                let name = file_name.to_string_lossy();

                if name.starts_with("spidev") {
                    device_names.push(name.to_string());
                }
            }
        }

        Ok(SpiInfo {
            device_count: device_names.len(),
            device_names,
        })
    }
}
