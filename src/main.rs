#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
// RustX (RX) —— 轻量 Rust IDE

mod agent;
mod app;
mod doc;
mod ext;
mod i18n;
mod panels;
mod platform;
mod preview;
mod proc;
mod settings;
mod syntax;
mod tree;
mod ui_ext;

use eframe::egui;
use std::sync::Arc;

const FONT_CANDIDATES_MONO: &[&str] = &[
    "/usr/share/fonts/truetype/jetbrainsmono-nerd/JetBrainsMonoNerdFont-Regular.ttf",
    "/usr/share/fonts/truetype/jetbrainsmono-nerd/JetBrainsMonoNerdFontMono-Regular.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
    "/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf",
];

const FONT_CANDIDATES_CJK: &[&str] = &[
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
    "/usr/share/fonts/truetype/wqy/wqy-microhei.ttf",
    "/usr/share/fonts/truetype/nanum/NanumGothic.ttf",
];

const FONT_CANDIDATES_UI: &[&str] = &[
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
];

fn load_first(cands: &[&str]) -> Option<(String, Vec<u8>)> {
    for c in cands {
        if let Ok(bytes) = std::fs::read(c) {
            if !bytes.is_empty() {
                let name = std::path::Path::new(c)
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| "font".to_string());
                return Some((name, bytes));
            }
        }
    }
    None
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let mut mono_family: Vec<String> = Vec::new();
    let mut prop_family: Vec<String> = Vec::new();

    if let Some((name, bytes)) = load_first(FONT_CANDIDATES_MONO) {
        fonts
            .font_data
            .insert(name.clone(), Arc::new(egui::FontData::from_owned(bytes)));
        mono_family.push(name);
    }
    if let Some((name, bytes)) = load_first(FONT_CANDIDATES_UI) {
        fonts
            .font_data
            .insert(name.clone(), Arc::new(egui::FontData::from_owned(bytes)));
        prop_family.push(name);
    }
    for c in FONT_CANDIDATES_CJK {
        if let Ok(bytes) = std::fs::read(c) {
            if bytes.is_empty() {
                continue;
            }
            let name = format!(
                "cjk-{}",
                std::path::Path::new(c)
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| "x".into())
            );
            if fonts.font_data.contains_key(&name) {
                continue;
            }
            fonts
                .font_data
                .insert(name.clone(), Arc::new(egui::FontData::from_owned(bytes)));
            mono_family.push(name.clone());
            prop_family.push(name);
        }
    }

    if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
        let mut new = mono_family.clone();
        new.extend(list.iter().cloned());
        *list = new;
    }
    if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        let mut new = prop_family.clone();
        new.extend(list.iter().cloned());
        *list = new;
    }
    ctx.set_fonts(fonts);
}

fn make_icon() -> egui::IconData {
    let size: u32 = 128;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let s = size as f32;
    let radius = s * 0.22;
    for y in 0..size {
        for x in 0..size {
            let fx = x as f32;
            let fy = y as f32;
            let cx = fx.clamp(radius, s - radius);
            let cy = fy.clamp(radius, s - radius);
            let dx = fx - cx;
            let dy = fy - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let alpha = if dist > radius {
                0.0
            } else if dist > radius - 1.5 {
                (radius - dist) / 1.5
            } else {
                1.0
            };
            if alpha <= 0.0 {
                continue;
            }
            let t = (fx / s * 0.6 + fy / s * 0.4).clamp(0.0, 1.0);
            let mut r = (0x1B as f32 + t * 0x2A as f32) as u8;
            let mut g = (0x22 as f32 + t * 0x38 as f32) as u8;
            let mut b = (0x33 as f32 + t * 0x6E as f32) as u8;
            let px = fx / s;
            let py = fy / s;
            let on_diag = |a: f32, b: f32, c: f32, d: f32| -> bool {
                let (vx, vy) = (c - a, d - b);
                let (wx, wy) = (px - a, py - b);
                let len2 = vx * vx + vy * vy;
                let t = if len2 > 0.0 {
                    ((wx * vx + wy * vy) / len2).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let (ex, ey) = (wx - vx * t, wy - vy * t);
                (ex * ex + ey * ey).sqrt() < 0.035
            };
            let gl_r = on_diag(0.22, 0.28, 0.22, 0.72)
                || on_diag(0.22, 0.28, 0.34, 0.28)
                || on_diag(0.34, 0.28, 0.38, 0.36)
                || on_diag(0.38, 0.36, 0.38, 0.44)
                || on_diag(0.38, 0.44, 0.34, 0.50)
                || on_diag(0.34, 0.50, 0.22, 0.50)
                || on_diag(0.30, 0.50, 0.39, 0.72);
            let gl_x = on_diag(0.50, 0.28, 0.62, 0.72)
                || on_diag(0.62, 0.72, 0.68, 0.72)
                || on_diag(0.75, 0.28, 0.63, 0.72)
                || on_diag(0.61, 0.28, 0.76, 0.28);
            let glyph = gl_r || gl_x;
            if glyph {
                r = 0xEA;
                g = 0xF2;
                b = 0xFF;
            }
            let idx = ((y * size + x) * 4) as usize;
            rgba[idx] = r;
            rgba[idx + 1] = g;
            rgba[idx + 2] = b;
            rgba[idx + 3] = (alpha * 255.0) as u8;
        }
    }
    egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}

fn print_usage() {
    println!(
        "RustX (RX) {ver} — 轻量 Rust IDE：项目树 / 高亮 / 渲染预览 / 构建环境\n\
         \n用法: rustx [路径]\n\
         \n  [路径]            打开文件或把目录作为项目根\n  -h, --help        显示帮助\n  -V, --version     显示版本\n\
         \n快捷键: Ctrl+O 打开 · Ctrl+S 保存 · Ctrl+Shift+V 预览 · Ctrl+F 查找 · Ctrl+B 构建 · F5 运行 · Ctrl+T 主题",
        ver = env!("CARGO_PKG_VERSION")
    );
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        print_usage();
        return Ok(());
    }
    if args.iter().any(|a| a == "-V" || a == "--version") {
        println!("RustX (RX) {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let start = args
        .iter()
        .find(|a| !a.starts_with('-'))
        .map(std::path::PathBuf::from);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("RustX")
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([720.0, 480.0])
            .with_icon(make_icon())
            .with_app_id("rustx"),
        ..Default::default()
    };

    eframe::run_native(
        "RustX",
        options,
        Box::new(|cc| {
            install_fonts(&cc.egui_ctx);
            cc.egui_ctx.set_pixels_per_point(1.0);
            Ok(Box::new(app::App::new(cc, start.clone())))
        }),
    )
}
