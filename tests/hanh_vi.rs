//! Kiểm tra hành vi và hình vẽ, chạy được trên mọi hệ điều hành: cargo test --release
use meo::{brain::*, render::*, tam_trang::Mood};

const DT: f32 = 1.0 / 60.0;
const U: f32 = 48.0;

fn run(cat: &mut Cat, dot: (f32, f32), secs: f32, show: bool) -> Shot {
    let mut s = None;
    for _ in 0..(secs / DT) as usize {
        s = Some(cat.step(&Input { dt: DT, dot, unit: U, show, ..Default::default() }));
    }
    s.unwrap()
}

fn draw(s: &Shot, skin: Skin) -> (Renderer, f32, f32) {
    let mut r = Renderer::default();
    let n = Renderer::window_size(U) as f32;
    let (x, y) = ((s.feet.0 - n * FEET.0).floor(), (s.feet.1 - n * FEET.1).floor());
    let sub = (s.feet.0 - n * FEET.0 - x, s.feet.1 - n * FEET.1 - y);
    r.render(&Scene { skin, pose: &s.pose, yaw: s.yaw, unit: U, sub, face: s.face, alpha: s.alpha, ticks: s.ticks });
    (r, x, y)
}

#[test]
fn meo_dung_canh_cham_va_khong_che_cham() {
    for skin in Skin::ALL {
        for k in 0..16 {
            let a = k as f32 / 16.0 * std::f32::consts::TAU;
            let mut cat = Cat::with_skin(3, skin);
            run(&mut cat, (1000.0, 1000.0), 0.3, true);
            let dot = (1000.0 + a.cos() * 500.0, 1000.0 + a.sin() * 500.0);
            let s = run(&mut cat, dot, 1.2, true);
            let d = ((s.feet.0 - dot.0).powi(2) + (s.feet.1 - dot.1).powi(2)).sqrt();
            assert!(d < 1.5 * U, "{skin:?} hướng {k}: còn cách chấm {d}px");
            let (r, x, y) = draw(&s, skin);
            let (px, py) = ((dot.0 - x) as usize, (dot.1 - y) as usize);
            assert!(px < r.size && py < r.size, "hướng {k}: chấm nằm ngoài cửa sổ mèo");
            let al = r.buf[py * r.size + px] >> 24;
            assert!(al < 140, "{skin:?} hướng {k}: thân che chấm (alpha {al})");
        }
    }
}

fn hit(cat: &mut Cat, dot: (f32, f32), pressed: [bool; 3], down: [bool; 3]) -> Shot {
    cat.step(&Input { dt: DT, dot, unit: U, down, pressed, show: true })
}
const L: [bool; 3] = [true, false, false];
const R: [bool; 3] = [false, true, false];
const NO: [bool; 3] = [false; 3];

/// Bàn chân trước so với chân mèo trên màn hình: [trái, phải], đơn vị mèo, x sang phải.
fn paws_x(s: &Shot) -> [f32; 2] {
    let x = |p: meo::math::V3| p.x * s.yaw.cos() - p.z * s.yaw.sin();
    [x(s.pose.legs[1].foot), x(s.pose.legs[0].foot)]
}

#[test]
fn click_thi_dap_chan_roi_thoi() {
    for (skin, paw, b) in Skin::ALL.into_iter().flat_map(|s| [(s, LEFT, L), (s, RIGHT, R)]) {
        let mut cat = Cat::with_skin(5, skin);
        let dot = (500.0, 500.0);
        run(&mut cat, dot, 1.0, true);
        hit(&mut cat, dot, b, b);
        assert!(cat.paws[paw].hitting && !cat.paws[1 - paw].hitting);
        let mut ticks = false;
        for _ in 0..6 {
            ticks |= hit(&mut cat, dot, NO, b).ticks.is_some();
        }
        assert!(ticks, "phải có vạch va chạm");
        // Giữ chuột thì chân vẫn đặt xuống, thả ra thì thôi
        for _ in 0..60 {
            hit(&mut cat, dot, NO, b);
        }
        assert!(cat.paws[paw].hitting);
        for _ in 0..60 {
            hit(&mut cat, dot, NO, NO);
        }
        assert!(!cat.paws[paw].hitting);
    }
}

