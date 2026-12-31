//! Vẽ mặt nhân vật ở nhiều cỡ (BGRA thô) để đóng thành .ico: icon <thư_mục> [holy]
use meo::{icon, render::Skin};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let skin = if a.get(2).is_some() { Skin::Fox } else { Skin::Cat };
    for n in [16usize, 20, 24, 32, 40, 48, 64, 256] {
        let px: Vec<u8> = icon::draw(skin, n).iter().flat_map(|p| p.to_le_bytes()).collect();
        std::fs::write(format!("{}/{n}.bgra", a[1]), px).unwrap();
    }
}
