//! Quả cam: dáng, chuyển động riêng, hình khối, màu và giọt nước cam bắn ra khi click.
//!
//! Dùng chung khung `Pose` với mèo: đầu là cả quả, chân trước là tay, đuôi là hai chiếc lá.
//! Lá ghi trong hệ của quả (x = phía mặt, y = phía cuống, z = bên phải) để quả lăn thì lá lăn theo.
use crate::math::*;
use crate::pose::{Leg, Pose, TAIL};
use crate::tam_trang::Mood;
use crate::render::{light, over, swirl, Cam, Head, Renderer, Scene, Ticks, PITCH};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Bán kính quả.
pub const R: f32 = 0.36;
/// Chân dài bao nhiêu khi đứng.
const FOOT: f32 = 0.085;
const SHOULDER: V3 = v3(0.05, -0.05, 0.31);

/// Mức của từng trò, 0..1, do phần hành vi tính.
#[derive(Clone, Copy, Default)]
pub struct Mix {
    pub phase: f32,
    pub amp: f32,
    pub sit: f32,
    pub wash: f32,
    pub spin: f32,
    pub sleep: f32,
    /// Mức của từng tâm trạng, theo thứ tự `Mood::ALL`, và đã bao lâu.
    pub mood: [f32; 6],
    pub mood_t: f32,
}

/// Chuyển động riêng của quả cam: lăn, xoay như con quay, rung như thạch, lá đung đưa.
#[derive(Clone, Copy, Default)]
pub struct Motion {
    /// Góc đã lăn về phía trước.
    pub rot: f32,
    /// 1 = thu tay chân vào để lăn.
    pub tuck: f32,
    /// Góc xoay quanh trục đứng.
    pub spin: f32,
    /// Quay mặt về phía người xem lúc rảnh.
    pub turn: f32,
    pub jelly: f32,
    jelly_v: f32,
    leaf: f32,
    leaf_v: f32,
    was_fast: bool,
}

/// Tiến góc tới bội số gần nhất của một vòng, ưu tiên đi tiếp theo chiều đang quay.
pub(crate) fn settle(a: &mut f32, least: f32, dt: f32) {
    let mut left = TAU - a.rem_euclid(TAU);
    if left > TAU - 0.9 {
        left -= TAU;
    }
    let step = (left.abs() * 11.0).max(least) * dt;
    if step >= left.abs() {
        *a = 0.0;
    } else {
        *a += step * left.signum();
    }
}

impl Motion {
    /// `spin`: góc xoay đang muốn, None nếu không xoay. `lounge`: đang nghỉ, muốn quay mặt ra ngoài.
    pub fn step(&mut self, dt: f32, speed: f32, forward: f32, yaw: f32, spin: Option<f32>, lounge: bool) {
        let fast = if self.was_fast { speed > 2.2 } else { speed > 3.6 };
        if fast {
            self.rot += (forward / R).clamp(-24.0, 24.0) * dt * smooth(0.2, 0.8, self.tuck);
        } else if self.rot != 0.0 {
            settle(&mut self.rot, 5.0, dt);
        }
        if self.was_fast && !fast {
            self.kick(1.6); // phanh lại thì nảy một cái
        }
        self.was_fast = fast;
        let tilted = 1.0 - self.rot.cos() > 0.06;
        let r = if fast { 20.0 } else { 15.0 };
        self.tuck += (if fast || tilted { 1.0 } else { 0.0 } - self.tuck) * ease(r, dt);
        match spin {
            Some(a) => self.spin = a,
            None if self.spin != 0.0 => settle(&mut self.spin, 7.0, dt),
            None => {}
        }
        // Mặt nằm ngay trên quả nên nhìn ngang là mất mặt: đứng thì hé mặt ra phía người xem,
        // ngồi chơi thì quay hẳn ra; chấm ở phía trên thì vẫn nhìn theo chấm
        let off = wrap_pi(yaw - FRAC_PI_2);
        let want = if lounge {
            off.clamp(-0.85, 0.85) - off
        } else if off.abs() < 2.3 {
            (off.clamp(-1.0, 1.0) - off) * (1.0 - smooth(1.5, 4.0, speed)) * (1.0 - self.tuck)
        } else {
            0.0
        };
        self.turn += (want - self.turn) * ease(if lounge { 7.0 } else { 16.0 }, dt);
        // Lò xo: tính nhiều bước nhỏ cho chắc ở máy chạy ít khung
        for _ in 0..4 {
            let h = dt / 4.0;
            self.jelly_v += (-620.0 * self.jelly - 7.5 * self.jelly_v) * h;
            self.jelly += self.jelly_v * h;
            let lean = (-forward * 0.10).clamp(-0.8, 0.6) * (1.0 - self.tuck);
            self.leaf_v += (260.0 * (lean - self.leaf) - 9.0 * self.leaf_v) * h;
            self.leaf += self.leaf_v * h;
        }
        self.jelly = self.jelly.clamp(-0.22, 0.26);
    }

