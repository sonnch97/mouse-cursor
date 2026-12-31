//! Người máy hoạt hình: đầu là cái trống nằm ngang, hai mắt kính to nhỏ, thân hình cái xô,
//! đứng trên đúng một chân lò xo nên đi đâu cũng nhảy.
//! Dáng, chuyển động riêng, hình khối và màu. Tia điện, nốt nhạc, bánh răng nằm ở `hieu_ung.rs`.
//!
//! Dùng chung khung `Pose`: chân trước là tay, hai chân sau trùng nhau thành chân lò xo,
//! `brush` là râu ăng-ten bên phải (ghi trong hệ của đầu, bên trái lấy đối xứng), `fan` < 0.5 thì chỉ vẽ cái đầu.
use crate::cam::settle;
use crate::math::*;
use crate::pose::{Fx, Leg, Pose, TAIL};
use crate::render::{light, swirl, Cam, Head, Renderer, Scene};
use crate::tam_trang::Mood;
use std::f32::consts::{FRAC_PI_2, PI};

/// Cái trống: bán kính, và nửa chiều dài theo phương ngang.
const DRUM: f32 = 0.182;
const HALF: f32 = 0.268;
/// Mặt trên của đế chân, đáy thân, giữa thân và tâm đầu khi đứng yên.
const SOLE: f32 = 0.09;
const HIP: f32 = 0.23;
const BODY: f32 = 0.40;
const HEAD: f32 = 0.82;
const SHOULDER: V3 = v3(0.0, 0.075, 0.150);

const SHELL: u8 = 0;
const PAIL: u8 = 1;
const KNOB: u8 = 2;
const HOSE: u8 = 3;
const FOOT: u8 = 4;
const BULB: u8 = 5;
const STEEL: u8 = 6;

#[derive(Clone, Copy, Default)]
pub struct Mix {
    pub phase: f32,
    pub amp: f32,
    pub run: f32,
    pub sit: f32,
    /// Vặn núm tai cho nhạc bay ra.
    pub wash: f32,
    /// Vươn cổ, xoay đầu.
    pub spin: f32,
    pub sleep: f32,
    /// Mức của từng tâm trạng, theo thứ tự `Mood::ALL`, và đã bao lâu.
    pub mood: [f32; 6],
    pub mood_t: f32,
}

/// Chuyển động riêng: nhảy bằng chân lò xo, đầu xoay tròn, cổ và ăng-ten rung.
#[derive(Clone, Copy, Default)]
pub struct Motion {
    /// Góc đầu xoay quanh cổ.
    pub rot: f32,
    /// Quay người ra phía người xem lúc rảnh.
    pub turn: f32,
    /// Đầu tự ngoái thêm về phía người xem.
    pub peek: f32,
    /// Nhịp nhảy, 0..1 rồi lặp lại.
    hop: f32,
    /// Cổ lò xo dài thêm bao nhiêu.
    neck: f32,
    neck_v: f32,
    ant: f32,
    ant_v: f32,
    /// Kim đồng hồ ở bụng, 0..1.
    dial: f32,
    /// Bóng đèn đầu ăng-ten sáng tới đâu.
    bulb: f32,
}

/// Phần của một nhịp nhảy mà chân ở trên không.
const AIR: f32 = 0.72;

impl Motion {
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, dt: f32, speed: f32, forward: f32, yaw: f32, run: f32, spin: Option<f32>, lounge: bool, dial: f32, bulb: f32) {
        match spin {
            Some(a) => self.rot = a,
            None if self.rot != 0.0 => settle(&mut self.rot, 7.0, dt),
            None => {}
        }
        let off = wrap_pi(yaw - FRAC_PI_2);
        let want = if lounge { off.clamp(-0.70, 0.70) - off } else { 0.0 };
        self.turn += (want - self.turn) * ease(if lounge { 7.0 } else { 14.0 }, dt);
        // Cổ xoay được nên dù người đi ngang, mặt vẫn hé ra; quay lưng hẳn thì thôi
        let left = off + self.turn;
        let peek = if left.abs() < 2.4 { left.clamp(-0.45, 0.45) - left } else { 0.0 };
        self.peek += (peek.clamp(-1.15, 1.15) - self.peek) * ease(12.0, dt);

        let was = self.hop;
        if speed > 0.5 {
            self.hop = (self.hop + lerp(3.4, 2.7, run) * dt).fract();
        } else if self.hop > 0.0 {
            self.hop += 3.2 * dt;
            if self.hop >= AIR {
                self.hop = 0.0;
            }
        }
        if was < AIR && (self.hop >= AIR || self.hop < was) && was > 0.0 {
            self.kick(0.5 + 0.9 * run); // chạm đất thì cổ lún xuống
        }
        for _ in 0..4 {
            let h = dt / 4.0;
            self.neck_v += (-520.0 * self.neck - 8.5 * self.neck_v) * h;
            self.neck += self.neck_v * h;
            let lean = (-forward * 0.10).clamp(-0.8, 0.6) - self.neck * 2.0;
            self.ant_v += (300.0 * (lean - self.ant) - 7.0 * self.ant_v) * h;
            self.ant += self.ant_v * h;
        }
        self.neck = self.neck.clamp(-0.05, 0.12);
        self.dial += (dial - self.dial) * ease(10.0, dt);
        self.bulb += (bulb - self.bulb) * ease(14.0, dt);
    }

    /// Lún đầu xuống một cái rồi để rung.
    pub fn kick(&mut self, v: f32) {
        self.neck_v -= v * 0.7;
        self.ant_v += v * 4.0;
    }

    pub fn lively(&self) -> bool {
        self.rot != 0.0 || self.hop != 0.0 || self.neck.abs() > 0.004 || self.neck_v.abs() > 0.10 || self.ant_v.abs() > 0.25
    }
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

