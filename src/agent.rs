// Agent 运行时：OpenAI / Anthropic 协议、工具调用、权限审核、多 Agent 通信。

use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
pub enum Item {
    User(String),
    Text(String),
    Call { id: String, name: String, args: String },
    Result { id: String, name: String, content: String },
}

#[derive(Clone)]
pub struct Agent {
    pub id: u64,
    pub name: String,
    pub history: Vec<Item>,
    pub input: String,
    pub provider: usize,
    pub model: String,
    pub thinking: u8,
    pub permission: String,
    pub busy: bool,
    pub status: String,
    pub tab_open: bool,
    pub pending: Option<Approval>,
}

#[derive(Clone)]
pub struct Approval {
    pub tool: String,
    pub summary: String,
    pub payload: String,
}

pub enum Ev {
    Info(String),
    Text(String),
    Call(String, String),
    Result(String),
    Approve(Approval),
    Error(String),
    Done,
}

pub struct Runtime {
    pub agents: Vec<Agent>,
    pub active: usize,
    pub rx: Option<Receiver<Ev>>,
    pub tx: Option<Sender<bool>>,
    pub bus: Arc<Mutex<Vec<(usize, String)>>>,
    pub log: Vec<String>,
}

impl Runtime {
    pub fn new() -> Self {
        Runtime {
            agents: Vec::new(),
            active: 0,
            rx: None,
            tx: None,
            bus: Arc::new(Mutex::new(Vec::new())),
            log: Vec::new(),
        }
    }

    pub fn spawn_agent(&mut self, n: usize, provider: usize, model: &str) -> usize {
        let id = self.agents.len() as u64 + 1;
        self.agents.push(Agent {
            id,
            name: format!("Agent NO.{}", n),
            history: Vec::new(),
            input: String::new(),
            provider,
            model: model.to_string(),
            thinking: 2,
            permission: "normal".into(),
            busy: false,
            status: String::new(),
            tab_open: false,
            pending: None,
        });
        self.agents.len() - 1
    }

    pub fn active_agent(&mut self) -> Option<&mut Agent> {
        self.agents.get_mut(self.active)
    }

    pub fn poll(&mut self) {
        let incoming: Vec<(usize, String)> = {
            let mut bus = self.bus.lock().unwrap();
            std::mem::take(&mut *bus)
        };
        for (idx, text) in incoming {
            if let Some(a) = self.agents.get_mut(idx) {
                a.history.push(Item::User(format!("[来自其他 Agent] {}", text)));
                a.status = "收到同伴消息".into();
            }
        }
        let mut events = Vec::new();
        if let Some(rx) = &self.rx {
            while let Ok(ev) = rx.try_recv() {
                events.push(ev);
            }
        }
        for ev in events {
            match ev {
                Ev::Info(s) => self.log.push(s),
                Ev::Text(s) => {
                    if let Some(a) = self.active_agent() {
                        a.history.push(Item::Text(s));
                        a.status = "已回复".into();
                    }
                }
                Ev::Call(name, args) => {
                    if let Some(a) = self.active_agent() {
                        a.history.push(Item::Call {
                            id: format!("call_{}", a.history.len() + 1),
                            name: name.clone(),
                            args: args.clone(),
                        });
                        a.status = format!("调用 {}", name);
                    }
                    self.log.push(format!("tool {} {}", name, args));
                }
                Ev::Result(s) => {
                    if let Some(a) = self.active_agent() {
                        if let Some(Item::Call { id, name, .. }) = a
                            .history
                            .iter()
                            .rev()
                            .find(|i| matches!(i, Item::Call { .. }))
                            .cloned()
                        {
                            a.history.push(Item::Result {
                                id,
                                name,
                                content: s.clone(),
                            });
                        } else {
                            a.history.push(Item::Result {
                                id: String::new(),
                                name: String::new(),
                                content: s.clone(),
                            });
                        }
                    }
                    self.log.push(format!("result {}", s.chars().take(120).collect::<String>()));
                }
                Ev::Approve(a) => {
                    if let Some(ag) = self.active_agent() {
                        ag.pending = Some(a);
                    }
                }
                Ev::Error(e) => {
                    if let Some(a) = self.active_agent() {
                        a.history.push(Item::Text(format!("⚠ {}", e)));
                        a.status = "出错".into();
                    }
                    self.log.push(format!("error {}", e));
                }
                Ev::Done => {
                    if let Some(a) = self.active_agent() {
                        a.busy = false;
                        a.pending = None;
                        if a.status.is_empty() {
                            a.status = "就绪".into();
                        }
                    }
                }
            }
        }
    }

