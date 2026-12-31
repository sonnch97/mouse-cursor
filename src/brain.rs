//! Hành vi của mèo. Mỗi khung nhận vị trí chấm và nút chuột, trả về dáng để vẽ.
use crate::math::*;
use crate::pose::{self, Aura, Pose};
use crate::cam;
use crate::chuot;
use crate::nguoi_may;
use crate::phu_thuy;
use crate::tam_trang::{Mood, Sense};
use crate::render::{ground_dir, screen_to_reach, wave_point, Face, Skin, Ticks, PITCH};
use std::f32::consts::{PI, TAU};

/// Chuột trái: đập chân trái.
pub const LEFT: usize = 0;
/// Chuột phải: đập chân phải.
pub const RIGHT: usize = 1;
/// Nút giữa: vồ bằng cả hai chân.
pub const MIDDLE: usize = 2;

#[derive(Clone, Copy, Default)]
pub struct Input {
    pub dt: f32,
    /// Vị trí chấm trên màn hình, pixel.
    pub dot: (f32, f32),
    /// Số pixel cho một đơn vị của mèo (mèo cao khoảng 1.25 đơn vị).
    pub unit: f32,
    /// Nút đang giữ: [`LEFT`], [`RIGHT`], [`MIDDLE`].
    pub down: [bool; 3],
    /// Nút vừa nhấn trong khung này.
    pub pressed: [bool; 3],
    /// Mèo được phép hiện (false khi đang ở ô nhập chữ, hoặc con trỏ bị ẩn).
    pub show: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Stand,
    Sit,
    Wash,
    Roll,
    Sleep,
}

/// Mức độ cần vẽ, để lớp cửa sổ chọn số khung mỗi giây.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pace {
    Hidden,
    Sleeping,
    Calm,
    Busy,
}

pub struct Shot {
    pub pose: Pose,
    pub yaw: f32,
    /// Chân mèo trên màn hình, pixel.
    pub feet: (f32, f32),
    pub face: Face,
    pub alpha: f32,
    pub ticks: Option<Ticks>,
    pub pace: Pace,
}

/// Trạng thái đập của một chân trước.
#[derive(Clone, Copy, Default)]
pub struct Paw {
    /// Đang đập xuống (kể cả đang giữ nút).
    pub hitting: bool,
    down: f32,
    up: f32,
    hold: f32,
    raise: f32,
    wait: f32,
}

/// Trạng thái vồ.
#[derive(Clone, Copy, Default)]
pub struct Pounce {
    /// Đang vồ (từ lúc lấy đà tới lúc nhả chấm ra).
    pub active: bool,
    /// Hai chân đang đè lên chấm.
    pub landed: bool,
    t: f32,
    wait: f32,
    crouch: f32,
    air: f32,
    land: f32,
    /// Đã lao tới chấm bao xa, 0..1, và độ cao đang nhảy.
    travel: f32,
    height: f32,
    windup: f32,
    back: f32,
}

/// Các mốc của cú vồ, giây: hết lấy đà, chạm chấm, giữ ít nhất tới.
const JUMP: f32 = 0.10;
const LAND: f32 = 0.27;
const STAY: f32 = 0.50;
/// Quãng lao tới xa nhất, đơn vị mèo trên mặt đất.
const LEAP: f32 = 0.62;
/// Quãng lùi lấy đà.
const WINDUP: f32 = 0.34;

/// Con vật (hay quả cam) đi theo chấm. Đường đi, lúc nào làm trò gì và nhịp click là chung,
/// mỗi nhân vật tự có dáng riêng.
pub struct Cat {
    pub skin: Skin,
    cam: cam::Motion,
    fly: phu_thuy::Motion,
    bot: nguoi_may::Motion,
    rat: chuot::Motion,
    t: f32,
    feet: (f32, f32),
    vel: (f32, f32),
    last_dot: (f32, f32),
    yaw: f32,
    /// Mèo, hồ ly: góc xoay thêm để hé mặt ra lúc có tâm trạng.
    turn: f32,
    placed: bool,
    pub moving: bool,
    phase: f32,
    amp: f32,
    run: f32,
    alpha: f32,
    // Lúc rảnh
    pub act: Act,
    act_left: f32,
    idle: f32,
    w_sit: f32,
    w_wash: f32,
    w_ball: f32,
    w_sleep: f32,
    roll: f32,
    roll_goal: f32,
    // Đập chân
    pub paws: [Paw; 2],
    pub pounce: Pounce,
    // Tâm trạng theo cách chuột chuyển động
    sense: Sense,
    pub mood: Option<Mood>,
    mood_t: f32,
    mood_left: f32,
    /// Vừa giật mình hay choáng xong thì nghỉ một chút.
    calm: f32,
    w_mood: [f32; 6],
    /// Hiệu ứng (sao, tim...) mờ dần sau khi tâm trạng hết.
    aura: f32,
    aura_of: Mood,
    big_ticks: bool,
    ticks: f32,
    ticks_at: (f32, f32),
    // Mắt
    blink: f32,
    next_blink: f32,
    pupil: f32,
    joy: f32,
    look: (f32, f32),
    look_goal: (f32, f32),
    next_look: f32,
    rng: u32,
}

/// Điểm ngắm của mèo: hơi cao hơn chân một chút.
const REF_Y: f32 = 0.12;
/// Ngồi yên bao lâu thì ngủ.
const SLEEP_AFTER: f32 = 25.0;
const TICK_TIME: f32 = 0.24;

/// Khoảng cách mèo giữ với chấm theo hướng (đơn vị mèo): bên cạnh, phía trên, phía dưới khác nhau
/// để thân mèo không che mất chấm.
fn ring(skin: Skin, dx: f32, dy: f32) -> f32 {
    let (rx, up, under) = match skin {
        Skin::Cat | Skin::Fox => (0.74, 1.22, 0.40),
        Skin::Orange => (0.76, 1.20, 0.50),
        Skin::Witch => (0.90, 1.26, 0.42),
        Skin::Robot => (0.80, 1.28, 0.46),
        Skin::Mouse => (0.92, 1.12, 0.52),
    };
    let ry = if dy < 0.0 { up } else { under };
    1.0 / ((dx / rx).powi(2) + (dy / ry).powi(2)).sqrt().max(1e-4)
}

