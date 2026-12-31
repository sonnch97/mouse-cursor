//! Khung xương của mèo trong hệ toạ độ riêng: x = phía trước mặt, y = lên, z = bên phải của mèo.
//! Chiều cao từ chân tới đỉnh tai khoảng 1.25 đơn vị.
use crate::math::*;
use crate::tam_trang::Mood;
use std::f32::consts::{PI, TAU};

pub const TAIL: usize = 6;

#[derive(Clone, Copy)]
pub struct Leg {
    pub hip: V3,
    pub foot: V3,
    /// Bán kính phần đùi.
    pub r: f32,
}

#[derive(Clone, Copy)]
pub struct Pose {
    pub pelvis: V3,
    pub mid: V3,
    pub chest: V3,
    pub r_pelvis: f32,
    pub r_mid: f32,
    pub r_chest: f32,
    pub head: V3,
    /// Hướng mặt và hướng đỉnh đầu.
    pub head_f: V3,
    pub head_u: V3,
    /// 0 = trước phải, 1 = trước trái, 2 = sau phải, 3 = sau trái (+z là bên phải của mèo)
    pub legs: [Leg; 4],
    pub tail: [V3; TAIL],
    /// Đuôi giữa của hồ ly; các đuôi khác xoè ra từ đuôi này.
    pub brush: [V3; TAIL],
    /// Độ xoè của chùm đuôi (radian mỗi bên) và trục xoè.
    pub fan: f32,
    pub fan_axis: V3,
    /// 0 = dựng tai bình thường, 1 = cụp tai ra sau.
    pub ears_back: f32,
    /// Quả cam: ép xuống (dương) hay kéo dài (âm). Mèo, hồ ly: đuôi xù lên. Phù thủy: mũ bật khỏi đầu.
    pub squash: f32,
    /// Phù thủy: đũa và sao phép.
    pub fx: Fx,
    /// Tâm trạng đang có, để vẽ thêm sao, tim, mồ hôi...; không trộn, đặt sau khi ghép dáng.
    pub aura: Option<Aura>,
}

#[derive(Clone, Copy)]
pub struct Aura {
    pub mood: Mood,
    /// Độ rõ, 0..1.
    pub amount: f32,
    /// Đã được bao lâu, giây.
    pub t: f32,
}

/// Hiệu ứng đi kèm dáng; không trộn mà lấy của dáng đầu tiên.
#[derive(Clone, Copy, Default)]
pub struct Fx {
    /// Cây đũa ở tay trái, tay phải (0 = cất đi) và hướng chỉ.
    pub wand: [f32; 2],
    pub wand_dir: [V3; 2],
    /// Sao rơi lại sau chổi, sao bay quanh người.
    pub trail: f32,
    pub orbit: f32,
    pub clock: f32,
}