    pub fn reply_approval(&mut self, allow: bool) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(allow);
        }
        if let Some(a) = self.active_agent() {
            a.pending = None;
        }
    }

    pub fn send(&mut self, settings: crate::settings::Settings, cwd: PathBuf) {
        let idx = self.active;
        let Some(agent) = self.agents.get_mut(idx) else { return };
        let text = agent.input.trim().to_string();
        if text.is_empty() || agent.busy {
            return;
        }
        agent.input.clear();
        agent.history.push(Item::User(text));
        agent.busy = true;
        agent.status = "思考中…".into();

        let provider = match settings.providers.get(agent.provider) {
            Some(p) => p.clone(),
            None => {
                agent.history.push(Item::Text("⚠ 未选择提供商".into()));
                agent.busy = false;
                return;
            }
        };
        let history = agent.history.clone();
        let permission = agent.permission.clone();
        let model = agent.model.clone();
        let thinking = agent.thinking;
        let (ev_tx, ev_rx) = channel();
        let (ap_tx, ap_rx) = channel::<bool>();
        self.rx = Some(ev_rx);
        self.tx = Some(ap_tx);
        let bus = self.bus.clone();
        let peers: Vec<(usize, String)> = self
            .agents
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != idx)
            .map(|(i, a)| (i, a.name.clone()))
            .collect();

        std::thread::spawn(move || {
            run(provider, model, thinking, permission, history, cwd, peers, bus, ev_tx, ap_rx);
        });
    }
}

fn system_prompt(cwd: &PathBuf, peers: &[(usize, String)]) -> String {
    let mut s = format!(
        "你是 RustX 里的编码 Agent。工作目录：{}。可以用工具读写文件、列目录、执行命令。回答精简、直接给结论。",
        cwd.display()
    );
    if !peers.is_empty() {
        s.push_str(" 其他 Agent：");
        for (i, n) in peers {
            s.push_str(&format!("{}（索引 {}） ", n, i));
        }
        s.push_str("可以用 message_agent 与它们通信。");
    }
    s
}

fn tools_json() -> Value {
    json!([
        {"name":"read_file","description":"读取文本文件","input_schema":{"type":"object","properties":{"path":{"type":"string"}},"required":["path"]}},
        {"name":"write_file","description":"写入/覆盖文件","input_schema":{"type":"object","properties":{"path":{"type":"string"},"content":{"type":"string"}},"required":["path","content"]}},
        {"name":"list_dir","description":"列出目录","input_schema":{"type":"object","properties":{"path":{"type":"string"}},"required":["path"]}},
        {"name":"run_command","description":"在工作目录执行 shell 命令","input_schema":{"type":"object","properties":{"cmd":{"type":"string"}},"required":["cmd"]}},
        {"name":"delete_path","description":"删除文件或目录","input_schema":{"type":"object","properties":{"path":{"type":"string"}},"required":["path"]}},
        {"name":"message_agent","description":"给另一个 Agent 发消息","input_schema":{"type":"object","properties":{"agent":{"type":"integer"},"message":{"type":"string"}},"required":["agent","message"]}}
    ])
}

fn openai_messages(history: &[Item], sys: &str) -> Value {
    let mut msgs = vec![json!({"role":"system","content":sys})];
    for it in history {
        match it {
            Item::User(t) => msgs.push(json!({"role":"user","content":t})),
            Item::Text(t) => msgs.push(json!({"role":"assistant","content":t})),
            Item::Call { id, name, args } => msgs.push(json!({
                "role":"assistant","content":"",
                "tool_calls":[{"id":id,"type":"function","function":{"name":name,"arguments":args}}]
            })),
            Item::Result { id, content, .. } => msgs.push(json!({
                "role":"tool","tool_call_id":id,"content":content
            })),
        }
    }
    json!(msgs)
}

fn anthropic_messages(history: &[Item]) -> Value {
    let mut msgs: Vec<Value> = Vec::new();
    for it in history {
        match it {
            Item::User(t) => msgs.push(json!({"role":"user","content":[{"type":"text","text":t}]})),
            Item::Text(t) => msgs.push(json!({"role":"assistant","content":[{"type":"text","text":t}]})),
            Item::Call { id, name, args } => {
                let input: Value = serde_json::from_str(args).unwrap_or_else(|_| json!({}));
                msgs.push(json!({"role":"assistant","content":[{"type":"tool_use","id":id,"name":name,"input":input}]}));
            }
            Item::Result { id, content, .. } => {
                msgs.push(json!({"role":"user","content":[{"type":"tool_result","tool_use_id":id,"content":content}]}));
            }
        }
    }
    json!(msgs)
}

