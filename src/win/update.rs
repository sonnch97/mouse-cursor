//! Tự cập nhật từ GitHub Releases.
//!
//! Địa chỉ kho được ghi cứng vào app lúc dựng, nên app chỉ tải từ đúng kho đó, qua https.
//! Bộ cài tải về phải đúng kích thước và mã SHA-256 ghi trong `cap-nhat.txt` thì mới được chạy.
use super::http::{self, Fail};
use super::wide;
use meo::update::{Manifest, Version, MANIFEST, MAX_SETUP, SETUP};
use std::io::Read;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::ptr::null;
use std::sync::Mutex;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Security::Cryptography::{BCryptHash, BCRYPT_SHA256_ALG_HANDLE};
use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW, WM_APP};

/// `ten/kho` trên GitHub. GitHub Actions điền lúc dựng; bản tự dựng để trống thì không tự cập nhật.
const REPO: Option<&str> = option_env!("MOUSE_CURSOR_KHO");
/// Chỉ đặt khi dựng bản chạy thử với máy chủ giả (`dong-goi.sh thu`). Lúc đó mọi khoảng chờ cũng rút ngắn.
const TEST_HOST: Option<&str> = option_env!("MOUSE_CURSOR_MAY_CHU_THU");
pub const CURRENT: &str = match option_env!("MOUSE_CURSOR_BAN_THU") {
    Some(v) => v,
    None => env!("CARGO_PKG_VERSION"),
};

const TESTING: bool = TEST_HOST.is_some();
/// Bao lâu xem lại một lần (hẹn giờ của cửa sổ điều khiển).
pub const TIMER_MS: u32 = if TESTING { 1_000 } else { 60_000 };
/// Hỏi GitHub mỗi ngày một lần; mất mạng thì một giờ sau hỏi lại.
const CHECK_EVERY: u64 = if TESTING { 5 } else { 20 * 3600 };
const RETRY_AFTER: u64 = if TESTING { 5 } else { 3600 };
/// Chỉ tự cài khi chuột và bàn phím đã yên chừng này, để không làm con vật biến mất giữa chừng.
const IDLE_MS: u32 = if TESTING { 3_000 } else { 180_000 };
/// Một bản cài hỏng nhiều lần (ví dụ bị phần mềm diệt virus chặn) thì thôi không tự thử nữa.
const MAX_TRIES: u32 = 3;

/// Gửi tới cửa sổ điều khiển khi việc nền xong; kết quả nằm trong `INBOX`.
pub const WM_DONE: u32 = WM_APP + 2;
/// `mouse-cursor.exe --cap-nhat` gửi tới bản đang chạy: tìm và cài ngay, không hỏi.
pub const WM_NOW: u32 = WM_APP + 3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    /// Tự kiểm tra: tải sẵn, chờ lúc máy rảnh rồi cài, không làm phiền.
    Quiet,
    /// Người dùng bấm trong menu: báo kết quả và hỏi trước khi cài.
    Ask,
    /// Tải và cài ngay.
    Now,
}

/// Bộ cài đã tải về và đã kiểm.
#[derive(Clone)]
pub struct Ready {
    pub manifest: Manifest,
    path: PathBuf,
}

pub enum Done {
    Latest(Mode),
    Available(Manifest),
    Ready(Ready, Mode),
    Failed(Fail, Mode),
}

static INBOX: Mutex<Option<Done>> = Mutex::new(None);

pub fn take_done() -> Option<Done> {
    INBOX.lock().ok()?.take()
}

pub fn enabled() -> bool {
    REPO.is_some_and(|r| !r.is_empty())
}

/// Bản này do bộ cài đặt vào, không phải chép tay.
pub fn installed() -> bool {
    std::env::current_exe().is_ok_and(|e| e.with_file_name("Go-cai-dat.exe").exists())
}

