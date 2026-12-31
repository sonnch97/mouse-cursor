//! Thay con trỏ hệ thống bằng chấm đen và trả lại như cũ.
//! `SetSystemCursor` chỉ đổi trong phiên đăng nhập này, không ghi gì vào registry.
use meo::cursor::{draw, Kind};
use std::ptr::null_mut;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub fn apply() {
    for (id, kind) in [(OCR_NORMAL, Kind::Dot), (OCR_HAND, Kind::Ring), (OCR_APPSTARTING, Kind::Busy)] {
        unsafe {
            let c = make(kind);
            // SetSystemCursor nhận luôn `c`; chỉ tự huỷ khi nó báo lỗi
            if !c.is_null() && SetSystemCursor(c, id) == 0 {
                DestroyCursor(c);
            }
        }
    }
}

/// Nạp lại bộ con trỏ mà người dùng đã chọn trong Windows.
pub fn restore() {
    unsafe {
        SystemParametersInfoW(SPI_SETCURSORS, 0, null_mut(), 0);
    }
}

unsafe fn make(kind: Kind) -> HCURSOR {
    let size = GetSystemMetrics(SM_CXCURSOR).clamp(32, 256) as usize;
    from_pixels(&draw(kind, size, size as f32 / 32.0), size, false)
}

/// Tạo con trỏ (điểm nóng ở giữa) hoặc biểu tượng từ ảnh vuông BGRA.
pub unsafe fn from_pixels(px: &[u32], size: usize, icon: bool) -> HICON {
    assert_eq!(px.len(), size * size);
    let mut bi: BITMAPINFO = std::mem::zeroed();
    bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bi.bmiHeader.biWidth = size as i32;
    bi.bmiHeader.biHeight = -(size as i32);
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    bi.bmiHeader.biCompression = BI_RGB;
    let mut bits = null_mut();
    let color = CreateDIBSection(null_mut(), &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if color.is_null() || bits.is_null() {
        return null_mut();
    }
    std::ptr::copy_nonoverlapping(px.as_ptr(), bits as *mut u32, size * size);
    let blank = vec![0xffu8; size.div_ceil(16) * 2 * size];
    let mask = CreateBitmap(size as i32, size as i32, 1, 1, blank.as_ptr() as *const _);
    let half = (size / 2) as u32;
    let info = ICONINFO { fIcon: icon as i32, xHotspot: half, yHotspot: half, hbmMask: mask, hbmColor: color };
    let c = CreateIconIndirect(&info);
    DeleteObject(mask);
    DeleteObject(color);
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Vẽ con trỏ lên nền trắng; trả về điểm nóng, độ sáng ở tâm và ở góc.
    unsafe fn ink(c: HCURSOR) -> (u32, u32, u32, u32) {
        let mut i: ICONINFO = std::mem::zeroed();
        assert_ne!(GetIconInfo(c, &mut i), 0);
        assert_eq!(i.fIcon, 0);
        let dc = CreateCompatibleDC(null_mut());
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        (bi.bmiHeader.biWidth, bi.bmiHeader.biHeight, bi.bmiHeader.biPlanes, bi.bmiHeader.biBitCount) = (32, -32, 1, 32);
        let mut bits = null_mut();
        let b = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        SelectObject(dc, b);
        let px = std::slice::from_raw_parts_mut(bits as *mut u32, 32 * 32);
        px.fill(0xffffff);
        DrawIconEx(dc, 0, 0, c, 32, 32, 0, null_mut(), DI_NORMAL);
        GdiFlush();
        (i.xHotspot, i.yHotspot, px[16 * 32 + 16] & 255, px[0] & 255)
    }

    #[test]
    fn con_tro_tu_ve_dung_hinh() {
        unsafe {
            let c = GetSystemMetrics(SM_CXCURSOR) as u32 / 2;
            let (dot, ring) = (ink(make(Kind::Dot)), ink(make(Kind::Ring)));
            assert_eq!((dot.0, dot.1, ring.0, ring.1), (c, c, c, c));
            assert!(dot.2 < 60 && dot.3 > 250, "chấm: tâm đen, góc trong suốt: {dot:?}");
            assert!(ring.2 > 200 && ring.3 > 250, "vòng: tâm trống: {ring:?}");
        }
    }

    /// Đổi con trỏ thật của máy trong chốc lát, chỉ có nghĩa trên Windows thật:
    /// cargo test --release --bin mouse-cursor -- --ignored
    #[test]
    #[ignore]
    fn thay_roi_tra_lai_con_tro_he_thong() {
        unsafe {
            let arrow = || ink(LoadCursorW(null_mut(), IDC_ARROW));
            let before = arrow();
            apply();
            let now = arrow();
            restore();
            assert!(now.2 < 60, "tâm phải là chấm đen: {now:?}");
            assert_eq!(before, arrow());
        }
    }
}
