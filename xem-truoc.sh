#!/bin/sh
# Dựng lại ảnh động xem trước: ./xem-truoc.sh [tệp.gif] [meo|ho_ly|qua_cam|phu_thuy|tam_trang] (cần cargo, ffmpeg và một phông có dấu tiếng Việt)
set -e
cd "$(dirname "$0")"
FONT="${FONT:-$(fc-match -f '%{file}' 'sans:lang=vi')}"
TMP="$(mktemp -d)"
WHO="${2:-meo}"
if [ "$WHO" = tam_trang ]; then
  # Bốn nhân vật cạnh nhau, cùng một đường chuột; các mốc giây khớp với examples/phim_tam_trang.rs
  S=$(cargo run -q --release --example phim_tam_trang -- "$TMP/f.rgb" 1.0)
  cap() { printf "drawtext=fontfile=%s:text='%s':fontsize=17:fontcolor=0x55565c:x=12:y=10:enable='between(t,%s,%s)'" "$FONT" "$3" "$1" "$2"; }
  ffmpeg -v error -f rawvideo -pix_fmt rgb24 -s "$S" -r 60 -i "$TMP/f.rgb" -vf \
"$(cap 0.5 6.6 'Xoay chuột nhiều vòng\: choáng'),$(cap 6.7 9.7 'Lắc chuột mạnh\: giật mình'),$(cap 9.9 14.2 'Đưa qua lại nhẹ\: thích'),$(cap 14.3 18.6 'Giữ nút rồi rê\: bị kéo theo'),$(cap 18.9 23.7 'Bấm liên tục\: bực'),$(cap 23.9 38 'Chạy theo lâu\: mệt'),fps=${FPS:-20},split[a][b];[a]palettegen=max_colors=160:stats_mode=full[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle" \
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
esac
S=$(cargo run -q --release --example film -- "$TMP/f.rgb" 1.2 "$WHO")
cap() { printf "drawtext=fontfile=%s:text='%s':fontsize=20:fontcolor=0x55565c:x=24:y=20:enable='between(t,%s,%s)'" "$FONT" "$3" "$1" "$2"; }
ffmpeg -v error -f rawvideo -pix_fmt rgb24 -s "$S" -r 60 -i "$TMP/f.rgb" -vf \
"$(cap 0 5 "$CHAY"),$(cap 5.02 8.9 "$RANH"),$(cap 9.6 11.75 "$TRAI"),$(cap 11.77 13.8 "$PHAI"),$(cap 13.82 16.8 "$GIUA"),$(cap 16.82 19.2 "Ô nhập chữ thì $CON ẩn đi"),$(cap 19.22 24 "$NEN"),fps=${FPS:-25},split[a][b];[a]palettegen=max_colors=128:stats_mode=full[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle" \
-y "${1:-xem-truoc.gif}"
