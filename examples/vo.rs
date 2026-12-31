//! Xem từng khung một động tác từ nhiều hướng: vo <tệp.rgb> <nút 0|1|2> [meo|ho_ly|...]
use meo::{brain::*, cursor, render::*};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let skin = Skin::from_key(a.get(3).map_or("meo", |s| s));
    let b: usize = a[2].parse().unwrap();
    let (u, dt) = (72.0f32, 1.0 / 60.0);
    let n = Renderer::window_size(u);
    let (cols, rows) = (11usize, 6usize);
    let mut img = vec![240u8; cols * n * rows * n * 3];
    let dot_img = cursor::draw(cursor::Kind::Dot, 48, 1.5);
    for row in 0..rows {
        let mut cat = Cat::with_skin(3, skin);
        let ang = [0.05f32, 0.7, 1.57, 2.6, 4.0, 4.9][row];
        let step = |cat: &mut Cat, d: (f32, f32), p: bool, h: bool| {
            let mut i = Input { dt, dot: d, unit: u, show: true, ..Default::default() };
            i.pressed[b] = p;
            i.down[b] = h;
            cat.step(&i)
        };
        for _ in 0..30 { step(&mut cat, (1000.0, 1000.0), false, false); }
        let dot = (1000.0 + ang.cos() * 400.0, 1000.0 + ang.sin() * 400.0);
        let mut s = step(&mut cat, dot, false, false);
        for _ in 0..70 { s = step(&mut cat, dot, false, false); }
        let base = s.feet;
        let mut f = 0;
        for col in 0..cols {
            let (ox, oy) = ((col * n) as f32 + n as f32 * FEET.0 - base.0, (row * n) as f32 + n as f32 * FEET.1 - base.1);
            let mut r = Renderer::default();
            let (wx, wy) = (s.feet.0 + ox - n as f32 * FEET.0, s.feet.1 + oy - n as f32 * FEET.1);
            r.render(&Scene { skin, pose: &s.pose, yaw: s.yaw, unit: u, sub: (wx - wx.floor(), wy - wy.floor()), face: s.face, alpha: 1.0, ticks: s.ticks });
            let mut blit = |src: &[u32], n2: usize, x0: i32, y0: i32, pre: bool| for y in 0..n2 as i32 { for x in 0..n2 as i32 {
                let (gx, gy) = (x0 + x, y0 + y);
                if gx < 0 || gy < 0 || gx >= (cols * n) as i32 || gy >= (rows * n) as i32 { continue; }
                let p = src[(y * n2 as i32 + x) as usize];
                let al = (p >> 24) as f32 / 255.0;
                for c in 0..3 {
                    let o = (gy as usize * cols * n + gx as usize) * 3 + c;
                    let v = ((p >> (16 - 8 * c)) & 255) as f32 * if pre { 1.0 } else { al };
                    img[o] = (v + img[o] as f32 * (1.0 - al)).min(255.0) as u8;
                }
            } };
            blit(&r.buf, n, wx.floor() as i32, wy.floor() as i32, true);
            blit(&dot_img, 48, (dot.0 + ox) as i32 - 24, (dot.1 + oy) as i32 - 24, false);
            for _ in 0..4 { s = step(&mut cat, dot, f == 0, f < 8); f += 1; }
        }
    }
    std::fs::write(&a[1], &img).unwrap();
    println!("{}x{}", cols * n, rows * n);
}
