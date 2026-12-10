// RustX (RX) 主界面：项目树 + 多标签编辑器 + 渲染预览 + 构建环境控制台。

use crate::doc::Document;
use crate::proc::Runner;
use crate::syntax::Tok;
use crate::tree::{self, Tree};
use eframe::egui;
use egui::{
    text::CCursor, text::CCursorRange, Align, Color32, FontId, Galley, Key, Layout, Modifiers,
    RichText, ScrollArea, TextEdit, TextStyle, Ui,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const APP_NAME: &str = "RustX";
const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Dark,
    Light,
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub keyword: Color32,
    pub ty: Color32,
    pub string: Color32,
    pub number: Color32,
    pub comment: Color32,
    pub func: Color32,
    pub mac: Color32,
    pub attr: Color32,
    pub var: Color32,
    pub text: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub editor_bg: Color32,
    pub gutter_bg: Color32,
    pub panel_bg: Color32,
}

impl Palette {
    pub fn of(theme: Theme) -> Self {
        match theme {
            Theme::Dark => Palette {
                keyword: Color32::from_rgb(0xC6, 0x86, 0xFF),
                ty: Color32::from_rgb(0x5F, 0xD0, 0xE0),
                string: Color32::from_rgb(0x9C, 0xDC, 0x6E),
                number: Color32::from_rgb(0xF0, 0xA5, 0x5C),
                comment: Color32::from_rgb(0x6E, 0x7A, 0x8A),
                func: Color32::from_rgb(0x74, 0xB6, 0xFF),
                mac: Color32::from_rgb(0xE5, 0x9A, 0xB8),
                attr: Color32::from_rgb(0xD8, 0xC0, 0x70),
                var: Color32::from_rgb(0x8F, 0xC9, 0xA8),
                text: Color32::from_rgb(0xD7, 0xDD, 0xE6),
                dim: Color32::from_rgb(0x5A, 0x63, 0x70),
                accent: Color32::from_rgb(0x4D, 0xA8, 0xFF),
                editor_bg: Color32::from_rgb(0x14, 0x17, 0x1C),
                gutter_bg: Color32::from_rgb(0x11, 0x14, 0x18),
                panel_bg: Color32::from_rgb(0x1A, 0x1E, 0x25),
            },
            Theme::Light => Palette {
                keyword: Color32::from_rgb(0x8B, 0x2B, 0x9E),
                ty: Color32::from_rgb(0x0B, 0x6E, 0x7A),
                string: Color32::from_rgb(0x2E, 0x7D, 0x32),
                number: Color32::from_rgb(0xB2, 0x5B, 0x09),
                comment: Color32::from_rgb(0x8A, 0x92, 0x9B),
                func: Color32::from_rgb(0x15, 0x65, 0xC0),
                mac: Color32::from_rgb(0xA6, 0x2B, 0x6B),
                attr: Color32::from_rgb(0x7A, 0x62, 0x00),
                var: Color32::from_rgb(0x1B, 0x6B, 0x52),
                text: Color32::from_rgb(0x22, 0x27, 0x2E),
                dim: Color32::from_rgb(0x9A, 0xA2, 0xAC),
                accent: Color32::from_rgb(0x1D, 0x74, 0xD8),
                editor_bg: Color32::from_rgb(0xFD, 0xFD, 0xFC),
                gutter_bg: Color32::from_rgb(0xF3, 0xF4, 0xF6),
                panel_bg: Color32::from_rgb(0xF5, 0xF6, 0xF8),
            },
        }
    }

    pub fn tok(&self, t: Tok) -> Color32 {
        match t {
            Tok::Keyword => self.keyword,
            Tok::Type => self.ty,
            Tok::Str => self.string,
            Tok::Num => self.number,
            Tok::Comment => self.comment,
            Tok::Func => self.func,
            Tok::Macro => self.mac,
            Tok::Attr => self.attr,
            Tok::Var => self.var,
        }
    }
}

pub(crate) enum Dialog {
    None,
    OpenPath {
        dir: PathBuf,
        input: String,
        pick_file: bool,
        list: Vec<tree::Entry>,
    },
    SaveAs {
        input: String,
    },
    NewFile {
        dir: PathBuf,
        name: String,
    },
    NewFolder {
        dir: PathBuf,
        name: String,
    },
    Rename {
        target: PathBuf,
        name: String,
    },
    ConfirmDelete {
        target: PathBuf,
    },
    About,
    Shortcuts,
}

pub(crate) enum Action {
    Open(PathBuf),
    SetRoot(PathBuf),
    NewFile(PathBuf),
    NewFolder(PathBuf),
    Rename(PathBuf),
    Delete(PathBuf),
}

pub struct App {
    pub(crate) docs: Vec<Document>,
    pub(crate) active: usize,
    pub(crate) next_id: u64,
    pub(crate) tree: Tree,
    pub(crate) runner: Runner,
    pub(crate) theme: Theme,
    pub(crate) font_size: f32,
    pub(crate) wrap: bool,
    pub(crate) sidebar: bool,
    pub(crate) bottom: bool,
    pub(crate) dialog: Dialog,
    pub(crate) pending: Vec<Action>,
    pub(crate) status: String,
    pub(crate) recent: Vec<PathBuf>,
    pub(crate) find_open: bool,
    pub(crate) find_query: String,
    pub(crate) find_case: bool,
    pub(crate) find_jump: Option<usize>,
    pub(crate) find_info: String,
    pub(crate) find_focus: bool,
    pub(crate) cmd_input: String,
    pub(crate) applied_font: f32,
    pub(crate) state_path: PathBuf,
    pub(crate) state_dirty: bool,
    pub(crate) last_save: f64,
    pub(crate) palette: Palette,
    pub(crate) cursor_line: usize,
    pub(crate) cursor_col: usize,
    pub(crate) preview: crate::preview::PreviewState,
    pub(crate) right_open: bool,
    pub(crate) bottom_tab: BottomTab,
    pub(crate) target_idx: usize,
    pub(crate) host: crate::platform::HostInfo,
    pub(crate) android: crate::platform::AndroidEnv,
    pub(crate) settings: crate::settings::Settings,
    pub(crate) lang: crate::i18n::Lang,
    pub(crate) accent: Color32,
    pub(crate) agents: crate::agent::Runtime,
    pub(crate) right_mode: RightMode,
    pub(crate) exts: Vec<crate::ext::Installed>,
    pub(crate) ext_pending: Option<crate::ext::Manifest>,
    pub(crate) ext_path: Option<PathBuf>,
    pub(crate) settings_open: bool,
    pub(crate) newproj: Option<NewProject>,
    pub(crate) theme_pick: String,
    pub(crate) settings_tab: usize,
    pub(crate) pick_ext: bool,
    pub(crate) bg_texture: Option<egui::TextureHandle>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum RightMode {
    Preview,
    Agent(usize),
}

pub(crate) struct NewProject {
    pub dir: PathBuf,
    pub dir_str: String,
    pub name: String,
    pub template: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum BottomTab {
    Output,
    Env,
    Android,
    Agent,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, start: Option<PathBuf>) -> Self {
        let state_path = state_file();
        let mut app = App {
            docs: Vec::new(),
            active: 0,
            next_id: 1,
            tree: Tree::new(),
            runner: Runner::new(),
            theme: Theme::Dark,
            font_size: 15.0,
            wrap: false,
            sidebar: true,
            bottom: true,
            dialog: Dialog::None,
            pending: Vec::new(),
            status: format!("{} v{} 就绪", APP_NAME, VERSION),
            recent: Vec::new(),
            find_open: false,
            find_query: String::new(),
            find_case: false,
            find_jump: None,
            find_info: String::new(),
            find_focus: false,
            cmd_input: String::new(),
            applied_font: 0.0,
            state_path,
            state_dirty: false,
            last_save: 0.0,
            palette: Palette::of(Theme::Dark),
            cursor_line: 1,
            cursor_col: 1,
            preview: crate::preview::PreviewState::new(),
            right_open: true,
            bottom_tab: BottomTab::Output,
            target_idx: 0,
            host: crate::platform::detect_host(),
            android: crate::platform::AndroidEnv::new(),
            settings: crate::settings::Settings::load(),
            lang: crate::i18n::Lang::Zh,
            accent: Color32::from_rgb(0x4D, 0xA8, 0xFF),
            agents: crate::agent::Runtime::new(),
            right_mode: RightMode::Preview,
            exts: Vec::new(),
            ext_pending: None,
            ext_path: None,
            settings_open: false,
            newproj: None,
            theme_pick: String::new(),
            settings_tab: 0,
            pick_ext: false,
            bg_texture: None,
        };
        let st = app.settings.clone();
        app.lang = st.lang();
        app.accent = st.accent_color();
        app.exts = crate::ext::scan();
        let model = st
            .providers
            .get(st.active_provider)
            .and_then(|p| p.models.first().cloned())
            .unwrap_or_else(|| "gpt-4.1".into());
        app.agents.spawn_agent(1, st.active_provider, &model);
        app.load_state();
        if let Some(path) = start {
            if path.is_dir() {
                app.tree.set_root(path.clone());
                if !app.recent.contains(&path) {
                    app.recent.insert(0, path.clone());
                    app.recent.truncate(8);
                }
                app.status = format!("项目: {}", path.display());
            } else if path.is_file() {
                if let Some(parent) = path.parent() {
                    app.tree.set_root(parent.to_path_buf());
                }
                app.open_file(&path);
            }
        }
        app.apply_theme(&cc.egui_ctx);
        if app.docs.is_empty() {
            app.push_empty_doc();
        }
        app.android.refresh(app.tree.root.as_deref());
        app
    }

