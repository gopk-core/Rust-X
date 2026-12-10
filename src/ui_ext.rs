// 设置弹窗、Agent 侧栏、新建项目、扩展信任弹窗、背景绘制。

use crate::app::{App, BottomTab, NewProject, RightMode};
use crate::i18n::{t, Lang};
use crate::settings::{hex_of, parse_hex, Provider, Settings};
use eframe::egui;
use egui::{Align, Color32, RichText, ScrollArea, TextEdit, Ui};
use std::path::PathBuf;

const TEMPLATES: &[(&str, &str)] = &[
    ("Rust 可执行", "Cargo.toml + src/main.rs"),
    ("Rust 库", "Cargo.toml + src/lib.rs"),
    ("Android (Gradle)", "settings.gradle + app 模块"),
    ("Web / 静态页", "index.html + css + js"),
    ("空目录", "只建目录"),
];

fn short(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        let t: String = s.chars().take(n).collect();
        format!("{}…", t)
    }
}

fn project_root(app: &App) -> PathBuf {
    app.tree
        .root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

impl App {

    pub(crate) fn agent_panel_ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let name = self
            .agents
            .agents
            .get(match self.right_mode {
                RightMode::Agent(i) => i,
                _ => self.agents.active,
            })
            .map(|a| a.name.clone())
            .unwrap_or_else(|| "Agent".into());
        egui::Window::new(format!("{} · Agent", name))
            .resizable(true)
            .default_size([440.0, 600.0])
            .default_pos([820.0, 90.0])
            .show(&ctx, |ui| self.agent_panel_body(ui));
    }

    pub(crate) fn agent_panel_body(&mut self, ui: &mut Ui) {
        let palette = self.palette;
        let fs = self.font_size;
        let idx = match self.right_mode {
            RightMode::Agent(i) => i.min(self.agents.agents.len().saturating_sub(1)),
            _ => self.agents.active,
        };
        if self.agents.agents.is_empty() {
            ui.label("还没有 Agent，按 Ctrl+Shift+A 新建");
            return;
        }
        let provider_names: Vec<String> = self
            .settings
            .providers
            .iter()
            .map(|p| p.name.clone())
            .collect();

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(&self.agents.agents[idx].name)
                    .strong()
                    .color(palette.accent),
            );
            let _ = fs;
            if ui.small_button("+").on_hover_text("新建 Agent (Ctrl+Shift+A)").clicked() {
                let n = self.agents.agents.len() + 1;
                let p = self.settings.active_provider;
                let m = self
                    .settings
                    .providers
                    .get(p)
                    .and_then(|x| x.models.first().cloned())
                    .unwrap_or_else(|| "gpt-4.1".into());
                self.agents.spawn_agent(n, p, &m);
                self.agents.active = self.agents.agents.len() - 1;
                self.right_mode = RightMode::Agent(self.agents.active);
            }
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if ui.small_button(t(self.lang, "close")).clicked() {
                    self.right_open = false;
                    self.right_mode = RightMode::Preview;
                }
            });
        });

        let cwd = project_root(self);
        let cwd_short: String = cwd.display().to_string().chars().rev().take(52).collect::<String>().chars().rev().collect();
        ui.label(
            RichText::new(format!("{}: …{}", t(self.lang, "working_dir"), cwd_short))
                .small()
                .color(palette.dim),
        );

        let agent = &mut self.agents.agents[idx];
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("agent-provider")
                .width(120.0)
                .selected_text(
                    provider_names
                        .get(agent.provider)
                        .cloned()
                        .unwrap_or_else(|| "—".into()),
                )
                .show_ui(ui, |ui| {
                    for (i, name) in provider_names.iter().enumerate() {
                        if ui.selectable_label(agent.provider == i, name).clicked() {
                            agent.provider = i;
                            if let Some(p) = self.settings.providers.get(i) {
                                if let Some(m) = p.models.first() {
                                    agent.model = m.clone();
                                }
                            }
                        }
                    }
                });
            let models = self
                .settings
                .providers
                .get(agent.provider)
                .map(|p| p.models.clone())
                .unwrap_or_default();
            egui::ComboBox::from_id_salt("agent-model")
                .width(160.0)
                .selected_text(short(&agent.model, 16))
                .show_ui(ui, |ui| {
                    for m in &models {
                        if ui.selectable_label(&agent.model == m, m).clicked() {
                            agent.model = m.clone();
                        }
                    }
                });
            ui.label(RichText::new(t(self.lang, "thinking")).small().color(palette.dim));
            for i in 0..4u8 {
                if ui
                    .selectable_label(agent.thinking == i, RichText::new(format!("{}", i)).small())
                    .clicked()
                {
                    agent.thinking = i;
                }
            }
            egui::ComboBox::from_id_salt("agent-perm")
                .width(150.0)
                .selected_text(match agent.permission.as_str() {
                    "strict" => t(self.lang, "strict"),
                    "full" => t(self.lang, "full"),
                    _ => t(self.lang, "normal"),
                })
                .show_ui(ui, |ui| {
                    for (k, label) in [
                        ("strict", t(self.lang, "strict")),
                        ("normal", t(self.lang, "normal")),
                        ("full", t(self.lang, "full")),
                    ] {
                        if ui.selectable_label(agent.permission == k, label).clicked() {
                            agent.permission = k.to_string();
                        }
                    }
                });
        });
        ui.separator();

        if let Some(p) = &self.agents.agents[idx].pending {
            let (summary, tool) = (p.summary.clone(), p.tool.clone());
            egui::Frame::NONE
                .fill(Color32::from_rgb(0x3A, 0x2E, 0x18))
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(format!("需要批准：{}", tool))
                            .color(Color32::from_rgb(0xE6, 0xC0, 0x6E))
                            .strong(),
                    );
                    ui.label(RichText::new(summary).monospace().small());
                    ui.horizontal(|ui| {
                        if ui.button("允许").clicked() {
                            self.agents.reply_approval(true);
                        }
                        if ui.button("拒绝").clicked() {
                            self.agents.reply_approval(false);
                        }
                    });
                });
            ui.separator();
        }

        let avail = (ui.available_height() - 96.0).max(80.0);
        ScrollArea::vertical()
            .id_salt("agent-scroll")
            .max_height(avail)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                for it in &self.agents.agents[idx].history {
                    match it {
                        crate::agent::Item::User(text) => {
                            ui.label(
                                RichText::new(format!("你: {}", text))
                                    .color(palette.accent)
                                    .size(fs - 1.0),
                            );
                        }
                        crate::agent::Item::Text(text) => {
                            ui.add(
                                egui::Label::new(RichText::new(text).size(fs - 1.0)).wrap(),
                            );
                        }
                        crate::agent::Item::Call { name, args, .. } => {
                            ui.label(
                                RichText::new(format!("→ {}({})", name, args.chars().take(120).collect::<String>()))
                                    .monospace()
                                    .size(fs - 3.0)
                                    .color(palette.mac),
                            );
                        }
                        crate::agent::Item::Result { content, .. } => {
                            let short: String = content.chars().take(400).collect();
                            ui.label(
                                RichText::new(format!("← {}", short))
                                    .monospace()
                                    .size(fs - 3.0)
                                    .color(palette.comment),
                            );
                        }
                    }
                    ui.add_space(3.0);
                }
            });

        ui.separator();
        let busy = self.agents.agents[idx].busy;
        ui.horizontal(|ui| {
            let input = &mut self.agents.agents[idx].input;
            let resp = ui.add(
                TextEdit::multiline(input)
                    .desired_rows(2)
                    .desired_width(f32::INFINITY)
                    .hint_text("给 Agent 下指令，回车发送"),
            );
            let enter = resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift);
            if busy {
                if ui.button(t(self.lang, "stop")).clicked() {
                    self.agents.rx = None;
                    self.agents.tx = None;
                    self.agents.agents[idx].busy = false;
                    self.agents.agents[idx].status = "已停止".into();
                }
            } else if ui.button(t(self.lang, "send")).clicked() || enter {
                let st = self.settings.clone();
                self.agents.active = idx;
                self.agents.send(st, cwd.clone());
            }
        });
        ui.label(
            RichText::new(&self.agents.agents[idx].status)
                .small()
                .color(palette.dim),
        );
    }

    pub(crate) fn agent_bottom(&mut self, ui: &mut Ui) {
        let palette = self.palette;
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Agents").strong());
                if ui.button("打开侧栏").clicked() {
                    self.right_open = true;
                    self.right_mode = RightMode::Agent(self.agents.active);
                }
                if ui.button("新 Agent (Ctrl+Shift+A)").clicked() {
                    let n = self.agents.agents.len() + 1;
                    let p = self.settings.active_provider;
                    let m = self
                        .settings
                        .providers
                        .get(p)
                        .and_then(|x| x.models.first().cloned())
                        .unwrap_or_else(|| "gpt-4.1".into());
                    self.agents.spawn_agent(n, p, &m);
                    self.agents.active = self.agents.agents.len() - 1;
                }
            });
            ui.separator();
            for (i, a) in self.agents.agents.iter().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&a.name).strong().size(self.font_size - 1.0));
                    ui.label(
                        RichText::new(format!(
                            "{} · {} · {}",
                            a.model,
                            match a.permission.as_str() {
                                "strict" => "严格",
                                "full" => "完全",
                                _ => "普通",
                            },
                            if a.busy { "运行中" } else { "空闲" }
                        ))
                        .small()
                        .color(palette.dim),
                    );
                    if ui.small_button("对话").clicked() {
                        self.agents.active = i;
                        self.right_open = true;
                        self.right_mode = RightMode::Agent(i);
                    }
                });
            }
            ui.separator();
            ui.label(RichText::new("事件").small().color(palette.dim));
            for line in self.agents.log.iter().rev().take(40) {
                ui.label(
                    RichText::new(line)
                        .monospace()
                        .size(self.font_size - 3.0)
                        .color(palette.comment),
                );
            }
        });
    }


    pub(crate) fn settings_window(&mut self, ctx: &egui::Context) {
        if !self.settings_open {
            return;
        }
        let mut open = self.settings_open;
        let palette = self.palette;
        egui::Window::new(format!("{} · RustX", t(self.lang, "settings")))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size([720.0, 560.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    for (i, name) in [
                        t(self.lang, "appearance"),
                        t(self.lang, "ai"),
                        t(self.lang, "extensions"),
                        t(self.lang, "about"),
                    ]
                    .iter()
                    .enumerate()
                    {
                        if ui
                            .selectable_label(self.settings_tab == i, RichText::new(*name).strong())
                            .clicked()
                        {
                            self.settings_tab = i;
                        }
                    }
                });
                ui.separator();
                ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    match self.settings_tab {
                        0 => self.appearance_tab(ui),
                        1 => self.ai_tab(ui),
                        2 => self.extensions_tab(ui),
                        _ => {
                            ui.heading("RustX (RX)");
                            ui.label("一个 Rust 的 IDE。");
                            ui.label(
                                RichText::new(format!("版本 {}", env!("CARGO_PKG_VERSION")))
                                    .small()
                                    .color(palette.dim),
                            );
                        }
                    }
                });
            });
        self.settings_open = open;
    }

    fn appearance_tab(&mut self, ui: &mut Ui) {
        let palette = self.palette;
        ui.label(RichText::new(t(self.lang, "language")).strong());
        ui.horizontal_wrapped(|ui| {
            for l in Lang::ALL {
                if ui.selectable_label(self.lang == l, l.label()).clicked() {
                    self.lang = l;
                    self.settings.lang = l.code().to_string();
                    self.settings.save();
                }
            }
        });
        ui.add_space(6.0);
        ui.label(RichText::new(t(self.lang, "theme")).strong());
        ui.horizontal_wrapped(|ui| {
            for (k, name) in [("dark", "Dark"), ("light", "Light")] {
                if ui
                    .selectable_label(self.settings.theme == k, name)
                    .clicked()
                {
                    self.settings.theme = k.into();
                    self.theme = if k == "light" {
                        crate::app::Theme::Light
                    } else {
                        crate::app::Theme::Dark
                    };
                    self.apply_theme(ui.ctx());
                    self.settings.save();
                }
            }
        });
        ui.add_space(6.0);
        ui.label(RichText::new(t(self.lang, "background")).strong());
        ui.horizontal_wrapped(|ui| {
            for (k, name) in [
                ("solid", "纯色"),
                ("gradient", "渐变"),
                ("grid", "网格"),
                ("image", "图片"),
            ] {
                if ui
                    .selectable_label(self.settings.bg_style == k, name)
                    .clicked()
                {
                    self.settings.bg_style = k.into();
                    self.settings.save();
                }
            }
            ui.add(
                egui::Slider::new(&mut self.settings.blur, 0.0..=24.0)
                    .text(t(self.lang, "blur"))
                    .show_value(false),
            );
        });
        if self.settings.bg_style == "image" {
            ui.horizontal(|ui| {
                ui.add(
                    TextEdit::singleline(&mut self.settings.bg_image)
                        .desired_width(360.0)
                        .hint_text("背景图路径（png/jpg）"),
                );
                if ui.button("应用").clicked() {
                    self.settings.save();
                    self.bg_texture = None;
                    self.preview.invalidate();
                }
            });
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.settings.glass, t(self.lang, "effects"));
            ui.checkbox(&mut self.settings.shadow, "Shadow");
            ui.add(egui::Slider::new(&mut self.settings.rounding, 0..=16).text("圆角"));
        });
        ui.add_space(6.0);
        ui.label(RichText::new(t(self.lang, "accent")).strong());
        ui.horizontal_wrapped(|ui| {
            for hex in ["#4da8ff", "#9cdc6e", "#c686ff", "#f0a55c", "#e06c9f", "#5fd0e0"] {
                if let Some(c) = parse_hex(hex) {
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
                    ui.painter().rect_filled(rect, 5.0, c);
                    if resp.clicked() {
                        self.accent = c;
                        self.palette.accent = c;
                        self.settings.accent = hex.into();
                        self.settings.save();
                    }
                }
            }
            ui.add(TextEdit::singleline(&mut self.theme_pick).desired_width(90.0).hint_text("#rrggbb"));
            if ui.button("设定").clicked() {
                if let Some(c) = parse_hex(&self.theme_pick) {
                    self.accent = c;
                    self.palette.accent = c;
                    self.settings.accent = hex_of(c);
                    self.settings.save();
                }
            }
            ui.label(
                RichText::new(format!("当前 {}", hex_of(self.accent)))
                    .small()
                    .color(palette.dim),
            );
        });
    }

    fn ai_tab(&mut self, ui: &mut Ui) {
        let palette = self.palette;
        ui.horizontal(|ui| {
            ui.label(RichText::new(t(self.lang, "providers")).strong());
            if ui.button("+ OpenAI").clicked() {
                self.settings.providers.push(Provider::openai());
                self.settings.save();
            }
            if ui.button("+ Anthropic").clicked() {
                self.settings.providers.push(Provider::anthropic());
                self.settings.save();
            }
        });
        ui.separator();
        let mut remove: Option<usize> = None;
        for (i, p) in self.settings.providers.iter_mut().enumerate() {
            egui::Frame::NONE
                .fill(Color32::from_black_alpha(40))
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("#{}", i + 1)).small().color(palette.dim));
                        ui.add(TextEdit::singleline(&mut p.name).desired_width(120.0));
                        egui::ComboBox::from_id_salt(format!("proto{}", i))
                            .selected_text(p.protocol.clone())
                            .show_ui(ui, |ui| {
                                for proto in ["openai", "anthropic"] {
                                    if ui.selectable_label(p.protocol == proto, proto).clicked() {
                                        p.protocol = proto.into();
                                    }
                                }
                            });
                        if ui.small_button("删除").clicked() {
                            remove = Some(i);
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("Base URL");
                        ui.add(TextEdit::singleline(&mut p.base_url).desired_width(300.0));
                    });
                    ui.horizontal(|ui| {
                        ui.label("API Key");
                        ui.add(
                            TextEdit::singleline(&mut p.api_key)
                                .password(true)
                                .desired_width(300.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label(t(self.lang, "model"));
                        let mut list = p.models.join(", ");
                        if ui
                            .add(TextEdit::singleline(&mut list).desired_width(420.0))
                            .changed()
                        {
                            p.models = list
                                .split(',')
                                .map(|s| s.trim().to_string())
                                .filter(|s| !s.is_empty())
                                .collect();
                        }
                    });
                });
            ui.add_space(4.0);
        }
        if let Some(i) = remove {
            self.settings.providers.remove(i);
            if self.settings.active_provider >= self.settings.providers.len() {
                self.settings.active_provider = 0;
            }
        }
        ui.horizontal(|ui| {
            ui.label(t(self.lang, "permission"));
            egui::ComboBox::from_id_salt("global-perm")
                .selected_text(&self.settings.permission)
                .show_ui(ui, |ui| {
                    for k in ["strict", "normal", "full"] {
                        if ui
                            .selectable_label(self.settings.permission == k, k)
                            .clicked()
                        {
                            self.settings.permission = k.into();
                        }
                    }
                });
            if ui.button(t(self.lang, "apply")).clicked() {
                for a in self.agents.agents.iter_mut() {
                    a.permission = self.settings.permission.clone();
                }
                self.settings.save();
            }
        });
        ui.label(
            RichText::new("Agent 请求走系统 curl，不内置 TLS 依赖；Key 仅存本地 ~/.config/rustx/settings.json")
                .small()
                .color(palette.dim),
        );
    }

    fn extensions_tab(&mut self, ui: &mut Ui) {
        let palette = self.palette;
        ui.horizontal(|ui| {
            ui.label(RichText::new(t(self.lang, "extensions")).strong());
            if ui.button(t(self.lang, "install_ext")).clicked() {
                self.pick_ext = true;
                self.open_path_dialog(true);
            }
            if ui.button(t(self.lang, "refresh")).clicked() {
                self.exts = crate::ext::scan();
            }
        });
        ui.label(
            RichText::new("规范：tar.gz（后缀 .x），根目录 rustx.toml 声明 [extension] / [[command]] / [[theme]]")
                .small()
                .color(palette.dim),
        );
        ui.separator();
        if self.exts.is_empty() {
            ui.label(RichText::new("还没有安装扩展").color(palette.dim));
        }
        let mut uninstall: Option<String> = None;
        let mut run: Option<String> = None;
        for e in &self.exts {
            egui::Frame::NONE
                .fill(Color32::from_black_alpha(40))
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    let m = &e.manifest.extension;
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&m.name).strong());
                        ui.label(
                            RichText::new(format!("v{} · {}", m.version, m.author))
                                .small()
                                .color(palette.dim),
                        );
                        if ui.small_button("卸载").clicked() {
                            uninstall = Some(m.id.clone());
                        }
                    });
                    ui.label(RichText::new(&m.description).small().color(palette.text));
                    for c in &e.manifest.command {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("⌘ {}", c.name)).monospace().small());
                            if ui.small_button("运行").clicked() {
                                run = Some(c.exec.clone());
                            }
                        });
                    }
                    for th in &e.manifest.theme {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("🎨 {}", th.name)).small());
                            if ui.small_button("应用主题色").clicked() {
                                if let Some(c) = parse_hex(&th.accent) {
                                    self.accent = c;
                                    self.palette.accent = c;
                                    self.settings.accent = th.accent.clone();
                                    self.settings.save();
                                }
                            }
                        });
                    }
                });
            ui.add_space(4.0);
        }
        if let Some(id) = uninstall {
            let _ = crate::ext::uninstall(&id);
            self.exts = crate::ext::scan();
            self.status = format!("已卸载扩展 {}", id);
        }
        if let Some(cmd) = run {
            self.run_command(&cmd, "扩展命令");
            self.bottom = true;
            self.bottom_tab = BottomTab::Output;
        }
    }


    pub(crate) fn new_project_window(&mut self, ctx: &egui::Context) {
        let mut open = true;
        let mut create = false;
        let mut cancel = false;
        let Some(np) = self.newproj.as_mut() else { return };
        let palette = self.palette;
        egui::Window::new(t(self.lang, "new_project"))
            .open(&mut open)
            .collapsible(false)
            .default_width(560.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(t(self.lang, "project"))
                        .small()
                        .color(palette.dim),
                );
                ui.horizontal(|ui| {
                    ui.label("父目录");
                    ui.add(TextEdit::singleline(&mut np.dir_str).desired_width(360.0));
                });
                ui.horizontal(|ui| {
                    ui.label("名称");
                    ui.add(TextEdit::singleline(&mut np.name).desired_width(240.0));
                });
                ui.label("模板");
                for (i, (name, desc)) in TEMPLATES.iter().enumerate() {
                    ui.horizontal(|ui| {
                        if ui.selectable_label(np.template == i, *name).clicked() {
                            np.template = i;
                        }
                        ui.label(RichText::new(*desc).small().color(palette.dim));
                    });
                }
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("创建").clicked() {
                        create = true;
                    }
                    if ui.button(t(self.lang, "cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
        if create {
            let dir = PathBuf::from(np.dir_str.trim());
            let name = np.name.trim().to_string();
            let tpl = np.template;
            let target = dir.join(&name);
            self.newproj = None;
            match scaffold(&target, &name, tpl) {
                Ok(main_file) => {
                    self.tree.set_root(target.clone());
                    self.recent.insert(0, target.clone());
                    self.recent.truncate(8);
                    self.status = format!("已创建 {}", target.display());
                    if let Some(f) = main_file {
                        self.open_file(&f);
                    }
                    self.state_dirty = true;
                }
                Err(e) => self.status = format!("创建失败: {}", e),
            }
        } else if cancel || !open {
            self.newproj = None;
        }
    }


    pub(crate) fn ext_trust_window(&mut self, ctx: &egui::Context) {
        let Some(m) = self.ext_pending.clone() else { return };
        let palette = self.palette;
        let mut open = true;
        let mut trust = false;
        let mut cancel = false;
        egui::Window::new("信任此扩展？")
            .open(&mut open)
            .collapsible(false)
            .default_width(600.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("扩展可以以你的身份执行命令、修改主题。只安装你信任的来源。")
                        .color(Color32::from_rgb(0xE6, 0xC0, 0x6E)),
                );
                ui.separator();
                egui::Grid::new("ext-meta").num_columns(2).show(ui, |ui| {
                    for (k, v) in [
                        ("ID", m.extension.id.clone()),
                        ("名称", m.extension.name.clone()),
                        (t(self.lang, "version"), m.extension.version.clone()),
                        (t(self.lang, "author"), m.extension.author.clone()),
                        (t(self.lang, "description"), m.extension.description.clone()),
                        ("Homepage", m.extension.homepage.clone()),
                        ("API", format!("v{}", m.extension.api)),
                    ] {
                        ui.label(RichText::new(k).small().color(palette.dim));
                        ui.label(RichText::new(v).monospace().small());
                        ui.end_row();
                    }
                });
                ui.separator();
                ui.label(format!("命令 {} 个，主题 {} 个：", m.command.len(), m.theme.len()));
                for c in &m.command {
                    ui.label(RichText::new(format!("⌘ {} → {}", c.name, c.exec)).monospace().small());
                }
                for th in &m.theme {
                    ui.label(RichText::new(format!("🎨 {}", th.name)).small());
                }
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button(t(self.lang, "trust_install")).clicked() {
                        trust = true;
                    }
                    if ui.button(t(self.lang, "cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
        if trust {
            if let Some(path) = self.ext_path.clone() {
                match crate::ext::install(&path) {
                    Ok(e) => {
                        self.status = format!("已安装扩展 {}", e.manifest.extension.name);
                        self.exts = crate::ext::scan();
                    }
                    Err(e) => self.status = format!("安装失败: {}", e),
                }
            }
            self.ext_pending = None;
            self.ext_path = None;
        } else if cancel || !open {
            self.ext_pending = None;
            self.ext_path = None;
        }
    }


    pub(crate) fn ensure_bg_texture(&mut self, ctx: &egui::Context) {
        if self.settings.bg_style != "image" || self.settings.bg_image.is_empty() {
            self.bg_texture = None;
            return;
        }
        if self.bg_texture.is_some() {
            return;
        }
        let Ok(bytes) = std::fs::read(&self.settings.bg_image) else {
            return;
        };
        let Ok(img) = image::load_from_memory(&bytes) else {
            return;
        };
        let factor = (1.0 + self.settings.blur / 4.0).max(1.0);
        let w = ((img.width() as f32 / factor).max(1.0)) as u32;
        let h = ((img.height() as f32 / factor).max(1.0)) as u32;
        let small = img.resize_to_fill(w, h, image::imageops::FilterType::Triangle);
        let rgba = small.to_rgba8();
        let ci = egui::ColorImage::from_rgba_unmultiplied(
            [w as usize, h as usize],
            rgba.as_raw(),
        );
        self.bg_texture = Some(ctx.load_texture("rx-bg", ci, egui::TextureOptions::LINEAR));
    }

    pub(crate) fn paint_global_background(&self, ui: &Ui) {
        let rect = ui.max_rect();
        match self.settings.bg_style.as_str() {
            "gradient" => {
                let a = ui.visuals().extreme_bg_color;
                let b = self.accent;
                let mut mesh = egui::Mesh::default();
                let mix = |x: u8, y: u8, f: f32| -> u8 {
                    (x as f32 * (1.0 - f) + y as f32 * f) as u8
                };
                let top = Color32::from_rgb(
                    mix(a.r(), b.r(), 0.30),
                    mix(a.g(), b.g(), 0.30),
                    mix(a.b(), b.b(), 0.30),
                );
                mesh.colored_vertex(rect.left_top(), top);
                mesh.colored_vertex(rect.right_top(), top);
                mesh.colored_vertex(rect.right_bottom(), a);
                mesh.colored_vertex(rect.left_bottom(), a);
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(0, 2, 3);
                ui.painter().add(egui::Shape::mesh(mesh));
            }
            "grid" => {
                let step = 28.0;
                let color = self.accent.gamma_multiply(0.12);
                let mut y = rect.top();
                while y < rect.bottom() {
                    ui.painter().line_segment(
                        [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
                        egui::Stroke::new(1.0, color),
                    );
                    y += step;
                }
                let mut x = rect.left();
                while x < rect.right() {
                    ui.painter().line_segment(
                        [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
                        egui::Stroke::new(1.0, color),
                    );
                    x += step;
                }
            }
            "image" => {
                if let Some(tex) = self.bg_texture.as_ref() {
                    ui.painter().image(
                        tex.id(),
                        rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        Color32::from_white_alpha(if self.settings.blur > 0.0 { 120 } else { 200 }),
                    );
                }
            }
            _ => {}
        }
    }
}

fn scaffold(target: &PathBuf, name: &str, tpl: usize) -> Result<Option<PathBuf>, String> {
    std::fs::create_dir_all(target).map_err(|e| e.to_string())?;
    let write = |rel: &str, content: &str| -> Result<(), String> {
        let p = target.join(rel);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(p, content).map_err(|e| e.to_string())
    };
    let trim = name.replace(' ', "-");
    match tpl {
        0 => {
            write(
                "Cargo.toml",
                &format!(
                    "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n",
                    trim
                ),
            )?;
            write(
                "src/main.rs",
                "fn main() {\n    println!(\"hello from RustX\");\n}\n",
            )?;
            Ok(Some(target.join("src/main.rs")))
        }
        1 => {
            write(
                "Cargo.toml",
                &format!(
                    "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n",
                    trim
                ),
            )?;
            write("src/lib.rs", "pub fn add(a: i32, b: i32) -> i32 { a + b }\n")?;
            Ok(Some(target.join("src/lib.rs")))
        }
        2 => {
            write(
                "settings.gradle",
                "rootProject.name = \"app\"\ninclude ':app'\n",
            )?;
            write("build.gradle", "// top-level build file\n")?;
            write(
                "app/build.gradle",
                "android {\n    namespace 'com.example.app'\n    compileSdk 35\n    defaultConfig {\n        applicationId 'com.example.app'\n        minSdk 24\n        targetSdk 35\n        versionCode 1\n        versionName '1.0'\n        ndk { abiFilters 'arm64-v8a' }\n    }\n}\n",
            )?;
            write(
                "app/src/main/AndroidManifest.xml",
                "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\">\n  <application android:label=\"App\"/>\n</manifest>\n",
            )?;
            Ok(Some(target.join("app/build.gradle")))
        }
        3 => {
            write(
                "index.html",
                "<!DOCTYPE html>\n<html><head><meta charset=\"utf-8\"><title>Page</title><link rel=\"stylesheet\" href=\"style.css\"></head>\n<body><h1>Hello RustX</h1><p>右侧预览会渲染这个页面。</p><script src=\"main.js\"></script></body></html>\n",
            )?;
            write("style.css", "body{font:16px system-ui;margin:40px}\n")?;
            write("main.js", "console.log('hello');\n")?;
            Ok(Some(target.join("index.html")))
        }
        _ => Ok(None),
    }
}
