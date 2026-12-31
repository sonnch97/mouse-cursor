//! Hình nhỏ vẽ thêm quanh nhân vật khi có tâm trạng: vật bay vòng quanh đầu, dấu chấm than, tim, mồ hôi, khói, bụi.
use crate::math::*;
use crate::pose::Aura;
use crate::render::{over, Cam, Scene, Skin};
use crate::tam_trang::Mood;
use std::f32::consts::TAU;

type Rgb = (f32, f32, f32);

struct Paper<'a> {
    buf: &'a mut [u32],
    size: usize,
}

impl Paper<'_> {
    /// Tô một hình có tâm (x, y), nằm gọn trong bán kính `r`. `f` nhận toạ độ chia cho `r` (y xuống),
    /// trả về khoảng cách tới mép (cũng chia cho `r`) và màu.
    #[allow(clippy::too_many_arguments)]
    fn draw(&mut self, x: f32, y: f32, r: f32, line: Rgb, a: f32, f: impl Fn(f32, f32) -> (f32, Rgb)) {
        let sz = self.size as i32;
        let edge = (r * 0.20).clamp(0.75, 2.4);
        let b = r * 1.05 + edge + 1.0;
        // Gần mép cửa sổ thì mờ dần, không bị cắt ngang
        let room = x.min(y).min(sz as f32 - x).min(sz as f32 - y) - b;
        let a = a * clamp01(room / (r * 0.5 + 1.0) + 0.2);
        if a <= 0.01 || r < 0.5 {
            return;
        }
        for py in ((y - b) as i32).max(0)..((y + b) as i32 + 1).min(sz) {
            for px in ((x - b) as i32).max(0)..((x + b) as i32 + 1).min(sz) {
                let (d, col) = f((px as f32 + 0.5 - x) / r, (py as f32 + 0.5 - y) / r);
                let d = d * r;
                let o = &mut self.buf[(py * sz + px) as usize];
                *o = over(*o, line, clamp01(0.5 + edge - d) * a * 0.9);
                *o = over(*o, col, clamp01(0.5 - d) * a);
            }
        }
    }
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    (lerp(a.0, b.0, t), lerp(a.1, b.1, t), lerp(a.2, b.2, t))
}
fn len(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}

/// Con cá nhỏ, `s` = 1 bơi sang phải, -1 sang trái.
fn fish(x: f32, y: f32, s: f32) -> (f32, Rgb) {
    let x = x * s;
    let body = (len((x - 0.18) / 0.72, y / 0.44) - 1.0) * 0.44;
    let k = -0.36 - x; // đuôi xoè về phía sau
    let tail = (y.abs() - 0.10 - k.max(0.0) * 0.80).max(-k).max(k - 0.58) * 0.8;
    let eye = len(x - 0.55, y + 0.10) - 0.11;
    let col = mix((0.30, 0.62, 0.92), (0.72, 0.90, 1.0), smooth(-0.05, 0.25, y));
    (body.min(tail), if eye < 0.0 { (0.10, 0.12, 0.25) } else { col })
}

/// Hình giọt: chóp nhọn ở trên. Dùng cho lửa hồ ly và mồ hôi.
fn drop(x: f32, y: f32, outer: Rgb, inner: Rgb) -> (f32, Rgb) {
    let ball = len(x, y - 0.35) - 0.60;
    let t = clamp01((y + 0.98) / 1.15);
    let cone = (x.abs() - 0.56 * t * t.sqrt()) * 0.85;
    let d = if y < 0.10 { cone.max(-0.98 - y) } else { ball };
    (d.min(ball), mix(inner, outer, smooth(0.12, 0.52, len(x, (y - 0.38) * 0.85))))
}

/// Lát cam cắt ngang.
fn slice(x: f32, y: f32, turn: f32) -> (f32, Rgb) {
    let l = len(x, y);
    let a = (y.atan2(x) + turn).rem_euclid(TAU / 6.0) - TAU / 12.0;
    let rib = (l * a.sin()).abs();
    let rib = (l * (TAU / 12.0 - a.abs()).sin()).min(rib + 1.0);
    let c = if l > 0.80 {
        (0.96, 0.50, 0.07)
    } else if l > 0.68 || rib < 0.075 {
        (1.0, 0.92, 0.70)
    } else {
        (1.0, 0.68, 0.16)
    };
    (l - 0.95, c)
}

fn heart(x: f32, y: f32) -> (f32, Rgb) {
    let (px, py) = ((x * 0.62).abs(), (0.86 - y) * 0.62);
    let d = if px + py > 1.0 {
        len(px - 0.25, py - 0.75) - std::f32::consts::SQRT_2 / 4.0
    } else {
        let m = 0.5 * (px + py).max(0.0);
        len(px, py - 1.0).min(len(px - m, py - m)) * (px - py).signum()
    };
    (d / 0.62, mix((1.0, 0.42, 0.56), (1.0, 0.74, 0.80), smooth(-0.05, -0.5, y)))
}

/// Cụm khói hay bụi.
fn puff(x: f32, y: f32, col: Rgb) -> (f32, Rgb) {
    let d = (len(x + 0.38, y - 0.18) - 0.50).min(len(x - 0.36, y - 0.22) - 0.46).min(len(x - 0.02, y + 0.26) - 0.54);
    (d, mix(col, (1.0, 1.0, 1.0), smooth(0.4, -0.6, y)))
}

/// Dấu chấm than, hơi loe ở trên.
fn bang(x: f32, y: f32) -> (f32, Rgb) {
    let t = clamp01((y + 0.80) / 1.0);
    let bar = len(x, y - (-0.80 + t)) - lerp(0.235, 0.135, t);
    let dot = len(x, y - 0.72) - 0.215;
    (bar.min(dot), mix((1.0, 0.45, 0.25), (0.93, 0.20, 0.18), smooth(-0.8, 0.9, y)))
}

