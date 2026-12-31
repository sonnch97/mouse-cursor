#!/usr/bin/env bash
# Dựng bộ cài trên Linux (Ubuntu 24.04). Cần: rustup target add x86_64-pc-windows-gnu
#                                            sudo apt install mingw-w64 nsis
#
#   ./dong-goi.sh                 -> dist/       bộ cài để phát hành
#   ./dong-goi.sh thu             -> dist-thu/   hai bản giả để chạy thử việc tự cập nhật
#
# Biến môi trường MOUSE_CURSOR_KHO=ten/kho cho app biết tìm bản mới ở đâu trên GitHub.
# Để trống thì app không tự cập nhật. GitHub Actions tự điền biến này.
set -euo pipefail
cd "$(dirname "$0")"
T=x86_64-pc-windows-gnu
BAN=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
[[ $BAN =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "Số bản trong Cargo.toml phải có dạng 1.4.0, đang là '$BAN'" >&2; exit 1; }

# Phần viết về một bản trong THAY-DOI.md, từ dòng "## 1.4.0" tới mục kế tiếp
diem_moi() { awk -v b="## $1" '$0 == b {ok=1; next} /^## / {ok=0} ok' THAY-DOI.md | sed '/./,$!d'; }

# Tệp ngôn ngữ của NSIS viết tiếng Việt bằng dấu rời, dễ hiện lệch; đổi sang chữ có dấu dựng sẵn
NN=$PWD/target/nsis-ngon-ngu
mkdir -p "$NN"
python3 -I - "$NN" <<'PY'
import glob, pathlib, sys, unicodedata
for f in glob.glob("/usr/share/nsis/Contrib/Language files/Vietnamese.ns*") + glob.glob("/usr/share/nsis/Contrib/Language files/Vietnamese.nlf"):
    p = pathlib.Path(f)
    pathlib.Path(sys.argv[1], p.name).write_text(unicodedata.normalize("NFC", p.read_text("utf-8-sig")), "utf-8-sig")
PY

# goi <số bản> <thư mục ra> <kho>
goi() {
  mkdir -p "$2"
  local ra; ra=$(cd "$2" && pwd)
  cargo build --release --target "$T"
  local nsi=(-V2 -INPUTCHARSET UTF8 "-DNN=$NN" "-DBAN=$1" "-DEXE=$PWD/target/$T/release/mouse-cursor.exe" "-DRA=$ra/mouse-cursor-cai-dat.exe")
  if [ -n "$3" ]; then nsi+=("-DKHO=$3" "-DNHA_PHAT_HANH=${3%%/*}"); fi
  makensis "${nsi[@]}" cai-dat/cai-dat.nsi
  {
    echo "ban=$1"
    echo "co=$(stat -c %s "$ra/mouse-cursor-cai-dat.exe")"
    echo "sha256=$(sha256sum "$ra/mouse-cursor-cai-dat.exe" | cut -d' ' -f1)"
    echo "moi=$(diem_moi "$1" | sed -n 's/^- //p' | head -3 | paste -sd'|' | sed 's/|/ /g; s/[*`]//g')"
  } > "$ra/cap-nhat.txt"
}

if [ "${1:-}" = thu ]; then
  # Bản "cu" mang số bản thật, bản "moi" mang số 99.0.0; cả hai tìm bản mới ở máy chủ giả trong thu_windows
  export MOUSE_CURSOR_KHO=thu/mouse-cursor MOUSE_CURSOR_MAY_CHU_THU=http://127.0.0.1:8765
  rm -rf dist-thu
  MOUSE_CURSOR_BAN_THU=$BAN goi "$BAN" dist-thu/cu "$MOUSE_CURSOR_KHO"
  MOUSE_CURSOR_BAN_THU=99.0.0 goi 99.0.0 dist-thu/moi "$MOUSE_CURSOR_KHO"
  cargo build --release --target "$T" --example thu_windows
  cp "target/$T/release/examples/thu_windows.exe" dist-thu/
  tep_thu=$(cargo test --release --target "$T" --bin mouse-cursor --no-run 2>&1 | tee /dev/stderr | sed -n 's/.*Executable.*(\(.*\))$/\1/p')
  cp "$tep_thu" dist-thu/kiem_thu.exe
else
  unset MOUSE_CURSOR_MAY_CHU_THU MOUSE_CURSOR_BAN_THU
  export MOUSE_CURSOR_KHO="${MOUSE_CURSOR_KHO:-}"
  rm -rf dist
  goi "$BAN" dist "$MOUSE_CURSOR_KHO"
  diem_moi "$BAN" > dist/diem-moi.md
  [ -s dist/diem-moi.md ] || echo "Chưa có mục '## $BAN' trong THAY-DOI.md, phần giới thiệu bản phát hành sẽ trống." >&2
  if [ -n "$MOUSE_CURSOR_KHO" ]; then echo "Bản $BAN, tự cập nhật từ github.com/$MOUSE_CURSOR_KHO"; else echo "Bản $BAN, không tự cập nhật (chưa đặt MOUSE_CURSOR_KHO)"; fi
fi
ls -l dist*/ 2>/dev/null || true
