#!/bin/sh
# Dựng lại ảnh động xem trước: ./xem-truoc.sh [tệp.gif] [meo|holy] (cần cargo, ffmpeg và một phông có dấu tiếng Việt)
set -e
cd "$(dirname "$0")"
FONT="${FONT:-$(fc-match -f '%{file}' 'sans:lang=vi')}"
TMP="$(mktemp -d)"
WHO="${2:-meo}"
if [ "$WHO" = holy ]; then CON="hồ ly"; NEN="Nhân vật hồ ly trắng, đổi trong menu"; else CON="mèo"; NEN="Nền tối vẫn rõ nhờ viền trắng"; fi
S=$(cargo run -q --release --example film -- "$TMP/f.rgb" 1.2 "$WHO")
cap() { printf "drawtext=fontfile=%s:text='%s':fontsize=20:fontcolor=0x55565c:x=24:y=20:enable='between(t,%s,%s)'" "$FONT" "$3" "$1" "$2"; }
ffmpeg -v error -f rawvideo -pix_fmt rgb24 -s "$S" -r 60 -i "$TMP/f.rgb" -vf \
"$(cap 0 5 'Chạy theo chuột'),$(cap 5.02 8.9 'Chuột đứng yên thì lăn tròn'),$(cap 9.6 11.75 'Chuột trái\: đập chân trái'),$(cap 11.77 13.8 'Chuột phải\: đập chân phải'),$(cap 13.82 16.8 'Nút giữa\: vồ bằng hai chân'),$(cap 16.82 19.2 "Ô nhập chữ thì $CON ẩn đi"),$(cap 19.22 24 "$NEN"),fps=${FPS:-25},split[a][b];[a]palettegen=max_colors=128:stats_mode=full[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle" \
-y "${1:-xem-truoc.gif}"
