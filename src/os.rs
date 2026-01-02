use std::fs;
use std::process::Command;

use crate::error::{Result, HwDetectError};

/// Holds information about the operating system and kernel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OsInfo {
    pub kernel_version: String,
    pub distribution: Option<String>,
}

impl OsInfo {
    /// Detects OS and kernel information.
    pub fn detect() -> Result<Self> {
        let kernel_version = Self::detect_kernel_version()?;
        let distribution = Self::detect_distribution().ok();

        Ok(OsInfo {
            kernel_version,
            distribution,
        })
    }

    /// Uses `uname -r` to get the kernel version.
    fn detect_kernel_version() -> Result<String> {
        let output = Command::new("uname")
            .arg("-r")
            .output()
            .map_err(|e| HwDetectError::Io(e))?;

        if !output.status.success() {
            return Err(HwDetectError::Other(
                "Failed to run `uname -r`".to_string(),
            ));
        }

        let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Ok(version)
    }

    /// Parses `/etc/os-release` to find the distribution name.
    fn detect_distribution() -> Result<String> {
        let content = fs::read_to_string("/etc/os-release")?;
        
        for line in content.lines() {
            if line.starts_with("PRETTY_NAME=") {
                let value = line.trim_start_matches("PRETTY_NAME=").trim_matches('\"');
                return Ok(value.to_string());
            }
        }

        Err(HwDetectError::Parse(
            "Could not find PRETTY_NAME in /etc/os-release".to_string(),
        ))
    }
}
