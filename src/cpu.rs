use std::fs;
use std::path::Path;

use crate::error::{Result, HwDetectError};

/// Holds information about the CPU.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CpuInfo {
    pub architecture: String,
    pub core_count: usize,
    pub frequency_mhz: Option<u32>,
}

impl CpuInfo {
    /// Detects CPU information by parsing /proc/cpuinfo and /sys/devices/system/cpu.
    pub fn detect() -> Result<Self> {
        let cpuinfo = Self::read_cpuinfo()?;
        let core_count = Self::detect_core_count(&cpuinfo)?;
        let architecture = Self::detect_architecture(&cpuinfo)?;
        let frequency_mhz = Self::detect_frequency().ok();

        Ok(CpuInfo {
            architecture,
            core_count,
            frequency_mhz,
        })
    }

    /// Reads the content of /proc/cpuinfo.
    fn read_cpuinfo() -> Result<String> {
        fs::read_to_string("/proc/cpuinfo").map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                HwDetectError::NotSupported("/proc/cpuinfo not found".to_string())
            } else {
                e.into()
            }
        })
    }

    /// Detects the number of CPU cores.
    fn detect_core_count(cpuinfo: &str) -> Result<usize> {
        let count = cpuinfo.lines()
            .filter(|line| line.starts_with("processor\t:"))
            .count();
        
        if count > 0 {
            Ok(count)
        } else {
            // Fallback: count entries in /sys/devices/system/cpu/
            let cpu_path = Path::new("/sys/devices/system/cpu");
            let sys_count = fs::read_dir(cpu_path)?
                .filter_map(|entry| entry.ok())
                .filter(|entry| {
                    entry.file_name().to_string_lossy().starts_with("cpu") &&
                    entry.path().join("online").exists()
                })
                .count();
            
            if sys_count > 0 {
                Ok(sys_count)
            } else {
                Err(HwDetectError::Parse("Could not determine CPU core count.".to_string()))
            }
        }
    }

    /// Detects the CPU architecture.
    fn detect_architecture(cpuinfo: &str) -> Result<String> {
        for line in cpuinfo.lines() {
            if line.starts_with("Hardware\t:") {
                let arch = line.trim_start_matches("Hardware\t:").trim().to_string();
                return Ok(arch);
            }
            // For x86/x64, look for "vendor_id"
            if line.starts_with("vendor_id") {
                let arch = std::env::consts::ARCH.to_string();
                return Ok(arch);
            }
        }
        
        // Fallback to uname -m
        let output = std::process::Command::new("uname")
            .arg("-m")
            .output()?;
        
        if output.status.success() {
            let arch = String::from_utf8_lossy(&output.stdout).trim().to_string();
            return Ok(arch);
        }

        Err(HwDetectError::Parse("Could not determine CPU architecture.".to_string()))
    }

    /// Detects the current CPU frequency in MHz.
    fn detect_frequency() -> Result<u32> {
        // Read from the first CPU's current frequency file
        let freq_path = "/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq";
        let freq_khz_str = fs::read_to_string(freq_path)?;
        
        let freq_khz = freq_khz_str.trim().parse::<u32>()
            .map_err(|_| HwDetectError::Parse(format!("Invalid frequency value: {}", freq_khz_str)))?;
        
        // Convert kHz to MHz
        Ok(freq_khz / 1000)
    }
}