/// Râu ăng-ten bên phải: chĩa lên và xoè ra. `bend` kéo ngả ra sau, `droop` làm rũ sang bên.
fn antenna(bend: f32, droop: f32) -> [V3; TAIL] {
    let mut p = v3(-0.02, DRUM - 0.02, 0.080);
    let mut out = [p; TAIL];
    for (i, q) in out.iter_mut().enumerate().skip(1) {
        let k = i as f32 / (TAIL - 1) as f32;
        let a = 0.42 + 0.10 * k + droop * (0.3 + 1.9 * k);
        let (s, c) = a.sin_cos();
        p = p + v3(bend * 0.9 * k - 0.08 * k, c, s) * 0.056;
        *q = p;
    }
    out
}

/// Đứng thẳng, tay buông.
fn base() -> Pose {
    let body = v3(0.0, BODY, 0.0);
    let mut p = Pose {
        pelvis: v3(0.0, HIP, 0.0),
        mid: body,
        chest: v3(0.0, BODY + 0.20, 0.0),
        r_pelvis: 0.13,
        r_mid: 0.15,
        r_chest: 0.13,
        head: v3(0.015, HEAD, 0.0),
        head_f: v3(1.0, 0.0, 0.0),
        head_u: v3(0.0, 1.0, 0.0),
        legs: [Leg { hip: body, foot: body, r: 0.04 }; 4],
        tail: [body; TAIL],
        brush: antenna(0.0, 0.0),
        fan: 1.0,
        fan_axis: v3(1.0, 0.0, 0.0),
        ears_back: 0.0,
        squash: 0.0,
        fx: Fx::default(),
        aura: None,
    };
    limbs(&mut p, |_| v3(0.05, -0.12, 0.27), v3(0.0, 0.05, 0.0));
    p
}

/// Đặt tay (toạ độ tính từ giữa thân) và đế chân (tính từ mặt đất).
fn limbs(p: &mut Pose, hand: impl Fn(f32) -> V3, foot: V3) {
    for i in 0..4 {
        let s = side(i);
        p.legs[i] = if i < 2 {
            Leg { hip: p.mid + mirror(SHOULDER, s), foot: p.mid + mirror(hand(s), s), r: 0.04 }
        } else {
            Leg { hip: p.pelvis, foot, r: 0.045 }
        };
    }
}

/// Dời cả thân, đầu, tay và gốc chân; bàn chân ở lại.
fn heave(p: &mut Pose, d: V3) {
    for v in [&mut p.pelvis, &mut p.mid, &mut p.chest, &mut p.head] {
        *v = *v + d;
    }
    for (i, l) in p.legs.iter_mut().enumerate() {
        l.hip = l.hip + d;
        if i < 2 {
            l.foot = l.foot + d;
        }
    }
}

/// Nghiêng thân: phần trên lệch đi `d`, đầu lệch gấp rưỡi.
fn lean(p: &mut Pose, d: V3) {
    p.mid = p.mid + d * 0.5;
    p.chest = p.chest + d;
    p.head = p.head + d * 1.5;
    for l in &mut p.legs[..2] {
        l.hip = l.hip + d * 0.6;
        l.foot = l.foot + d * 0.6;
    }
}