impl Pose {
    fn scale(&self, w: f32) -> Pose {
        let mut p = *self;
        for v in [&mut p.pelvis, &mut p.mid, &mut p.chest, &mut p.head, &mut p.head_f, &mut p.head_u, &mut p.fan_axis] {
            *v = *v * w;
        }
        for r in [&mut p.r_pelvis, &mut p.r_mid, &mut p.r_chest, &mut p.ears_back, &mut p.fan, &mut p.squash] {
            *r *= w;
        }
        for l in p.legs.iter_mut() {
            l.hip = l.hip * w;
            l.foot = l.foot * w;
            l.r *= w;
        }
        for t in p.tail.iter_mut().chain(p.brush.iter_mut()) {
            *t = *t * w;
        }
        p
    }
    fn add(&mut self, o: &Pose) {
        self.pelvis = self.pelvis + o.pelvis;
        self.mid = self.mid + o.mid;
        self.chest = self.chest + o.chest;
        self.r_pelvis += o.r_pelvis;
        self.r_mid += o.r_mid;
        self.r_chest += o.r_chest;
        self.head = self.head + o.head;
        self.head_f = self.head_f + o.head_f;
        self.head_u = self.head_u + o.head_u;
        self.ears_back += o.ears_back;
        for i in 0..4 {
            self.legs[i].hip = self.legs[i].hip + o.legs[i].hip;
            self.legs[i].foot = self.legs[i].foot + o.legs[i].foot;
            self.legs[i].r += o.legs[i].r;
        }
        for i in 0..TAIL {
            self.tail[i] = self.tail[i] + o.tail[i];
            self.brush[i] = self.brush[i] + o.brush[i];
        }
        self.fan += o.fan;
        self.squash += o.squash;
        self.fan_axis = self.fan_axis + o.fan_axis;
    }
    /// Trộn nhiều dáng theo trọng số.
    pub fn blend(items: &[(Pose, f32)]) -> Pose {
        let total: f32 = items.iter().map(|x| x.1).sum::<f32>().max(1e-5);
        let mut it = items.iter();
        let first = it.next().unwrap();
        let mut out = first.0.scale(first.1 / total);
        for (p, w) in it {
            if *w > 1e-4 {
                out.add(&p.scale(*w / total));
            }
        }
        out.fix_head();
        out
    }
    pub fn fix_head(&mut self) {
        self.head_f = self.head_f.norm();
        let u = self.head_u - self.head_f * self.head_u.dot(self.head_f);
        self.head_u = if u.len() < 1e-3 { v3(0.0, 1.0, 0.0) } else { u.norm() };
    }
    /// Quay đầu thêm: `yaw` sang bên, `pitch` ngẩng lên (radian).
    pub fn turn_head(&mut self, yaw: f32, pitch: f32, roll: f32) {
        let f = self.head_f;
        let u = self.head_u;
        let s = f.cross(u);
        let (sy, cy) = yaw.sin_cos();
        let f1 = f * cy + s * sy;
        let s1 = s * cy - f * sy;
        let (sp, cp) = pitch.sin_cos();
        let f2 = f1 * cp + u * sp;
        let u2 = u * cp - f1 * sp;
        let (sr, cr) = roll.sin_cos();
        self.head_f = f2;
        self.head_u = u2 * cr + s1 * sr;
    }
}

const BASE_R: (f32, f32, f32) = (0.205, 0.19, 0.20);

fn standing_tail(root: V3, t: f32, up: f32) -> [V3; TAIL] {
    let sway = (t * 1.7).sin();
    let mut out = [root; TAIL];
    for i in 1..TAIL {
        let k = i as f32 / (TAIL - 1) as f32;
        let bend = (t * 1.7 - k * 1.6).sin() * 0.10 * k;
        let hook = smooth(0.55, 1.0, k) * 0.10;
        out[i] = root
            + v3(-0.20 * (k * PI * 0.62).sin() + hook * (0.6 + 0.4 * sway), up * 0.60 * k, bend)
            + v3(-(1.0 - up) * 0.42 * k, 0.0, 0.0);
    }
    out
}

/// Đuôi hồ ly: cong ngược lên sau lưng; `up` 1 = dựng cao, 0 = kéo dài ra sau.
fn fox_brush(root: V3, t: f32, up: f32) -> [V3; TAIL] {
    let mut out = [root; TAIL];
    for (i, p) in out.iter_mut().enumerate() {
        let k = i as f32 / (TAIL - 1) as f32;
        let breeze = (t * 1.5 - k * 1.4).sin() * 0.05 * k;
        let high = v3(-0.30 * (k * PI * 0.72).sin() - 0.02 * k, 0.86 * k - 0.06 * (k * PI).sin(), breeze);
        let low = v3(-0.74 * k, 0.20 * (k * PI * 0.8).sin() + 0.05 * k, breeze);
        *p = root + low.lerp(high, up);
    }
    out
}