fn http_post(url: &str, headers: Vec<(&str, String)>, body: &Value) -> Result<String, String> {
    let mut cmd = std::process::Command::new("curl");
    cmd.arg("-sS").arg("--max-time").arg("170").arg("-X").arg("POST").arg(url);
    cmd.arg("-H").arg("content-type: application/json");
    for (k, v) in headers {
        cmd.arg("-H").arg(format!("{}: {}", k, v));
    }
    cmd.arg("--data-binary").arg("@-");
    cmd.stdin(std::process::Stdio::piped());
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("curl 启动失败: {}", e))?;
    if let Some(mut stdin) = child.stdin.take() {
        use std::io::Write;
        let _ = stdin.write_all(body.to_string().as_bytes());
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "curl 失败: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

fn run(
    provider: crate::settings::Provider,
    model: String,
    thinking: u8,
    permission: String,
    history: Vec<Item>,
    cwd: PathBuf,
    peers: Vec<(usize, String)>,
    bus: Arc<Mutex<Vec<(usize, String)>>>,
    ev: Sender<Ev>,
    approve: Receiver<bool>,
) {
    let sys = system_prompt(&cwd, &peers);
    if provider.api_key.trim().is_empty() {
        let _ = ev.send(Ev::Error(format!(
            "{} 未配置 API Key（设置 → AI）",
            provider.name
        )));
        let _ = ev.send(Ev::Done);
        return;
    }
    let mut history = history;
    for _round in 0..8 {
        let (url, headers, body) = if provider.protocol == "anthropic" {
            let mut b = json!({
                "model": model,
                "max_tokens": 4096,
                "system": sys,
                "messages": anthropic_messages(&history),
                "tools": tools_json().as_array().map(|arr| arr.iter().map(|t| {
                    json!({"name": t["name"], "description": t["description"], "input_schema": t["input_schema"]})
                }).collect::<Vec<_>>()).unwrap_or_default()
            });
            if thinking > 0 {
                b["thinking"] = json!({"type":"enabled","budget_tokens": 1024 * thinking as u32});
            }
            (
                format!("{}/messages", provider.base_url.trim_end_matches('/')),
                vec![
                    ("x-api-key", provider.api_key.clone()),
                    ("anthropic-version", "2023-06-01".to_string()),
                ],
                b,
            )
        } else {
            let mut b = json!({
                "model": model,
                "messages": openai_messages(&history, &sys),
                "tools": tools_json().as_array().map(|arr| arr.iter().map(|t| {
                    json!({"type":"function","function":{"name": t["name"], "description": t["description"], "parameters": t["input_schema"]}})
                }).collect::<Vec<_>>()).unwrap_or_default()
            });
            if thinking > 0 {
                b["reasoning_effort"] = json!(match thinking {
                    1 => "low",
                    2 => "medium",
                    _ => "high",
                });
            }
            (
                format!("{}/chat/completions", provider.base_url.trim_end_matches('/')),
                vec![("authorization", format!("Bearer {}", provider.api_key))],
                b,
            )
        };

        let text = match http_post(&url, headers, &body) {
            Ok(t) => t,
            Err(e) => {
                let _ = ev.send(Ev::Error(e));
                let _ = ev.send(Ev::Done);
                return;
            }
        };
        let v: Value = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(e) => {
                let _ = ev.send(Ev::Error(format!("响应解析失败: {}", e)));
                let _ = ev.send(Ev::Done);
                return;
            }
        };

        let mut calls: Vec<(String, String, String)> = Vec::new();
        let mut reply = String::new();
        if provider.protocol == "anthropic" {
            if let Some(items) = v["content"].as_array() {
                for it in items {
                    match it["type"].as_str().unwrap_or("") {
                        "text" => reply.push_str(it["text"].as_str().unwrap_or("")),
                        "tool_use" => {
                            calls.push((
                                it["id"].as_str().unwrap_or("call").to_string(),
                                it["name"].as_str().unwrap_or("").to_string(),
                                it["input"].to_string(),
                            ));
                        }
                        _ => {}
                    }
                }
            }
            if v.get("error").is_some() {
                let _ = ev.send(Ev::Error(v["error"].to_string()));
            }
        } else {
            if let Some(err) = v.get("error") {
                let _ = ev.send(Ev::Error(err.to_string()));
                let _ = ev.send(Ev::Done);
                return;
            }
            let msg = &v["choices"][0]["message"];
            reply = msg["content"].as_str().unwrap_or("").to_string();
            if let Some(tc) = msg["tool_calls"].as_array() {
                for c in tc {
                    calls.push((
                        c["id"].as_str().unwrap_or("call").to_string(),
                        c["function"]["name"].as_str().unwrap_or("").to_string(),
                        c["function"]["arguments"].as_str().unwrap_or("{}").to_string(),
                    ));
                }
            }
        }

        if !reply.trim().is_empty() {
            history.push(Item::Text(reply.clone()));
            let _ = ev.send(Ev::Text(reply));
        }
        if calls.is_empty() {
            break;
        }
        for (id, name, args) in calls {
            history.push(Item::Call {
                id: id.clone(),
                name: name.clone(),
                args: args.clone(),
            });
            let _ = ev.send(Ev::Call(name.clone(), args.clone()));
            let needs = match permission.as_str() {
                "strict" => true,
                "normal" => matches!(name.as_str(), "write_file" | "delete_path" | "run_command"),
                _ => false,
            };
            if needs {
                let summary = format!("{} {}", name, args.chars().take(200).collect::<String>());
                let _ = ev.send(Ev::Approve(Approval {
                    tool: name.clone(),
                    summary,
                    payload: args.clone(),
                }));
                match approve.recv_timeout(std::time::Duration::from_secs(300)) {
                    Ok(true) => {}
                    _ => {
                        let out = "操作被用户拒绝".to_string();
                        history.push(Item::Result {
                            id: id.clone(),
                            name: name.clone(),
                            content: out.clone(),
                        });
                        let _ = ev.send(Ev::Result(out));
                        continue;
                    }
                }
            }
            let out = exec_tool(&name, &args, &cwd, &bus);
            history.push(Item::Result {
                id: id.clone(),
                name: name.clone(),
                content: out.clone(),
            });
            let _ = ev.send(Ev::Result(out));
        }
    }
    let _ = ev.send(Ev::Done);
}

