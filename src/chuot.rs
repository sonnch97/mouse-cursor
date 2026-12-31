//! Chuột hồng: thân hình giọt nước, tai tròn, mõm nhọn, đuôi dài.
//! Dáng, chuyển động riêng, hình khối và màu. Miếng phô mai và ria mép vẽ ở `hieu_ung.rs`.
//!
//! Dùng chung khung `Pose` của mèo; đuôi có 11 điểm: `tail` là nửa gốc, `brush` nối tiếp là nửa chóp.
use crate::cam::settle;
use crate::math::*;
use crate::pose::{Fx, Leg, Pose, TAIL};
use crate::render::{light, swirl, Cam, Head, Renderer, Scene};
use crate::tam_trang::Mood;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const HEAD_R: V3 = v3(0.205, 0.180, 0.200);
/// Số điểm của đuôi và độ dài một đốt.
const N: usize = 2 * TAIL - 1;
const SEG: f32 = 0.112;

const FUR: u8 = 0;
const EAR: u8 = 1;
const SKIN: u8 = 2;
const NOSE: u8 = 3;
const TOOTH: u8 = 4;

#[derive(Clone, Copy, Default)]
pub struct Mix {
    pub amp: f32,
    pub run: f32,
    /// Đứng bằng hai chân sau, đánh hơi.
    pub sit: f32,
    /// Ôm miếng phô mai gặm.
    pub wash: f32,
    /// Chạy vòng tròn đuổi đuôi mình.
    pub chase: f32,
    pub sleep: f32,
    /// Mức của từng tâm trạng, theo thứ tự `Mood::ALL`, và đã bao lâu.
    pub mood: [f32; 6],
    pub mood_t: f32,
}

/// Chuyển động riêng: chân guồng nhanh, xoay vòng đuổi đuôi, đuôi văng theo hướng rẽ.
#[derive(Clone, Copy, Default)]
pub struct Motion {
    /// Góc chạy vòng tròn.
    pub spin: f32,
    /// Quay mặt ra phía người xem lúc nghỉ.
    pub turn: f32,
    step: f32,
    swing: f32,
    swing_v: f32,
    last_yaw: f32,
}

impl Motion {
    pub fn step(&mut self, dt: f32, speed: f32, yaw: f32, spin: Option<f32>, lounge: bool) {
        match spin {
            Some(a) => self.spin = a,
            None if self.spin != 0.0 => settle(&mut self.spin, 8.0, dt),
            None => {}
        }
        // Chân ngắn nên guồng nhanh hơn mèo nhiều
        let hz = (speed * 1.9).clamp(0.0, 7.5).max(if spin.is_some() { 6.5 } else { 0.0 });
        self.step = (self.step + hz * dt).fract();
        let off = wrap_pi(yaw - FRAC_PI_2);
        let want = if lounge { off.signum() * off.abs().clamp(0.30, 0.95) - off } else { 0.0 };
        self.turn += (want - self.turn) * ease(if lounge { 7.0 } else { 14.0 }, dt);
        let rate = if dt > 1e-5 { wrap_pi(yaw - self.last_yaw) / dt } else { 0.0 };
        self.last_yaw = yaw;
        for _ in 0..4 {
            let h = dt / 4.0;
            let goal = (rate * 0.10).clamp(-0.9, 0.9);
            self.swing_v += (140.0 * (goal - self.swing) - 10.0 * self.swing_v) * h;
            self.swing += self.swing_v * h;
        }
    }

    pub fn lively(&self) -> bool {
        self.spin != 0.0 || self.swing.abs() > 0.02 || self.swing_v.abs() > 0.2
    }
}

fn side(i: usize) -> f32 {
    if i % 2 == 0 {
        1.0
    } else {
        -1.0
    }
}

/// Đuôi dựng từ gốc: mỗi đốt có góc ngẩng và góc lệch sang bên, đo từ hướng thẳng ra sau.
fn tail(root: V3, f: impl Fn(f32) -> (f32, f32)) -> [V3; N] {
    let mut p = root;
    let mut out = [p; N];
    for (i, q) in out.iter_mut().enumerate().skip(1) {
        let ((se, ce), (sa, ca)) = {
            let (e, a) = f((i as f32 - 0.5) / (N - 1) as f32);
            (e.sin_cos(), a.sin_cos())
        };
        p = p + v3(-ce * ca, se, ce * sa) * SEG;
        p.y = p.y.max(0.035);
        *q = p;
    }
    out
}

