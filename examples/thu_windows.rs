//! Chạy thử bộ cài và việc tự cập nhật trên Windows, từ đầu tới cuối, với một máy chủ giả trong máy.
//!
//! `./dong-goi.sh thu` dựng tệp này cùng hai bộ cài giả vào `dist-thu/`; chạy `thu_windows.exe` ngay trong thư mục đó.
//! GitHub Actions chạy nó trên Windows thật mỗi lần dựng. Dưới Wine, các mục về con trỏ được bỏ qua
//! vì Wine không cho thay con trỏ hệ thống.
//!
//! Nó cài, chạy và gỡ mouse-cursor thật trên tài khoản đang dùng, nên đừng chạy khi bạn đang dùng app.

#[cfg(not(windows))]
fn main() {
    eprintln!("Chỉ chạy trên Windows.");
}

#[cfg(windows)]
fn main() {
    std::process::exit(thu::main());
}

#[cfg(windows)]
mod thu {
    use std::io::{Read, Write};
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::ptr::{null, null_mut};
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::System::LibraryLoader::*;
    use windows_sys::Win32::System::Registry::*;
    use windows_sys::Win32::System::Threading::*;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    const UNINSTALL: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\mouse-cursor";
    /// Trước bản 1.5 app tên là Mèo Mun.
    const OLD_UNINSTALL: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\MeoMun";
    const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

    /// Nội dung `cap-nhat.txt` mà máy chủ giả đang trả; None là 404.
    static MANIFEST: Mutex<Option<String>> = Mutex::new(None);
    /// Các đường dẫn đã được hỏi.
    static ASKED: Mutex<Vec<String>> = Mutex::new(Vec::new());

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    struct Report(Vec<(char, String)>);
    impl Report {
        fn check(&mut self, ok: bool, what: &str) {
            self.add(if ok { '✓' } else { '✗' }, what);
        }
        fn add(&mut self, mark: char, what: &str) {
            println!("{mark} {what}");
            self.0.push((mark, what.to_string()));
        }
    }

    fn wait(secs: u64, mut f: impl FnMut() -> bool) -> bool {
        let t = Instant::now();
        loop {
            if f() {
                return true;
            }
            if t.elapsed() > Duration::from_secs(secs) {
                return false;
            }
            std::thread::sleep(Duration::from_millis(150));
        }
    }