#[test]
fn chuot_trai_dung_chan_trai_chuot_phai_dung_chan_phai() {
    // Chấm ở phía trên: nhìn mèo từ sau lưng, chân phải của mèo nằm bên phải màn hình.
    // Chấm ở phía dưới: mèo quay mặt lại, chân phải của mèo nằm bên trái màn hình.
    for (skin, dy, right_is) in Skin::ALL.into_iter().flat_map(|s| [(s, -400.0, 1.0f32), (s, 400.0, -1.0)]) {
        // Phù thủy đứng yên thì hai tay chụm trên cán chổi
        let (spread, low) = match skin {
            Skin::Cat | Skin::Fox | Skin::Mouse => (0.05, 0.25),
            Skin::Orange => (0.05, 0.40),
            Skin::Witch => (0.0, 0.50),
            Skin::Robot => (0.05, 0.45),
        };
        for (paw, b) in [(LEFT, L), (RIGHT, R)] {
            let mut cat = Cat::with_skin(8, skin);
            run(&mut cat, (900.0, 900.0), 0.5, true);
            let dot = (900.0, 900.0 + dy);
            let still = run(&mut cat, dot, 1.0, true);
            let x = paws_x(&still);
            assert!((x[RIGHT] - x[LEFT]) * right_is > spread, "{skin:?} đứng yên: {x:?}");
            // Bấm nhanh rồi thả: chân giơ lên phải là chân của nút đó, ló sang đúng bên
            let i = 1 - paw; // legs[0] là chân phải, legs[1] là chân trái
            let side = if paw == RIGHT { right_is } else { -right_is };
            hit(&mut cat, dot, b, b);
            let mut out = 0.0f32;
            for _ in 0..18 {
                let s = hit(&mut cat, dot, NO, NO);
                if s.pose.legs[i].foot.y > low + 0.15 {
                    out = out.max(paws_x(&s)[paw] * side);
                    assert!(s.pose.legs[1 - i].foot.y < low, "{skin:?}: tay chân kia phải ở dưới");
                }
            }
            assert!(out > 0.25, "{skin:?}: tay chân được bấm phải giơ cao và ló sang đúng bên: {out}");
        }
    }
}

#[test]
fn giu_ca_hai_nut_thi_dap_ca_hai_chan() {
    let mut cat = Cat::new(5);
    let dot = (500.0, 500.0);
    run(&mut cat, dot, 1.0, true);
    hit(&mut cat, dot, [true, true, false], [true, true, false]);
    let s = (0..20).map(|_| hit(&mut cat, dot, NO, [true, true, false])).last().unwrap();
    assert!(cat.paws[LEFT].hitting && cat.paws[RIGHT].hitting);
    assert!(s.pose.legs[0].foot.x > 0.4 && s.pose.legs[1].foot.x > 0.4);
}

const M: [bool; 3] = [false, false, true];