/// Vẽ hiệu ứng của tâm trạng đang có. Gọi hai lần: trước (`front` = false) và sau khi vẽ nhân vật.
pub(crate) fn draw(buf: &mut [u32], size: usize, sc: &Scene, ox: f32, oy: f32, front: bool) {
    let Some(Aura { mood, amount: a, t }) = sc.pose.aura else { return };
    if a < 0.02 {
        return;
    }
    let u = sc.unit;
    let cam = Cam::new(sc.yaw);
    let at = |p: V3| {
        let q = cam.dir(p);
        (ox + q.x * u, oy - q.y * u)
    };
    let (hx, hy) = at(sc.pose.head);
    // Đỉnh đầu cao hơn tâm đầu bao nhiêu, và đầu rộng bao nhiêu
    let (top, wide) = match sc.skin {
        Skin::Cat => (0.34, 0.30),
        Skin::Fox => (0.40, 0.30),
        Skin::Orange => (0.46, 0.34),
        Skin::Witch => (0.42, 0.34),
    };
    let mut p = Paper { buf, size };
    const DARK: Rgb = (0.20, 0.13, 0.22);
    match mood {
        Mood::Dizzy => {
            // Mỗi nhân vật có thứ bay quanh đầu riêng: cá, lửa hồ ly, lát cam, sao
            let n = 4;
            for i in 0..n {
                let ang = t * 5.0 + i as f32 / n as f32 * TAU;
                let (s, c) = ang.sin_cos();
                if (s > 0.0) != front {
                    continue;
                }
                let (x, y) = (hx + c * (wide + 0.13) * u, hy - top * u + s * 0.13 * u);
                let r = 0.105 * u * (1.0 + 0.14 * s) * a;
                match sc.skin {
                    Skin::Cat => p.draw(x, y, r * 1.15, (0.10, 0.16, 0.36), a, |x, y| fish(x, y, if s > 0.0 { -1.0 } else { 1.0 })),
                    Skin::Fox => p.draw(x, y, r * 1.10, (0.16, 0.20, 0.55), a, |x, y| drop(x + 0.10 * (y - 0.4) * (t * 17.0 + i as f32).sin(), y, (0.30, 0.55, 1.0), (0.90, 0.98, 1.0))),
                    Skin::Orange => p.draw(x, y, r, (0.45, 0.16, 0.03), a, |x, y| slice(x, y, ang)),
                    Skin::Witch => crate::phu_thuy::star(p.buf, size, x, y, r * 1.12, ang * 0.7, crate::phu_thuy::STARS[i % 3], a),
                }
            }
        }
        Mood::Startled if front => {
            let pop = 1.0 + 0.45 * (1.0 - smooth(0.0, 0.16, t));
            let r = 0.21 * u * pop;
            p.draw(hx + (wide + 0.10) * u, hy - (top + 0.05) * u, r, DARK, a, bang);
        }
        Mood::Petted if front => {
            for i in 0..3 {
                let k = (t * 0.75 + i as f32 * 0.37).fract();
                let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
                let x = hx + (dir * (wide * 0.75 + 0.10 * k) + 0.05 * (t * 5.0 + i as f32 * 2.0).sin()) * u;
                let y = hy - (top * 0.65 + 0.48 * k) * u;
                let r = (0.075 + 0.035 * (i as f32 * 1.7).sin().abs()) * u * smooth(0.0, 0.18, k);
                p.draw(x, y, r, (0.50, 0.10, 0.22), a * (1.0 - smooth(0.65, 1.0, k)), heart);
            }
        }
        Mood::Tired if front => {
            for i in 0..3 {
                let k = (t * 1.15 + i as f32 / 3.0).fract();
                let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
                let x = hx + dir * (wide * 0.80 + 0.22 * k) * u;
                let y = hy - (top * 0.45 + 0.55 * k * (1.0 - k) * 2.0 - 0.18 * k * k) * u;
                p.draw(x, y, 0.082 * u, (0.10, 0.28, 0.52), a * smooth(0.0, 0.12, k) * (1.0 - smooth(0.70, 1.0, k)), |x, y| drop(x, y, (0.45, 0.78, 1.0), (0.92, 0.98, 1.0)));
            }
        }
        Mood::Angry if front => {
            // Khói phì ra hai bên đầu, từng đợt
            for i in 0..4 {
                let k = (t * 1.9 + (i / 2) as f32 * 0.5).fract();
                let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
                let x = hx + dir * (wide * 0.72 + 0.30 * k) * u;
                let y = hy - (top * 0.72 + 0.26 * k) * u;
                let r = (0.075 + 0.085 * k) * u;
                p.draw(x, y, r, (0.42, 0.40, 0.46), a * smooth(0.0, 0.12, k) * (1.0 - smooth(0.45, 1.0, k)), |x, y| puff(x, y, (0.84, 0.84, 0.88)));
            }
        }
        Mood::Dragged if !front => {
            // Bụi cuốn lên phía sau
            for i in 0..4 {
                let k = (t * 2.3 + i as f32 / 4.0).fract();
                let z = ((i * 5 % 4) as f32 - 1.5) * 0.12;
                let (x, y) = at(v3(-0.45 - 0.55 * k, 0.05 + 0.20 * k, z));
                let r = (0.060 + 0.080 * k) * u;
                p.draw(x, y, r, (0.45, 0.38, 0.32), a * smooth(0.0, 0.10, k) * (1.0 - smooth(0.40, 1.0, k)), |x, y| puff(x, y, (0.80, 0.72, 0.62)));
            }
        }
        _ => {}
    }
}
