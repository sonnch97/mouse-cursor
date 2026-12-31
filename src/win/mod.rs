//! Lớp Windows: cửa sổ trong suốt click xuyên qua được, thay con trỏ hệ thống, biểu tượng khay.
mod cursors;
mod http;
mod settings;
mod update;

use meo::brain::{Cat, Input, Pace, LEFT, MIDDLE, RIGHT};
use meo::icon;
use meo::render::{Renderer, Scene, Skin, FEET};
use meo::update::Manifest;
use http::Fail;
use settings::Settings;
use std::cell::RefCell;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
use update::{Done, Mode};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::DwmFlush;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const MUTEX: &str = "Local\\mouse-cursor.DangChay";
const CLASS_CTRL: &str = "mouse-cursor.DieuKhien";
const CLASS_CAT: &str = "mouse-cursor.ConMeo";
/// Trước bản 1.5 app tên là Mèo Mun. Giữ thêm khoá tên cũ để hai bản không chạy cùng lúc.
const OLD_MUTEX: &str = "Local\\MeoMun.DangChay";
const OLD_CLASS_CTRL: &str = "MeoMun.DieuKhien";
const WM_TRAY: u32 = WM_APP + 1;
const HOTKEY: i32 = 1;
const MENU_TIMER: usize = 1;
const UPDATE_TIMER: usize = 2;

const ID_TOGGLE: usize = 10;
const ID_DOT: usize = 11;
const ID_TEXT: usize = 12;
const ID_AUTORUN: usize = 13;
const ID_QUIT: usize = 14;
const ID_CHECK: usize = 15;
const ID_AUTO: usize = 16;
const ID_SIZE: usize = 20; // 20..23
const ID_SKIN: usize = 30; // cộng thứ tự trong Skin::ALL

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

struct App {
    cat: Cat,
    ren: Renderer,
    set: Settings,
    /// Có tiến trình canh hay không; không có thì không thay con trỏ hệ thống.
    guarded: bool,
    paused: bool,
    ctrl: HWND,
    overlay: HWND,
    tray_icon: HICON,
    dc: HDC,
    dib: HBITMAP,
    old_bmp: HGDIOBJ,
    bits: *mut u32,
    dib_size: usize,
    ibeam: HCURSOR,
    monitor: HMONITOR,
    dpi: f32,
    dpi_checked: Instant,
    last: Instant,
    last_draw: Instant,
    top_checked: Instant,
    shown: bool,
    was_down: [bool; 3],
    last_pos: POINT,
    pace: Pace,
    hotkey: bool,
    taskbar_msg: u32,
    /// Đang hỏi hoặc đang tải bản mới ở luồng khác.
    busy: bool,
    /// Bản mới đã tải xong, chờ lúc máy rảnh để cài.
    ready: Option<update::Ready>,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Chạy `f` với App; bỏ qua nếu App đang bận (tin nhắn lồng nhau).
fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

pub fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--canh") => return guard(args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0)),
        Some("--khoi-phuc") => {
            // Tắt bản đang chạy (nếu có) rồi trả lại con trỏ của Windows
            unsafe {
                let w = FindWindowW(wide(CLASS_CTRL).as_ptr(), null());
                if !w.is_null() {
                    PostMessageW(w, WM_CLOSE, 0, 0);
                    std::thread::sleep(Duration::from_millis(400));
                }
            }
            return cursors::restore();
        }
        Some("--cap-nhat") => return update::ask_running(CLASS_CTRL),
        _ => {}
    }
    unsafe { run(args.first().is_some_and(|a| a == "--vua-cap-nhat")) }
}

/// Tiến trình canh: chờ app chính kết thúc (kể cả bị tắt ngang) rồi trả lại con trỏ.
fn guard(pid: u32) {
    unsafe {
        let h = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if !h.is_null() {
            WaitForSingleObject(h, INFINITE);
            CloseHandle(h);
        }
        let m = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, wide(MUTEX).as_ptr());
        if m.is_null() {
            cursors::restore();
        } else {
            CloseHandle(m); // đã có bản mới chạy, để bản đó lo
        }
    }
}

