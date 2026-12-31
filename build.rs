fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=MOUSE_CURSOR_BAN_THU");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut r = winresource::WindowsResource::new();
    if let Ok(v) = std::env::var("MOUSE_CURSOR_BAN_THU") {
        r.set("FileVersion", &v).set("ProductVersion", &v); // bản giả để thử tự cập nhật, xem dong-goi.sh
    }
    r.set_icon("assets/icon.ico")
        .set("ProductName", "mouse-cursor")
        .set("FileDescription", "mouse-cursor")
        .set("OriginalFilename", "mouse-cursor.exe")
        .set("LegalCopyright", "")
        .set_manifest(MANIFEST);
    if let Err(e) = r.compile() {
        // Vẫn build được, chỉ thiếu hình biểu tượng (thường do chưa cài Windows SDK có rc.exe)
        println!("cargo:warning=không nhúng được biểu tượng: {e}");
    }
}

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
    <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
  </requestedPrivileges></security></trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application>
    <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
  </application></compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings>
    <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
    <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
  </windowsSettings></application>
</assembly>"#;
