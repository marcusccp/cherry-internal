#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    cherry_loader_lib::guard::init();
    cherry_loader_lib::run();
}