unsafe fn run(just_updated: bool) {
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

    let mutex = CreateMutexW(null(), 1, wide(MUTEX).as_ptr());
    if GetLastError() == ERROR_ALREADY_EXISTS {
        let r = MessageBoxW(
            null_mut(),
            wide("mouse-cursor đang chạy rồi. Bạn muốn tắt và trả lại con trỏ chuột bình thường không?").as_ptr(),
            wide("mouse-cursor").as_ptr(),
            MB_YESNO | MB_ICONQUESTION | MB_SETFOREGROUND,
        );
        if r == IDYES {
            let w = FindWindowW(wide(CLASS_CTRL).as_ptr(), null());
            if !w.is_null() {
                PostMessageW(w, WM_CLOSE, 0, 0);
            }
        }
        return;
    }

    // Bản tên cũ đang chạy thì tắt nó. Tiến trình canh của nó thấy khoá này nên không trả con trỏ về mũi tên nữa.
    let old_mutex = CreateMutexW(null(), 0, wide(OLD_MUTEX).as_ptr());
    let old = FindWindowW(wide(OLD_CLASS_CTRL).as_ptr(), null());
    if !old.is_null() {
        PostMessageW(old, WM_CLOSE, 0, 0);
        for _ in 0..30 {
            if FindWindowW(wide(OLD_CLASS_CTRL).as_ptr(), null()).is_null() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        std::thread::sleep(Duration::from_millis(200)); // cửa sổ đóng trước, con trỏ được trả lại ngay sau đó
    }

    let inst = GetModuleHandleW(null());
    let icon = LoadIconW(inst, 1 as *const u16);
    for (name, proc_) in [(CLASS_CTRL, ctrl_proc as WndProcFn), (CLASS_CAT, cat_proc as WndProcFn)] {
        let n = wide(name);
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(proc_),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: inst,
            hIcon: icon,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: n.as_ptr(),
        };
        RegisterClassW(&wc);
    }
    let title = wide("mouse-cursor");
    let ctrl = CreateWindowExW(
        WS_EX_TOOLWINDOW,
        wide(CLASS_CTRL).as_ptr(),
        title.as_ptr(),
        WS_POPUP,
        0,
        0,
        0,
        0,
        null_mut(),
        null_mut(),
        inst,
        null(),
    );
    let overlay = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        wide(CLASS_CAT).as_ptr(),
        title.as_ptr(),
        WS_POPUP,
        0,
        0,
        1,
        1,
        null_mut(),
        null_mut(),
        inst,
        null(),
    );
    if ctrl.is_null() || overlay.is_null() {
        return;
    }

    let first_time = !settings::exists();
    let set = Settings::load();
    let screen = GetDC(null_mut());
    let dc = CreateCompatibleDC(screen);
    ReleaseDC(null_mut(), screen);
    let now = Instant::now();
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(1);
    let hotkey = RegisterHotKey(ctrl, HOTKEY, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'M' as u32) != 0;

    // Bật tiến trình canh TRƯỚC khi đụng vào con trỏ hệ thống
    let guarded = spawn_guard();
    let app = App {
        cat: Cat::with_skin(seed, set.skin),
        ren: Renderer::default(),
        set,
        guarded,
        paused: false,
        ctrl,
        overlay,
        tray_icon: null_mut(),
        dc,
        dib: null_mut(),
        old_bmp: null_mut(),
        bits: null_mut(),
        dib_size: 0,
        ibeam: LoadCursorW(null_mut(), IDC_IBEAM),
        monitor: null_mut(),
        dpi: 96.0,
        dpi_checked: now,
        last: now,
        last_draw: now,
        top_checked: now,
        shown: false,
        was_down: [false; 3],
        last_pos: POINT { x: 0, y: 0 },
        pace: Pace::Busy,
        hotkey,
        taskbar_msg: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
        busy: false,
        ready: None,
    };
    APP.with(|a| *a.borrow_mut() = Some(app));
    with_app(|a| {
        a.dot_cursor();
        a.draw_tray_icon();
        let hello = if just_updated {
            Some(("Đã cập nhật", format!("mouse-cursor vừa lên bản {}.", update::CURRENT)))
        } else if first_time {
            Some((
                "mouse-cursor đã chạy",
                if a.hotkey {
                    "Bấm Ctrl+Alt+M để bật/tắt nhanh. Muốn thoát hẳn, bấm biểu tượng cạnh đồng hồ rồi chọn Thoát.".into()
                } else {
                    "Muốn tắt, bấm biểu tượng cạnh đồng hồ rồi chọn Thoát.".to_string()
                },
            ))
        } else {
            None
        };
        a.tray(NIM_ADD, hello);
        a.set.save();
    });
    if update::enabled() {
        SetTimer(ctrl, UPDATE_TIMER, update::TIMER_MS, None);
    }

    let timer = CreateWaitableTimerExW(null(), null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS);
    'main: loop {
        let mut msg: MSG = std::mem::zeroed();
        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
            if msg.message == WM_QUIT {
                break 'main;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let (paused, pace, last) = with_app(|a| {
            if !a.paused {
                a.tick();
            }
            (a.paused, a.pace, a.last_draw)
        })
        .unwrap_or((true, Pace::Hidden, now));
        if paused {
            WaitMessage();
            continue;
        }
        match pace {
            Pace::Busy => frame_wait(last, timer),
            Pace::Calm | Pace::Sleeping => sleep_or_message(33),
            Pace::Hidden => sleep_or_message(40),
        }
    }

    with_app(|a| {
        a.tray(NIM_DELETE, None);
        DestroyIcon(a.tray_icon);
    });
    cursors::restore();
    UnregisterHotKey(ctrl, HOTKEY);
    if !timer.is_null() {
        CloseHandle(timer);
    }
    CloseHandle(old_mutex);
    CloseHandle(mutex);
}