/// Nhảy bằng một chân: đi chậm thì nhảy tí tách, chạy thì tưng cao.
fn go(t: f32, x: &Mix, hop: f32) -> Pose {
    let mut p = base();
    let hum = (t * 2.3).sin();
    let big = lerp(0.45, 1.0, x.run) * smooth(0.0, 0.5, x.amp);
    let air = if hop < AIR { hop / AIR } else { 0.0 };
    let h = 4.0 * air * (1.0 - air) * big;
    // Vừa chạm đất thì nén lò xo
    let press = if hop >= AIR { ((hop - AIR) / (1.0 - AIR) * PI).sin() } else { 0.0 } * big;
    limbs(
        &mut p,
        |s| v3(0.05 - 0.10 * x.run, -0.12 + 0.006 * hum + 0.26 * h - 0.05 * press, 0.27 + 0.07 * h + 0.02 * s * press),
        v3(0.0, 0.05, 0.0),
    );
    heave(&mut p, v3(0.0, 0.004 * hum - 0.115 * press, 0.0));
    lean(&mut p, v3(0.11 * x.run + 0.02 * x.amp, -0.02 * x.run, 0.0));
    p.turn_head(0.0, 0.02 - 0.05 * x.run, 0.0);
    p.lift_by(v3(0.0, 0.27 * h, 0.0), false);
    // Bay lên thì lò xo duỗi ra, đế chân lết phía sau
    for l in &mut p.legs[2..] {
        l.foot = l.foot + v3(-0.10 * h * x.run, -0.10 * h, 0.0);
    }
    p
}

/// Ép lò xo xuống hết, ngồi lên đế lắc lư theo nhạc; `wash` thì hai tay vặn hai mặt trống.
fn sit(t: f32, wash: f32) -> Pose {
    let beat = (t * 7.5).sin();
    let sway = (t * 3.75).sin();
    let mut p = base();
    heave(&mut p, v3(0.0, -0.125 + 0.012 * beat, 0.0));
    let twist = t * 6.0;
    limbs(
        &mut p,
        |s| {
            let rest = v3(0.09, -0.13 + 0.03 * (beat * s).max(0.0), 0.25);
            let (sn, c) = (twist * s).sin_cos();
            rest.lerp(v3(0.02 + 0.055 * c, 0.42 + 0.055 * sn, 0.39), wash)
        },
        v3(0.0, 0.05, 0.0),
    );
    lean(&mut p, v3(0.0, 0.0, 0.035 * sway));
    p.turn_head(0.0, 0.06, 0.12 * sway);
    p
}

/// Vươn cổ lên cao cho đầu xoay tròn; góc xoay cộng ở `twist`.
fn stretch(t: f32) -> Pose {
    let mut p = base();
    let bob = (t * 9.0).sin();
    limbs(&mut p, |_| v3(0.10, -0.03, 0.225), v3(0.0, 0.05, 0.0));
    p.head = p.head + v3(0.0, 0.20 + 0.02 * bob, 0.0);
    heave(&mut p, v3(0.0, -0.045 + 0.015 * bob, 0.0));
    p
}

/// Tắt máy: lò xo xẹp, đầu gục xuống thân, râu rũ hai bên.
fn sleep(t: f32) -> Pose {
    let br = (t * 1.5).sin();
    let mut p = base();
    heave(&mut p, v3(0.0, -0.135, 0.0));
    limbs(&mut p, |_| v3(0.10, -0.17, 0.22), v3(0.0, 0.05, 0.0));
    p.head = p.head + v3(0.03, -0.045 + 0.006 * br, 0.0);
    p.turn_head(0.0, -0.10 + 0.015 * br, 0.12);
    p.brush = antenna(0.0, 0.70);
    p
}