fn set_tail(p: &mut Pose, t: [V3; N]) {
    p.tail.copy_from_slice(&t[..TAIL]);
    p.brush.copy_from_slice(&t[TAIL - 1..]);
}

fn get_tail(p: &Pose) -> [V3; N] {
    std::array::from_fn(|i| if i < TAIL { p.tail[i] } else { p.brush[i + 1 - TAIL] })
}

/// Đuôi lúc rảnh: vểnh lên rồi cuộn lại như dấu hỏi.
fn curl(root: V3, t: f32) -> [V3; N] {
    let sway = (t * 1.7).sin();
    tail(root, |k| (-0.55 + 3.5 * k * k + 0.10 * sway * k, 0.35 * (t * 1.3 - 2.0 * k).sin() * k))
}

fn put(p: &mut Pose, pelvis: V3, chest: V3, head: V3) {
    p.pelvis = pelvis;
    p.chest = chest;
    p.mid = pelvis.lerp(chest, 0.5) + v3(0.0, 0.015, 0.0);
    p.head = head;
    for i in 0..4 {
        let s = side(i);
        p.legs[i].hip = if i < 2 { chest + v3(0.03, -0.07, 0.10 * s) } else { pelvis + v3(0.02, -0.10, 0.13 * s) };
    }
}

fn feet(p: &mut Pose, front: impl Fn(f32) -> V3, hind: impl Fn(f32) -> V3) {
    for i in 0..4 {
        let s = side(i);
        let q = if i < 2 { front(s) } else { hind(s) };
        p.legs[i].foot = v3(q.x, q.y, q.z * s);
    }
}

/// Đứng bốn chân, thân thấp.
fn base() -> Pose {
    let o = v3(0.0, 0.0, 0.0);
    let mut p = Pose {
        pelvis: o,
        mid: o,
        chest: o,
        r_pelvis: 0.255,
        r_mid: 0.235,
        r_chest: 0.190,
        head: o,
        head_f: v3(1.0, -0.04, 0.0),
        head_u: v3(0.0, 1.0, 0.0),
        legs: [Leg { hip: o, foot: o, r: 0.060 }; 4],
        tail: [o; TAIL],
        brush: [o; TAIL],
        fan: 1.0,
        fan_axis: v3(1.0, 0.0, 0.0),
        ears_back: 0.0,
        squash: 0.0,
        fx: Fx::default(),
        aura: None,
    };
    put(&mut p, v3(-0.17, 0.285, 0.0), v3(0.13, 0.275, 0.0), v3(0.33, 0.385, 0.0));
    feet(&mut p, |_| v3(0.22, 0.045, 0.11), |_| v3(-0.10, 0.045, 0.19));
    p
}

/// Rón rén, chạy thì rạp người guồng chân, đuôi duỗi ra lượn sóng.
fn scurry(t: f32, x: &Mix, step: f32) -> Pose {
    let mut p = base();
    let a = step * TAU;
    let br = (t * 3.0).sin() * 0.006 * (1.0 - x.amp);
    let hop = (a * 2.0).cos() * 0.014 * x.amp;
    let low = 0.035 * x.run;
    put(
        &mut p,
        v3(-0.17 - 0.05 * x.run, 0.285 + br + hop - low, 0.012 * a.sin() * x.amp),
        v3(0.13 + 0.05 * x.run, 0.275 + br - hop - low, -0.012 * a.sin() * x.amp),
        v3(0.33 + 0.09 * x.run, 0.385 + br - hop * 0.6 - 0.065 * x.run, 0.0),
    );
    let reach = lerp(0.07, 0.13, x.run) * x.amp;
    let lift = 0.075 * x.amp;
    let leg = |x0: f32, z: f32, off: f32| {
        let b = a + off;
        v3(x0 + reach * b.sin(), 0.045 + lift * b.cos().max(0.0), z)
    };
    feet(&mut p, |s| leg(0.23, 0.11, if s > 0.0 { 0.0 } else { PI }), |s| leg(-0.13, 0.18, if s > 0.0 { PI } else { 0.0 }));
    p.ears_back = 0.55 * x.run;
    let still = curl(p.pelvis + v3(-0.21, -0.03, 0.0), t);
    let trail = tail(p.pelvis + v3(-0.21, -0.03, 0.0), |k| (0.74 - 0.52 * k + 0.42 * (t * 15.0 - 5.0 * k).cos() * k, 0.55 * (t * 15.0 - 5.0 * k).sin() * (0.3 + k)));
    let w = smooth(0.1, 0.9, x.amp);
    set_tail(&mut p, std::array::from_fn(|i| still[i].lerp(trail[i], w)));
    p
}

