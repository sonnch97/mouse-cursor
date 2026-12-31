//! Đo thời gian vẽ một khung: cargo run --release --example bench
use meo::{cam, chuot, nguoi_may, phu_thuy, pose, render::*};
fn main() {
    let face = Face { open: 1.0, pupil: 0.5, look: (0.0, 0.0), ..Default::default() };
    for skin in Skin::ALL {
        for unit in [48.0f32, 72.0, 96.0] {
            let mut r = Renderer::default();
            let n = 60;
            // Lấy lượt nhanh nhất trong nhiều lượt để bớt nhiễu do máy đang bận việc khác
            let mut best = f64::MAX;
            for _ in 0..8 {
                let t = std::time::Instant::now();
                for i in 0..n {
                    let k = i as f32 / n as f32;
                    let p = match skin {
                        Skin::Cat | Skin::Fox => pose::locomotion(k * 5.0, k * 10.0, 1.0, 0.3),
                        Skin::Orange => cam::pose(k * 5.0, &cam::Mix { phase: k * 10.0, amp: 1.0, ..Default::default() }, &Default::default()),
                        Skin::Mouse => chuot::pose(k * 5.0, &chuot::Mix { amp: 1.0, run: 0.5, ..Default::default() }, &Default::default()),
                        Skin::Robot => nguoi_may::pose(k * 5.0, &nguoi_may::Mix { phase: k * 10.0, amp: 1.0, ..Default::default() }, &Default::default()),
                        Skin::Witch => phu_thuy::pose(k * 5.0, &phu_thuy::Mix { run: 0.5, ..Default::default() }, &Default::default()),
                    };
                    r.render(&Scene { skin, pose: &p, yaw: k * std::f32::consts::TAU, unit, sub: (0.0, 0.0), face, alpha: 1.0, ticks: None });
                }
                best = best.min(t.elapsed().as_secs_f64() * 1000.0 / n as f64);
            }
            println!("{skin:?} cỡ {unit:>3} -> cửa sổ {:>3}px: {best:.2} ms/khung", r.size);
        }
    }
}