/// Đứng, đi, chạy. `phase` tính theo vòng bước, `amp` 0..1 là độ bước, `run` 0..1 là mức chạy.
pub fn locomotion(t: f32, phase: f32, amp: f32, run: f32) -> Pose {
    let ph = phase * TAU;
    let breathe = (t * 2.4).sin() * 0.006 * (1.0 - amp);
    let bob = (ph * 2.0).sin() * 0.018 * amp * (1.0 - run) + (ph).sin() * 0.07 * run;
    let flex = (ph).cos() * run; // +1 duỗi dài, -1 co lại
    let stretch = 0.06 * run + flex * 0.07;
    let pelvis = v3(-0.29 - stretch, 0.40 + bob - flex * 0.02, 0.0);
    let chest = v3(0.22 + stretch, 0.42 + bob + breathe + flex * 0.04, 0.0);
    let mid = v3(-0.03, 0.42 + bob + breathe - flex * 0.05, 0.0);
    let head = chest + v3(0.23 + 0.04 * run, 0.36 - 0.06 * run - bob * 0.4, 0.0);

    let mut legs = [Leg { hip: v3(0.0, 0.0, 0.0), foot: v3(0.0, 0.0, 0.0), r: 0.0 }; 4];
    // Đi: chéo chân. Chạy: hai chân trước gần như cùng nhịp, hai chân sau lệch nửa vòng.
    let walk_off = [0.0, 0.5, 0.5, 0.0];
    let run_off = [0.0, 0.10, 0.52, 0.62];
    for i in 0..4 {
        let front = i < 2;
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let off = lerp(walk_off[i], run_off[i], run);
        let a = ph + off * TAU;
        let step = lerp(0.12, 0.27, run) * amp;
        let lift = lerp(0.09, 0.15, run) * amp;
        let base = if front { v3(0.24 + stretch * 0.8, 0.0, 0.115) } else { v3(-0.29 - stretch * 0.8, 0.0, 0.125) };
        let hip = if front {
            chest + v3(0.01, -0.06, 0.09 * side)
        } else {
            pelvis + v3(0.0, -0.04, 0.09 * side)
        };
        let foot = v3(
            base.x + a.sin() * step,
            0.055 + (a.cos()).max(0.0) * lift + run * (bob.max(0.0)),
            base.z * side,
        );
        legs[i] = Leg { hip, foot, r: if front { 0.095 } else { 0.125 } };
    }
    let mut tail = standing_tail(pelvis + v3(-0.15, 0.09, 0.0), t, 1.0 - 0.55 * run);
    for (i, p) in tail.iter_mut().enumerate() {
        p.y += (ph - i as f32 * 0.7).sin() * 0.04 * run * i as f32 / 3.0;
    }
    let mut brush = fox_brush(pelvis + v3(-0.13, 0.05, 0.0), t, 1.0 - 0.80 * run);
    for (i, p) in brush.iter_mut().enumerate() {
        p.y += (ph - i as f32 * 0.6).sin() * 0.05 * run * i as f32 / 3.0;
    }
    Pose {
        pelvis,
        mid,
        chest,
        r_pelvis: BASE_R.0,
        r_mid: BASE_R.1,
        r_chest: BASE_R.2,
        head,
        head_f: v3(1.0, -0.06, 0.0),
        head_u: v3(0.0, 1.0, 0.0),
        legs,
        tail,
        brush,
        fan: lerp(1.15, 0.50, run),
        fan_axis: v3(1.0, 0.0, 0.0),
        ears_back: run * 0.7,
        squash: 0.0,
        fx: Fx::default(),
        aura: None,
    }
}