/// Dáng theo tâm trạng. `mt` là từ lúc bắt đầu tâm trạng đó.
fn mood(m: Mood, t: f32, mt: f32) -> Pose {
    let mut p = base();
    let ground = v3(0.0, 0.05, 0.0);
    match m {
        Mood::Dizzy => {
            // Cả người ngả nghiêng trên lò xo như con lật đật
            let (s, c) = (mt * 5.6).sin_cos();
            heave(&mut p, v3(0.09 * c, -0.02, 0.13 * s));
            limbs(&mut p, |k| v3(0.06 + 0.08 * c, -0.07 + 0.09 * k * s, 0.30), ground);
            lean(&mut p, v3(0.05 * c, 0.0, 0.08 * s));
            p.head_u = v3(0.26 * c, 1.0, 0.46 * s);
            p.head_f = v3(1.0, 0.0, 0.12 * c);
            p.fix_head();
            p.brush = antenna(0.3 * s, 0.25 + 0.25 * c);
        }
        Mood::Startled => {
            // Đầu bật tung lên khỏi người như hộp lò xo, râu dựng đứng
            let shiver = (t * 55.0).sin() * 0.012;
            limbs(&mut p, |_| v3(0.04 + shiver, 0.17, 0.33), ground);
            let pop = 0.30 * (1.0 - 0.45 * smooth(0.15, 0.75, mt)) + 0.04 * (mt * 34.0).sin() * smooth(0.8, 0.1, mt);
            p.head = p.head + v3(0.0, pop, 0.0);
            p.turn_head(0.0, 0.08, 0.0);
            p.brush = antenna(0.0, -0.26);
        }
        Mood::Dragged => {
            // Nằm sấp bám chấm, lò xo bị kéo dài ngoẵng, đế chân lết theo sau
            let w = (t * 19.0).sin();
            p.pelvis = v3(-0.24, 0.18, 0.0);
            p.mid = v3(-0.09, 0.23, 0.0);
            p.chest = v3(0.10, 0.28, 0.0);
            p.head = v3(0.22, 0.42 + 0.012 * w, 0.0);
            limbs(&mut p, |s| v3(0.64, -0.13, 0.11 + 0.01 * s * w), v3(-0.70 - 0.05 * w, 0.075 + 0.02 * w, 0.03 * w));
            p.turn_head(0.0, 0.12, 0.06 * w);
            p.brush = antenna(-0.8, 0.10);
        }
        Mood::Angry => {
            // Nện chân xuống đất liên hồi, hai càng vung lên xuống
            let beat = mt * 19.0;
            let hop = beat.sin().abs();
            limbs(&mut p, |s| v3(0.15, 0.02 + 0.13 * (beat * s).sin(), 0.27), ground);
            heave(&mut p, v3(0.0, -0.05 + 0.10 * hop, 0.0));
            p.head = p.head + v3(0.03, -0.02 * hop, 0.010 * (t * 60.0).sin());
            p.turn_head(0.0, -0.02, 0.07 * beat.sin());
            p.brush = antenna(-0.3, 0.10 * (t * 60.0).sin());
        }
        Mood::Petted => {
            // Nhún lên nhún xuống, hai tay ôm đầu, râu vẫy
            let (s, c) = (t * 4.2).sin_cos();
            let dip = (t * 8.4).sin();
            heave(&mut p, v3(0.0, -0.03 + 0.045 * dip, 0.035 * s));
            limbs(&mut p, |k| v3(0.17, 0.25 + 0.02 * k * c, 0.22), ground);
            p.head = p.head + v3(0.0, 0.0, 0.02 * s);
            p.turn_head(0.0, 0.10, 0.19 * s);
            p.brush = antenna(0.0, 0.18 * dip);
        }
        Mood::Tired => {
            // Hết pin: lò xo xẹp dần, đầu gục phía trước, tay thõng chạm đất
            let sag = (mt * 5.0).sin();
            heave(&mut p, v3(0.0, -0.105 + 0.012 * sag, 0.0));
            limbs(&mut p, |_| v3(0.15, -0.20, 0.24), ground);
            lean(&mut p, v3(0.07, -0.02, 0.0));
            p.head = p.head + v3(0.03, -0.035 + 0.012 * sag, 0.0);
            p.turn_head(0.0, -0.06 + 0.05 * sag, 0.08);
            p.brush = antenna(0.0, 0.55);
        }
    }
    p
}