/// Đứng bằng hai chân sau, hai tay trước ngực, ngó nghiêng; `wash` thì ôm phô mai gặm.
fn sit(t: f32, wash: f32) -> Pose {
    let br = (t * 3.0).sin() * 0.006;
    let look = (t * 0.9).sin();
    let nib = (t * 21.0).sin();
    let mut p = base();
    put(&mut p, v3(-0.06, 0.255, 0.0), v3(0.00, 0.455 + br, 0.0), v3(0.09 + 0.02 * wash, 0.690 + br - 0.02 * wash + 0.006 * nib * wash, 0.0));
    p.r_chest = 0.175;
    let paw = v3(0.205, 0.42 + br, 0.065).lerp(v3(0.300, 0.555 + br + 0.006 * nib, 0.075), wash);
    feet(&mut p, |_| paw, |_| v3(0.15, 0.040, 0.16));
    set_tail(&mut p, tail(v3(-0.25, 0.10, 0.0), |k| (0.05 + 0.9 * (k - 0.72).max(0.0) * (2.0 + (t * 2.6).sin()), 1.5 * k + 0.25 * (t * 1.1).sin() * k)));
    p.turn_head(0.42 * look.abs().powf(0.6) * look.signum() * (1.0 - wash), 0.14 * (1.0 - wash) - 0.06 * wash, 0.06 * (t * 1.9).sin());
    p
}

/// Uốn mình đuổi theo chóp đuôi; góc xoay cộng vào hướng đứng ở nơi khác.
fn circle(t: f32, step: f32) -> Pose {
    let mut p = scurry(t, &Mix { amp: 1.0, run: 0.6, ..Default::default() }, step);
    put(&mut p, v3(-0.15, 0.27, -0.02), v3(0.12, 0.26, 0.05), v3(0.27, 0.35, 0.17));
    p.mid = v3(0.0, 0.29, -0.05);
    p.head_f = v3(0.55, -0.06, 0.85);
    p.fix_head();
    // Đuôi vòng ra phía trước mũi
    let wag = (t * 16.0).sin() * 0.03;
    set_tail(&mut p, std::array::from_fn(|i| {
        let k = i as f32 / (N - 1) as f32;
        let a = PI - 0.05 - (PI - 0.55) * k;
        let r = lerp(0.38, 0.62, smooth(0.0, 0.45, k));
        v3(r * a.cos() * 0.98, 0.20 - 0.10 * k + 0.12 * k * k, r * a.sin() + wag * k)
    }));
    p
}

/// Cuộn tròn ngủ, đuôi quấn quanh người.
fn sleep(t: f32) -> Pose {
    let br = (t * 1.5).sin() * 0.012;
    let mut p = base();
    put(&mut p, v3(-0.13, 0.235 + br, -0.03), v3(0.13, 0.205 + br, 0.0), v3(0.21, 0.200 + 0.4 * br, 0.19));
    p.mid = v3(0.0, 0.245 + br, -0.08);
    p.head_f = v3(-0.20, -0.16, 1.0);
    p.head_u = v3(0.12, 1.0, 0.15);
    p.fix_head();
    feet(&mut p, |_| v3(0.06, 0.05, 0.0), |_| v3(-0.12, 0.05, 0.0));
    p.legs[0].foot = v3(0.02, 0.05, 0.25);
    p.legs[1].foot = v3(0.10, 0.05, 0.30);
    p.legs[2].foot = v3(-0.14, 0.05, 0.22);
    p.legs[3].foot = v3(-0.06, 0.05, 0.24);
    p.ears_back = 0.45;
    set_tail(&mut p, std::array::from_fn(|i| {
        let k = i as f32 / (N - 1) as f32;
        let a = PI + 0.25 - (PI + 0.30) * k;
        v3(0.02 + 0.40 * a.cos(), 0.045 + 0.05 * (1.0 - k) * (1.0 - k), 0.06 + 0.42 * a.sin())
    }));
    p
}

