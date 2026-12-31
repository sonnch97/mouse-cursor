//! Hình nhỏ vẽ thêm quanh nhân vật khi có tâm trạng: vật bay vòng quanh đầu, dấu chấm than, tim, mồ hôi, khói, bụi.
use crate::math::*;
use crate::pose::Aura;
use crate::render::{over, Cam, Scene, Skin, Ticks, PITCH};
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

/// Khoảng cách có dấu tới đa giác, âm là ở trong.
fn poly(pts: &[(f32, f32)], x: f32, y: f32) -> f32 {
    let (mut d, mut s) = (f32::MAX, 1.0f32);
    let mut j = pts.len() - 1;
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[j]);
        let (ex, ey) = (b.0 - a.0, b.1 - a.1);
        let (wx, wy) = (x - a.0, y - a.1);
        let k = clamp01((wx * ex + wy * ey) / (ex * ex + ey * ey));
        d = d.min((wx - ex * k).powi(2) + (wy - ey * k).powi(2));
        let c = [y >= a.1, y < b.1, ex * wy > ey * wx];
        if c == [true; 3] || c == [false; 3] {
            s = -s;
        }
        j = i;
    }
    s * d.sqrt()
}

/// Tia điện zíc zắc.
fn bolt(x: f32, y: f32) -> (f32, Rgb) {
    const P: [(f32, f32); 6] = [(0.20, -0.95), (-0.52, 0.14), (-0.06, 0.14), (-0.24, 0.95), (0.52, -0.20), (0.06, -0.20)];
    (poly(&P, x, y) - 0.05, mix((1.0, 0.72, 0.12), (1.0, 0.96, 0.55), smooth(0.6, -0.6, y)))
}

/// Bánh răng tám răng.
fn gear(x: f32, y: f32, turn: f32, col: Rgb) -> (f32, Rgb) {
    let l = len(x, y);
    let a = (y.atan2(x) + turn).rem_euclid(TAU / 8.0) - TAU / 16.0;
    let tooth = (l - 0.96).max((l * a.sin()).abs() - 0.17);
    let d = (l - 0.70).min(tooth).max(0.26 - l);
    (d, mix(col, (1.0, 1.0, 1.0), smooth(0.2, -0.9, y) * 0.55))
}

/// Nốt nhạc móc đơn.
fn note(x: f32, y: f32, col: Rgb) -> (f32, Rgb) {
    let (hx, hy) = (x + 0.22, y - 0.62);
    let ball = (len((hx * 0.94 - hy * 0.34) / 0.40, (hy * 0.94 + hx * 0.34) / 0.29) - 1.0) * 0.29;
    let stem = (x - 0.10).abs().max((y + 0.10).abs() - 0.72) - 0.085;
    let flag = poly(&[(0.05, -0.90), (0.62, -0.42), (0.52, 0.02), (0.40, -0.26), (0.05, -0.48)], x, y) - 0.04;
    (ball.min(stem).min(flag), col)
}

/// Pin nằm ngang, còn một vạch đỏ.
fn battery(x: f32, y: f32, lit: bool) -> (f32, Rgb) {
    let rect = |cx: f32, w: f32, h: f32| ((x - cx).abs() - w).max(y.abs() - h);
    let d = (rect(-0.06, 0.78, 0.44) - 0.06).min(rect(0.86, 0.07, 0.18));
    let col = if rect(-0.06, 0.62, 0.28) > 0.0 {
        (0.93, 0.93, 0.97)
    } else if lit && rect(-0.52, 0.13, 0.20) < 0.0 {
        (0.96, 0.24, 0.22)
    } else {
        (0.24, 0.21, 0.36)
    };
    (d, col)
}

/// Trái tim ghép bằng ô vuông.
fn pixel_heart(x: f32, y: f32) -> (f32, Rgb) {
    const ROWS: [u8; 6] = [0b0110110, 0b1111111, 0b1111111, 0b0111110, 0b0011100, 0b0001000];
    let s = 0.27;
    let (gx, gy) = (x / s + 3.5, y / s + 3.0);
    let full = |i: i32, j: i32| (0..6).contains(&j) && (0..7).contains(&i) && ROWS[j as usize] >> i & 1 == 1;
    let mut d = f32::MAX;
    for j in 0..6 {
        for i in 0..7 {
            if full(i, j) {
                d = d.min(((gx - i as f32 - 0.5).abs().max((gy - j as f32 - 0.5).abs()) - 0.5) * s);
            }
        }
    }
    let shine = gx as i32 == 1 && gy as i32 == 1;
    (d, if shine { (1.0, 0.90, 0.92) } else { (1.0, 0.45, 0.58) })
}

