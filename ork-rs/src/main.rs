// GUI 入口：windows 子系统（双击不弹黑框）
#![windows_subsystem = "windows"]

mod ui;

fn main() {
    ui::run();
}