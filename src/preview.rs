// 右侧预览面板：图片 / SVG 光栅化、HTML 与 Markdown 轻量渲染。

use crate::app::Palette;
use crate::doc::{Document, DocKind};
use eframe::egui;
use egui::{Color32, RichText, ScrollArea, Sense, Ui, Vec2};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PreviewKind {
    Image,
    Svg,
    Html,
    Markdown,
    Info,
}

pub fn kind_of(doc: &Document) -> PreviewKind {
    let ext = doc
        .path
        .as_ref()
        .and_then(|p| p.extension())
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();
    match doc.kind {
        DocKind::Image => {
            if ext == "svg" {
                PreviewKind::Svg
            } else {
                PreviewKind::Image
            }
        }
        _ => match ext.as_str() {
            "svg" => PreviewKind::Svg,
            "html" | "htm" | "xhtml" | "xml" => PreviewKind::Html,
            "md" | "markdown" | "mdx" => PreviewKind::Markdown,
            _ => PreviewKind::Info,
        },
    }
}

pub fn kind_label(k: PreviewKind) -> &'static str {
    match k {
        PreviewKind::Image => "图像",
        PreviewKind::Svg => "SVG",
        PreviewKind::Html => "HTML 渲染",
        PreviewKind::Markdown => "Markdown 渲染",
        PreviewKind::Info => "信息",
    }
}


#[derive(Clone, Default)]
pub struct Span {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
    pub link: Option<String>,
    pub size_scale: f32,
    color: Option<Color32>,
}

impl Span {
    fn plain(text: impl Into<String>) -> Self {
        Span {
            text: text.into(),
            size_scale: 1.0,
            ..Default::default()
        }
    }
}

#[derive(Clone)]
pub enum Block {
    Heading(usize, Vec<Span>),
    Paragraph(Vec<Span>),
    Item {
        level: usize,
        ordered: bool,
        index: usize,
        spans: Vec<Span>,
    },
    Quote(Vec<Span>),
    Code(String, String),
    Rule,
    Image(String, String),
    Table(Vec<Vec<Vec<Span>>>),
}


pub struct PreviewState {
    tex: Option<(String, egui::TextureHandle, [usize; 2])>,
    tex_key: String,
    error: Option<String>,
    blocks: Vec<Block>,
    blocks_key: String,
    pub zoom: f32,
    pub fit: bool,
    images: HashMap<String, Option<(egui::TextureHandle, [usize; 2])>>,
}

impl PreviewState {
    pub fn new() -> Self {
        PreviewState {
            tex: None,
            tex_key: String::new(),
            error: None,
            blocks: Vec::new(),
            blocks_key: String::new(),
            zoom: 1.0,
            fit: true,
            images: HashMap::new(),
        }
    }

    pub fn invalidate(&mut self) {
        self.tex = None;
        self.tex_key.clear();
        self.blocks_key.clear();
        self.images.clear();
    }

    fn image_texture(
        &mut self,
        ctx: &egui::Context,
        doc: &Document,
        kind: PreviewKind,
    ) -> Option<(egui::TextureHandle, [usize; 2])> {
        let key = format!(
            "{}:{}:{}",
            doc.display_path(),
            doc.info_bytes(),
            doc.mtime
                .and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0)
        );
        if self.tex_key == key {
            if let Some((_, tex, size)) = &self.tex {
                return Some((tex.clone(), *size));
            }
        }
        let bytes = doc.bytes.as_ref()?;
        let decoded = if kind == PreviewKind::Svg {
            rasterize_svg(&String::from_utf8_lossy(bytes))
        } else {
            decode_raster(&bytes)
        };
        match decoded {
            Ok((ci, size)) => {
                let tex = ctx.load_texture(
                    format!("rx-preview-{}", crate::doc::fnv1a(&key)),
                    ci,
                    egui::TextureOptions::LINEAR,
                );
                self.tex_key = key;
                self.tex = Some((self.tex_key.clone(), tex.clone(), size));
                self.error = None;
                Some((tex, size))
            }
            Err(e) => {
                self.error = Some(e);
                None
            }
        }
    }

    fn block_images(
        &mut self,
        ctx: &egui::Context,
        base: Option<&Path>,
        src: &str,
    ) -> Option<(egui::TextureHandle, [usize; 2])> {
        if !self.images.contains_key(src) {
            let path = resolve_src(base, src);
            let loaded = path.and_then(|p| {
                let bytes = std::fs::read(&p).ok()?;
                let is_svg = p
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("svg"))
                    .unwrap_or(false);
                let decoded = if is_svg {
                    rasterize_svg(&String::from_utf8_lossy(&bytes))
                } else {
                    decode_raster(&bytes)
                };
                let (ci, size) = decoded.ok()?;
                let tex = ctx.load_texture(
                    format!("rx-img-{}", crate::doc::fnv1a(src)),
                    ci,
                    egui::TextureOptions::LINEAR,
                );
                Some((tex, size))
            });
            self.images.insert(src.to_string(), loaded);
        }
        self.images.get(src).cloned().flatten()
    }
}

