use crate::error::{Result, HwDetectError};
use crate::devicetree::DeviceTree;

/// Holds information about the board/device.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BoardInfo {
    pub model: Option<String>,
    pub vendor: Option<String>,
    pub compatible_strings: Vec<String>,
}

impl BoardInfo {
    /// Detects board information by reading device tree properties.
    pub fn detect() -> Result<Self> {
        let dt = DeviceTree::new()?;
        
        let model = dt.read_property("model").ok();
        let compatible_strings = Self::detect_compatible_strings(&dt).unwrap_or_default();
        
        // Simple vendor detection: take the first part of the model string if available
        let vendor = model.as_ref().and_then(|m| m.split_whitespace().next().map(|s| s.to_string()));

        // If model is not found, we can try to get it from compatible strings
        let model = model.or_else(|| compatible_strings.first().cloned());

        if model.is_none() && compatible_strings.is_empty() {
            return Err(HwDetectError::NotSupported("Could not determine board model or compatible strings.".to_string()));
        }

        Ok(BoardInfo {
            model,
            vendor,
            compatible_strings,
        })
    }

    /// Reads and parses the 'compatible' property from the device tree.
    fn detect_compatible_strings(dt: &DeviceTree) -> Result<Vec<String>> {
        match dt.read_property("compatible") {
            Ok(compatible_list) => {
                // The compatible list is a series of null-terminated strings.
                // Since read_property removes nulls, we split by space as a common convention.
                // This is a simplification, but robust enough for v1.0.
                let strings = compatible_list.split_whitespace()
                    .map(|s| s.to_string())
                    .collect();
                Ok(strings)
            },
            Err(HwDetectError::NotSupported(_)) => Ok(Vec::new()), // Compatible property not found
            Err(e) => Err(e),
        }
    }
}