/// Ngồi. `wash` 0..1: đưa chân trước lên rửa mặt.
pub fn sit(t: f32, wash: f32) -> Pose {
    let br = (t * 2.0).sin() * 0.008;
    let pelvis = v3(-0.17, 0.20, 0.0);
    let chest = v3(0.06, 0.45 + br, 0.0);
    let mid = v3(-0.09, 0.32 + br * 0.5, 0.0);
    let lick = (t * 9.0).sin();
    let head = chest + v3(0.11 + 0.02 * wash, 0.35 - 0.05 * wash + lick * 0.012 * wash, 0.0);
    let mut legs = [Leg { hip: v3(0.0, 0.0, 0.0), foot: v3(0.0, 0.0, 0.0), r: 0.0 }; 4];
    for i in 0..2 {
        let side = if i == 0 { 1.0 } else { -1.0 };
        legs[i] = Leg {
            hip: chest + v3(0.03, -0.07, 0.085 * side),
            foot: v3(0.20, 0.055, 0.085 * side),
            r: 0.095,
        };
        legs[i + 2] = Leg {
            hip: v3(-0.10, 0.17, 0.17 * side),
            foot: v3(0.13, 0.055, 0.21 * side),
            r: 0.145,
        };
    }
    let paw = head + v3(0.27, -0.10 + lick * 0.05, 0.10);
    legs[0].foot = legs[0].foot.lerp(paw, wash);
    // Đuôi vòng sát đất, chỉ chóp đuôi ve vẩy.
    let flick = (t * 2.6).sin() * 0.05 + (t * 0.9).sin() * 0.04;
    let root = v3(-0.32, 0.12, 0.0);
    let tail = [
        root,
        v3(-0.46, 0.06, 0.05),
        v3(-0.52, 0.045, 0.16),
        v3(-0.48, 0.045, 0.28),
        v3(-0.38, 0.05 + flick.max(0.0) * 0.5, 0.37),
        v3(-0.25, 0.06 + flick.max(0.0) * 1.3, 0.42 + flick * 0.5),
    ];
    let mut p = Pose {
        pelvis,
        mid,
        chest,
        r_pelvis: 0.225,
        r_mid: 0.20,
        r_chest: 0.185,
        head,
        head_f: v3(1.0, -0.08, 0.0),
        head_u: v3(0.0, 1.0, 0.0),
        legs,
        tail,
        brush: fox_brush(v3(-0.30, 0.12, 0.0), t, 0.92),
        fan: 1.25,
        fan_axis: v3(1.0, 0.0, 0.0),
        ears_back: 0.0,
        squash: 0.0,
        fx: Fx::default(),
        aura: None,
    };
    p.turn_head(0.30 * wash, -0.30 * wash, 0.12 * wash);
    p
}

/// Cuộn thành quả bóng; `ang` là góc đã lăn về phía trước.
pub fn ball(ang: f32) -> Pose {
    let c = v3(0.0, 0.31, 0.0);
    // Điểm trên vòng tròn trong mặt phẳng dọc thân, 0 = phía trước, ngược chiều lăn.
    let at = |deg: f32, r: f32, z: f32| {
        let a = deg.to_radians() - ang;
        c + v3(a.cos() * r, a.sin() * r, z)
    };
    let dir = |deg: f32| {
        let a = deg.to_radians() - ang;
        v3(a.cos(), a.sin(), 0.0)
    };
    let mut legs = [Leg { hip: c, foot: c, r: 0.08 }; 4];
    for (i, leg) in legs.iter_mut().enumerate() {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        *leg = if i < 2 {
            Leg { hip: at(10.0, 0.12, 0.10 * side), foot: at(-62.0, 0.24, 0.09 * side), r: 0.09 }
        } else {
            Leg { hip: at(205.0, 0.14, 0.12 * side), foot: at(262.0, 0.25, 0.11 * side), r: 0.13 }
        };
    }
    let mut tail = [c; TAIL];
    for (i, p) in tail.iter_mut().enumerate() {
        let k = i as f32;
        *p = at(208.0 + k * 17.0, 0.315, 0.02 + k * 0.012);
    }
    let mut p = Pose {
        pelvis: at(195.0, 0.13, 0.0),
        mid: at(115.0, 0.12, 0.0),
        chest: at(50.0, 0.12, 0.0),
        r_pelvis: 0.215,
        r_mid: 0.215,
        r_chest: 0.20,
        head: at(-8.0, 0.17, 0.0),
        head_f: dir(-68.0),
        head_u: dir(22.0),
        legs,
        brush: tail,
        tail,
        fan: 0.42,
        fan_axis: dir(208.0),
        ears_back: 0.35,
        squash: 0.0,
        fx: Fx::default(),
        aura: None,
    };
    p.snap_to_ground();
    p
}