/// Dáng theo tâm trạng. `mt` là từ lúc bắt đầu tâm trạng đó.
fn mood(m: Mood, t: f32, mt: f32) -> Pose {
    let mut p = base();
    match m {
        Mood::Dizzy => {
            // Ngồi bệt lảo đảo, hai tay quờ quạng
            let (s, c) = (mt * 5.6).sin_cos();
            put(&mut p, v3(-0.05, 0.250, 0.0), v3(0.01 + 0.04 * c, 0.44, 0.06 * s), v3(0.10 + 0.08 * c, 0.655, 0.13 * s));
            p.r_chest = 0.175;
            feet(&mut p, |k| v3(0.18 + 0.05 * c, 0.42 + 0.06 * s * k, 0.22), |_| v3(0.19, 0.045, 0.21));
            p.head_f = v3(1.0, 0.02 + 0.14 * c, 0.10 * s);
            p.head_u = v3(0.28 * c, 1.0, 0.42 * s);
            p.ears_back = 0.35;
            set_tail(&mut p, tail(v3(-0.25, 0.09, 0.0), |k| (0.0, 1.2 * k + 0.5 * s * k)));
        }
        Mood::Startled => {
            // Bật đứng thẳng, hai tay giơ, đuôi giật thành tia chớp
            let shiver = (t * 55.0).sin() * 0.010;
            put(&mut p, v3(-0.04, 0.290, 0.0), v3(0.0, 0.52, 0.0), v3(0.06, 0.775, 0.0));
            (p.r_chest, p.r_pelvis) = (0.165, 0.235);
            feet(&mut p, |_| v3(0.13 + shiver, 0.66, 0.27), |_| v3(0.10, 0.045, 0.16));
            p.turn_head(0.0, 0.08, 0.0);
            p.ears_back = -0.35;
            set_tail(&mut p, tail(v3(-0.24, 0.17, 0.0), |k| {
                let zig = if (k * 5.0) as i32 % 2 == 0 { 1.0 } else { -1.0 };
                (0.86 + 0.78 * zig, 1.15 + shiver * 3.0)
            }));
        }
        Mood::Dragged => {
            // Hai tay bám chấm, bụng lết trên đất, đuôi quất loạn
            let w = (t * 17.0).sin();
            put(&mut p, v3(-0.24, 0.225, 0.02 * w), v3(0.08, 0.215, 0.0), v3(0.29, 0.300, 0.0));
            feet(&mut p, |_| v3(0.62, 0.115, 0.075), |s| v3(-0.52, 0.07 + 0.04 * (t * 17.0 + 1.5 * s).sin(), 0.17));
            p.ears_back = 0.9;
            p.head_f = v3(1.0, 0.06, 0.0);
            let root = p.pelvis + v3(-0.21, 0.0, 0.0);
            set_tail(&mut p, tail(root, |k| (0.32 - 0.2 * k, 0.75 * (t * 17.0 - 6.0 * k).sin() * (0.3 + k))));
        }
        Mood::Angry => {
            // Phồng người, giậm chân sau thình thịch, đuôi quật
            let beat = mt * 19.0;
            let thump = beat.sin().max(0.0);
            let shake = (t * 47.0).sin() * 0.006;
            put(&mut p, v3(-0.15, 0.315 + 0.02 * thump, shake), v3(0.13, 0.300, 0.0), v3(0.32, 0.385, -shake));
            (p.r_pelvis, p.r_mid, p.r_chest) = (0.270, 0.260, 0.205);
            feet(&mut p, |_| v3(0.25, 0.045, 0.14), |s| v3(-0.10, 0.045 + 0.13 * (beat * s).sin().max(0.0), 0.20));
            p.ears_back = 0.75;
            p.head_f = v3(1.0, -0.12, 0.0);
            set_tail(&mut p, tail(v3(-0.38, 0.24, 0.0), |k| (0.9 - 0.4 * k, 1.1 * (t * 12.0 - 2.2 * k).sin() * k)));
        }
        Mood::Petted => {
            // Ngồi xoa hai má, đuôi cuộn thành trái tim phía sau
            let (s, c) = (t * 4.2).sin_cos();
            let rub = t * 11.0;
            put(&mut p, v3(-0.06, 0.255, 0.0), v3(0.0, 0.450, 0.015 * s), v3(0.09, 0.680 + 0.010 * c, 0.035 * s));
            p.r_chest = 0.175;
            feet(&mut p, |k| v3(0.235, 0.615 + 0.030 * (rub + k).sin(), 0.145 + 0.02 * (rub + k).cos()), |_| v3(0.15, 0.040, 0.16));
            p.turn_head(0.0, 0.08, 0.17 * s);
            let big = 0.0225 * (1.0 + 0.06 * (t * 8.4).sin());
            set_tail(&mut p, std::array::from_fn(|i| match i {
                0 => v3(-0.26, 0.12, 0.0),
                1 => v3(-0.46, 0.42, 0.0),
                _ => {
                    // Đường cong hình tim, đi từ mũi nhọn phía dưới vòng đủ một lượt
                    let a = PI + (i - 2) as f32 / (N - 3) as f32 * TAU;
                    let y = 13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos();
                    v3(-0.40, 1.08 + y * big + 0.01 * c, 16.0 * a.sin().powi(3) * big + 0.03 * s)
                }
            }));
        }
        Mood::Tired => {
            // Nằm bẹp như cái bánh, bốn chân duỗi ra
            let pant = (mt * 15.0).sin();
            put(&mut p, v3(-0.17, 0.205 + 0.010 * pant, 0.0), v3(0.11, 0.190 + 0.014 * pant, 0.0), v3(0.31, 0.235 + 0.014 * pant, 0.0));
            (p.r_pelvis, p.r_mid) = (0.235, 0.225);
            feet(&mut p, |_| v3(0.33, 0.040, 0.24), |_| v3(-0.30, 0.040, 0.30));
            p.head_f = v3(1.0, 0.02 + 0.04 * pant, 0.0);
            p.ears_back = 0.65;
            set_tail(&mut p, tail(v3(-0.38, 0.10, 0.0), |k| (0.0, 0.9 * (4.5 * k).sin())));
        }
    }
    p.fix_head();
    p
}