#[test]
fn nut_giua_thi_vo_bang_hai_chan() {
    for (skin, k) in Skin::ALL.into_iter().flat_map(|s| (0..8).map(move |k| (s, k))) {
        let a = k as f32 / 8.0 * std::f32::consts::TAU + 0.1;
        let mut cat = Cat::with_skin(4, skin);
        run(&mut cat, (900.0, 900.0), 0.5, true);
        let dot = (900.0 + a.cos() * 400.0, 900.0 + a.sin() * 400.0);
        let still = run(&mut cat, dot, 1.0, true);
        let mut s = hit(&mut cat, dot, M, M);
        assert!(cat.pounce.active && !cat.paws[LEFT].hitting && !cat.paws[RIGHT].hitting);
        let mut high = 0.0f32;
        let mut big = false;
        for _ in 0..40 {
            s = hit(&mut cat, dot, NO, M);
            high = high.max(s.pose.legs.iter().map(|l| l.foot.y).fold(f32::MAX, f32::min));
            big |= s.ticks.is_some_and(|t| t.big);
        }
        assert!(high > 0.15, "{skin:?} hướng {k}: phải nhảy cả bốn chân khỏi đất ({high})");
        assert!(big && cat.pounce.landed, "{skin:?} hướng {k}: phải đè được chấm");
        // Hai bàn chân trước nằm hai bên chấm (đo trên màn hình)
        let (sp, cp) = PITCH.sin_cos();
        let (sy, cy) = s.yaw.sin_cos();
        let paw = [1, 0].map(|i| {
            let f = s.pose.legs[i].foot;
            (s.feet.0 + (f.x * cy - f.z * sy) * U, s.feet.1 + ((f.x * sy + f.z * cy) * sp - f.y * cp) * U)
        });
        for p in if skin == Skin::Witch { &paw[..0] } else { &paw[..] } {
            let d = ((p.0 - dot.0).powi(2) + (p.1 - dot.1).powi(2)).sqrt() / U;
            assert!(d < 0.42, "{skin:?} hướng {k}: chân cách chấm {d} đơn vị");
        }
        // Nhả nút thì về đúng chỗ cũ
        for _ in 0..60 {
            s = hit(&mut cat, dot, NO, NO);
        }
        assert!(!cat.pounce.active && !cat.pounce.landed);
        assert!((s.feet.0 - still.feet.0).abs() < 1.0 && (s.feet.1 - still.feet.1).abs() < 1.0, "{skin:?} hướng {k}: không về chỗ cũ");
    }
}

#[test]
fn chuot_cham_nhanh_van_co_dong_tac() {
    let mut cat = Cat::new(5);
    let dot = (500.0, 500.0);
    run(&mut cat, dot, 1.0, true);
    hit(&mut cat, dot, R, NO);
    assert!(cat.paws[RIGHT].hitting);
}

#[test]
fn an_o_o_nhap_chu_roi_hien_lai() {
    let mut cat = Cat::new(9);
    run(&mut cat, (300.0, 300.0), 1.0, true);
    assert_eq!(run(&mut cat, (300.0, 300.0), 0.6, false).pace, Pace::Hidden);
    let s = run(&mut cat, (900.0, 300.0), 1.0, true);
    assert!(s.alpha > 0.95 && (s.feet.0 - 900.0).abs() < 1.5 * U);
}

#[test]
fn dung_yen_lau_thi_ngu_va_day_khi_co_chuot() {
    let mut cat = Cat::new(11);
    let s = run(&mut cat, (300.0, 300.0), 45.0, true);
    assert_eq!(cat.act, Act::Sleep);
    assert_eq!(s.pace, Pace::Sleeping);
    assert!(s.face.open < 0.05);
    run(&mut cat, (340.0, 300.0), 0.5, true);
    assert_ne!(cat.act, Act::Sleep);
}

#[test]
fn pixel_nhan_san_alpha_va_khong_cham_mep_cua_so() {
    for skin in Skin::ALL {
        khong_cham_mep(skin);
    }
}

fn khong_cham_mep(skin: Skin) {
    let mut cat = Cat::with_skin(21, skin);
    let mut t = 0.0f32;
    for f in 0..1500 {
        t += DT;
        let dot = (900.0 + (t * 1.9).sin() * 600.0 * (t * 0.31).cos(), 700.0 + (t * 2.7).cos() * 400.0 * (t * 0.23).sin());
        let p = [f % 37 == 0, f % 53 == 0, f % 71 == 0];
        let s = cat.step(&Input { dt: DT, dot, unit: U, down: p, pressed: p, show: true });
        if f % 5 != 0 {
            continue;
        }
        let (r, ..) = draw(&s, skin);
        for (i, p) in r.buf.iter().enumerate() {
            let a = p >> 24;
            assert!((p >> 16 & 255) <= a && (p >> 8 & 255) <= a && (p & 255) <= a);
            let (x, y) = (i % r.size, i / r.size);
            if x == 0 || y == 0 || x == r.size - 1 || y == r.size - 1 {
                assert!(a < 90, "{skin:?} khung {f}: bị cắt ở mép ({x},{y}) alpha {a}");
            }
        }
    }
}