/// Những gì các hàm ghép dáng cần biết về khung này; khoảng cách tính theo đơn vị mèo.
struct Now {
    dt: f32,
    speed: f32,
    forward: f32,
    /// Chấm so với điểm ngắm của nhân vật.
    e: (f32, f32),
    dot: (f32, f32),
    dot_shown: (f32, f32),
    look_yaw: f32,
    in_slap: bool,
}

/// Mức của một tâm trạng trong mảng xếp theo `Mood::ALL`.
fn feel_of(w: &[f32; 6], m: Mood) -> f32 {
    w[Mood::ALL.iter().position(|x| *x == m).unwrap()]
}

impl Cat {
    pub fn new(seed: u32) -> Cat {
        Cat {
            skin: Skin::Cat,
            cam: cam::Motion::default(),
            fly: phu_thuy::Motion::default(),
            bot: nguoi_may::Motion::default(),
            rat: chuot::Motion::default(),
            t: 0.0,
            feet: (0.0, 0.0),
            vel: (0.0, 0.0),
            last_dot: (0.0, 0.0),
            yaw: 0.6,
            turn: 0.0,
            placed: false,
            moving: false,
            phase: 0.0,
            amp: 0.0,
            run: 0.0,
            alpha: 0.0,
            act: Act::Stand,
            act_left: 0.6,
            idle: 0.0,
            w_sit: 0.0,
            w_wash: 0.0,
            w_ball: 0.0,
            w_sleep: 0.0,
            roll: 0.0,
            roll_goal: 0.0,
            paws: [Paw::default(); 2],
            pounce: Pounce::default(),
            sense: Sense::default(),
            mood: None,
            mood_t: 0.0,
            mood_left: 0.0,
            calm: 0.0,
            w_mood: [0.0; 6],
            aura: 0.0,
            aura_of: Mood::Dizzy,
            big_ticks: false,
            ticks: -1.0,
            ticks_at: (0.0, 0.0),
            blink: 0.0,
            next_blink: 2.0,
            pupil: 0.5,
            joy: 0.0,
            look: (0.0, 0.0),
            look_goal: (0.0, 0.0),
            next_look: 1.0,
            rng: seed | 1,
        }
    }

    /// Cat::new kèm nhân vật, cho bản xem trước và kiểm thử.
    pub fn with_skin(seed: u32, skin: Skin) -> Cat {
        Cat { skin, ..Cat::new(seed) }
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }

    fn wake(&mut self) {
        self.idle = 0.0;
        if self.act != Act::Stand {
            self.act = Act::Stand;
        }
        self.act_left = 0.55 + self.rand() * 0.3;
    }

    fn next_act(&mut self) {
        if self.act != Act::Stand {
            self.act = Act::Stand;
            self.act_left = 0.5 + self.rand() * 0.9;
            return;
        }
        if self.idle > SLEEP_AFTER {
            self.act = Act::Sleep;
            self.act_left = f32::MAX;
            return;
        }
        let r = self.rand();
        if r < 0.48 {
            self.act = Act::Roll;
            self.roll = 0.0;
            self.roll_goal = TAU * (2.0 + (self.rand() * 2.0).floor());
            self.act_left = 9.0; // kết thúc khi lăn đủ vòng
        } else if r < 0.80 {
            self.act = Act::Sit;
            self.act_left = 2.5 + self.rand() * 3.0;
        } else {
            self.act = Act::Wash;
            self.act_left = 2.2 + self.rand() * 1.5;
        }
    }

    /// Bắt đầu một tâm trạng.
    fn start(&mut self, m: Mood) {
        self.mood = Some(m);
        self.mood_t = 0.0;
        self.sense.forget(m);
        self.mood_left = match m {
            Mood::Dizzy => 3.0,
            Mood::Startled => 0.95,
            Mood::Dragged => 0.12,
            Mood::Angry => 2.0,
            Mood::Petted => 1.0,
            Mood::Tired => 3.4,
        };
        if m == Mood::Startled {
            self.kick(2.4);
        }
    }

    /// Cú va làm quả cam rung, cổ lò xo của người máy lún.
    fn kick(&mut self, v: f32) {
        self.cam.kick(v);
        self.bot.kick(v);
    }

    /// Xem chuột đang làm gì rồi đổi tâm trạng.
    fn feel(&mut self, dt: f32, i: &Input, u: f32, chase: f32) {
        let s = self.sense.step(dt, (i.dot.0 / u, i.dot.1 / u), i.pressed, i.down, chase);
        self.mood_t += dt;
        self.mood_left -= dt;
        self.calm -= dt;
        let clicked = i.pressed.contains(&true);
        let ends = match self.mood {
            Some(Mood::Petted) => {
                if s.stroking {
                    self.mood_left = self.mood_left.max(1.0);
                }
                clicked || self.moving && self.mood_t > 0.4
            }
            Some(Mood::Dragged) => {
                if s.dragging {
                    self.mood_left = 0.12;
                }
                false
            }
            Some(Mood::Angry) => {
                if clicked {
                    self.mood_left = 1.8;
                }
                self.moving && chase > 4.0
            }
            Some(Mood::Tired) => clicked || self.moving,
            _ => false,
        };
        if self.mood.is_some() && (ends || self.mood_left <= 0.0) {
            if matches!(self.mood, Some(Mood::Dizzy | Mood::Startled)) {
                self.calm = 0.8;
            }
            self.mood = None;
        }
        if !i.show {
            self.mood = None;
            return;
        }
        // Theo mức ưu tiên; tâm trạng đang có chỉ bị ngắt bởi cái đứng trước nó
        let rank = |m: Mood| Mood::ALL.iter().position(|x| *x == m).unwrap();
        let now = self.mood.map_or(Mood::ALL.len(), rank);
        let still = !self.moving && chase < 1.0;
        for (m, on) in [
            (Mood::Dizzy, s.circling && self.calm <= 0.0),
            (Mood::Startled, s.shaking && self.calm <= 0.0),
            (Mood::Dragged, s.dragging),
            (Mood::Angry, s.spamming),
            (Mood::Petted, s.stroking && still),
            (Mood::Tired, s.worn_out && still),
        ] {
            if on && rank(m) < now {
                self.start(m);
                break;
            }
        }
    }

