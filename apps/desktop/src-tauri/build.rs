// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
fn main() {
    // Bundle a complete season even when cargo is called without a JS prebuild step.
    println!("cargo:rerun-if-changed=../../../data");
    println!("cargo:rerun-if-changed=../../../scripts/stage-season06.mjs");
    let assembly=std::process::Command::new("node")
        .arg("../../../scripts/stage-season06.mjs").status()
        .expect("需要 Node.js 装配第六版剧本");
    assert!(assembly.success(), "第六版剧本装配失败");
    tauri_build::build();
}
