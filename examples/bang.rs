//! Bảng dáng của một nhân vật, lấy từ đúng phần hành vi của app:
//! cargo run --release --example bang -- ra.rgb <cỡ> <meo|ho_ly|qua_cam|...>
use meo::{brain::*, cursor, render::*};

const DT: f32 = 1.0 / 60.0;
const COLS: usize = 12;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let u: f32 = a[2].parse().unwrap();
    let skin = Skin::from_key(&a[3]);
    let n = Renderer::window_size(u);
    let dn = (u * 0.67) as usize;
    let dot_img = cursor::draw(cursor::Kind::Dot, dn, u / 48.0);
    // Mỗi hàng: tên, hướng tới chấm (radian; âm = chấm ở phía trên), chuẩn bị, số khung giữa hai ô
    let rows: &[(&str, f32, Act, usize)] = &[
        ("tám hướng", 0.0, Act::Stand, 0),
        ("chạy", 0.35, Act::Stand, 3),
        ("đi chậm", 0.5, Act::Stand, 5),
        ("ngồi", 1.0, Act::Sit, 9),
        ("chùi", 1.0, Act::Wash, 9),
        ("lăn / xoay", 0.8, Act::Roll, 7),
        ("ngủ", 0.6, Act::Sleep, 9),
        ("trái", 0.9, Act::Stand, 2),
        ("phải", 0.9, Act::Stand, 2),
        ("giữa", 0.5, Act::Stand, 3),
        ("giữa, chấm phía trên", -1.2, Act::Stand, 3),
    ];
    let (w, h) = (COLS * n, rows.len() * n);
    let mut img = vec![0u8; w * h * 3];
    for (i, p) in img.chunks_mut(3).enumerate() {
        p.fill(if i % w < w * 3 / 4 { 240 } else { 32 });
    }
    for (row, &(_, ang, act, gap)) in rows.iter().enumerate() {
        let mut cat = Cat::with_skin(3 + row as u32, skin);
        let mut dot = (1000.0, 1000.0);
        let step = |cat: &mut Cat, d: (f32, f32), p: [bool; 3], h: [bool; 3]| cat.step(&Input { dt: DT, dot: d, unit: u, show: true, pressed: p, down: h });
        let no = [false; 3];
        for _ in 0..30 {
            step(&mut cat, dot, no, no);
        }
        for col in 0..COLS {
            let mut s;
            if row == 0 {
                let k = col as f32 / COLS as f32 * std::f32::consts::TAU;
                dot = (1000.0 + k.cos() * 500.0, 1000.0 + k.sin() * 500.0);
                s = step(&mut cat, dot, no, no);
                for _ in 0..30 {
                    s = step(&mut cat, dot, no, no);
                }
            } else if row < 3 {
                s = step(&mut cat, dot, no, no);
                for _ in 0..gap {
                    let v = u * DT * if row == 1 { if col < 8 { 13.0 } else { 0.0 } } else { 2.0 };
                    dot = (dot.0 + ang.cos() * v, dot.1 + ang.sin() * v);
                    s = step(&mut cat, dot, no, no);
                }
            } else {
                if col == 0 {
                    dot = (1000.0 + ang.cos() * 400.0, 1000.0 + ang.sin() * 400.0);
                    for _ in 0..70 {
                        step(&mut cat, dot, no, no);
                    }
                    if act != Act::Stand {
                        cat.force(act, if act == Act::Roll { 2.0 } else { 99.0 });
                        for _ in 0..if act == Act::Roll { 8 } else { 40 } {
                            step(&mut cat, dot, no, no);
                        }
                    }
                }
                s = step(&mut cat, dot, no, no);
                for g in 0..gap {
                    let f = col * gap + g;
                    let b = match row { 7 => LEFT, 8 => RIGHT, _ => MIDDLE };
                    let on = act == Act::Stand && f < 9;
                    let (mut p, mut h) = (no, no);
                    p[b] = on && f == 0;
                    h[b] = on;
                    s = step(&mut cat, dot, p, h);
                }
            }
            let mut r = Renderer::default();
            let (ox, oy) = ((col * n) as f32 + n as f32 * FEET.0, (row * n) as f32 + n as f32 * FEET.1);
            r.render(&Scene { skin, pose: &s.pose, yaw: s.yaw, unit: u, sub: (0.0, 0.0), face: s.face, alpha: 1.0, ticks: s.ticks });
            let mut blit = |src: &[u32], m: usize, x0: i32, y0: i32, pre: bool| {
                for y in 0..m as i32 {
                    for x in 0..m as i32 {
                        let (gx, gy) = (x0 + x, y0 + y);
                        if gx < 0 || gy < 0 || gx >= w as i32 || gy >= h as i32 {
                            continue;
                        }
                        let p = src[(y * m as i32 + x) as usize];
                        let al = (p >> 24) as f32 / 255.0;
                        for c in 0..3 {
                            let o = (gy as usize * w + gx as usize) * 3 + c;
                            let v = ((p >> (16 - 8 * c)) & 255) as f32 * if pre { 1.0 } else { al };
                            img[o] = (v + img[o] as f32 * (1.0 - al)).min(255.0) as u8;
                        }
                    }
                }
            };
            blit(&r.buf, n, (col * n) as i32, (row * n) as i32, true);
            let (dx, dy) = (dot.0 - s.feet.0, dot.1 - s.feet.1);
            blit(&dot_img, dn, (ox + dx) as i32 - dn as i32 / 2, (oy + dy) as i32 - dn as i32 / 2, false);
        }
    }
    std::fs::write(&a[1], &img).unwrap();
    println!("{w}x{h}");
}
