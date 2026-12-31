//! Vẽ bảng dáng để xem thử: cargo run --release --example sheet -- out.rgba unit
use meo::{math::*, pose, render::*};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let unit: f32 = a[2].parse().unwrap();
    let skin = if a.get(3).is_some() { Skin::Fox } else { Skin::Cat };
    let n = Renderer::window_size(unit);
    let (cols, rows) = (8usize, 10usize);
    let bg = |x: usize| if x < cols * n * 3 / 4 { [238u8, 238, 238] } else { [30u8, 31, 36] };
    let mut img = vec![0u8; cols * n * rows * n * 3];
    let mut r = Renderer::default();
    let t0 = std::time::Instant::now();
    let mut frames = 0;
    for row in 0..rows {
        for col in 0..cols {
            let k = col as f32 / cols as f32;
            let yaw = k * std::f32::consts::TAU;
            let mut ticks = None;
            let mut face = Face { open: 1.0, pupil: 0.5, look: (0.0, 0.0) };
            let p = match row {
                0 => pose::locomotion(1.0, 0.0, 0.0, 0.0),
                1 => pose::locomotion(k * 2.0, k, 1.0, 0.0),
                2 => pose::locomotion(k * 2.0, k, 1.0, 1.0),
                3 => pose::sit(k * 3.0, if col >= 4 { 1.0 } else { 0.0 }),
                4 => pose::ball(yaw),
                5 => { face.open = 0.0; pose::sleep(1.0) }
                _ => {
                    // 6: trái đập, 7: phải đập, 8: trái giơ, 9: phải giơ; cột = hướng của mèo
                    let mut p = pose::locomotion(1.0, 0.0, 0.0, 0.0);
                    let dot = (yaw.cos() * 0.74, yaw.sin() * if yaw.sin() < 0.0 { 1.22 } else { 0.40 } - 0.12);
                    let aim = |side: f32| screen_to_reach(dot.0 * 0.86, dot.1 * 0.86, yaw, p.chest + v3(0.14, -0.16, 0.09 * side), 0.47);
                    let t = [aim(-1.0), aim(1.0)];
                    let on = |r: usize| if row == r { 1.0 } else { 0.0 };
                    p.slap([on(6), on(7)], [on(8), on(9)], t, [-1.0, 1.0].map(|s| wave_point(yaw, s)));
                    if row < 8 { ticks = Some(Ticks { at: dot, t: 0.4, big: false }); }
                    p
                }
            };
            let y = match row { 1 | 2 => 0.35, 4 => 0.5, _ => yaw };
            r.render(&Scene { skin, pose: &p, yaw: y, unit, sub: (0.0, 0.0), face, alpha: 1.0, ticks });
            frames += 1;
            for yy in 0..n {
                for xx in 0..n {
                    let s = r.buf[yy * n + xx];
                    let (gx, gy) = (col * n + xx, row * n + yy);
                    let al = (s >> 24) as f32 / 255.0;
                    let b = bg(gx);
                    for c in 0..3 {
                        let v = ((s >> (16 - 8 * c)) & 255) as f32 + b[c] as f32 * (1.0 - al);
                        img[(gy * cols * n + gx) * 3 + c] = v.min(255.0) as u8;
                    }
                }
            }
        }
    }
    eprintln!("{} px, {:.3} ms/khung", n, t0.elapsed().as_secs_f64() * 1000.0 / frames as f64);
    std::fs::write(&a[1], &img).unwrap();
    println!("{}x{}", cols * n, rows * n);
}