fn resolve_src(base: Option<&Path>, src: &str) -> Option<PathBuf> {
    if src.starts_with("http://") || src.starts_with("https://") || src.starts_with("data:") {
        return None;
    }
    let clean = src.split(['?', '#']).next().unwrap_or(src);
    let p = PathBuf::from(clean);
    if p.is_absolute() {
        return p.is_file().then_some(p);
    }
    let base = base?;
    let cand = base.join(clean);
    if cand.is_file() {
        return Some(cand);
    }
    let mut cur = Some(base);
    while let Some(dir) = cur {
        let c = dir.join(clean);
        if c.is_file() {
            return Some(c);
        }
        cur = dir.parent();
    }
    None
}

fn decode_raster(bytes: &[u8]) -> Result<(egui::ColorImage, [usize; 2]), String> {
    let img = image::load_from_memory(bytes).map_err(|e| format!("解码失败: {}", e))?;
    let rgba = img.to_rgba8();
    let (w, h) = (rgba.width() as usize, rgba.height() as usize);
    if w == 0 || h == 0 {
        return Err("空图像".into());
    }
    let ci = egui::ColorImage::from_rgba_unmultiplied([w, h], rgba.as_raw());
    Ok((ci, [w, h]))
}

fn rasterize_svg(text: &str) -> Result<(egui::ColorImage, [usize; 2]), String> {
    let opt = resvg::usvg::Options::default();
    let resolvers = resvg::usvg::Resolvers::default();
    let tree = resvg::usvg::Tree::from_str(text, &opt, &resolvers)
        .map_err(|e| format!("SVG 解析失败: {}", e))?;
    let size = tree.size();
    let (mut w, mut h) = (size.width(), size.height());
    if !w.is_finite() || !h.is_finite() || w <= 0.0 || h <= 0.0 {
        w = 200.0;
        h = 200.0;
    }
    let max = 1400.0f32;
    let scale = (max / w.max(h)).min(3.0).max(1.0);
    let pw = (w * scale).round().max(1.0) as u32;
    let ph = (h * scale).round().max(1.0) as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(pw, ph).ok_or_else(|| "SVG 尺寸无效".to_string())?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let ci = egui::ColorImage::from_rgba_premultiplied([pw as usize, ph as usize], pixmap.data());
    Ok((ci, [pw as usize, ph as usize]))
}


pub fn ui(
    state: &mut PreviewState,
    ui: &mut Ui,
    doc: &Document,
    palette: &Palette,
    font_size: f32,
) {
    let kind = kind_of(doc);
    match kind {
        PreviewKind::Image | PreviewKind::Svg => {
            image_ui(state, ui, doc, palette, kind, font_size)
        }
        PreviewKind::Html => {
            let text = doc.text.clone();
            let key = format!("html:{}", crate::doc::fnv1a(&text));
            if state.blocks_key != key {
                state.blocks = html::parse(&text);
                state.blocks_key = key;
                state.images.clear();
            }
            let base = doc.path.as_ref().and_then(|p| p.parent()).map(|p| p.to_path_buf());
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    render_blocks(
                        ui,
                        &state.blocks,
                        palette,
                        font_size,
                        base.as_deref(),
                        &mut state.images,
                    );
                    ui.add_space(24.0);
                });
        }
        PreviewKind::Markdown => {
            let text = doc.text.clone();
            let key = format!("md:{}", crate::doc::fnv1a(&text));
            if state.blocks_key != key {
                state.blocks = markdown::parse(&text);
                state.blocks_key = key;
                state.images.clear();
            }
            let base = doc.path.as_ref().and_then(|p| p.parent()).map(|p| p.to_path_buf());
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    render_blocks(
                        ui,
                        &state.blocks,
                        palette,
                        font_size,
                        base.as_deref(),
                        &mut state.images,
                    );
                    ui.add_space(24.0);
                });
        }
        PreviewKind::Info => info_ui(ui, doc, palette, font_size),
    }
}