    pub(crate) fn apply_theme(&mut self, ctx: &egui::Context) {
        self.palette = Palette::of(self.theme);
        self.palette.accent = self.accent;
        match self.theme {
            Theme::Dark => {
                let mut v = egui::Visuals::dark();
                v.panel_fill = Color32::from_rgb(0x1A, 0x1E, 0x25);
                v.window_fill = Color32::from_rgb(0x1E, 0x22, 0x2A);
                v.extreme_bg_color = self.palette.editor_bg;
                v.selection.bg_fill = Color32::from_rgb(0x2A, 0x4B, 0x74);
                v.widgets.noninteractive.bg_stroke.color = Color32::from_rgb(0x2A, 0x2F, 0x38);
                ctx.set_theme(egui::ThemePreference::Dark);
                ctx.set_visuals_of(egui::Theme::Dark, v);
            }
            Theme::Light => {
                let mut v = egui::Visuals::light();
                v.panel_fill = Color32::from_rgb(0xF5, 0xF6, 0xF8);
                v.extreme_bg_color = self.palette.editor_bg;
                ctx.set_theme(egui::ThemePreference::Light);
                ctx.set_visuals_of(egui::Theme::Light, v);
            }
        }
        self.apply_font(ctx);
    }

    pub(crate) fn apply_font(&mut self, ctx: &egui::Context) {
        let size = self.font_size;
        self.applied_font = size;
        ctx.all_styles_mut(|s| {
            s.text_styles
                .insert(TextStyle::Monospace, FontId::monospace(size));
            s.text_styles
                .insert(TextStyle::Body, FontId::proportional(size - 0.5));
            s.text_styles
                .insert(TextStyle::Button, FontId::proportional(size - 0.5));
            s.text_styles
                .insert(TextStyle::Small, FontId::proportional(size - 3.0));
            s.text_styles
                .insert(TextStyle::Heading, FontId::proportional(size + 4.0));
            s.spacing.item_spacing = egui::vec2(6.0, 4.0);
        });
    }


    pub(crate) fn load_state(&mut self) {
        let txt = match std::fs::read_to_string(&self.state_path) {
            Ok(t) => t,
            Err(_) => return,
        };
        let mut open_files: Vec<PathBuf> = Vec::new();
        for line in txt.lines() {
            let (k, v) = match line.split_once('=') {
                Some(kv) => kv,
                None => continue,
            };
            match k {
                "theme" => {
                    self.theme = if v == "light" { Theme::Light } else { Theme::Dark };
                }
                "font" => self.font_size = v.parse::<f32>().unwrap_or(15.0).clamp(9.0, 34.0),
                "wrap" => self.wrap = v == "1",
                "sidebar" => self.sidebar = v != "0",
                "preview" => self.right_open = v != "0",
                "lang" => self.lang = crate::i18n::Lang::from_code(v),
                "accent" => {
                    if let Some(c) = crate::settings::parse_hex(v) {
                        self.accent = c;
                    }
                }
                "bottom" => self.bottom = v != "0",
                "root" => {
                    let p = PathBuf::from(v);
                    if p.is_dir() {
                        self.tree.set_root(p);
                    }
                }
                "open" => {
                    let p = PathBuf::from(v);
                    if p.is_file() {
                        open_files.push(p);
                    }
                }
                "recent" => {
                    let p = PathBuf::from(v);
                    if p.is_dir() && !self.recent.contains(&p) {
                        self.recent.push(p);
                    }
                }
                _ => {}
            }
        }
        for p in open_files {
            let id = self.next_id;
            if let Ok(doc) = Document::from_path(id, &p) {
                self.next_id += 1;
                self.docs.push(doc);
            }
        }
        self.recent.truncate(8);
    }

    pub(crate) fn save_state(&mut self) {
        let mut out = String::new();
        out.push_str(&format!(
            "theme={}\nfont={}\nwrap={}\nsidebar={}\npreview={}\nbottom={}\nlang={}\naccent={}\n",
            match self.theme {
                Theme::Dark => "dark",
                Theme::Light => "light",
            },
            self.font_size,
            if self.wrap { 1 } else { 0 },
            if self.sidebar { 1 } else { 0 },
            if self.right_open { 1 } else { 0 },
            if self.bottom { 1 } else { 0 },
            self.lang.code(),
            crate::settings::hex_of(self.accent),
        ));
        if let Some(root) = &self.tree.root {
            out.push_str(&format!("root={}\n", root.display()));
        }
        for d in &self.docs {
            if let Some(p) = &d.path {
                out.push_str(&format!("open={}\n", p.display()));
            }
        }
        for r in &self.recent {
            out.push_str(&format!("recent={}\n", r.display()));
        }
        if let Some(dir) = self.state_path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(&self.state_path, out);
        self.state_dirty = false;
    }


    pub(crate) fn push_empty_doc(&mut self) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        self.docs.push(Document::empty(id));
        self.docs.len() - 1
    }

    pub(crate) fn active_doc(&mut self) -> Option<&mut Document> {
        self.docs.get_mut(self.active)
    }

    pub(crate) fn open_file(&mut self, path: &Path) {
        if let Some(pos) = self.docs.iter().position(|d| d.path.as_deref() == Some(path)) {
            self.active = pos;
            self.status = format!("已切换到 {}", path.display());
            return;
        }
        let reuse = self
            .docs
            .iter()
            .position(|d| d.path.is_none() && !d.dirty && d.text.is_empty());
        let id = self.next_id;
        match Document::from_path(id, path) {
            Ok(doc) => {
                self.next_id += 1;
                match reuse {
                    Some(i) => {
                        self.docs[i] = doc;
                        self.active = i;
                    }
                    None => {
                        self.docs.push(doc);
                        self.active = self.docs.len() - 1;
                    }
                }
                self.status = format!("打开 {}", path.display());
                self.state_dirty = true;
                if let Some(root) = &self.tree.root {
                    if path.starts_with(root) {
                        let mut cur = path.parent();
                        while let Some(p) = cur {
                            self.tree.expanded.insert(p.to_path_buf());
                            if p == root.as_path() {
                                break;
                            }
                            cur = p.parent();
                        }
                    }
                }
            }
            Err(e) => self.status = format!("无法打开 {}: {}", path.display(), e),
        }
    }

