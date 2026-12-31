//! Tâm trạng: đoán xem chuột đang làm gì (xoay vòng, lắc, vuốt qua lại, kéo...) để nhân vật phản ứng.
//!
//! Chỉ nhìn vị trí con trỏ và ba nút chuột, không ghi lại và không gửi đi đâu.
use crate::math::*;
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    /// Chuột xoay vòng nhiều lần: choáng.
    Dizzy,
    /// Chuột lắc mạnh, hoặc giật mạnh lúc đang ngủ: giật mình.
    Startled,
    /// Giữ nút rồi rê: bám theo và bị kéo đi.
    Dragged,
    /// Bấm liên tục: bực.
    Angry,
    /// Đưa chuột qua lại nhẹ nhàng: thích.
    Petted,
    /// Phải chạy theo lâu quá: mệt.
    Tired,
}

impl Mood {
    /// Xếp theo mức ưu tiên, cái trước được ngắt cái sau.
    pub const ALL: [Mood; 6] = [Mood::Dizzy, Mood::Startled, Mood::Dragged, Mood::Angry, Mood::Petted, Mood::Tired];
}

/// Số vòng xoay liền một chiều thì choáng.
const TURNS: f32 = 3.0;
/// Bấm từng này lần trong `SPAM_TIME` giây thì bực.
const SPAM: usize = 8;
const SPAM_TIME: f32 = 2.2;
/// Chạy gần hết sức chừng này giây thì mệt.
const STAMINA: f32 = 5.0;

/// Những gì chuột đang làm trong khung này.
#[derive(Clone, Copy, Default, Debug)]
pub struct Signs {
    pub circling: bool,
    pub shaking: bool,
    pub stroking: bool,
    pub spamming: bool,
    pub dragging: bool,
    pub worn_out: bool,
}

/// Mọi khoảng cách tính theo đơn vị nhân vật, nên cỡ nào cũng nhạy như nhau.
#[derive(Clone, Copy, Default, Debug)]
pub struct Sense {
    t: f32,
    started: bool,
    last: (f32, f32),
    /// Quãng vừa đi, đủ dài mới tính là một hướng.
    step: (f32, f32),
    dir: Option<(f32, f32)>,
    /// Góc đã xoay, dương là cùng chiều kim đồng hồ.
    wind: f32,
    /// Quãng đi thẳng từ lần đổi chiều trước.
    run: f32,
    /// Các lần đổi chiều gần đây: (lúc nào, quãng trước đó dài bao nhiêu).
    flips: [(f32, f32); 8],
    /// Tốc độ chuột đã làm mượt.
    pace: f32,
    presses: [f32; SPAM],
    held: f32,
    held_at: (f32, f32),
    fatigue: f32,
}

impl Sense {
    /// `dot` là vị trí chấm chia cho cỡ nhân vật, `chase` là tốc độ nhân vật đang chạy theo.
    pub fn step(&mut self, dt: f32, dot: (f32, f32), pressed: [bool; 3], down: [bool; 3], chase: f32) -> Signs {
        self.t += dt;
        if !self.started {
            *self = Sense { t: 100.0, started: true, last: dot, ..Default::default() };
        }
        let d = (dot.0 - self.last.0, dot.1 - self.last.1);
        self.last = dot;
        let len = (d.0 * d.0 + d.1 * d.1).sqrt();
        self.pace += (len / dt.max(1e-3) - self.pace) * ease(7.0, dt);
        let holding = down[0] || down[1];

        // Hướng đi: cộng dồn cho đủ một đoạn ngắn rồi mới xét, để tay rung không bị tính
        self.step = (self.step.0 + d.0, self.step.1 + d.1);
        let l = (self.step.0 * self.step.0 + self.step.1 * self.step.1).sqrt();
        if l >= 0.10 {
            let now = (self.step.0 / l, self.step.1 / l);
            if let Some(was) = self.dir {
                let turn = (was.0 * now.1 - was.1 * now.0).atan2(was.0 * now.0 + was.1 * now.1);
                if turn.abs() > 2.0 {
                    self.flips.rotate_right(1);
                    self.flips[0] = (self.t, self.run);
                    self.run = 0.0;
                    self.wind *= 0.4;
                } else {
                    self.wind += turn;
                }
            }
            self.run += l;
            self.dir = Some(now);
            self.step = (0.0, 0.0);
        }
        // Xoay chậm dần thì quên dần; đang giữ nút (vẽ, kéo) thì không tính
        self.wind -= self.wind.signum() * (1.2 * dt).min(self.wind.abs());
        if down.contains(&true) {
            self.wind = 0.0;
        }
        let circling = self.wind.abs() > TURNS * TAU * 0.94;
        if circling {
            self.wind = 0.0;
        }

        let flips = |within: f32, min: f32, max: f32| self.flips.iter().filter(|f| self.t - f.0 < within && (min..max).contains(&f.1)).count();
        let shaking = !holding && self.pace > 14.0 && flips(0.95, 0.8, 1e3) >= 5;
        let stroking = !holding && self.pace < 9.0 && flips(2.6, 0.25, 2.6) >= 4 && self.t - self.flips[0].0 < 0.9;

        for _ in 0..pressed.iter().filter(|p| **p).count() {
            self.presses.rotate_right(1);
            self.presses[0] = self.t;
        }
        let spamming = self.t - self.presses[SPAM - 1] < SPAM_TIME;

        if !holding || self.held == 0.0 {
            self.held_at = dot;
        }
        self.held = if holding { self.held + dt } else { 0.0 };
        let away = ((dot.0 - self.held_at.0).powi(2) + (dot.1 - self.held_at.1).powi(2)).sqrt();
        if holding && away > 0.9 {
            self.held_at.0 = f32::INFINITY; // đã rê đi thì coi là kéo tới khi nhả
        }

        let effort = smooth(2.5, 7.0, chase);
        // Chậm lại một nhịp thì chưa kịp lấy hơi, chuột dừng hẳn mới hồi sức nhanh
        let rest = if self.pace > 1.0 { 0.06 } else { 0.8 };
        self.fatigue = (self.fatigue + dt * if effort > 0.05 { effort / STAMINA } else { -rest }).clamp(0.0, 1.2);
        Signs { circling, shaking, stroking, spamming, dragging: holding && away > 0.9, worn_out: self.fatigue > 0.85 }
    }

    /// Đã phản ứng rồi thì tính lại từ đầu.
    pub fn forget(&mut self, m: Mood) {
        match m {
            Mood::Dizzy => self.wind = 0.0,
            Mood::Startled => self.flips = [(0.0, 0.0); 8],
            Mood::Angry => self.presses = [0.0; SPAM],
            Mood::Tired => self.fatigue = 0.0,
            Mood::Petted | Mood::Dragged => {}
        }
    }
}