pub fn pose(t: f32, x: &Mix, m: &Motion) -> Pose {
    let rest = (1.0 - x.sit - x.chase - x.sleep - x.mood.iter().sum::<f32>()).max(1e-4);
    let mut items = vec![(scurry(t, x, m.step), rest)];
    if x.sit > 0.002 {
        items.push((sit(t, x.wash), x.sit));
    }
    if x.chase > 0.002 {
        items.push((circle(t, m.step), x.chase));
    }
    if x.sleep > 0.002 {
        items.push((sleep(t), x.sleep));
    }
    for (m, w) in Mood::ALL.into_iter().zip(x.mood) {
        if w > 0.002 {
            items.push((mood(m, t, x.mood_t), w));
        }
    }
    let mut p = Pose::blend(&items);
    // Rẽ thì đuôi văng ra ngoài
    let mut q = get_tail(&p);
    for (i, v) in q.iter_mut().enumerate() {
        let k = i as f32 / (N - 1) as f32;
        v.z -= m.swing * 0.45 * k * k * rest.min(1.0);
    }
    set_tail(&mut p, q);
    // Mũi giật giật từng đợt khi đánh hơi
    let sniff = (t * 23.0).sin() * smooth(0.1, 0.5, (t * 1.3).sin());
    p.fx = Fx { wand: [sniff, 0.0], orbit: x.wash, clock: t, ..Default::default() };
    p
}

/// Rụt cổ, hếch mõm lên lúc đập tay.
pub fn chin_up(p: &mut Pose, k: f32) {
    p.head = p.head + v3(-0.12, 0.13, 0.0) * k;
    p.turn_head(0.0, 0.20 * k, 0.0);
}

/// Vồ như mèo, riêng đuôi thì tính lại vì dài gấp đôi.
pub fn pounce(p: &mut Pose, crouch: f32, air: f32, land: f32, target: [V3; 2], t: f32) {
    let (before, from) = (get_tail(p), p.pelvis);
    p.pounce(crouch, air, land, target, t);
    chin_up(p, land);
    let d = p.pelvis - from;
    let whip = (t * 17.0).sin();
    let mut q = before;
    for (i, v) in q.iter_mut().enumerate() {
        let k = i as f32 / (N - 1) as f32;
        *v = *v + d + v3(-0.16, -0.04, 0.0) * (air * k) + v3(0.0, 0.10, 0.22 * whip * k) * (land * k);
    }
    set_tail(p, q);
}

