// 文档模型：文件内容、语言识别、高亮缓存、行号/光标换算。

use crate::syntax::{self, Lang, Tok};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DocKind {
    Text,
    Image,
    Binary,
}

pub const IMAGE_EXTS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "bmp", "ico", "svg", "avif", "tif", "tiff",
];

pub fn is_image_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| IMAGE_EXTS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

pub struct Document {
    pub id: u64,
    pub path: Option<PathBuf>,
    pub title: String,
    pub text: String,
    pub dirty: bool,
    pub lang: &'static Lang,
    pub tokens: Vec<(usize, usize, Tok)>,
    pub cached_hash: u64,
    pub cached_len: usize,
    pub line_count: usize,
    pub mtime: Option<std::time::SystemTime>,
    pub cursor_line: usize,
    pub cursor_col: usize,
    pub scroll_to_cursor: bool,
    pub kind: DocKind,
    pub readonly: bool,
    pub bytes: Option<Arc<Vec<u8>>>,
    pub bytes_truncated: bool,
}

pub fn fnv1a(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x1000_0000_01b3);
    }
    h
}

impl Document {
    pub fn empty(id: u64) -> Self {
        Document {
            id,
            path: None,
            title: "未命名".to_string(),
            text: String::new(),
            dirty: false,
            lang: &syntax::PLAIN,
            tokens: Vec::new(),
            cached_hash: 0,
            cached_len: 0,
            line_count: 1,
            mtime: None,
            cursor_line: 1,
            cursor_col: 1,
            scroll_to_cursor: false,
            kind: DocKind::Text,
            readonly: false,
            bytes: None,
            bytes_truncated: false,
        }
    }

    pub fn from_path(id: u64, path: &Path) -> std::io::Result<Self> {
        let meta = std::fs::metadata(path).ok();
        let mut doc = Document::empty(id);
        doc.title = path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| path.display().to_string());
        doc.path = Some(path.to_path_buf());
        doc.mtime = meta.clone().and_then(|m| m.modified().ok());