type WndProcFn = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

fn spawn_guard() -> bool {
    use std::os::windows::process::CommandExt;
    let Ok(exe) = std::env::current_exe() else { return false };
    std::process::Command::new(exe)
        .arg("--canh")
        .arg(std::process::id().to_string())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .is_ok()
}

unsafe fn sleep_or_message(ms: u32) {
    MsgWaitForMultipleObjectsEx(0, null(), ms, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
}

/// Chờ tới khung kế tiếp: bám nhịp màn hình, nhưng không vẽ quá khoảng 80 khung mỗi giây.
unsafe fn frame_wait(last: Instant, timer: HANDLE) {
    const MIN: Duration = Duration::from_micros(11_500);
    for _ in 0..8 {
        let t = Instant::now();
        let ok = DwmFlush() == 0;
        if !ok || t.elapsed() < Duration::from_micros(300) && last.elapsed() < MIN {
            break; // DWM không chờ được (máy ảo, điều khiển từ xa): dùng bộ hẹn giờ
        }
        if last.elapsed() >= MIN {
            return;
        }
    }
    let left = Duration::from_micros(16_000).saturating_sub(last.elapsed());
    if left < Duration::from_micros(500) {
        return;
    }
    let due = -((left.as_micros() as i64) * 10);
    if !timer.is_null() && SetWaitableTimer(timer, &due, 0, None, null(), 0) != 0 {
        WaitForSingleObject(timer, 100);
    } else {
        Sleep(left.as_millis() as u32);
    }
}

impl App {
    unsafe fn tick(&mut self) {
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32();
        self.last = now;

        let mut ci: CURSORINFO = std::mem::zeroed();
        ci.cbSize = std::mem::size_of::<CURSORINFO>() as u32;
        let ok = GetCursorInfo(&mut ci) != 0;
        let visible = ok && ci.flags & CURSOR_SHOWING != 0;
        let text = self.set.hide_on_text && ci.hCursor == self.ibeam;
        let show = visible && !text;
        let pos = if ok { ci.ptScreenPos } else { self.last_pos };
        let moved = pos.x != self.last_pos.x || pos.y != self.last_pos.y;
        self.last_pos = pos;

        let mut down = [false; 3];
        let mut pressed = [false; 3];
        for (vk, n) in [(VK_LBUTTON, LEFT), (VK_RBUTTON, RIGHT), (VK_MBUTTON, MIDDLE)] {
            let s = GetAsyncKeyState(vk as i32);
            down[n] = s < 0;
            let tapped = s & 1 != 0; // chạm nhanh giữa hai lần hỏi
            pressed[n] = (down[n] || tapped) && !self.was_down[n];
        }
        self.was_down = down;

        if moved || self.monitor.is_null() || now - self.dpi_checked > Duration::from_secs(2) {
            let m = MonitorFromPoint(pos, MONITOR_DEFAULTTONEAREST);
            if m != self.monitor || now - self.dpi_checked > Duration::from_secs(2) {
                self.monitor = m;
                self.dpi_checked = now;
                let (mut x, mut y) = (96u32, 96u32);
                if GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y) == 0 {
                    self.dpi = x as f32;
                }
            }
        }
        let unit = 48.0 * self.set.scale() * self.dpi / 96.0;
        let shot = self.cat.step(&Input { dt, dot: (pos.x as f32, pos.y as f32), unit, down, pressed, show });
        self.pace = shot.pace;

        if shot.pace == Pace::Hidden {
            if self.shown {
                ShowWindow(self.overlay, SW_HIDE);
                self.shown = false;
            }
            self.last_draw = now;
            return;
        }
        // Lúc ngủ chỉ cần khoảng 12 khung mỗi giây
        if shot.pace == Pace::Sleeping && now - self.last_draw < Duration::from_millis(80) {
            return;
        }
        self.last_draw = now;

        let size = Renderer::window_size(unit);
        let (wx, wy) = (shot.feet.0 - size as f32 * FEET.0, shot.feet.1 - size as f32 * FEET.1);
        let (px, py) = (wx.floor(), wy.floor());
        self.ren.render(&Scene {
            skin: self.set.skin,
            pose: &shot.pose,
            yaw: shot.yaw,
            unit,
            sub: (wx - px, wy - py),
            face: shot.face,
            alpha: shot.alpha,
            ticks: shot.ticks,
        });
        self.present(px as i32, py as i32, size);
        if !self.shown {
            ShowWindow(self.overlay, SW_SHOWNOACTIVATE);
            self.shown = true;
            self.raise();
        }
        if now - self.top_checked > Duration::from_secs(1) {
            self.top_checked = now;
            self.raise();
        }
    }

    unsafe fn raise(&self) {
        SetWindowPos(self.overlay, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
    }

    unsafe fn present(&mut self, x: i32, y: i32, size: usize) {
        if self.dib_size != size {
            let mut bi: BITMAPINFO = std::mem::zeroed();
            bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            bi.bmiHeader.biWidth = size as i32;
            bi.bmiHeader.biHeight = -(size as i32);
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            bi.bmiHeader.biCompression = BI_RGB;
            let mut bits = null_mut();
            let bmp = CreateDIBSection(self.dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bmp.is_null() || bits.is_null() {
                return;
            }
            let old = SelectObject(self.dc, bmp);
            if self.dib.is_null() {
                self.old_bmp = old;
            } else {
                DeleteObject(self.dib);
            }
            self.dib = bmp;
            self.bits = bits as *mut u32;
            self.dib_size = size;
        }
        // Bitmap có đúng size*size pixel, bằng với bộ đệm của Renderer
        std::ptr::copy_nonoverlapping(self.ren.buf.as_ptr(), self.bits, size * size);
        let dst = POINT { x, y };
        let src = POINT { x: 0, y: 0 };
        let sz = SIZE { cx: size as i32, cy: size as i32 };
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        UpdateLayeredWindow(self.overlay, null_mut(), &dst, &sz, self.dc, &src, 0, &blend, ULW_ALPHA);
    }

    /// Vẽ mặt nhân vật đang chọn làm biểu tượng cạnh đồng hồ.
    fn draw_tray_icon(&mut self) {
        unsafe {
            let n = GetSystemMetrics(SM_CXSMICON).clamp(16, 64) as usize;
            let new = cursors::from_pixels(&icon::draw(self.set.skin, n), n, true);
            if !new.is_null() {
                let old = std::mem::replace(&mut self.tray_icon, new);
                if !old.is_null() {
                    self.tray(NIM_MODIFY, None);
                    DestroyIcon(old);
                }
            }
        }
    }

    fn tray(&self, action: u32, hello: Option<(&str, String)>) {
        unsafe {
            let mut n: NOTIFYICONDATAW = std::mem::zeroed();
            n.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            n.hWnd = self.ctrl;
            n.uID = 1;
            n.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
            n.uCallbackMessage = WM_TRAY;
            n.hIcon = if self.tray_icon.is_null() { LoadIconW(null_mut(), IDI_APPLICATION) } else { self.tray_icon };
            let tip = if self.paused { "mouse-cursor (đang nghỉ)" } else { "mouse-cursor: bấm để mở menu, đổi nhân vật" };
            put(&mut n.szTip, tip);
            if let Some((title, text)) = hello {
                n.uFlags |= NIF_INFO;
                n.dwInfoFlags = NIIF_USER;
                put(&mut n.szInfoTitle, title);
                put(&mut n.szInfo, &text);
            }
            Shell_NotifyIconW(action, &n);
        }
    }

    fn dot_cursor(&self) {
        if self.set.dot && self.guarded && !self.paused {
            cursors::apply();
        }
    }

    fn set_paused(&mut self, p: bool) {
        self.paused = p;
        if p {
            cursors::restore();
            unsafe { ShowWindow(self.overlay, SW_HIDE) };
            self.shown = false;
        } else {
            self.dot_cursor();
            self.last = Instant::now();
        }
        self.tray(NIM_MODIFY, None);
    }

    fn command(&mut self, id: usize) {
        match id {
            ID_TOGGLE => self.set_paused(!self.paused),
            ID_DOT => {
                self.set.dot = !self.set.dot;
                if !self.set.dot {
                    cursors::restore();
                }
                self.dot_cursor();
            }
            ID_TEXT => self.set.hide_on_text = !self.set.hide_on_text,
            ID_AUTORUN => settings::set_autorun(!settings::autorun()),
            ID_AUTO => self.set.update.auto = !self.set.update.auto,
            ID_QUIT => unsafe {
                PostMessageW(self.ctrl, WM_CLOSE, 0, 0);
            },
            s if (ID_SIZE..ID_SIZE + 4).contains(&s) => self.set.size = s - ID_SIZE,
            s if (ID_SKIN..ID_SKIN + Skin::ALL.len()).contains(&s) => {
                let skin = Skin::ALL[s - ID_SKIN];
                if skin != self.set.skin {
                    self.set.skin = skin;
                    self.cat.skin = skin;
                    self.cat.appear();
                    self.draw_tray_icon();
                }
            }
            _ => {}
        }
        self.set.save();
    }

    /// Mỗi phút một lần: đến hạn thì hỏi bản mới, có sẵn bản mới và máy đang rảnh thì cài.
    fn update_tick(&mut self) {
        if !self.set.update.auto || !update::installed() || self.busy {
            return;
        }
        if self.ready.is_some() {
            // Đang cho nghỉ thì khoan, vì mở lại xong con vật sẽ hiện ra
            if update::idle() && !self.paused {
                self.install();
            }
        } else if self.set.update.check_due() {
            update::clean();
            self.start_check(Mode::Quiet);
        }
    }

    fn start_check(&mut self, mode: Mode) {
        if !self.busy {
            self.busy = true;
            let skip = if mode == Mode::Quiet { self.set.update.gave_up() } else { None };
            update::check(self.ctrl, mode, skip);
        }
    }

    /// Chạy bộ cài đã tải rồi thoát; bộ cài chờ app tắt hẳn, thay tệp và mở lại app.
    fn install(&mut self) -> bool {
        let Some(r) = self.ready.take() else { return false };
        self.set.update.trying(r.manifest.version);
        self.set.save();
        let ok = update::launch(&r);
        if ok {
            unsafe { PostMessageW(self.ctrl, WM_CLOSE, 0, 0) };
        }
        ok
    }
}

/// Hộp thoại; con vật vẫn cử động trong lúc hộp mở. Không gọi khi đang mượn App.
unsafe fn dialog(hwnd: HWND, text: &str, flags: u32) -> i32 {
    SetTimer(hwnd, MENU_TIMER, 16, None);
    let r = MessageBoxW(null_mut(), wide(text).as_ptr(), wide("mouse-cursor").as_ptr(), flags | MB_SETFOREGROUND);
    KillTimer(hwnd, MENU_TIMER);
    r
}

/// Bấm "Kiểm tra bản mới" trong menu.
unsafe fn check_now(hwnd: HWND) {
    match with_app(|a| a.ready.clone()).flatten() {
        Some(r) => offer(hwnd, &r.manifest),
        None => {
            with_app(|a| a.start_check(Mode::Ask));
        }
    }
}

unsafe fn offer(hwnd: HWND, m: &Manifest) {
    let news = if m.notes.is_empty() { String::new() } else { format!("\n\n{}", m.notes) };
    let q = format!("Đã có bản {} (bạn đang dùng {}).{news}\n\nCập nhật ngay? App sẽ tắt vài giây rồi tự mở lại.", m.version, update::CURRENT);
    if dialog(hwnd, &q, MB_YESNO | MB_ICONQUESTION) != IDYES {
        return;
    }
    let have = with_app(|a| a.ready.is_some()).unwrap_or(false);
    if have {
        if with_app(|a| a.install()) == Some(false) {
            trouble(hwnd);
        }
    } else {
        with_app(|a| {
            if !a.busy {
                a.busy = true;
                update::download(a.ctrl, m.clone());
            }
        });
    }
}

unsafe fn trouble(hwnd: HWND) {
    if dialog(hwnd, "Chưa cập nhật được. Bạn muốn mở trang tải để tự cài không?", MB_YESNO | MB_ICONWARNING) == IDYES {
        ShellExecuteW(null_mut(), null(), wide(&update::page()).as_ptr(), null(), null(), SW_SHOWNORMAL);
    }
}

/// Luồng nền đã xong việc hỏi hoặc tải.
unsafe fn update_done(hwnd: HWND) {
    let Some(done) = update::take_done() else { return };
    with_app(|a| {
        a.busy = false;
        match &done {
            Done::Failed(..) => a.set.update.retry_soon(),
            _ => a.set.update.checked(),
        }
        a.set.save();
    });
    match done {
        Done::Latest(Mode::Ask) => {
            dialog(hwnd, &format!("Bạn đang dùng bản mới nhất ({}).", update::CURRENT), MB_OK | MB_ICONINFORMATION);
        }
        Done::Available(m) => offer(hwnd, &m),
        Done::Ready(r, mode) => {
            with_app(|a| a.ready = Some(r));
            // Chế độ Quiet thì để đó, update_tick sẽ cài lúc máy rảnh
            if mode != Mode::Quiet && with_app(|a| a.install()) == Some(false) {
                trouble(hwnd);
            }
        }
        Done::Failed(Fail::Net, Mode::Ask) => {
            dialog(hwnd, "Không kết nối được tới GitHub. Bạn kiểm tra mạng rồi thử lại nhé.", MB_OK | MB_ICONWARNING);
        }
        Done::Failed(Fail::Status(404), Mode::Ask) => {
            dialog(hwnd, "Chưa có bản nào được phát hành trên GitHub.", MB_OK | MB_ICONINFORMATION);
        }
        Done::Failed(_, Mode::Ask) => trouble(hwnd),
        _ => {}
    }
}

fn put<const N: usize>(dst: &mut [u16; N], s: &str) {
    for (d, c) in dst.iter_mut().take(N - 1).zip(s.encode_utf16()) {
        *d = c;
    }
}

/// Mở menu ở vị trí chuột. App không được mượn trong lúc menu mở vì menu tự chạy vòng tin nhắn.
unsafe fn open_menu(hwnd: HWND) {
    let Some((paused, set, hotkey, busy, ready)) = with_app(|a| (a.paused, a.set.clone(), a.hotkey, a.busy, a.ready.as_ref().map(|r| r.manifest.version))) else { return };
    let menu = CreatePopupMenu();
    let sizes = CreatePopupMenu();
    let skins = CreatePopupMenu();
    let who = set.skin.names().1;
    let add = |m: HMENU, id: usize, on: bool, text: &str| {
        AppendMenuW(m, MF_STRING | if on { MF_CHECKED } else { 0 }, id, wide(text).as_ptr());
    };
    for (i, name) in ["Nhỏ", "Vừa", "Lớn", "Rất lớn"].iter().enumerate() {
        add(sizes, ID_SIZE + i, set.size == i, name);
    }
    for (i, k) in Skin::ALL.into_iter().enumerate() {
        add(skins, ID_SKIN + i, set.skin == k, k.names().0);
    }
    let key = if hotkey { "\tCtrl+Alt+M" } else { "" };
    add(menu, ID_TOGGLE, false, &if paused { format!("Gọi {who} ra{key}") } else { format!("Cho {who} nghỉ{key}") });
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    AppendMenuW(menu, MF_POPUP, skins as usize, wide("Nhân vật").as_ptr());
    AppendMenuW(menu, MF_POPUP, sizes as usize, wide(&format!("Cỡ {who}")).as_ptr());
    add(menu, ID_DOT, set.dot, "Đổi mũi tên thành chấm đen");
    add(menu, ID_TEXT, set.hide_on_text, &format!("Ẩn {who} khi trỏ vào ô nhập chữ"));
    add(menu, ID_AUTORUN, settings::autorun(), "Mở cùng Windows");
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    if update::enabled() {
        let text = match ready {
            Some(v) => format!("Cập nhật lên bản {v}"),
            None if busy => "Đang tìm bản mới...".to_string(),
            None => format!("Kiểm tra bản mới (đang dùng {})", update::CURRENT),
        };
        AppendMenuW(menu, MF_STRING | if busy { MF_GRAYED } else { 0 }, ID_CHECK, wide(&text).as_ptr());
        if update::installed() {
            add(menu, ID_AUTO, set.update.auto, "Tự cập nhật");
        }
    } else {
        AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, wide(&format!("Bản {} (tự dựng, không tự cập nhật)", update::CURRENT)).as_ptr());
    }
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    add(menu, ID_QUIT, false, "Thoát");
    let mut p = POINT { x: 0, y: 0 };
    GetCursorPos(&mut p);
    SetForegroundWindow(hwnd);
    SetTimer(hwnd, MENU_TIMER, 16, None); // mèo vẫn cử động khi menu đang mở
    let id = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY, p.x, p.y, 0, hwnd, null());
    KillTimer(hwnd, MENU_TIMER);
    PostMessageW(hwnd, WM_NULL, 0, 0);
    DestroyMenu(menu);
    match id as usize {
        0 => {}
        ID_CHECK => check_now(hwnd),
        id => {
            with_app(|a| a.command(id));
        }
    }
}