fn image_ui(
    state: &mut PreviewState,
    ui: &mut Ui,
    doc: &Document,
    palette: &Palette,
    kind: PreviewKind,
    font_size: f32,
) {
    let ctx = ui.ctx().clone();
    let tex = state.image_texture(&ctx, doc, kind);
    let err = state.error.clone();

    ui.horizontal(|ui| {
        ui.label(RichText::new("显示").small().color(palette.dim));
        if ui.selectable_label(state.fit, RichText::new("适应宽度").small()).clicked() {
            state.fit = true;
        }
        if ui
            .selectable_label(!state.fit && (state.zoom - 1.0).abs() < 0.01, RichText::new("1:1").small())
            .clicked()
        {
            state.fit = false;
            state.zoom = 1.0;
        }
        if !state.fit {
            ui.add(egui::Slider::new(&mut state.zoom, 0.1..=4.0).show_value(false));
        }
        if ui.small_button("刷新").clicked() {
            state.invalidate();
        }
    });
    ui.separator();

    if let Some(e) = err {
        ui.label(RichText::new(format!("⚠ {}", e)).color(Color32::from_rgb(0xD8, 0x7A, 0x7A)));
        return;
    }
    let (tex, size) = match tex {
        Some(t) => t,
        None => {
            ui.label(RichText::new("无可解码数据").color(palette.dim));
            return;
        }
    };
    let (w, h) = (size[0] as f32, size[1] as f32);
    let avail = ui.available_width().max(64.0);
    let scale = if state.fit {
        (avail / w).min(1.0).min((ui.available_height() / h).max(0.05))
    } else {
        state.zoom
    };
    let draw = Vec2::new((w * scale).max(1.0), (h * scale).max(1.0));
    ScrollArea::both()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let (rect, resp) = ui.allocate_exact_size(draw, Sense::hover());
            ui.painter().image(
                tex.id(),
                rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
            resp.on_hover_text(format!(
                "{}   {}×{} px   显示 {:.0}%",
                doc.display_path(),
                size[0],
                size[1],
                scale * 100.0
            ));
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!("{}×{} px · 缩放 {:.0}%", size[0], size[1], scale * 100.0))
                    .small()
                    .color(palette.dim),
            );
            let _ = font_size;
        });
}

fn info_ui(ui: &mut Ui, doc: &Document, palette: &Palette, font_size: f32) {
    ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.label(RichText::new(&doc.title).strong().size(font_size + 2.0));
        ui.add_space(6.0);
        let rows = [
            ("路径", doc.display_path()),
            ("语言", doc.lang.name.to_string()),
            ("类型", if doc.readonly { "只读（原始内容）".to_string() } else { "文本".to_string() }),
            ("字节", crate::tree::human_size(doc.info_bytes() as u64)),
            ("行数", doc.line_count.to_string()),
            ("修改", if doc.dirty { "未保存".to_string() } else { "已保存".to_string() }),
        ];
        egui::Grid::new("rx-info-grid")
            .num_columns(2)
            .spacing([12.0, 4.0])
            .show(ui, |ui| {
                for (k, v) in rows {
                    ui.label(RichText::new(k).small().color(palette.dim));
                    ui.label(RichText::new(v).monospace().size(font_size - 2.0));
                    ui.end_row();
                }
            });
        ui.add_space(10.0);
        ui.label(
            RichText::new("这是纯文本文件：编辑器即最终视图。打开 .png/.jpg/.gif/.webp/.svg/.html/.md 可在本面板看到渲染结果。")
                .small()
                .color(palette.dim),
        );
    });
}