/// Người máy: bụi tung lên mỗi lần nhảy (vẽ trước, nằm sau lưng), nốt nhạc lúc vặn núm tai (vẽ sau).
pub(crate) fn radio(buf: &mut [u32], size: usize, sc: &Scene, ox: f32, oy: f32, front: bool) {
    let (fx, u) = (&sc.pose.fx, sc.unit);
    let cam = Cam::new(sc.yaw);
    let at = |p: V3| {
        let q = cam.dir(p);
        (ox + q.x * u, oy - q.y * u)
    };
    let p = sc.pose;
    let mut paper = Paper { buf, size };
    if !front && fx.trail > 0.03 {
        for i in 0..4 {
            let k = (fx.clock * 2.6 + i as f32 / 4.0).fract();
            let z = ((i * 3 % 4) as f32 - 1.5) * 0.14;
            let (x, y) = at(v3(-0.18 - 0.55 * k, 0.05 + 0.16 * k, z * (0.6 + k)));
            let r = (0.045 + 0.065 * k) * u;
            paper.draw(x, y, r, (0.40, 0.38, 0.50), fx.trail * smooth(0.0, 0.12, k) * (1.0 - smooth(0.35, 1.0, k)), |x, y| puff(x, y, (0.86, 0.86, 0.92)));
        }
    }
    if front && fx.orbit > 0.03 {
        const COL: [Rgb; 3] = [(1.0, 0.80, 0.25), (1.0, 0.52, 0.46), (0.46, 0.88, 0.82)];
        for i in 0..3 {
            let clock = fx.clock * 0.85 + i as f32 / 3.0;
            let k = clock.fract();
            let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
            let (hx, hy) = at(p.head);
            let x = hx + (dir * (0.36 + 0.14 * k) + 0.05 * (k * 9.0).sin()) * u;
            let y = hy - (0.20 + 0.50 * k) * u;
            let tip = 0.25 * (k * 9.0).sin();
            paper.draw(x, y, 0.105 * u * smooth(0.0, 0.15, k), (0.15, 0.11, 0.28), fx.orbit * smooth(0.02, 0.15, k) * (1.0 - smooth(0.65, 1.0, k)), |x, y| note(x + tip * y, y, COL[i]));
        }
    }
}

/// Tia điện và ốc vít văng ra từ chỗ chấm khi người máy đập tay.
pub(crate) fn zap(buf: &mut [u32], size: usize, unit: f32, cx: f32, cy: f32, k: Ticks) {
    let n = if k.big { 10 } else { 5 };
    let grow = 1.0 - (1.0 - k.t).powi(3);
    let away = k.at.1.atan2(k.at.0);
    let mut paper = Paper { buf, size };
    for i in 0..n {
        let a = if k.big { i as f32 / n as f32 * TAU + 0.2 } else { away + (i as f32 - 2.0) * 0.66 };
        let far = (0.20 + if k.big { 0.48 } else { 0.24 } * grow) * unit;
        let x = cx + a.cos() * far;
        let y = cy + a.sin() * far * lerp(1.0, PITCH.sin() + 0.25, 0.5);
        let fade = 1.0 - smooth(0.60, 1.0, k.t);
        let r = (if k.big { 0.105 } else { 0.090 }) * unit * (1.0 - 0.35 * k.t);
        if i % 2 == 0 {
            // Tia chĩa ra ngoài
            let (s, c) = (a - TAU / 4.0).sin_cos();
            paper.draw(x, y, r, (0.42, 0.20, 0.10), fade, |x, y| bolt(x * c + y * s, y * c - x * s));
        } else {
            let turn = k.t * 4.0 + i as f32;
            paper.draw(x, y, r * 0.66, (0.15, 0.11, 0.28), fade, |x, y| gear(x, y, turn, (0.62, 0.64, 0.78)));
        }
    }
}

