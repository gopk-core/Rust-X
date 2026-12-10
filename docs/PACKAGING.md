# 打包与分发

| 目标 | 命令 | 产物 |
|---|---|---|
| Debian/Ubuntu | `sh packaging/build-deb.sh` | `rustx_0.1.0_amd64.deb` |
| Arch | `sh packaging/build-arch.sh` | `rustx-0.1.0-1-x86_64.pkg.tar.zst` |
| 通用 Linux | `sh packaging/build-generic.sh` | `rustx-0.1.0-linux-x86_64.tar.gz` |
| npm | `cd packaging/npm && npm pack` | `rustx-0.1.0.tgz` |
| Windows 10/11 | `sh packaging/build-windows.sh` | `rustx-0.1.0-windows-x86_64.zip`（需 mingw-w64） |
| macOS | `sh packaging/build-macos.sh`（在 mac 上） | `RustX-0.1.0.dmg`（通用二进制） |

## 单文件可执行

RustX 本身就是单个二进制，运行时只需要系统库（X11/OpenGL）。各架构：

```bash
cargo build --release --target x86_64-unknown-linux-gnu    # amd64
cargo build --release --target aarch64-unknown-linux-gnu   # arm64
cargo build --release --target armv7-unknown-linux-gnueabihf
cargo build --release --target i686-unknown-linux-gnu      # x86
cargo build --release --target x86_64-unknown-linux-musl   # 完全静态
```

交叉编译非本机架构时，需要对应的 gcc 交叉工具链与目标架构的 X11 开发库
（`libx11-dev:arm64` 等），否则链接阶段会停在 X11/GL 依赖上。musl 静态版
在部分机器上还会因为 glutin 动态加载 GL 而需要额外处理。

## 说明

- Windows 包用 MinGW 交叉出 `.exe`，不需要 MSVC 运行时。
- macOS 必须在 macOS 上构建（需要 SDK 与 lipo/iconutil），Linux 上无法链接 Mach-O。
- 版本号来自 `Cargo.toml`，三个脚本都会自动读取。
