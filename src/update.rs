//! Phần không phụ thuộc Windows của việc tự cập nhật: đọc `cap-nhat.txt` và so số bản.
//!
//! Mỗi bản phát hành trên GitHub có hai tệp: `mouse-cursor-cai-dat.exe` và `cap-nhat.txt`:
//!
//! ```text
//! ban=1.5.0
//! co=512345
//! sha256=<64 chữ số hex của mouse-cursor-cai-dat.exe>
//! moi=Một dòng tóm tắt điểm mới
//! ```
use std::fmt;

pub const SETUP: &str = "mouse-cursor-cai-dat.exe";
pub const MANIFEST: &str = "cap-nhat.txt";
/// Bộ cài thật khoảng 0,5 MB; lớn hơn mức này thì chắc chắn sai.
pub const MAX_SETUP: usize = 50 << 20;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Version(pub u32, pub u32, pub u32);

impl Version {
    /// Chỉ nhận đúng dạng `1.4.0`, vì số này được ghép vào địa chỉ tải.
    pub fn parse(s: &str) -> Option<Version> {
        let mut it = s.split('.').map(|p| {
            let ok = !p.is_empty() && p.len() <= 5 && p.bytes().all(|b| b.is_ascii_digit());
            ok.then(|| p.parse::<u32>().ok()).flatten()
        });
        let v = Version(it.next()??, it.next()??, it.next()??);
        it.next().is_none().then_some(v)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Manifest {
    pub version: Version,
    pub size: usize,
    pub sha256: [u8; 32],
    pub notes: String,
}

impl Manifest {
    /// Thiếu hoặc sai bất kỳ mục nào (trừ `moi`) thì coi như không có bản mới.
    pub fn parse(text: &str) -> Option<Manifest> {
        let get = |key: &str| text.trim_start_matches('\u{feff}').lines().find_map(|l| l.split_once('=').filter(|(k, _)| k.trim() == key).map(|(_, v)| v.trim()));
        let size = get("co")?.parse().ok().filter(|n| (1..=MAX_SETUP).contains(n))?;
        let notes = get("moi").unwrap_or("").chars().filter(|c| !c.is_control()).take(300).collect();
        Some(Manifest { version: Version::parse(get("ban")?)?, size, sha256: hex(get("sha256")?)?, notes })
    }
}

fn hex(s: &str) -> Option<[u8; 32]> {
    if s.len() != 64 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0; 32];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_ban_dung_thu_tu() {
        let v = |s| Version::parse(s).unwrap();
        assert!(v("1.10.0") > v("1.9.9") && v("2.0.0") > v("1.99.99") && v("1.4.1") > v("1.4.0"));
        assert_eq!(v("1.4.0").to_string(), "1.4.0");
        for bad in ["", "1", "1.4", "1.4.0.1", "1.4.x", "v1.4.0", "1.4.-1", "1.4.+1", "1.4.0/../x", "1..0", "1.4.999999"] {
            assert_eq!(Version::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn tep_cap_nhat_sai_thi_bo_qua() {
        let sha = "ab".repeat(32);
        let good = format!("\u{feff}ban=1.5.0\r\nco=512345\r\nsha256={sha}\r\nmoi=Thêm chó = vui\r\n");
        let m = Manifest::parse(&good).unwrap();
        assert_eq!((m.version, m.size, m.sha256, m.notes.as_str()), (Version(1, 5, 0), 512345, [0xab; 32], "Thêm chó = vui"));
        for (a, b) in [("ban=1.5.0", "ban=1.5"), ("co=512345", "co=0"), ("co=512345", "co=999999999"), ("co=512345", "xx=1"), (sha.as_str(), "abcd"), (&sha[..2], "zz")] {
            assert_eq!(Manifest::parse(&good.replacen(a, b, 1)), None, "{a} -> {b}");
        }
        assert_eq!(Manifest::parse("<html>Not Found</html>"), None);
    }
}
