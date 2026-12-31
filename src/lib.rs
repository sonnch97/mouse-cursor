//! Phần lõi của mouse-cursor, không phụ thuộc hệ điều hành:
//! - `pose`   : khung xương và các dáng (đi, chạy, ngồi, lăn tròn, ngủ, đập chân)
//! - `brain`  : hành vi, quyết định mèo đứng đâu, nhìn đâu, đang làm gì
//! - `render` : vẽ mèo đen hoặc hồ ly trắng 3D bằng CPU ra bitmap BGRA (alpha nhân sẵn)
//! - `icon`   : vẽ mặt nhân vật làm biểu tượng
//! - `cursor` : vẽ chấm đen và vòng tròn thay cho con trỏ mặc định
//! - `update` : đọc thông tin bản mới, so số bản
pub mod brain;
pub mod cursor;
pub mod icon;
pub mod math;
pub mod pose;
pub mod render;
pub mod update;