    pub fn step(&mut self, i: &Input) -> Shot {
        let dt = i.dt.clamp(0.0, 0.1);
        let u = i.unit.max(1.0);
        self.t += dt;
        if !self.placed {
            self.placed = true;
            self.feet = (i.dot.0 - 0.74 * u, i.dot.1 + REF_Y * u);
            self.last_dot = i.dot;
        }

        // ---- Tâm trạng ----
        let chase = (self.vel.0.powi(2) + self.vel.1.powi(2)).sqrt();
        self.feel(dt, i, u, chase);
        let mood = self.mood;

        // ---- Đi theo chấm ----
        let rel = |feet: (f32, f32)| ((i.dot.0 - feet.0) / u, (i.dot.1 - feet.1) / u + REF_Y);
        let e = rel(self.feet);
        let dist = (e.0 * e.0 + e.1 * e.1).sqrt();
        let dir = if dist > 0.08 { (e.0 / dist, e.1 / dist) } else { (self.yaw.cos(), self.yaw.sin() * 0.6) };
        let dl = (dir.0 * dir.0 + dir.1 * dir.1).sqrt().max(1e-3);
        let dir = (dir.0 / dl, dir.1 / dl);
        let r = ring(self.skin, dir.0, dir.1);
        let q = dist / r;
        let speed = (self.vel.0.powi(2) + self.vel.1.powi(2)).sqrt();
        // Choáng hay giật mình thì đứng tại chỗ, trừ khi chấm đã đi xa; đang được vuốt thì đứng yên hơn
        let stay = match mood {
            Some(Mood::Dizzy) => 0.0..=3.4,
            Some(Mood::Startled) => 0.0..=5.0,
            Some(Mood::Petted) => 0.45..=1.75,
            _ => 0.70..=1.24,
        };
        let frozen = matches!(mood, Some(Mood::Dizzy | Mood::Startled));
        if frozen && stay.contains(&q) {
            self.moving = false;
        } else if !self.moving && !stay.contains(&q) {
            self.moving = true;
        } else if self.moving && (q - 1.0).abs() < 0.06 && speed < 0.5 {
            self.moving = false;
        }
        let goal = if self.moving {
            (i.dot.0 - dir.0 * r * u, i.dot.1 - dir.1 * r * u + REF_Y * u)
        } else {
            self.feet
        };
        // Lò xo tắt dần tới hạn, vận tốc tính theo đơn vị mèo mỗi giây
        let st = 0.105;
        let om = 2.0 / st;
        let x = om * dt;
        let ex = 1.0 / (1.0 + x + 0.48 * x * x + 0.235 * x * x * x);
        let damp = |p: &mut f32, v: &mut f32, g: f32| {
            let c = (*p - g) / u;
            let tmp = (*v + om * c) * dt;
            *v = (*v - om * tmp) * ex;
            *p = g + (c + tmp) * ex * u;
        };
        damp(&mut self.feet.0, &mut self.vel.0, goal.0);
        damp(&mut self.feet.1, &mut self.vel.1, goal.1);
        let speed = (self.vel.0.powi(2) + self.vel.1.powi(2)).sqrt();

        let e = rel(self.feet);
        let want_yaw = if e.0.abs() + e.1.abs() > 0.12 { (e.1 * 1.6).atan2(e.0) } else { self.yaw };
        let turn = wrap_pi(want_yaw - self.yaw);
        let turn_rate = if self.act == Act::Sleep || frozen && !self.moving {
            0.0
        } else if speed > 1.0 {
            13.0
        } else {
            7.0
        };
        self.yaw = wrap_pi(self.yaw + turn * ease(turn_rate, dt));
        let look_yaw = wrap_pi(want_yaw - self.yaw).clamp(-0.8, 0.8);

        // ---- Nhịp bước ----
        let k = ease(14.0, dt);
        let turning = (turn.abs() * 2.2).min(0.6) * if speed < 1.0 { 1.0 } else { 0.0 };
        self.amp += (smooth(0.10, 1.8, speed).max(turning) - self.amp) * k;
        self.run += (smooth(5.0, 13.0, speed) - self.run) * k;
        let forward = self.vel.0 * self.yaw.cos() + self.vel.1 * self.yaw.sin();
        let len = lerp(0.72, 2.3, self.run);
        let hz = (speed.max(turning * 2.0) / len).min(lerp(3.4, 4.4, self.run));
        self.phase = (self.phase + hz * dt * if forward < -0.3 { -1.0 } else { 1.0 }).rem_euclid(1.0);

        // ---- Click ----
        let near = q < 1.6 && speed < 6.0;
        if i.pressed.contains(&true) {
            self.wake();
        }
        let mut in_slap = false;
        for k in [LEFT, RIGHT] {
            let p = &mut self.paws[k];
            if i.pressed[k] {
                p.wait = 0.7;
            }
            p.wait -= dt;
            if p.wait > 0.0 && near {
                p.wait = 0.0;
                p.hitting = true;
                p.hold = 0.10;
                p.raise = 0.0;
                self.cam.kick(1.5);
                self.bot.kick(1.5);
                self.ticks = -0.035; // vạch hiện ngay lúc chân chạm
                self.big_ticks = false;
            }
            p.hold -= dt;
            let hold = p.hitting && (p.hold > 0.0 || i.down[k]) && speed < 6.0;
            if p.hitting && !hold {
                p.hitting = false;
                p.raise = 0.17;
            }
            p.raise -= dt;
            let up = p.raise > 0.0;
            p.down += (if hold { 1.0 } else { 0.0 } - p.down) * ease(if hold { 55.0 } else { 26.0 }, dt);
            p.up += (if up { 1.0 } else { 0.0 } - p.up) * ease(if hold { 50.0 } else if up { 26.0 } else { 11.0 }, dt);
            in_slap |= p.hitting || p.down > 0.03 || p.up > 0.03;
        }
        // Vồ: lấy đà, lao tới, đè hai chân lên chấm tới khi nhả nút, rồi nhảy lùi về
        let p = &mut self.pounce;
        if i.pressed[MIDDLE] {
            p.wait = 0.7;
        }
        p.wait -= dt;
        if p.wait > 0.0 && near {
            *p = Pounce { active: true, landed: false, t: 0.0, wait: 0.0, ..*p };
        }
        let mut target = (0.0, 0.0, 0.0, 0.0); // thu mình, bay, đè, quãng lao
        p.height = 0.0;
        if p.active {
            p.t += dt;
            if p.t < JUMP {
                target = (1.0, 0.0, 0.0, 0.25 * p.travel);
            } else if p.t < LAND {
                let s = (p.t - JUMP) / (LAND - JUMP);
                p.height = 0.36 * 4.0 * s * (1.0 - s);
                target = (0.0, 1.0, 0.0, 1.0);
            } else {
                target = (0.0, 0.0, 1.0, 1.0);
                if !p.landed {
                    p.landed = true;
                    self.ticks = 0.0;
                    self.big_ticks = true;
                }
                if p.t > STAY && !i.down[MIDDLE] || speed > 6.0 {
                    p.active = false;
                    p.landed = false;
                    p.back = 0.0;
                }
            }
        } else if p.travel > 0.01 {
            // Nhảy lùi một nhịp nhỏ
            p.back += dt;
            let s = clamp01(p.back / 0.20);
            p.height = 0.10 * 4.0 * s * (1.0 - s);
        }
        p.crouch += (target.0 - p.crouch) * ease(45.0, dt);
        p.air += (target.1 - p.air) * ease(38.0, dt);
        p.land += (target.2 - p.land) * ease(if p.active { 60.0 } else { 16.0 }, dt);
        p.windup += (target.0 - p.windup) * ease(if target.0 > 0.0 { 30.0 } else { 26.0 }, dt);
        p.travel += (target.3 - p.travel) * ease(if p.active { 24.0 } else { 13.0 }, dt);
        if !p.active && p.travel < 0.004 {
            p.travel = 0.0;
        }
        let pounce = *p;
        if pounce.landed && self.ticks == 0.0 {
            self.kick(3.6);
        }
        in_slap |= pounce.active || pounce.travel > 0.0 || pounce.land > 0.03;
        // Chỗ vẽ mèo: chân thật vẫn đứng yên, chỉ thân lao tới trên mặt đất
        let g = ground_dir(e.0, e.1);
        let gap = if self.skin == Skin::Witch { 0.94 } else { 0.76 };
        let leap = (g.2 - gap).clamp(0.0, LEAP) * pounce.travel - WINDUP * pounce.windup;
        let shown = (self.feet.0 + g.0 * leap * u, self.feet.1 + g.1 * leap * PITCH.sin() * u);
        if self.ticks > -1.0 {
            self.ticks += dt / if self.ticks < 0.0 { 1.0 } else { TICK_TIME };
            self.ticks_at = ((i.dot.0 - shown.0) / u, (i.dot.1 - shown.1) / u);
            if self.ticks > 1.0 {
                self.ticks = -1.0;
            }
        }

        // ---- Lúc rảnh ----
        let nudge = (i.dot.0 - self.last_dot.0).abs() + (i.dot.1 - self.last_dot.1).abs();
        if nudge > 0.0 {
            // Nhích chuột nhẹ thì không ngủ, nhưng cũng không bắt mèo bỏ trò đang chơi
            self.idle = 0.0;
            if self.act == Act::Sleep && nudge > 2.0 {
                self.wake();
                if nudge / u > 0.35 {
                    self.start(Mood::Startled); // đang ngủ mà chuột giật mạnh
                }
            }
        }
        self.last_dot = i.dot;
        if self.moving || in_slap || mood.is_some() || i.down.contains(&true) {
            self.wake();
        } else {
            self.idle += dt;
            self.act_left -= dt;
            if self.act == Act::Roll {
                if self.w_ball > 0.55 {
                    let left = self.roll_goal - self.roll;
                    let speed = (TAU / 0.82) * smooth(0.0, 0.9, self.roll + 0.12) * smooth(-0.15, 1.1, left);
                    self.roll += speed * dt;
                }
                if self.roll_goal - self.roll < 0.10 {
                    self.act_left = 0.0;
                }
            }
            if self.act_left <= 0.0 {
                self.next_act();
            }
        }
        let quick = self.moving || in_slap;
        let go = |w: &mut f32, on: bool, r_on: f32, r_off: f32| {
            let r = if on { r_on } else if quick { 24.0 } else { r_off };
            *w += (if on { 1.0 } else { 0.0 } - *w) * ease(r, dt);
        };
        go(&mut self.w_sit, matches!(self.act, Act::Sit | Act::Wash), 8.0, 7.0);
        go(&mut self.w_wash, self.act == Act::Wash && self.w_sit > 0.8, 7.0, 8.0);
        go(&mut self.w_ball, self.act == Act::Roll, 11.0, 9.0);
        go(&mut self.w_sleep, self.act == Act::Sleep, 3.5, 6.0);

        // Click thì động tác click được ưu tiên, tâm trạng nhường chỗ
        for (w, m) in self.w_mood.iter_mut().zip(Mood::ALL) {
            let on = mood == Some(m) && !(in_slap && m != Mood::Dragged) && !(m == Mood::Dizzy && self.moving);
            let r = match (on, m) {
                (true, Mood::Startled) => 42.0,
                (true, _) => 14.0,
                (false, _) if quick => 24.0,
                _ => 9.0,
            };
            *w += (if on { 1.0 } else { 0.0 } - *w) * ease(r, dt);
        }

        // ---- Ghép dáng ----
        let now = Now {
            dt,
            speed,
            forward: self.vel.0 * self.yaw.cos() + self.vel.1 * self.yaw.sin(),
            e,
            // Chấm so với chân thật, và so với chỗ đang vẽ (khác nhau lúc vồ)
            dot: ((i.dot.0 - self.feet.0) / u, (i.dot.1 - self.feet.1) / u),
            dot_shown: ((i.dot.0 - shown.0) / u, (i.dot.1 - shown.1) / u),
            look_yaw,
            in_slap,
        };
        let (mut p, yaw) = match self.skin {
            Skin::Cat | Skin::Fox => self.animal(&now),
            Skin::Orange => self.orange(&now),
            Skin::Witch => self.witch(&now),
            Skin::Robot => self.robot(&now),
            Skin::Mouse => self.mouse(&now),
        };

        // Giật mình thì nảy lên một cái rồi một cái nhỏ
        if mood == Some(Mood::Startled) {
            let (a, b) = (clamp01(self.mood_t / 0.34), clamp01((self.mood_t - 0.34) / 0.18));
            let h = 0.40 * 4.0 * a * (1.0 - a) + 0.07 * 4.0 * b * (1.0 - b);
            match self.skin {
                Skin::Cat | Skin::Fox | Skin::Mouse => p.lift(h),
                Skin::Orange => cam::lift(&mut p, h),
                Skin::Witch | Skin::Robot => p.lift_by(v3(0.0, h, 0.0), false),
            }
        }
        self.aura += (if mood.is_some() { 1.0 } else { 0.0 } - self.aura) * ease(if mood.is_some() { 20.0 } else { 9.0 }, dt);
        if let Some(m) = mood {
            self.aura_of = m;
        }
        if self.aura > 0.02 {
            p.aura = Some(Aura { mood: self.aura_of, amount: self.aura, t: self.mood_t });
        }

        // ---- Mắt ----
        self.next_blink -= dt;
        if self.next_blink <= 0.0 {
            self.blink = 0.16;
            self.next_blink = 1.8 + self.rand() * 3.5;
        }
        self.blink -= dt;
        let lids = if self.blink > 0.0 { (((self.blink / 0.16) * PI).sin() * 1.3).min(1.0) } else { 0.0 };
        self.next_look -= dt;
        if self.next_look <= 0.0 {
            self.next_look = 0.7 + self.rand() * 1.8;
            self.look_goal = if self.rand() < 0.6 { (0.0, 0.0) } else { (self.rand() * 1.6 - 0.8, self.rand() - 0.5) };
        }
        let lk = ease(18.0, dt);
        self.look.0 += (self.look_goal.0 - self.look.0) * lk;
        self.look.1 += (self.look_goal.1 - self.look.1) * lk;
        let wide = if in_slap || self.act == Act::Roll { 1.0 } else if self.moving { 0.7 } else { 0.35 };
        self.pupil += (wide - self.pupil) * ease(9.0, dt);
        let glee = if in_slap || self.act == Act::Roll { 1.0 } else if self.act == Act::Wash { 0.75 } else if self.act == Act::Sleep { 0.0 } else { 0.25 * self.amp.min(1.0) };
        self.joy += (glee - self.joy) * ease(16.0, dt);
        let squint = match self.skin {
            Skin::Orange => 1.0,
            Skin::Robot | Skin::Mouse => 0.0,
            _ => 0.45,
        };
        let feel = |m: Mood| feel_of(&self.w_mood, m);
        let (happy, tired) = (feel(Mood::Petted), feel(Mood::Tired));
        // Choáng, giật mình thì mắt mở to không chớp; thích thì nhắm tít; mệt thì lim dim
        let stare = feel(Mood::Dizzy).max(feel(Mood::Startled)).max(feel(Mood::Angry));
        let open = (1.0 - lids * (1.0 - stare)) * (1.0 - smooth(0.3, 0.9, self.w_sleep)) * (1.0 - squint * self.w_wash) * (1.0 - smooth(0.2, 0.7, happy)) * (1.0 - 0.42 * tired);
        let face = Face {
            open,
            pupil: self.pupil.max(feel(Mood::Startled)),
            look: self.look,
            joy: self.joy.max(feel(Mood::Startled)).max(0.8 * feel(Mood::Dragged)) * (1.0 - feel(Mood::Angry)) * (1.0 - tired),
            // Người máy đang nghe nhạc thì mắt cũng cười
            happy: smooth(0.2, 0.7, if self.skin == Skin::Robot { happy.max(self.w_wash) } else { happy }),
            swirl: smooth(0.3, 0.7, feel(Mood::Dizzy)),
            turn: self.t * 9.0,
            cross: feel(Mood::Angry),
            pant: tired * (0.75 + 0.25 * (self.mood_t * 13.0).sin()),
        };

        self.alpha += (if i.show { 1.0 } else { 0.0 } - self.alpha) * ease(if i.show { 14.0 } else { 20.0 }, dt);
        if !i.show && self.alpha < 0.01 {
            self.alpha = 0.0;
        }
        let pace = if self.alpha == 0.0 {
            Pace::Hidden
        } else if self.moving || in_slap || self.act == Act::Roll || self.w_ball > 0.02 || self.ticks > -1.0 || self.lively() || self.alpha < 0.98 || nudge > 0.0 || mood.is_some() || self.aura > 0.02 {
            Pace::Busy
        } else if self.act == Act::Sleep && self.w_sleep > 0.98 {
            Pace::Sleeping
        } else {
            Pace::Calm
        };
        Shot {
            pose: p,
            yaw,
            feet: shown,
            face,
            alpha: self.alpha,
            ticks: if self.ticks >= 0.0 && i.show { Some(Ticks { at: self.ticks_at, t: self.ticks, big: self.big_ticks }) } else { None },
            pace,
        }
    }

