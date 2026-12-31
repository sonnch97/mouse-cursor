//! Tuỳ chọn, lưu ở %APPDATA%\mouse-cursor\caidat.txt
use super::update::Memo;
use super::wide;
use meo::render::Skin;
use meo::update::Version;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use windows_sys::Win32::System::Registry::*;

#[derive(Clone)]
pub struct Settings {
    pub skin: Skin,
    pub size: usize,
    pub dot: bool,
    pub hide_on_text: bool,
    pub update: Memo,
}

fn path() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("mouse-cursor").join("caidat.txt"))
}

pub fn exists() -> bool {
    path().is_some_and(|p| p.exists())
}

impl Settings {
    pub fn load() -> Settings {
        let mut s = Settings { skin: Skin::Cat, size: 1, dot: true, hide_on_text: true, update: Memo { auto: true, last_check: 0, tried: None } };
        let text = path().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            match (k.trim(), v.trim()) {
                ("nhan_vat", v) => s.skin = if v == "ho_ly" { Skin::Fox } else { Skin::Cat },
                ("co_meo", v) => s.size = v.parse().unwrap_or(1).min(3),
                ("cham_den", v) => s.dot = v != "0",
                ("an_khi_nhap_chu", v) => s.hide_on_text = v != "0",
                ("tu_cap_nhat", v) => s.update.auto = v != "0",
                ("kiem_lan_cuoi", v) => s.update.last_check = v.parse().unwrap_or(0),
                ("da_thu", v) => s.update.tried = v.split_once(' ').and_then(|(a, n)| Some((Version::parse(a)?, n.parse().ok()?))),
                _ => {}
            }
        }
        s
    }
    pub fn save(&self) {
        let Some(p) = path() else { return };
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let mut text = format!(
            "nhan_vat={}\nco_meo={}\ncham_den={}\nan_khi_nhap_chu={}\ntu_cap_nhat={}\nkiem_lan_cuoi={}\n",
            if self.skin == Skin::Fox { "ho_ly" } else { "meo" },
            self.size,
            self.dot as u8,
            self.hide_on_text as u8,
            self.update.auto as u8,
            self.update.last_check,
        );
        if let Some((v, n)) = self.update.tried {
            text += &format!("da_thu={v} {n}\n");
        }
        let _ = std::fs::write(p, text);
    }
    /// Tên gọi trong menu.
    pub fn name(&self) -> &'static str {
        match self.skin {
            Skin::Cat => "mèo",
            Skin::Fox => "hồ ly",
        }
    }
    pub fn scale(&self) -> f32 {
        [0.75, 1.0, 1.4, 2.0][self.size.min(3)]
    }
}

const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const NAME: &str = "mouse-cursor";

pub fn autorun() -> bool {
    unsafe {
        RegGetValueW(HKEY_CURRENT_USER, wide(RUN).as_ptr(), wide(NAME).as_ptr(), RRF_RT_REG_SZ, null_mut(), null_mut(), null_mut()) == 0
    }
}

pub fn set_autorun(on: bool) {
    unsafe {
        let mut key = null_mut();
        if RegCreateKeyExW(HKEY_CURRENT_USER, wide(RUN).as_ptr(), 0, null(), 0, KEY_SET_VALUE, null(), &mut key, null_mut()) != 0 {
            return;
        }
        if on {
            if let Ok(exe) = std::env::current_exe() {
                let v = wide(&format!("\"{}\"", exe.display()));
                RegSetValueExW(key, wide(NAME).as_ptr(), 0, REG_SZ, v.as_ptr() as *const u8, (v.len() * 2) as u32);
            }
        } else {
            RegDeleteValueW(key, wide(NAME).as_ptr());
        }
        RegCloseKey(key);
    }
}