/// Miếng phô mai tam giác có lỗ.
fn cheese(x: f32, y: f32) -> (f32, Rgb) {
    let d = poly(&[(-0.92, 0.10), (0.62, -0.68), (0.92, -0.14), (0.92, 0.60), (-0.92, 0.60)], x, y) - 0.05;
    let cut = 0.10 - (x + 0.92) * 0.13; // mép giữa mặt trên và mặt trước
    let hole = |cx: f32, cy: f32, r: f32| len(x - cx, y - cy) < r;
    let col = if y < cut {
        (1.0, 0.92, 0.55)
    } else if hole(-0.38, 0.36, 0.15) || hole(0.20, 0.20, 0.19) || hole(0.62, 0.44, 0.13) {
        (0.90, 0.55, 0.08)
    } else {
        (1.0, 0.77, 0.20)
    };
    (d, col)
}

/// Chuột: ria mép, và miếng phô mai đang gặm.
pub(crate) fn whiskers(buf: &mut [u32], size: usize, sc: &Scene, ox: f32, oy: f32) {
    let u = sc.unit;
    let cam = Cam::new(sc.yaw);
    let p = sc.pose;
    let s = p.head_f.cross(p.head_u);
    let at = |q: V3| {
        let v = cam.dir(p.head + p.head_f * q.x + p.head_u * q.y + s * q.z);
        (ox + v.x * u, oy - v.y * u)
    };
    let sniff = p.fx.wand[0];
    // Cỡ biểu tượng nhỏ thì ria chỉ làm nhòe mặt
    let fine = smooth(26.0, 44.0, u);
    for side in [-1.0f32, 1.0] {
        // Bên khuất sau mõm thì không vẽ
        let out = cam.dir(s * side + p.head_f * 0.35).z;
        let a = smooth(-0.25, 0.10, out) * sc.alpha * fine;
        if a <= 0.01 {
            continue;
        }
        for i in 0..3 {
            let k = i as f32 - 1.0;
            let (x0, y0) = at(v3(0.215, -0.060 + 0.018 * k, 0.045 * side));
            let (x1, y1) = at(v3(0.165 + 0.02 * k, -0.075 + 0.075 * k + 0.015 * sniff, 0.255 * side));
            line(buf, size, (x0, y0), (x1, y1), (u * 0.0085).max(0.42), (0.50, 0.24, 0.34), a * 0.80);
        }
    }
    let eat = p.fx.orbit;
    if eat > 0.05 {
        let (x, y) = at(v3(0.300, -0.165, 0.0));
        let nib = 0.006 * (p.fx.clock * 21.0).sin() * u;
        Paper { buf, size }.draw(x, y + nib, 0.135 * u * smooth(0.05, 0.6, eat), (0.45, 0.22, 0.04), eat, cheese);
    }
}

/// Đoạn thẳng mảnh, mờ dần về phía ngọn.
fn line(buf: &mut [u32], size: usize, a: (f32, f32), b: (f32, f32), half: f32, col: Rgb, alpha: f32) {
    let sz = size as i32;
    let pad = half + 1.0;
    let (ex, ey) = (b.0 - a.0, b.1 - a.1);
    let l2 = (ex * ex + ey * ey).max(1e-4);
    for y in ((a.1.min(b.1) - pad) as i32).max(0)..((a.1.max(b.1) + pad) as i32 + 1).min(sz) {
        for x in ((a.0.min(b.0) - pad) as i32).max(0)..((a.0.max(b.0) + pad) as i32 + 1).min(sz) {
            let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
            let k = clamp01((px * ex + py * ey) / l2);
            let d = len(px - ex * k, py - ey * k) - half;
            let o = &mut buf[(y * sz + x) as usize];
            *o = over(*o, col, clamp01(0.5 - d) * alpha * (1.0 - 0.45 * k));
        }
    }
}

