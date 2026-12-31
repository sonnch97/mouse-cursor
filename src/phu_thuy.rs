//! Phù thủy nhỏ cưỡi chổi: dáng, chuyển động riêng, hình khối, màu và những ngôi sao phép.
//!
//! Dùng chung khung `Pose`: `pelvis` là chỗ ngồi trên chổi, chân trước là tay, `tail` là đuôi khăn,
//! `brush` là sống mũ (ghi trong hệ của đầu), `fan_axis` là hướng cán chổi.
use crate::cam::settle;
use crate::math::*;
use crate::pose::{Fx, Leg, Pose, TAIL};
use crate::tam_trang::Mood;
use crate::render::{light, over, swirl, Cam, Head, Renderer, Scene, Ticks, PITCH};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Độ cao cán chổi so với mặt đất.
const SEAT: f32 = 0.33;
/// Tay với xa nhất.
const ARM: f32 = 0.36;
const WAND: f32 = 0.27;
const HEAD_R: V3 = v3(0.230, 0.225, 0.250);

const SKIN: u8 = 0;
const HAIR: u8 = 1;
const CLOTH: u8 = 2;
const GOLD: u8 = 3;
const BOOT: u8 = 4;
const WOOD: u8 = 5;
const STRAW: u8 = 6;
const BIND: u8 = 7;
const HAND: u8 = 8;
const GLOW: u8 = 9;

#[derive(Clone, Copy, Default)]
pub struct Mix {
    pub run: f32,
    pub sit: f32,
    pub wash: f32,
    pub spin: f32,
    pub sleep: f32,
    /// Mức của từng tâm trạng, theo thứ tự `Mood::ALL`, và đã bao lâu.
    pub mood: [f32; 6],
    pub mood_t: f32,
}

/// Chuyển động riêng: nhào lộn, chúi mũi chổi khi tăng tốc, mũ và khăn bay theo.
#[derive(Clone, Copy, Default)]
pub struct Motion {
    /// Góc nhào lộn.
    pub rot: f32,
    /// Quay người ra phía người xem lúc rảnh.
    pub turn: f32,
    dip: f32,
    dip_v: f32,
    /// Mũ và khăn bị kéo ra sau.
    drag: f32,
    drag_v: f32,
    /// Cây đũa hiện ra ở từng tay.
    wand: [f32; 2],
}

impl Motion {
    pub fn step(&mut self, dt: f32, forward: f32, yaw: f32, spin: Option<f32>, lounge: bool, wand: [bool; 2]) {
        match spin {
            Some(a) => self.rot = a,
            None if self.rot != 0.0 => settle(&mut self.rot, 6.0, dt),
            None => {}
        }
        let off = wrap_pi(yaw - FRAC_PI_2);
        // Nghỉ thì đậu nghiêng cho thấy cả người lẫn chổi
        let want = if lounge { off.signum() * off.abs().clamp(0.45, 1.05) - off } else { 0.0 };
        self.turn += (want - self.turn) * ease(if lounge { 5.0 } else { 14.0 }, dt);
        for _ in 0..4 {
            let h = dt / 4.0;
            let dip = (-forward * 0.045).clamp(-0.34, 0.20);
            self.dip_v += (150.0 * (dip - self.dip) - 13.0 * self.dip_v) * h;
            self.dip += self.dip_v * h;
            let drag = (forward * 0.10).clamp(-0.3, 1.0);
            self.drag_v += (190.0 * (drag - self.drag) - 11.0 * self.drag_v) * h;
            self.drag += self.drag_v * h;
        }
        for (w, on) in self.wand.iter_mut().zip(wand) {
            *w += (if on { 1.0 } else { 0.0 } - *w) * ease(if on { 40.0 } else { 9.0 }, dt);
        }
    }

