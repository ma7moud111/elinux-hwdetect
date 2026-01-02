use elinux_hwdetect::HardwareInfo;

fn main() {
    match HardwareInfo::detect() {
        Ok(info) => {
            println!("--- Hardware Detection Successful ---");
            println!("{:#?}", info);
        },
        Err(e) => {
            eprintln!("--- Hardware Detection Failed ---");
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}