fn render_blocks(
    ui: &mut Ui,
    blocks: &[Block],
    palette: &Palette,
    font_size: f32,
    base: Option<&Path>,
    images: &mut HashMap<String, Option<(egui::TextureHandle, [usize; 2])>>,
) {
    let mut table_id = 0usize;
    for block in blocks {
        match block {
            Block::Heading(level, spans) => {
                let scale = match level {
                    1 => 1.9,
                    2 => 1.55,
                    3 => 1.3,
                    4 => 1.15,
                    _ => 1.05,
                };
                ui.add_space(6.0 * (4.0 / *level as f32).max(0.5));
                inline(ui, spans, palette, font_size * scale, true);
                ui.add_space(4.0);
            }
            Block::Paragraph(spans) => {
                inline(ui, spans, palette, font_size, false);
                ui.add_space(6.0);
            }
            Block::Item {
                level,
                ordered,
                index,
                spans,
            } => {
                ui.horizontal_top(|ui| {
                    ui.add_space(*level as f32 * 14.0);
                    ui.label(
                        RichText::new(if *ordered {
                            format!("{}.", index)
                        } else {
                            "•".to_string()
                        })
                        .color(palette.accent)
                        .size(font_size - 1.0),
                    );
                    inline(ui, spans, palette, font_size, false);
                });
            }
            Block::Quote(spans) => {
                egui::Frame::NONE
                    .fill(palette.panel_bg)
                    .inner_margin(egui::Margin::symmetric(8, 4))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        inline(ui, spans, palette, font_size, false);
                    });
                ui.add_space(6.0);
            }
            Block::Code(lang, code) => {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(if lang.is_empty() { "code" } else { lang.as_str() })
                            .small()
                            .color(palette.dim),
                    );
                });
                egui::Frame::NONE
                    .fill(Color32::from_black_alpha(60))
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(
                            egui::Label::new(
                                RichText::new(code)
                                    .monospace()
                                    .size(font_size - 1.0)
                                    .color(palette.string),
                            )
                            .wrap(),
                        );
                    });
                ui.add_space(8.0);
            }
            Block::Rule => {
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);
            }
            Block::Image(src, alt) => {
                let ctx = ui.ctx().clone();
                if !images.contains_key(src) {
                    let loaded = resolve_src(base, src).and_then(|p| {
                        let bytes = std::fs::read(&p).ok()?;
                        let is_svg = p
                            .extension()
                            .and_then(|e| e.to_str())
                            .map(|e| e.eq_ignore_ascii_case("svg"))
                            .unwrap_or(false);
                        let (ci, size) = if is_svg {
                            rasterize_svg(&String::from_utf8_lossy(&bytes)).ok()?
                        } else {
                            decode_raster(&bytes).ok()?
                        };
                        let tex = ctx.load_texture(
                            format!("rx-md-img-{}", crate::doc::fnv1a(src)),
                            ci,
                            egui::TextureOptions::LINEAR,
                        );
                        Some((tex, size))
                    });
                    images.insert(src.clone(), loaded);
                }
                match images.get(src).cloned().flatten() {
                    Some((tex, size)) => {
                        let (w, h) = (size[0] as f32, size[1] as f32);
                        let avail = ui.available_width().max(80.0);
                        let s = (avail / w).min(1.0);
                        let draw = Vec2::new((w * s).max(1.0), (h * s).max(1.0));
                        let (rect, _) = ui.allocate_exact_size(draw, Sense::hover());
                        ui.painter().image(
                            tex.id(),
                            rect,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                        ui.add_space(6.0);
                    }
                    None => {
                        ui.label(
                            RichText::new(format!("[图片无法加载: {}]", src))
                                .small()
                                .color(palette.dim),
                        );
                    }
                }
                let _ = alt;
            }
            Block::Table(rows) => {
                table_id += 1;
                let cols = rows.iter().map(|r| r.len()).max().unwrap_or(1).max(1);
                let cell_w = ((ui.available_width() - 30.0) / cols as f32).max(72.0);
                egui::Grid::new(format!("rx-table-{}", table_id))
                    .striped(true)
                    .spacing([10.0, 5.0])
                    .show(ui, |ui| {
                        for row in rows {
                            for cell in row {
                                ui.allocate_ui_with_layout(
                                    Vec2::new(cell_w, 0.0),
                                    egui::Layout::top_down(egui::Align::Min),
                                    |ui| {
                                        ui.set_min_width(cell_w);
                                        inline(ui, cell, palette, font_size - 1.0, false);
                                    },
                                );
                            }
                            ui.end_row();
                        }
                    });
                ui.add_space(8.0);
            }
        }
    }
}