/// Giữ đuôi nằm trọn trong cửa sổ: càng ra xa thì càng co lại.
pub fn tuck_tail(p: &mut Pose) {
    let (near, room) = (1.10, 0.36);
    let q = get_tail(p).map(|v| {
        let r = v.x.hypot(v.z);
        if r <= near {
            return v;
        }
        let k = (near + room * ((r - near) / room).tanh()) / r;
        v3(v.x * k, v.y, v.z * k)
    });
    set_tail(p, q);
}

pub(crate) fn radii() -> V3 {
    HEAD_R
}

pub(crate) fn build(r: &mut Renderer, pose: &Pose, cam: &Cam, head: &Head) {
    let c = |p: V3| cam.dir(p);
    let on = |q: V3| head.c + head.f * q.x + head.u * q.y + head.s * q.z;
    let whole = pose.fan > 0.5;
    r.blob(head, 0.05);
    // Mõm nhọn, hai má phồng
    r.cap(on(v3(0.075, -0.035, 0.0)), on(v3(0.262, -0.055, 0.0)), 0.142, 0.050, 0.05);
    for s in [-1.0f32, 1.0] {
        let k = on(v3(0.045, -0.065, 0.090 * s));
        r.cap(k, k, 0.112, 0.112, 0.05);
    }
    if whole {
        r.cap(c(pose.pelvis), c(pose.mid), pose.r_pelvis, pose.r_mid, 0.06);
        r.cap(c(pose.mid), c(pose.chest), pose.r_mid, pose.r_chest, 0.10);
        r.cap(c(pose.chest), head.c, pose.r_chest * 0.80, 0.130, 0.08);
        for (i, l) in pose.legs.iter().enumerate() {
            // Đùi sau tròn
            let r0 = if i < 2 { 0.062 } else { 0.105 };
            r.cap(c(l.hip), c(l.hip.lerp(l.foot, 0.55)), r0, r0 * 0.75, 0.05);
        }
    }
    let mut n = r.paint(0, FUR);

    // Tai tròn mỏng, hơi loe ra ngoài; sợ thì dựng, chạy thì cụp ra sau
    let back = pose.ears_back;
    for s in [-1.0f32, 1.0] {
        let face = (head.f * (0.86 - 0.35 * back) + head.s * ((0.42 + 0.20 * back) * s) + head.u * (0.12 + 0.55 * back)).norm();
        let up = (head.u - face * head.u.dot(face)).norm();
        let mid = on(v3(-0.055 - 0.075 * back, 0.225 - 0.060 * back, (0.165 + 0.025 * back) * s));
        r.blob(&Head { r: v3(0.142, 0.030, 0.142), c: mid, f: up, u: face, s: up.cross(face), round: 0.0 }, 0.004);
        r.cap(on(v3(-0.03, 0.10, 0.105 * s)), mid - up * 0.08, 0.050, 0.045, 0.02);
    }
    n = r.paint(n, EAR);

    let sniff = pose.fx.wand[0];
    let nose = on(v3(0.312, -0.040 + 0.010 * sniff, 0.0));
    r.cap(nose, nose, 0.034, 0.034, 0.004);
    n = r.paint(n, NOSE);
    for s in [-1.0f32, 1.0] {
        let a = on(v3(0.268, -0.098, 0.0115 * s));
        r.cap(a, a - head.u * 0.026, 0.0125, 0.0125, 0.001);
    }
    n = r.paint(n, TOOTH);
    if !whole {
        return;
    }

    for (i, l) in pose.legs.iter().enumerate() {
        let toe = v3(0.045, -0.004, 0.0);
        if i < 2 {
            r.cap(c(l.hip.lerp(l.foot, 0.5)), c(l.foot), 0.034, 0.036, 0.02);
            r.cap(c(l.foot), c(l.foot + toe), 0.042, 0.034, 0.02);
        } else {
            r.cap(c(l.foot - toe), c(l.foot + toe * 1.6), 0.042, 0.036, 0.02);
        }
    }
    // Đuôi: đường cong Catmull-Rom qua 11 điểm
    let q = get_tail(pose);
    let at = |i: i32| q[i.clamp(0, N as i32 - 1) as usize];
    let mut prev = c(q[0]);
    let steps = (N - 1) * 2;
    for j in 1..=steps {
        let i = (j as i32 - 1) / 2;
        let p = c(if j % 2 == 0 { at(i + 1) } else { (at(i) + at(i + 1)) * 0.5625 - (at(i - 1) + at(i + 2)) * 0.0625 });
        let w = |j: usize| lerp(0.036, 0.017, j as f32 / steps as f32);
        r.cap(prev, p, w(j - 1), w(j), if j == 1 { 0.03 } else { 0.004 });
        prev = p;
    }
    r.paint(n, SKIN);
}

