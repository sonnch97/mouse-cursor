//! Cảnh xem trước các tâm trạng: mỗi nhân vật một ô, cùng một đường chuột thật (không ép tâm trạng), ô trống cuối để ghi phụ đề:
//! cargo run --release --example phim_tam_trang -- ra.rgb [tỉ_lệ]. Ghép bằng `bash xem-truoc.sh tam-trang.gif tam_trang`.
use meo::{brain::*, cursor, math::*, render::*};
use std::f32::consts::TAU;

const W: f32 = 330.0;
const H: f32 = 210.0;
/// Số ô mỗi hàng.
const COLS: usize = 4;
/// Các đoạn: bắt đầu lúc nào (giây). Phải khớp với phụ đề trong xem-truoc.sh.
const CIRCLE: f32 = 0.8;
const SHAKE: f32 = 6.8;
const STROKE: f32 = 10.0;
const DRAG: f32 = 14.4;
const SPAM: f32 = 19.0;
const RUN: f32 = 24.0;
const END: f32 = 38.0;

/// Vị trí chuột trong ô và nút trái.
fn mouse(t: f32) -> ((f32, f32), bool) {
    let home = (185.0, 128.0);
    let from = |a: (f32, f32), b: (f32, f32), t0: f32, t1: f32| {
        let k = smooth(t0, t1, t);
        (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k)
    };
    if t < CIRCLE {
        (home, false)
    } else if t < CIRCLE + 2.0 {
        let k = t - CIRCLE;
        let r = 46.0 * smooth(0.0, 0.25, k) * smooth(2.0, 1.75, k);
        let a = k * 2.1 * TAU;
        ((home.0 - 35.0 * smooth(0.0, 0.3, k) * smooth(2.0, 1.7, k) + r * a.cos(), home.1 - 14.0 + r * 0.8 * a.sin() + 14.0 * smooth(1.7, 2.0, k)), false)
    } else if t < SHAKE {
        (home, false)
    } else if t < SHAKE + 1.05 {
        let k = t - SHAKE;
        ((home.0 + 95.0 * (k * 5.0 * TAU).sin() * smooth(0.0, 0.1, k) * smooth(1.05, 0.95, k), home.1), false)
    } else if t < STROKE {
        (home, false)
    } else if t < STROKE + 3.2 {
        let k = t - STROKE;
        ((home.0 + 24.0 * (k * 1.25 * TAU).sin(), home.1), false)
    } else if t < DRAG {
        (home, false)
    } else if t < DRAG + 3.4 {
        let k = t - DRAG;
        let p = if k < 1.5 { from(home, (285.0, 95.0), DRAG + 0.3, DRAG + 1.5) } else { from((285.0, 95.0), (95.0, 150.0), DRAG + 1.6, DRAG + 3.3) };
        (p, k > 0.1)
    } else if t < SPAM {
        (from((95.0, 150.0), home, DRAG + 3.6, SPAM - 0.3), false)
    } else if t < SPAM + 2.6 {
        (home, (t - SPAM) % 0.16 < 0.08)
    } else if t < RUN {
        (home, false)
    } else {
        let k = (t - RUN).min(9.8);
        let e = smooth(0.0, 0.4, k) * smooth(9.8, 9.4, k);
        ((165.0 + 20.0 * (1.0 - e) + 130.0 * e * (k * 5.3).sin(), 128.0 - 8.0 * e + 50.0 * e * (k * 3.8).cos()), false)
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let scale: f32 = a.get(2).map(|s| s.parse().unwrap()).unwrap_or(1.0);
    let (w, h) = ((W * scale) as usize & !1, (H * scale) as usize & !1);
    let unit = 48.0 * scale;
    let n = (32.0 * scale) as usize;
    let dot = cursor::draw(cursor::Kind::Dot, n, scale);
    let mut cats = Skin::ALL.map(|s| Cat::with_skin(11, s));
    let mut ren = Renderer::default();
    let mut out = Vec::new();
    let mut was = false;
    let (tw, th) = (w * COLS, h * cats.len().div_ceil(COLS));
    for f in 0..(END * 60.0) as usize {
        let (p, down) = mouse(f as f32 / 60.0);
        let at = (p.0 * scale, p.1 * scale);
        let mut img = vec![248u8; tw * th * 3];
        for (i, cat) in cats.iter_mut().enumerate() {
            let (cx, cy) = (i % COLS * w, i / COLS * h);
            let s = cat.step(&Input { dt: 1.0 / 60.0, dot: at, unit, down: [down, false, false], pressed: [down && !was, false, false], show: true });
            for y in 0..h {
                for x in 0..w {
                    let line = x + 1 >= w && i % COLS < COLS - 1 || y + 1 >= h && i < COLS;
                    let c = if line { [214u8, 215, 222] } else { [246, 246, 248] };
                    img[((cy + y) * tw + cx + x) * 3..][..3].copy_from_slice(&c);
                }
            }
            let size = Renderer::window_size(unit) as f32;
            let (wx, wy) = (s.feet.0 - size * FEET.0, s.feet.1 - size * FEET.1);
            ren.render(&Scene { skin: Skin::ALL[i], pose: &s.pose, yaw: s.yaw, unit, sub: (wx - wx.floor(), wy - wy.floor()), face: s.face, alpha: s.alpha, ticks: s.ticks });
            let mut blit = |src: &[u32], m: usize, x0: i32, y0: i32, pre: bool| {
                for (k, p) in src.iter().enumerate() {
                    let (gx, gy) = (x0 + (k % m) as i32, y0 + (k / m) as i32);
                    if gx < 0 || gy < 0 || gx >= w as i32 || gy >= h as i32 {
                        continue;
                    }
                    let al = (p >> 24) as f32 / 255.0;
                    let o = ((cy + gy as usize) * tw + cx + gx as usize) * 3;
                    for c in 0..3 {
                        let v = ((p >> (16 - 8 * c)) & 255) as f32 * if pre { 1.0 } else { al };
                        img[o + c] = (v + img[o + c] as f32 * (1.0 - al)).min(255.0) as u8;
                    }
                }
            };
            blit(&ren.buf, ren.size, wx.floor() as i32, wy.floor() as i32, true);
            blit(&dot, n, (at.0 - n as f32 / 2.0).round() as i32, (at.1 - n as f32 / 2.0).round() as i32, false);
            if f % 30 == 0 && a.len() > 3 {
                eprintln!("{:.1} {:?} {:?}", f as f32 / 60.0, Skin::ALL[i], cat.mood);
            }
        }
        was = down;
        out.extend_from_slice(&img);
    }
    std::fs::write(&a[1], &out).unwrap();
    println!("{tw}x{th}");
}