    pub(crate) fn save_active(&mut self) {
        let path_missing = self
            .docs
            .get(self.active)
            .map(|d| d.path.is_none())
            .unwrap_or(true);
        if path_missing {
            let dir = self
                .tree
                .root
                .clone()
                .or_else(|| std::env::current_dir().ok())
                .unwrap_or_else(|| PathBuf::from("."));
            let name = self
                .docs
                .get(self.active)
                .map(|d| d.title.clone())
                .unwrap_or_else(|| "untitled.txt".into());
            self.dialog = Dialog::SaveAs {
                input: dir.join(name).display().to_string(),
            };
            return;
        }
        if let Some(doc) = self.docs.get_mut(self.active) {
            match doc.save() {
                Ok(_) => {
                    let p = doc.display_path();
                    self.status = format!("已保存 {}", p);
                    if let Some(parent) = doc.path.clone() {
                        self.tree.refresh_dir(parent.parent().unwrap_or(Path::new(".")));
                    }
                }
                Err(e) => self.status = format!("保存失败: {}", e),
            }
        }
    }

    pub(crate) fn save_as(&mut self, path: PathBuf) {
        if let Some(doc) = self.docs.get_mut(self.active) {
            match doc.save_as(&path) {
                Ok(_) => {
                    self.status = format!("已另存为 {}", path.display());
                    self.tree.refresh();
                    self.state_dirty = true;
                }
                Err(e) => self.status = format!("另存失败: {}", e),
            }
        }
    }

    pub(crate) fn close_tab(&mut self, idx: usize) {
        if idx >= self.docs.len() {
            return;
        }
        self.docs.remove(idx);
        if self.docs.is_empty() {
            self.push_empty_doc();
            self.active = 0;
        } else if self.active >= self.docs.len() {
            self.active = self.docs.len() - 1;
        } else if self.active > idx {
            self.active -= 1;
        }
        self.state_dirty = true;
    }