fn inline(ui: &mut Ui, spans: &[Span], palette: &Palette, size: f32, heading: bool) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for s in spans {
            if s.text.is_empty() {
                continue;
            }
            let mut rt = RichText::new(&s.text);
            let scaled = size * if s.size_scale > 0.0 { s.size_scale } else { 1.0 };
            rt = rt.size(if s.code { size - 1.0 } else { scaled });
            if s.code {
                rt = rt.monospace().color(palette.string);
            } else if let Some(c) = s.color {
                rt = rt.color(c);
            } else if s.link.is_some() {
                rt = rt.color(palette.accent);
            } else if heading {
                rt = rt.strong().color(palette.text);
            } else {
                rt = rt.color(palette.text);
            }
            if s.bold {
                rt = rt.strong();
            }
            if s.italic {
                rt = rt.italics();
            }
            if s.link.is_some() {
                rt = rt.underline();
            }
            if s.code {
                rt = rt.background_color(palette.panel_bg);
            }
            let resp = ui.add(egui::Label::new(rt).wrap());
            if let Some(url) = &s.link {
                resp.on_hover_text(url);
            }
        }
    });
}


pub mod html {
    use super::{Block, Span};

    #[derive(Default, Clone)]
    struct Flags {
        bold: bool,
        italic: bool,
        code: bool,
        link: Option<String>,
    }

    struct Parser {
        blocks: Vec<Block>,
        spans: Vec<Span>,
        flags: Vec<Flags>,
        list: Vec<bool>,
        block_kind: Kind,
        pre: Option<(String, String)>,
        skip: usize,
        table: Vec<Vec<Vec<Span>>>,
        row: Option<Vec<Vec<Span>>>,
        in_table: bool,
        cell: Option<Vec<Span>>,
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Kind {
        Paragraph,
        Heading(usize),
        Quote,
        Item,
    }

    impl Default for Parser {
        fn default() -> Self {
            Parser {
                blocks: Vec::new(),
                spans: Vec::new(),
                flags: vec![Flags::default()],
                list: Vec::new(),
                block_kind: Kind::Paragraph,
                pre: None,
                skip: 0,
                table: Vec::new(),
                row: None,
                in_table: false,
                cell: None,
            }
        }
    }

    impl Parser {
        fn flags(&self) -> &Flags {
            self.flags.last().unwrap()
        }

        fn push_text(&mut self, text: &str, block_tags: Option<Kind>) {
            if let Some((_, buf)) = &mut self.pre {
                buf.push_str(text);
                return;
            }
            if let Some(cell) = &mut self.cell {
                let f = self.flags.last().unwrap().clone();
                cell.push(Span {
                    text: text.to_string(),
                    bold: f.bold,
                    italic: f.italic,
                    code: f.code,
                    link: f.link.clone(),
                    size_scale: 1.0,
                    ..Default::default()
                });
                return;
            }
            let f = self.flags.last().unwrap().clone();
            self.spans.push(Span {
                text: text.to_string(),
                bold: f.bold,
                italic: f.italic,
                code: f.code,
                link: f.link.clone(),
                size_scale: 1.0,
                color: if block_tags.is_some() {
                    None
                } else {
                    None
                },
            });
        }

        fn flush(&mut self) {
            if let Some((kind, _)) = &self.pre {
                let _ = kind;
            }
            if let Some((lang, code)) = self.pre.take() {
                self.blocks.push(Block::Code(lang, code));
            }
            let spans = std::mem::take(&mut self.spans);
            if spans.iter().all(|s| s.text.trim().is_empty()) {
                return;
            }
            match self.block_kind {
                Kind::Paragraph => self.blocks.push(Block::Paragraph(trim_spans(spans))),
                Kind::Heading(n) => self.blocks.push(Block::Heading(n, trim_spans(spans))),
                Kind::Quote => self.blocks.push(Block::Quote(trim_spans(spans))),
                Kind::Item => {
                    let (level, ordered) = (self.list.len().saturating_sub(1), *self.list.last().unwrap_or(&false));
                    self.blocks.push(Block::Item {
                        level,
                        ordered,
                        index: 1,
                        spans: trim_spans(spans),
                    })
                }
            }
            self.block_kind = if self.list.is_empty() {
                Kind::Paragraph
            } else {
                Kind::Item
            };
        }
    }

