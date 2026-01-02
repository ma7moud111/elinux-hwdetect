use std::fs;
use std::path::Path;

use crate::error::Result;

/// Holds information about detected GPIO chips.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GpioInfo {
    pub chip_count: usize,
    pub chip_names: Vec<String>,
}

impl GpioInfo {
    /// Detects GPIO chips by scanning /dev/gpiochip*.
    pub fn detect() -> Result<Self> {
        let dev_path = Path::new("/dev");
        let mut chip_names = Vec::new();

        if dev_path.exists() {
            for entry in fs::read_dir(dev_path)? {
                let entry = entry?;
                let file_name = entry.file_name();
                let name = file_name.to_string_lossy();

                if name.starts_with("gpiochip") {
                    chip_names.push(name.to_string());
                }
            }
        }

        Ok(GpioInfo {
            chip_count: chip_names.len(),
            chip_names,
        })
    }
}