    pub fn lively(&self) -> bool {
        self.rot != 0.0 || self.dip_v.abs() > 0.05 || self.drag_v.abs() > 0.08 || self.wand[0].max(self.wand[1]) > 0.02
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

/// Sống mũ: đi lên rồi gập ra sau. `drag` kéo chóp mũ ra sau thêm.
fn hat(drag: f32) -> [V3; TAIL] {
    let base = [v3(-0.055, 0.125, 0.0), v3(-0.085, 0.235, 0.0), v3(-0.125, 0.330, 0.01), v3(-0.185, 0.405, 0.02), v3(-0.265, 0.440, 0.035), v3(-0.345, 0.415, 0.05)];
    let mut out = base;
    for (i, p) in out.iter_mut().enumerate() {
        let k = i as f32 / (TAIL - 1) as f32;
        *p = *p + v3(-0.16 * drag * k * k, -0.13 * drag.max(0.0) * k * k, 0.0);
    }
    out
}

/// Khung ngồi thẳng trên chổi.
fn base(t: f32) -> Pose {
    let seat = v3(-0.08, SEAT + 0.03, 0.0);
    let chest = v3(-0.05, SEAT + 0.235, 0.0);
    let mut legs = [Leg { hip: seat, foot: seat, r: 0.05 }; 4];
    for (i, l) in legs.iter_mut().enumerate() {
        let s = side(i);
        *l = if i < 2 {
            Leg { hip: chest + v3(0.02, 0.005, 0.085 * s), foot: v3(0.22 + 0.03 * s, SEAT + 0.04, 0.03 * s), r: 0.045 }
        } else {
            Leg { hip: v3(-0.03, SEAT, 0.10 * s), foot: v3(-0.02, SEAT - 0.235, 0.135 * s), r: 0.055 }
        };
    }
    let knot = chest + v3(-0.08, 0.05, 0.05);
    Pose {
        pelvis: seat,
        mid: seat.lerp(chest, 0.5),
        chest,
        r_pelvis: 0.16,
        r_mid: 0.12,
        r_chest: 0.09,
        head: chest + v3(0.03, 0.245, 0.0),
        head_f: v3(1.0, 0.06, 0.0),
        head_u: v3(0.0, 1.0, 0.0),
        legs,
        tail: std::array::from_fn(|i| {
            let k = i as f32 / (TAIL - 1) as f32;
            knot + v3(-0.13 * k.sqrt() - 0.05 * k, -0.27 * k, 0.03 * k + 0.03 * (t * 2.2 - k * 2.5).sin() * k)
        }),
        brush: hat(0.0),
        fan: 1.0,
        fan_axis: v3(1.0, 0.03, 0.0),
        ears_back: 0.0,
        squash: 0.0,
        fx: Fx::default(),
        aura: None,
    }
}

fn shift(p: &mut Pose, d: V3) {
    p.lift_by(d, false);
}

/// Bay: đứng tại chỗ thì lơ lửng, chạy nhanh thì rạp người, khăn duỗi ra sau.
fn fly(t: f32, run: f32) -> Pose {
    let mut p = base(t);
    let lean = v3(0.10, -0.055, 0.0) * run;
    p.chest = p.chest + lean;
    p.mid = p.mid + lean * 0.5;
    p.head = p.head + lean * 1.5;
    for i in 0..2 {
        p.legs[i].hip = p.legs[i].hip + lean;
        p.legs[i].foot = p.legs[i].foot + v3(0.09, 0.0, 0.0) * run;
        let kick = (t * 2.1 + side(i)).sin() * 0.03 * (1.0 - run);
        let l = &mut p.legs[i + 2];
        l.foot = (l.foot + v3(kick, 0.0, 0.0)).lerp(v3(-0.30, SEAT - 0.11 + 0.02 * (t * 9.0 + side(i)).sin(), 0.10 * side(i)), run);
    }
    let knot = p.chest + v3(-0.08, 0.05, 0.05);
    for (i, q) in p.tail.iter_mut().enumerate() {
        let k = i as f32 / (TAIL - 1) as f32;
        let stream = knot + v3(-0.46 * k, 0.03 * k + 0.055 * (t * 13.0 - k * 5.0).sin() * k, 0.03 * k);
        *q = (*q + lean).lerp(stream, run);
    }
    shift(&mut p, v3(0.0, 0.03 * (t * 2.6).sin() * (1.0 - run), 0.0));
    p
}

/// Đậu thấp xuống, đung đưa chân; `wash` thì giơ đũa vẽ vòng cho sao bay quanh.
fn sit(t: f32, wash: f32) -> Pose {
    let mut p = base(t);
    for i in 0..2 {
        let s = side(i);
        let swing = (t * 3.6 + if s > 0.0 { 0.0 } else { 2.6 }).sin();
        p.legs[i + 2].foot = v3(0.05 + 0.10 * swing, SEAT - 0.225 + 0.03 * swing.abs(), 0.135 * s);
    }
    // Tay trái vịn cán chổi, tay phải để lên đùi hoặc giơ đũa
    p.legs[1].foot = v3(0.16, SEAT + 0.04, -0.03);
    let round = v3((t * 6.0).cos() * 0.06, 0.0, (t * 6.0).sin() * 0.07);
    p.legs[0].foot = v3(0.05, SEAT + 0.08, 0.17).lerp(p.chest + v3(0.14, 0.17, 0.34) + round, wash);
    p.chest = p.chest + v3(-0.03, 0.0, 0.0);
    p.head = p.head + v3(-0.035, 0.0, 0.0);
    p.turn_head(0.0, 0.05 + 0.08 * wash, 0.10 * (t * 1.8).sin());
    shift(&mut p, v3(0.0, -0.045 + 0.022 * (t * 2.2).sin(), 0.0));
    p
}

/// Ngủ gục trên cán chổi, chổi là là sát đất.
fn sleep(t: f32) -> Pose {
    let br = (t * 1.5).sin();
    let mut p = base(t * 0.4);
    let lean = v3(0.13, -0.075 + 0.008 * br, 0.0);
    p.chest = p.chest + lean;
    p.mid = p.mid + lean * 0.5;
    p.head = v3(0.215, SEAT + 0.265 + 0.012 * br, 0.03);
    p.head_f = v3(0.86, -0.50, 0.16);
    p.head_u = v3(0.42, 0.86, 0.26);
    p.fix_head();
    for i in 0..2 {
        let s = side(i);
        p.legs[i].hip = p.legs[i].hip + lean;
        p.legs[i].foot = v3(0.32, SEAT + 0.035, 0.055 * s);
        p.legs[i + 2].foot = v3(-0.06, SEAT - 0.215, 0.13 * s);
    }
    for q in p.tail.iter_mut() {
        *q = *q + lean;
    }
    shift(&mut p, v3(0.0, -0.06 + 0.012 * br, 0.0));
    p
}

/// Dáng theo tâm trạng. `mt` là từ lúc bắt đầu tâm trạng đó.
fn mood(m: Mood, t: f32, mt: f32) -> Pose {
    match m {
        Mood::Dizzy => {
            // Chổi chao vòng tròn, đầu lảo đảo, tay bám cán chổi
            let (s, c) = (mt * 5.6).sin_cos();
            let mut p = base(t);
            for i in 0..2 {
                p.legs[i + 2].foot = p.legs[i + 2].foot + v3(0.10 * c, 0.02 * s, 0.07 * s);
            }
            let lean = v3(0.05 * c, 0.0, 0.07 * s);
            p.chest = p.chest + lean;
            p.mid = p.mid + lean * 0.5;
            p.head = p.head + lean * 2.0;
            p.head_u = v3(0.30 * c, 1.0, 0.44 * s);
            p.head_f = v3(1.0, 0.05, 0.12 * s);
            p.fix_head();
            shift(&mut p, v3(0.06 * s, 0.05 * (mt * 11.2).sin(), 0.10 * c));
            p
        }
        Mood::Startled => {
            // Mũ bật khỏi đầu, tay chân vung ra
            let shiver = (t * 55.0).sin() * 0.012;
            let mut p = base(t);
            for i in 0..2 {
                let s = side(i);
                p.legs[i].foot = p.chest + v3(0.04 + shiver, 0.22, 0.38 * s);
                p.legs[i + 2].foot = v3(0.10, SEAT - 0.17, 0.25 * s);
            }
            p.squash = 1.0;
            p.turn_head(0.0, 0.10, 0.0);
            p
        }
        Mood::Dragged => {
            // Hai tay bám chấm, người và chổi bị lôi theo phía sau
            let mut p = fly(t, 1.0);
            let w = (t * 17.0).sin();
            for i in 0..2 {
                p.legs[i].foot = v3(0.58, SEAT + 0.02, 0.07 * side(i));
                p.legs[i + 2].foot = v3(-0.42, SEAT - 0.05 + 0.05 * w * side(i), 0.13 * side(i));
            }
            p.chest.z += 0.02 * w;
            p.head = p.head + v3(0.03, -0.01, 0.02 * w);
            shift(&mut p, v3(-0.04, -0.09, 0.0));
            p
        }
        Mood::Angry => {
            // Vung hai nắm tay, đạp chân, chổi nảy tưng tưng
            let beat = mt * 19.0;
            let mut p = base(t);
            for i in 0..2 {
                let s = side(i);
                p.legs[i].foot = p.chest + v3(0.20, 0.02 + 0.12 * (beat * s).sin(), 0.26 * s);
                p.legs[i + 2].foot = p.legs[i + 2].foot + v3(0.10 * (beat * s).sin(), 0.05 * (beat * s).sin().max(0.0), 0.0);
            }
            p.turn_head(0.0, 0.02, 0.07 * beat.sin());
            shift(&mut p, v3(0.0, 0.035 * beat.sin().abs(), 0.0));
            p
        }
        Mood::Petted => {
            // Ôm má, đung đưa chân
            let s = (t * 4.2).sin();
            let mut p = sit(t, 0.0);
            for i in 0..2 {
                let k = side(i);
                p.legs[i].foot = p.head + v3(0.19, -0.13 + 0.01 * k * s, 0.15 * k);
            }
            p.turn_head(0.0, 0.06, 0.20 * s);
            p
        }
        Mood::Tired => {
            // Gục người vịn cán chổi, vai nhấp nhô theo nhịp thở
            let pant = (mt * 13.0).sin();
            let mut p = base(t * 0.4);
            let lean = v3(0.08, -0.050 + 0.016 * pant, 0.0);
            p.chest = p.chest + lean;
            p.mid = p.mid + lean * 0.5;
            p.head = p.head + lean * 1.6 + v3(0.0, -0.01, 0.0);
            p.head_f = v3(1.0, -0.06 + 0.04 * pant, 0.10);
            p.head_u = v3(0.06, 1.0, 0.14);
            p.fix_head();
            for i in 0..2 {
                p.legs[i].foot = v3(0.27, SEAT + 0.04, 0.05 * side(i));
            }
            shift(&mut p, v3(0.0, -0.07, 0.0));
            p
        }
    }
}

pub fn pose(t: f32, x: &Mix, m: &Motion) -> Pose {
    let rest = (1.0 - x.sit - x.spin - x.sleep - x.mood.iter().sum::<f32>()).max(1e-4);
    let mut items = vec![(fly(t, x.run), rest)];
    if x.sit > 0.002 {
        items.push((sit(t, x.wash), x.sit));
    }
    if x.spin > 0.002 {
        items.push((fly(t, 0.55), x.spin));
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
    p.brush = hat((m.drag + 0.5 * x.spin + 0.03 * (t * 1.9).sin()).clamp(-0.4, 1.2));
    for (i, q) in p.tail.iter_mut().enumerate() {
        let k = i as f32 / (TAIL - 1) as f32;
        *q = *q + v3(-0.14 * m.drag * k, 0.05 * m.drag * k, 0.0) * (1.0 - x.run);
    }
    p.fx = Fx {
        wand: [m.wand[0], m.wand[1].max(x.wash)],
        wand_dir: [v3(0.10, 1.0, -0.55), v3(0.10, 1.0, 0.55)],
        trail: smooth(0.10, 0.75, x.run).max(0.8 * x.spin),
        orbit: x.wash,
        clock: t,
    };
    p
}

/// Quay cả người lẫn chổi quanh trục ngang (dương = mũi chổi hất lên), rồi dời đi.
fn pitch(p: &mut Pose, about: V3, a: f32, move_by: V3) {
    let (s, c) = a.sin_cos();
    let dir = |v: V3| v3(v.x * c - v.y * s, v.y * c + v.x * s, v.z);
    let at = |v: V3| dir(v - about) + about + move_by;
    for v in [&mut p.pelvis, &mut p.mid, &mut p.chest, &mut p.head] {
        *v = at(*v);
    }
    for l in p.legs.iter_mut() {
        (l.hip, l.foot) = (at(l.hip), at(l.foot));
    }
    for q in p.tail.iter_mut() {
        *q = at(*q);
    }
    p.head_f = dir(p.head_f);
    p.head_u = dir(p.head_u);
    p.fan_axis = dir(p.fan_axis);
    p.fx.wand_dir = p.fx.wand_dir.map(dir);
}

/// Nghiêng chổi theo tốc độ và nhào lộn một vòng ra sau.
pub fn tilt(p: &mut Pose, m: &Motion) {
    if m.dip.abs() > 1e-3 {
        // Đầu vẫn nhìn thẳng khi chổi chúi
        let (f, u) = (p.head_f, p.head_u);
        pitch(p, p.pelvis, m.dip, v3(0.0, 0.0, 0.0));
        p.head_f = p.head_f.lerp(f, 0.6);
        p.head_u = p.head_u.lerp(u, 0.6);
        p.fix_head();
    }
    if m.rot != 0.0 {
        let (s, c) = m.rot.sin_cos();
        pitch(p, v3(0.0, 0.62, 0.0), m.rot, v3(0.16 * s, 0.17 * (1.0 - c), 0.0));
    }
}

pub fn shoulder(p: &Pose, s: f32) -> V3 {
    p.chest + v3(0.02, 0.005, 0.085 * s)
}

/// Tay chìa về phía điểm `goal`, đũa chỉ thẳng vào đó.
fn cast(p: &mut Pose, k: usize, goal: V3, amount: f32) {
    let (i, s) = if k == 0 { (1, -1.0) } else { (0, 1.0) };
    let sh = shoulder(p, s);
    let d = (goal - sh).norm();
    let hand = sh + d * ARM.min((goal - sh).len() - 0.10).max(0.12);
    p.legs[i].hip = sh;
    p.legs[i].foot = p.legs[i].foot.lerp(hand, amount);
    let point = (goal - p.legs[i].foot).norm();
    p.fx.wand_dir[k] = p.fx.wand_dir[k].norm().lerp(point, amount);
}

/// Vung đũa, chỉ số 0 = tay trái, 1 = tay phải: `down` gõ đũa về phía chấm, `up` giơ đũa lên cao.
pub fn wave(p: &mut Pose, down: [f32; 2], up: [f32; 2], goal: [V3; 2]) {
    let d = down[0].max(down[1]);
    let u = up[0].max(up[1]) * (1.0 - d);
    let tilt = down[1] - down[0];
    let lean = v3(0.09 * d - 0.03 * u, -0.05 * d + 0.03 * u, 0.02 * tilt);
    p.chest = p.chest + lean;
    p.mid = p.mid + lean * 0.5;
    p.head = p.head + lean * 1.3;
    for k in 0..2 {
        let (i, s) = if k == 0 { (1, -1.0) } else { (0, 1.0) };
        p.legs[i].hip = shoulder(p, s);
        p.legs[i].foot = p.legs[i].foot.lerp(p.chest + mirror(v3(0.02, 0.20, 0.44), s), up[k]);
        cast(p, k, goal[k], down[k]);
    }
    p.turn_head(0.10 * tilt, 0.12 * u - 0.16 * d, 0.08 * tilt);
}

/// Nút giữa: hụp xuống, vọt lên giơ cả hai tay, rồi giáng phép xuống chấm.
pub fn storm(p: &mut Pose, crouch: f32, air: f32, land: f32, goal: [V3; 2], height: f32) {
    let rise = v3(-0.02 * crouch, -0.13 * crouch + 0.10 * air + 0.03 * land + height * 1.1, 0.0);
    let lean = v3(-0.02 * air + 0.09 * land, -0.05 * crouch + 0.03 * air - 0.04 * land, 0.0);
    p.chest = p.chest + lean;
    p.mid = p.mid + lean * 0.5;
    p.head = p.head + lean * 1.3;
    for i in 0..2 {
        let (k, s) = (1 - i, side(i));
        p.legs[i].hip = shoulder(p, s);
        let high = p.chest + mirror(v3(0.03, 0.25, 0.36), s);
        p.legs[i].foot = p.legs[i].foot.lerp(high, air);
        p.legs[i + 2].foot = p.legs[i + 2].foot + v3(-0.12, 0.05, 0.0) * air + v3(0.05, 0.04, 0.03 * s) * land;
        cast(p, k, goal[k] - rise, land);
    }
    p.turn_head(0.0, 0.10 * air - 0.18 * land, 0.0);
    pitch(p, p.pelvis, 0.30 * air - 0.16 * land - 0.10 * crouch, rise);
}

pub(crate) fn radii() -> V3 {
    HEAD_R
}

pub(crate) fn build(r: &mut Renderer, pose: &Pose, cam: &Cam, head: &Head) {
    let c = |p: V3| cam.dir(p);
    r.blob(head, 0.0001);
    let mut n = r.paint(0, SKIN);
    let on = |q: V3| head.c + head.f * q.x + head.u * q.y + head.s * q.z;

    // Tóc: một khối ôm sau đầu và hai búi thấp
    r.blob(&Head { r: v3(0.245, 0.240, 0.276), c: on(v3(-0.046, 0.002, 0.0)), ..*head }, 0.004);
    for s in [-1.0f32, 1.0] {
        let bun = v3(-0.060, -0.125, 0.272 * s);
        r.cap(on(bun), on(bun + v3(-0.012, -0.050, 0.012 * s)), 0.082, 0.070, 0.012);
    }
    n = r.paint(n, HAIR);

    // Mũ: vành, sống mũ gập, đai và quả chuông nhỏ ở chóp
    // Giật mình thì cả cái mũ bật lên khỏi đầu
    let pop = pose.squash.clamp(0.0, 1.2) * 0.17;
    let on = |q: V3| on(q + v3(-0.02 * pop, pop, 0.0));
    let brim = Head { r: v3(0.320, 0.026, 0.320), c: on(v3(-0.060, 0.135, 0.0)), ..*head };
    r.blob(&Head { u: (head.u - head.f * 0.27).norm(), f: (head.f + head.u * 0.27).norm(), ..brim }, 0.004);
    let prof = [0.200, 0.158, 0.114, 0.080, 0.050, 0.027];
    for i in 1..TAIL {
        r.cap(on(pose.brush[i - 1]), on(pose.brush[i]), prof[i - 1], prof[i], 0.02);
    }
    n = r.paint(n, CLOTH);
    let band = pose.brush[0].lerp(pose.brush[1], 0.42);
    r.blob(&Head { r: v3(0.196, 0.030, 0.196), c: on(band), u: (head.u - head.f * 0.27).norm(), f: (head.f + head.u * 0.27).norm(), ..*head }, 0.002);
    let tip = pose.brush[TAIL - 1] + v3(-0.012, -0.045, 0.0);
    r.cap(on(tip), on(tip), 0.044, 0.044, 0.004);
    n = r.paint(n, GOLD);
    if pose.fan < 0.5 {
        return; // chỉ vẽ cái đầu, cho biểu tượng
    }

    // Váy áo xoè phủ lên chổi, tay áo loe
    r.cap(c(pose.chest), c(pose.pelvis), pose.r_chest, pose.r_pelvis, 0.02);
    for l in &pose.legs[..2] {
        r.cap(c(l.hip), c(l.hip.lerp(l.foot, 0.86)), 0.046, 0.062, 0.03);
    }
    n = r.paint(n, CLOTH);
    for l in &pose.legs[..2] {
        r.cap(c(l.hip.lerp(l.foot, 0.92)), c(l.foot), 0.040, 0.044, 0.004);
    }
    n = r.paint(n, HAND);
    for l in &pose.legs[2..] {
        let knee = l.hip.lerp(l.foot, 0.5) + v3(0.05, 0.02, 0.0);
        r.cap(c(l.hip), c(knee), 0.046, 0.040, 0.01);
        r.cap(c(knee), c(l.foot), 0.040, 0.044, 0.01);
        r.cap(c(l.foot), c(l.foot + v3(0.070, 0.006, 0.0)), 0.050, 0.036, 0.02);
    }
    n = r.paint(n, BOOT);

    // Khăn: vòng cổ và đuôi khăn bay
    let up = (pose.head - pose.chest).norm();
    let neck = pose.chest.lerp(pose.head, 0.17);
    let f = v3(1.0, 0.0, 0.0);
    r.blob(&Head { r: v3(0.124, 0.050, 0.130), c: c(neck), f: c((f - up * up.dot(f)).norm()), u: c(up), s: c(v3(0.0, 0.0, 1.0)), round: 0.0 }, 0.006);
    let w = [0.036, 0.040, 0.046, 0.050, 0.052, 0.036];
    for i in 1..TAIL {
        r.cap(c(pose.tail[i - 1]), c(pose.tail[i]), w[i - 1], w[i], 0.02);
    }
    n = r.paint(n, GOLD);

    // Chổi: cán hơi cong lên, đai buộc và chùm rơm
    let ax = pose.fan_axis.norm();
    let seat = pose.pelvis - v3(ax.x * 0.0 - ax.y * 0.03, 0.03 * ax.x, 0.0);
    let up = v3(-ax.y, ax.x, 0.0);
    let b = |x: f32, y: f32| c(seat + ax * x + up * y);
    r.cap(b(-0.36, 0.0), b(0.36, 0.0), 0.027, 0.026, 0.004);
    r.cap(b(0.36, 0.0), b(0.60, 0.040), 0.026, 0.024, 0.01);
    n = r.paint(n, WOOD);
    r.cap(b(-0.36, 0.0), b(-0.50, 0.0), 0.052, 0.104, 0.006);
    r.cap(b(-0.50, 0.0), b(-0.76, -0.012), 0.104, 0.066, 0.02);
    n = r.paint(n, STRAW);
    r.cap(b(-0.365, 0.0), b(-0.395, 0.0), 0.060, 0.066, 0.002);
    n = r.paint(n, BIND);

    // Đũa phép
    for k in 0..2 {
        let g = pose.fx.wand[k];
        if g > 0.03 {
            let hand = pose.legs[1 - k].foot;
            let end = hand + pose.fx.wand_dir[k].norm() * (WAND * g);
            r.cap(c(hand), c(end), 0.017 * g, 0.012 * g, 0.002);
            n = r.paint(n, WOOD);
            r.cap(c(end), c(end), 0.036 * g, 0.036 * g, 0.004);
            n = r.paint(n, GLOW);
        }
    }
}

type Rgb = (f32, f32, f32);
fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    (lerp(a.0, b.0, t), lerp(a.1, b.1, t), lerp(a.2, b.2, t))
}

const INK: Rgb = (0.17, 0.10, 0.22);

/// Bề mặt có hai chất liệu gần nhau nhất `a`, `b` và tỉ lệ pha để ranh giới mịn.
#[allow(clippy::too_many_arguments)]
pub(crate) fn shade(sc: &Scene, head: &Head, p: V3, n: V3, ao: f32, inv: f32, a: u8, b: u8, w: f32) -> Rgb {
    let c = stuff(sc, head, p, n, ao, inv, a);
    if a == b || w <= 0.003 {
        c
    } else {
        mix(c, stuff(sc, head, p, n, ao, inv, b), w)
    }
}

fn stuff(sc: &Scene, head: &Head, p: V3, n: V3, ao: f32, inv: f32, mat: u8) -> Rgb {
    let l = v3(-0.42, 0.78, 0.46);
    let k = (0.5 + 0.5 * n.dot(l)) * (0.50 + 0.50 * ao);
    let t = smooth(0.14, 0.86, k);
    let rim = (1.0 - n.z.max(0.0)).powi(3);
    let spec = n.dot(v3(-0.246, 0.457, 0.855)).max(0.0);
    let two = |lo: Rgb, hi: Rgb| mix(lo, hi, t);
    let hair = || mix(two((0.27, 0.13, 0.11), (0.68, 0.38, 0.23)), (1.0, 0.76, 0.52), spec.powi(18) * 0.50);
    match mat {
        SKIN => face(sc, head, p, n, inv, two((0.90, 0.58, 0.50), (1.0, 0.89, 0.79)), hair()),
        HAIR => hair(),
        CLOTH => {
            let c = two((0.035, 0.20, 0.26), (0.15, 0.56, 0.58));
            mix(c, (0.55, 0.88, 0.84), rim * 0.40 + spec.powi(20) * 0.14)
        }
        GOLD => mix(two((0.72, 0.38, 0.10), (1.0, 0.81, 0.28)), (1.0, 0.97, 0.80), spec.powi(24) * 0.5),
        BOOT => mix(two((0.24, 0.10, 0.14), (0.56, 0.29, 0.28)), (0.95, 0.75, 0.65), spec.powi(24) * 0.35),
        WOOD => two((0.36, 0.20, 0.12), (0.76, 0.51, 0.29)),
        STRAW => {
            // Sợi rơm: vân nhỏ theo hướng ngang màn hình, đủ thấy ở cỡ lớn
            let strand = ((p.y * 95.0 + p.z * 60.0).sin() * 0.5 + 0.5) * smooth(40.0, 90.0, sc.unit);
            mix(two((0.66, 0.42, 0.16), (1.0, 0.86, 0.48)), (0.62, 0.40, 0.15), strand * 0.35)
        }
        BIND => two((0.55, 0.13, 0.20), (0.95, 0.42, 0.40)),
        HAND => two((0.90, 0.58, 0.50), (1.0, 0.89, 0.79)),
        _ => (1.0, 0.95, 0.62),
    }
}

/// Mặt: tóc mái, mắt tròn, má hồng, miệng nhỏ.
fn face(sc: &Scene, head: &Head, p: V3, n: V3, inv: f32, skin: Rgb, hair: Rgb) -> Rgb {
    let q = p - head.c;
    let d = v3(q.dot(head.f) / head.r.x, q.dot(head.u) / head.r.y, q.dot(head.s) / head.r.z).norm();
    if d.x < 0.05 {
        return skin;
    }
    let mut c = skin;
    let aa = inv * 0.9;
    let ink = |x: f32| clamp01(0.5 - x / aa);
    let front = smooth(0.02, 0.28, n.z);
    let side = if d.z >= 0.0 { 1.0 } else { -1.0 };
    let r = head.r.y;
    let flat = |az: f32, el: f32| {
        let ((sa, ca), (se, ce)) = (az.sin_cos(), el.sin_cos());
        let dv = d - v3(ca * ce, se, sa * ce * side);
        (dv.dot(v3(-sa, 0.0, ca * side)) * r, dv.dot(v3(-ca * se, ce, -sa * se * side)) * r)
    };
    c = mix(c, (0.98, 0.40, 0.34), 0.30 * sc.face.cross);
    // Má
    let (x, y) = flat(0.72, -0.26);
    c = mix(c, (1.0, 0.50, 0.47), smooth(0.048, 0.018, (x * x + y * y * 1.8).sqrt()) * 0.70 * front);
    // Mắt
    let (x, y) = flat(0.43, -0.04);
    let open = sc.face.open;
    let (w, h) = (0.047, 0.070);
    if sc.face.swirl > 0.5 {
        let l = (x * x + y * y).sqrt();
        let eye = mix((1.0, 1.0, 1.0), INK, swirl(x * side, y, 0.064, sc.face.turn * side, aa));
        c = mix(c, INK, ink(l - 0.070) * front);
        c = mix(c, eye, ink(l - 0.060) * front);
    } else if open > 0.14 {
        let hh = h * lerp(0.25, 1.0, open);
        let e = ((x / w).powi(2) + (y / hh).powi(2)).sqrt();
        let iris = mix(INK, (0.16, 0.50, 0.52), smooth(0.02, -0.045, y) * 0.9);
        c = mix(c, mix(INK, iris, ink((e - 0.80) * w)), ink((e - 1.0) * w.min(hh)) * front);
        let (lx, ly) = (sc.face.look.0 * 0.008 * side, sc.face.look.1 * 0.008);
        let glint = |gx: f32, gy: f32, r: f32| ink(((x * side - lx * side - gx * light(head)).powi(2) + (y - ly - gy).powi(2)).sqrt() - r);
        c = mix(c, (1.0, 1.0, 1.0), glint(0.011, 0.022, 0.0165) * smooth(0.45, 0.8, open) * front);
        if sc.face.cross > 0.05 {
            let brow = (y - 0.044 - x * 0.60).abs() - 0.013 * sc.face.cross;
            c = mix(c, INK, ink(brow.max(x.abs() - 0.054)) * front);
        }
    } else {
        let bow: f32 = if sc.face.joy.max(sc.face.happy) > 0.4 { 11.0 } else { -11.0 };
        let arc = (y - 0.008 * bow.signum() + x * x * bow).abs() - 0.010;
        c = mix(c, INK, ink(arc.max(x.abs() - 0.042)) * front);
    }
    // Miệng
    let (x, y) = flat(0.0, -0.36);
    let joy = sc.face.joy;
    let curl = lerp(1.0, -1.0, sc.face.cross);
    c = mix(c, (0.55, 0.20, 0.24), ink(((y + 0.010 * curl - x * x * 9.0 * curl).abs() - 0.0085).max(x.abs() - 0.030)) * front);
    if joy > 0.05 {
        let deep = 0.046 * joy;
        let (mx, my) = (x / 0.036, y / deep);
        let hole = ((mx * mx + my * my).sqrt() - 1.0) * deep.min(0.036);
        c = mix(c, (0.62, 0.16, 0.22), ink(hole.max(y - 0.002)) * front);
    }
    if sc.face.pant > 0.05 {
        let l = (x * x + ((y + 0.030) * 0.8).powi(2)).sqrt();
        c = mix(c, (0.55, 0.14, 0.20), ink(l - 0.034 * sc.face.pant) * front);
        c = mix(c, (0.97, 0.52, 0.52), ink((x * x + ((y + 0.046) * 0.8).powi(2)).sqrt() - 0.025 * sc.face.pant) * front);
    }
    // Tóc mái rẽ lệch
    let az = d.z.atan2(d.x);
    let el = d.y.asin();
    let fringe = 0.40 + 0.16 * (az - 0.35).abs() - 0.34 * smooth(0.62, 1.15, az.abs()) + 0.035 * (az * 9.0).sin();
    mix(c, hair, ink((fringe - el) * r))
}

/// Ngôi sao năm cánh bo tròn.
#[allow(clippy::too_many_arguments)]
pub(crate) fn star(buf: &mut [u32], size: usize, x: f32, y: f32, r: f32, ang: f32, col: Rgb, a: f32) {
    let sz = size as i32;
    let edge = (r * 0.20).clamp(0.7, 2.2);
    let b = r + edge + 1.0;
    let room = x.min(y).min(size as f32 - x).min(size as f32 - y) - b;
    let a = a * clamp01(room / (r + 1.0));
    if a <= 0.01 || r < 0.4 {
        return;
    }
    let step = TAU / 5.0;
    for py in ((y - b) as i32).max(0)..((y + b) as i32 + 1).min(sz) {
        for px in ((x - b) as i32).max(0)..((x + b) as i32 + 1).min(sz) {
            let (dx, dy) = (px as f32 + 0.5 - x, py as f32 + 0.5 - y);
            let l = (dx * dx + dy * dy).sqrt();
            // Gập về một nửa cánh, rồi đo tới cạnh nối chóp với khe
            let t = (dy.atan2(dx) - ang).rem_euclid(step);
            let t = t.min(step - t);
            let (qx, qy) = (l * t.cos(), l * t.sin());
            let ((is, ic), inner) = ((step / 2.0).sin_cos(), 0.50 * r);
            let (ex, ey) = (inner * ic - r, inner * is);
            let len = (ex * ex + ey * ey).sqrt();
            let d = ((qx - r) * ey - qy * ex) / len;
            let o = &mut buf[(py * sz + px) as usize];
            *o = over(*o, (0.30, 0.17, 0.30), clamp01(0.5 + edge - d) * a * 0.85);
            *o = over(*o, col, clamp01(0.5 - d) * a);
        }
    }
}

pub(crate) const STARS: [Rgb; 3] = [(1.0, 0.86, 0.33), (0.56, 0.95, 0.84), (1.0, 0.70, 0.80)];

/// Số giả ngẫu nhiên cố định cho từng ngôi sao.
fn hash(i: usize, m: f32) -> f32 {
    ((i as f32 * 12.9898 + m).sin() * 43758.547).rem_euclid(1.0)
}

/// Sao rơi lại sau chổi (vẽ sau lưng) và sao bay quanh người (`front` = nửa vòng phía trước).
pub(crate) fn stars(buf: &mut [u32], size: usize, sc: &Scene, ox: f32, oy: f32, front: bool) {
    let (fx, u) = (&sc.pose.fx, sc.unit);
    let cam = Cam::new(sc.yaw);
    let put = |p: V3| {
        let q = cam.dir(p);
        (ox + q.x * u, oy - q.y * u, q.z)
    };
    if !front && fx.trail > 0.03 {
        let n = 8;
        for i in 0..n {
            let clock = fx.clock * 1.7 + i as f32 / n as f32;
            let (age, turn) = (clock.fract(), clock.floor());
            let jit = |m: f32| hash(i, m + turn * 1.7) - 0.5;
            let ax = sc.pose.fan_axis.norm();
            let from = sc.pose.pelvis - ax * (0.72 + 0.62 * age);
            let (x, y, _) = put(from + v3(0.0, -0.03 + 0.22 * jit(1.0) - 0.10 * age, 0.24 * jit(2.0)));
            let r = (0.070 + 0.035 * jit(3.0)) * u * (1.0 - 0.65 * age);
            star(buf, size, x, y, r, clock * 3.0, STARS[(i + turn as usize) % 3], fx.trail * smooth(1.0, 0.55, age) * smooth(0.0, 0.12, age));
        }
    }
    if fx.orbit > 0.03 {
        for i in 0..5 {
            let a = fx.clock * 4.2 + i as f32 / 5.0 * TAU;
            let at = sc.pose.chest + v3(a.cos() * 0.50, 0.02 + 0.05 * (a * 2.0).sin(), a.sin() * 0.50);
            let (x, y, z) = put(at);
            if (z > 0.0) == front {
                star(buf, size, x, y, (0.062 + 0.012 * (a * 1.5).sin()) * u * fx.orbit, a, STARS[i % 3], fx.orbit);
            }
        }
    }
}

/// Chùm sao toả ra từ chấm khi gõ đũa.
pub(crate) fn burst(buf: &mut [u32], size: usize, unit: f32, cx: f32, cy: f32, k: Ticks) {
    let n = if k.big { 12 } else { 6 };
    let grow = 1.0 - (1.0 - k.t).powi(3);
    for i in 0..n {
        let a = (i as f32 + 0.35 * hash(i, 1.0)) / n as f32 * TAU + if k.big { 0.0 } else { 0.5 };
        let far = (0.17 + if k.big { 0.50 } else { 0.27 } * grow * (0.7 + 0.5 * hash(i, 2.0))) * unit;
        let x = cx + a.cos() * far;
        let y = cy + a.sin() * far * lerp(1.0, PITCH.sin() + 0.25, 0.5) - 0.10 * grow * unit;
        let r = (0.062 + 0.030 * hash(i, 3.0)) * unit * if k.big { 1.2 } else { 1.0 } * (1.0 - 0.45 * k.t);
        star(buf, size, x, y, r, a + k.t * 2.5, STARS[i % 3], 1.0 - smooth(0.62, 1.0, k.t));
    }
}