    fn trim_spans(mut spans: Vec<Span>) -> Vec<Span> {
        while spans
            .first()
            .map(|s| s.text.trim().is_empty())
            .unwrap_or(false)
        {
            spans.remove(0);
        }
        while spans
            .last()
            .map(|s| s.text.trim().is_empty())
            .unwrap_or(false)
        {
            spans.pop();
        }
        spans
    }

    fn attr(tag: &str, name: &str) -> Option<String> {
        let lower = tag.to_ascii_lowercase();
        let pat = format!("{}=", name);
        let idx = lower.find(&pat)? + pat.len();
        let rest = &tag[idx.min(tag.len())..];
        let qt = rest.chars().next()?;
        if qt != '"' && qt != '\'' {
            let end = rest
                .find(|c: char| c.is_whitespace() || c == '>')
                .unwrap_or(rest.len());
            return Some(rest[..end].trim_end_matches('/').to_string());
        }
        let end = rest[1..].find(qt)? + 1;
        Some(rest[1..end].to_string())
    }

    pub fn parse(src: &str) -> Vec<Block> {
        let mut p = Parser::default();
        let mut i = 0usize;
        let bytes = src.as_bytes();
        let mut text_start = 0usize;

        while i < bytes.len() {
            if bytes[i] == b'<' {
                if text_start < i {
                    let raw = &src[text_start..i];
                    if p.skip == 0 {
                        p.push_text(&decode_entities(raw), Some(p.block_kind));
                    }
                }
                let close = match src[i..].find('>') {
                    Some(o) => i + o,
                    None => break,
                };
                let tag = &src[i + 1..close];
                let (is_close, is_self) = (
                    tag.starts_with('/'),
                    tag.trim_end().ends_with('/'),
                );
                let name: String = tag
                    .trim_start_matches('/')
                    .chars()
                    .take_while(|c| c.is_alphanumeric())
                    .collect::<String>()
                    .to_ascii_lowercase();
                i = close + 1;
                text_start = i;

                if p.skip > 0 {
                    if matches!(name.as_str(), "script" | "style" | "head" | "title") {
                        if is_close {
                            p.skip -= 1;
                        } else if !is_self {
                            p.skip += 1;
                        }
                    }
                    continue;
                }

                if !is_close
                    && !is_self
                    && matches!(name.as_str(), "script" | "style" | "head" | "title")
                {
                    p.skip += 1;
                    continue;
                }
                handle_tag(&mut p, &name, tag, is_close, is_self);
                continue;
            }
            i += 1;
        }
        if text_start < bytes.len() && p.skip == 0 {
            let raw = &src[text_start..];
            p.push_text(&decode_entities(raw), Some(p.block_kind));
        }
        p.pre = None;
        p.flush();
        p.blocks
    }