type Rgb = (f32, f32, f32);
fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    (lerp(a.0, b.0, t), lerp(a.1, b.1, t), lerp(a.2, b.2, t))
}

const INK: Rgb = (0.27, 0.08, 0.17);

/// Bề mặt có hai chất liệu gần nhau nhất `a`, `b` và tỉ lệ pha để ranh giới mịn.
#[allow(clippy::too_many_arguments)]
pub(crate) fn shade(sc: &Scene, head: &Head, cam: &Cam, p: V3, n: V3, ao: f32, inv: f32, a: u8, b: u8, w: f32) -> Rgb {
    let c = stuff(sc, head, cam, p, n, ao, inv, a);
    if a == b || w <= 0.003 {
        c
    } else {
        mix(c, stuff(sc, head, cam, p, n, ao, inv, b), w)
    }
}

#[allow(clippy::too_many_arguments)]
fn stuff(sc: &Scene, head: &Head, cam: &Cam, p: V3, n: V3, ao: f32, inv: f32, mat: u8) -> Rgb {
    let l = v3(-0.42, 0.78, 0.46);
    // Tai là đĩa mỏng, bóng đổ của chính nó chỉ làm lốm đốm
    let ao = if mat == EAR { ao.max(0.80) } else { ao };
    let k = (0.5 + 0.5 * n.dot(l)) * (0.50 + 0.50 * ao);
    let t = smooth(0.14, 0.86, k);
    let two = |lo: Rgb, hi: Rgb| mix(lo, hi, t);
    let hot = sc.face.cross;
    let fur = mix(two((0.74, 0.32, 0.50), (1.0, 0.72, 0.80)), two((0.72, 0.16, 0.30), (1.0, 0.50, 0.56)), 0.6 * hot);
    let q = p - head.c;
    match mat {
        FUR => {
            let rim = (1.0 - n.z.max(0.0)).powi(3);
            let mut c = mix(fur, (1.0, 0.86, 0.90), rim * 0.35);
            // Ức và bụng trắng hồng: phần hướng xuống dưới và phía trước ngực
            let down = -n.dot(cam.up_axis());
            let pale = two((0.86, 0.66, 0.70), (1.0, 0.95, 0.94));
            let body = p - cam.dir(sc.pose.chest);
            let chest = smooth(0.35, 0.75, n.dot(cam.dir(v3(0.90, -0.30, 0.0)))) * smooth(0.30, 0.20, body.len());
            c = mix(c, pale, smooth(0.30, 0.62, down).max(chest * if sc.pose.fan > 0.5 { 1.0 } else { 0.0 }));
            face(sc, head, q, n, inv, c, pale)
        }
        EAR => {
            // Lòng tai hồng đậm ở mặt trước
            let (y, z) = (q.dot(head.u), q.dot(head.s));
            let back = sc.pose.ears_back;
            let side = if z >= 0.0 { 1.0 } else { -1.0 };
            let look = (head.f * (0.86 - 0.35 * back) + head.s * ((0.42 + 0.20 * back) * side) + head.u * (0.12 + 0.55 * back)).norm();
            let mid = head.f * (-0.055 - 0.075 * back) + head.u * (0.225 - 0.060 * back) + head.s * ((0.165 + 0.025 * back) * side);
            let d = (q - mid).len();
            let inner = clamp01(0.5 - (d - 0.104) / (inv * 0.9)) * smooth(0.25, 0.55, n.dot(look)) * smooth(0.06, 0.12, y);
            mix(fur, two((0.70, 0.22, 0.38), (0.98, 0.50, 0.62)), inner)
        }
        SKIN => two((0.70, 0.26, 0.40), (1.0, 0.60, 0.68)),
        NOSE => mix(two((0.62, 0.10, 0.28), (0.95, 0.30, 0.48)), (1.0, 0.92, 0.94), n.dot(v3(-0.246, 0.457, 0.855)).max(0.0).powi(20) * 0.8),
        TOOTH => two((0.80, 0.76, 0.74), (1.0, 1.0, 0.98)),
        _ => fur,
    }
}

