//! Tải một tệp bằng WinHTTP có sẵn trong Windows, nên app không phải mang theo thư viện mạng nào.
use super::wide;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Networking::WinHttp::*;

#[derive(Debug, PartialEq)]
pub enum Fail {
    /// Không nối được mạng, hoặc bị ngắt giữa chừng.
    Net,
    /// Máy chủ trả lời nhưng không có tệp (mã HTTP).
    Status(u32),
    /// Tệp lớn hơn mức cho phép, hoặc địa chỉ sai dạng.
    Bad,
}

struct Handle(*mut c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }
}
fn open(h: *mut c_void) -> Result<Handle, Fail> {
    if h.is_null() { Err(Fail::Net) } else { Ok(Handle(h)) }
}

/// Tách `https://may-chu[:cổng]/duong-dan`.
fn split(url: &str) -> Option<(bool, &str, u16, &str)> {
    let (secure, rest) = match url.strip_prefix("https://") {
        Some(r) => (true, r),
        None => (false, url.strip_prefix("http://")?),
    };
    let (host, path) = rest.split_at(rest.find('/')?);
    let (host, port) = match host.split_once(':') {
        Some((h, p)) => (h, p.parse().ok()?),
        None => (host, if secure { 443 } else { 80 }),
    };
    Some((secure, host, port, path))
}

/// Tải `url`, tối đa `limit` byte. WinHTTP tự kiểm chứng thư của máy chủ, tự đi theo chuyển hướng
/// (GitHub trả tệp qua một tên miền khác) và không chịu chuyển từ https sang http.
pub fn get(url: &str, limit: usize) -> Result<Vec<u8>, Fail> {
    let (secure, host, port, path) = split(url).ok_or(Fail::Bad)?;
    unsafe {
        let agent = wide(concat!("mouse-cursor/", env!("CARGO_PKG_VERSION")));
        let session = open(WinHttpOpen(agent.as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null(), null(), 0))?;
        WinHttpSetTimeouts(session.0, 15_000, 15_000, 30_000, 30_000);
        let conn = open(WinHttpConnect(session.0, wide(host).as_ptr(), port, 0))?;
        let flags = if secure { WINHTTP_FLAG_SECURE } else { 0 };
        let req = open(WinHttpOpenRequest(conn.0, wide("GET").as_ptr(), wide(path).as_ptr(), null(), null(), null(), flags | WINHTTP_FLAG_REFRESH))?;
        if WinHttpSendRequest(req.0, null(), 0, null(), 0, 0, 0) == 0 || WinHttpReceiveResponse(req.0, null_mut()) == 0 {
            return Err(Fail::Net);
        }
        let (mut status, mut n) = (0u32, 4u32);
        WinHttpQueryHeaders(req.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, null(), &mut status as *mut u32 as *mut c_void, &mut n, null_mut());
        if status != 200 {
            return Err(Fail::Status(status));
        }
        let mut out = Vec::new();
        let mut buf = vec![0u8; 64 << 10];
        loop {
            let mut got = 0u32;
            if WinHttpReadData(req.0, buf.as_mut_ptr() as *mut c_void, buf.len() as u32, &mut got) == 0 {
                return Err(Fail::Net);
            }
            if got == 0 {
                return Ok(out);
            }
            out.extend_from_slice(&buf[..got as usize]);
            if out.len() > limit {
                return Err(Fail::Bad);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tach_dia_chi() {
        assert_eq!(split("https://github.com/a/b"), Some((true, "github.com", 443, "/a/b")));
        assert_eq!(split("http://127.0.0.1:8765/a"), Some((false, "127.0.0.1", 8765, "/a")));
        assert_eq!(split("ftp://x/a"), None);
        assert_eq!(split("https://x"), None);
    }

    /// Cần mạng: MOUSE_CURSOR_THU_URL=https://... cargo test --release --bin mouse-cursor -- --ignored tai_https
    #[test]
    #[ignore]
    fn tai_https() {
        let url = std::env::var("MOUSE_CURSOR_THU_URL").expect("đặt MOUSE_CURSOR_THU_URL");
        let got = get(&url, 50 << 20).map(|v| v.len());
        println!("{url} -> {got:?}");
        assert!(got.is_ok_and(|n| n > 0));
    }
}