pub fn pose(t: f32, x: &Mix, m: &Motion) -> Pose {
    let rest = (1.0 - x.sit - x.spin - x.sleep - x.mood.iter().sum::<f32>()).max(1e-4);
    let mut items = vec![(go(t, x, m.hop), rest)];
    if x.sit > 0.002 {
        items.push((sit(t, x.wash), x.sit));
    }
    if x.spin > 0.002 {
        items.push((stretch(t), x.spin));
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
    p.head = p.head + v3(0.0, m.neck, 0.0);
    for (i, q) in p.brush.iter_mut().enumerate() {
        let k = i as f32 / (TAIL - 1) as f32;
        *q = *q + v3(m.ant * 0.30 * k * k, -0.08 * m.ant.abs() * k * k, 0.0);
    }
    p.fx = Fx { wand: [m.dial, m.bulb], trail: smooth(0.15, 0.8, x.run), orbit: x.wash, clock: t, ..Default::default() };
    p
}

/// Đầu ngoái về phía người xem và xoay trọn vòng quanh cổ.
pub fn twist(p: &mut Pose, m: &Motion, free: f32) {
    let a = m.rot + m.peek * free;
    if a != 0.0 {
        let (s, c) = a.sin_cos();
        let turn = |v: V3| v3(v.x * c - v.z * s, v.y, v.z * c + v.x * s);
        p.head_f = turn(p.head_f);
        p.head_u = turn(p.head_u);
    }
}

pub fn shoulder(p: &Pose, s: f32) -> V3 {
    p.mid + mirror(SHOULDER, s)
}

/// Đập tay, chỉ số 0 = tay trái, 1 = tay phải: tay lò xo phóng tới chấm, nhả ra thì giơ lên cao.
pub fn punch(p: &mut Pose, down: [f32; 2], up: [f32; 2], target: [V3; 2]) {
    let d = down[0].max(down[1]);
    let u = up[0].max(up[1]) * (1.0 - d);
    let tilt = down[1] - down[0];
    lean(p, v3(0.08 * d - 0.02 * u, -0.025 * d + 0.015 * u, 0.03 * tilt));
    for k in 0..2 {
        let (i, s) = if k == 0 { (1, -1.0) } else { (0, 1.0) };
        let raised = p.mid + mirror(v3(0.03, 0.36, 0.40), s);
        p.legs[i].hip = shoulder(p, s);
        p.legs[i].foot = p.legs[i].foot.lerp(raised, up[k]).lerp(target[k], down[k]);
    }
    p.turn_head(0.10 * tilt, 0.08 * u - 0.16 * d, 0.13 * tilt - 0.12 * (up[1] - up[0]) * (1.0 - d));
}

/// Nút giữa: nén lò xo xuống, bật lên cao, giáng hai nắm tay xuống hai bên chấm.
pub fn slam(p: &mut Pose, crouch: f32, air: f32, land: f32, target: [V3; 2], height: f32) {
    heave(p, v3(-0.03 * crouch + 0.10 * land, -0.13 * crouch + 0.03 * air - 0.09 * land, 0.0));
    p.head = p.head + v3(0.03 * land, -0.05 * crouch + 0.09 * air - 0.04 * land, 0.0);
    let rise = v3(0.0, height * 1.25, 0.0);
    p.lift_by(rise, false);
    for i in 0..2 {
        let s = side(i);
        let back = p.mid + mirror(v3(-0.15, -0.03, 0.33), s);
        let high = p.mid + mirror(v3(0.05, 0.47, 0.30), s);
        p.legs[i].hip = shoulder(p, s);
        p.legs[i].foot = p.legs[i].foot.lerp(back, crouch).lerp(high, air).lerp(target[if s > 0.0 { 1 } else { 0 }], land);
        let f = &mut p.legs[i + 2].foot;
        *f = *f + v3(-0.10 * air, -0.12 * air, 0.0);
    }
    p.turn_head(0.0, 0.12 * air - 0.18 * land, 0.0);
}

pub(crate) fn radii() -> V3 {
    v3(DRUM, DRUM, HALF)
}

/// Dây lò xo: các vòng nghiêng xen kẽ quanh trục `a`-`b`, càng kéo dài vòng càng thưa.
#[allow(clippy::too_many_arguments)]
fn coil(r: &mut Renderer, a: V3, b: V3, side: V3, n: usize, ra: f32, rb: f32, wire: f32) {
    let d = b - a;
    let dir = d.norm();
    let f = (side - dir * side.dot(dir)).norm();
    let g = f.cross(dir);
    r.cap(a, b, 0.030, 0.030, 0.002);
    let gap = d.len() / n as f32;
    let tilt = (gap * 2.2).clamp(0.05, 0.30);
    for i in 0..n {
        let k = (i as f32 + 0.5) / n as f32;
        let t = if i % 2 == 0 { tilt } else { -tilt };
        let u = (dir + f * t).norm();
        let w = lerp(ra, rb, k);
        r.blob(&Head { r: v3(w, wire.min(w * 0.2), w), c: a + d * k, f: (f - dir * t).norm(), u, s: g, round: 0.0 }, 0.002);
    }
}

pub(crate) fn build(r: &mut Renderer, pose: &Pose, cam: &Cam, head: &Head) {
    let c = |p: V3| cam.dir(p);
    let on = |q: V3| head.c + head.f * q.x + head.u * q.y + head.s * q.z;
    r.blob(&Head { round: -0.03, ..*head }, 0.0001);
    let mut n = r.paint(0, SHELL);

    // Khối thứ hai luôn là tâm thân, để phần tô màu tìm được đồng hồ
    let whole = pose.fan > 0.5;
    let up = (pose.chest - pose.pelvis).norm();
    let fwd = v3(1.0, 0.0, 0.0);
    let fwd = (fwd - up * up.dot(fwd)).norm();
    let core = Head { r: v3(0.10, 0.10, 0.10), c: c(pose.mid), f: c(fwd), u: c(up), s: c(fwd.cross(up)), round: 0.0 };
    r.blob(&if whole { core } else { Head { r: v3(0.02, 0.02, 0.02), round: 0.0, ..*head } }, 0.0001);
    if whole {
        // Cái xô: dưới thon trên loe
        r.cap(c(pose.mid - up * 0.075), c(pose.mid + up * 0.060), 0.104, 0.158, 0.004);
    }
    n = r.paint(n, PAIL);

    // Hai mặt trống, mỗi mặt có núm ở giữa
    for s in [-1.0f32, 1.0] {
        let disc = |k: f32, w: f32, h: f32| Head { r: v3(w, h, w), c: on(v3(0.0, 0.0, k * s)), f: head.f, u: head.s, s: -head.u, round: 0.0 };
        r.blob(&disc(HALF - 0.012, DRUM + 0.022, 0.028), 0.004);
        r.blob(&disc(HALF + 0.036, 0.070, 0.017), 0.004);
    }
    n = r.paint(n, KNOB);
    for s in [-1.0f32, 1.0] {
        let at = |i: usize| on(mirror(pose.brush[i], s));
        for i in 1..TAIL {
            r.cap(at(i - 1), at(i), 0.019, 0.015, 0.004);
        }
    }
    n = r.paint(n, STEEL);
    for s in [-1.0f32, 1.0] {
        let tip = on(mirror(pose.brush[TAIL - 1], s));
        r.cap(tip, tip, 0.033, 0.033, 0.002);
    }
    n = r.paint(n, KNOB);
    // Đèn báo giữa đỉnh đầu
    r.cap(on(v3(-0.01, DRUM - 0.01, 0.0)), on(v3(-0.01, DRUM + 0.022, 0.0)), 0.050, 0.046, 0.002);
    n = r.paint(n, BULB);
    if !whole {
        return;
    }

    // Cổ và chân đều là lò xo
    let sideways = head.f + head.s * 0.02;
    coil(r, c(pose.mid + up * 0.19), c(pose.head - pose.head_u * (DRUM - 0.01)), sideways, 3, 0.080, 0.080, 0.016);
    let leg = &pose.legs[2];
    coil(r, c(leg.foot + v3(0.0, SOLE - 0.05, 0.0)), c(pose.mid - up * 0.16), c(v3(0.0, 0.0, 1.0)), 4, 0.098, 0.082, 0.018);
    n = r.paint(n, STEEL);
    // Đế chân tròn như giác hút, viền dưới loe
    let lie = |y: f32, w: f32, h: f32| Head { r: v3(w, h, w), c: c(leg.foot + v3(0.0, y, 0.0)), f: c(v3(1.0, 0.0, 0.0)), u: c(v3(0.0, 1.0, 0.0)), s: c(v3(0.0, 0.0, 1.0)), round: 0.0 };
    r.blob(&lie(-0.024, 0.158, 0.026), 0.004);
    r.blob(&lie(0.0, 0.118, 0.052), 0.02);
    n = r.paint(n, FOOT);

    // Tay là ống nhún
    for (i, l) in pose.legs[..2].iter().enumerate() {
        // Duỗi hết thì thẳng, gập lại thì khuỷu cong ra ngoài
        let slack = clamp01((0.36 - (l.foot - l.hip).len()) / 0.2);
        let mid = l.hip.lerp(l.foot, 0.5) + v3(-0.05, -0.02, 0.09 * side(i)) * slack;
        r.cap(c(l.hip), c(mid), 0.036, 0.034, 0.01);
        r.cap(c(mid), c(l.foot), 0.034, 0.034, 0.01);
    }
    n = r.paint(n, HOSE);
    // Hai càng kẹp hình chữ C
    for l in &pose.legs[..2] {
        let out = ((l.foot - l.hip).norm() + v3(0.25, 0.0, 0.0)).norm();
        let wide = v3(0.0, 0.35, 1.0);
        let wide = (wide - out * wide.dot(out)).norm();
        let wrist = l.foot;
        r.cap(c(wrist - out * 0.015), c(wrist + out * 0.010), 0.050, 0.050, 0.004);
        for s in [-1.0f32, 1.0] {
            let bow = wrist + out * 0.055 + wide * (0.070 * s);
            r.cap(c(wrist + wide * (0.02 * s)), c(bow), 0.030, 0.029, 0.01);
            r.cap(c(bow), c(wrist + out * 0.125 + wide * (0.036 * s)), 0.029, 0.021, 0.01);
        }
    }
    r.paint(n, KNOB);
}

type Rgb = (f32, f32, f32);
fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    (lerp(a.0, b.0, t), lerp(a.1, b.1, t), lerp(a.2, b.2, t))
}

