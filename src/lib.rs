//! Phần lõi của mouse-cursor, không phụ thuộc hệ điều hành:
//! - `pose`   : khung xương và các dáng (đi, chạy, ngồi, lăn tròn, ngủ, đập chân)
//! - `brain`  : hành vi, quyết định mèo đứng đâu, nhìn đâu, đang làm gì
//! - `tam_trang`: đoán chuột đang làm gì để nhân vật choáng, giật mình, thích, mệt, bực...
//! - `hieu_ung`: tim, mồ hôi, khói, dấu chấm than vẽ thêm quanh nhân vật
//! - `render` : vẽ nhân vật 3D bằng CPU ra bitmap BGRA (alpha nhân sẵn)
//! - `cam`    : dáng, chuyển động riêng và hình quả cam
//! - `phu_thuy`: như trên, cho phù thủy nhỏ cưỡi chổi
//! - `nguoi_may`: như trên, cho người máy
//! - `chuot`  : như trên, cho chuột hồng
//! - `icon`   : vẽ mặt nhân vật làm biểu tượng
//! - `cursor` : vẽ chấm đen và vòng tròn thay cho con trỏ mặc định
//! - `update` : đọc thông tin bản mới, so số bản
pub mod brain;
pub mod cam;
pub mod chuot;
pub mod cursor;
mod hieu_ung;
pub mod icon;
pub mod math;
pub mod nguoi_may;
pub mod phu_thuy;
pub mod pose;
pub mod render;
pub mod tam_trang;
pub mod update;
