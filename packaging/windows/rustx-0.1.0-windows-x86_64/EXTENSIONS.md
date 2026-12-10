# RustX 扩展规范 v1

扩展是一个 **tar.gz** 归档，后缀用 `.x` 防止被当成普通压缩包误开。

## 目录结构

```
my-ext.x
└── rustx.toml          # 必须，位于归档根目录
    README.md           # 可选，安装后可在设置里查看
    themes/…            # 可选，随便放什么
```

## rustx.toml

```toml
[extension]
id = "com.example.nord"        # 唯一 ID，安装目录名
name = "Nord Pack"
version = "1.0.0"
author = "someone"
description = "Nord 配色与两个常用命令"
homepage = "https://example.com"   # 可选
api = 1                             # 规范版本

[[command]]                         # 可多条
name = "格式化 Rust"
exec = "cargo fmt"
description = "在项目根执行"

[[command]]
name = "跑测试"
exec = "cargo test"

[[theme]]                           # 可多条
name = "Nord"
accent = "#88c0d0"                  # 必填
bg = "#2e3440"                      # 可选
panel = "#3b4252"                   # 可选
text = "#eceff4"                    # 可选
```

## 行为

- 安装：`设置 → 扩展 → 安装扩展`，选 `.x` 文件 → 弹出**信任提示**，显示 ID、作者、版本、描述、命令与主题清单 → 点「信任并安装」才解包到 `~/.local/share/rustx/extensions/<id>/`。
- 解包拒绝绝对路径与 `..`，不会写到安装目录之外。
- 命令在项目根目录执行；主题一键套用主题色。
- 卸载：设置里点「卸载」，删除安装目录。
- 目前扩展是**声明式**的：命令 + 主题。运行时接口（Rust 动态库 / 脚本钩子）留到 v2，规范里 `api` 字段就是给那时用的。

## 打包

```bash
cd my-ext
tar -czf ../my-ext.x .
```

## 安全

扩展命令以你的身份运行，和你在终端敲命令等价。只装你信任的来源。
