use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{Result, HwDetectError};

/// Common paths for the device tree on Linux systems.
const DT_PATHS: [&str; 2] = [
    "/proc/device-tree",
    "/sys/firmware/devicetree/base",
];

/// A utility struct to interact with the Linux Device Tree.
#[derive(Debug, Default, Clone)]
pub struct DeviceTree {
    base_path: Option<PathBuf>,
}

impl DeviceTree {
    /// Attempts to find and initialize the DeviceTree structure.
    pub fn new() -> Result<Self> {
        for path_str in DT_PATHS.iter() {
            let path = Path::new(path_str);
            if path.exists() && path.is_dir() {
                return Ok(DeviceTree {
                    base_path: Some(path.to_path_buf()),
                });
            }
        }
        
        // If no path is found, we return a default struct, and subsequent calls
        // will return NotSupported or handle the missing path gracefully.
        Ok(DeviceTree::default())
    }

    /// Reads a property from the device tree and returns its content as a string.
    ///
    /// The content is trimmed of null bytes, which are common in device tree strings.
    pub fn read_property(&self, property_name: &str) -> Result<String> {
        let base_path = match &self.base_path {
            Some(p) => p,
            None => return Err(HwDetectError::NotSupported(
                "Device tree not found at any known location.".to_string()
            )),
        };

        let path = base_path.join(property_name);
        
        match fs::read(&path) {
            Ok(bytes) => {
                // Device tree properties are often null-terminated or contain nulls.
                // We convert to a lossy string and remove null bytes.
                let content = String::from_utf8_lossy(&bytes)
                    .replace('\0', "")
                    .trim()
                    .to_string();
                
                if content.is_empty() {
                    Err(HwDetectError::Parse(format!("Property '{}' is empty or invalid.", property_name)))
                } else {
                    Ok(content)
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Err(HwDetectError::NotSupported(format!("Device tree property '{}' not found.", property_name)))
            },
            Err(e) => Err(e.into()),
        }
    }

    /// Checks if the device tree's 'compatible' property contains the given string.
    pub fn has_compatible(&self, compatible_string: &str) -> Result<bool> {
        match self.read_property("compatible") {
            Ok(compatible_list) => {
                // The compatible list is a series of null-terminated strings.
                // Since read_property removes nulls, we just check for substring presence.
                // This is a simplification, but sufficient for v1.0.
                Ok(compatible_list.contains(compatible_string))
            },
            Err(HwDetectError::NotSupported(_)) => Ok(false), // Compatible property not found
            Err(e) => Err(e),
        }
    }
}