unsafe extern "system" fn cat_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_NCHITTEST => HTTRANSPARENT as LRESULT,
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        _ => DefWindowProcW(h, m, w, l),
    }
}

unsafe extern "system" fn ctrl_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_TRAY => {
            if matches!(l as u32, WM_RBUTTONUP | WM_LBUTTONUP) {
                open_menu(h);
            }
            0
        }
        WM_TIMER if w == MENU_TIMER => {
            with_app(|a| {
                if !a.paused {
                    a.tick();
                }
            });
            0
        }
        WM_TIMER if w == UPDATE_TIMER => {
            with_app(|a| a.update_tick());
            0
        }
        update::WM_DONE => {
            update_done(h);
            0
        }
        update::WM_NOW => {
            if update::enabled() {
                with_app(|a| a.start_check(Mode::Now));
            }
            0
        }
        WM_HOTKEY => {
            with_app(|a| a.command(ID_TOGGLE));
            0
        }
        // Người dùng đổi bộ con trỏ hoặc màn hình: đặt lại chấm đen
        WM_SETTINGCHANGE if w as u32 == SPI_SETCURSORS => {
            with_app(|a| a.dot_cursor());
            0
        }
        WM_DISPLAYCHANGE => {
            with_app(|a| {
                a.monitor = null_mut();
                a.dot_cursor();
            });
            0
        }
        WM_ENDSESSION if w != 0 => {
            cursors::restore();
            0
        }
        WM_CLOSE => {
            DestroyWindow(h);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => {
            // Explorer khởi động lại thì thêm lại biểu tượng khay
            if m != 0 && with_app(|a| a.taskbar_msg == m).unwrap_or(false) {
                with_app(|a| a.tray(NIM_ADD, None));
            }
            DefWindowProcW(h, m, w, l)
        }
    }
}
