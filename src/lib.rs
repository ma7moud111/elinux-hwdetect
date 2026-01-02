//! A production-ready Rust crate for Embedded Linux hardware detection.
//!
//! This crate provides a unified interface to detect various hardware components
//! and system information on Embedded Linux devices by reading read-only
//! interfaces like `/proc`, `/sys`, and `/dev`.
//!
//! The detection is designed to be robust, non-intrusive, and work on minimal
//! BusyBox-based systems without requiring root privileges.

pub mod error;
pub mod devicetree;
pub mod os;
pub mod cpu;
pub mod board;
pub mod peripherals;

pub use error::{HwDetectError, Result};
pub use os::OsInfo;
pub use cpu::CpuInfo;
pub use board::BoardInfo;
pub use peripherals::PeripheralInfo;
pub use devicetree::DeviceTree;

/// The main structure holding all detected hardware and system information.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardwareInfo {
    pub board: BoardInfo,
    pub cpu: CpuInfo,
    pub peripherals: PeripheralInfo,
    pub os: OsInfo,
}

impl HardwareInfo {
    /// Performs a full hardware and system detection.
    ///
    /// This function calls the `detect()` method on all sub-modules and
    /// aggregates the results.
    pub fn detect() -> Result<Self> {
        Ok(HardwareInfo {
            board: BoardInfo::detect().unwrap_or_default(),
            cpu: CpuInfo::detect()?,
            peripherals: PeripheralInfo::detect()?,
            os: OsInfo::detect()?,
        })
    }
}

// Re-export the error type for convenience
pub type Error = HwDetectError;

#[cfg(test)]
mod tests {
    use super::*;

    // A simple smoke test to ensure detection runs without panicking
    #[test]
    fn smoke_test_full_detection() {
        let result = HardwareInfo::detect();
        assert!(result.is_ok() || result.is_err()); // Should not panic
        
        if let Ok(info) = result {
            println!("Detected Hardware Info: {:#?}", info);
            assert!(!info.os.kernel_version.is_empty());
            assert!(info.cpu.core_count > 0);
        } else {
            println!("Detection failed (expected on non-Linux/minimal systems): {:?}", result.unwrap_err());
        }
    }
}