    /// Phần chuyển động riêng của nhân vật còn chưa lắng.
    fn lively(&self) -> bool {
        match self.skin {
            Skin::Cat | Skin::Fox => false,
            Skin::Orange => self.cam.lively(),
            Skin::Witch => self.fly.lively(),
            Skin::Robot => self.bot.lively(),
            Skin::Mouse => self.rat.lively(),
        }
    }

    /// Đầu quay theo chấm: (sang bên, ngẩng lên, nghiêng).
    fn head_turn(&self, n: &Now) -> (f32, f32, f32) {
        let head_above = n.e.1 - REF_Y + 0.80; // dương khi chấm thấp hơn đầu
        (n.look_yaw, (0.10 - head_above * 0.32).clamp(-0.28, 0.42), (self.t * 0.7).sin() * 0.05)
    }

    /// Mức đập của từng tay chân; đang vồ thì không đập lẻ.
    fn solo_paws(&self) -> [Paw; 2] {
        let p = &self.pounce;
        let solo = 1.0 - p.crouch.max(p.air).max(p.land).min(1.0);
        self.paws.map(|w| Paw { down: w.down * solo, up: w.up * solo, ..w })
    }

    fn pouncing(&self) -> bool {
        self.pounce.travel > 0.0 || self.pounce.active || self.pounce.land > 0.004
    }

