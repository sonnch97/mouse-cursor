//! Dựng cảnh xem trước bằng đúng phần vẽ và hành vi của app (không cần Windows):
//! cargo run --release --example film -- ra.rgb [tỉ_lệ] [meo|ho_ly|qua_cam|phu_thuy|nguoi_may|chuot_hong]
//! Xuất khung RGB thô 60 fps, ghép bằng ffmpeg. Xem `xem-truoc.sh`.
use meo::{brain::*, cursor, math::smooth, render::*};

const W: f32 = 600.0;
const H: f32 = 380.0;
const DARK_X: f32 = 430.0;
const BUTTON: [f32; 4] = [235.0, 70.0, 335.0, 108.0];
const FIELD: [f32; 4] = [50.0, 290.0, 250.0, 326.0];

fn inside(r: [f32; 4], p: (f32, f32)) -> bool {
    p.0 > r[0] && p.0 < r[2] && p.1 > r[1] && p.1 < r[3]
}

/// Khoảng cách tới hình chữ nhật bo góc.
fn rr(r: [f32; 4], rad: f32, x: f32, y: f32) -> f32 {
    let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
    let qx = (x - cx).abs() - (r[2] - r[0]) / 2.0 + rad;
    let qy = (y - cy).abs() - (r[3] - r[1]) / 2.0 + rad;
    (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - rad
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let scale: f32 = a.get(2).map(|s| s.parse().unwrap()).unwrap_or(1.0);
    let skin = Skin::from_key(a.get(3).map_or("meo", |s| s));
    let (w, h) = ((W * scale) as usize & !1, (H * scale) as usize & !1);
    let mut back = vec![0u8; w * h * 3];
    for y in 0..h {
        for x in 0..w {
            let (lx, ly) = ((x as f32 + 0.5) / scale, (y as f32 + 0.5) / scale);
            let mut c = if lx < DARK_X { [245.0f32, 245.0, 247.0] } else { [30.0, 31.0, 36.0] };
            let mut put = |k: [f32; 3], a: f32| (0..3).for_each(|i| c[i] += (k[i] - c[i]) * a.clamp(0.0, 1.0));
            put([226.0, 60.0, 80.0], 0.5 - rr(BUTTON, 19.0, lx, ly) * scale);
            let f = rr(FIELD, 8.0, lx, ly) * scale;
            put([190.0, 192.0, 200.0], 0.5 - f);
            put([255.0, 255.0, 255.0], 0.5 - f - 1.4);
            (0..3).for_each(|i| back[(y * w + x) * 3 + i] = c[i] as u8);
        }
    }
    let unit = 48.0 * scale;
    let mut cat = Cat::with_skin(7, skin);
    let mut ren = Renderer::default();
    let n = (32.0 * scale) as usize;
    let dot_img = cursor::draw(cursor::Kind::Dot, n, scale);
    let ring_img = cursor::draw(cursor::Kind::Ring, n, scale);
    // (giây, x, y) các mốc của chấm
    let path: &[(f32, f32, f32)] = &[
        (0.0, 250.0, 200.0), (0.6, 250.0, 200.0), (1.3, 390.0, 235.0), (1.9, 300.0, 265.0), (2.5, 110.0, 240.0),
        (3.0, 60.0, 130.0), (3.6, 190.0, 80.0), (4.1, 330.0, 140.0), (4.5, 340.0, 220.0), (8.6, 340.0, 220.0),
        (8.95, 335.0, 10.0), (9.2, 295.0, 14.0), (9.75, 285.0, 104.0), (16.8, 285.0, 104.0), (17.7, 150.0, 308.0), (19.0, 150.0, 308.0), (19.9, 540.0, 200.0),
        (24.0, 540.0, 200.0),
    ];
    // Click chuột trái, chuột phải, rồi nút giữa
    let clicks: [&[f32]; 3] = [&[10.0, 10.42, 10.84, 11.26], &[11.95, 12.37, 12.79, 13.21], &[14.0, 14.9, 15.8]];
    let mut out = Vec::new();
    let mut forced = 0;
    let fps = 60.0;
    let mut was = [false; 3];
    for f in 0..(24.0 * fps) as usize {
        let t = f as f32 / fps;
        let j = path.iter().rposition(|p| p.0 <= t).unwrap().min(path.len() - 2);
        let (p0, p1) = (path[j], path[j + 1]);
        let k = smooth(p0.0, p1.0, t);
        let at = (p0.1 + (p1.1 - p0.1) * k, p0.2 + (p1.2 - p0.2) * k);
        let dot = (at.0 * scale, at.1 * scale);
        let text = inside(FIELD, at);
        let down = clicks.map(|b| b.iter().any(|c| t >= *c && t < c + 0.10));
        let shot = cat.step(&Input { dt: 1.0 / fps, dot, unit, down, pressed: [0, 1, 2].map(|k| down[k] && !was[k]), show: !text });
        was = down;
        if t > 5.2 && forced == 0 {
            cat.force(Act::Roll, 3.0);
            forced = 1;
        }
        if t > 20.7 && forced == 1 {
            cat.force(Act::Wash, 9.0);
            forced = 2;
        }
        let mut img = back.clone();
        let size = Renderer::window_size(unit) as f32;
        let (wx, wy) = (shot.feet.0 - size * FEET.0, shot.feet.1 - size * FEET.1);
        ren.render(&Scene {
            skin,
            pose: &shot.pose,
            yaw: shot.yaw,
            unit,
            sub: (wx - wx.floor(), wy - wy.floor()),
            face: shot.face,
            alpha: shot.alpha,
            ticks: shot.ticks,
        });
        let mut blit = |src: &[u32], n: usize, x0: i32, y0: i32, premul: bool| {
            for y in 0..n as i32 {
                for x in 0..n as i32 {
                    let (gx, gy) = (x0 + x, y0 + y);
                    if gx < 0 || gy < 0 || gx >= w as i32 || gy >= h as i32 {
                        continue;
                    }
                    let s = src[(y * n as i32 + x) as usize];
                    let al = (s >> 24) as f32 / 255.0;
                    let o = (gy as usize * w + gx as usize) * 3;
                    for c in 0..3 {
                        let v = ((s >> (16 - 8 * c)) & 255) as f32 * if premul { 1.0 } else { al };
                        img[o + c] = (v + img[o + c] as f32 * (1.0 - al)).min(255.0) as u8;
                    }
                }
            }
        };
        blit(&ren.buf, ren.size, wx.floor() as i32, wy.floor() as i32, true);
        let (cx, cy) = ((dot.0 - n as f32 / 2.0).round() as i32, (dot.1 - n as f32 / 2.0).round() as i32);
        if text {
            // Con trỏ chữ I
            let mut i = vec![0u32; n * n];
            for y in 0..n {
                for x in 0..n {
                    let (dx, dy) = ((x as f32 + 0.5 - n as f32 / 2.0).abs() / scale, (y as f32 + 0.5 - n as f32 / 2.0).abs() / scale);
                    if dy < 8.0 && dx < 0.7 || (7.2..8.4).contains(&dy) && dx < 3.2 {
                        i[y * n + x] = 0xff202024;
                    }
                }
            }
            blit(&i, n, cx, cy, false);
        } else {
            blit(if inside(BUTTON, at) { &ring_img } else { &dot_img }, n, cx, cy, false);
        }
        out.extend_from_slice(&img);
    }
    std::fs::write(&a[1], &out).unwrap();
    println!("{}x{}", w, h);
}
