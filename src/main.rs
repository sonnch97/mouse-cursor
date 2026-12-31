#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() {
    win::main();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("mouse-cursor chỉ chạy trên Windows. Xem thử trên máy khác: cargo run --release --example film");
}
