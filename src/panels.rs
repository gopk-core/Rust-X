
use crate::app::{App, BottomTab};
use crate::platform::{Group, TARGETS};
use crate::preview;
use eframe::egui;
use egui::{Align, Color32, RichText, ScrollArea, Ui};

impl App {

    pub(crate) fn right_panel(&mut self, ui: &mut Ui) {
        if !matches!(self.right_mode, crate::app::RightMode::Preview) {
            self.agent_panel_ui(ui);
            return;
        }
        let palette = self.palette;
        let fs = self.font_size;
        let mut close = false;
        let mut open_external: Option<std::path::PathBuf> = None;
        let (kind_name, path) = match self.docs.get(self.active) {
            Some(d) => (
                preview::kind_label(preview::kind_of(d)).to_string(),
                d.path.clone(),
            ),
            None => ("—".to_string(), None),
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new("预览").strong().size(fs + 0.5));
            ui.label(RichText::new(kind_name).small().color(palette.accent));
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if ui.small_button("关闭").on_hover_text("关闭预览侧栏 Ctrl+Shift+V").clicked() {
                    close = true;
                }
                if ui.small_button("外部打开").on_hover_text("用系统默认程序打开").clicked() {
                    open_external = path.clone();
                }
            });
        });
        ui.separator();

        let active = self.active;
        {
            let App { preview, docs, .. } = self;
            if let Some(doc) = docs.get(active) {
                preview::ui(preview, ui, doc, &palette, fs);
            } else {
                ui.label(RichText::new("没有打开的文档").color(palette.dim));
            }
        }

        if close {
            self.right_open = false;
            self.state_dirty = true;
        }
        if let Some(p) = open_external {
            let _ = std::process::Command::new("xdg-open").arg(&p).spawn();
            self.status = format!("已请求外部打开 {}", p.display());
        }
    }


    pub(crate) fn bottom_tabs(&mut self, ui: &mut Ui) {
        let palette = self.palette;
        let fs = self.font_size;
        ui.horizontal(|ui| {
            let tabs = [
                (BottomTab::Output, "输出".to_string()),
                (BottomTab::Env, "构建环境".to_string()),
                (BottomTab::Agent, crate::i18n::t(self.lang, "agent").to_string()),
                (
                    BottomTab::Android,
                    if self.android.sdk.is_some() {
                        "Android  ●".to_string()
                    } else {
                        "Android".to_string()
                    },
                ),
            ];
            for (tab, name) in tabs {
                let active = self.bottom_tab == tab;
                let text = RichText::new(name)
                    .size(fs - 0.5)
                    .color(if active { palette.accent } else { palette.text });
                if ui.selectable_label(active, text).clicked() {
                    self.bottom_tab = tab;
                    if tab == BottomTab::Android && !self.android.loaded {
                        self.android.refresh(self.tree.root.as_deref());
                    }
                    if tab == BottomTab::Agent {
                        self.right_open = true;
                        self.right_mode = crate::app::RightMode::Agent(self.agents.active);
                    }
                }
            }
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if ui.small_button("关闭").clicked() {
                    self.bottom = false;
                    self.state_dirty = true;
                }
                if self.bottom_tab == BottomTab::Output && ui.small_button("清空").clicked() {
                    self.runner.clear();
                }
                if self.runner.running {
                    ui.spinner();
                }
            });
        });
        ui.separator();
        match self.bottom_tab {
            BottomTab::Output => self.output_tab(ui),
            BottomTab::Env => self.build_env_tab(ui),
            BottomTab::Android => self.android_tab(ui),
            BottomTab::Agent => self.agent_bottom(ui),
        }
    }


    fn build_env_tab(&mut self, ui: &mut Ui) {
        let palette = self.palette;
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("目标平台").small().color(palette.dim));
                    for group in [Group::Linux, Group::Windows, Group::Android] {
                        let (name, color) = match group {
                            Group::Linux => ("Linux", Color32::from_rgb(0x8F, 0xC9, 0xA8)),
                            Group::Windows => ("Windows", Color32::from_rgb(0x74, 0xB6, 0xFF)),
                            Group::Android => ("Android", Color32::from_rgb(0x9C, 0xDC, 0x6E)),
                        };
                        ui.label(RichText::new(format!("● {}", name)).small().color(color));
                    }
                });
                ui.add_space(4.0);

                ScrollArea::horizontal()
                    .id_salt("targets")
                    .max_height(58.0)
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for (i, t) in TARGETS.iter().enumerate() {
                                let selected = i == self.target_idx;
                                let text = RichText::new(t.label).size(self.font_size - 2.0);
                                if ui.selectable_label(selected, text).clicked() {
                                    self.target_idx = i;
                                }
                            }
                        });
                    });
                ui.add_space(4.0);
                ui.separator();

                let t = &TARGETS[self.target_idx.min(TARGETS.len() - 1)];
                let (label, os, abi, triple, api, deps, build, run, notes) = (
                    t.label, t.os, t.abi, t.triple, t.api, t.deps, t.build, t.run, t.notes,
                );

                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).strong().size(self.font_size + 1.0));
                    ui.label(RichText::new(os).small().color(palette.dim));
                });
                egui::Grid::new("env-grid")
                    .num_columns(4)
                    .spacing([14.0, 4.0])
                    .show(ui, |ui| {
                        let rows = [
                            ("目标三元组", triple, "ABI", abi),
                            ("系统 API / SDK", api, "本机", &self.host.os_name),
                        ];
                        for (k1, v1, k2, v2) in rows {
                            ui.label(RichText::new(k1).small().color(palette.dim));
                            ui.label(RichText::new(v1).monospace().size(self.font_size - 2.5));
                            ui.label(RichText::new(k2).small().color(palette.dim));
                            ui.label(RichText::new(v2).size(self.font_size - 2.5));
                            ui.end_row();
                        }
                    });
                ui.add_space(6.0);

                let mut pending: Option<(String, String)> = None;
                for (title, cmd, hint) in [
                    ("依赖安装", deps, "缺依赖时执行（可能需 sudo）"),
                    ("构建", build, "在项目根目录执行"),
                    ("运行", run, "构建产物运行 / 安装"),
                ] {
                    if let Some(c) = self.cmd_row(ui, title, cmd, hint) {
                        pending = Some((c, title.to_string()));
                    }
                }
                ui.add_space(4.0);
                ui.label(RichText::new(format!("提示: {}", notes)).small().color(palette.dim));

                if let Some((cmd, title)) = pending {
                    self.run_command(&cmd, &title);
                    self.bottom_tab = BottomTab::Output;
                }

                ui.add_space(8.0);
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("本机检测").small().color(palette.dim));
                    let badge = |ui: &mut Ui, ok: bool, name: &str| {
                        let color = if ok {
                            Color32::from_rgb(0x6C, 0xC0, 0x7A)
                        } else {
                            palette.dim
                        };
                        ui.label(
                            RichText::new(format!("{}{}", if ok { "✔ " } else { "○ " }, name))
                                .small()
                                .color(color),
                        );
                    };
                    badge(ui, self.host.has_mingw, "mingw-w64");
                    badge(ui, self.host.has_wine, "wine");
                    badge(ui, self.host.has_docker, "docker");
                    badge(ui, self.host.has_gradle, "gradle");
                    badge(ui, self.host.has_adb, "adb");
                    badge(ui, self.host.has_cargo_ndk, "cargo-ndk");
                    if let Some(j) = &self.host.has_java {
                        ui.label(RichText::new(format!("✔ JDK {}", j)).small().color(
                            Color32::from_rgb(0x6C, 0xC0, 0x7A),
                        ));
                    }
                    ui.label(
                        RichText::new(format!(" 内核 {}", self.host.kernel))
                            .small()
                            .color(palette.dim),
                    );
                });
            });
    }

    fn cmd_row(&mut self, ui: &mut Ui, title: &str, cmd: &str, hint: &str) -> Option<String> {
        let palette = self.palette;
        let mut run = None;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(title)
                    .small()
                    .color(palette.dim)
                    .size(self.font_size - 2.0),
            );
            egui::Frame::NONE
                .fill(Color32::from_black_alpha(60))
                .inner_margin(egui::Margin::symmetric(6, 3))
                .show(ui, |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(cmd)
                                .monospace()
                                .size(self.font_size - 3.0)
                                .color(palette.string),
                        )
                        .truncate(),
                    );
                });
            if ui.small_button("执行").on_hover_text(hint).clicked() {
                run = Some(cmd.to_string());
            }
            if ui.small_button("复制").clicked() {
                ui.ctx().copy_text(cmd.to_string());
            }
        });
        run
    }


    fn android_tab(&mut self, ui: &mut Ui) {
        let palette = self.palette;
        let fs = self.font_size;
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Android SDK").small().color(palette.dim));
                    let color = if self.android.sdk.is_some() {
                        Color32::from_rgb(0x6C, 0xC0, 0x7A)
                    } else {
                        Color32::from_rgb(0xD8, 0x7A, 0x7A)
                    };
                    ui.label(
                        RichText::new(self.android.sdk_summary())
                            .monospace()
                            .size(fs - 2.5)
                            .color(color),
                    );
                    if ui.small_button("刷新").clicked() {
                        let root = self.tree.root.clone();
                        self.android.refresh(root.as_deref());
                        self.status = "已重新检测 Android 工具链".into();
                    }
                });
                if self.android.sdk.is_some() {
                    ui.horizontal_wrapped(|ui| {
                        let plats = if self.android.platforms.is_empty() {
                            "无".to_string()
                        } else {
                            self.android.platforms.join(", ")
                        };
                        let bt = if self.android.build_tools.is_empty() {
                            "无".to_string()
                        } else {
                            self.android.build_tools.join(", ")
                        };
                        let ndk = if self.android.ndk.is_empty() {
                            "无".to_string()
                        } else {
                            self.android.ndk.join(", ")
                        };
                        ui.label(RichText::new(format!("platforms: {}", plats)).small().color(palette.dim));
                        ui.label(RichText::new(format!("build-tools: {}", bt)).small().color(palette.dim));
                        ui.label(RichText::new(format!("ndk: {}", ndk)).small().color(palette.dim));
                        ui.label(
                            RichText::new(format!(
                                "platform-tools {} · cmdline-tools {} · emulator {}",
                                if self.android.platform_tools { "✔" } else { "—" },
                                if self.android.cmdline_tools { "✔" } else { "—" },
                                if self.android.emulator { "✔" } else { "—" },
                            ))
                            .small()
                            .color(palette.dim),
                        );
                    });
                } else {
                    ui.label(
                        RichText::new(
                            "未找到 SDK。安装方式：sudo apt install android-sdk 或下载 commandline-tools 后设置 ANDROID_HOME=/path/to/sdk",
                        )
                        .small()
                        .color(palette.dim),
                    );
                }
                ui.add_space(4.0);
                ui.separator();

                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("SDK / API 配置").small().color(palette.dim));
                    ui.label(RichText::new("compileSdk").small());
                    ui.add(egui::DragValue::new(&mut self.android.cfg.compile_sdk).range(21..=40));
                    ui.label(RichText::new("minSdk").small());
                    ui.add(egui::DragValue::new(&mut self.android.cfg.min_sdk).range(16..=40));
                    ui.label(RichText::new("targetSdk").small());
                    ui.add(egui::DragValue::new(&mut self.android.cfg.target_sdk).range(16..=40));
                    ui.label(RichText::new("NDK API").small());
                    ui.add(egui::DragValue::new(&mut self.android.cfg.ndk_api).range(16..=40));
                    ui.checkbox(&mut self.android.cfg.release, "Release");
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("ABI").small().color(palette.dim));
                    let mut abis = self.android.cfg.abis.clone();
                    for (name, on, triple) in abis.iter_mut() {
                        let mut checked = *on;
                        if ui
                            .checkbox(&mut checked, format!("{}", name))
                            .on_hover_text(*triple)
                            .changed()
                        {
                            *on = checked;
                        }
                    }
                    self.android.cfg.abis = abis;
                });
                ui.add_space(4.0);

                let mut pending: Option<(String, String)> = None;
                let gradle_build = self.android.gradle_build_cmd();
                let ndk = self.android.ndk_cmd();
                let install = self.android.install_cmd();
                let devices = "adb devices -l".to_string();
                let logcat = "adb logcat -d -t 200".to_string();
                let clean = self.android.gradle_cmd("clean");
                let sdk_list = "sdkmanager --list_installed 2>/dev/null | head -40".to_string();

                for (title, cmd, hint) in [
                    ("Gradle 构建", gradle_build.as_str(), "需要项目内有 gradlew"),
                    ("cargo-ndk 构建", ndk.as_str(), "纯 Rust NDK 库，输出到 ./jniLibs"),
                    ("安装 APK", install.as_str(), "adb install -r"),
                    ("清理", clean.as_str(), "./gradlew clean"),
                    ("设备列表", devices.as_str(), "adb devices -l"),
                    ("Logcat", logcat.as_str(), "最近 200 行日志"),
                    ("SDK 组件", sdk_list.as_str(), "sdkmanager --list_installed"),
                ] {
                    if let Some(c) = self.cmd_row(ui, title, cmd, hint) {
                        pending = Some((c, title.to_string()));
                    }
                }
                if let Some((cmd, title)) = pending {
                    self.run_command(&cmd, &title);
                }

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("build.gradle 片段").small().color(palette.dim));
                    if ui.small_button("复制").clicked() {
                        ui.ctx().copy_text(self.android.gradle_snippet());
                    }
                });
                egui::Frame::NONE
                    .fill(Color32::from_black_alpha(60))
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(
                            egui::Label::new(
                                RichText::new(self.android.gradle_snippet())
                                    .monospace()
                                    .size(fs - 3.0)
                                    .color(palette.string),
                            )
                            .wrap(),
                        );
                    });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("设备").small().color(palette.dim));
                    if !self.android.devices.is_empty() {
                        for d in &self.android.devices {
                            ui.label(RichText::new(d).monospace().size(fs - 3.0).color(palette.text));
                        }
                    } else if let Some(e) = &self.android.device_error {
                        ui.label(RichText::new(e).small().color(palette.dim));
                    }
                });
                ui.add_space(10.0);
            });
    }
}