/// Nằm khoanh tròn ngủ.
pub fn sleep(t: f32) -> Pose {
    let br = (t * 1.5).sin() * 0.014;
    let mut legs = [Leg { hip: v3(0.0, 0.0, 0.0), foot: v3(0.0, 0.0, 0.0), r: 0.08 }; 4];
    legs[0] = Leg { hip: v3(0.20, 0.13, 0.02), foot: v3(0.10, 0.06, 0.27), r: 0.08 };
    legs[1] = Leg { hip: v3(0.22, 0.12, -0.05), foot: v3(0.24, 0.06, 0.22), r: 0.08 };
    legs[2] = Leg { hip: v3(-0.22, 0.15, 0.05), foot: v3(-0.05, 0.06, 0.24), r: 0.13 };
    legs[3] = Leg { hip: v3(-0.22, 0.12, 0.0), foot: v3(-0.10, 0.06, 0.18), r: 0.10 };
    let tail = [
        v3(-0.36, 0.10, 0.04),
        v3(-0.41, 0.07, 0.16),
        v3(-0.35, 0.06, 0.28),
        v3(-0.22, 0.055, 0.35),
        v3(-0.07, 0.055, 0.38),
        v3(0.07, 0.055, 0.37),
    ];
    let mut p = Pose {
        pelvis: v3(-0.20, 0.17 + br * 0.5, -0.02),
        mid: v3(-0.02, 0.19 + br, -0.12),
        chest: v3(0.17, 0.17 + br, -0.06),
        r_pelvis: 0.20,
        r_mid: 0.20 + br,
        r_chest: 0.185,
        head: v3(0.25, 0.22 + br * 0.4, 0.15),
        head_f: v3(0.25, -0.22, 1.0),
        head_u: v3(-0.10, 1.0, 0.15),
        legs,
        brush: tail,
        tail,
        fan: 0.34,
        fan_axis: v3(0.0, 1.0, 0.0),
        ears_back: 0.25,
        squash: 0.0,
        fx: Fx::default(),
        aura: None,
    };
    p.fix_head();
    p
}