const INK: Rgb = (0.15, 0.11, 0.28);

/// Bề mặt có hai chất liệu gần nhau nhất `a`, `b` và tỉ lệ pha để ranh giới mịn.
#[allow(clippy::too_many_arguments)]
pub(crate) fn shade(sc: &Scene, ells: &[Head], p: V3, n: V3, ao: f32, inv: f32, a: u8, b: u8, w: f32) -> Rgb {
    let c = stuff(sc, ells, p, n, ao, inv, a);
    if a == b || w <= 0.003 {
        c
    } else {
        mix(c, stuff(sc, ells, p, n, ao, inv, b), w)
    }
}

fn stuff(sc: &Scene, ells: &[Head], p: V3, n: V3, ao: f32, inv: f32, mat: u8) -> Rgb {
    let l = v3(-0.42, 0.78, 0.46);
    let k = (0.5 + 0.5 * n.dot(l)) * (0.50 + 0.50 * ao);
    let t = smooth(0.14, 0.88, k);
    let spec = n.dot(v3(-0.246, 0.457, 0.855)).max(0.0);
    let two = |lo: Rgb, hi: Rgb| mix(lo, hi, t);
    // Sơn tĩnh điện: bóng gắt hơn vỏ cam hay vải
    let shiny = |c: Rgb, a: f32| mix(c, (1.0, 0.99, 0.97), spec.powi(34) * a);
    let hot = sc.face.cross;
    let shell = || shiny(mix(two((0.31, 0.24, 0.60), (0.72, 0.66, 0.99)), two((0.52, 0.12, 0.28), (0.98, 0.45, 0.45)), 0.65 * hot), 0.62);
    let pail = || shiny(two((0.66, 0.58, 0.68), (1.0, 0.97, 0.91)), 0.5);
    match mat {
        SHELL => face(sc, &ells[0], p, n, inv, t, shell()),
        PAIL => belly(sc, &ells[1], p, n, inv, t, pail(), shell()),
        KNOB => shiny(two((0.72, 0.42, 0.06), (1.0, 0.83, 0.26)), 0.55),
        HOSE => {
            // Ống xếp nếp: vân ngang đều theo khoảng cách tới giữa thân
            let ring = (((p - ells[1].c).len() * 118.0).sin() * 0.5 + 0.5) * smooth(34.0, 60.0, sc.unit);
            mix(two((0.20, 0.19, 0.30), (0.60, 0.61, 0.74)), (0.16, 0.14, 0.26), ring * 0.55)
        }
        FOOT => shiny(two((0.62, 0.17, 0.22), (1.0, 0.50, 0.42)), 0.50),
        STEEL => shiny(two((0.24, 0.23, 0.36), (0.66, 0.67, 0.80)), 0.5),
        _ => {
            // Bóng đèn: tắt thì xanh ngọc sẫm, sáng thì vàng chanh
            let on = sc.pose.fx.wand[1];
            shiny(mix(two((0.10, 0.42, 0.42), (0.50, 0.90, 0.80)), mix((0.85, 1.0, 0.62), (1.0, 1.0, 0.86), t), on), 0.6)
        }
    }
}

