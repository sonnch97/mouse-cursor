# Đẩy lên GitHub và phát hành

Bạn làm phần 1 đúng một lần. Từ bản sau chỉ còn phần 3.

Đã đẩy bản tên cũ lên kho `meo-mun` rồi thì làm [phần 2](#2-đã-đẩy-bản-tên-cũ-lên-rồi) thay cho phần 1.

Chỗ nào thấy `TEN` thì thay bằng tên tài khoản GitHub của bạn.

## 1. Lần đầu

### 1.1. Chuẩn bị

1. Có tài khoản [GitHub](https://github.com/signup) và máy đã cài [Git](https://git-scm.com/downloads/win) bản 2.28 trở lên.
2. Trên GitHub, bấm ảnh đại diện, vào **Settings** > **Emails**, bật **Keep my email addresses private**. Trang đó hiện một địa chỉ dạng `12345678+TEN@users.noreply.github.com`. Bạn dùng địa chỉ này ở bước 1.3, vì email ghi trong kho công khai thì ai cũng đọc được.
3. Quyết định mã nguồn công khai hay giữ kín. Để app tự cập nhật, **tệp cài phải công khai**. Nếu mã nguồn nằm cùng kho công khai đó thì ai cũng đọc được. Muốn giữ kín, đọc [phần 4](#4-giữ-kín-mã-nguồn) trước khi làm tiếp.

### 1.2. Tạo kho trống

1. Mở [github.com/new](https://github.com/new).
2. **Repository name:** `mouse-cursor`. Chọn **Public**.
3. Không thêm README, .gitignore hay license, vì thư mục này có sẵn rồi.
4. Bấm **Create repository**.

### 1.3. Đẩy mã lên

Giải nén `mouse-cursor-ma-nguon.zip`, mở thư mục `mouse-cursor`, bấm chuột phải vào chỗ trống, chọn **Open in Terminal**, rồi chạy lần lượt:

```
git init -b main
git config user.name "TEN"
git config user.email "12345678+TEN@users.noreply.github.com"
git add .
git commit -m "mouse-cursor 1.9.0"
git remote add origin https://github.com/TEN/mouse-cursor.git
git push -u origin main
```

Lệnh cuối mở trình duyệt để bạn đăng nhập GitHub, chỉ lần đầu mới hỏi.

### 1.4. Chờ GitHub dựng bộ cài

Vào kho, mở thẻ **Actions**, bấm lần chạy **Dựng và phát hành** mới nhất. Có ba phần:

| Phần | Làm gì |
|---|---|
| Dựng bộ cài | Kiểm thử rồi dựng `mouse-cursor-cai-dat.exe`, ghi sẵn địa chỉ kho của bạn vào app |
| Thử trên Windows | Cài, chạy, tự cập nhật rồi gỡ app trên một máy Windows của GitHub, có kiểm mũi tên đổi thành chấm đen và trở lại |
| Để sẵn bản nháp ở Releases | Tạo bản nháp, chưa ai thấy ngoài bạn |

Nếu **Thử trên Windows** có dấu đỏ thì khoan phát hành. Kéo xuống cuối trang của lần chạy đó, chép bảng kết quả gửi Claude xem.

### 1.5. Phát hành

1. Đăng nhập GitHub bằng đúng tài khoản có kho, vì người khác không thấy bản nháp. Vào kho, mở **Releases** ở cột bên phải. Bạn thấy bản mới, ví dụ **mouse-cursor 1.9.0**, với nhãn **Draft**.
2. Tải `mouse-cursor-cai-dat.exe` trong đó về, cài thử trên máy bạn.
3. Thấy ổn thì bấm hình cây bút ở góc phải bản nháp, kéo xuống cuối trang, bấm **Publish release**. Nút này chỉ có trong trang sửa.

Từ lúc này ai cũng tải được. Hai đường dẫn để gửi cho người khác, luôn trỏ tới bản mới nhất:

```
https://github.com/TEN/mouse-cursor/releases/latest
https://github.com/TEN/mouse-cursor/releases/latest/download/mouse-cursor-cai-dat.exe
```

## 2. Đã đẩy bản tên cũ lên rồi

Trước bản 1.5 app tên là Mèo Mun và kho tên `meo-mun`. Nếu bạn đã tạo kho đó thì đổi tên nó chứ đừng tạo kho mới:

1. Vào kho `meo-mun`, mở **Settings**, sửa ô **Repository name** thành `mouse-cursor`, bấm **Rename**. GitHub [tự chuyển địa chỉ cũ sang tên mới](https://docs.github.com/en/repositories/creating-and-managing-repositories/renaming-a-repository). Sau này đừng tạo kho khác tên `meo-mun`, vì như vậy việc chuyển sẽ mất.
2. Vào **Releases**. Nếu bản 1.4.0 vẫn là **Draft** thì xoá nó đi.
3. Giải nén `mouse-cursor-ma-nguon.zip` ra chỗ mới, mở Terminal trong thư mục `mouse-cursor`, rồi chạy:

   ```
   git init -b main
   git config user.name "TEN"
   git config user.email "12345678+TEN@users.noreply.github.com"
   git remote add origin https://github.com/TEN/mouse-cursor.git
   git fetch origin
   git reset origin/main
   git add -A
   git commit -m "mouse-cursor 1.9.0"
   git push -u origin main
   ```

   Các lệnh này thay toàn bộ tệp trong kho bằng tệp trong thư mục mới. Nếu bạn từng tự thêm tệp vào kho, ví dụ LICENSE, thì chép nó vào thư mục mới trước.
4. Làm tiếp từ [bước 1.4](#14-chờ-github-dựng-bộ-cài). Xong thì xoá thư mục `meo-mun` cũ trên máy.

Đã **phát hành** bản 1.4.0 rồi cũng không sao: bản phát hành mới sẽ kèm thêm một bản sao bộ cài mang tên cũ, để máy đang dùng 1.4 tự lên được.

**Máy đang có bản tên cũ:** cứ chạy bộ cài mới. Nó tắt và gỡ bản cũ, giữ tuỳ chọn, chuyển "Mở cùng Windows" sang bản mới. Nếu bạn dùng bản zip thì tự xoá thư mục zip.

## 3. Ra bản mới

1. Chép mã mới vào thư mục `mouse-cursor`. Nhớ giữ lại thư mục ẩn `.git`.
2. Trong `Cargo.toml`, tăng dòng `version`, ví dụ `1.9.0` thành `1.9.1`. Số mới phải lớn hơn số cũ thì app mới cập nhật.
3. Trong `THAY-DOI.md`, thêm một mục `## 1.6.1` với vài gạch đầu dòng. Đây là lời giới thiệu trên trang tải và trong hộp thoại cập nhật.
4. Đẩy lên:

   ```
   git add .
   git commit -m "mouse-cursor 1.6.1"
   git push
   ```

5. Chờ thẻ **Actions** xong, vào **Releases**, thử bản nháp rồi bấm **Publish release** như bước 1.5.

Máy đã cài sẽ tự hỏi GitHub mỗi ngày một lần, tải ngầm, rồi cài khi chuột và bàn phím yên 3 phút. Ai muốn có ngay thì bấm biểu tượng cạnh đồng hồ, chọn **Kiểm tra bản mới**.

**Nên làm trước khi chia sẻ rộng:** cài bản đang phát hành, phát hành bản kế tiếp, rồi bấm **Kiểm tra bản mới** trên máy bạn. Đó là lần đầu việc cập nhật chạy qua GitHub thật.

**Lỡ phát hành bản lỗi:** vào **Releases** xoá bản đó để máy khác không tải nữa, rồi phát hành bản sửa với số lớn hơn. App không tự lùi về số nhỏ hơn.

## 4. Giữ kín mã nguồn

Dùng hai kho: một kho riêng tư chứa mã, một kho công khai chỉ chứa bộ cài.

1. Tạo kho `mouse-cursor` như bước 1.2 nhưng chọn **Private**. Đừng đẩy mã lên vội.
2. Tạo thêm kho `mouse-cursor-tai-ve`, chọn **Public**, lần này **có** tick thêm README, vì kho trống thì không phát hành được.
3. Tạo token để kho riêng tư ghi được sang kho công khai: ảnh đại diện > **Settings** > **Developer settings** > **Personal access tokens** > **Fine-grained tokens** > **Generate new token**.
   - **Expiration:** chọn hạn dài. Hết hạn thì tạo token mới.
   - **Repository access:** **Only select repositories**, chọn đúng `mouse-cursor-tai-ve`.
   - **Permissions:** thêm **Contents**, mức **Read and write**.
4. Trong kho `mouse-cursor`, vào **Settings** > **Secrets and variables** > **Actions**:
   - Thẻ **Secrets**, bấm **New repository secret**, tên `TOKEN_PHAT_HANH`, dán token vào. Chỉ dán token ở đây, đừng gửi cho ai, kể cả Claude.
   - Thẻ **Variables**, bấm **New repository variable**, tên `KHO_PHAT_HANH`, giá trị `TEN/mouse-cursor-tai-ve`.
5. Làm tiếp bước 1.3 và 1.4. Bản nháp sẽ nằm ở **Releases** của kho `mouse-cursor-tai-ve`, và đường dẫn tải cũng dùng tên kho đó.

GitHub Actions miễn phí cho kho công khai. Kho riêng tư có [hạn mức miễn phí mỗi tháng](https://docs.github.com/en/billing/concepts/product-billing/github-actions); dùng hết mà chưa thêm thẻ thì nó dừng, không tính tiền.

## 5. Những điều nên biết

- **Cảnh báo lúc cài.** App chưa có chứng thư ký số. Windows thường hiện "Windows protected your PC", người cài bấm **More info** rồi **Run anyway**.
- **Smart App Control.** Máy Windows 11 nào đang bật tính năng này thì [chặn hẳn app chưa ký](https://support.microsoft.com/windows/smart-app-control-faq-285ea03d-fa88-4d56-882e-6698afdb7003) và không có nút cho qua riêng một app. Người dùng máy đó phải tắt tính năng này, hoặc bạn phải mua chứng thư.
- **Giữ kỹ tài khoản GitHub.** App chỉ nhận bản mới từ đúng kho của bạn, qua https, và so mã SHA-256 trước khi chạy. Nhưng ai vào được tài khoản của bạn thì phát hành được bản mới tới mọi máy đã cài. Hãy bật xác thực hai lớp và đừng gửi mã token cho ai.
- **Giấy phép.** Kho chưa có tệp LICENSE, nghĩa là người khác xem được mã nhưng không được phép dùng lại. Muốn cho dùng lại thì chọn một giấy phép ở [choosealicense.com](https://choosealicense.com) và thêm tệp LICENSE.
- **Đổi tên kho hoặc tên tài khoản.** Địa chỉ kho được ghi vào app lúc dựng, nên đổi xong thì đẩy lại để dựng bản mới.

## 6. Khi gặp lỗi

| Thấy | Làm |
|---|---|
| `refusing to allow an OAuth App to create or update workflow` khi push | Lần đăng nhập cũ thiếu quyền. Mở **Credential Manager** của Windows, xoá mục `git:https://github.com`, rồi `git push` lại để đăng nhập lại |
| `remote origin already exists` | `git remote set-url origin https://github.com/TEN/mouse-cursor.git` |
| `Please tell me who you are` | Chạy lại hai lệnh `git config` ở bước 1.3 |
| Đẩy lên rồi mà không có bản nháp mới | Số trong `Cargo.toml` đã phát hành rồi. Tăng số rồi đẩy lại |
| App báo "Chưa có bản nào được phát hành trên GitHub" | Bản nháp chưa bấm **Publish release**, hoặc kho đang riêng tư |