    /// Ép xuống một cái rồi để rung.
    pub fn kick(&mut self, v: f32) {
        self.jelly_v += v;
    }

    pub fn lively(&self) -> bool {
        self.rot != 0.0 || self.spin != 0.0 || self.jelly.abs() > 0.006 || self.jelly_v.abs() > 0.12 || self.tuck > 0.02
    }
}

fn base(c: V3) -> Pose {
    let leg = Leg { hip: c, foot: c, r: 0.05 };
    Pose {
        pelvis: c,
        mid: c,
        chest: c,
        r_pelvis: R * 0.92,
        r_mid: R * 0.92,
        r_chest: R * 0.92,
        head: c,
        head_f: v3(1.0, 0.0, 0.0),
        head_u: v3(0.0, 1.0, 0.0),
        legs: [leg; 4],
        tail: leaf(v3(-0.45, 0.0, 0.89), 0.36, 0.0),
        brush: leaf(v3(0.30, 0.0, -0.95), 0.25, 0.0),
        fan: 0.0,
        fan_axis: v3(1.0, 0.0, 0.0),
        ears_back: 0.0,
        squash: 0.0,
        fx: Default::default(),
        aura: None,
    }
}

/// Một chiếc lá cong từ cuống ngả về phía `d`; `droop` làm lá rũ xuống.
fn leaf(d: V3, len: f32, droop: f32) -> [V3; TAIL] {
    let mut p = v3(0.0, R + 0.015, 0.0);
    let mut out = [p; TAIL];
    for (i, q) in out.iter_mut().enumerate().skip(1) {
        let k = i as f32 / (TAIL - 1) as f32;
        let (s, c) = (0.45 + 1.0 * k + droop * (0.35 + 0.9 * k)).sin_cos();
        p = p + (d * s + v3(0.0, c, 0.0)) * (len / (TAIL - 1) as f32);
        *q = p;
    }
    out
}

/// Lá áp sát mặt quả, dùng lúc lăn.
fn hug(d: V3, len: f32) -> [V3; TAIL] {
    std::array::from_fn(|i| {
        let a = i as f32 / (TAIL - 1) as f32 * len / R;
        (d * a.sin() + v3(0.0, a.cos(), 0.0)) * (R + 0.012)
    })
}

fn side(i: usize) -> f32 {
    if i % 2 == 0 {
        1.0
    } else {
        -1.0
    }
}
fn mirror(v: V3, s: f32) -> V3 {
    v3(v.x, v.y, v.z * s)
}

/// Đặt tay (0, 1) và chân (2, 3); toạ độ tay tính từ tâm quả, chân tính từ mặt đất.
fn limbs(p: &mut Pose, hand: impl Fn(f32) -> V3, foot: impl Fn(f32) -> V3) {
    let c = p.head;
    for i in 0..4 {
        let s = side(i);
        p.legs[i] = if i < 2 {
            Leg { hip: c + mirror(SHOULDER, s), foot: c + mirror(hand(s), s), r: 0.045 }
        } else {
            let f = mirror(foot(s), s);
            Leg { hip: c + v3(0.0, -0.24, 0.13 * s), foot: f, r: 0.05 }
        };
    }
}