#[test]
fn van_ro_tren_nen_trang_va_nen_toi() {
    // Đếm pixel khác hẳn nền: trên nền trắng phải có đủ viền và nét, trên nền tối thì thân phải nổi
    for skin in [Skin::Fox, Skin::Orange, Skin::Witch, Skin::Robot, Skin::Mouse] {
        let mut cat = Cat::with_skin(2, skin);
        for k in 0..8 {
            let a = k as f32 / 8.0 * std::f32::consts::TAU;
            let s = run(&mut cat, (900.0 + a.cos() * 300.0, 900.0 + a.sin() * 300.0), 1.0, true);
            let (r, ..) = draw(&s, skin);
            // Lấy kênh màu lệch nhiều nhất so với nền
            let seen = |bg: i32, min: i32| {
                r.buf.iter().filter(|p| {
                    let al = (**p >> 24) as i32;
                    al > 150 && [16, 8, 0].iter().any(|sh| ((**p >> sh & 255) as i32 + bg * (255 - al) / 255 - bg).abs() > min)
                }).count()
            };
            let (white, dark) = (seen(255, 70), seen(30, 50));
            assert!(white > 350, "{skin:?} hướng {k}: quá mờ trên nền trắng ({white} pixel)");
            let all = r.buf.iter().filter(|p| **p >> 24 > 150).count();
            assert!(dark * 10 > all * 7, "{skin:?} hướng {k}: quá mờ trên nền tối ({dark}/{all} pixel)");
        }
    }
}

#[test]
fn dang_quay_ma_bi_cat_ngang_thi_van_dung_thang_lai() {
    // Quả cam đang lăn hay xoay, phù thủy đang nhào lộn, đầu người máy đang xoay, chuột đang đuổi đuôi: con trỏ dừng hoặc có click thì phải trở lại tư thế thẳng
    for skin in [Skin::Orange, Skin::Witch, Skin::Robot, Skin::Mouse] {
        for wait in 0..12 {
            let mut cat = Cat::with_skin(6, skin);
            let mut x = 300.0;
            run(&mut cat, (x, 300.0), 0.5, true);
            cat.force(Act::Roll, 2.0);
            let mut s = run(&mut cat, (x, 300.0), 0.5 + wait as f32 * 0.09, true);
            for _ in 0..20 + wait {
                x += 14.0;
                s = cat.step(&Input { dt: DT, dot: (x, 300.0), unit: U, show: true, ..Default::default() });
            }
            assert!(s.pace == Pace::Busy);
            let s = run(&mut cat, (x, 300.0), 0.6, true);
            assert!(s.pose.head_u.y > 0.9, "{skin:?} lần {wait}: chưa đứng thẳng lại {:?}", s.pose.head_u);
            // Đầu người máy xoay riêng được nên vẫn ngoái ra phía người xem
            let ahead = if skin == Skin::Robot { 0.4 } else { 0.5 };
            assert!(s.pose.head_f.x > ahead, "{skin:?} lần {wait}: chưa quay mặt lại {:?}", s.pose.head_f);
        }
    }
}

#[test]
fn ten_nhan_vat_doc_lai_dung() {
    for skin in Skin::ALL {
        assert_eq!(Skin::from_key(skin.key()), skin);
    }
    assert_eq!(Skin::from_key("khong_co"), Skin::Cat);
}