/// Khoảng cách tới hình chữ nhật bo góc nửa cạnh (w, h).
fn slab(x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let (qx, qy) = (x.abs() - w + r, y.abs() - h + r);
    (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r
}

/// Mặt trống: hai mắt kính to nhỏ có vành, miệng là khe loa. Toạ độ trải phẳng theo mặt cong.
fn face(sc: &Scene, head: &Head, p: V3, n: V3, inv: f32, t: f32, shell: Rgb) -> Rgb {
    let q = p - head.c;
    let (x, z) = (q.dot(head.f), q.dot(head.s));
    let y = q.dot(head.u).atan2(x) * DRUM;
    let aa = inv * 0.9;
    let ink = |d: f32| clamp01(0.5 - d / aa);
    // Hai đường gân chạy quanh trống
    let rib = ink((z.abs() - 0.226).abs() - 0.006) * 0.45 * smooth(40.0, 70.0, sc.unit);
    let mut c = mix(shell, INK, rib);
    let front = smooth(0.05, 0.30, n.z) * smooth(0.0, 0.03, x);
    if front <= 0.0 || y.abs() > 0.26 {
        return c;
    }
    let side = if z >= 0.0 { 1.0 } else { -1.0 };
    let f = &sc.face;
    // Mắt bên phải to hơn mắt bên trái
    let r = if side > 0.0 { 0.100 } else { 0.082 };
    let (ex, ey) = (z.abs() - if side > 0.0 { 0.110 } else { 0.102 }, y - if side > 0.0 { 0.084 } else { 0.074 });
    let d = (ex * ex + ey * ey).sqrt();
    c = mix(c, INK, ink(d - r - 0.012) * front * 0.9);
    c = mix(c, mix((0.80, 0.48, 0.08), (1.0, 0.85, 0.32), t), ink(d - r) * front);
    let lens = r - 0.017;
    let in_eye = ink(d - lens) * front;
    let mut e = mix((0.86, 0.88, 0.90), (1.0, 1.0, 0.97), t);
    let line = |d: f32| ink(d - 0.0115);
    if f.swirl > 0.5 {
        e = mix(e, INK, swirl(ex * side, ey, lens, f.turn * side, aa));
    } else if f.happy > 0.5 {
        // Thích: hai nét mái nhà
        e = mix(e, INK, line((ey - 0.022 + ex.abs() * 0.9).abs() * 0.74).min(ink(ex.abs() - lens * 0.70)));
    } else {
        // Con ngươi tròn nở ra co vào, có vệt xanh ngọc
        let (lx, ly) = (sc.face.look.0 * 0.016 * side - 0.006, sc.face.look.1 * 0.014);
        let (px, py) = (ex - lx, ey - ly);
        let l = (px * px + py * py).sqrt();
        let w = lens * lerp(0.58, 0.78, f.pupil);
        e = mix(e, INK, ink(l - w));
        e = mix(e, (0.36, 0.86, 0.82), ink((l - w * 0.62).abs().max(py + w * 0.15) - 0.009) * 0.9);
        let g = ((px * side - w * 0.34 * light(head)).powi(2) + (py - w * 0.40).powi(2)).sqrt();
        e = mix(e, (1.0, 1.0, 1.0), ink(g - w * 0.30));
        // Nắp mắt sập xuống khi chớp, ngủ, mệt; bực thì sập chéo về phía giữa
        let shut = lerp(-lens * 1.15, lens * 1.1, f.open) - f.cross * (0.040 - ex * 0.75);
        let lid = mix(shell, INK, 0.10);
        e = mix(e, lid, ink(shut - ey));
        e = mix(e, INK, ink((ey - shut).abs() - 0.0095) * smooth(1.0, 0.93, f.open).max(f.cross));
        if f.open < 0.14 {
            e = mix(lid, INK, ink((ey + lens * 0.30 - ex * ex * 4.0).abs() - 0.0105));
        }
    }
    c = mix(c, e, in_eye);
    // Miệng: khe loa, vui thì mở ra thấy lưới
    let my = y + 0.050;
    let wob = if f.swirl > 0.5 { 0.012 * (z * 95.0).sin() } else { 0.0 };
    let curl = lerp(1.0, -1.0, f.cross) * z * z * 6.0;
    let slit = ((my - curl - wob).abs() - 0.0095).max(z.abs() - 0.060);
    let wide = f.joy.max(0.8 * f.pant);
    c = mix(c, INK, ink(slit) * front * (1.0 - smooth(0.35, 0.5, wide)));
    if wide > 0.35 {
        let (mw, mh) = (lerp(0.046, 0.072, f.joy), 0.032 * wide);
        c = mix(c, INK, ink(slab(z, my, mw, mh, mh)) * front);
        let hole = slab(z, my, mw - 0.011, (mh - 0.011).max(0.002), (mh - 0.011).max(0.002));
        let bars = ((z / 0.024 + 0.5).rem_euclid(1.0) - 0.5).abs() * 0.024 - 0.0045;
        c = mix(c, if f.pant > 0.3 { (0.95, 0.45, 0.45) } else { (1.0, 0.83, 0.36) }, ink(hole.max(-bars)) * front * smooth(0.5, 0.9, wide));
    }
    c
}

/// Thân xô: vành trên sơn cùng màu đầu, giữa là đồng hồ tròn có kim nhảy theo tâm trạng.
#[allow(clippy::too_many_arguments)]
fn belly(sc: &Scene, body: &Head, p: V3, n: V3, inv: f32, t: f32, pail: Rgb, shell: Rgb) -> Rgb {
    let q = p - body.c;
    let (x, y, z) = (q.dot(body.f), q.dot(body.u) - 0.035, q.dot(body.s));
    let edge = clamp01(0.5 - (0.078 - y) / (inv * 0.9));
    let shell = mix(mix(pail, INK, clamp01(0.5 - ((y - 0.078).abs() - 0.007) / (inv * 0.9)) * 0.7), shell, edge);
    if x < 0.0 {
        return shell;
    }
    let aa = inv * 0.9;
    let ink = |d: f32| clamp01(0.5 - d / aa);
    let front = smooth(0.05, 0.35, n.z);
    let r = (y * y + z * z).sqrt();
    let mut c = mix(shell, INK, ink(r - 0.086) * front * 0.85);
    let zone = z.atan2(y); // 0 = lên trên, dương = sang phải người máy
    let glass = mix((0.72, 0.78, 0.80), (0.97, 1.0, 0.97), t);
    c = mix(c, mix(glass, (1.0, 0.45, 0.38), ink((0.55 - zone).max(0.048 - r)) * 0.9), ink(r - 0.073) * front);
    let (s, k) = lerp(-1.35, 1.35, sc.pose.fx.wand[0]).sin_cos();
    let h = clamp01((z * s + y * k) / 0.060) * 0.060;
    let needle = ((z - s * h).powi(2) + (y - k * h).powi(2)).sqrt() - 0.0095;
    mix(c, INK, ink(needle.min(r - 0.018)) * front)
}