/// Đứng và lạch bạch bước.
fn stand(t: f32, ph: f32, amp: f32) -> Pose {
    let a = ph * TAU;
    let mut p = base(v3(0.0, R + FOOT + 0.045 * amp * (a * 2.0).cos().abs(), 0.0));
    p.squash = (t * 2.4).sin() * 0.014 * (1.0 - amp);
    limbs(
        &mut p,
        |s| v3(0.05 + 0.13 * amp * (a + if s > 0.0 { std::f32::consts::PI } else { 0.0 }).sin(), -0.17 + 0.012 * (t * 2.4).sin(), 0.415),
        |s| {
            let b = a + if s > 0.0 { 0.0 } else { std::f32::consts::PI };
            v3(0.03 + 0.12 * amp * b.sin(), 0.05 + 0.10 * amp * b.cos().max(0.0), 0.135)
        },
    );
    p.turn_head(0.0, 0.10, 0.17 * amp * a.cos());
    p
}

/// Ngồi bệt, lắc lư và nhịp chân; `wash` thì hai tay chà má cho bóng.
fn sit(t: f32, wash: f32) -> Pose {
    let beat = (t * 3.4).sin();
    let mut p = base(v3(0.0, R - 0.005, 0.0));
    let rub = t * 13.0;
    p.squash = 0.045 + 0.012 * (t * 6.8).cos() + 0.02 * wash * rub.sin();
    limbs(
        &mut p,
        |s| {
            let rest = v3(0.10, -0.25, 0.37);
            let cheek = v3(0.285, -0.115 + 0.040 * (rub + s).sin(), 0.265 + 0.035 * (rub + s).cos());
            rest.lerp(cheek, wash)
        },
        |s| v3(0.27, 0.075 + 0.05 * (beat * s).max(0.0) * (1.0 - wash), 0.17),
    );
    p.turn_head(0.0, 0.13, 0.11 * beat * (1.0 - wash) + 0.05 * wash * rub.sin());
    p
}

/// Xoay tít trên một điểm như con quay, tay dang ra; góc xoay cộng vào hướng đứng ở nơi khác.
fn top(t: f32, spin: f32) -> Pose {
    let mut p = base(v3(0.0, R + 0.06, 0.0));
    p.squash = -0.05;
    limbs(&mut p, |_| v3(0.02, 0.08, 0.60), |_| v3(0.0, 0.045, 0.035));
    let (s, c) = (t * 3.2 - spin).sin_cos();
    p.head_u = v3(0.16 * c, 1.0, 0.16 * s);
    p.fix_head();
    p
}

/// Ngủ: xẹp xuống, nghiêng một bên, lá rũ.
fn sleep(t: f32) -> Pose {
    let br = (t * 1.5).sin();
    let mut p = base(v3(0.0, R - 0.025 + 0.008 * br, 0.0));
    p.squash = 0.10 - 0.030 * br;
    limbs(&mut p, |_| v3(0.17, -0.27, 0.31), |s| v3(0.25, 0.055, 0.20 + 0.03 * s));
    p.turn_head(0.0, 0.02, 0.24);
    p.tail = leaf(v3(-0.45, 0.0, 0.89), 0.36, 0.62 + 0.05 * br);
    p.brush = leaf(v3(0.30, 0.0, -0.95), 0.25, 0.55);
    p
}