/// Cho chuột đi theo `path` (đơn vị nhân vật, tính từ chỗ đứng), trả về các tâm trạng đã thấy theo thứ tự.
fn moods(skin: Skin, secs: f32, path: impl Fn(f32) -> (f32, f32), down: impl Fn(f32) -> [bool; 3]) -> Vec<Mood> {
    let mut cat = Cat::with_skin(4, skin);
    let p0 = path(0.0);
    let s = run(&mut cat, (900.0 + p0.0 * U, 900.0 + p0.1 * U), 1.0, true);
    let _ = s;
    let (mut was, mut seen) = ([false; 3], Vec::new());
    for f in 0..(secs / DT) as usize {
        let t = f as f32 * DT;
        let (p, d) = (path(t), down(t));
        let s = cat.step(&Input { dt: DT, dot: (900.0 + p.0 * U, 900.0 + p.1 * U), unit: U, down: d, pressed: [0, 1, 2].map(|k| d[k] && !was[k]), show: true });
        was = d;
        assert!(s.feet.0.is_finite() && s.feet.1.is_finite());
        if let Some(m) = cat.mood {
            if seen.last() != Some(&m) {
                seen.push(m);
            }
        }
    }
    seen
}
const UP: fn(f32) -> [bool; 3] = |_| NO;
fn circle(t: f32, r: f32, hz: f32) -> (f32, f32) {
    let a = t * hz * std::f32::consts::TAU;
    (r * a.cos(), r * a.sin())
}

#[test]
fn xoay_nhieu_vong_thi_choang() {
    for skin in Skin::ALL {
        for (r, hz) in [(1.0, 2.0), (1.0, 1.0), (2.5, 1.5), (5.0, 1.2)] {
            assert_eq!(moods(skin, 5.0 / hz, |t| circle(t, r, hz), UP).first(), Some(&Mood::Dizzy), "{skin:?} vòng {r} đơn vị, {hz} vòng/giây");
            assert_eq!(moods(skin, 5.0 / hz, |t| circle(t, r, -hz), UP).first(), Some(&Mood::Dizzy), "{skin:?} xoay ngược");
        }
        // Một hai vòng, hay vừa giữ nút vừa khoanh (vẽ, khoanh vùng) thì không sao
        assert!(moods(skin, 2.0, |t| circle(t, 1.5, 1.0), UP).is_empty());
        assert!(!moods(skin, 5.0, |t| circle(t, 1.5, 1.0), |_| [true, false, false]).contains(&Mood::Dizzy));
    }
}

#[test]
fn choang_thi_dung_mot_cho_roi_tinh() {
    for skin in Skin::ALL {
        let mut cat = Cat::with_skin(4, skin);
        run(&mut cat, (900.0, 900.0), 1.0, true);
        cat.force_mood(Mood::Dizzy, 3.0);
        let a = run(&mut cat, (900.0, 900.0), 0.5, true);
        let b = run(&mut cat, (900.0 + 1.5 * U, 900.0), 1.5, true);
        assert!((a.feet.0 - b.feet.0).abs() < 1.0, "{skin:?} đang choáng thì chưa chạy theo");
        assert!(b.face.swirl > 0.9 && b.pose.aura.is_some());
        let c = run(&mut cat, (900.0 + 1.5 * U, 900.0), 2.5, true);
        assert!(cat.mood.is_none() && c.face.swirl < 0.05 && c.pose.aura.is_none(), "{skin:?} phải tỉnh lại");
        assert!((c.feet.0 - b.feet.0).abs() > 0.4 * U, "{skin:?} tỉnh rồi thì lại đi theo");
        // Chấm đi xa hẳn thì vẫn phải theo, không bỏ người dùng
        cat.force_mood(Mood::Dizzy, 3.0);
        let d = run(&mut cat, (900.0 + 12.0 * U, 900.0), 1.0, true);
        assert!((d.feet.0 - (900.0 + 12.0 * U)).abs() < 3.5 * U, "{skin:?} chấm đi xa mà không theo");
    }
}