pub fn current() -> Version {
    Version::parse(CURRENT).unwrap_or(Version(0, 0, 0))
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Phần tuỳ chọn được lưu cùng `caidat.txt`.
#[derive(Clone)]
pub struct Memo {
    pub auto: bool,
    pub last_check: u64,
    pub tried: Option<(Version, u32)>,
}

impl Memo {
    pub fn check_due(&self) -> bool {
        let t = now();
        self.last_check > t || t - self.last_check >= CHECK_EVERY // đồng hồ bị chỉnh lùi thì cũng hỏi lại
    }
    pub fn checked(&mut self) {
        self.last_check = now();
    }
    pub fn retry_soon(&mut self) {
        self.last_check = (now() + RETRY_AFTER).saturating_sub(CHECK_EVERY);
    }
    fn count(&self, v: Version) -> u32 {
        self.tried.filter(|t| t.0 == v).map_or(0, |t| t.1)
    }
    pub fn trying(&mut self, v: Version) {
        self.tried = Some((v, self.count(v) + 1));
    }
    pub fn gave_up(&self) -> Option<Version> {
        self.tried.filter(|t| t.1 >= MAX_TRIES).map(|t| t.0)
    }
}

pub fn idle() -> bool {
    unsafe {
        let mut i = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        GetLastInputInfo(&mut i) != 0 && GetTickCount().wrapping_sub(i.dwTime) >= IDLE_MS
    }
}

fn base() -> String {
    format!("{}/{}/releases", TEST_HOST.unwrap_or("https://github.com"), REPO.unwrap_or(""))
}

/// Trang tải trên GitHub, để mở khi tự cài không được.
pub fn page() -> String {
    format!("{}/latest", base())
}

/// Hỏi xem có bản mới không, và tải luôn trừ khi cần hỏi người dùng trước. Chạy ở luồng riêng.
pub fn check(ctrl: HWND, mode: Mode, skip: Option<Version>) {
    spawn(ctrl, move || {
        let found = http::get(&format!("{}/latest/download/{MANIFEST}", base()), 64 << 10)
            .and_then(|b| std::str::from_utf8(&b).ok().and_then(Manifest::parse).ok_or(Fail::Bad));
        match found {
            Err(e) => Done::Failed(e, mode),
            Ok(m) if m.version <= current() || skip == Some(m.version) => Done::Latest(mode),
            Ok(m) if mode == Mode::Ask => Done::Available(m),
            Ok(m) => fetch(m, mode),
        }
    });
}

pub fn download(ctrl: HWND, m: Manifest) {
    spawn(ctrl, move || match fetch(m, Mode::Now) {
        Done::Failed(e, _) => Done::Failed(e, Mode::Ask), // người dùng đang chờ, phải báo lỗi
        d => d,
    });
}

fn spawn(ctrl: HWND, job: impl FnOnce() -> Done + Send + 'static) {
    let ctrl = ctrl as usize;
    std::thread::spawn(move || {
        let done = job();
        if let Ok(mut i) = INBOX.lock() {
            *i = Some(done);
        }
        unsafe { PostMessageW(ctrl as HWND, WM_DONE, 0, 0) };
    });
}

fn cache() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("mouse-cursor").join("cap-nhat"))
}

/// Xoá bộ cài của lần cập nhật trước.
pub fn clean() {
    if let Some(d) = cache() {
        let _ = std::fs::remove_file(d.join(SETUP));
        let _ = std::fs::remove_dir(d);
    }
}

fn fetch(m: Manifest, mode: Mode) -> Done {
    let url = format!("{}/download/v{}/{SETUP}", base(), m.version);
    let bytes = match http::get(&url, m.size) {
        Ok(b) => b,
        Err(e) => return Done::Failed(e, mode),
    };
    if !genuine(&bytes, &m) {
        return Done::Failed(Fail::Bad, mode);
    }
    let Some(dir) = cache() else { return Done::Failed(Fail::Bad, mode) };
    let path = dir.join(SETUP);
    if std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&path, &bytes)).is_err() {
        return Done::Failed(Fail::Bad, mode);
    }
    Done::Ready(Ready { manifest: m, path }, mode)
}