/// Dáng theo tâm trạng. `mt` là từ lúc bắt đầu tâm trạng đó.
fn mood(m: Mood, t: f32, mt: f32) -> Pose {
    match m {
        Mood::Dizzy => {
            // Lắc như con lật đật, tay buông thõng
            let (s, c) = (mt * 5.6).sin_cos();
            let mut p = base(v3(0.05 * c, R + FOOT * 0.7, 0.08 * s));
            p.squash = 0.05 + 0.04 * (mt * 11.2).sin();
            limbs(&mut p, |k| v3(0.08 + 0.10 * c, -0.20 + 0.10 * k * s, 0.43), |_| v3(0.05, 0.05, 0.19));
            p.head_u = v3(0.36 * c, 1.0, 0.46 * s);
            p.head_f = v3(1.0, 0.0, 0.12 * c);
            p.fix_head();
            p
        }
        Mood::Startled => {
            // Giật nảy, tay vung lên trời, lá dựng đứng
            let mut p = base(v3(0.0, R + 0.10, 0.0));
            let shiver = (t * 55.0).sin() * 0.012;
            p.squash = -0.15;
            limbs(&mut p, |_| v3(-0.02 + shiver, 0.40, 0.42), |_| v3(0.05, 0.05, 0.17));
            p.turn_head(0.0, 0.14, 0.0);
            p.tail = leaf(v3(-0.45, 0.0, 0.89), 0.40, -0.75);
            p.brush = leaf(v3(0.30, 0.0, -0.95), 0.29, -0.75);
            p
        }
        Mood::Dragged => {
            // Nằm sấp, hai tay bám chấm, chân quẫy phía sau
            let mut p = base(v3(-0.10, R - 0.01, 0.0));
            p.squash = -0.06;
            limbs(
                &mut p,
                |_| v3(0.62, -0.14, 0.10),
                |s| {
                    let kick = (t * 17.0 + 1.5 * s).sin();
                    v3(-0.50, 0.10 + 0.05 * kick, 0.15 + 0.03 * kick)
                },
            );
            p.turn_head(0.0, -0.22, 0.05 * (t * 17.0).sin());
            p
        }
        Mood::Angry => {
            // Giậm chân bình bịch, hai tay nắm lại vung lên xuống
            let beat = mt * 19.0;
            let hop = beat.sin().abs();
            let mut p = base(v3(0.0, R + FOOT + 0.035 * hop, 0.0));
            p.squash = 0.06 - 0.07 * hop;
            limbs(
                &mut p,
                |s| v3(0.17, -0.06 + 0.13 * (beat * s).sin(), 0.42),
                |s| v3(0.03, 0.05 + 0.11 * (beat * s).sin().max(0.0), 0.145),
            );
            p.turn_head(0.0, 0.05, 0.10 * beat.sin());
            p
        }
        Mood::Petted => {
            // Ngồi ôm má lắc lư
            let (s, c) = (t * 4.2).sin_cos();
            let mut p = base(v3(0.0, R - 0.005, 0.0));
            p.squash = 0.045 + 0.035 * (t * 8.4).sin();
            limbs(&mut p, |k| v3(0.27, -0.10 + 0.02 * k * c, 0.285), |k| v3(0.27, 0.075 + 0.05 * (s * k).max(0.0), 0.17));
            p.turn_head(0.0, 0.16, 0.20 * s);
            p
        }
        Mood::Tired => {
            // Xẹp xuống thở dốc, tay chân duỗi, lá rũ
            let pant = (mt * 13.0).sin();
            let mut p = base(v3(0.0, R - 0.04 + 0.012 * pant, 0.0));
            p.squash = 0.13 - 0.055 * pant;
            limbs(&mut p, |_| v3(0.10, -0.29, 0.40), |s| v3(0.27, 0.055, 0.21 + 0.02 * s));
            p.turn_head(0.0, 0.10 + 0.04 * pant, 0.06);
            p.tail = leaf(v3(-0.45, 0.0, 0.89), 0.36, 0.50);
            p.brush = leaf(v3(0.30, 0.0, -0.95), 0.25, 0.50);
            p
        }
    }
}

