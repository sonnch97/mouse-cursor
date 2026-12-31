//! Vẽ mặt nhân vật làm biểu tượng (khay hệ thống, file .ico).
use crate::math::*;
use crate::pose;
use crate::render::*;

/// Ảnh vuông cạnh `n`, BGRA, alpha KHÔNG nhân sẵn, dòng trên cùng trước.
pub fn draw(skin: Skin, n: usize) -> Vec<u32> {
    let (zoom, up) = match skin {
        Skin::Cat => (0.80, 0.085),
        Skin::Fox => (0.92, 0.115),
        Skin::Orange => (1.04, 0.085),
        Skin::Witch => (0.87, 0.145),
        Skin::Robot => (0.86, 0.060),
        Skin::Mouse => (0.80, 0.070),
    };
    let unit = n as f32 / zoom;
    let mut p = pose::locomotion(0.0, 0.0, 0.0, 0.0);
    match skin {
        Skin::Cat | Skin::Fox => {}
        Skin::Orange => p = crate::cam::pose(0.0, &Default::default(), &Default::default()),
        Skin::Witch => {
            p = crate::phu_thuy::pose(0.0, &Default::default(), &Default::default());
            p.fan = 0.0;
        }
        Skin::Mouse => {
            p = crate::chuot::pose(0.0, &Default::default(), &Default::default());
            p.fan = 0.0;
        }
        Skin::Robot => {
            p = crate::nguoi_may::pose(0.0, &Default::default(), &Default::default());
            p.fan = 0.0;
        }
    }
    // Chỉ lấy cái đầu: giấu thân, chân, đuôi vào trong đầu
    let h = p.head;
    for v in [&mut p.pelvis, &mut p.mid, &mut p.chest] {
        *v = h;
    }
    (p.r_pelvis, p.r_mid, p.r_chest) = (0.05, 0.05, 0.05);
    for l in p.legs.iter_mut() {
        (l.hip, l.foot, l.r) = (h, h - v3(0.055, 0.0, 0.0), 0.05);
    }
    if matches!(skin, Skin::Cat | Skin::Fox) {
        for t in p.tail.iter_mut().chain(p.brush.iter_mut()) {
            *t = h;
        }
    }
    p.head_f = v3(0.93, 0.36, 0.0);
    p.head_u = v3(-0.36, 0.93, 0.0);
    let mut r = Renderer::default();
    let face = Face { open: 1.0, pupil: 0.8, look: (0.0, 0.0), ..Default::default() };
    r.render(&Scene { skin, pose: &p, yaw: std::f32::consts::FRAC_PI_2, unit, sub: (0.0, 0.0), face, alpha: 1.0, ticks: None });
    let (sp, cp) = PITCH.sin_cos();
    let cx = r.size as f32 * FEET.0;
    let cy = r.size as f32 * FEET.1 - ((h.y + up) * cp - h.x * sp) * unit;
    let (x0, y0) = ((cx - n as f32 / 2.0).round() as i32, (cy - n as f32 / 2.0).round() as i32);
    let mut out = Vec::with_capacity(n * n);
    for y in 0..n as i32 {
        for x in 0..n as i32 {
            let s = r.buf[((y + y0) * r.size as i32 + x + x0) as usize];
            let a = s >> 24;
            let (cr, cg, cb) = (s >> 16 & 255, s >> 8 & 255, s & 255);
            let shadow = a < 100 && cr + cg + cb < 30; // bỏ bóng đổ
            let un = |c: u32| (c * 255 / a.max(1)).min(255);
            out.push(if a == 0 || shadow { 0 } else { a << 24 | un(cr) << 16 | un(cg) << 8 | un(cb) });
        }
    }
    out
}