    fn handle_tag(p: &mut Parser, name: &str, tag: &str, is_close: bool, is_self: bool) {
        match name {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                if is_close {
                    p.flush();
                    p.block_kind = if p.list.is_empty() {
                        Kind::Paragraph
                    } else {
                        Kind::Item
                    };
                } else {
                    p.flush();
                    p.block_kind = Kind::Heading(name[1..].parse().unwrap_or(1));
                }
            }
            "p" | "div" | "section" | "article" | "header" | "footer" | "main" | "nav" => {
                if is_close {
                    p.flush();
                } else if !is_self {
                    p.flush();
                }
            }
            "br" => {
                p.spans.push(Span::plain("\n"));
            }
            "hr" => {
                p.flush();
                p.blocks.push(Block::Rule);
            }
            "ul" | "ol" => {
                if is_close {
                    p.list.pop();
                    p.flush();
                } else {
                    p.flush();
                    p.list.push(name == "ol");
                    p.block_kind = Kind::Item;
                }
            }
            "li" => {
                if is_close {
                    p.flush();
                } else {
                    p.flush();
                    p.block_kind = Kind::Item;
                }
            }
            "blockquote" => {
                if is_close {
                    p.flush();
                    p.block_kind = Kind::Paragraph;
                } else {
                    p.flush();
                    p.block_kind = Kind::Quote;
                }
            }
            "pre" => {
                if is_close {
                    p.flush();
                } else {
                    p.flush();
                    p.pre = Some((String::new(), String::new()));
                }
            }
            "code" => {
                if p.pre.is_some() {
                    if !is_close {
                        if let Some(class) = attr(tag, "class") {
                            if let Some(lang) = class.strip_prefix("language-") {
                                if let Some((l, _)) = &mut p.pre {
                                    *l = lang.to_string();
                                }
                            }
                        }
                    }
                } else {
                    let mut f = p.flags.last().unwrap().clone();
                    f.code = !is_close;
                    p.flags.push(f);
                }
            }
            "b" | "strong" => {
                let mut f = p.flags.last().unwrap().clone();
                f.bold = !is_close;
                p.flags.push(f);
            }
            "i" | "em" | "cite" => {
                let mut f = p.flags.last().unwrap().clone();
                f.italic = !is_close;
                p.flags.push(f);
            }
            "a" => {
                let mut f = p.flags.last().unwrap().clone();
                f.link = if is_close { None } else { attr(tag, "href") };
                p.flags.push(f);
            }
            "span" | "small" | "u" | "s" | "del" | "sup" | "sub" | "font" | "label" => {}
            "img" => {
                if !is_close {
                    if let Some(src) = attr(tag, "src") {
                        let alt = attr(tag, "alt").unwrap_or_default();
                        p.flush();
                        p.blocks.push(Block::Image(src, alt));
                    }
                }
            }
            "table" => {
                if is_close {
                    p.flush();
                    if !p.table.is_empty() {
                        p.blocks.push(Block::Table(std::mem::take(&mut p.table)));
                    }
                    p.in_table = false;
                } else {
                    p.flush();
                    p.in_table = true;
                    p.table.clear();
                }
            }
            "tr" => {
                if is_close {
                    if let Some(row) = p.row.take() {
                        p.table.push(row);
                    }
                } else {
                    p.row = Some(Vec::new());
                }
            }
            "td" | "th" => {
                if is_close {
                    if let Some(cell) = p.cell.take() {
                        if let Some(row) = &mut p.row {
                            row.push(trim_spans(cell));
                        }
                    }
                } else {
                    p.cell = Some(Vec::new());
                }
            }
            "meta" | "link" | "wbr" => {}
            _ => {}
        }
    }

    fn decode_entities(s: &str) -> String {
        if !s.contains('&') {
            return s.to_string();
        }
        s.replace("&nbsp;", " ")
            .replace("&amp;", "&")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&#39;", "'")
            .replace("&copy;", "©")
    }
}


pub mod markdown {
    use super::{Block, Span};

