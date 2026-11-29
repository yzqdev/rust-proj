use std::process::Command;

fn main() {
    // 供 app:getInfo 展示编译器版本（对应原 Go runtime.Version()）
    let rustc_version = Command::new("rustc")
        .arg("--version")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "rustc (unknown)".to_string());
    println!("cargo:rustc-env=RUSTC_VERSION={rustc_version}");
    tauri_build::build();
}
