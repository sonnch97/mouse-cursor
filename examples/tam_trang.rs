//! Bảng tâm trạng của một nhân vật: mỗi hàng một tâm trạng, mỗi ô cách nhau vài khung.
//! cargo run --release --example tam_trang -- ra.rgb <cỡ> <meo|ho_ly|...> [góc tới chấm, radian]
use meo::{brain::*, cursor, render::*, tam_trang::Mood};

const DT: f32 = 1.0 / 60.0;
const COLS: usize = 12;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let u: f32 = a[2].parse().unwrap();
    let skin = Skin::from_key(&a[3]);
    let ang: f32 = a.get(4).map_or(0.8, |s| s.parse().unwrap());
    let n = Renderer::window_size(u);
    let dn = (u * 0.67) as usize;
    let dot_img = cursor::draw(cursor::Kind::Dot, dn, u / 48.0);
    let (w, h) = (COLS * n, Mood::ALL.len() * n);
    let mut img = vec![0u8; w * h * 3];
    for (i, p) in img.chunks_mut(3).enumerate() {
        p.fill(if i % w < w * 2 / 3 { 240 } else { 32 });
    }
    for (row, m) in Mood::ALL.into_iter().enumerate() {
        let mut cat = Cat::with_skin(5, skin);
        let dot = (1000.0 + ang.cos() * 300.0, 1000.0 + ang.sin() * 300.0);
        let step = |cat: &mut Cat, d| cat.step(&Input { dt: DT, dot: d, unit: u, show: true, ..Default::default() });
        for f in 0..90 {
            step(&mut cat, if f < 20 { (1000.0, 1000.0) } else { dot });
        }
        cat.force_mood(m, if m == Mood::Startled { 0.95 } else { 9.0 });
        for col in 0..COLS {
            let mut s = step(&mut cat, dot);
            for _ in 0..if m == Mood::Startled { 5 } else { 6 } {
                s = step(&mut cat, dot);
            }
            let mut r = Renderer::default();
            r.render(&Scene { skin, pose: &s.pose, yaw: s.yaw, unit: u, sub: (0.0, 0.0), face: s.face, alpha: 1.0, ticks: s.ticks });
            let mut blit = |src: &[u32], m: usize, x0: i32, y0: i32, pre: bool| {
                for (k, p) in src.iter().enumerate() {
                    let (gx, gy) = (x0 + (k % m) as i32, y0 + (k / m) as i32);
                    if gx < 0 || gy < 0 || gx >= w as i32 || gy >= h as i32 {
                        continue;
                    }
                    let al = (p >> 24) as f32 / 255.0;
                    for c in 0..3 {
                        let o = (gy as usize * w + gx as usize) * 3 + c;
                        let v = ((p >> (16 - 8 * c)) & 255) as f32 * if pre { 1.0 } else { al };
                        img[o] = (v + img[o] as f32 * (1.0 - al)).min(255.0) as u8;
                    }
                }
            };
            blit(&r.buf, n, (col * n) as i32, (row * n) as i32, true);
            let at = ((col * n) as f32 + n as f32 * FEET.0 + dot.0 - s.feet.0, (row * n) as f32 + n as f32 * FEET.1 + dot.1 - s.feet.1);
            blit(&dot_img, dn, at.0 as i32 - dn as i32 / 2, at.1 as i32 - dn as i32 / 2, false);
        }
    }
    std::fs::write(&a[1], &img).unwrap();
    println!("{w}x{h}");
}
