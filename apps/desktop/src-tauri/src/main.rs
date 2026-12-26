// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
// P1 只建立桌面壳骨架，不实现 UI 与业务逻辑（规格 17 / 14.6）。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // P7 接入 apps/engine 库：桌面端直接链接 Engine，不起第二个进程、不走 localhost。
    println!("MainGodSpace desktop shell skeleton (P1; UI not implemented)");
}