/// Mặt: mắt hạt đen to, má hồng, miệng dưới mũi.
fn face(sc: &Scene, head: &Head, q: V3, n: V3, inv: f32, fur: Rgb, pale: Rgb) -> Rgb {
    let loc = v3(q.dot(head.f), q.dot(head.u), q.dot(head.s));
    if loc.len() > 0.40 || loc.x < 0.0 {
        return fur;
    }
    let aa = inv * 0.9;
    let ink = |d: f32| clamp01(0.5 - d / aa);
    let front = smooth(0.02, 0.30, n.z);
    let side = if loc.z >= 0.0 { 1.0 } else { -1.0 };
    let f = &sc.face;
    // Mõm và cằm trắng hồng
    let mut c = mix(fur, pale, smooth(0.060, 0.130, loc.x) * smooth(-0.030, -0.075, loc.y + 0.10 * (loc.x - 0.15).max(0.0)));

    // Trải phẳng quanh một điểm trên mặt cầu đầu: (ra ngoài, lên trên)
    let d = v3(loc.x / head.r.x, loc.y / head.r.y, loc.z / head.r.z).norm();
    let flat = |az: f32, el: f32| {
        let ((sa, ca), (se, ce)) = (az.sin_cos(), el.sin_cos());
        let dv = d - v3(ca * ce, se, sa * ce * side);
        (dv.dot(v3(-sa, 0.0, ca * side)) * head.r.z, dv.dot(v3(-ca * se, ce, -sa * se * side)) * head.r.y)
    };
    // Má
    let (x, y) = flat(1.02, -0.34);
    c = mix(c, (0.98, 0.42, 0.56), smooth(0.062, 0.022, (x * x + y * y * 1.5).sqrt()) * 0.75 * front);
    // Mắt
    let (x, y) = flat(0.78, 0.24);
    let (w, h) = (0.050, 0.060);
    if f.swirl > 0.5 {
        let r = (x * x + y * y).sqrt();
        c = mix(c, INK, ink(r - 0.072) * front);
        c = mix(c, mix((1.0, 0.97, 0.97), INK, swirl(x * side, y, 0.064, f.turn * side, aa)), ink(r - 0.061) * front);
    } else if f.open > 0.14 {
        let hh = h * lerp(0.25, 1.0, f.open);
        let r = ((x / w).powi(2) + (y / hh).powi(2)).sqrt();
        c = mix(c, (0.13, 0.05, 0.10), ink((r - 1.0) * w.min(hh)) * front);
        let (lx, ly) = (f.look.0 * 0.010 * side, f.look.1 * 0.010);
        let glint = |gx: f32, gy: f32, r: f32| ink(((x * side - lx * side - gx * light(head)).powi(2) + (y - ly - gy).powi(2)).sqrt() - r);
        let g = glint(0.013, 0.021, 0.0165).max(glint(-0.013, -0.021, 0.008) * 0.8) * smooth(0.45, 0.8, f.open);
        c = mix(c, (1.0, 1.0, 1.0), g * front);
        if f.cross > 0.05 {
            let brow = (y - 0.040 - x * 0.62).abs() - 0.015 * f.cross;
            c = mix(c, INK, ink(brow.max(x.abs() - 0.060)) * front);
        }
    } else {
        // Nhắm: thích thì cong lên, ngủ thì cong xuống
        let bow = lerp(-1.0, 1.0, f.joy.max(f.happy)) * 9.5;
        let arc = (y - 0.012 * bow.signum() + x * x * bow).abs() - 0.0115;
        c = mix(c, INK, ink(arc.max(x.abs() - 0.047)) * front);
    }
    // Miệng nằm ở mặt dưới mõm
    if loc.x > 0.15 && loc.y < -0.05 {
        let open = f.joy.max(f.pant);
        let (mx, my) = (loc.z / 0.036, (loc.y + 0.108) / (0.012 + 0.024 * open));
        let hole = ((mx * mx + my * my).sqrt() - 1.0) * (0.012 + 0.024 * open);
        c = mix(c, if f.pant > 0.4 { (0.96, 0.40, 0.48) } else { (0.55, 0.12, 0.24) }, ink(hole) * smooth(0.10, 0.45, open));
    }
    c
}