    /// Mèo và hồ ly, kèm hướng đứng.
    fn animal(&mut self, n: &Now) -> (Pose, f32) {
        // Có tâm trạng thì xoay mặt ra phía người xem, quay lưng thì không ai thấy mắt
        let off = wrap_pi(self.yaw - std::f32::consts::FRAC_PI_2);
        let show_face = matches!(self.mood, Some(m) if m != Mood::Dragged) && !n.in_slap && !self.moving;
        let want = if show_face { off.clamp(-0.85, 0.85) - off } else { 0.0 };
        self.turn += (want - self.turn) * ease(if show_face { 9.0 } else { 14.0 }, n.dt);
        let yaw = wrap_pi(self.yaw + self.turn);
        let (e, pounce) = (n.e, &self.pounce);
        let moody = self.w_mood.iter().sum::<f32>().min(1.0);
        let rest = (1.0 - self.w_sit - self.w_ball - self.w_sleep - moody).max(0.0);
        let mut items = Vec::with_capacity(4);
        items.push((pose::locomotion(self.t, self.phase, self.amp, self.run), rest.max(1e-4)));
        if self.w_sit > 0.002 {
            items.push((pose::sit(self.t, self.w_wash), self.w_sit));
        }
        if self.w_ball > 0.002 {
            items.push((pose::ball(self.roll), self.w_ball));
        }
        if self.w_sleep > 0.002 {
            items.push((pose::sleep(self.t), self.w_sleep));
        }
        for (m, w) in Mood::ALL.into_iter().zip(self.w_mood) {
            if w > 0.002 {
                items.push((pose::mood(m, self.t, self.mood_t), w));
            }
        }
        let mut p = Pose::blend(&items);
        let free = (1.0 - self.w_ball - self.w_sleep - 0.6 * self.w_wash - 0.8 * moody).max(0.0);
        let (aside, pitch, tilt) = self.head_turn(n);
        p.turn_head(aside * free, pitch * free, tilt * free);
        if n.in_slap {
            // Chân đặt sát cạnh chấm chứ không che lên chấm
            let toward = (e.0 * e.0 + e.1 * e.1).sqrt().max(0.1);
            let aim = |side: f32| {
                let sh = p.chest + v3(0.14, -0.16, 0.09 * side);
                screen_to_reach(n.dot.0 - e.0 / toward * 0.10, n.dot.1 - e.1 / toward * 0.10, yaw, sh, 0.47)
            };
            let [l, r] = self.solo_paws();
            p.slap([l.down, r.down], [l.up, r.up], [aim(-1.0), aim(1.0)], [-1.0, 1.0].map(|side| wave_point(yaw, side)));
        }
        if self.pouncing() {
            // Hai bàn chân đặt sát hai bên chấm
            let dot = n.dot_shown;
            let across = (-yaw.sin(), yaw.cos() * PITCH.sin());
            let aim = |side: f32| {
                let sh = p.chest + v3(0.16, -0.18, 0.09 * side);
                screen_to_reach(dot.0 + across.0 * 0.17 * side, dot.1 + across.1 * 0.17 * side, yaw, sh, 0.50)
            };
            p.pounce(pounce.crouch, pounce.air, pounce.land, [aim(-1.0), aim(1.0)], self.t);
            p.lift(pounce.height);
        }
        (p, yaw)
    }