/// Dáng của mèo và hồ ly theo tâm trạng. `t` là giờ chung, `mt` là từ lúc bắt đầu tâm trạng đó.
pub fn mood(m: Mood, t: f32, mt: f32) -> Pose {
    let set = |p: &mut Pose, pelvis: V3, mid: V3, chest: V3, head: V3| {
        (p.pelvis, p.mid, p.chest) = (pelvis, mid, chest);
        p.head = chest + head;
        for i in 0..4 {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            p.legs[i].hip = if i < 2 { chest + v3(0.02, -0.06, 0.09 * side) } else { pelvis + v3(0.0, -0.04, 0.10 * side) };
        }
    };
    let side = |i: usize| if i % 2 == 0 { 1.0f32 } else { -1.0 };
    let mut p = locomotion(t, 0.0, 0.0, 0.0);
    match m {
        Mood::Dizzy => {
            // Ngồi xoạc chân, người và đầu đảo vòng tròn, đuôi rũ
            p = sit(t, 0.0);
            let (s, c) = (mt * 5.6).sin_cos();
            let (chest, sway) = (p.chest + v3(0.05 * c - 0.02, -0.03, 0.07 * s), v3(0.10 * c, -0.03, 0.12 * s));
            let (pelvis, mid, rel) = (p.pelvis, p.mid + v3(0.02 * c, -0.01, 0.03 * s), p.head - p.chest);
            set(&mut p, pelvis, mid, chest, rel + sway);
            p.head_f = v3(1.0, -0.10 + 0.16 * c, 0.10 * s);
            p.head_u = v3(0.30 * c, 1.0, 0.42 * s);
            for i in 0..2 {
                p.legs[i].foot = v3(0.25, 0.055, 0.19 * side(i));
                p.legs[i + 2].foot = v3(0.12, 0.055, 0.29 * side(i));
            }
            p.brush = fox_brush(v3(-0.30, 0.12, 0.0), t * 0.5, 0.35);
            (p.fan, p.ears_back) = (0.85, 0.45);
        }
        Mood::Startled => {
            // Cong lưng, kiễng chân, đuôi dựng xù
            set(&mut p, v3(-0.23, 0.50, 0.0), v3(-0.02, 0.60, 0.0), v3(0.19, 0.48, 0.0), v3(0.17, 0.25, 0.0));
            for i in 0..4 {
                p.legs[i].foot = v3(if i < 2 { 0.27 } else { -0.31 }, 0.055, if i < 2 { 0.13 } else { 0.14 } * side(i));
            }
            let shiver = (t * 55.0).sin() * 0.012;
            let root = p.pelvis + v3(-0.14, 0.09, 0.0);
            p.tail = std::array::from_fn(|i| {
                let k = i as f32 / (TAIL - 1) as f32;
                root + v3(-0.10 * k, 0.62 * k, shiver * 2.0 * k)
            });
            p.brush = fox_brush(p.pelvis + v3(-0.13, 0.05, 0.0), t, 1.12);
            (p.fan, p.ears_back, p.squash) = (1.55, 0.95, 1.0);
        }
        Mood::Dragged => {
            // Hai chân trước bám lấy chấm, bụng lướt trên đất, chân sau quẫy
            let w = (t * 17.0).sin() * 0.03;
            set(&mut p, v3(-0.34, 0.18, w), v3(-0.08, 0.19, 0.0), v3(0.19, 0.20, -w), v3(0.18, 0.20, 0.0));
            for i in 0..2 {
                let kick = (t * 17.0 + 1.5 * side(i)).sin();
                p.legs[i].foot = v3(0.60, 0.13, 0.075 * side(i));
                p.legs[i + 2].foot = v3(-0.66, 0.08 + 0.04 * kick, (0.15 + 0.04 * kick) * side(i));
            }
            let root = p.pelvis + v3(-0.16, 0.06, 0.0);
            p.tail = std::array::from_fn(|i| {
                let k = i as f32 / (TAIL - 1) as f32;
                root + v3(-0.52 * k, 0.16 * k, 0.09 * (t * 15.0 - k * 4.0).sin() * k)
            });
            p.brush = fox_brush(root, t * 5.0, 0.12);
            (p.fan, p.ears_back) = (0.55, 0.85);
            p.head_f = v3(1.0, 0.05, 0.0);
        }
        Mood::Angry => {
            // Hạ đầu gằm gừ, giậm chân, đuôi quật
            let shake = (t * 47.0).sin() * 0.007;
            set(&mut p, v3(-0.28, 0.43, shake), v3(-0.02, 0.43, 0.0), v3(0.22, 0.37, -shake), v3(0.24, 0.27, 0.0));
            for i in 0..2 {
                let up = (mt * 19.0 + if i == 0 { 0.0 } else { PI }).sin().max(0.0);
                p.legs[i].foot = v3(0.28 + 0.03 * up, 0.055 + 0.15 * up, 0.13 * side(i));
            }
            for (i, q) in p.tail.iter_mut().chain(p.brush.iter_mut()).enumerate() {
                let k = (i % TAIL) as f32 / (TAIL - 1) as f32;
                q.z += 0.30 * (t * 11.0 - k * 1.5).sin() * k * k;
            }
            (p.fan, p.ears_back, p.squash) = (1.35, 1.0, 0.45);
            p.head_f = v3(1.0, -0.14, 0.0);
        }
        Mood::Petted => {
            // Ngồi dụi đầu, hai chân trước nhồi luân phiên, đuôi vẫy cao
            p = sit(t, 0.0);
            let (s, c) = (t * 4.2).sin_cos();
            let (pelvis, mid, chest, rel) = (p.pelvis, p.mid, p.chest + v3(0.0, 0.006 * c, 0.02 * s), p.head - p.chest);
            set(&mut p, pelvis, mid, chest, rel + v3(0.01, 0.015 * (2.0 * t * 4.2).sin(), 0.045 * s));
            for i in 0..2 {
                let up = (t * 7.0 + if i == 0 { 0.0 } else { PI }).sin().max(0.0);
                p.legs[i].foot = v3(0.20 + 0.03 * up, 0.055 + 0.07 * up, 0.10 * side(i));
            }
            p.tail = standing_tail(v3(-0.31, 0.15, 0.0), t * 2.6, 0.95);
            for (i, q) in p.tail.iter_mut().enumerate() {
                let k = i as f32 / (TAIL - 1) as f32;
                q.z += 0.16 * (t * 5.0 - k).sin() * k;
            }
            p.head_f = v3(1.0, 0.10, 0.0);
            p.turn_head(0.10 * s, 0.0, 0.26 * s);
        }
        Mood::Tired => {
            // Nằm bẹp, thở hổn hển
            let pant = (mt * 15.0).sin();
            set(&mut p, v3(-0.24, 0.20, 0.0), v3(-0.02, 0.205 + 0.012 * pant, 0.0), v3(0.19, 0.215 + 0.018 * pant, 0.0), v3(0.18, 0.225 + 0.016 * pant, 0.0));
            for i in 0..2 {
                p.legs[i].foot = v3(0.44, 0.05, 0.12 * side(i));
                p.legs[i + 2] = Leg { hip: v3(-0.22, 0.17, 0.14 * side(i)), foot: v3(-0.04, 0.05, 0.25 * side(i)), r: 0.135 };
            }
            let low = sit(t * 0.4, 0.0);
            p.tail = low.tail.map(|q| q + v3(-0.08, 0.0, 0.0));
            p.brush = fox_brush(v3(-0.36, 0.14, 0.0), t * 0.5, 0.20);
            (p.fan, p.ears_back) = (0.80, 0.50);
            p.head_f = v3(1.0, -0.02 + 0.04 * pant, 0.0);
        }
    }
    p.fix_head();
    p
}