#[test]
fn lac_manh_thi_giat_minh_dua_nhe_thi_thich() {
    let wave = |a: f32, hz: f32| move |t: f32| (a * (t * hz * std::f32::consts::TAU).sin(), 0.0);
    for skin in Skin::ALL {
        assert_eq!(moods(skin, 1.3, wave(3.0, 5.0), UP).first(), Some(&Mood::Startled), "{skin:?}");
        assert_eq!(moods(skin, 3.5, wave(0.45, 1.2), UP), [Mood::Petted], "{skin:?}");
    }
}

#[test]
fn bam_lien_tuc_thi_buc_bam_doi_thi_khong() {
    let still = |_: f32| (0.0, 0.0);
    for skin in Skin::ALL {
        assert_eq!(moods(skin, 2.5, still, |t| [t % 0.17 < 0.08, false, false]), [Mood::Angry], "{skin:?}");
        // Bấm đúp mỗi giây một lần
        assert!(moods(skin, 8.0, still, |t| [t % 1.0 < 0.07 || (0.15..0.22).contains(&(t % 1.0)), false, false]).is_empty(), "{skin:?}");
    }
}

#[test]
fn giu_nut_re_thi_bi_keo_nha_ra_thi_thoi() {
    for skin in Skin::ALL {
        let path = |t: f32| ((t - 0.3).clamp(0.0, 1.5) * 5.0, 0.0);
        assert_eq!(moods(skin, 3.0, path, |t| [t > 0.1 && t < 2.2, false, false]), [Mood::Dragged], "{skin:?}");
        let mut cat = Cat::with_skin(4, skin);
        run(&mut cat, (300.0, 300.0), 1.0, true);
        for k in 0..60 {
            hit(&mut cat, (300.0 + 6.0 * k as f32, 300.0), NO, L);
        }
        assert_eq!(cat.mood, Some(Mood::Dragged));
        run(&mut cat, (660.0, 300.0), 0.5, true);
        assert_eq!(cat.mood, None);
    }
}

#[test]
fn chay_theo_lau_thi_met() {
    // Chuột đi dài liên tục hơn năm giây rồi dừng
    let path = |t: f32| {
        let t = t.min(6.5);
        (9.0 * (t * 1.3).sin(), 6.0 * (t * 0.9).cos())
    };
    for skin in Skin::ALL {
        assert_eq!(moods(skin, 9.0, path, UP), [Mood::Tired], "{skin:?}");
    }
}

#[test]
fn dung_chuot_binh_thuong_thi_khong_co_tam_trang() {
    // Mười phút trỏ và bấm như làm việc: đi tới chỗ mới, dừng, có lúc bấm một hai cái
    let mut seed = 77u32;
    let mut rnd = move || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / (1u32 << 24) as f32
    };
    let mut stops = vec![(0.0f32, 0.0f32, 0.0f32, 0.4f32, 0)];
    while stops.last().unwrap().0 < 600.0 {
        let last = *stops.last().unwrap();
        let (x, y) = (rnd() * 36.0 - 18.0, rnd() * 20.0 - 10.0);
        let far = ((x - last.1).powi(2) + (y - last.2).powi(2)).sqrt();
        let go = 0.18 + 0.03 * far + 0.2 * rnd();
        stops.push((last.0 + go + last.3, x, y, 0.25 + 1.8 * rnd() * rnd(), (rnd() * 3.0) as i32));
    }
    let find = |t: f32| stops.iter().position(|s| s.0 > t).unwrap_or(stops.len() - 1).max(1);
    let path = |t: f32| {
        let (a, b) = (stops[find(t) - 1], stops[find(t)]);
        let k = meo::math::smooth(a.0 + a.3, b.0, t);
        (a.1 + (b.1 - a.1) * k, a.2 + (b.2 - a.2) * k)
    };
    let down = |t: f32| {
        let a = stops[find(t) - 1];
        let k = t - a.0;
        [a.4 >= 1 && (0.03..0.11).contains(&k) || a.4 >= 2 && (0.16..0.23).contains(&k), false, false]
    };
    let seen = moods(Skin::Cat, 600.0, path, down);
    assert!(seen.is_empty(), "{seen:?}");
}
