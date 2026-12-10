// 子进程任务执行：构建/运行命令，实时输出到控制台面板。

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver};

pub(crate) fn tool_path() -> String {
    let base = std::env::var("PATH").unwrap_or_else(|_| "/usr/local/bin:/usr/bin:/bin".into());
    match std::env::var("HOME") {
        Ok(home) if !home.is_empty() => format!(
            "{h}/.cargo/bin:{h}/.local/bin:/usr/local/bin:{base}",
            h = home,
            base = base
        ),
        _ => format!("/usr/local/bin:{base}"),
    }
}

pub struct LogLine {
    pub text: String,
    pub stderr: bool,
}

pub enum Msg {
    Line(String, bool),
    Done(Option<i32>),
}

pub struct Runner {
    pub lines: Vec<LogLine>,
    pub running: bool,
    pub rx: Option<Receiver<Msg>>,
    pub title: String,
    pub cwd: Option<PathBuf>,
    pub exit: Option<Option<i32>>,
    pub scroll_to_end: bool,
}

impl Runner {
    pub fn new() -> Self {
        Runner {
            lines: Vec::new(),
            running: false,
            rx: None,
            title: String::new(),
            cwd: None,
            exit: None,
            scroll_to_end: false,
        }
    }

    pub fn clear(&mut self) {
        self.lines.clear();
        self.exit = None;
    }

    pub fn push(&mut self, text: impl Into<String>, stderr: bool) {
        self.lines.push(LogLine {
            text: text.into(),
            stderr,
        });
        if self.lines.len() > 5000 {
            self.lines.drain(0..1000);
        }
        self.scroll_to_end = true;
    }

    pub fn spawn(&mut self, cwd: &Path, cmd: &str, title: &str) {
        self.clear();
        self.running = true;
        self.title = title.to_string();
        self.cwd = Some(cwd.to_path_buf());
        self.push(format!("$ {}", cmd), false);
        self.push(format!("# cwd: {}", cwd.display()), false);

        let (tx, rx) = channel();
        self.rx = Some(rx);

        let cwd = cwd.to_path_buf();
        let cmd = cmd.to_string();
        std::thread::spawn(move || {
            let mut command = Command::new("sh");
            command
                .arg("-c")
                .arg(&cmd)
                .current_dir(&cwd)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .env("PATH", tool_path())
                .env("TERM", "dumb")
                .env("CLICOLOR", "0")
                .env("CARGO_TERM_COLOR", "never");
            match command.spawn() {
                Ok(mut child) => {
                    let stdout = child.stdout.take();
                    let stderr = child.stderr.take();
                    let tx2 = tx.clone();
                    let h1 = stdout.map(|out| {
                        let tx = tx2.clone();
                        std::thread::spawn(move || {
                            let reader = BufReader::new(out);
                            for line in reader.lines().map_while(Result::ok) {
                                if tx.send(Msg::Line(line, false)).is_err() {
                                    break;
                                }
                            }
                        })
                    });
                    let tx3 = tx.clone();
                    let h2 = stderr.map(|err| {
                        let tx = tx3.clone();
                        std::thread::spawn(move || {
                            let reader = BufReader::new(err);
                            for line in reader.lines().map_while(Result::ok) {
                                if tx.send(Msg::Line(line, true)).is_err() {
                                    break;
                                }
                            }
                        })
                    });
                    let status = child.wait();
                    if let Some(h) = h1 {
                        let _ = h.join();
                    }
                    if let Some(h) = h2 {
                        let _ = h.join();
                    }
                    let code = status.ok().and_then(|s| s.code());
                    let _ = tx.send(Msg::Done(code));
                }
                Err(e) => {
                    let _ = tx.send(Msg::Line(format!("启动失败: {}", e), true));
                    let _ = tx.send(Msg::Done(None));
                }
            }
        });
    }

    pub fn poll(&mut self) {
        let mut done: Option<Option<i32>> = None;
        let mut incoming: Vec<(String, bool)> = Vec::new();
        if let Some(rx) = &self.rx {
            loop {
                match rx.try_recv() {
                    Ok(Msg::Line(text, err)) => incoming.push((text, err)),
                    Ok(Msg::Done(code)) => {
                        done = Some(code);
                        break;
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        done = Some(None);
                        break;
                    }
                }
            }
        }
        for (text, err) in incoming {
            self.push(text, err);
        }
        if let Some(code) = done {
            self.running = false;
            self.rx = None;
            self.exit = Some(code);
            match code {
                Some(0) => self.push("[ok] 完成（退出码 0）", false),
                Some(c) => self.push(format!("[fail] 失败（退出码 {}）", c), true),
                None => self.push("[fail] 进程被信号终止", true),
            }
        }
    }
}
