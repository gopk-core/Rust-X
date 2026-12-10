RustX (RX) for Windows 10/11

1. 解压整个目录（不要只拿 exe，README 可留可删）。
2. 双击 rustx.exe 运行；或在 PowerShell 里 .\rustx.exe D:\code\my-project
3. 配置（可选）：
   - cargo/rustc：安装 rustup 后自动使用
   - Android：设置 ANDROID_HOME 环境变量指向 SDK
4. 首次启动会在 %APPDATA%\rustx\ 下生成 state 与 settings.json
5. 需要图形驱动支持 OpenGL 3.x（Win10/11 默认满足）