    fn reg(key: &str, name: &str) -> Option<String> {
        unsafe {
            let mut buf = [0u16; 1024];
            let mut n = 2048u32;
            let r = RegGetValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr(), RRF_RT_REG_SZ, null_mut(), buf.as_mut_ptr() as *mut _, &mut n);
            (r == 0).then(|| String::from_utf16_lossy(&buf[..(n as usize / 2).saturating_sub(1)]))
        }
    }

    fn set_reg(key: &str, name: &str, v: Option<&str>) {
        unsafe {
            let mut k = null_mut();
            RegCreateKeyExW(HKEY_CURRENT_USER, wide(key).as_ptr(), 0, null(), 0, KEY_SET_VALUE, null(), &mut k, null_mut());
            match v {
                Some(v) => {
                    let v = wide(v);
                    RegSetValueExW(k, wide(name).as_ptr(), 0, REG_SZ, v.as_ptr() as *const u8, (v.len() * 2) as u32);
                }
                None => {
                    RegDeleteValueW(k, wide(name).as_ptr());
                }
            }
            RegCloseKey(k);
        }
    }

    fn window(class: &str) -> HWND {
        unsafe { FindWindowW(wide(class).as_ptr(), null()) }
    }
    /// Mã tiến trình của bản đang chạy, 0 nếu không có.
    fn running() -> u32 {
        let mut pid = 0;
        let w = window("mouse-cursor.DieuKhien");
        if !w.is_null() {
            unsafe { GetWindowThreadProcessId(w, &mut pid) };
        }
        pid
    }
    fn close() -> bool {
        let w = window("mouse-cursor.DieuKhien");
        if !w.is_null() {
            unsafe { PostMessageW(w, WM_CLOSE, 0, 0) };
        }
        wait(10, || running() == 0)
    }

    /// Vẽ mũi tên đang dùng ra ảnh để so trước và sau.
    fn arrow() -> Vec<u32> {
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            let mut bi: BITMAPINFO = std::mem::zeroed();
            bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            (bi.bmiHeader.biWidth, bi.bmiHeader.biHeight, bi.bmiHeader.biPlanes, bi.bmiHeader.biBitCount) = (32, -32, 1, 32);
            let mut bits = null_mut();
            let b = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            let old = SelectObject(dc, b);
            let px = std::slice::from_raw_parts_mut(bits as *mut u32, 32 * 32);
            px.fill(0xffffff);
            DrawIconEx(dc, 0, 0, LoadCursorW(null_mut(), IDC_ARROW), 32, 32, 0, null_mut(), DI_NORMAL);
            GdiFlush();
            let out = px.iter().map(|p| p & 0xffffff).collect();
            SelectObject(dc, old);
            DeleteObject(b);
            DeleteDC(dc);
            out
        }
    }

    fn pointer() -> CURSORINFO {
        unsafe {
            let mut c: CURSORINFO = std::mem::zeroed();
            c.cbSize = std::mem::size_of::<CURSORINFO>() as u32;
            GetCursorInfo(&mut c);
            c
        }
    }
    /// Đẩy chuột đi một đoạn như người dùng. Máy không gắn chuột thì Windows giấu con trỏ cho tới lúc này.
    fn nudge(dx: i32, dy: i32) {
        unsafe {
            let mut i: INPUT = std::mem::zeroed();
            i.r#type = INPUT_MOUSE;
            i.Anonymous.mi.dx = dx;
            i.Anonymous.mi.dy = dy;
            i.Anonymous.mi.dwFlags = MOUSEEVENTF_MOVE;
            SendInput(1, &i, std::mem::size_of::<INPUT>() as i32);
        }
    }

    /// Chụp màn hình kèm con trỏ: bề rộng, bề cao và các pixel BGRX, hàng dưới cùng trước.
    fn grab() -> (i32, i32, Vec<u32>) {
        unsafe {
            let (w, h) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
            let screen = GetDC(null_mut());
            let dc = CreateCompatibleDC(screen);
            let mut bi: BITMAPINFO = std::mem::zeroed();
            bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            (bi.bmiHeader.biWidth, bi.bmiHeader.biHeight, bi.bmiHeader.biPlanes, bi.bmiHeader.biBitCount) = (w, h, 1, 32);
            let mut bits = null_mut();
            let b = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            let old = SelectObject(dc, b);
            BitBlt(dc, 0, 0, w, h, screen, 0, 0, SRCCOPY | CAPTUREBLT);
            let c = pointer();
            if c.flags & CURSOR_SHOWING != 0 {
                let mut i: ICONINFO = std::mem::zeroed();
                GetIconInfo(c.hCursor, &mut i);
                DrawIconEx(dc, c.ptScreenPos.x - i.xHotspot as i32, c.ptScreenPos.y - i.yHotspot as i32, c.hCursor, 0, 0, 0, null_mut(), DI_NORMAL);
                DeleteObject(i.hbmMask);
                DeleteObject(i.hbmColor);
            }
            GdiFlush();
            let px = std::slice::from_raw_parts(bits as *const u32, (w * h) as usize).iter().map(|p| p & 0xffffff).collect();
            SelectObject(dc, old);
            DeleteObject(b);
            DeleteDC(dc);
            ReleaseDC(null_mut(), screen);
            (w, h, px)
        }
    }
    /// Ghi ảnh ra tệp .bmp để xem tận mắt.
    fn save((w, h, px): &(i32, i32, Vec<u32>), path: &Path) {
        let n = px.len() as u32 * 4;
        let mut f = b"BM".to_vec();
        for v in [54 + n, 0, 54, 40, *w as u32, *h as u32, 1 | 32 << 16, 0, n, 0, 0, 0, 0] {
            f.extend(v.to_le_bytes());
        }
        f.extend(px.iter().flat_map(|p| p.to_le_bytes()));
        let _ = std::fs::write(path, f);
    }
    /// Số pixel khác nhau giữa hai ảnh trong khung của con vật.
    fn painted(a: &(i32, i32, Vec<u32>), b: &(i32, i32, Vec<u32>)) -> usize {
        let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        unsafe { GetWindowRect(window("mouse-cursor.ConMeo"), &mut r) };
        let (w, h) = (a.0, a.1);
        (r.top.max(0)..r.bottom.min(h))
            .flat_map(|y| (r.left.max(0)..r.right.min(w)).map(move |x| ((h - 1 - y) * w + x) as usize))
            .filter(|&i| a.2[i] != b.2[i])
            .count()
    }

    fn serve(new_setup: Vec<u8>) {
        let l = std::net::TcpListener::bind("127.0.0.1:8765").expect("cổng 8765 đang bận");
        std::thread::spawn(move || {
            for s in l.incoming() {
                let Ok(mut s) = s else { continue };
                let mut req = Vec::new();
                let mut b = [0u8; 1024];
                while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                    match s.read(&mut b) {
                        Ok(n) if n > 0 => req.extend_from_slice(&b[..n]),
                        _ => break,
                    }
                }
                let path = String::from_utf8_lossy(&req).split(' ').nth(1).unwrap_or("").to_string();
                ASKED.lock().unwrap().push(path.clone());
                let send = |s: &mut std::net::TcpStream, head: &str, body: &[u8]| {
                    let _ = s.write_all(format!("HTTP/1.1 {head}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).as_bytes());
                    let _ = s.write_all(body);
                };
                match path.as_str() {
                    // GitHub cũng chuyển hướng sang nơi khác để trả tệp
                    "/thu/mouse-cursor/releases/latest/download/cap-nhat.txt" => send(&mut s, "302 Found\r\nLocation: http://127.0.0.1:8765/tep/cap-nhat.txt", b""),
                    "/thu/mouse-cursor/releases/download/v99.0.0/mouse-cursor-cai-dat.exe" => send(&mut s, "302 Found\r\nLocation: http://127.0.0.1:8765/tep/bo-cai", b""),
                    "/tep/cap-nhat.txt" => match &*MANIFEST.lock().unwrap() {
                        Some(m) => send(&mut s, "200 OK", m.as_bytes()),
                        None => send(&mut s, "404 Not Found", b"Not Found"),
                    },
                    "/tep/bo-cai" => send(&mut s, "200 OK", &new_setup),
                    _ => send(&mut s, "404 Not Found", b"Not Found"),
                }
            }
        });
    }
    fn times(path: &str) -> usize {
        ASKED.lock().unwrap().iter().filter(|p| *p == path).count()
    }

    fn silent(setup: &Path) -> bool {
        Command::new(setup).arg("/S").status().is_ok_and(|s| s.success())
    }

    pub fn main() -> i32 {
        let here = std::env::args().nth(1).map(PathBuf::from).unwrap_or_else(|| std::env::current_exe().unwrap().parent().unwrap().into());
        let wine = unsafe { GetProcAddress(GetModuleHandleW(wide("ntdll.dll").as_ptr()), c"wine_get_version".as_ptr() as *const u8).is_some() };
        let (old, new) = (here.join("cu"), here.join("moi"));
        let manifest = std::fs::read_to_string(new.join("cap-nhat.txt")).expect("thiếu moi/cap-nhat.txt, chạy ./dong-goi.sh thu trước");
        let old_version = std::fs::read_to_string(old.join("cap-nhat.txt")).unwrap().lines().find_map(|l| l.strip_prefix("ban=").map(str::to_string)).unwrap();
        serve(std::fs::read(new.join("mouse-cursor-cai-dat.exe")).unwrap());

        let programs = PathBuf::from(std::env::var("LOCALAPPDATA").unwrap()).join("Programs");
        let (dir, old_dir) = (programs.join("mouse-cursor"), programs.join("MeoMun"));
        let exe = dir.join("mouse-cursor.exe");
        let roaming = PathBuf::from(std::env::var("APPDATA").unwrap());
        let menu = roaming.join("Microsoft\\Windows\\Start Menu\\Programs\\mouse-cursor");
        let options = roaming.join("mouse-cursor\\caidat.txt");
        let old_menu = roaming.join("Microsoft\\Windows\\Start Menu\\Programs\\Mèo Mun");
        let old_options = roaming.join("MeoMun\\caidat.txt");
        if running() != 0 || [&exe, &options, &old_dir, &old_options].iter().any(|p| p.exists()) {
            eprintln!("Máy này đang có mouse-cursor. Gỡ app rồi chạy lại, để khỏi mất tuỳ chọn của bạn.");
            return 2;
        }
        let version = || reg(UNINSTALL, "DisplayVersion").unwrap_or_default();
        let before = arrow();
        let mut r = Report(Vec::new());
        println!("Bản {old_version}, {}\n", if wine { "chạy trong Wine" } else { "chạy trên Windows" });
        let cursor = |r: &mut Report, ok: bool, what: &str| if wine { r.add('-', &format!("{what} (Wine không thử được)")) } else { r.check(ok, what) };

        // Bày sẵn những gì bản tên cũ (1.4) để lại: tệp, Start menu, danh sách app, tuỳ chọn, mở cùng Windows
        for d in [&old_dir, &old_menu, &old_options.parent().unwrap().to_path_buf()] {
            std::fs::create_dir_all(d).unwrap();
        }
        for f in [old_dir.join("MeoMun.exe"), old_dir.join("Go-cai-dat.exe"), old_menu.join("Mèo Mun.lnk"), old_menu.join("Khôi phục con trỏ chuột.lnk")] {
            std::fs::write(f, "x").unwrap();
        }
        std::fs::write(&old_options, "nhan_vat=ho_ly\nco_meo=0\n").unwrap();
        set_reg(OLD_UNINSTALL, "DisplayName", Some("Mèo Mun"));
        set_reg(RUN, "MeoMun", Some("\"C:\\Ban cu\\MeoMun.exe\""));
        r.check(silent(&old.join("mouse-cursor-cai-dat.exe")), "Cài im lặng");
        r.check(exe.exists() && dir.join("Go-cai-dat.exe").exists(), "Có tệp trong thư mục cài");
        if !exe.exists() {
            println!("\nBộ cài không chạy được, dừng ở đây.");
            return 1;
        }
        r.check(menu.join("mouse-cursor.lnk").exists() && menu.join("Khôi phục con trỏ chuột.lnk").exists(), "Có trong Start menu");
        r.check(version() == old_version, "Có trong danh sách app của Windows, đúng số bản");
        r.check(reg(RUN, "mouse-cursor") == Some(format!("\"{}\"", exe.display())), "Bản tên cũ có mở cùng Windows thì chuyển sang bản mới");
        let left = old_dir.exists() || old_menu.exists() || old_options.exists();
        r.check(!left && reg(OLD_UNINSTALL, "DisplayName").is_none() && reg(RUN, "MeoMun").is_none(), "Bản tên cũ được dọn sạch");
        r.check(std::fs::read_to_string(&options).is_ok_and(|t| t.contains("nhan_vat=ho_ly")), "Giữ tuỳ chọn của bản tên cũ");

        let empty = grab();
        let start = || {
            Command::new(&exe).current_dir(&roaming).spawn().is_ok() && wait(15, || running() != 0)
        };
        r.check(start(), "Mở app");
        let hidden = pointer().flags;
        unsafe { SetCursorPos(500, 400) };
        nudge(-40, -30);
        let seen = wait(10, || {
            nudge(3, 2);
            unsafe { IsWindowVisible(window("mouse-cursor.ConMeo")) != 0 }
        });
        let c = pointer();
        println!("  con trỏ: cờ {hidden} trước khi đẩy chuột, {} sau đó, ở ({}, {}); máy có chuột: {}", c.flags, c.ptScreenPos.x, c.ptScreenPos.y, unsafe { GetSystemMetrics(SM_MOUSEPRESENT) });
        if !seen && c.flags & CURSOR_SHOWING == 0 {
            // Con trỏ bị giấu thì app cũng giấu con vật, đúng như khi xem phim
            r.add('-', "Con vật hiện trên màn hình (máy này không gắn chuột, Windows đang giấu con trỏ)");
        } else {
            r.check(seen, "Con vật hiện trên màn hình");
        }
        std::thread::sleep(Duration::from_millis(1500));
        let shot = grab();
        save(&shot, &here.join("man-hinh.bmp"));
        if seen {
            let n = painted(&empty, &shot);
            r.check(n > 400, &format!("Con vật được vẽ ra thật ({n} pixel)"));
        }
        cursor(&mut r, wait(5, || arrow() != before), "Mũi tên đổi thành chấm đen");

        let first = running();
        let setup_url = "/tep/bo-cai";
        r.check(wait(30, || times("/tep/cap-nhat.txt") >= 2) && running() == first, "Chưa có bản nào trên máy chủ thì chạy bình thường");
        // Bản mới bị sửa hoặc tải thiếu: mã SHA-256 không khớp
        let (a, b) = manifest.split_once("sha256=").unwrap();
        let flip = if b.starts_with('0') { '1' } else { '0' };
        *MANIFEST.lock().unwrap() = Some(format!("{a}sha256={flip}{}", &b[1..]));
        r.check(wait(30, || times(setup_url) >= 1), "Thấy bản mới thì tải về");
        std::thread::sleep(Duration::from_secs(6));
        r.check(version() == old_version && running() == first, "Tệp sai mã SHA-256 thì không cài");
        // Phần mềm khác (thường là diệt virus) đang giữ mouse-cursor.exe: không thay được thì bản cũ phải tự mở lại
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&exe); // 1 = chỉ cho đọc chung
        *MANIFEST.lock().unwrap() = Some(manifest.clone());
        r.check(held.is_ok() && wait(60, || running() != 0 && running() != first) && version() == old_version, "Không thay được tệp thì mở lại bản cũ");
        drop(held);
        let first = running();
        // Từ đây app tự lo: tải, chờ máy rảnh, cài, mở lại. Không bấm gì.
        r.check(wait(60, || version() == "99.0.0"), "Tự cập nhật lên bản mới, không phải bấm gì");
        r.check(wait(20, || running() != 0 && running() != first), "App tự mở lại sau khi cập nhật");
        r.check(!dir.join("mouse-cursor.cu").exists() && !dir.join("mouse-cursor.moi").exists(), "Không để sót tệp tạm");
        r.check(reg(RUN, "mouse-cursor").is_some() && options.exists(), "Giữ tuỳ chọn đã lưu");
        cursor(&mut r, wait(5, || arrow() != before), "Sau khi cập nhật vẫn là chấm đen");
        let asked = times(setup_url);
        std::thread::sleep(Duration::from_secs(8));
        r.check(times(setup_url) == asked && version() == "99.0.0", "Đang là bản mới nhất thì không cài lại");

        r.check(close(), "Thoát app");
        cursor(&mut r, wait(5, || arrow() == before), "Thoát thì mũi tên trở lại");
        // Mở app với từng nhân vật khác, xem có đọc đúng tuỳ chọn và vẽ ra không
        for (key, name) in [("meo", "Mèo đen"), ("qua_cam", "Quả cam"), ("phu_thuy", "Phù thủy nhỏ"), ("nguoi_may", "Người máy"), ("chuot_hong", "Chuột hồng")] {
            let text = std::fs::read_to_string(&options).unwrap_or_default();
            let rest: String = text.lines().filter(|l| !l.starts_with("nhan_vat=")).map(|l| format!("{l}\n")).collect();
            std::fs::write(&options, format!("nhan_vat={key}\n{rest}")).unwrap();
            let empty = grab();
            let up = start() && wait(10, || {
                nudge(3, 2);
                unsafe { IsWindowVisible(window("mouse-cursor.ConMeo")) != 0 }
            });
            std::thread::sleep(Duration::from_millis(1500));
            let shot = grab();
            save(&shot, &here.join(format!("man-hinh-{key}.bmp")));
            let n = if up { painted(&empty, &shot) } else { 0 };
            let kept = std::fs::read_to_string(&options).is_ok_and(|t| t.contains(&format!("nhan_vat={key}\n")));
            r.check(close() && kept && n > 400, &format!("{name} được vẽ ra thật ({n} pixel)"));
        }

        r.check(start(), "Mở lại");
        cursor(&mut r, wait(5, || arrow() != before), "Lại thành chấm đen");
        unsafe {
            let h = OpenProcess(PROCESS_TERMINATE, 0, running());
            TerminateProcess(h, 1);
            CloseHandle(h);
        }
        r.check(wait(10, || running() == 0), "Tắt ngang app");
        cursor(&mut r, wait(10, || arrow() == before), "Bị tắt ngang thì mũi tên vẫn trở lại");

        r.check(start(), "Mở lại rồi gỡ khi app đang chạy");
        // _?= để trình gỡ chạy tại chỗ, nhờ vậy biết lúc nào nó xong
        let gone = Command::new(dir.join("Go-cai-dat.exe")).arg("/S").arg(format!("_?={}", dir.display())).status().is_ok_and(|s| s.success());
        r.check(gone && running() == 0 && !exe.exists(), "Gỡ app");
        r.check(!menu.exists() && reg(UNINSTALL, "DisplayName").is_none() && reg(RUN, "mouse-cursor").is_none() && !options.exists(), "Gỡ xong không để sót gì");
        cursor(&mut r, wait(5, || arrow() == before), "Gỡ xong mũi tên trở lại");
        let _ = std::fs::remove_file(dir.join("Go-cai-dat.exe"));
        let _ = std::fs::remove_dir(&dir);

        let bad = r.0.iter().filter(|l| l.0 == '✗').count();
        println!("\n{}", if bad == 0 { "Đạt.".to_string() } else { format!("{bad} mục không đạt.") });
        let text: String = r.0.iter().map(|(m, t)| format!("{m} {t}\n")).collect();
        let _ = std::fs::write(here.join("ket-qua.txt"), text);
        (bad > 0) as i32
    }
}