    pub(crate) fn run_command(&mut self, cmd: &str, title: &str) {
        let cwd = self
            .tree
            .root
            .clone()
            .or_else(|| self.docs.get(self.active).and_then(|d| d.path.clone()).and_then(|p| p.parent().map(|x| x.to_path_buf())))
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("."));
        self.runner.spawn(&cwd, cmd, title);
        self.bottom = true;
        self.status = format!("执行: {}", cmd);
    }

    pub(crate) fn project_kind(&self) -> &'static str {
        let root = match &self.tree.root {
            Some(r) => r,
            None => return "none",
        };
        if root.join("Cargo.toml").exists() {
            "rust"
        } else if root.join("package.json").exists() {
            "node"
        } else if root.join("pyproject.toml").exists() || root.join("requirements.txt").exists() {
            "python"
        } else if root.join("go.mod").exists() {
            "go"
        } else if root.join("Makefile").exists() {
            "make"
        } else {
            "generic"
        }
    }

    pub(crate) fn default_build_cmd(&self) -> String {
        match self.project_kind() {
            "rust" => "cargo build".into(),
            "node" => "npm run build --if-present".into(),
            "python" => "python3 -m compileall -q .".into(),
            "go" => "go build ./...".into(),
            "make" => "make".into(),
            _ => "echo 未识别的项目类型，请手动输入命令".into(),
        }
    }

    pub(crate) fn default_run_cmd(&self) -> String {
        match self.project_kind() {
            "rust" => "cargo run".into(),
            "node" => "npm start".into(),
            "go" => "go run .".into(),
            "make" => "make run".into(),
            _ => {
                if let Some(doc) = self.docs.get(self.active) {
                    if let Some(p) = &doc.path {
                        let name = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                        if name.ends_with(".py") {
                            return format!("python3 {}", shell_quote(&name));
                        }
                        if name.ends_with(".sh") {
                            return format!("bash {}", shell_quote(&name));
                        }
                        if name.ends_with(".js") {
                            return format!("node {}", shell_quote(&name));
                        }
                    }
                }
                "echo 未识别的运行方式，请手动输入命令".into()
            }
        }
    }


    pub(crate) fn shortcuts(&mut self, ctx: &egui::Context) {
        let (save, save_as, new, open, close, find, build, run, toggle_theme, inc, dec, refresh) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::COMMAND, Key::S),
                i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::S),
                i.consume_key(Modifiers::COMMAND, Key::N),
                i.consume_key(Modifiers::COMMAND, Key::O),
                i.consume_key(Modifiers::COMMAND, Key::W),
                i.consume_key(Modifiers::COMMAND, Key::F),
                i.consume_key(Modifiers::COMMAND, Key::B),
                i.consume_key(Modifiers::NONE, Key::F5),
                i.consume_key(Modifiers::COMMAND, Key::T),
                i.consume_key(Modifiers::COMMAND, Key::Plus),
                i.consume_key(Modifiers::COMMAND, Key::Minus),
                i.consume_key(Modifiers::NONE, Key::F6),
            )
        });
        if save_as {
            let dir = self
                .tree
                .root
                .clone()
                .unwrap_or_else(|| PathBuf::from("."));
            let name = self.docs.get(self.active).map(|d| d.title.clone()).unwrap_or_default();
            self.dialog = Dialog::SaveAs {
                input: dir.join(name).display().to_string(),
            };
        } else if save {
            self.save_active();
        }
        if new {
            let dir = self.tree.root.clone().unwrap_or_else(|| PathBuf::from("."));
            self.dialog = Dialog::NewFile {
                dir,
                name: "untitled.rs".into(),
            };
        }
        if open {
            self.open_path_dialog(false);
        }
        if close {
            self.close_tab(self.active);
        }
        if find {
            self.find_open = true;
            self.find_focus = true;
        }
        if build {
            let cmd = self.default_build_cmd();
            self.run_command(&cmd, "构建");
        }
        if run {
            let cmd = self.default_run_cmd();
            self.run_command(&cmd, "运行");
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Comma)) {
            self.settings_open = !self.settings_open;
        }
        if self.settings_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.settings_open = false;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::A)) {
            let n = self.agents.agents.len() + 1;
            let provider = self.settings.active_provider;
            let model = self
                .settings
                .providers
                .get(provider)
                .and_then(|p| p.models.first().cloned())
                .unwrap_or_else(|| "gpt-4.1".into());
            self.agents.spawn_agent(n, provider, &model);
            self.right_open = true;
            self.right_mode = RightMode::Agent(self.agents.agents.len() - 1);
            self.agents.active = self.agents.agents.len() - 1;
            self.status = format!("已创建 Agent NO.{}", n);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::V)) {
            self.right_open = !self.right_open;
            self.status = if self.right_open {
                "预览侧栏已开启".into()
            } else {
                "预览侧栏已关闭".into()
            };
            self.state_dirty = true;
        }
        if toggle_theme {
            self.theme = match self.theme {
                Theme::Dark => Theme::Light,
                Theme::Light => Theme::Dark,
            };
            self.apply_theme(ctx);
            self.state_dirty = true;
        }
        if inc {
            self.font_size = (self.font_size + 1.0).min(34.0);
            self.apply_font(ctx);
            self.state_dirty = true;
        }
        if dec {
            self.font_size = (self.font_size - 1.0).max(9.0);
            self.apply_font(ctx);
            self.state_dirty = true;
        }
        if refresh {
            self.tree.refresh();
            self.status = "文件树已刷新".into();
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Tab)) && !self.docs.is_empty() {
            self.active = (self.active + 1) % self.docs.len();
        }
    }

    pub(crate) fn open_path_dialog(&mut self, pick_file: bool) {
        let dir = self
            .tree
            .root
            .clone()
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("/"));
        let list = tree::read_dir(&dir);
        self.dialog = Dialog::OpenPath {
            input: dir.display().to_string(),
            dir,
            pick_file,
            list,
        };
    }


    pub(crate) fn top_bar(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            let (badge, badge_resp) =
                ui.allocate_exact_size(egui::vec2(26.0, 20.0), egui::Sense::click());
            if badge_resp.clicked() {
                self.settings_open = !self.settings_open;
            }
            badge_resp.on_hover_text("RustX 设置");
            ui.painter().rect_filled(badge, 5.0, self.palette.accent);
            ui.painter().text(
                badge.center(),
                egui::Align2::CENTER_CENTER,
                "RX",
                FontId::monospace(11.0),
                Color32::from_rgb(0x0C, 0x11, 0x1A),
            );
            ui.label(
                RichText::new("RustX")
                    .strong()
                    .color(self.palette.accent)
                    .size(self.font_size + 1.0),
            );
            ui.separator();
            ui.menu_button("文件", |ui| {
                if ui.button("新建文件      Ctrl+N").clicked() {
                    let dir = self.tree.root.clone().unwrap_or_else(|| PathBuf::from("."));
                    self.dialog = Dialog::NewFile {
                        dir,
                        name: "untitled.rs".into(),
                    };
                    ui.close();
                }
                if ui.button("打开文件…     Ctrl+O").clicked() {
                    self.open_path_dialog(true);
                    ui.close();
                }
                if ui.button("打开文件夹…").clicked() {
                    self.open_path_dialog(false);
                    ui.close();
                }
                ui.separator();
                if ui.button("保存          Ctrl+S").clicked() {
                    self.save_active();
                    ui.close();
                }
                if ui.button("另存为…   Ctrl+Shift+S").clicked() {
                    let dir = self.tree.root.clone().unwrap_or_else(|| PathBuf::from("."));
                    let name = self.docs.get(self.active).map(|d| d.title.clone()).unwrap_or_default();
                    self.dialog = Dialog::SaveAs {
                        input: dir.join(name).display().to_string(),
                    };
                    ui.close();
                }
                ui.separator();
                if ui.button("关闭标签      Ctrl+W").clicked() {
                    self.close_tab(self.active);
                    ui.close();
                }
                if ui.button("退出").clicked() {
                    self.save_state();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button("视图", |ui| {
                if ui.checkbox(&mut self.sidebar, "项目侧栏").changed() {
                    self.state_dirty = true;
                }
                if ui.checkbox(&mut self.bottom, "输出面板").changed() {
                    self.state_dirty = true;
                }
                if ui.checkbox(&mut self.wrap, "自动换行").changed() {
                    self.state_dirty = true;
                }
                ui.separator();
                if ui.button("字号 +").clicked() {
                    self.font_size = (self.font_size + 1.0).min(34.0);
                    self.apply_font(ctx);
                }
                if ui.button("字号 -").clicked() {
                    self.font_size = (self.font_size - 1.0).max(9.0);
                    self.apply_font(ctx);
                }
                if ui.button("切换主题  Ctrl+T").clicked() {
                    self.theme = match self.theme {
                        Theme::Dark => Theme::Light,
                        Theme::Light => Theme::Dark,
                    };
                    self.apply_theme(ctx);
                    ui.close();
                }
                if ui.button("刷新文件树  F6").clicked() {
                    self.tree.refresh();
                    ui.close();
                }
            });
            ui.menu_button("运行", |ui| {
                if ui.button("构建  Ctrl+B").clicked() {
                    let c = self.default_build_cmd();
                    self.run_command(&c, "构建");
                    ui.close();
                }
                if ui.button("运行  F5").clicked() {
                    let c = self.default_run_cmd();
                    self.run_command(&c, "运行");
                    ui.close();
                }
                if ui.button("cargo check").clicked() {
                    self.run_command("cargo check", "检查");
                    ui.close();
                }
                if ui.button("cargo test").clicked() {
                    self.run_command("cargo test", "测试");
                    ui.close();
                }
                if ui.button("cargo fmt").clicked() {
                    self.run_command("cargo fmt", "格式化");
                    ui.close();
                }
                ui.separator();
                if ui.button("清空输出").clicked() {
                    self.runner.clear();
                    ui.close();
                }
            });
            ui.menu_button("帮助", |ui| {
                if ui.button("快捷键").clicked() {
                    self.dialog = Dialog::Shortcuts;
                    ui.close();
                }
                if ui.button("关于").clicked() {
                    self.dialog = Dialog::About;
                    ui.close();
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("查找").clicked() {
                    self.find_open = true;
                    self.find_focus = true;
                }
                if ui.button("保存").clicked() {
                    self.save_active();
                }
                if ui.button("运行").clicked() {
                    let c = self.default_run_cmd();
                    self.run_command(&c, "运行");
                }
                if ui.button("构建").clicked() {
                    let c = self.default_build_cmd();
                    self.run_command(&c, "构建");
                }
                if ui.button("打开项目").clicked() {
                    self.open_path_dialog(false);
                }
                if ui.button("新建项目").clicked() {
                    let parent = self
                        .tree
                        .root
                        .clone()
                        .unwrap_or_else(|| std::path::PathBuf::from("."));
                    self.newproj = Some(NewProject {
                        dir_str: parent.display().to_string(),
                        dir: parent,
                        name: "my-app".into(),
                        template: 0,
                    });
                }
            });
        });
    }


    pub(crate) fn side_panel(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("项目").strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.small_button("刷新").on_hover_text("刷新文件树 (F6)").clicked() {
                    self.tree.refresh();
                }
                if ui.small_button("打开").on_hover_text("打开文件夹").clicked() {
                    self.open_path_dialog(false);
                }
            });
        });
        ui.separator();
        if let Some(root) = self.tree.root.clone() {
            let root_name = root
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| root.display().to_string());
            ui.horizontal(|ui| {
                ui.label(RichText::new(root_name).strong());
            });
            ScrollArea::both()
                .auto_shrink([false, false])
                .max_height(ui.available_height() - 90.0)
                .show(ui, |ui| {
                    self.tree_node(ui, root.clone(), 0);
                });
        } else {
            ui.add_space(6.0);
            ui.label(
                RichText::new("还没有打开项目。\n点“打开文件夹”或下面的最近项目。")
                    .color(self.palette.dim),
            );
        }
        if !self.recent.is_empty() {
            ui.separator();
            ui.label(RichText::new("最近项目").small().color(self.palette.dim));
            let recent = self.recent.clone();
            for r in recent.iter().take(5) {
                let name = r
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| r.display().to_string());
                if ui
                    .add(egui::Button::new(RichText::new(format!("· {}", name)).small()).frame(false))
                    .on_hover_text(r.display().to_string())
                    .clicked()
                {
                    self.pending.push(Action::SetRoot(r.clone()));
                }
            }
        }
    }

    pub(crate) fn tree_node(&mut self, ui: &mut Ui, dir: PathBuf, depth: usize) {
        if depth > 12 {
            return;
        }
        let entries = self.tree.entries(&dir);
        let indent = 10.0 * depth as f32;
        for e in entries {
            let expanded = self.tree.expanded.contains(&e.path);
            ui.horizontal(|ui| {
                ui.add_space(indent);
                let (icon, color) = if e.is_dir {
                    (if expanded { "▾ " } else { "▸ " }, self.palette.attr)
                } else {
                    ("   ", self.palette.text)
                };
                let label = RichText::new(format!("{}{}", icon, e.name))
                    .color(if e.is_dir { color } else { self.palette.text })
                    .size(self.font_size - 1.5);
                let resp = ui.add(
                    egui::Label::new(label)
                        .sense(egui::Sense::click())
                        .truncate(),
                );
                if resp.clicked() {
                    if e.is_dir {
                        if expanded {
                            self.tree.expanded.remove(&e.path);
                        } else {
                            self.tree.expanded.insert(e.path.clone());
                        }
                    } else {
                        self.pending.push(Action::Open(e.path.clone()));
                    }
                }
                if resp.double_clicked() && e.is_dir {
                    self.tree.expanded.insert(e.path.clone());
                }
                resp.context_menu(|ui| {
                    if e.is_dir {
                        if ui.button("新建文件").clicked() {
                            self.pending.push(Action::NewFile(e.path.clone()));
                            ui.close();
                        }
                        if ui.button("新建文件夹").clicked() {
                            self.pending.push(Action::NewFolder(e.path.clone()));
                            ui.close();
                        }
                        if ui.button("在输出面板列出").clicked() {
                            self.pending.push(Action::Open(e.path.clone()));
                            ui.close();
                        }
                        ui.separator();
                    }
                    if ui.button("重命名").clicked() {
                        self.pending.push(Action::Rename(e.path.clone()));
                        ui.close();
                    }
                    if ui.button("删除").clicked() {
                        self.pending.push(Action::Delete(e.path.clone()));
                        ui.close();
                    }
                });
            });
            if e.is_dir && expanded {
                self.tree_node(ui, e.path.clone(), depth + 1);
            }
        }
    }


    pub(crate) fn output_tab(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if self.runner.running {
                ui.spinner();
                ui.label(
                    RichText::new(format!("{} 运行中…", self.runner.title))
                        .color(self.palette.accent)
                        .small(),
                );
            } else if !self.runner.title.is_empty() {
                let ok = matches!(self.runner.exit, Some(Some(0)));
                ui.label(
                    RichText::new(format!(
                        "{} {}",
                        self.runner.title,
                        if ok { "[ok]" } else { "[fail]" }
                    ))
                    .small()
                    .color(if ok {
                        Color32::from_rgb(0x6C, 0xC0, 0x7A)
                    } else {
                        Color32::from_rgb(0xD8, 0x6A, 0x6A)
                    }),
                );
            }
            if let Some(cwd) = &self.runner.cwd {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(cwd.display().to_string())
                            .small()
                            .color(self.palette.dim),
                    );
                });
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(RichText::new("$").color(self.palette.accent).monospace());
            let resp = ui.add(
                TextEdit::singleline(&mut self.cmd_input)
                    .hint_text("在此输入命令，回车执行（工作目录 = 项目根）")
                    .desired_width(f32::INFINITY)
                    .font(TextStyle::Monospace),
            );
            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            if enter && !self.cmd_input.trim().is_empty() {
                let cmd = self.cmd_input.clone();
                self.cmd_input.clear();
                self.run_command(&cmd, "命令");
            }
        });
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                let palette = self.palette;
                let size = self.font_size - 2.0;
                if self.runner.lines.is_empty() {
                    ui.label(
                        RichText::new("暂无输出。按 Ctrl+B 构建、F5 运行，或在上方输入命令。")
                            .small()
                            .color(palette.dim),
                    );
                }
                for line in &self.runner.lines {
                    let color = log_color(&line.text, line.stderr, &palette);
                    ui.add(
                        egui::Label::new(RichText::new(&line.text).monospace().size(size).color(color))
                            .wrap(),
                    );
                }
            });
    }


    pub(crate) fn editor_area(&mut self, ui: &mut Ui, _ctx: &egui::Context) {
        let mut to_close: Option<usize> = None;
        let mut to_activate: Option<usize> = None;
        ScrollArea::horizontal()
            .id_salt("tabs")
            .max_height(self.font_size + 16.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (i, d) in self.docs.iter().enumerate() {
                        let active = i == self.active;
                        let title = if d.dirty {
                            format!("● {}", d.title)
                        } else {
                            d.title.clone()
                        };
                        let text = RichText::new(title).size(self.font_size - 1.5);
                        let text = if active {
                            text.color(self.palette.accent).strong()
                        } else {
                            text.color(self.palette.text)
                        };
                        let btn = egui::Button::new(text)
                            .fill(if active {
                                self.palette.panel_bg
                            } else {
                                Color32::TRANSPARENT
                            })
                            .stroke(egui::Stroke::NONE);
                        let resp = ui.add(btn).on_hover_text(d.display_path());
                        if resp.clicked() {
                            to_activate = Some(i);
                        }
                        if resp.middle_clicked() {
                            to_close = Some(i);
                        }
                        resp.context_menu(|ui| {
                            if ui.button("关闭").clicked() {
                                to_close = Some(i);
                                ui.close();
                            }
                        });
                    }
                    for (i, ag) in self.agents.agents.iter().enumerate() {
                    let active = self.right_open && self.right_mode == RightMode::Agent(i);
                    let text = RichText::new(&ag.name).size(self.font_size - 1.5);
                    let text = if active {
                        text.color(self.palette.accent).strong()
                    } else {
                        text.color(self.palette.text)
                    };
                    let btn = egui::Button::new(text)
                        .fill(if active {
                            self.palette.panel_bg
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(egui::Stroke::NONE);
                    if ui.add(btn).clicked() {
                        self.right_open = true;
                        self.right_mode = RightMode::Agent(i);
                        self.agents.active = i;
                        self.state_dirty = true;
                    }
                    }
                });
            });
        if let Some(i) = to_activate {
            self.active = i;
        }
        if let Some(i) = to_close {
            self.close_tab(i);
        }
        ui.separator();

        if self.find_open {
            ui.horizontal(|ui| {
                ui.label("查找");
                let find_id = egui::Id::unique("find_input");
                let resp = ui.add(
                    TextEdit::singleline(&mut self.find_query)
                        .id(find_id)
                        .desired_width(240.0)
                        .hint_text("输入关键词…"),
                );
                if self.find_focus {
                    resp.request_focus();
                    self.find_focus = false;
                }
                if resp.changed() {
                    self.find_jump = None;
                }
                ui.checkbox(&mut self.find_case, "Aa");
                if ui.button("下一个").clicked() || (resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))) {
                    self.do_find_next();
                    resp.request_focus();
                }
                if ui.button("关闭").clicked() {
                    self.find_open = false;
                }
                if !self.find_info.is_empty() {
                    ui.label(RichText::new(&self.find_info).small().color(self.palette.dim));
                }
            });
            ui.separator();
        }

        if self.docs.is_empty() {
            ui.centered_and_justified(|ui| ui.label("没有打开的文档"));
            return;
        }

        let style = EditorStyle {
            font_size: self.font_size,
            palette: self.palette,
            wrap: self.wrap,
            find: if self.find_query.is_empty() {
                None
            } else {
                Some((self.find_query.clone(), self.find_case))
            },
        };
        let id = egui::Id::unique(("editor", self.docs[self.active].id));
        let jump = self.find_jump.take();
        let doc = &mut self.docs[self.active];
        let outcome = draw_editor(ui, doc, &style, id, jump);
        if outcome.changed {
            doc.dirty = true;
            self.state_dirty = true;
        }
        self.cursor_line = outcome.line;
        self.cursor_col = outcome.col;
        if let Some(n) = outcome.open_path {
            self.pending.push(Action::Open(n));
        }
        if let Some(n) = outcome.save_request {
            let _ = n;
            self.save_active();
        }
    }

    pub(crate) fn do_find_next(&mut self) {
        let query = self.find_query.clone();
        if query.is_empty() {
            self.find_info.clear();
            return;
        }
        let case = self.find_case;
        let doc = match self.docs.get(self.active) {
            Some(d) => d,
            None => return,
        };
        let from = doc.line_start(self.cursor_line).min(doc.text.len());
        let start = from + doc.line_text(self.cursor_line).len();
        let hit = doc
            .find_from(&query, start, case)
            .or_else(|| doc.find_from(&query, 0, case));
        match hit {
            Some(byte) => {
                let char_idx = doc.text[..byte].chars().count();
                self.find_jump = Some(char_idx);
                let (line, col) = doc.line_col(byte);
                self.cursor_line = line;
                self.cursor_col = col;
                let total = doc.count_matches(&query, case);
                self.find_info = format!("第 {} 行第 {} 列 · 共 {} 处", line, col, total);
                self.status = format!("查找 “{}” → 第 {} 行", query, line);
            }
            None => {
                self.find_info = "无匹配".into();
                self.status = format!("未找到 “{}”", query);
            }
        }
    }


    pub(crate) fn status_bar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let (path, lang_name, dirty, lines, size) = match self.docs.get(self.active) {
                Some(d) => (
                    d.display_path(),
                    d.lang.name,
                    d.dirty,
                    d.line_count,
                    d.text.len(),
                ),
                None => (String::new(), "-", false, 0, 0),
            };
            ui.label(RichText::new(if dirty { "● 未保存" } else { "已保存" }).small().color(
                if dirty {
                    Color32::from_rgb(0xE0, 0xB0, 0x5C)
                } else {
                    self.palette.dim
                },
            ));
            ui.separator();
            ui.label(
                RichText::new(format!("行 {} 列 {}", self.cursor_line, self.cursor_col))
                    .small()
                    .color(self.palette.dim),
            );
            ui.separator();
            ui.label(RichText::new(lang_name).small().color(self.palette.accent));
            ui.separator();
            ui.label(
                RichText::new(format!("{} 行 · {}", lines, tree::human_size(size as u64)))
                    .small()
                    .color(self.palette.dim),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{}  {}", APP_NAME, VERSION))
                        .small()
                        .color(self.palette.dim),
                );
                ui.separator();
                ui.label(RichText::new(&self.status).small().color(self.palette.dim))
                    .on_hover_text(&path);
                if self.runner.running {
                    ui.spinner();
                }
            });
        });
    }


    pub(crate) fn dialogs(&mut self, ctx: &egui::Context) {
        let mut next: Option<Dialog> = None;
        match &mut self.dialog {
            Dialog::None => {}
            Dialog::OpenPath {
                dir,
                input,
                pick_file,
                list,
            } => {
                let mut open = true;
                let mut close = false;
                let mut enter_dir: Option<PathBuf> = None;
                let mut choose: Option<PathBuf> = None;
                let title = if *pick_file { "打开文件" } else { "打开文件夹" };
                egui::Window::new(title)
                    .open(&mut open)
                    .collapsible(false)
                    .resizable(true)
                    .default_size([640.0, 460.0])
                    .show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            if ui.button("上一级").clicked() {
                                if let Some(p) = dir.parent() {
                                    enter_dir = Some(p.to_path_buf());
                                }
                            }
                            if ui.button("主目录").clicked() {
                                if let Some(h) = home_dir() {
                                    enter_dir = Some(h);
                                }
                            }
                            ui.add(
                                TextEdit::singleline(input)
                                    .desired_width(f32::INFINITY)
                                    .font(TextStyle::Monospace),
                            );
                        });
                        ui.horizontal(|ui| {
                            if ui.button("前往").clicked() {
                                let p = PathBuf::from(input.trim());
                                if p.is_dir() {
                                    enter_dir = Some(p);
                                } else if p.is_file() && *pick_file {
                                    choose = Some(p);
                                }
                            }
                            if ui.button(if *pick_file { "打开此文件" } else { "打开此文件夹" }).clicked() {
                                let p = PathBuf::from(input.trim());
                                if *pick_file && p.is_file() {
                                    choose = Some(p);
                                } else if p.is_dir() {
                                    choose = Some(p);
                                }
                            }
                            ui.label(
                                RichText::new(if *pick_file {
                                    "双击文件打开，双击目录进入"
                                } else {
                                    "双击目录进入，选好后点“打开此文件夹”"
                                })
                                .small()
                                .color(self.palette.dim),
                            );
                        });
                        ui.separator();
                        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                            for e in list.iter() {
                                let icon = if e.is_dir { "▸" } else { "  " };
                                let text = RichText::new(format!("{}{}", icon, e.name))
                                    .monospace()
                                    .size(self.font_size - 2.0);
                                let resp = ui.add(
                                    egui::Label::new(text).sense(egui::Sense::click()).truncate(),
                                );
                                if resp.double_clicked() {
                                    if e.is_dir {
                                        enter_dir = Some(e.path.clone());
                                    } else if *pick_file {
                                        choose = Some(e.path.clone());
                                    }
                                } else if resp.clicked() {
                                    *input = e.path.display().to_string();
                                }
                            }
                        });
                    });
                if let Some(p) = enter_dir {
                    let list2 = tree::read_dir(&p);
                    next = Some(Dialog::OpenPath {
                        input: p.display().to_string(),
                        dir: p,
                        pick_file: *pick_file,
                        list: list2,
                    });
                } else if let Some(p) = choose {
                    if *pick_file {
                        self.pending.push(Action::Open(p));
                        close = true;
                    } else {
                        self.pending.push(Action::SetRoot(p));
                        close = true;
                    }
                }
                if close || !open {
                    next = Some(Dialog::None);
                }
            }
            Dialog::SaveAs { input } => {
                let mut open = true;
                let mut do_save = false;
                egui::Window::new("另存为")
                    .open(&mut open)
                    .collapsible(false)
                    .default_width(560.0)
                    .show(ctx, |ui| {
                        ui.label("完整路径：");
                        let resp = ui.add(
                            TextEdit::singleline(input)
                                .desired_width(f32::INFINITY)
                                .font(TextStyle::Monospace),
                        );
                        if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            do_save = true;
                        }
                        if ui.button("保存").clicked() {
                            do_save = true;
                        }
                    });
                if do_save {
                    let p = PathBuf::from(input.trim());
                    if p.as_os_str().is_empty() {
                        self.status = "路径为空".into();
                    } else {
                        self.save_as(p);
                    }
                    next = Some(Dialog::None);
                } else if !open {
                    next = Some(Dialog::None);
                }
            }
            Dialog::NewFile { dir, name } => {
                let mut open = true;
                let mut create = false;
                egui::Window::new("新建文件")
                    .open(&mut open)
                    .collapsible(false)
                    .default_width(520.0)
                    .show(ctx, |ui| {
                        ui.label(format!("位置: {}", dir.display()));
                        ui.horizontal(|ui| {
                            ui.label("文件名");
                            let resp = ui.add(
                                TextEdit::singleline(name)
                                    .desired_width(300.0)
                                    .font(TextStyle::Monospace),
                            );
                            if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                                create = true;
                            }
                        });
                        if ui.button("创建").clicked() {
                            create = true;
                        }
                    });
                if create {
                    let p = dir.join(name.trim());
                    if let Some(parent) = p.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    match std::fs::write(&p, "") {
                        Ok(_) => {
                            self.tree.refresh_dir(dir);
                            self.pending.push(Action::Open(p));
                        }
                        Err(e) => self.status = format!("创建失败: {}", e),
                    }
                    next = Some(Dialog::None);
                } else if !open {
                    next = Some(Dialog::None);
                }
            }
            Dialog::NewFolder { dir, name } => {
                let mut open = true;
                let mut create = false;
                egui::Window::new("新建文件夹")
                    .open(&mut open)
                    .collapsible(false)
                    .show(ctx, |ui| {
                        ui.label(format!("位置: {}", dir.display()));
                        ui.add(TextEdit::singleline(name).desired_width(300.0));
                        if ui.button("创建").clicked() {
                            create = true;
                        }
                    });
                if create {
                    let p = dir.join(name.trim());
                    match std::fs::create_dir_all(&p) {
                        Ok(_) => {
                            self.tree.refresh_dir(dir);
                            self.status = format!("已创建 {}", p.display());
                        }
                        Err(e) => self.status = format!("创建失败: {}", e),
                    }
                    next = Some(Dialog::None);
                } else if !open {
                    next = Some(Dialog::None);
                }
            }
            Dialog::Rename { target, name } => {
                let mut open = true;
                let mut do_rename = false;
                egui::Window::new("重命名")
                    .open(&mut open)
                    .collapsible(false)
                    .show(ctx, |ui| {
                        ui.label(target.display().to_string());
                        let resp = ui.add(TextEdit::singleline(name).desired_width(320.0));
                        if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            do_rename = true;
                        }
                        if ui.button("确定").clicked() {
                            do_rename = true;
                        }
                    });
                if do_rename {
                    let dest = target
                        .parent()
                        .map(|p| p.join(name.trim()))
                        .unwrap_or_else(|| PathBuf::from(name.trim()));
                    match std::fs::rename(&target, &dest) {
                        Ok(_) => {
                            self.status = format!("已重命名为 {}", dest.display());
                            if let Some(parent) = target.parent() {
                                self.tree.refresh_dir(parent);
                            }
                            for d in self.docs.iter_mut() {
                                if d.path.as_deref() == Some(target.as_path()) {
                                    d.path = Some(dest.clone());
                                    d.title = dest
                                        .file_name()
                                        .map(|s| s.to_string_lossy().to_string())
                                        .unwrap_or_default();
                                }
                            }
                        }
                        Err(e) => self.status = format!("重命名失败: {}", e),
                    }
                    next = Some(Dialog::None);
                } else if !open {
                    next = Some(Dialog::None);
                }
            }
            Dialog::ConfirmDelete { target } => {
                let mut open = true;
                let mut confirm = false;
                egui::Window::new("确认删除")
                    .open(&mut open)
                    .collapsible(false)
                    .show(ctx, |ui| {
                        ui.label(format!("删除 {} ?", target.display()));
                        ui.label(
                            RichText::new("目录会被递归删除。")
                                .small()
                                .color(self.palette.dim),
                        );
                        ui.horizontal(|ui| {
                            if ui.button("删除").clicked() {
                                confirm = true;
                            }
                            if ui.button("取消").clicked() {
                                confirm = false;
                            }
                        });
                    });
                if confirm {
                    let res = if target.is_dir() {
                        std::fs::remove_dir_all(&target)
                    } else {
                        std::fs::remove_file(&target)
                    };
                    match res {
                        Ok(_) => {
                            self.status = format!("已删除 {}", target.display());
                            if let Some(parent) = target.parent() {
                                self.tree.refresh_dir(parent);
                            }
                            let idx = self
                                .docs
                                .iter()
                                .position(|d| d.path.as_deref() == Some(target.as_path()));
                            if let Some(i) = idx {
                                self.close_tab(i);
                            }
                        }
                        Err(e) => self.status = format!("删除失败: {}", e),
                    }
                    next = Some(Dialog::None);
                } else if !open {
                    next = Some(Dialog::None);
                }
            }
            Dialog::About => {
                let mut open = true;
                egui::Window::new("关于 RustX")
                    .open(&mut open)
                    .collapsible(false)
                    .show(ctx, |ui| {
                        ui.heading(format!("RustX (RX) {}", VERSION));
                        ui.label("轻量级 Rust IDE · 纯 Rust + egui 实现");
                        ui.add_space(4.0);
                        ui.label("· 项目树 / 多标签编辑 / 语法高亮");
                        ui.label("· 内置构建运行控制台（cargo / npm / make）");
                        ui.label("· 单文件二进制，无运行时依赖");
                    });
                if !open {
                    next = Some(Dialog::None);
                }
            }
            Dialog::Shortcuts => {
                let mut open = true;
                egui::Window::new("快捷键")
                    .open(&mut open)
                    .collapsible(false)
                    .show(ctx, |ui| {
                        let rows = [
                            ("Ctrl+N", "新建文件"),
                            ("Ctrl+O", "打开文件"),
                            ("Ctrl+S", "保存"),
                            ("Ctrl+Shift+S", "另存为"),
                            ("Ctrl+W", "关闭标签"),
                            ("Ctrl+Tab", "切换标签"),
                            ("Ctrl+F", "查找"),
                            ("Ctrl+B", "构建"),
                            ("F5", "运行"),
                            ("F6", "刷新文件树"),
                            ("Ctrl+T", "切换主题"),
                            ("Ctrl++ / Ctrl+-", "字号增减"),
                            ("Ctrl+Z / Ctrl+Y", "撤销 / 重做"),
                        ];
                        egui::Grid::new("shortcuts").num_columns(2).show(ui, |ui| {
                            for (k, v) in rows {
                                ui.label(RichText::new(k).monospace().color(self.palette.accent));
                                ui.label(v);
                                ui.end_row();
                            }
                        });
                    });
                if !open {
                    next = Some(Dialog::None);
                }
            }
        }
        if let Some(d) = next {
            self.dialog = d;
        }
    }

    pub(crate) fn apply_pending(&mut self) {
        let actions = std::mem::take(&mut self.pending);
        for a in actions {
            match a {
                Action::Open(p) => {
                    if self.pick_ext {
                        self.pick_ext = false;
                        match crate::ext::peek(&p) {
                            Ok(m) => {
                                self.ext_pending = Some(m);
                                self.ext_path = Some(p);
                            }
                            Err(e) => self.status = format!("扩展解析失败: {}", e),
                        }
                        continue;
                    }
                    if p.is_dir() {
                        self.run_command(&format!("ls -la {}", shell_quote(&p.display().to_string())), "列目录");
                    } else {
                        self.open_file(&p);
                    }
                }
                Action::SetRoot(p) => {
                    self.tree.set_root(p.clone());
                    if !self.recent.contains(&p) {
                        self.recent.insert(0, p.clone());
                        self.recent.truncate(8);
                    }
                    self.status = format!("项目: {}", p.display());
                    self.state_dirty = true;
                }
                Action::NewFile(dir) => {
                    self.dialog = Dialog::NewFile {
                        dir,
                        name: "untitled.rs".into(),
                    };
                }
                Action::NewFolder(dir) => {
                    self.dialog = Dialog::NewFolder {
                        dir,
                        name: "new-folder".into(),
                    };
                }
                Action::Rename(p) => {
                    let name = p
                        .file_name()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default();
                    self.dialog = Dialog::Rename { target: p, name };
                }
                Action::Delete(p) => {
                    self.dialog = Dialog::ConfirmDelete { target: p };
                }
            }
        }
    }
}

