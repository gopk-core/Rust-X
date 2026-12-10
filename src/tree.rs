// 项目文件树：懒加载目录、忽略规则、排序。

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

pub const IGNORED_DIRS: &[&str] = &[
    ".git", ".svn", ".hg", "target", "node_modules", "dist", "build", "out", ".venv", "venv",
    "__pycache__", ".idea", ".vscode", ".cache", ".next", ".dart_tool", "vendor", "Pods",
    ".cargo", ".rustup", "site-packages", "bin", "obj", ".gradle", ".mypy_cache",
];

pub const IGNORED_FILES: &[&str] = &[".DS_Store", "Thumbs.db"];

pub const MAX_ENTRIES_PER_DIR: usize = 500;

#[derive(Clone)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
}

pub struct Tree {
    pub root: Option<PathBuf>,
    pub expanded: HashSet<PathBuf>,
    cache: HashMap<PathBuf, Vec<Entry>>,
}

impl Tree {
    pub fn new() -> Self {
        Tree {
            root: None,
            expanded: HashSet::new(),
            cache: HashMap::new(),
        }
    }

    pub fn set_root(&mut self, root: PathBuf) {
        self.cache.clear();
        self.expanded.clear();
        self.expanded.insert(root.clone());
        self.root = Some(root);
    }

    pub fn refresh(&mut self) {
        self.cache.clear();
    }

    pub fn refresh_dir(&mut self, dir: &Path) {
        self.cache.remove(dir);
        let mut p = dir.parent();
        while let Some(parent) = p {
            self.cache.remove(parent);
            p = parent.parent();
        }
    }

    pub fn entries(&mut self, dir: &Path) -> Vec<Entry> {
        if let Some(v) = self.cache.get(dir) {
            return v.clone();
        }
        let list = read_dir(dir);
        self.cache.insert(dir.to_path_buf(), list.clone());
        list
    }
}

pub fn read_dir(dir: &Path) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    let rd = match std::fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(_) => return out,
    };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('.') && name != ".gitignore" && name != ".env" && name != ".bashrc" {
            continue;
        }
        if IGNORED_FILES.contains(&name.as_str()) {
            continue;
        }
        let path = e.path();
        let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
        if is_dir && IGNORED_DIRS.contains(&name.as_str()) {
            continue;
        }
        out.push(Entry { path, name, is_dir });
    }
    out.sort_by(|a, b| match (a.is_dir, b.is_dir) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
    });
    out.truncate(MAX_ENTRIES_PER_DIR);
    out
}

pub fn human_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    let b = bytes as f64;
    if b < KB {
        format!("{} B", bytes)
    } else if b < KB * KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{:.1} MB", b / (KB * KB))
    }
}

pub fn detect_project_root(start: &Path) -> Option<PathBuf> {
    let mut cur = Some(start);
    while let Some(dir) = cur {
        for marker in ["Cargo.toml", ".git", "package.json", "pyproject.toml", "go.mod", "Makefile"] {
            if dir.join(marker).exists() {
                return Some(dir.to_path_buf());
            }
        }
        cur = dir.parent();
    }
    None
}
