# Agent 侧栏

底部功能栏点 **Agent**，或在文件标签条点 `Agent NO.1` 进对应侧栏。`Ctrl+Shift+A` 新建 Agent。

## 配置

- 提供商：设置 → AI，可加任意多个 OpenAI 或 Anthropic 协议的端点（Base URL + API Key + 模型列表）。
- 模型与思考档位：侧栏里直接切；档位 0–3，映射到 OpenAI 的 `reasoning_effort` 与 Anthropic 的 `thinking.budget_tokens`。
- 权限模式：
  - **严格**：每个工具调用都要你点「允许」。
  - **普通**：写文件、删文件、跑命令时询问；读文件与列目录直接执行。
  - **完全权限**：全部不询问。
- 请求由系统 `curl` 发出，本机不需要额外 TLS 依赖；Key 只存在 `~/.config/rustx/settings.json`。

## 工具

| 工具 | 说明 |
|---|---|
| `read_file` | 读工作目录内的文本文件（截断 60k 字符） |
| `write_file` | 写/覆盖文件，自动建父目录 |
| `list_dir` | 列目录，目录带 `/` 后缀 |
| `run_command` | 在项目根执行 shell 命令，回传 stdout+stderr+退出码 |
| `delete_path` | 删除文件或目录 |
| `message_agent` | 给另一个 Agent 发消息（多 Agent 协作） |

## 多 Agent

每个 Agent 有自己的历史、模型、权限。`message_agent` 走内部消息总线，接收方下一帧会看到
`[来自其他 Agent] …` 并可以继续处理。多个 Agent 可以并行跑：底部 Agent 标签页能看事件流。

## 工作目录

始终是当前项目根（左侧树顶部那个目录）。没打开项目时是进程当前目录。