impl Pose {
    /// Hạ hoặc nâng cả người để điểm thấp nhất vừa chạm đất.
    pub fn snap_to_ground(&mut self) {
        let mut low = f32::MAX;
        for (p, r) in [(self.pelvis, self.r_pelvis), (self.mid, self.r_mid), (self.chest, self.r_chest), (self.head, 0.245)] {
            low = low.min(p.y - r);
        }
        self.lift(-low);
    }

    /// Nâng cả người lên `h`.
    pub fn lift(&mut self, h: f32) {
        self.lift_by(v3(0.0, h, 0.0), true);
    }

    /// Dời cả người; `brush` = false khi `brush` ghi trong hệ của đầu.
    pub(crate) fn lift_by(&mut self, d: V3, brush: bool) {
        self.pelvis = self.pelvis + d;
        self.mid = self.mid + d;
        self.chest = self.chest + d;
        self.head = self.head + d;
        for l in self.legs.iter_mut() {
            l.hip = l.hip + d;
            l.foot = l.foot + d;
        }
        for t in self.tail.iter_mut() {
            *t = *t + d;
        }
        if brush {
            for t in self.brush.iter_mut() {
                *t = *t + d;
            }
        }
    }

    /// Đập chân, chỉ số 0 = chân trái, 1 = chân phải. `down` 0..1 chồm tới đặt chân lên `target`;
    /// `up` 0..1 nhổm người giơ chân tới `wave` (so với ngực).
    pub fn slap(&mut self, down: [f32; 2], up: [f32; 2], target: [V3; 2], wave: [V3; 2]) {
        let d = down[0].max(down[1]);
        let u = up[0].max(up[1]) * (1.0 - d);
        // Chồm xuống, hơi nghiêng về bên đang đập; đập cả hai chân thì chồm thẳng
        let tilt = down[1] - down[0];
        let lean = v3(0.13 * d, -0.13 * d, 0.05 * tilt);
        self.chest = self.chest + lean;
        self.mid = self.mid + lean * 0.45;
        self.head = self.head + lean * 1.15 + v3(0.03, -0.05, 0.0) * d;
        // Nhổm lên
        let rear = v3(-0.14, 0.20, 0.0) * u;
        self.chest = self.chest + rear;
        self.mid = self.mid + rear * 0.45;
        self.head = self.head + rear * 1.1;
        for paw in 0..2 {
            let (leg, side) = if paw == 0 { (1, -1.0) } else { (0, 1.0) };
            self.legs[leg].hip = self.legs[leg].hip + lean + rear;
            let planted = self.legs[leg].foot.lerp(v3(0.16, 0.10, 0.12 * side), u);
            let raised = self.chest + wave[paw];
            self.legs[leg].foot = planted.lerp(raised, up[paw]).lerp(target[paw], down[paw]);
        }
        self.turn_head(0.10 * tilt, 0.16 * u - 0.22 * d, 0.0);
    }

