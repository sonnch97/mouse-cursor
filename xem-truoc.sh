#!/bin/sh
# Dựng lại ảnh động xem trước: ./xem-truoc.sh [tệp.gif] [meo|ho_ly|qua_cam|phu_thuy|nguoi_may|chuot_hong|tam_trang] (cần cargo, ffmpeg và một phông có dấu tiếng Việt)
set -e
cd "$(dirname "$0")"
FONT="${FONT:-$(fc-match -f '%{file}' 'sans:lang=vi')}"
TMP="$(mktemp -d)"
WHO="${2:-meo}"
if [ "$WHO" = tam_trang ]; then
  # Mỗi nhân vật một ô, cùng một đường chuột, hai ô cuối ghi phụ đề; các mốc giây khớp với examples/phim_tam_trang.rs
  S=$(cargo run -q --release --example phim_tam_trang -- "$TMP/f.rgb" 0.75)
  chu() { printf "drawtext=fontfile=%s:text='%s':fontsize=%s:fontcolor=%s:x=w*3/4-text_w/2:y=%s:enable='between(t,%s,%s)'" "$FONT" "$1" "$2" "$3" "$4" "$5" "$6"; }
  cap() { chu "$3" 19 0x77777f 'h*3/4-30' "$1" "$2"; printf ','; chu "$4" 27 0x2f2f36 'h*3/4+2' "$1" "$2"; }
  ffmpeg -v error -f rawvideo -pix_fmt rgb24 -s "$S" -r 60 -i "$TMP/f.rgb" -vf \
"$(cap 0.5 6.6 'Xoay chuột nhiều vòng' 'Choáng'),$(cap 6.7 9.7 'Lắc chuột mạnh' 'Giật mình'),$(cap 9.9 14.2 'Đưa chuột qua lại nhẹ' 'Thích'),$(cap 14.3 18.6 'Giữ nút rồi rê' 'Bị kéo theo'),$(cap 18.9 23.7 'Bấm liên tục' 'Bực'),$(cap 23.9 38 'Bắt chạy theo lâu' 'Mệt'),fps=${FPS:-20},split[a][b];[a]palettegen=max_colors=192:stats_mode=full[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle" \
  -y "${1:-tam-trang.gif}"
  exit
fi
CHAY='Chạy theo chuột'; RANH='Chuột đứng yên thì lăn tròn'
TRAI='Chuột trái\: đập chân trái'; PHAI='Chuột phải\: đập chân phải'; GIUA='Nút giữa\: vồ bằng hai chân'
case "$WHO" in
  meo) CON="mèo"; NEN="Nền tối vẫn rõ nhờ viền trắng" ;;
  ho_ly) CON="hồ ly"; NEN="Nhân vật hồ ly trắng, đổi trong menu" ;;
  qua_cam) CON="quả cam"; NEN="Nhân vật quả cam, đổi trong menu"
    CHAY='Lăn theo chuột'; RANH='Chuột đứng yên thì xoay tít'
    TRAI='Chuột trái\: đập tay trái'; PHAI='Chuột phải\: đập tay phải'; GIUA='Nút giữa\: nhảy lên, giáng hai tay' ;;
  phu_thuy) CON="phù thủy"; NEN="Nhân vật phù thủy nhỏ, đổi trong menu"
    CHAY='Bay theo chuột'; RANH='Chuột đứng yên thì nhào lộn'
    TRAI='Chuột trái\: vung đũa tay trái'; PHAI='Chuột phải\: vung đũa tay phải'; GIUA='Nút giữa\: vọt lên gọi vòng sao' ;;
  nguoi_may) CON="người máy"; NEN="Nhân vật người máy, đổi trong menu"
    CHAY='Nhảy lò xo theo chuột'; RANH='Chuột đứng yên thì xoay đầu, mở nhạc'
    TRAI='Chuột trái\: đập càng trái'; PHAI='Chuột phải\: đập càng phải'; GIUA='Nút giữa\: bật lò xo, giáng hai càng' ;;
  chuot_hong) CON="chuột hồng"; NEN="Nhân vật chuột hồng, đổi trong menu"
    CHAY='Lon ton chạy theo chuột'; RANH='Chuột đứng yên thì chạy vòng đuổi đuôi'
    TRAI='Chuột trái\: đập tay trái'; PHAI='Chuột phải\: đập tay phải'; GIUA='Nút giữa\: vồ bằng hai tay' ;;
esac
S=$(cargo run -q --release --example film -- "$TMP/f.rgb" 1.2 "$WHO")
cap() { printf "drawtext=fontfile=%s:text='%s':fontsize=20:fontcolor=0x55565c:x=24:y=20:enable='between(t,%s,%s)'" "$FONT" "$3" "$1" "$2"; }
ffmpeg -v error -f rawvideo -pix_fmt rgb24 -s "$S" -r 60 -i "$TMP/f.rgb" -vf \
"$(cap 0 5 "$CHAY"),$(cap 5.02 8.9 "$RANH"),$(cap 9.6 11.75 "$TRAI"),$(cap 11.77 13.8 "$PHAI"),$(cap 13.82 16.8 "$GIUA"),$(cap 16.82 19.2 "Ô nhập chữ thì $CON ẩn đi"),$(cap 19.22 24 "$NEN"),fps=${FPS:-25},split[a][b];[a]palettegen=max_colors=128:stats_mode=full[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle" \
-y "${1:-xem-truoc.gif}"