/// Vụn phô mai văng lên từ chỗ chấm khi chuột đập tay.
pub(crate) fn crumbs(buf: &mut [u32], size: usize, unit: f32, cx: f32, cy: f32, k: Ticks) {
    let (sp, cp) = PITCH.sin_cos();
    let n = if k.big { 9 } else { 5 };
    let away = (k.at.1 / sp).atan2(k.at.0);
    let mut paper = Paper { buf, size };
    for i in 0..n {
        let h = |m: f32| ((i as f32 * 12.9898 + m).sin() * 43758.547).rem_euclid(1.0);
        let a = if k.big { i as f32 / n as f32 * TAU + h(1.0) * 0.4 } else { away + (i as f32 - 2.0) * 0.58 + h(1.0) * 0.2 };
        let far = (0.30 + 0.22 * h(2.0)) * if k.big { 1.4 } else { 1.0 };
        let high = (0.18 + 0.20 * h(3.0)) * if k.big { 1.5 } else { 1.0 };
        let t = k.t;
        let run = 0.12 + far * t.powf(0.8);
        let x = cx + a.cos() * run * unit;
        let y = cy + (a.sin() * run * sp - high * 4.0 * t * (1.0 - t) * cp) * unit;
        let fade = 1.0 - smooth(0.70, 1.0, t);
        let tip = (h(4.0) - 0.5) * 1.6 + t * 3.0 * (h(5.0) - 0.5);
        let (s, c) = tip.sin_cos();
        let r = if i % 2 == 0 { 0.095 } else { 0.060 } * unit * (1.0 - 0.3 * t);
        paper.draw(x, y, r, (0.45, 0.22, 0.04), fade, |x, y| cheese(x * c + y * s, y * c - x * s));
    }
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
        Skin::Robot => (0.36, 0.36),
        Skin::Mouse => (0.36, 0.30),
    };
    let mut p = Paper { buf, size };
    const DARK: Rgb = (0.20, 0.13, 0.22);
    match mood {
        Mood::Dizzy => {
            // Mỗi nhân vật có thứ bay quanh đầu riêng: cá, lửa hồ ly, lát cam, sao, bánh răng, phô mai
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
                    Skin::Mouse => p.draw(x, y, r * 1.20, (0.45, 0.22, 0.04), a, cheese),
                    Skin::Robot => p.draw(x, y, r * 1.12, (0.15, 0.11, 0.28), a, |x, y| gear(x, y, ang * 1.6, if i % 2 == 0 { (1.0, 0.76, 0.20) } else { (0.62, 0.64, 0.80) })),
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
                let (r, shape) = if sc.skin == Skin::Robot { (r * 1.15, pixel_heart as fn(f32, f32) -> (f32, Rgb)) } else { (r, heart as _) };
                p.draw(x, y, r, (0.50, 0.10, 0.22), a * (1.0 - smooth(0.65, 1.0, k)), shape);
            }
        }
        Mood::Tired if front && sc.skin == Skin::Robot => {
            // Hết pin: cục pin nhấp nháy trên đầu
            let lit = (t * 2.6).fract() < 0.6;
            p.draw(hx, hy - (top + 0.17 + 0.012 * (t * 5.0).sin()) * u, 0.175 * u, (0.15, 0.11, 0.28), a, |x, y| battery(x, y, lit));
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
        Mood::Dragged if !front && sc.skin == Skin::Robot => {
            // Bàn chân sắt cà xuống đất toé lửa
            for i in 0..5 {
                let clock = t * 3.1 + i as f32 / 5.0;
                let (k, turn) = (clock.fract(), clock.floor());
                let jit = |m: f32| ((i as f32 * 12.9898 + turn * 7.1 + m).sin() * 43758.547).rem_euclid(1.0);
                let far = 0.62 + (0.25 + 0.35 * jit(1.0)) * k;
                let high = 0.04 + (0.55 + 0.6 * jit(2.0)) * k * (1.0 - k);
                let (x, y) = at(v3(-far, high, 0.16 * (if i % 2 == 0 { 1.0 } else { -1.0 }) + 0.2 * (jit(3.0) - 0.5) * k));
                let tip = 6.0 * jit(4.0);
                let (s, c) = tip.sin_cos();
                p.draw(x, y, 0.080 * u * (1.0 - 0.5 * k), (0.55, 0.22, 0.06), a * (1.0 - smooth(0.6, 1.0, k)), |x, y| bolt(x * c + y * s, y * c - x * s));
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