/// Ghép các dáng lại, kèm lá đung đưa và độ rung.
pub fn pose(t: f32, x: &Mix, m: &Motion) -> Pose {
    let rest = (1.0 - x.sit - x.spin - x.sleep - x.mood.iter().sum::<f32>()).max(1e-4);
    let mut items = vec![(stand(t, x.phase, x.amp), rest)];
    if x.sit > 0.002 {
        items.push((sit(t, x.wash), x.sit));
    }
    if x.spin > 0.002 {
        items.push((top(t, m.spin), x.spin));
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
    let wind = (t * 1.6).sin() * 0.05;
    for (leaf, k) in [(&mut p.tail, 1.0f32), (&mut p.brush, -0.8)] {
        for (i, q) in leaf.iter_mut().enumerate() {
            let f = i as f32 / (TAIL - 1) as f32;
            *q = *q + v3((m.leaf + wind * k) * 0.34 * f * f, 0.0, 0.0);
        }
    }
    p.squash += m.jelly;
    p
}

fn shift(p: &mut Pose, d: V3) {
    for v in [&mut p.pelvis, &mut p.mid, &mut p.chest, &mut p.head] {
        *v = *v + d;
    }
}

/// Nâng cả quả cùng tay chân; lá ghi theo quả nên tự đi theo.
pub fn lift(p: &mut Pose, h: f32) {
    let d = v3(0.0, h, 0.0);
    shift(p, d);
    for l in p.legs.iter_mut() {
        (l.hip, l.foot) = (l.hip + d, l.foot + d);
    }
}

/// Vai của một bên, để tính tầm với.
pub fn shoulder(p: &Pose, s: f32) -> V3 {
    p.head + mirror(SHOULDER, s)
}

/// Đập tay, chỉ số 0 = tay trái, 1 = tay phải; cùng ý nghĩa với `Pose::slap` của mèo.
pub fn slap(p: &mut Pose, down: [f32; 2], up: [f32; 2], target: [V3; 2]) {
    let d = down[0].max(down[1]);
    let u = up[0].max(up[1]) * (1.0 - d);
    let tilt = down[1] - down[0];
    shift(p, v3(0.09 * d - 0.03 * u, -0.02 * d + 0.03 * u, 0.05 * tilt));
    for k in 0..2 {
        let (i, s) = if k == 0 { (1, -1.0) } else { (0, 1.0) };
        let raised = p.head + mirror(v3(-0.02, 0.41, 0.46), s);
        p.legs[i].hip = shoulder(p, s);
        p.legs[i].foot = p.legs[i].foot.lerp(raised, up[k]).lerp(target[k], down[k]);
    }
    p.turn_head(0.12 * tilt, 0.10 * u - 0.26 * d, 0.16 * tilt - 0.14 * (up[1] - up[0]) * (1.0 - d));
    p.squash += 0.05 * d - 0.05 * u;
}

/// Nút giữa: lún xuống lấy đà, bật lên cao, giáng hai tay xuống hai bên chấm.
pub fn slam(p: &mut Pose, crouch: f32, air: f32, land: f32, target: [V3; 2], height: f32) {
    p.squash += 0.26 * crouch - 0.17 * air + 0.17 * land;
    let low = -FOOT * 0.8 * (crouch + land).min(1.0);
    shift(p, v3(-0.04 * crouch + 0.13 * land, low + height * 1.25, 0.0));
    for i in 0..2 {
        let s = side(i);
        let back = p.head + mirror(v3(-0.20, -0.10, 0.40), s);
        let high = p.head + mirror(v3(0.10, 0.46, 0.34), s);
        p.legs[i].hip = shoulder(p, s);
        p.legs[i].foot = p.legs[i].foot.lerp(back, crouch).lerp(high, air).lerp(target[if s > 0.0 { 1 } else { 0 }], land);
        let f = &mut p.legs[i + 2];
        f.hip = p.head + v3(0.0, -0.24, 0.13 * s);
        f.foot = f.foot + v3(-0.10 * air, height * 1.25 + 0.05 * air, 0.03 * s * land);
    }
    p.turn_head(0.0, 0.14 * air - 0.30 * land, 0.0);
}

/// Lăn: thu tay chân vào trong, hạ xuống đất rồi quay cả quả quanh trục ngang.
pub fn roll(p: &mut Pose, m: &Motion) {
    let k = m.tuck;
    if k > 0.001 {
        // Lá ép sát vỏ
        for (leaf, d, len) in [(&mut p.tail, v3(-0.45, 0.0, 0.89), 0.36), (&mut p.brush, v3(0.30, 0.0, -0.95), 0.25)] {
            for (q, f) in leaf.iter_mut().zip(hug(d, len)) {
                *q = q.lerp(f, k);
            }
        }
        let low = (R - p.head.y).min(0.0) * k;
        shift(p, v3(0.0, low, 0.0));
        for (i, l) in p.legs.iter_mut().enumerate() {
            let inside = p.head + if i < 2 { v3(0.0, 0.0, 0.16 * side(i)) } else { v3(0.0, -0.14, 0.08 * side(i)) };
            l.hip = l.hip.lerp(inside, k);
            l.foot = l.foot.lerp(inside, k);
        }
        p.squash *= 1.0 - 0.8 * k;
    }
    if m.rot != 0.0 {
        let (s, c) = m.rot.sin_cos();
        let turn = |v: V3| v3(v.x * c + v.y * s, v.y * c - v.x * s, v.z);
        p.head_f = turn(p.head_f);
        p.head_u = turn(p.head_u);
    }
}

/// Bán kính theo ba chiều sau khi ép.
pub(crate) fn radii(p: &Pose) -> V3 {
    let q = p.squash.clamp(-0.28, 0.42);
    v3(R * (1.0 + 0.55 * q), R * (1.0 - q), R * (1.0 + 0.55 * q))
}

pub(crate) fn build(r: &mut Renderer, pose: &Pose, cam: &Cam, head: &Head) {
    let c = |p: V3| cam.dir(p);
    r.blob(head, 0.02);
    // Tay chân mảnh, bàn tay và giày tròn
    for (i, l) in pose.legs.iter().enumerate() {
        let hand = i < 2;
        // Khuỷu tay, đầu gối cong ra ngoài một chút
        let bend = if hand { v3(-0.03, -0.03, 0.05 * side(i)) } else { v3(0.03, 0.0, 0.01 * side(i)) };
        let mid = l.hip.lerp(l.foot, 0.5) + bend;
        r.cap(c(l.hip), c(mid), 0.036, 0.034, 0.02);
        r.cap(c(mid), c(l.foot), 0.034, 0.034, 0.02);
        if hand {
            r.cap(c(l.foot), c(l.foot), 0.074, 0.074, 0.02);
        } else {
            r.cap(c(l.foot - v3(0.015, 0.0, 0.0)), c(l.foot + v3(0.065, -0.002, 0.0)), 0.058, 0.064, 0.02);
        }
    }
    // Cuống và hai lá
    let at = |q: V3| head.c + head.f * q.x + head.u * (q.y + head.r.y - R) + head.s * q.z;
    r.cap(at(v3(0.0, R - 0.03, 0.0)), at(v3(-0.012, R + 0.075, 0.0)), 0.036, 0.026, 0.02);
    for (leaf, w) in [(&pose.tail, 1.0f32), (&pose.brush, 0.74)] {
        let prof = [0.014, 0.052, 0.082, 0.082, 0.052, 0.006];
        for i in 1..TAIL {
            r.cap(at(leaf[i - 1]), at(leaf[i]), prof[i - 1] * w, prof[i] * w, 0.035);
        }
    }
}

type Rgb = (f32, f32, f32);
fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    (lerp(a.0, b.0, t), lerp(a.1, b.1, t), lerp(a.2, b.2, t))
}