        let raw = std::fs::read(path)?;
        let len = raw.len();
        if is_image_path(path) || looks_binary(&raw) {
            doc.kind = if is_image_path(path) {
                DocKind::Image
            } else {
                DocKind::Binary
            };
            doc.readonly = true;
            doc.lang = &syntax::PLAIN;
            let max_bytes = 64 * 1024usize;
            let slice = &raw[..raw.len().min(max_bytes)];
            doc.bytes_truncated = len > max_bytes;
            let mut text = hex_dump(slice, doc.bytes_truncated, len);
            text.push('\n');
            doc.text = text;
            doc.bytes = Some(Arc::new(raw));
        } else {
            doc.kind = DocKind::Text;
            doc.lang = syntax::lang_for_path(path);
            doc.text = match String::from_utf8(raw.clone()) {
                Ok(s) => s,
                Err(_) => String::from_utf8_lossy(&raw).to_string(),
            };
        }
        doc.line_count = doc.text.lines().count().max(1);
        doc.refresh_tokens(true);
        Ok(doc)
    }

    pub fn info_bytes(&self) -> usize {
        self.bytes.as_ref().map(|b| b.len()).unwrap_or(self.text.len())
    }

    pub fn display_path(&self) -> String {
        match &self.path {
            Some(p) => p.display().to_string(),
            None => self.title.clone(),
        }
    }

    pub fn refresh_tokens(&mut self, force: bool) {
        let h = fnv1a(&self.text);
        if !force && h == self.cached_hash && self.text.len() == self.cached_len {
            return;
        }
        self.tokens = syntax::tokenize(self.lang, &self.text);
        self.cached_hash = h;
        self.cached_len = self.text.len();
        self.line_count = self.text.lines().count().max(1);
        if self.text.ends_with('\n') {
            self.line_count += 1;
        }
    }

    pub fn save(&mut self) -> std::io::Result<()> {
        if self.readonly {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "只读视图（图片/二进制原始内容），不写回文件",
            ));
        }
        let path = match &self.path {
            Some(p) => p.clone(),
            None => return Err(std::io::Error::new(std::io::ErrorKind::Other, "未指定路径")),
        };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        std::fs::write(&path, self.text.as_bytes())?;
        self.dirty = false;
        self.mtime = std::fs::metadata(&path).ok().and_then(|m| m.modified().ok());
        Ok(())
    }

    pub fn save_as(&mut self, path: &Path) -> std::io::Result<()> {
        self.path = Some(path.to_path_buf());
        self.title = path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| path.display().to_string());
        self.lang = syntax::lang_for_path(path);
        self.save()?;
        self.refresh_tokens(true);
        Ok(())
    }

    pub fn line_col(&self, byte: usize) -> (usize, usize) {
        let byte = byte.min(self.text.len());
        let mut line = 1usize;
        let mut col = 1usize;
        for (i, ch) in self.text.char_indices() {
            if i >= byte {
                break;
            }
            if ch == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
        }
        (line, col)
    }

    pub fn line_start(&self, line: usize) -> usize {
        if line <= 1 {
            return 0;
        }
        let mut cur = 1usize;
        for (i, ch) in self.text.char_indices() {
            if ch == '\n' {
                cur += 1;
                if cur == line {
                    return i + 1;
                }
            }
        }
        self.text.len()
    }

    pub fn line_text(&self, line: usize) -> &str {
        let start = self.line_start(line);
        let rest = &self.text[start..];
        let end = rest.find('\n').map(|p| start + p).unwrap_or(self.text.len());
        &self.text[start..end]
    }

    pub fn find_from(&self, needle: &str, from: usize, case_sensitive: bool) -> Option<usize> {
        if needle.is_empty() {
            return None;
        }
        let hay = &self.text;
        if from > hay.len() {
            return None;
        }
        let (hay_c, needle_c);
        let (h, nd): (&str, &str) = if case_sensitive {
            (hay, needle)
        } else {
            hay_c = hay.to_lowercase();
            needle_c = needle.to_lowercase();
            (&hay_c, &needle_c)
        };
        if h.len() == hay.len() {
            h[from..].find(nd).map(|p| p + from)
        } else {
            hay[from..].find(needle).map(|p| p + from)
        }
    }

    pub fn count_matches(&self, needle: &str, case_sensitive: bool) -> usize {
        if needle.is_empty() {
            return 0;
        }
        let hay = &self.text;
        let (h, nd) = if case_sensitive {
            (hay.to_string(), needle.to_string())
        } else {
            (hay.to_lowercase(), needle.to_lowercase())
        };
        if h.len() != hay.len() {
            return hay.matches(needle).count();
        }
        h.matches(&nd).count()
    }
}

pub fn looks_binary(bytes: &[u8]) -> bool {
    let probe = &bytes[..bytes.len().min(8192)];
    if probe.contains(&0u8) {
        return true;
    }
    if probe.is_empty() {
        return false;
    }
    let bad = probe
        .iter()
        .filter(|b| **b < 0x09 || (**b > 0x0d && **b < 0x20))
        .count();
    bad * 10 > probe.len()
}

// 经典 hexdump：偏移 + 16 字节十六进制 + ASCII
pub fn hex_dump(bytes: &[u8], truncated: bool, total: usize) -> String {
    let mut out = String::with_capacity(bytes.len() * 4);
    for (i, chunk) in bytes.chunks(16).enumerate() {
        out.push_str(&format!("{:08x}  ", i * 16));
        for j in 0..16 {
            match chunk.get(j) {
                Some(b) => out.push_str(&format!("{:02x} ", b)),
                None => out.push_str("   "),
            }
            if j == 7 {
                out.push(' ');
            }
        }
        out.push_str(" |");
        for b in chunk {
            out.push(if (0x20..0x7f).contains(b) { *b as char } else { '.' });
        }
        out.push_str("|\n");
    }
    if truncated {
        out.push_str(&format!(
            "\n... 原始内容仅显示前 {} KB / 共 {} KB（右侧面板可看完整渲染） ...\n",
            bytes.len() / 1024,
            total / 1024
        ));
    }
    out
}

pub fn read_text(path: &Path) -> std::io::Result<String> {
    let bytes = std::fs::read(path)?;
    let probe = &bytes[..bytes.len().min(4096)];
    if probe.contains(&0u8) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "二进制文件，已跳过",
        ));
    }
    match String::from_utf8(bytes.clone()) {
        Ok(s) => Ok(s),
        Err(_) => Ok(String::from_utf8_lossy(&bytes).to_string()),
    }
}