struct EditorStyle {
    font_size: f32,
    palette: Palette,
    wrap: bool,
    find: Option<(String, bool)>,
}

struct EditorOutcome {
    changed: bool,
    line: usize,
    col: usize,
    open_path: Option<PathBuf>,
    save_request: Option<()>,
}

fn char_width(ui: &Ui, font: &FontId) -> f32 {
    ui.ctx().fonts_mut(|f| f.glyph_width(font, '0'))
}

fn draw_editor(
    ui: &mut Ui,
    doc: &mut Document,
    style: &EditorStyle,
    id: egui::Id,
    jump: Option<usize>,
) -> EditorOutcome {
    let palette = style.palette;
    let font = FontId::monospace(style.font_size);
    let cw = char_width(ui, &font);
    doc.refresh_tokens(false);
    let tokens = doc.tokens.clone();

    let wrap_mode = style.wrap;
    let mut layouter = |ui: &Ui, buf: &dyn egui::TextBuffer, wrap_width: f32| -> Arc<Galley> {
        let text = buf.as_str();
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = if wrap_mode { wrap_width } else { f32::INFINITY };
        let fmt = |color: Color32| egui::TextFormat {
            font_id: font.clone(),
            color,
            ..Default::default()
        };
        let mut cursor = 0usize;
        for (s, e, tok) in tokens.iter() {
            let s = *s;
            let e = (*e).min(text.len());
            if s >= text.len() || e <= s || s < cursor {
                continue;
            }
            if !text.is_char_boundary(s) || !text.is_char_boundary(e) {
                continue;
            }
            if s > cursor {
                if !text.is_char_boundary(cursor) {
                    break;
                }
                job.append(&text[cursor..s], 0.0, fmt(palette.text));
            }
            job.append(&text[s..e], 0.0, fmt(palette.tok(*tok)));
            cursor = e;
        }
        if cursor < text.len() && text.is_char_boundary(cursor) {
            job.append(&text[cursor..], 0.0, fmt(palette.text));
        }
        ui.ctx().fonts_mut(|f| f.layout_job(job))
    };

    let gutter_digits = ((doc.line_count.max(1) as f32).log10().floor() as usize) + 1;
    let gutter_w = (gutter_digits as f32 * cw + 34.0).max(46.0);
    let mut numbers = String::new();
    for i in 1..=doc.line_count.max(1) {
        if i > 1 {
            numbers.push('\n');
        }
        numbers.push_str(&i.to_string());
    }

    let mut outcome = EditorOutcome {
        changed: false,
        line: 1,
        col: 1,
        open_path: None,
        save_request: None,
    };

    let longest = doc
        .text
        .lines()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(0);
    let desired = if style.wrap {
        ui.available_width() - gutter_w - 8.0
    } else {
        ((longest as f32) * cw + 60.0).max(ui.available_width() - gutter_w)
    };

    let scroll = if style.wrap {
        ScrollArea::vertical()
    } else {
        ScrollArea::both()
    };
    scroll
        .id_salt(("ed_scroll", doc.id))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.allocate_ui_with_layout(
                    egui::vec2(gutter_w, ui.available_height()),
                    Layout::top_down(Align::RIGHT),
                    |ui| {
                        ui.add_space(4.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(&numbers)
                                    .monospace()
                                    .size(style.font_size)
                                    .color(palette.dim),
                            )
                            .selectable(false),
                        );
                    },
                );
                let rows = ((ui.available_height() / (style.font_size * 1.45)).max(12.0)) as usize;
                let te = TextEdit::multiline(&mut doc.text)
                    .id(id)
                    .interactive(!doc.readonly)
                    .font(TextStyle::Monospace)
                    .text_color(palette.text)
                    .frame(egui::Frame::NONE)
                    .desired_width(desired)
                    .desired_rows(rows)
                    .margin(egui::Margin::symmetric(6, 4))
                    .lock_focus(true)
                    .layouter(&mut layouter);
                let out = te.show(ui);
                if out.response.changed() {
                    outcome.changed = true;
                }
                if let Some(idx) = jump {
                    let mut st = out.state.clone();
                    st.cursor
                        .set_char_range(Some(CCursorRange::one(CCursor::new(idx))));
                    TextEdit::store_state(ui.ctx(), id, st);
                    out.response.request_focus();
                }
                if let Some(range) = out.cursor_range {
                    let byte = char_to_byte(&doc.text, range.primary.index.0);
                    let (line, col) = doc.line_col(byte);
                    doc.cursor_line = line;
                    doc.cursor_col = col;
                } else if let Some(idx) = jump {
                    let byte = char_to_byte(&doc.text, idx);
                    let (line, col) = doc.line_col(byte);
                    doc.cursor_line = line;
                    doc.cursor_col = col;
                }
                outcome.line = doc.cursor_line;
                outcome.col = doc.cursor_col;
                if out.response.clicked() && ui.input(|i| i.modifiers.ctrl) {
                    if let Some(range) = out.cursor_range {
                        let byte = char_to_byte(&doc.text, range.primary.index.0);
                        let line_no = doc.line_col(byte).0;
                        let line = doc.line_text(line_no);
                        if let Some(p) = resolve_path_in_line(line, doc.path.as_deref()) {
                            outcome.open_path = Some(p);
                        }
                    }
                }
            });
        });

    outcome
}

