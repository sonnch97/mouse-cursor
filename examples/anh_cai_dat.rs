//! Vẽ ảnh bên trái của bộ cài: cargo run --release --example anh_cai_dat -- cai-dat/anh.bmp
use meo::{cam, chuot, nguoi_may, phu_thuy, pose, render::*};

// Khung ảnh của NSIS là 164 x 314 và được kéo theo tỉ lệ màn hình; vẽ to gấp rưỡi cho đỡ mờ
const K: f32 = 1.5;
const W: usize = 246;
const H: usize = 471;

fn main() {
    let out = std::env::args().nth(1).expect("thiếu tên tệp .bmp");
    // Nền kem, nhạt dần xuống dưới
    let mut img: Vec<[f32; 3]> = (0..W * H).map(|i| (i / W) as f32 / H as f32).map(|t| [253.0 - 9.0 * t, 241.0 - 16.0 * t, 230.0 - 22.0 * t]).collect();
    let mut r = Renderer::default();
    let face = Face { open: 1.0, pupil: 0.62, look: (0.0, 0.0), ..Default::default() };
    for (skin, cx, cy, yaw) in [(Skin::Witch, 74.0, 72.0, 1.0f32), (Skin::Robot, 118.0, 128.0, 2.1), (Skin::Fox, 48.0, 176.0, 1.0), (Skin::Orange, 118.0, 206.0, 2.1), (Skin::Mouse, 62.0, 246.0, 1.0), (Skin::Cat, 92.0, 300.0, 1.0)] {
        let unit = 50.0 * K;
        let (cx, cy): (f32, f32) = (cx * K, cy * K);
        let p = match skin {
            Skin::Cat | Skin::Fox => pose::sit(0.4, 0.0),
            Skin::Orange => cam::pose(0.4, &cam::Mix { sit: 1.0, ..Default::default() }, &Default::default()),
            Skin::Mouse => chuot::pose(0.4, &chuot::Mix { sit: 1.0, ..Default::default() }, &Default::default()),
            Skin::Robot => nguoi_may::pose(0.4, &Default::default(), &Default::default()),
            Skin::Witch => phu_thuy::pose(0.4, &phu_thuy::Mix { run: 0.25, ..Default::default() }, &Default::default()),
        };
        let n = Renderer::window_size(unit);
        r.render(&Scene { skin, pose: &p, yaw, unit, sub: (0.0, 0.0), face, alpha: 1.0, ticks: None });
        let (x0, y0) = (cx - n as f32 * FEET.0, cy - n as f32 * FEET.1);
        for y in 0..n {
            for x in 0..n {
                let (gx, gy) = (x as i32 + x0 as i32, y as i32 + y0 as i32);
                if gx < 0 || gy < 0 || gx >= W as i32 || gy >= H as i32 {
                    continue;
                }
                let s = r.buf[y * n + x];
                let al = (s >> 24) as f32 / 255.0;
                for (c, v) in img[gy as usize * W + gx as usize].iter_mut().enumerate() {
                    *v = ((s >> (16 - 8 * c)) & 255) as f32 + *v * (1.0 - al);
                }
            }
        }
        if skin == Skin::Cat {
            dot(&mut img, cx + 46.0 * K, cy + 6.0 * K);
        }
    }
    let row = (W * 3 + 3) & !3;
    let mut b = b"BM".to_vec();
    for v in [54 + row * H, 0, 54, 40, W, H] {
        b.extend((v as u32).to_le_bytes());
    }
    b.extend([1, 0, 24, 0]);
    for v in [0, row * H, 2835, 2835, 0, 0] {
        b.extend((v as u32).to_le_bytes());
    }
    for y in (0..H).rev() {
        let mut line: Vec<u8> = img[y * W..(y + 1) * W].iter().flat_map(|p| [p[2], p[1], p[0]]).map(|v| v.clamp(0.0, 255.0).round() as u8).collect();
        line.resize(row, 0);
        b.extend(line);
    }
    std::fs::write(out, b).unwrap();
}

/// Chấm đen có viền trắng, như con trỏ của app.
fn dot(img: &mut [[f32; 3]], cx: f32, cy: f32) {
    for y in 0..H {
        for x in 0..W {
            let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            for (rad, col) in [(6.6 * K, 255.0), (5.4 * K, 17.0)] {
                let a = (rad - d + 0.5).clamp(0.0, 1.0);
                for v in &mut img[y * W + x] {
                    *v = *v * (1.0 - a) + col * a;
                }
            }
        }
    }
}