    /// Quả cam, kèm hướng đứng đã cộng góc xoay.
    fn orange(&mut self, n: &Now) -> (Pose, f32) {
        let spin = (self.act == Act::Roll && !n.in_slap && !self.moving).then_some(self.roll * 3.0);
        let show_face = matches!(self.mood, Some(m) if m != Mood::Dragged);
        let lounge = (matches!(self.act, Act::Sit | Act::Wash | Act::Sleep) || show_face) && !self.moving && !n.in_slap;
        self.cam.step(n.dt, n.speed, n.forward, self.yaw, spin, lounge);
        let yaw = wrap_pi(self.yaw + self.cam.spin + self.cam.turn);
        let x = cam::Mix { phase: self.phase, amp: self.amp, sit: self.w_sit, wash: self.w_wash, spin: self.w_ball, sleep: self.w_sleep, mood: self.w_mood, mood_t: self.mood_t };
        let mut p = cam::pose(self.t, &x, &self.cam);
        let moody = self.w_mood.iter().sum::<f32>().min(1.0);
        let free = (1.0 - self.w_sit - self.w_ball - self.w_sleep - moody).max(0.0) * (1.0 - self.cam.tuck);
        let (side, pitch, tilt) = self.head_turn(n);
        p.turn_head(side * free * 0.6, pitch * free * 0.6, tilt * free);
        if n.in_slap {
            let toward = (n.e.0 * n.e.0 + n.e.1 * n.e.1).sqrt().max(0.1);
            let aim = |s: f32| screen_to_reach(n.dot.0 - n.e.0 / toward * 0.11, n.dot.1 - n.e.1 / toward * 0.11, yaw, cam::shoulder(&p, s), 0.62);
            let [l, r] = self.solo_paws();
            let target = [aim(-1.0), aim(1.0)];
            cam::slap(&mut p, [l.down, r.down], [l.up, r.up], target);
        }
        if self.pouncing() {
            let across = (-yaw.sin(), yaw.cos() * PITCH.sin());
            let aim = |s: f32| screen_to_reach(n.dot_shown.0 + across.0 * 0.20 * s, n.dot_shown.1 + across.1 * 0.20 * s, yaw, cam::shoulder(&p, s), 0.62);
            let (target, w) = ([aim(-1.0), aim(1.0)], &self.pounce);
            cam::slam(&mut p, w.crouch, w.air, w.land, target, w.height);
        }
        cam::roll(&mut p, &self.cam);
        (p, yaw)
    }