fn genuine(bytes: &[u8], m: &Manifest) -> bool {
    let mut sum = [0u8; 32];
    let ok = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, null(), 0, bytes.as_ptr(), bytes.len() as u32, sum.as_mut_ptr(), 32) } == 0;
    ok && bytes.len() == m.size && sum == m.sha256
}

/// Chạy bộ cài ở chế độ im lặng. Tệp bị khoá không cho ai sửa từ lúc kiểm lại tới lúc chạy.
pub fn launch(r: &Ready) -> bool {
    let run = || -> std::io::Result<bool> {
        let mut f = std::fs::OpenOptions::new().read(true).share_mode(FILE_SHARE_READ).open(&r.path)?;
        let mut bytes = Vec::with_capacity(r.manifest.size);
        f.by_ref().take(MAX_SETUP as u64).read_to_end(&mut bytes)?;
        if !genuine(&bytes, &r.manifest) {
            return Ok(false);
        }
        std::process::Command::new(&r.path).args(["/S", "/CAPNHAT"]).creation_flags(CREATE_NO_WINDOW).spawn()?;
        Ok(true)
    };
    run().unwrap_or(false)
}

/// `mouse-cursor.exe --cap-nhat`: nhờ bản đang chạy cập nhật ngay.
pub fn ask_running(class: &str) {
    unsafe {
        let w = FindWindowW(wide(class).as_ptr(), null());
        if !w.is_null() {
            PostMessageW(w, WM_NOW, 0, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chi_nhan_dung_ma_sha256() {
        // SHA-256 của "abc", theo FIPS 180-2
        let text = "ban=9.9.9\nco=3\nsha256=ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        let m = Manifest::parse(text).unwrap();
        assert!(genuine(b"abc", &m));
        assert!(!genuine(b"abd", &m));
        assert!(!genuine(b"abcd", &m));
    }

    /// Cần mạng: MOUSE_CURSOR_THU_KHO=ten/kho kiem_thu.exe --ignored ban_dang_phat_hanh
    /// Tải đúng hai tệp mà app sẽ tải ở bản đang phát hành trên GitHub, rồi kiểm như app kiểm.
    #[test]
    #[ignore]
    fn ban_dang_phat_hanh() {
        let repo = std::env::var("MOUSE_CURSOR_THU_KHO").expect("đặt MOUSE_CURSOR_THU_KHO");
        let at = format!("https://github.com/{repo}/releases");
        let text = match http::get(&format!("{at}/latest/download/{MANIFEST}"), 1 << 16) {
            Err(Fail::Status(404)) => return println!("{repo} chưa phát hành bản nào"),
            r => r.unwrap(),
        };
        let m = Manifest::parse(&String::from_utf8_lossy(&text)).expect("cap-nhat.txt sai dạng");
        let setup = http::get(&format!("{at}/download/v{}/{SETUP}", m.version), MAX_SETUP).unwrap();
        println!("bản đang phát hành: {}, bộ cài {} byte", m.version, setup.len());
        assert!(genuine(&setup, &m), "bộ cài không khớp cap-nhat.txt");
    }

    #[test]
    fn thoi_thu_sau_vai_lan_hong() {
        let (a, b) = (Version(1, 5, 0), Version(1, 6, 0));
        let mut m = Memo { auto: true, last_check: 0, tried: None };
        assert!(m.check_due());
        m.checked();
        assert!(!m.check_due());
        for _ in 0..MAX_TRIES {
            assert_eq!(m.gave_up(), None);
            m.trying(a);
        }
        assert_eq!(m.gave_up(), Some(a));
        m.trying(b); // bản mới hơn thì được thử lại từ đầu
        assert_eq!(m.gave_up(), None);
    }
}