/// Vỏ cam sần nhẹ, cuống và lá xanh; mắt tròn đen, má hồng, miệng cười.
pub(crate) fn shade(sc: &Scene, head: &Head, p: V3, n: V3, ao: f32, inv: f32) -> Rgb {
    const INK: Rgb = (0.20, 0.09, 0.05);
    let l = v3(-0.42, 0.78, 0.46);
    let k = (0.5 + 0.5 * n.dot(l)) * (0.45 + 0.55 * ao);
    let rim = 1.0 - n.z.max(0.0);
    let spec = n.dot(v3(-0.246, 0.457, 0.855)).max(0.0);
    let q = p - head.c;
    let e = v3(q.dot(head.f) / head.r.x, q.dot(head.u) / head.r.y, q.dot(head.s) / head.r.z);
    let aa = inv * 0.9;
    let ink = |d: f32| clamp01(0.5 - d / aa);

    // Tay, chân, lá: xanh lá; cuống nâu
    // (cỡ rất nhỏ, như biểu tượng, thì tia dừng lệch cả một điểm ảnh nên phải nới ra)
    let slack = 1.015 + 2.2 * (inv - 0.022).max(0.0);
    let off = smooth(slack, slack + 0.035, e.len());
    let mut green = mix((0.13, 0.34, 0.10), (0.52, 0.78, 0.24), smooth(0.16, 0.88, k));
    green = mix(green, (0.80, 0.95, 0.55), spec.powi(24) * 0.45);
    if off > 0.999 {
        return green;
    }

    let mut c = mix((0.80, 0.27, 0.03), (1.0, 0.63, 0.11), smooth(0.12, 0.90, k));
    c = mix(c, (0.93, 0.22, 0.08), 0.55 * sc.face.cross); // bực thì đỏ lên
    c = mix(c, (0.98, 0.45, 0.05), rim * rim * 0.35);
    let d = e.norm();
    // Vỏ loang và lỗ li ti, ở cỡ nhỏ thì bớt đi cho khỏi lấm tấm
    let blotch = (d.x * 7.0 + 1.0).sin() * (d.y * 6.0).sin() * (d.z * 8.0 + 2.0).sin();
    let pore = (d.x * 37.0 + 2.0 * (d.z * 9.0).sin()).sin() * (d.y * 41.0 + 2.0 * (d.x * 11.0).sin()).sin() * (d.z * 39.0).sin();
    let dent = 0.035 * blotch - 0.13 * smooth(0.35, 0.75, pore) * smooth(55.0, 120.0, sc.unit);
    c = (c.0 * (1.0 + dent * 0.5), c.1 * (1.0 + dent), c.2);
    c = mix(c, (1.0, 0.93, 0.74), spec.powi(26) * 0.62);
    // Đài hoa hình sao quanh cuống, rốn cam ở đáy
    let pole = (d.x * d.x + d.z * d.z).sqrt() * R;
    if d.y > 0.7 {
        let star = 0.078 + 0.030 * (d.z.atan2(d.x) * 5.0).cos();
        c = mix(c, green, ink(pole - star));
    } else if d.y < -0.7 {
        c = mix(c, (0.99, 0.72, 0.30), ink(pole - 0.062) * 0.6);
        c = mix(c, (0.62, 0.24, 0.04), ink(pole - 0.022));
    }

    if d.x > 0.2 {
        let front = smooth(0.02, 0.28, n.z);
        let side = if d.z >= 0.0 { 1.0 } else { -1.0 };
        // Toạ độ phẳng quanh một điểm trên vỏ: (ra ngoài, lên trên)
        let flat = |az: f32, el: f32| {
            let ((sa, ca), (se, ce)) = (az.sin_cos(), el.sin_cos());
            let dv = d - v3(ca * ce, se, sa * ce * side);
            (dv.dot(v3(-sa, 0.0, ca * side)) * R, dv.dot(v3(-ca * se, ce, -sa * se * side)) * R)
        };
        // Má hồng
        let (x, y) = flat(0.74, -0.17);
        c = mix(c, (0.98, 0.36, 0.26), smooth(0.068, 0.030, ((x * x) + (y * y) * 1.7).sqrt()) * 0.75 * front);
        // Mắt
        let (x, y) = flat(0.40, 0.10);
        let open = sc.face.open;
        let (w, h) = (0.055, 0.079);
        if sc.face.swirl > 0.5 {
            let r = (x * x + y * y).sqrt();
            let eye = mix((1.0, 0.96, 0.88), INK, swirl(x * side, y, 0.074, sc.face.turn * side, aa));
            c = mix(c, INK, ink(r - 0.082) * front);
            c = mix(c, eye, ink(r - 0.070) * front);
        } else if open > 0.14 {
            let hh = h * lerp(0.25, 1.0, open);
            let r = ((x / w).powi(2) + (y / hh).powi(2)).sqrt();
            c = mix(c, INK, ink((r - 1.0) * w.min(hh)) * front);
            let (lx, ly) = (sc.face.look.0 * 0.012 * side, sc.face.look.1 * 0.012);
            let glint = |gx: f32, gy: f32, r: f32| ink(((x * side - lx * side - gx * light(head)).powi(2) + (y - ly - gy).powi(2)).sqrt() - r);
            let g = glint(0.014, 0.028, 0.0185).max(glint(-0.016, -0.026, 0.010) * 0.8) * smooth(0.45, 0.8, open);
            c = mix(c, (1.0, 1.0, 1.0), g * front);
            if sc.face.cross > 0.05 {
                // Lông mày chụm xuống giữa
                let brow = (y - 0.050 - x * 0.62).abs() - 0.016 * sc.face.cross;
                c = mix(c, INK, ink(brow.max(x.abs() - 0.066)) * front);
            }
        } else {
            // Nhắm mắt: vui thì cong lên, ngủ thì cong xuống
            let bow = lerp(-1.0, 1.0, sc.face.joy.max(sc.face.happy)) * 9.0;
            let arc = (y - 0.014 * bow.signum() + x * x * bow).abs() - 0.0125;
            c = mix(c, INK, ink(arc.max(x.abs() - 0.052)) * front);
        }
        // Miệng: nét cười, vui thì há ra
        let (x, y) = flat(0.0, -0.17);
        let joy = sc.face.joy;
        let curl = lerp(1.0, -1.0, sc.face.cross); // bực thì miệng mếu
        let line = (y + 0.018 * curl - x * x * 7.5 * curl).abs() - 0.0115;
        c = mix(c, INK, ink(line.max(x.abs() - 0.052)) * front);
        if joy > 0.05 {
            let deep = 0.070 * joy;
            let (mx, my) = (x / 0.058, (y - 0.004) / deep);
            let hole = ((mx * mx + my * my).sqrt() - 1.0) * deep.min(0.058);
            let m = ink(hole.max(y - 0.004)) * front;
            let tongue = ink((x * x + (y + deep * 0.95).powi(2) * 1.6).sqrt() - 0.036);
            c = mix(c, mix((0.42, 0.06, 0.06), (0.96, 0.42, 0.38), tongue), m);
        }
        if sc.face.pant > 0.05 {
            let r = (x * x + ((y + 0.045) * 0.8).powi(2)).sqrt();
            c = mix(c, (0.42, 0.06, 0.06), ink(r - 0.046 * sc.face.pant) * front);
            c = mix(c, (0.97, 0.45, 0.45), ink((x * x + ((y + 0.068) * 0.75).powi(2)).sqrt() - 0.036 * sc.face.pant) * front);
        }
    }
    mix(c, green, off)
}

