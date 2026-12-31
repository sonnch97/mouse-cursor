//! Vẽ mèo bằng CPU: hình khối là các viên con nhộng trộn mượt (SDF), dò tia trực giao.
//! Không cần GPU, không dùng ảnh có sẵn; mỗi khung chỉ vẽ một ô nhỏ quanh con mèo.
use crate::cam;
use crate::chuot;
use crate::hieu_ung;
use crate::math::*;
use crate::nguoi_may;
use crate::phu_thuy;
use crate::pose::{Pose, TAIL};

/// Góc camera nhìn xuống.
pub const PITCH: f32 = 0.47;
/// Cạnh cửa sổ tính theo đơn vị của mèo.
pub const VIEW: f32 = 3.2;
/// Vị trí chân mèo trong cửa sổ (tỉ lệ cạnh).
pub const FEET: (f32, f32) = (0.5, 0.66);

const TILE: usize = 8;

/// Nhân vật. Mèo và hồ ly cùng khung xương và động tác, khác hình khối và màu; quả cam nằm ở `cam.rs`,
/// phù thủy ở `phu_thuy.rs`, người máy ở `nguoi_may.rs`, chuột ở `chuot.rs`.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Skin {
    #[default]
    Cat,
    Fox,
    Orange,
    Witch,
    Robot,
    Mouse,
}

/// Số đuôi của hồ ly.
pub const FOX_TAILS: usize = 9;

impl Skin {
    pub const ALL: [Skin; 6] = [Skin::Cat, Skin::Fox, Skin::Orange, Skin::Witch, Skin::Robot, Skin::Mouse];