    /// Vồ: `crouch` thu mình lấy đà, `air` duỗi người bay tới, `land` hai chân trước đè lên `target`
    /// (0 = chân trái, 1 = chân phải), mông chổng lên và lắc theo `t`.
    pub fn pounce(&mut self, crouch: f32, air: f32, land: f32, target: [V3; 2], t: f32) {
        let wiggle = (t * 17.0).sin() * 0.045;
        let chest = v3(-0.05, -0.15, 0.0) * crouch + v3(0.12, 0.05, 0.0) * air + v3(0.08, -0.17, 0.0) * land;
        let pelvis = v3(-0.03, -0.06, wiggle * 0.6) * crouch + v3(-0.10, -0.01, 0.0) * air + v3(0.02, 0.05, wiggle) * land;
        self.chest = self.chest + chest;
        self.pelvis = self.pelvis + pelvis;
        self.mid = self.mid + (chest + pelvis) * 0.5;
        self.head = self.head + chest * 1.05 + v3(0.04, -0.04, 0.0) * crouch + v3(0.05, -0.05, 0.0) * air + v3(-0.04, 0.0, 0.0) * land;
        for (k, p) in self.tail.iter_mut().enumerate().chain(self.brush.iter_mut().enumerate()) {
            let f = k as f32 / (TAIL - 1) as f32;
            // Đuôi duỗi ra sau lúc bay, dựng và vẫy lúc đè được chấm
            *p = *p + pelvis + v3(-0.30, -0.34, 0.0) * (air * f) + v3(0.0, 0.0, -wiggle * 3.0 * f * f) * land;
        }
        for i in 0..4 {
            let front = i < 2;
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let leg = &mut self.legs[i];
            if front {
                leg.hip = leg.hip + chest;
                let reach = self.chest + v3(0.42, -0.02, 0.12 * side);
                leg.foot = leg.foot.lerp(reach, air).lerp(target[if side > 0.0 { 1 } else { 0 }], land);
            } else {
                leg.hip = leg.hip + pelvis;
                let trail = self.pelvis + v3(-0.27, -0.20, 0.10 * side);
                leg.foot = leg.foot.lerp(trail, air);
            }
        }
        self.ears_back = (self.ears_back + 0.5 * crouch + 0.6 * air).min(1.0);
        self.turn_head(0.0, 0.05 * crouch + 0.10 * air - 0.26 * land, 0.0);
    }
}