    /// Phù thủy, kèm hướng đứng.
    fn witch(&mut self, n: &Now) -> (Pose, f32) {
        let spin = (self.act == Act::Roll && !n.in_slap && !self.moving).then_some(self.roll);
        let show_face = matches!(self.mood, Some(m) if m != Mood::Dragged);
        let lounge = (matches!(self.act, Act::Sit | Act::Wash | Act::Sleep) || show_face) && !self.moving && !n.in_slap;
        let casting = self.pouncing();
        let wand = [LEFT, RIGHT].map(|k| casting || self.paws[k].down > 0.03 || self.paws[k].up > 0.05 || self.paws[k].hitting);
        self.fly.step(n.dt, n.forward, self.yaw, spin, lounge, wand);
        let yaw = wrap_pi(self.yaw + self.fly.turn);
        let x = phu_thuy::Mix { run: self.run.max(0.45 * self.amp), sit: self.w_sit, wash: self.w_wash, spin: self.w_ball, sleep: self.w_sleep, mood: self.w_mood, mood_t: self.mood_t };
        let mut p = phu_thuy::pose(self.t, &x, &self.fly);
        let free = (1.0 - self.w_sleep - self.w_ball - 0.6 * self.w_mood.iter().sum::<f32>().min(1.0)).max(0.0);
        let (side, pitch, tilt) = self.head_turn(n);
        // Mặt hé về phía người xem cho dễ thấy, trừ khi đang quay lưng
        let off = wrap_pi(yaw - std::f32::consts::FRAC_PI_2);
        let peek = if off.abs() < 2.3 { (-off * 0.42).clamp(-0.65, 0.65) } else { 0.0 };
        p.turn_head((side * 0.7 + peek) * free, pitch * 0.7 * free, tilt * free);
        if n.in_slap {
            let aim = |s: f32| screen_to_reach(n.dot.0, n.dot.1, yaw, phu_thuy::shoulder(&p, s), 0.75);
            let [l, r] = self.solo_paws();
            let goal = [aim(-1.0), aim(1.0)];
            phu_thuy::wave(&mut p, [l.down, r.down], [l.up, r.up], goal);
        }
        if casting {
            let aim = |s: f32| screen_to_reach(n.dot_shown.0, n.dot_shown.1, yaw, phu_thuy::shoulder(&p, s), 0.75);
            let (goal, w) = ([aim(-1.0), aim(1.0)], &self.pounce);
            phu_thuy::storm(&mut p, w.crouch, w.air, w.land, goal, w.height);
        }
        phu_thuy::tilt(&mut p, &self.fly);
        (p, yaw)
    }