    /// Tên ghi trong tệp tuỳ chọn, cũng dùng cho các lệnh xem trước.
    pub fn key(self) -> &'static str {
        match self {
            Skin::Cat => "meo",
            Skin::Fox => "ho_ly",
            Skin::Orange => "qua_cam",
            Skin::Witch => "phu_thuy",
            Skin::Robot => "nguoi_may",
            Skin::Mouse => "chuot_hong",
        }
    }
    /// Tên trong menu Nhân vật, và tên gọi giữa câu.
    pub fn names(self) -> (&'static str, &'static str) {
        match self {
            Skin::Cat => ("Mèo đen", "mèo"),
            Skin::Fox => ("Hồ ly trắng", "hồ ly"),
            Skin::Orange => ("Quả cam", "quả cam"),
            Skin::Witch => ("Phù thủy nhỏ", "phù thủy"),
            Skin::Robot => ("Người máy", "người máy"),
            Skin::Mouse => ("Chuột hồng", "chuột hồng"),
        }
    }
    pub fn from_key(k: &str) -> Skin {
        Skin::ALL.into_iter().find(|s| s.key() == k).unwrap_or_default()
    }

    fn head_r(self, pose: &Pose) -> V3 {
        match self {
            Skin::Orange => cam::radii(pose),
            Skin::Witch => phu_thuy::radii(),
            Skin::Robot => nguoi_may::radii(),
            Skin::Mouse => chuot::radii(),
            Skin::Cat => v3(0.255, 0.240, 0.290),
            Skin::Fox => v3(0.245, 0.225, 0.275),
        }
    }
    /// Màu viền: trắng cho mèo đen, tím than cho hồ ly trắng, nâu cho quả cam, tím sẫm cho phù thủy, chàm cho người máy, đỏ mận cho chuột hồng, để nền nào cũng thấy.
    fn outline(self) -> ((f32, f32, f32), f32) {
        match self {
            Skin::Cat => ((0.96, 0.96, 0.97), 0.92),
            Skin::Fox => ((0.36, 0.31, 0.45), 0.85),
            Skin::Orange => ((0.38, 0.14, 0.03), 0.88),
            Skin::Witch => ((0.17, 0.10, 0.22), 0.90),
            Skin::Robot => ((0.15, 0.11, 0.28), 0.90),
            Skin::Mouse => ((0.42, 0.13, 0.26), 0.88),
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Face {
    /// 1 = mở to, 0 = nhắm.
    pub open: f32,
    /// 0 = con ngươi hẹp, 1 = tròn to.
    pub pupil: f32,
    /// Hướng liếc mắt (sang bên, lên trên), khoảng -1..1.
    pub look: (f32, f32),
    /// Quả cam: 1 = há miệng cười, 0 = mỉm cười.
    pub joy: f32,
    /// Mắt cong lên vì thích, khi đã nhắm.
    pub happy: f32,
    /// Mắt xoáy trôn ốc, kèm góc xoay.
    pub swirl: f32,
    pub turn: f32,
    /// Mí mắt xếch xuống vì bực; người đỏ lên.
    pub cross: f32,
    /// Há miệng thè lưỡi thở.
    pub pant: f32,
}

pub struct Scene<'a> {
    pub skin: Skin,
    pub pose: &'a Pose,
    pub yaw: f32,
    pub unit: f32,
    /// Phần lẻ pixel để chuyển động mượt.
    pub sub: (f32, f32),
    pub face: Face,
    pub alpha: f32,
    pub ticks: Option<Ticks>,
}

/// Vạch va chạm quanh chấm.
#[derive(Clone, Copy)]
pub struct Ticks {
    /// Vị trí chấm so với chân mèo (đơn vị mèo, y xuống).
    pub at: (f32, f32),
    /// Tiến độ 0..1.
    pub t: f32,
    /// Cú vồ: vạch toả đủ vòng và xa hơn.
    pub big: bool,
}

#[derive(Clone, Copy)]
struct Prim {
    a: V3,
    ba: V3,
    inv: f32,
    ra: f32,
    dr: f32,
    k: f32,
    /// 0 = khối con nhộng, n = khối bầu dục thứ n - 1.
    ell: u8,
    /// Chất liệu, phù thủy, người máy và chuột dùng để chọn màu.
    mat: u8,
    /// Vị trí dọc theo đuôi ở hai đầu khối, 0 nếu không phải đuôi.
    ma: f32,
    dm: f32,
}

#[derive(Default)]
pub struct Renderer {
    prims: Vec<Prim>,
    ells: Vec<Head>,
    pub size: usize,
    /// BGRA, alpha nhân sẵn, dòng trên cùng trước.
    pub buf: Vec<u32>,
}

/// Khối bầu dục có hướng: tâm, ba bán kính và ba trục. `round` < 0 thì là hình trụ
/// nằm dọc trục `s`, bán kính `r.x`, nửa dài `r.z`, mép bo `-round`.
#[derive(Clone, Copy)]
pub(crate) struct Head {
    pub r: V3,
    pub c: V3,
    pub f: V3,
    pub u: V3,
    pub s: V3,
    pub round: f32,
}

pub(crate) struct Cam {
    f: V3,
    s: V3,
    up: V3,
}
impl Cam {
    pub fn new(yaw: f32) -> Cam {
        let (sy, cy) = yaw.sin_cos();
        let (sp, cp) = PITCH.sin_cos();
        Cam {
            f: v3(cy, -sy * sp, sy * cp),
            s: v3(-sy, -cy * sp, cy * cp),
            up: v3(0.0, cp, sp),
        }
    }
    /// Hướng thẳng lên trời.
    pub fn up_axis(&self) -> V3 {
        self.up
    }
    pub fn dir(&self, p: V3) -> V3 {
        self.f * p.x + self.up * p.y + self.s * p.z
    }
}

/// Đổi điểm trên màn hình (đơn vị mèo, so với chân, y xuống) thành điểm trong hệ của mèo
/// nằm trên tia nhìn, ưu tiên mặt đất nếu với tới.
pub fn screen_to_reach(dx: f32, dy: f32, yaw: f32, shoulder: V3, reach: f32) -> V3 {
    let (sp, cp) = PITCH.sin_cos();
    let ground = v3(dx, 0.05, (dy + 0.05 * cp) / sp);
    let (sy, cy) = yaw.sin_cos();
    let local = |w: V3| v3(w.x * cy + w.z * sy, w.y, -w.x * sy + w.z * cy);
    let g = local(ground);
    let ray = local(v3(0.0, sp, cp)); // hướng về phía mắt nhìn
    let t = (shoulder - g).dot(ray).max(0.0);
    let near = g + ray * t;
    let far = (g - shoulder).len();
    let p = g.lerp(near, smooth(reach, reach * 1.8, far));
    let d = p - shoulder;
    let l = d.len();
    let mut q = if l > reach { shoulder + d * (reach / l) } else { p };
    q.y = q.y.max(0.05);
    q
}

/// Đổi hướng trên màn hình (đơn vị mèo, y xuống) thành hướng trên mặt đất (x phải, z về phía người xem)
/// kèm khoảng cách trên mặt đất.
pub fn ground_dir(dx: f32, dy: f32) -> (f32, f32, f32) {
    let z = dy / PITCH.sin();
    let l = (dx * dx + z * z).sqrt().max(1e-3);
    (dx / l, z / l, l)
}

/// Chỗ giơ chân (so với ngực) sao cho nhìn từ hướng nào cũng thấy bàn chân ló ra khỏi thân đen.
/// `side` = 1 là chân phải, -1 là chân trái.
pub fn wave_point(yaw: f32, side: f32) -> V3 {
    let (sp, cp) = PITCH.sin_cos();
    let (sy, cy) = yaw.sin_cos();
    // Đầu và mông trên màn hình (so với ngực, y lên) lúc mèo nhổm người
    let head = (0.23 * cy, 0.38 * cp - 0.23 * sy * sp);
    let rump = (-0.40 * cy, -0.25 * cp + 0.40 * sy * sp);
    let mut best = (f32::MIN, v3(0.40, 0.10, 0.20 * side));
    // Thử các góc xoè (gần thẳng trước mặt tới gần ngang vai) và độ cao, chọn chỗ thoáng nhất
    for i in 0..12 {
        let spread = 0.26 + i as f32 * 0.1;
        let (sa, ca) = (yaw + side * spread).sin_cos();
        let u = 0.45 * ca;
        for j in 0..7 {
            let v = j as f32 * 0.08;
            let y = (v + 0.45 * sa * sp) / cp;
            let from_head = ((u - head.0).powi(2) + (v - head.1).powi(2)).sqrt() - 0.27;
            let k = clamp01((u * rump.0 + v * rump.1) / (rump.0 * rump.0 + rump.1 * rump.1));
            let from_body = ((u - rump.0 * k).powi(2) + (v - rump.1 * k).powi(2)).sqrt() - 0.20;
            let too_long = ((0.45f32 * 0.45 + y * y).sqrt() - 0.74).max(0.0);
            let score = from_head.min(from_body).min(0.15) - 0.05 * (v - 0.16).abs() - 2.0 * too_long;
            if score > best.0 {
                best = (score, v3(0.45 * spread.cos(), y, 0.45 * spread.sin() * side));
            }
        }
    }
    best.1
}

impl Renderer {
    pub fn window_size(unit: f32) -> usize {
        ((unit * VIEW).ceil() as usize + 3) & !3
    }

    /// Khối bầu dục. Khối đầu tiên của mỗi nhân vật phải là cái đầu.
    pub(crate) fn blob(&mut self, e: &Head, k: f32) {
        self.ells.push(*e);
        let ra = e.r.x.max(e.r.y).max(e.r.z);
        self.prims.push(Prim { a: e.c, ba: v3(0.0, 0.0, 0.0), inv: 0.0, ra, dr: 0.0, k, ell: self.ells.len() as u8, mat: 0, ma: 0.0, dm: 0.0 });
    }

    /// Gán chất liệu cho các khối thêm từ `from` trở đi, trả về số khối hiện có.
    pub(crate) fn paint(&mut self, from: usize, mat: u8) -> usize {
        for p in &mut self.prims[from..] {
            p.mat = mat;
        }
        self.prims.len()
    }

    pub(crate) fn cap(&mut self, a: V3, b: V3, ra: f32, rb: f32, k: f32) {
        let ba = b - a;
        self.prims.push(Prim { a, ba, inv: 1.0 / ba.dot(ba).max(1e-5), ra, dr: rb - ra, k, ell: 0, mat: 0, ma: 0.0, dm: 0.0 });
    }

    fn build(&mut self, skin: Skin, pose: &Pose, cam: &Cam) {
        self.prims.clear();
        self.ells.clear();
        let c = |p: V3| cam.dir(p);
        let hs = pose.head_f.cross(pose.head_u);
        let head = Head { r: skin.head_r(pose), c: c(pose.head), f: c(pose.head_f), u: c(pose.head_u), s: c(hs), round: 0.0 };
        match skin {
            Skin::Cat => {}
            Skin::Fox => {
                return self.build_fox(pose, cam, &head);
            }
            Skin::Orange => {
                return cam::build(self, pose, cam, &head);
            }
            Skin::Witch => {
                return phu_thuy::build(self, pose, cam, &head);
            }
            Skin::Robot => {
                return nguoi_may::build(self, pose, cam, &head);
            }
            Skin::Mouse => {
                return chuot::build(self, pose, cam, &head);
            }
        }
        // Thân
        self.cap(c(pose.pelvis), c(pose.mid), pose.r_pelvis, pose.r_mid, 0.05);
        self.cap(c(pose.mid), c(pose.chest), pose.r_mid, pose.r_chest, 0.10);
        self.cap(c(pose.chest), head.c, pose.r_chest * 0.82, 0.13, 0.08);
        // Chân
        for (i, l) in pose.legs.iter().enumerate() {
            let hip = c(l.hip);
            let foot = c(l.foot);
            let rf = if i < 2 { 0.063 } else { 0.066 };
            self.cap(hip, foot, l.r, rf, 0.055);
            // Bàn chân nhô ra trước một chút
            let toe = c(l.foot + v3(0.055, -0.004, 0.0));
            self.cap(foot, toe, rf, rf * 0.98, 0.03);
        }
        // Đuôi
        let at = |i: i32| pose.tail[i.clamp(0, TAIL as i32 - 1) as usize];
        let mut prev = c(pose.tail[0]);
        for j in 1..=(TAIL - 1) * 2 {
            let i = (j as i32 - 1) / 2;
            // Điểm giữa theo đường cong Catmull-Rom cho đuôi mềm
            let p = if j % 2 == 0 {
                at(i + 1)
            } else {
                (at(i) + at(i + 1)) * 0.5625 - (at(i - 1) + at(i + 2)) * 0.0625
            };
            let p = c(p);
            let r = |j: usize| {
                let k = j as f32 / ((TAIL - 1) * 2) as f32;
                lerp(0.054, 0.034, k) * (1.0 + pose.squash * (0.4 + 1.3 * k)) // sợ thì đuôi xù
            };
            self.cap(prev, p, r(j - 1), r(j), if j == 1 { 0.06 } else { 0.006 });
            prev = p;
        }
        // Đầu
        self.blob(&head, 0.07);
        // Mõm
        let m0 = head.c + head.f * 0.13 - head.u * 0.075;
        self.cap(m0, m0 + head.f * 0.05, 0.125, 0.10, 0.07);
        // Tai
        for side in [-1.0f32, 1.0] {
            let back = pose.ears_back;
            let root = head.c + head.u * 0.135 + head.s * (0.145 * side) - head.f * (0.01 + 0.05 * back);
            let tip = head.c + head.u * (0.415 - 0.10 * back) + head.s * ((0.205 + 0.05 * back) * side) - head.f * (0.03 + 0.17 * back);
            self.cap(root, tip, 0.118, 0.014, 0.035);
        }
    }

    fn build_fox(&mut self, pose: &Pose, cam: &Cam, head: &Head) {
        let c = |p: V3| cam.dir(p);
        // Chùm đuôi xoè hình quạt, đuôi giữa dài nhất
        let axis = c(pose.fan_axis.norm());
        let across = c(v3(0.0, 0.0, 1.0));
        let turn = |d: V3, a: V3, ang: f32| {
            // Quay quanh trục a (công thức Rodrigues)
            let (sn, cs) = ang.sin_cos();
            d * cs + a.cross(d) * sn + a * (a.dot(d) * (1.0 - cs))
        };
        let root = c(pose.brush[0]);
        let prof = [0.036, 0.060, 0.086, 0.104, 0.090, 0.016];
        for i in 0..FOX_TAILS {
            let side = i as f32 / (FOX_TAILS - 1) as f32 * 2.0 - 1.0;
            let size = 1.0 - 0.15 * side * side;
            let mut prev = root;
            for k in 1..TAIL {
                let along = k as f32 / (TAIL - 1) as f32;
                let d = c(pose.brush[k] - pose.brush[0]) * size;
                // Đuôi ngoài ngả ra sau để nhìn ngang vẫn thấy chùm đuôi, càng gần chóp càng cong ra
                let d = turn(d, across, (0.62 * side * side - 0.14) * pose.fan * (pose.fan_axis.x.abs()).min(1.0));
                let q = root + turn(d, axis, side * pose.fan * (0.72 + 0.36 * along));
                self.cap(prev, q, prof[k - 1], prof[k], if k == 1 { 0.05 } else { 0.010 });
                let p = self.prims.last_mut().unwrap();
                p.ma = (k - 1) as f32 / (TAIL - 1) as f32;
                p.dm = 1.0 / (TAIL - 1) as f32;
                prev = q;
            }
        }
        // Thân thon hơn mèo, có ngực xù
        self.cap(c(pose.pelvis), c(pose.mid), pose.r_pelvis * 0.92, pose.r_mid * 0.90, 0.05);
        self.cap(c(pose.mid), c(pose.chest), pose.r_mid * 0.90, pose.r_chest * 0.96, 0.10);
        self.cap(c(pose.chest), head.c, pose.r_chest * 0.84, 0.13, 0.08);
        for (i, l) in pose.legs.iter().enumerate() {
            let rf = if i < 2 { 0.056 } else { 0.060 };
            self.cap(c(l.hip), c(l.foot), l.r * 0.92, rf, 0.055);
            self.cap(c(l.foot), c(l.foot + v3(0.055, -0.006, 0.0)), rf, rf * 0.96, 0.03);
        }
        // Đầu, mõm nhọn, má xù, tai to
        self.blob(head, 0.07);
        let m0 = head.c + head.f * 0.13 - head.u * 0.075;
        self.cap(m0, m0 + head.f * 0.20 - head.u * 0.030, 0.125, 0.046, 0.06);
        let back = pose.ears_back;
        for side in [-1.0f32, 1.0] {
            let cheek = head.c - head.f * 0.01 - head.u * 0.07 + head.s * (0.14 * side);
            self.cap(cheek, cheek - head.f * 0.05 - head.u * 0.085 + head.s * (0.185 * side), 0.135, 0.018, 0.04);
            let root = head.c + head.u * 0.125 + head.s * (0.150 * side) - head.f * (0.01 + 0.05 * back);
            let tip = head.c + head.u * (0.500 - 0.13 * back) + head.s * ((0.225 + 0.06 * back) * side) - head.f * (0.03 + 0.21 * back);
            self.cap(root, tip, 0.122, 0.010, 0.035);
        }
    }

    /// Vị trí dọc theo đuôi tại điểm trên bề mặt (0 = thân, 1 = chóp đuôi), trộn mượt giữa các khối.
    #[inline(always)]
    fn along_tail(prims: &[Prim], list: &[u8], x: F4, y: F4, z: F4) -> F4 {
        let (mut d, mut m) = (F4::s(1e3), F4::s(0.0));
        for &i in list {
            let p = &prims[i as usize];
            let (px, py, pz) = (x - F4::s(p.a.x), y - F4::s(p.a.y), z - F4::s(p.a.z));
            let h = ((px * F4::s(p.ba.x) + py * F4::s(p.ba.y) + pz * F4::s(p.ba.z)) * F4::s(p.inv)).max(F4::s(0.0)).min(F4::s(1.0));
            let (qx, qy, qz) = (px - h * F4::s(p.ba.x), py - h * F4::s(p.ba.y), pz - h * F4::s(p.ba.z));
            let e = (qx * qx + qy * qy + qz * qz).sqrt() - F4::s(p.ra) - h * F4::s(p.dr);
            let t = (F4::s(0.5) + (d - e) * F4::s(0.5 / 0.012)).max(F4::s(0.0)).min(F4::s(1.0));
            m = m + (F4::s(p.ma) + h * F4::s(p.dm) - m) * t;
            d = d.min(e);
        }
        m
    }

    /// Hai chất liệu gần bề mặt nhất ở mỗi điểm, kèm tỉ lệ pha chất liệu thứ hai để ranh giới không răng cưa.
    fn nearest(prims: &[Prim], list: &[u8], ells: &[Head], x: F4, y: F4, z: F4, inv: f32) -> [(u8, u8, f32); 4] {
        let mut d = [[1e3f32; 10]; 4];
        for &i in list {
            let p = &prims[i as usize];
            let e = Self::dist(p, ells, x, y, z).arr();
            for k in 0..4 {
                let m = &mut d[k][p.mat as usize];
                *m = m.min(e[k]);
            }
        }
        d.map(|d| {
            let (mut a, mut b) = (0, 1);
            if d[b] < d[a] {
                (a, b) = (b, a);
            }
            for m in 2..d.len() {
                if d[m] < d[a] {
                    (a, b) = (m, a);
                } else if d[m] < d[b] {
                    b = m;
                }
            }
            (a as u8, b as u8, clamp01(0.5 - (d[b] - d[a]) / (1.6 * inv)))
        })
    }

    /// Khoảng cách từ bốn điểm tới một khối.
    #[inline(always)]
    fn dist(p: &Prim, ells: &[Head], x: F4, y: F4, z: F4) -> F4 {
        let (px, py, pz) = (x - F4::s(p.a.x), y - F4::s(p.a.y), z - F4::s(p.a.z));
        if p.ell > 0 {
            let head = &ells[p.ell as usize - 1];
            if head.round < 0.0 {
                let along = |v: V3| px * F4::s(v.x) + py * F4::s(v.y) + pz * F4::s(v.z);
                let (a, b, c) = (along(head.f), along(head.u), along(head.s));
                let o = F4::s(0.0);
                let out = (a * a + b * b).sqrt() - F4::s(head.r.x + head.round);
                let end = c.abs() - F4::s(head.r.z + head.round);
                let (oo, oe) = (out.max(o), end.max(o));
                return (oo * oo + oe * oe).sqrt() + out.max(end).min(o) + F4::s(head.round);
            }
            if head.r.y < head.r.x * 0.25 {
                // Dẹt như vành mũ: đĩa bo mép, công thức bầu dục gần đúng sẽ sai nhiều
                let along = |v: V3| px * F4::s(v.x) + py * F4::s(v.y) + pz * F4::s(v.z);
                let (a, b, c) = (along(head.f), along(head.u), along(head.s));
                let out = ((a * a + c * c).sqrt() - F4::s(head.r.x - head.r.y)).max(F4::s(0.0));
                return (out * out + b * b).sqrt() - F4::s(head.r.y);
            }
            let dotv = |v: V3, r: f32| (px * F4::s(v.x) + py * F4::s(v.y) + pz * F4::s(v.z)) * F4::s(1.0 / r);
            let (a, b, c) = (dotv(head.f, head.r.x), dotv(head.u, head.r.y), dotv(head.s, head.r.z));
            let k0 = (a * a + b * b + c * c).sqrt();
            let (a1, b1, c1) = (a * F4::s(1.0 / head.r.x), b * F4::s(1.0 / head.r.y), c * F4::s(1.0 / head.r.z));
            let k1 = (a1 * a1 + b1 * b1 + c1 * c1 + F4::s(1e-6)).sqrt();
            k0 * (k0 - F4::s(1.0)) * k1.recip()
        } else {
            let h = ((px * F4::s(p.ba.x) + py * F4::s(p.ba.y) + pz * F4::s(p.ba.z)) * F4::s(p.inv))
                .max(F4::s(0.0))
                .min(F4::s(1.0));
            let (qx, qy, qz) = (px - h * F4::s(p.ba.x), py - h * F4::s(p.ba.y), pz - h * F4::s(p.ba.z));
            (qx * qx + qy * qy + qz * qz).sqrt() - F4::s(p.ra) - h * F4::s(p.dr)
        }
    }

    /// Chọn các khối đủ gần bốn điểm để còn ảnh hưởng tới pháp tuyến và độ khuất quanh đó.
    #[inline(always)]
    fn around(prims: &[Prim], list: &[u8], ells: &[Head], x: F4, y: F4, z: F4, out: &mut [u8; 96]) -> usize {
        let mut n = 0;
        for &i in list {
            let p = &prims[i as usize];
            let e = Self::dist(p, ells, x, y, z).arr();
            if e[0].min(e[1]).min(e[2]).min(e[3]) < 0.18 + p.k {
                out[n] = i;
                n += 1;
            }
        }
        n
    }

    #[inline(always)]
    fn map(prims: &[Prim], list: &[u8], ells: &[Head], x: F4, y: F4, z: F4) -> F4 {
        let mut d = F4::s(1e3);
        for &i in list {
            let p = &prims[i as usize];
            let e = Self::dist(p, ells, x, y, z);
            // Hợp mượt
            let h = (F4::s(p.k) - (d - e).abs()).max(F4::s(0.0));
            d = d.min(e) - h * h * F4::s(0.25 / p.k);
        }
        d
    }

    pub fn render(&mut self, sc: &Scene) {
        let size = Self::window_size(sc.unit);
        self.size = size;
        self.buf.clear();
        self.buf.resize(size * size, 0);
        if sc.alpha < 0.004 {
            return;
        }
        let cam = Cam::new(sc.yaw);
        self.build(sc.skin, sc.pose, &cam);
        let ox = size as f32 * FEET.0 + sc.sub.0;
        let oy = size as f32 * FEET.1 + sc.sub.1;
        let inv = 1.0 / sc.unit;
        self.shadow(sc, ox, oy);
        if sc.skin == Skin::Witch {
            phu_thuy::stars(&mut self.buf, size, sc, ox, oy, false);
        }
        if sc.skin == Skin::Robot {
            hieu_ung::radio(&mut self.buf, size, sc, ox, oy, false);
        }
        hieu_ung::draw(&mut self.buf, size, sc, ox, oy, false);

        let line = 1.25 * (sc.unit / 48.0).max(0.9).sqrt(); // viền trắng, pixel
        let reach = (line + 1.5) * inv;
        let mut list = [0u8; 96];
        let all: Vec<u8> = (0..self.prims.len() as u8).collect();
        for ty in (0..size).step_by(TILE) {
            for tx in (0..size).step_by(TILE) {
                let cx = (tx as f32 + TILE as f32 * 0.5 - ox) * inv;
                let cy = -(ty as f32 + TILE as f32 * 0.5 - oy) * inv;
                let half = TILE as f32 * 0.7072 * inv;
                let (n, near, far) = Self::cull(&self.prims, &all, cx, cy, half + reach, &mut list);
                if n > 0 {
                    self.tile(sc, &list[..n], tx, ty, near + 0.03, far, ox, oy, line);
                }
            }
        }
        if sc.skin == Skin::Witch {
            phu_thuy::stars(&mut self.buf, size, sc, ox, oy, true);
        }
        if sc.skin == Skin::Robot {
            hieu_ung::radio(&mut self.buf, size, sc, ox, oy, true);
        }
        if sc.skin == Skin::Mouse {
            hieu_ung::whiskers(&mut self.buf, size, sc, ox, oy);
        }
        hieu_ung::draw(&mut self.buf, size, sc, ox, oy, true);
        if let Some(k) = sc.ticks {
            let (x, y) = (ox + k.at.0 * sc.unit, oy + k.at.1 * sc.unit);
            match sc.skin {
                Skin::Cat | Skin::Fox => self.ticks(sc, x, y, k, line),
                Skin::Orange => cam::juice(&mut self.buf, size, sc.unit, x, y, k),
                Skin::Witch => phu_thuy::burst(&mut self.buf, size, sc.unit, x, y, k),
                Skin::Robot => hieu_ung::zap(&mut self.buf, size, sc.unit, x, y, k),
                Skin::Mouse => hieu_ung::crumbs(&mut self.buf, size, sc.unit, x, y, k),
            }
        }
        if sc.alpha < 0.996 {
            let a = (sc.alpha * 256.0) as u32;
            for p in self.buf.iter_mut() {
                let rb = (((*p & 0x00ff00ff) * a) >> 8) & 0x00ff00ff;
                let ag = (((*p >> 8) & 0x00ff00ff) * a) & 0xff00ff00;
                *p = rb | ag;
            }
        }
    }

    /// Lọc các khối có thể chạm tới hình tròn bán kính `r` quanh (cx, cy) trên màn hình;
    /// trả về số khối và khoảng độ sâu của chúng.
    fn cull(prims: &[Prim], from: &[u8], cx: f32, cy: f32, r: f32, out: &mut [u8; 96]) -> (usize, f32, f32) {
        let mut n = 0;
        let (mut near, mut far) = (-1e3f32, 1e3f32);
        for &i in from {
            let p = &prims[i as usize];
            let (qx, qy) = (cx - p.a.x, cy - p.a.y);
            let l2 = p.ba.x * p.ba.x + p.ba.y * p.ba.y;
            let h = if l2 > 1e-6 { clamp01((qx * p.ba.x + qy * p.ba.y) / l2) } else { 0.0 };
            let (ex, ey) = (qx - p.ba.x * h, qy - p.ba.y * h);
            let fat = p.ra.max(p.ra + p.dr);
            let lim = fat + r + p.k;
            if ex * ex + ey * ey < lim * lim {
                out[n] = i;
                n += 1;
                near = near.max(p.a.z.max(p.a.z + p.ba.z) + fat);
                far = far.min(p.a.z.min(p.a.z + p.ba.z) - fat);
            }
        }
        (n, near, far)
    }

    #[allow(clippy::too_many_arguments)]
    fn tile(&mut self, sc: &Scene, list: &[u8], tx: usize, ty: usize, near: f32, far: f32, ox: f32, oy: f32, line: f32) {
        let inv = 1.0 / sc.unit;
        let edge = sc.skin.outline();
        let cam = Cam::new(sc.yaw);
        let prims = &self.prims;
        let ells = &self.ells[..];
        let head = &ells[0];
        let size = self.size;
        // Dò trước bằng 4 tia to cho 4 ô con 4x4: bỏ qua ô trống và khoảng không trước mặt
        let sub = 2.9 * inv;
        let sx = |i: usize| (tx as f32 + 2.0 + 4.0 * (i % 2) as f32 - ox) * inv;
        let sy = |i: usize| -(ty as f32 + 2.0 + 4.0 * (i / 2) as f32 - oy) * inv;
        let cu = F4::new([sx(0), sx(1), sx(2), sx(3)]);
        let cv = F4::new([sy(0), sy(1), sy(2), sy(3)]);
        let mut start = [near; 4];
        let mut empty = [true; 4];
        let mut going = [true; 4];
        for _ in 0..24 {
            let d = Self::map(prims, list, ells, cu, cv, F4::new(start)).arr();
            let mut any = false;
            for i in 0..4 {
                if going[i] {
                    if d[i] < sub + (line + 1.0) * inv {
                        empty[i] = false;
                    }
                    if d[i] < sub * 1.15 || start[i] < far {
                        going[i] = false;
                    } else {
                        start[i] -= (d[i] - sub) * 0.92;
                        any = true;
                    }
                }
            }
            if !any {
                break;
            }
        }
        for i in 0..4 {
            empty[i] &= !going[i];
        }
        let mut mine = [0u8; 96];
        for q in 0..4 {
            if empty[q] {
                continue;
            }
            let (n, near, far) = Self::cull(prims, list, sx(q), sy(q), sub + (line + 1.0) * inv, &mut mine);
            if n == 0 {
                continue;
            }
            let list = &mine[..n];
            let near = start[q].min(near + 0.03);
            let x0 = tx + (q % 2) * 4;
            for y in (ty + (q / 2) * 4)..(ty + (q / 2) * 4 + 4) {
                let v = -(y as f32 + 0.5 - oy) * inv;
                let u = |i: usize| (x0 as f32 + i as f32 + 0.5 - ox) * inv;
                let fx = F4::new([u(0), u(1), u(2), u(3)]);
                let fy = F4::s(v);
                let mut w = [near; 4];
                let mut best = [1e3f32; 4];
                let mut bw = [near; 4];
                let mut live = [true; 4];
                let small = sc.unit < 40.0; // cỡ biểu tượng: bước nhỏ lại cho viền đều
                let hit = -0.55 * inv; // đi sâu vào nửa pixel để mép khử răng cưa đúng
                for step in 0..40 {
                    // Tia lướt sát mép cần bước dài dần, nếu không sẽ hết lượt trước khi qua khỏi đầu
                    let least = inv * if small { 0.4 } else if step < 8 { 1.1 } else if step < 16 { 2.0 } else { 5.0 };
                    let d = Self::map(prims, list, ells, fx, fy, F4::new(w)).arr();
                    let mut any = false;
                    for i in 0..4 {
                        if live[i] {
                            if d[i] < best[i] {
                                best[i] = d[i];
                                bw[i] = w[i];
                            }
                            if d[i] < hit || w[i] < far {
                                live[i] = false;
                            } else {
                                w[i] -= (d[i] * 0.92).max(least);
                                any = true;
                            }
                        }
                    }
                    if !any {
                        break;
                    }
                }
                let cover = |i: usize| clamp01(0.5 - best[i] * sc.unit);
                let outer = |i: usize| clamp01(0.5 + line - best[i] * sc.unit);
                if !(0..4).any(|i| outer(i) > 0.0) {
                    continue;
                }
                let bwf = F4::new(bw);
                let fox = sc.skin == Skin::Fox;
                let need = (0..4).any(|i| cover(i) > 0.0);
                let mut close = [0u8; 96];
                let list = if need {
                    let n = Self::around(prims, list, ells, fx, fy, bwf, &mut close);
                    &close[..n]
                } else {
                    list
                };
                let (nx, ny, nz, ao) = if need {
                    let e = 0.010;
                    let d0 = F4::new(best);
                    let (ze, e4) = (F4::s(0.0), F4::s(e));
                    let m = |ax: F4, ay: F4, az: F4| Self::map(prims, list, ells, fx + ax, fy + ay, bwf + az) - d0;
                    let (nx, ny, nz) = (m(e4, ze, ze), m(ze, e4, ze), m(ze, ze, e4));
                    let l = (nx * nx + ny * ny + nz * nz + F4::s(1e-12)).sqrt().recip();
                    let (nx, ny, nz) = (nx * l, ny * l, nz * l);
                    let s = F4::s(0.09);
                    let ao = Self::map(prims, list, ells, fx + nx * s, fy + ny * s, bwf + nz * s) * F4::s(1.0 / 0.09);
                    (nx.arr(), ny.arr(), nz.arr(), ao.arr())
                } else {
                    ([0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4])
                };
                let tail = if fox && need { Self::along_tail(prims, list, fx, fy, bwf).arr() } else { [0.0; 4] };
                let near_mat = if matches!(sc.skin, Skin::Witch | Skin::Robot | Skin::Mouse) && need { Self::nearest(prims, list, ells, fx, fy, bwf, inv) } else { [(0, 0, 0.0); 4] };
                for i in 0..4 {
                    let o = outer(i);
                    if o <= 0.0 {
                        continue;
                    }
                    let c = cover(i);
                    let idx = y * size + x0 + i;
                    // Viền mảnh để nhân vật rõ trên mọi nền
                    let mut px = over(self.buf[idx], edge.0, o * edge.1 * (1.0 - c));
                    if c > 0.0 {
                        let n = v3(nx[i], ny[i], nz[i]);
                        // Tia đã đi quá mặt ngoài một chút, lùi lại cho hoa văn mịn
                        let p = v3(u(i), v, bw[i] + (-best[i]).max(0.0) / n.z.max(0.35));
                        let col = match sc.skin {
                            Skin::Cat => shade(sc, head, p, n, clamp01(ao[i]), inv),
                            Skin::Fox => shade_fox(sc, head, p, n, clamp01(ao[i]), tail[i], inv),
                            Skin::Orange => cam::shade(sc, head, p, n, clamp01(ao[i]), inv),
                            Skin::Witch => phu_thuy::shade(sc, head, p, n, clamp01(ao[i]), inv, near_mat[i].0, near_mat[i].1, near_mat[i].2),
                            Skin::Mouse => chuot::shade(sc, head, &cam, p, n, clamp01(ao[i]), inv, near_mat[i].0, near_mat[i].1, near_mat[i].2),
                            Skin::Robot => nguoi_may::shade(sc, ells, p, n, clamp01(ao[i]), inv, near_mat[i].0, near_mat[i].1, near_mat[i].2),
                        };
                        px = over(px, col, c);
                    }
                    self.buf[idx] = px;
                }
            }
        }
    }

    fn shadow(&mut self, sc: &Scene, ox: f32, oy: f32) {
        let (sy, cy) = sc.yaw.sin_cos();
        let sp = PITCH.sin();
        let g = |p: V3| (p.x * cy - p.z * sy + 0.05, p.x * sy + p.z * cy + 0.02);
        let p = sc.pose;
        let caps = [
            (g(p.pelvis), g(p.chest), p.r_pelvis * 0.95, (p.pelvis.y + p.chest.y) * 0.5),
            (g(p.head), g(p.head), 0.17, p.head.y * 0.75),
            (g(p.legs[0].foot), g(p.legs[1].foot), 0.06, (p.legs[0].foot.y + p.legs[1].foot.y) * 1.2),
            (g(p.legs[2].foot), g(p.legs[3].foot), 0.06, (p.legs[2].foot.y + p.legs[3].foot.y) * 1.2),
        ];
        let inv = 1.0 / sc.unit;
        let size = self.size as i32;
        let y0 = (oy - 0.85 * sp * sc.unit).floor().max(0.0) as i32;
        let y1 = ((oy + 0.95 * sp * sc.unit).ceil() as i32).min(size);
        let x0 = (ox - 1.0 * sc.unit).floor().max(0.0) as i32;
        let x1 = ((ox + 1.05 * sc.unit).ceil() as i32).min(size);
        for y in y0..y1 {
            let gz = (y as f32 + 0.5 - oy) * inv / sp;
            for x in x0..x1 {
                let gx = (x as f32 + 0.5 - ox) * inv;
                let mut keep = 1.0f32;
                for (a, b, r, h) in caps.iter() {
                    let (bx, bz) = (b.0 - a.0, b.1 - a.1);
                    let (qx, qz) = (gx - a.0, gz - a.1);
                    let t = clamp01((qx * bx + qz * bz) / (bx * bx + bz * bz).max(1e-5));
                    let (ex, ez) = (qx - bx * t, qz - bz * t);
                    let blur = 0.11 + 0.16 * h.max(0.0);
                    let d = (ex * ex + ez * ez).sqrt() - r;
                    if d < blur {
                        let s = clamp01((blur - d) / (2.0 * blur));
                        keep *= 1.0 - 0.20 * s * s * (3.0 - 2.0 * s) / (1.0 + 1.3 * h.max(0.0));
                    }
                }
                if keep < 0.997 {
                    let a = ((1.0 - keep) * 255.0 + 0.5) as u32;
                    self.buf[(y * size + x) as usize] = a << 24;
                }
            }
        }
    }

    /// Vài vạch ngắn toả ra phía xa mèo khi mèo đập chân cạnh chấm.
    fn ticks(&mut self, sc: &Scene, cx: f32, cy: f32, k: Ticks, line: f32) {
        let (u, t) = (sc.unit, k.t);
        let away = k.at.1.atan2(k.at.0);
        let more = if k.big { 1.35 } else { 1.0 };
        let grow = 1.0 - (1.0 - t) * (1.0 - t);
        let r0 = u * (0.15 + 0.09 * grow) * more;
        let r1 = r0 + u * 0.085 * (1.0 - 0.6 * t) * more;
        let half = (u * 0.016).max(0.7);
        let bound = r1 + half + line + 1.0;
        let size = self.size as i32;
        // Chấm chạy ra gần mép cửa sổ thì vạch mờ dần, không bị cắt ngang
        let room = cx.min(cy).min(size as f32 - cx).min(size as f32 - cy) - bound;
        let fade = (1.0 - smooth(0.55, 1.0, t)) * clamp01(room / (u * 0.12));
        if fade <= 0.0 {
            return;
        }
        let n = if k.big { 9 } else { 5 };
        let segs: Vec<(f32, f32)> = (0..n).map(|i| (away + (i - n / 2) as f32 * 0.66).sin_cos()).collect();
        for y in (cy - bound).floor().max(0.0) as i32..((cy + bound).ceil() as i32).min(size) {
            for x in (cx - bound).floor().max(0.0) as i32..((cx + bound).ceil() as i32).min(size) {
                let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let mut d = 1e3f32;
                for (s, c) in &segs {
                    let h = (px * c + py * s).clamp(r0, r1);
                    d = d.min(((px - c * h).powi(2) + (py - s * h).powi(2)).sqrt());
                }
                d -= half;
                let o = clamp01(0.5 + line * 0.8 - d);
                if o > 0.0 {
                    let i = (y * size + x) as usize;
                    // Vạch nằm sau con mèo
                    let k = fade * clamp01(1.6 - (self.buf[i] >> 24) as f32 / 140.0);
                    let c = clamp01(0.5 - d);
                    let p = over(self.buf[i], (0.96, 0.96, 0.97), o * 0.85 * k * (1.0 - c));
                    self.buf[i] = over(p, (0.13, 0.13, 0.15), c * k);
                }
            }
        }
    }
}

/// Chồng màu (r,g,b 0..1) với độ phủ `a` lên pixel BGRA đã nhân alpha.
pub(crate) fn over(dst: u32, c: (f32, f32, f32), a: f32) -> u32 {
    if a <= 0.0 {
        return dst;
    }
    let k = 1.0 - a;
    let ch = |shift: u32, v: f32| {
        let d = ((dst >> shift) & 255) as f32;
        (((d * k + v.min(1.0) * a * 255.0) + 0.5) as u32).min(255) << shift
    };
    ch(24, 1.0) | ch(16, c.0) | ch(8, c.1) | ch(0, c.2)
}

fn mix(a: (f32, f32, f32), b: (f32, f32, f32), t: f32) -> (f32, f32, f32) {
    (lerp(a.0, b.0, t), lerp(a.1, b.1, t), lerp(a.2, b.2, t))
}

/// Màu tại một điểm trên bề mặt: lông đen ánh lạnh, mắt hổ phách, mũi và lòng tai hồng xám.
fn shade(sc: &Scene, head: &Head, p: V3, n: V3, ao: f32, inv: f32) -> (f32, f32, f32) {
    let l = v3(-0.42, 0.78, 0.46);
    let dif = n.dot(l).max(0.0);
    let rim = (1.0 - n.z.max(0.0)).powi(3) * (0.45 + 0.55 * n.y.max(0.0));
    let h = v3(-0.246, 0.457, 0.855); // nửa đường giữa đèn và mắt nhìn
    let spec = n.dot(h).max(0.0).powi(14);
    let k = 0.35 + 0.65 * ao;
    let mut c = (
        (0.050 + 0.075 * dif + 0.10 * spec + 0.13 * rim) * k,
        (0.050 + 0.078 * dif + 0.105 * spec + 0.14 * rim) * k,
        (0.062 + 0.095 * dif + 0.125 * spec + 0.17 * rim) * k,
    );

    // Điểm này có nằm trên đầu không?
    let q = p - head.c;
    let loc = v3(q.dot(head.f), q.dot(head.u), q.dot(head.s));
    let e = v3(loc.x / head.r.x, loc.y / head.r.y, loc.z / head.r.z);
    let el = e.len();
    if el > 1.9 {
        return c;
    }
    let side = if loc.z >= 0.0 { 1.0 } else { -1.0 };

    // Lòng tai
    if loc.y > 0.19 {
        let nf = n.dot(head.f);
        let t = clamp01((loc.y - 0.19) / 0.20);
        let axis = lerp(0.150, 0.200, t);
        let w = lerp(0.070, 0.012, t);
        let m = clamp01((w - (loc.z.abs() - axis).abs()) / (1.2 * inv) + 0.5) * smooth(0.25, 0.6, nf) * smooth(0.19, 0.24, loc.y);
        c = mix(c, (0.40, 0.27, 0.29), m * 0.75);
        return c;
    }

    // Mắt: hình tròn vẽ trên mặt cầu của đầu
    if el < 1.18 && loc.x > 0.0 {
        let dir = e * (1.0 / el);
        let eye = v3(0.838, 0.085, 0.54 * side);
        let eu = v3(-0.085, 0.995, -0.045 * side).norm();
        let es = v3(-0.54 * side, 0.0, 0.838).norm();
        let dv = dir - eye.norm();
        let (ex, ey) = (dv.dot(es) * head.r.z, dv.dot(eu) * head.r.y);
        let r = 0.098;
        let open = sc.face.open;
        let aa = inv * 0.9;
        let d = (ex * ex + ey * ey * 0.92).sqrt();
        // Mí mắt: mí trên hạ xuống, mí dưới nâng nhẹ
        let f = &sc.face;
        let bow = lerp(-2.0, 5.5, f.happy); // nhắm mắt ngủ cong xuống, nhắm mắt cười cong lên
        let lift = 0.034 * f.happy;
        let top = lerp(-0.012 + lift * 1.35, r * 1.1, open) - ex * ex * lerp(bow, 1.2, open) - f.cross * (0.058 - ex * side * 0.75).max(0.0);
        let bot = lerp(-0.024 + lift, -r * 1.1, open) - ex * ex * lerp(bow, 0.0, open);
        let lid = clamp01((top - ey) / aa + 0.5) * clamp01((ey - bot) / aa + 0.5);
        let m = clamp01((r - d) / aa + 0.5) * smooth(0.02, 0.30, n.z) * if open < 0.12 { lid * lerp(0.75, 1.0, f.happy) } else { lid };
        if m > 0.0 {
            // Tròng mắt hổ phách, sáng dần xuống dưới
            let g = clamp01(0.5 - ey / (2.0 * r));
            let mut ic = mix((0.80, 0.45, 0.06), (1.0, 0.76, 0.22), g);
            ic = mix(ic, (0.42, 0.20, 0.03), smooth(r * 0.72, r, d));
            if open > 0.12 {
                let (lx, ly) = (sc.face.look.0 * 0.022, sc.face.look.1 * 0.018);
                let pw = lerp(0.026, 0.060, sc.face.pupil);
                let ph = lerp(0.066, 0.066, sc.face.pupil);
                let pd = (((ex - lx) / pw).powi(2) + ((ey - ly) / ph).powi(2)).sqrt();
                ic = mix(ic, (0.03, 0.025, 0.03), clamp01((1.0 - pd) * pw / aa + 0.5));
                let hd = ((ex - lx - light(head) * 0.030).powi(2) + (ey - ly - 0.036).powi(2)).sqrt();
                ic = mix(ic, (1.0, 1.0, 1.0), clamp01((0.021 - hd) / aa + 0.5) * 0.95);
                if f.swirl > 0.02 {
                    let coil = mix((1.0, 0.80, 0.28), (0.10, 0.06, 0.03), swirl(ex * side, ey, r, f.turn, aa));
                    ic = mix(ic, coil, f.swirl);
                }
            }
            c = mix(c, ic, m);
        }
    }
    // Mũi
    if loc.x > 0.15 {
        let (nx, ny) = (loc.z / 0.034, (loc.y + 0.055) / 0.022);
        let d = (nx * nx + ny * ny).sqrt();
        c = mix(c, (0.62, 0.38, 0.40), clamp01((1.0 - d) * 0.022 / inv + 0.5) * 0.85);
        // Miệng há thè lưỡi khi thở dốc
        if sc.face.pant > 0.05 {
            let (mx, my) = (loc.z / 0.050, (loc.y + 0.132) / (0.052 * sc.face.pant));
            let d = (mx * mx + my * my).sqrt();
            c = mix(c, (0.95, 0.45, 0.50), clamp01((1.0 - d) * 0.045 / inv + 0.5));
        }
    }
    c
}

/// Đốm sáng trong mắt luôn nằm phía nguồn sáng (bên trái màn hình).
pub(crate) fn light(head: &Head) -> f32 {
    if head.s.x > 0.0 {
        -1.0
    } else {
        1.0
    }
}

/// Nét xoáy trôn ốc trong mắt tròn bán kính `r`: 1 = nét, 0 = nền.
pub(crate) fn swirl(x: f32, y: f32, r: f32, turn: f32, aa: f32) -> f32 {
    let l = (x * x + y * y).sqrt();
    let pitch = r * 0.62;
    let k = (l / pitch - (y.atan2(x) + turn) / std::f32::consts::TAU).rem_euclid(1.0);
    let d = ((k - 0.5).abs() - 0.24) * pitch;
    clamp01(0.5 - d / aa)
}

/// Hồ ly: lông trắng ngả tím ở chỗ khuất, chóp đuôi và lòng tai đỏ san hô, mắt vàng xếch kẻ đỏ, ấn đỏ giữa trán.
fn shade_fox(sc: &Scene, head: &Head, p: V3, n: V3, ao: f32, tail: f32, inv: f32) -> (f32, f32, f32) {
    const RED: (f32, f32, f32) = (0.84, 0.22, 0.20);
    const INK: (f32, f32, f32) = (0.20, 0.10, 0.16);
    let l = v3(-0.42, 0.78, 0.46);
    let k = (0.5 + 0.5 * n.dot(l)) * (0.50 + 0.50 * ao);
    let mut c = mix((0.58, 0.56, 0.74), (1.0, 0.985, 0.985), smooth(0.14, 0.84, k));
    let rim = 1.0 - n.z.max(0.0);
    c = mix(c, (0.66, 0.62, 0.80), rim * rim * rim * 0.45);
    let lit = c.1;
    if tail > 0.6 {
        c = mix(c, (0.97 * lit, 0.50 * lit, 0.46 * lit), smooth(0.66, 0.96, tail) * 0.9);
    }

    let q = p - head.c;
    let loc = v3(q.dot(head.f), q.dot(head.u), q.dot(head.s));
    if loc.len() > 0.62 || tail > 0.1 {
        return c;
    }
    let side = if loc.z >= 0.0 { 1.0 } else { -1.0 };
    let aa = inv * 0.9;
    let ink = |d: f32| clamp01(0.5 - d / aa);

    // Lòng tai
    if loc.y > 0.19 {
        let t = clamp01((loc.y - 0.19) / 0.29);
        let w = lerp(0.078, 0.008, t);
        let m = ink((loc.z.abs() - lerp(0.158, 0.222, t)).abs() - w) * smooth(0.20, 0.55, n.dot(head.f)) * smooth(0.19, 0.25, loc.y);
        return mix(c, (0.93 * lit, 0.52 * lit, 0.50 * lit), m * 0.9);
    }
    if loc.x <= 0.0 {
        return c;
    }
    // Mũi đen ở chóp mõm
    let nose = head.f * 0.372 - head.u * 0.095;
    c = mix(c, INK, ink((q - nose).len() - 0.040));
    if sc.face.pant > 0.05 {
        // Thè lưỡi dưới chóp mõm
        let t = q - (head.f * 0.325 - head.u * 0.158);
        c = mix(c, (0.96, 0.42, 0.48), ink((t.len() - 0.056 * sc.face.pant).max(q.dot(head.u) + 0.128)));
    }

    let front = smooth(0.02, 0.30, n.z);
    let e = v3(loc.x / head.r.x, loc.y / head.r.y, loc.z / head.r.z);
    let dir = e.norm();
    // Ấn đỏ hình giọt giữa trán
    let mk = v3(0.80, 0.60, 0.0);
    let (mx, my) = (dir.z * head.r.z, (dir - mk).dot(v3(-0.60, 0.80, 0.0)) * head.r.y);
    let half = 0.020 * (1.0 - (my / 0.062)).clamp(0.0, 1.35);
    if my.abs() < 0.062 {
        c = mix(c, RED, ink(mx.abs() - half) * front);
    }
    // Mắt hình hạnh nhân, đuôi mắt xếch lên
    let eye = v3(0.845, 0.075, 0.53 * side);
    let eu = v3(-0.075, 0.995, 0.0);
    let es = v3(-0.53, 0.0, 0.845 * side);
    let dv = dir - eye;
    let (x0, y0) = (dv.dot(es) * head.r.z, dv.dot(eu) * head.r.y);
    let (sn, cs) = 0.30f32.sin_cos();
    let (ex, ey) = (x0 * cs + y0 * sn, y0 * cs - x0 * sn); // ex dương về phía đuôi mắt
    let open = sc.face.open;
    let (w, h) = (0.098, 0.066);
    let bend = 1.0 - (ex / w) * (ex / w);
    if open > 0.12 {
        let top = h * open * bend - sc.face.cross * (0.034 - ex * 0.35).max(0.0);
        let bot = -h * lerp(0.35, 0.85, open) * bend;
        let lid = (ey - top).max(bot - ey).max(ex.abs() - w);
        c = mix(c, INK, ink(lid - 0.020) * front); // viền mắt
        let m = ink(lid) * front;
        if m > 0.0 {
            let g = clamp01(0.5 - ey / (2.0 * h));
            let mut ic = mix((0.86, 0.50, 0.08), (1.0, 0.82, 0.30), g);
            let (lx, ly) = (sc.face.look.0 * 0.020, sc.face.look.1 * 0.012);
            let pw = lerp(0.018, 0.046, sc.face.pupil);
            let pd = (((x0 * side - lx) / pw).powi(2) + ((y0 - ly) / 0.062).powi(2)).sqrt();
            ic = mix(ic, (0.10, 0.05, 0.08), ink((pd - 1.0) * pw));
            let hd = ((x0 * side - lx - light(head) * 0.026).powi(2) + (y0 - ly - 0.030).powi(2)).sqrt();
            ic = mix(ic, (1.0, 1.0, 1.0), ink(hd - 0.019) * 0.95);
            if sc.face.swirl > 0.02 {
                ic = mix(ic, mix((1.0, 0.86, 0.40), INK, swirl(x0 * side, y0, 0.085, sc.face.turn, aa)), sc.face.swirl);
            }
            c = mix(c, ic, m);
        }
    } else {
        // Nhắm mắt: một nét cong
        let arc = (ey + lerp(0.018, -0.030, sc.face.happy) + ex * ex * lerp(2.2, 7.0, sc.face.happy)).abs() - lerp(0.011, 0.015, sc.face.happy);
        c = mix(c, INK, ink(arc.max(ex.abs() - w)) * front);
    }
    // Nét kẻ đỏ kéo dài đuôi mắt
    let t = clamp01((ex - 0.085) / 0.085);
    let wing = (ey - 0.004 - t * 0.012).abs() - 0.016 * (1.0 - 0.8 * t);
    mix(c, RED, ink(wing.max(0.090 - ex).max(ex - 0.170)) * front)
}