    pub fn parse(src: &str) -> Vec<Block> {
        let mut blocks = Vec::new();
        let lines: Vec<&str> = src.lines().collect();
        let mut i = 0usize;
        let mut table: Vec<Vec<Vec<Span>>> = Vec::new();
        let mut in_table = false;

        while i < lines.len() {
            let line = lines[i];
            let trimmed = line.trim();

            if trimmed.starts_with("```") {
                let lang = trimmed.trim_start_matches('`').trim().to_string();
                let mut code = String::new();
                i += 1;
                while i < lines.len() && !lines[i].trim().starts_with("```") {
                    code.push_str(lines[i]);
                    code.push('\n');
                    i += 1;
                }
                i += 1;
                blocks.push(Block::Code(lang, code));
                continue;
            }

            if trimmed.starts_with('|') && trimmed.ends_with('|') {
                let cells: Vec<Vec<Span>> = trimmed
                    .trim_matches('|')
                    .split('|')
                    .map(|c| inline(c.trim()))
                    .collect();
                if trimmed
                    .trim_matches('|')
                    .split('|')
                    .all(|c| c.trim().chars().all(|ch| ch == '-' || ch == ':'))
                {
                    i += 1;
                    continue;
                }
                table.push(cells);
                in_table = true;
                i += 1;
                continue;
            } else if in_table {
                blocks.push(Block::Table(std::mem::take(&mut table)));
                in_table = false;
            }

            if trimmed.is_empty() {
                i += 1;
                continue;
            }

            if trimmed == "---" || trimmed == "***" || trimmed == "___" {
                blocks.push(Block::Rule);
                i += 1;
                continue;
            }

            let hashes = trimmed.chars().take_while(|c| *c == '#').count();
            if hashes >= 1 && hashes <= 6 && trimmed[hashes..].starts_with(' ') {
                blocks.push(Block::Heading(hashes, inline(trimmed[hashes..].trim())));
                i += 1;
                continue;
            }

            if let Some(rest) = trimmed.strip_prefix("![") {
                if let Some(close) = rest.find("](") {
                    let alt = rest[..close].to_string();
                    let src = rest[close + 2..].trim_end_matches(')').to_string();
                    blocks.push(Block::Image(src, alt));
                    i += 1;
                    continue;
                }
            }

            if let Some(rest) = trimmed.strip_prefix('>') {
                blocks.push(Block::Quote(inline(rest.trim())));
                i += 1;
                continue;
            }

            let indent = line.len() - line.trim_start().len();
            let level = indent / 2;
            if let Some(rest) = trimmed
                .strip_prefix("- ")
                .or_else(|| trimmed.strip_prefix("* "))
                .or_else(|| trimmed.strip_prefix("+ "))
            {
                blocks.push(Block::Item {
                    level,
                    ordered: false,
                    index: 1,
                    spans: inline(rest),
                });
                i += 1;
                continue;
            }
            if let Some(pos) = trimmed.find(". ") {
                if trimmed[..pos].chars().all(|c| c.is_ascii_digit()) && pos <= 3 {
                    let idx: usize = trimmed[..pos].parse().unwrap_or(1);
                    blocks.push(Block::Item {
                        level,
                        ordered: true,
                        index: idx,
                        spans: inline(&trimmed[pos + 2..]),
                    });
                    i += 1;
                    continue;
                }
            }

            let mut buf = String::from(trimmed);
            i += 1;
            while i < lines.len() {
                let l = lines[i].trim();
                if l.is_empty()
                    || l.starts_with('#')
                    || l.starts_with("```")
                    || l.starts_with('>')
                    || l.starts_with("| ")
                    || l.starts_with("- ")
                    || l.starts_with("* ")
                {
                    break;
                }
                buf.push(' ');
                buf.push_str(l);
                i += 1;
            }
            blocks.push(Block::Paragraph(inline(&buf)));
        }
        if in_table && !table.is_empty() {
            blocks.push(Block::Table(table));
        }
        blocks
    }

    fn inline(s: &str) -> Vec<Span> {
        let mut out: Vec<Span> = Vec::new();
        let chars: Vec<char> = s.chars().collect();
        let mut i = 0usize;
        let mut buf = String::new();
        let mut bold = false;
        let mut italic = false;
        let mut code = false;

        let flush = |out: &mut Vec<Span>, buf: &mut String, bold: bool, italic: bool, code: bool| {
            if !buf.is_empty() {
                out.push(Span {
                    text: std::mem::take(buf),
                    bold,
                    italic,
                    code,
                    link: None,
                    size_scale: 1.0,
                    ..Default::default()
                });
            }
        };

        while i < chars.len() {
            let c = chars[i];
            if c == '`' && !bold {
                flush(&mut out, &mut buf, bold, italic, code);
                code = !code;
                i += 1;
                continue;
            }
            if c == '*' && !code {
                let double = chars.get(i + 1) == Some(&'*');
                flush(&mut out, &mut buf, bold, italic, code);
                if double {
                    bold = !bold;
                    i += 2;
                } else {
                    italic = !italic;
                    i += 1;
                }
                continue;
            }
            if c == '[' && !code {
                let rest: String = chars[i..].iter().collect();
                if let Some(close) = rest.find("](") {
                    if let Some(end) = rest.find(')') {
                        let text = rest[1..close].to_string();
                        let url = rest[close + 2..end].to_string();
                        flush(&mut out, &mut buf, bold, italic, code);
                        out.push(Span {
                            text,
                            bold,
                            italic,
                            code: false,
                            link: Some(url),
                            size_scale: 1.0,
                            ..Default::default()
                        });
                        i += end + 1;
                        continue;
                    }
                }
            }
            buf.push(c);
            i += 1;
        }
        flush(&mut out, &mut buf, bold, italic, code);
        out
    }
}