    /// Người máy, kèm hướng đứng.
    fn robot(&mut self, n: &Now) -> (Pose, f32) {
        let spin = (self.act == Act::Roll && !n.in_slap && !self.moving).then_some(self.roll);
        let show_face = matches!(self.mood, Some(m) if m != Mood::Dragged);
        let lounge = (self.act != Act::Stand || show_face) && !self.moving && !n.in_slap;
        // Kim đồng hồ ở bụng và bóng đèn trên đầu theo việc đang làm
        let t = self.t;
        let (dial, bulb) = match self.mood {
            Some(Mood::Dizzy) => (0.5 + 0.5 * (t * 17.0).sin(), ((t * 11.0).sin() > 0.0) as u8 as f32),
            Some(Mood::Startled) => (1.0, 1.0),
            Some(Mood::Dragged) => (0.8 + 0.2 * (t * 23.0).sin(), 0.6),
            Some(Mood::Angry) => (0.94 + 0.06 * (t * 40.0).sin(), ((t * 9.0).sin() > 0.0) as u8 as f32),
            Some(Mood::Petted) => (0.55 + 0.12 * (t * 8.4).sin(), 0.8),
            Some(Mood::Tired) => (0.03, 0.0),
            None if self.act == Act::Sleep => (0.0, 0.32 + 0.32 * (t * 1.5).sin()),
            None if n.in_slap => (0.85, 1.0),
            None if self.act == Act::Wash => (0.5 + 0.35 * (t * 6.0).sin(), 0.5 + 0.5 * (t * 7.5).sin()),
            None => (0.30 + 0.45 * self.run + 0.03 * (t * 5.0).sin(), 0.15 + 0.5 * self.run),
        };
        self.bot.step(n.dt, n.speed, n.forward, self.yaw, self.run.max(0.25 * self.amp), spin, lounge, dial, bulb);
        let yaw = wrap_pi(self.yaw + self.bot.turn);
        let x = nguoi_may::Mix { phase: self.phase, amp: self.amp, run: smooth(0.0, 0.35, self.run), sit: self.w_sit, wash: self.w_wash, spin: self.w_ball, sleep: self.w_sleep, mood: self.w_mood, mood_t: self.mood_t };
        let mut p = nguoi_may::pose(t, &x, &self.bot);
        let moody = self.w_mood.iter().sum::<f32>().min(1.0);
        let free = (1.0 - self.w_sit - self.w_ball - self.w_sleep - moody).max(0.0);
        let (_, pitch, tilt) = self.head_turn(n);
        p.turn_head(0.0, pitch * free * 0.5, tilt * free);
        if n.in_slap {
            let toward = (n.e.0 * n.e.0 + n.e.1 * n.e.1).sqrt().max(0.1);
            let aim = |s: f32| screen_to_reach(n.dot.0 - n.e.0 / toward * 0.11, n.dot.1 - n.e.1 / toward * 0.11, yaw, nguoi_may::shoulder(&p, s), 0.80);
            let [l, r] = self.solo_paws();
            let target = [aim(-1.0), aim(1.0)];
            nguoi_may::punch(&mut p, [l.down, r.down], [l.up, r.up], target);
        }
        if self.pouncing() {
            let across = (-yaw.sin(), yaw.cos() * PITCH.sin());
            let aim = |s: f32| screen_to_reach(n.dot_shown.0 + across.0 * 0.20 * s, n.dot_shown.1 + across.1 * 0.20 * s, yaw, nguoi_may::shoulder(&p, s), 0.72);
            let (target, w) = ([aim(-1.0), aim(1.0)], &self.pounce);
            nguoi_may::slam(&mut p, w.crouch, w.air, w.land, target, w.height);
        }
        let hold = feel_of(&self.w_mood, Mood::Dragged);
        nguoi_may::twist(&mut p, &self.bot, 1.0 - 0.6 * hold);
        (p, yaw)
    }

    /// Chuột, kèm hướng đứng. Cách đập và vồ dùng chung với mèo.
    fn mouse(&mut self, n: &Now) -> (Pose, f32) {
        let spin = (self.act == Act::Roll && !n.in_slap && !self.moving).then_some(self.roll * 1.5);
        let show_face = matches!(self.mood, Some(m) if m != Mood::Dragged);
        let lounge = (matches!(self.act, Act::Sit | Act::Wash) || show_face) && !self.moving && !n.in_slap;
        self.rat.step(n.dt, n.speed, self.yaw, spin, lounge);
        let yaw = wrap_pi(self.yaw - self.rat.spin + self.rat.turn);
        let x = chuot::Mix { amp: self.amp, run: self.run, sit: self.w_sit, wash: self.w_wash, chase: self.w_ball, sleep: self.w_sleep, mood: self.w_mood, mood_t: self.mood_t };
        let mut p = chuot::pose(self.t, &x, &self.rat);
        let moody = self.w_mood.iter().sum::<f32>().min(1.0);
        let free = (1.0 - self.w_sit - self.w_ball - self.w_sleep - moody).max(0.0);
        let (aside, pitch, tilt) = self.head_turn(n);
        p.turn_head(aside * free, pitch * free * 0.7, tilt * free);
        let pounce = &self.pounce;
        if n.in_slap {
            let toward = (n.e.0 * n.e.0 + n.e.1 * n.e.1).sqrt().max(0.1);
            let aim = |side: f32| {
                let sh = p.chest + v3(0.14, -0.10, 0.09 * side);
                screen_to_reach(n.dot.0 - n.e.0 / toward * 0.10, n.dot.1 - n.e.1 / toward * 0.10, yaw, sh, 0.55)
            };
            let [l, r] = self.solo_paws();
            p.slap([l.down, r.down], [l.up, r.up], [aim(-1.0), aim(1.0)], [-1.0, 1.0].map(|side| wave_point(yaw, side)));
            // Mõm dài nên phải ngẩng lên cho khỏi che tay và chấm
            chuot::chin_up(&mut p, l.down.max(r.down));
        }
        if self.pouncing() {
            let across = (-yaw.sin(), yaw.cos() * PITCH.sin());
            let aim = |side: f32| {
                let sh = p.chest + v3(0.16, -0.10, 0.09 * side);
                screen_to_reach(n.dot_shown.0 + across.0 * 0.17 * side, n.dot_shown.1 + across.1 * 0.17 * side, yaw, sh, 0.50)
            };
            let target = [aim(-1.0), aim(1.0)];
            chuot::pounce(&mut p, pounce.crouch, pounce.air, pounce.land, target, self.t);
            p.lift(pounce.height);
        }
        chuot::tuck_tail(&mut p);
        (p, yaw)
    }

    /// Hiện dần lại từ đầu, dùng khi đổi nhân vật.
    pub fn appear(&mut self) {
        self.alpha = 0.0;
    }

    /// Dùng cho bản xem trước: buộc một tâm trạng.
    pub fn force_mood(&mut self, m: Mood, secs: f32) {
        self.start(m);
        self.mood_left = secs;
    }

    /// Dùng cho kiểm thử và bản xem trước: buộc mèo làm một trò.
    pub fn force(&mut self, act: Act, secs: f32) {
        self.act = act;
        self.act_left = secs;
        if act == Act::Roll {
            self.roll = 0.0;
            self.roll_goal = TAU * secs;
            self.act_left = 20.0;
        }
    }
}