/// Giọt nước cam văng ra từ chỗ chấm, thay cho vạch va chạm của mèo.
pub(crate) fn juice(buf: &mut [u32], size: usize, unit: f32, cx: f32, cy: f32, k: Ticks) {
    let (sp, cp) = PITCH.sin_cos();
    let n = if k.big { 11 } else { 6 };
    let away = (k.at.1 / sp).atan2(k.at.0);
    let sz = size as i32;
    for i in 0..n {
        // Số giả ngẫu nhiên cố định cho từng giọt, để giọt to nhỏ xa gần khác nhau
        let h = |m: f32| ((i as f32 * 12.9898 + m).sin() * 43758.547).rem_euclid(1.0);
        let a = if k.big { i as f32 / n as f32 * TAU + h(1.0) * 0.4 } else { away + (i as f32 - 2.5) * 0.52 + h(1.0) * 0.25 };
        let far = (0.30 + 0.26 * h(2.0)) * if k.big { 1.45 } else { 1.0 };
        let high = (0.20 + 0.22 * h(3.0)) * if k.big { 1.5 } else { 1.0 };
        let t = clamp01(k.t * (1.0 + 0.25 * h(4.0)));
        if t >= 1.0 {
            continue;
        }
        let run = 0.10 + far * t.powf(0.8);
        let x = cx + a.cos() * run * unit;
        let y = cy + (a.sin() * run * sp - high * 4.0 * t * (1.0 - t) * cp) * unit;
        let r = (0.030 + 0.026 * h(5.0)) * unit * (1.0 - 0.45 * t) * if k.big { 1.15 } else { 1.0 };
        let edge = (0.018 * unit).max(0.8);
        let room = x.min(y).min(size as f32 - x).min(size as f32 - y) - r - edge - 1.0;
        let fade = (1.0 - smooth(0.80, 1.0, t)) * clamp01(room / (unit * 0.08));
        if fade <= 0.0 {
            continue;
        }
        let b = r + edge + 1.0;
        for py in ((y - b) as i32).max(0)..((y + b) as i32 + 1).min(sz) {
            for px in ((x - b) as i32).max(0)..((x + b) as i32 + 1).min(sz) {
                let (dx, dy) = (px as f32 + 0.5 - x, py as f32 + 0.5 - y);
                let d = (dx * dx + dy * dy).sqrt() - r;
                let o = &mut buf[(py * sz + px) as usize];
                *o = over(*o, (0.72, 0.26, 0.02), clamp01(0.5 + edge - d) * fade * 0.9);
                *o = over(*o, (1.0, 0.70, 0.14), clamp01(0.5 - d) * fade);
                let g = ((dx + r * 0.3).powi(2) + (dy + r * 0.35).powi(2)).sqrt() - r * 0.32;
                *o = over(*o, (1.0, 0.95, 0.78), clamp01(0.5 - g) * fade);
            }
        }
    }
}