fn char_to_byte(text: &str, char_idx: usize) -> usize {
    text.char_indices()
        .nth(char_idx)
        .map(|(i, _)| i)
        .unwrap_or(text.len())
}

fn resolve_path_in_line(line: &str, current: Option<&Path>) -> Option<PathBuf> {
    let dir = current.and_then(|p| p.parent()).map(|p| p.to_path_buf())?;
    for token in line.split(|c: char| {
        c.is_whitespace() || c == '"' || c == '\'' || c == '(' || c == ')' || c == ',' || c == ';'
    }) {
        let t = token.trim();
        if t.len() < 2 || t.len() > 200 {
            continue;
        }
        if !(t.contains('/') || t.contains('.')) {
            continue;
        }
        let cand = if t.starts_with('/') {
            PathBuf::from(t)
        } else {
            dir.join(t)
        };
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn shell_quote(s: &str) -> String {
    if s.chars().all(|c| c.is_alphanumeric() || "._-/".contains(c)) {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

fn state_file() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| home_dir().map(|h| h.join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("rustx").join("state")
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.ensure_bg_texture(&ctx);
        self.runner.poll();
        self.agents.poll();
        if self.agents.rx.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
        }
        if (self.applied_font - self.font_size).abs() > f32::EPSILON {
            self.apply_font(&ctx);
        }
        self.shortcuts(&ctx);
        self.apply_pending();

        let title = match self.docs.get(self.active) {
            Some(d) => format!(
                "{}{} — {}",
                if d.dirty { "● " } else { "" },
                d.title,
                APP_NAME
            ),
            None => APP_NAME.to_string(),
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));

        let glass = self.settings.bg_style != "solid";
        if glass {
            self.paint_global_background(ui);
        }
        let panel_fill = if glass {
            match self.theme {
                Theme::Dark => Color32::from_black_alpha(78),
                Theme::Light => Color32::from_white_alpha(120),
            }
        } else {
            self.palette.panel_bg
        };
        let top_frame = egui::Frame::NONE
            .fill(panel_fill)
            .inner_margin(egui::Margin::symmetric(8, 6));
        egui::Panel::top("toolbar")
            .frame(top_frame)
            .show(ui, |ui| self.top_bar(ui, &ctx));

        let status_frame = egui::Frame::NONE
            .fill(panel_fill)
            .inner_margin(egui::Margin::symmetric(8, 3));
        egui::Panel::bottom("status")
            .frame(status_frame)
            .show(ui, |ui| self.status_bar(ui));

        if self.bottom {
            let out_frame = egui::Frame::NONE
                .fill(panel_fill)
                .inner_margin(egui::Margin::symmetric(8, 6));
            egui::Panel::bottom("bottom_tabs")
                .resizable(true)
                .default_size(265.0)
                .min_size(110.0)
                .frame(out_frame)
                .show(ui, |ui| self.bottom_tabs(ui));
        }

        if self.sidebar {
            let side_frame = egui::Frame::NONE
                .fill(panel_fill)
                .inner_margin(egui::Margin::symmetric(8, 6));
            egui::Panel::left("tree")
                .resizable(true)
                .default_size(240.0)
                .min_size(160.0)
                .max_size(520.0)
                .frame(side_frame)
                .show(ui, |ui| self.side_panel(ui));
        }

        if self.right_open {
            let right_frame = egui::Frame::NONE
                .fill(panel_fill)
                .inner_margin(egui::Margin::symmetric(8, 6));
            egui::Panel::right("preview")
                .resizable(true)
                .default_size(430.0)
                .min_size(300.0)
                .max_size(680.0)
                .frame(right_frame)
                .show(ui, |ui| self.right_panel(ui));
        }

        let solid = self.settings.bg_style == "solid";
        let central_fill = if solid {
            self.palette.editor_bg
        } else {
            match self.theme {
                Theme::Dark => Color32::from_black_alpha(132),
                Theme::Light => Color32::from_white_alpha(170),
            }
        };
        let central_frame = egui::Frame::NONE
            .fill(central_fill)
            .inner_margin(egui::Margin::symmetric(6, 4));
        egui::CentralPanel::no_frame()
            .frame(central_frame)
            .show(ui, |ui| self.editor_area(ui, &ctx));

        self.dialogs(&ctx);
        self.settings_window(&ctx);
        self.new_project_window(&ctx);
        self.ext_trust_window(&ctx);

        let now = ctx.input(|i| i.time);
        if self.state_dirty && now - self.last_save > 2.0 {
            self.save_state();
            self.last_save = now;
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_state();
    }
}

fn log_color(text: &str, stderr: bool, p: &Palette) -> Color32 {
    let t = text.to_ascii_lowercase();
    if t.contains("error") || t.contains("[fail]") || t.starts_with("error") || t.contains("panicked") {
        Color32::from_rgb(0xF0, 0x7A, 0x7A)
    } else if t.contains("warning") || t.contains("warn(") || t.contains("deprecated") {
        Color32::from_rgb(0xE6, 0xC0, 0x6E)
    } else if t.contains("[ok]") || t.contains("finished") || t.contains("success") || t.contains("passed") {
        Color32::from_rgb(0x7F, 0xD1, 0x8A)
    } else if t.contains("compiling") || t.contains("building") || t.contains("running") {
        Color32::from_rgb(0x7C, 0xB8, 0xFF)
    } else if t.starts_with('$') || t.starts_with('›') {
        p.accent
    } else if t.contains("-->") || t.contains(".rs:") || t.contains(".toml") {
        Color32::from_rgb(0x6F, 0xD6, 0xC8)
    } else if stderr {
        Color32::from_rgb(0xD8, 0x9A, 0x9A)
    } else {
        p.text
    }
}