fn exec_tool(name: &str, args: &str, cwd: &PathBuf, bus: &Arc<Mutex<Vec<(usize, String)>>>) -> String {
    let v: Value = serde_json::from_str(args).unwrap_or_else(|_| json!({}));
    match name {
        "read_file" => {
            let p = cwd.join(v["path"].as_str().unwrap_or(""));
            match std::fs::read_to_string(&p) {
                Ok(t) => t.chars().take(60_000).collect(),
                Err(e) => format!("读取失败: {}", e),
            }
        }
        "write_file" => {
            let p = cwd.join(v["path"].as_str().unwrap_or(""));
            if let Some(parent) = p.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let content = v["content"].as_str().unwrap_or("");
            match std::fs::write(&p, content) {
                Ok(_) => format!("已写入 {} 字节", content.len()),
                Err(e) => format!("写入失败: {}", e),
            }
        }
        "list_dir" => {
            let p = cwd.join(v["path"].as_str().unwrap_or("."));
            match std::fs::read_dir(&p) {
                Ok(rd) => {
                    let mut names: Vec<String> = rd
                        .flatten()
                        .map(|e| {
                            let n = e.file_name().to_string_lossy().to_string();
                            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                                format!("{}/", n)
                            } else {
                                n
                            }
                        })
                        .collect();
                    names.sort();
                    names.join("\n")
                }
                Err(e) => format!("列目录失败: {}", e),
            }
        }
        "run_command" => {
            let cmd = v["cmd"].as_str().unwrap_or("");
            let out = std::process::Command::new("sh")
                .arg("-c")
                .arg(cmd)
                .current_dir(cwd)
                .env("PATH", crate::proc::tool_path())
                .output();
            match out {
                Ok(o) => {
                    let mut s = String::from_utf8_lossy(&o.stdout).to_string();
                    s.push_str(&String::from_utf8_lossy(&o.stderr));
                    s.push_str(&format!("\n[exit {}]", o.status.code().unwrap_or(-1)));
                    s.chars().take(20_000).collect()
                }
                Err(e) => format!("执行失败: {}", e),
            }
        }
        "delete_path" => {
            let p = cwd.join(v["path"].as_str().unwrap_or(""));
            let r = if p.is_dir() {
                std::fs::remove_dir_all(&p)
            } else {
                std::fs::remove_file(&p)
            };
            match r {
                Ok(_) => "已删除".into(),
                Err(e) => format!("删除失败: {}", e),
            }
        }
        "message_agent" => {
            let idx = v["agent"].as_u64().unwrap_or(0) as usize;
            let msg = v["message"].as_str().unwrap_or("").to_string();
            bus.lock().unwrap().push((idx, msg));
            "已发送".into()
        }
        other => format!("未知工具 {}", other),
    }
}
