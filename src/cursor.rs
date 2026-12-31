//! Vẽ hình thay cho con trỏ mặc định: chấm đen, vòng tròn (khi trỏ vào nút/đường dẫn), chấm bận.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Dot,
    Ring,
    Busy,
}

/// Trả về bitmap BGRA (alpha KHÔNG nhân sẵn, đúng kiểu con trỏ Windows cần), cạnh `size`.
pub fn draw(kind: Kind, size: usize, scale: f32) -> Vec<u32> {
    let mut out = vec![0u32; size * size];
    let c = size as f32 / 2.0;
    let edge = 1.3 * scale.sqrt();
    for y in 0..size {
        for x in 0..size {
            let (px, py) = (x as f32 + 0.5 - c, y as f32 + 0.5 - c);
            let r = (px * px + py * py).sqrt();
            let d = match kind {
                Kind::Dot => r - 4.1 * scale,
                Kind::Ring => (r - 6.2 * scale).abs() - 1.25 * scale,
                Kind::Busy => {
                    let (qx, qy) = (px - 8.5 * scale, py - 8.5 * scale);
                    let mut arc = ((qx * qx + qy * qy).sqrt() - 3.6 * scale).abs() - 0.9 * scale;
                    if qx > 0.0 && qy < 0.0 {
                        arc = arc.max(0.8 * scale); // chừa một góc hở cho giống vòng chờ
                    }
                    (r - 4.1 * scale).min(arc)
                }
            };
            let ink = (0.5 - d).clamp(0.0, 1.0);
            let all = (0.5 + edge - d).clamp(0.0, 1.0);
            if all > 0.0 {
                let a = (all * if ink > 0.0 { 1.0 } else { 0.92 }).max(ink);
                let v = (255.0 * (1.0 - ink) + 16.0 * ink) as u32;
                out[y * size + x] = (((a * 255.0) as u32) << 24) | (v << 16) | (v << 8) | v;
            }
        }
    }
    out
}
