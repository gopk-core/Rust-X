#!/bin/sh
# Linux 交叉编译 Windows 版（MinGW）；需要 mingw-w64 与 rustup target
set -e
ROOT=$(cd "$(dirname "$0")/.." && pwd)
VERSION=$(grep '^version' "$ROOT/Cargo.toml" | head -1 | cut -d'"' -f2)
command -v x86_64-w64-mingw32-gcc >/dev/null || { echo "需要 mingw-w64：sudo apt install mingw-w64"; exit 1; }
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
OUT="$ROOT/packaging/windows/rustx-${VERSION}-windows-x86_64"
rm -rf "$OUT"; mkdir -p "$OUT"
cp "$ROOT/target/x86_64-pc-windows-gnu/release/rustx.exe" "$OUT/"
cp "$ROOT/README.md" "$ROOT/EXTENSIONS.md" "$OUT/"
cat > "$OUT/README-Windows.txt" <<'TXT'
RustX (RX) for Windows 10/11

1. 解压整个目录（不要只拿 exe，README 可留可删）。
2. 双击 rustx.exe 运行；或在 PowerShell 里 .\rustx.exe D:\code\my-project
3. 配置（可选）：
   - cargo/rustc：安装 rustup 后自动使用
   - Android：设置 ANDROID_HOME 环境变量指向 SDK
4. 首次启动会在 %APPDATA%\rustx\ 下生成 state 与 settings.json
5. 需要图形驱动支持 OpenGL 3.x（Win10/11 默认满足）
TXT
if command -v zip >/dev/null 2>&1; then
  (cd "$ROOT/packaging/windows" && zip -qr "$ROOT/rustx-${VERSION}-windows-x86_64.zip" "rustx-${VERSION}-windows-x86_64")
else
  (cd "$ROOT/packaging/windows" && python3 -m zipfile -c "$ROOT/rustx-${VERSION}-windows-x86_64.zip" "rustx-${VERSION}-windows-x86_64")
fi
echo "zip done"
