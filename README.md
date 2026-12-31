# mouse-cursor

Biến con trỏ chuột Windows thành một chấm đen nhỏ, có chú mèo đen hoặc hồ ly trắng chín đuôi chạy theo.

![Mèo đen](xem-truoc.gif)

![Hồ ly trắng](ho-ly.gif)

## Cài

Tải `mouse-cursor-cai-dat.exe` ở [bản mới nhất](../../releases/latest) rồi mở. Cần Windows 10 hoặc 11 bản 64-bit, không cần quyền quản trị.

- App chưa có chữ ký số nên Windows có thể hiện "Windows protected your PC". Nếu bạn tin file này thì bấm **More info**, rồi **Run anyway**.
- Máy đang bật Smart App Control thì chặn hẳn app chưa ký, không có nút cho qua.
- Đang có bản cũ thì cứ cài đè: bộ cài tự tắt bản đang chạy, giữ tuỳ chọn, và chuyển "Mở cùng Windows" sang bản mới. Thư mục zip cũ, nếu có, thì bạn tự xoá.

App tự tải bản mới từ GitHub và cài khi máy đang rảnh. Tắt ở biểu tượng cạnh đồng hồ, mục **Tự cập nhật**.

## Đổi nhân vật

Bấm biểu tượng cạnh đồng hồ, chọn **Nhân vật**, rồi **Mèo đen** hoặc **Hồ ly trắng**. App nhớ lựa chọn cho lần mở sau.

## Tắt và gỡ

- **Cho nghỉ / gọi lại:** Ctrl+Alt+M.
- **Thoát hẳn:** bấm biểu tượng cạnh đồng hồ (có thể nằm trong mũi tên ^), chọn **Thoát**.
- **Gỡ:** Settings > Apps > Installed apps > mouse-cursor > Uninstall.
- **Con trỏ vẫn là chấm đen dù đã tắt:** mở Start menu, chọn **Khôi phục con trỏ chuột**. Đăng xuất Windows rồi đăng nhập lại cũng hết, vì app không ghi gì vào bộ con trỏ của Windows.

App chạy kèm một tiến trình canh (trong Task Manager thấy hai dòng `mouse-cursor.exe`). Nếu app chính bị lỗi hoặc bị End task, tiến trình canh trả lại con trỏ cũ.

## Mèo và hồ ly làm gì

| Lúc | Mèo / hồ ly |
|---|---|
| Chuột di chuyển | Đi hoặc chạy theo, quay mặt về phía chấm từ mọi hướng |
| Chuột đứng yên | Ngồi, rửa mặt, hoặc cuộn tròn lăn; khoảng 25 giây sau thì ngủ |
| Chuột trái | Chồm tới đập **chân trái** cạnh chấm; thả ra thì nhổm lên giơ chân đó |
| Chuột phải | Như trên, bằng **chân phải**. Giữ cả hai nút thì đập cả hai chân |
| Nút giữa | Lùi lấy đà rồi **vồ** tới, đè cả hai chân lên chấm; giữ nút thì đè tiếp, thả ra thì nhảy về |
| Trỏ vào nút, đường dẫn | Chấm đen thành vòng tròn nhỏ |
| Trỏ vào ô nhập chữ, hoặc con trỏ bị ẩn (phim, game) | Ẩn đi |

Menu cạnh đồng hồ còn có cỡ (4 cỡ), giữ mũi tên thường, hiện cả ở ô nhập chữ, và mở cùng Windows (mặc định tắt).

## Giới hạn đã biết

- App nào tự vẽ con trỏ riêng (game, vài phần mềm đồ hoạ) thì vẫn hiện con trỏ của app đó; mèo vẫn chạy theo.
- Khi cửa sổ đang mở chạy bằng quyền quản trị, Windows có thể không báo click cho app thường, nên mèo có thể không đập chân ở đó.
- Hai màn hình khác tỉ lệ phóng: chấm có thể to nhỏ hơi khác nhau.

## Cho người sửa mã

[HUONG-DAN-PHAT-HANH.md](HUONG-DAN-PHAT-HANH.md) chỉ cách đẩy lên GitHub và ra bản mới. [THAY-DOI.md](THAY-DOI.md) ghi từng bản có gì.

**Dựng trên Windows:** cần [Rust](https://rustup.rs) và Visual Studio Build Tools (Desktop development with C++), rồi chạy `build.bat`. Bản này chạy được ngay nhưng không tự cập nhật.

**Dựng bộ cài trên Linux:** `bash dong-goi.sh`, các gói cần cài ghi ở đầu tệp. Đây cũng là cách GitHub Actions dựng (`.github/workflows/phat-hanh.yml`).

**Thử:**

- `cargo test --release`: hành vi, hình vẽ, đọc thông tin bản mới.
- `bash dong-goi.sh thu`, rồi chạy `dist-thu/thu_windows.exe` trên Windows: cài, chạy, tự cập nhật, gỡ từ đầu tới cuối với một máy chủ giả. GitHub Actions chạy nó mỗi lần đẩy mã.
- `bash xem-truoc.sh` (mèo) hoặc `bash xem-truoc.sh ho-ly.gif holy` (hồ ly): dựng lại ảnh động. `cargo run --release --example bench`: đo thời gian vẽ.

**Mã nguồn:**

- `src/pose.rs`: khung xương và các dáng. Muốn sửa dáng hay thêm động tác thì sửa ở đây.
- `src/brain.rs`: hành vi, tốc độ, lúc nào làm trò gì, phản ứng click. Nút nào ứng với chân nào nằm trong hàm `tick` của `src/win/mod.rs`.
- `src/render.rs`: vẽ 3D bằng CPU (các khối tròn trộn mượt, SDF), không dùng ảnh hay model có sẵn. Thân hình nằm trong `build` (mèo) và `build_fox` (hồ ly), màu lông và mắt trong `shade` và `shade_fox`, số đuôi là hằng số `FOX_TAILS`.
- `src/icon.rs`, `src/cursor.rs`: biểu tượng khay, chấm đen và vòng tròn.
- `src/update.rs`, `src/win/update.rs`, `src/win/http.rs`: tự cập nhật. Khoảng chờ giữa các lần hỏi và lúc nào thì cài nằm ở đầu `src/win/update.rs`.
- `src/win/`: cửa sổ trong suốt, con trỏ hệ thống, khay, tuỳ chọn.
- `cai-dat/cai-dat.nsi`: bộ cài và trình gỡ (NSIS).

Muốn thêm nhân vật mới: thêm một mục vào `enum Skin`, viết hàm dựng thân và hàm tô màu, rồi thêm dòng menu trong `src/win/mod.rs`.

Hai con vật được vẽ bằng công thức, không dùng ảnh hay nhân vật có sẵn.
