# RustX

一个 Rust 的 IDE。单文件二进制，纯 Rust + egui，没有 Electron、没有 JVM、没有 Python 运行时。

我平时在 XFCE/X11 上写代码，所以它按那个环境调过：启动快、内存小、侧栏和面板都能拖着改大小。

## 现在能做什么

- 项目树：新建文件/文件夹、重命名、删除、忽略 target/node_modules/.git
- 多标签编辑，行号、查找、撤销、深浅主题、字号缩放、自动换行
- 15+ 语言语法高亮（Rust、Python、JS/TS、C/C++、Go、Java、TOML、JSON、YAML、Shell、Markdown、HTML、CSS、SQL）
- 编辑器永远显示原始内容；右侧副侧栏显示渲染结果：
  - 图片（png/jpg/gif/webp/bmp/ico）在编辑区是十六进制只读视图，侧栏显示图像
  - SVG 侧栏光栅化渲染
  - HTML / Markdown 侧栏渲染（标题、列表、表格、代码块、图片、链接）
- 构建控制台：cargo build/run/check/test/fmt、npm、make、go，输出按错误/警告/成功上色
- 构建环境：Debian/Ubuntu、Fedora、Arch、Alpine、openSUSE、Windows 10/11（MSVC / MinGW / ARM64）、Android 四个 ABI，给三元组、ABI、API、依赖安装、构建、运行命令
- Android 面板：检测 SDK/platforms/build-tools/NDK，配 compileSdk / minSdk / targetSdk / NDK API、ABI、Release，生成 gradle 片段与命令，adb 设备列表、logcat
- Agent 侧栏：模型可选、思考档位、权限模式（严格/普通/完全），能读写文件、跑命令、测试；多个 Agent 可以互相发消息
- 设置（点左上角 RX）：8 国语言、主题、背景（纯色/渐变/网格/图片 + 模糊）、组件效果、主题色；AI 提供商（OpenAI / Anthropic 协议，可配多个）；扩展

## 界面

```
[RX] RustX  文件 视图 运行 帮助     打开项目 新建项目 构建 运行 保存 查找
项目树 240px │ 标签 + 行号编辑区 + 查找栏 │ 预览 / Agent 侧栏
输出 │ 构建环境 │ Android │ Agent
状态栏：行/列 · 语言 · 行数/字节 · 操作提示
```

## 快捷键

| 键 | 作用 |
|---|---|
| Ctrl+N / Ctrl+O | 新建文件 / 打开文件 |
| Ctrl+S / Ctrl+Shift+S | 保存 / 另存为 |
| Ctrl+W / Ctrl+Tab | 关闭标签 / 切换标签 |
| Ctrl+Shift+V | 预览侧栏 |
| Ctrl+Shift+A | 新建 Agent |
| Ctrl+, | 设置 |
| Ctrl+F | 查找 |
| Ctrl+B / F5 | 构建 / 运行 |
| F6 | 刷新文件树 |
| Ctrl+T | 深浅主题 |
| Ctrl+Z / Ctrl+Y | 撤销 / 重做 |

## 构建

```bash
cargo build --release      # 需要 rustc ≥ 1.95
```

## 安装

```bash
sudo dpkg -i rustx_0.1.0_amd64.deb     # Debian/Ubuntu
```

Arch、Windows、macOS、npm 的打包脚本在 `packaging/`。

## 扩展

见 [EXTENSIONS.md](EXTENSIONS.md)。扩展是 tar.gz（后缀 `.x`），安装时会显示作者与命令清单，确认后才落地。

## 配置

- `~/.config/rustx/state` — 上次的项目与打开的标签（纯文本）
- `~/.config/rustx/settings.json` — 外观、语言、AI 提供商、权限
- `~/.local/share/rustx/extensions/` — 已安装扩展

## 许可

MIT
