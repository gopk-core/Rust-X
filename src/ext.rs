// 扩展规范 v1：tar.gz(.x) 包，根目录 rustx.toml 声明元数据/命令/主题。

use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

pub const API_VERSION: u32 = 1;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Meta {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    #[serde(default)]
    pub homepage: String,
    #[serde(default)]
    pub api: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Command {
    pub name: String,
    pub exec: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub accent: String,
    #[serde(default)]
    pub bg: String,
    #[serde(default)]
    pub panel: String,
    #[serde(default)]
    pub text: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Manifest {
    pub extension: Meta,
    #[serde(default)]
    pub command: Vec<Command>,
    #[serde(default)]
    pub theme: Vec<Theme>,
}

#[derive(Clone, Debug)]
pub struct Installed {
    pub manifest: Manifest,
    pub dir: PathBuf,
}

impl Installed {
    pub fn readme(&self) -> Option<String> {
        std::fs::read_to_string(self.dir.join("README.md")).ok()
    }
}

fn gz_reader(path: &Path) -> Result<flate2::read::GzDecoder<std::fs::File>, String> {
    let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    Ok(flate2::read::GzDecoder::new(f))
}

pub fn peek(path: &Path) -> Result<Manifest, String> {
    let mut ar = tar::Archive::new(gz_reader(path)?);
    let entries = ar.entries().map_err(|e| e.to_string())?;
    for e in entries.flatten() {
        let p = e.path().map_err(|err| err.to_string())?.to_path_buf();
        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if name == "rustx.toml" {
            let mut s = String::new();
            let mut e = e;
            e.read_to_string(&mut s).map_err(|err| err.to_string())?;
            let m: Manifest = toml::from_str(&s).map_err(|err| err.to_string())?;
            if m.extension.id.is_empty() {
                return Err("rustx.toml 缺少 [extension] id".into());
            }
            return Ok(m);
        }
    }
    Err("归档中没有 rustx.toml".into())
}

fn safe_rel(p: &Path) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::Normal(x) => out.push(x),
            Component::CurDir => {}
            _ => return None,
        }
    }
    (!out.as_os_str().is_empty()).then_some(out)
}

pub fn install(archive: &Path) -> Result<Installed, String> {
    let m = peek(archive)?;
    let dir = crate::settings::data_dir().join("extensions").join(&m.extension.id);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut ar = tar::Archive::new(gz_reader(archive)?);
    for e in ar.entries().map_err(|e| e.to_string())?.flatten() {
        let p = e.path().map_err(|err| err.to_string())?.to_path_buf();
        let Some(rel) = safe_rel(&p) else { continue };
        let dest = dir.join(&rel);
        if let Some(parent) = dest.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let mut e = e;
        let _ = e.unpack(&dest);
    }
    Ok(Installed { manifest: m, dir })
}

pub fn scan() -> Vec<Installed> {
    let root = crate::settings::data_dir().join("extensions");
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&root) {
        for e in rd.flatten() {
            let dir = e.path();
            let mf = dir.join("rustx.toml");
            if let Ok(text) = std::fs::read_to_string(&mf) {
                if let Ok(m) = toml::from_str::<Manifest>(&text) {
                    out.push(Installed { manifest: m, dir });
                }
            }
        }
    }
    out.sort_by(|a, b| a.manifest.extension.name.cmp(&b.manifest.extension.name));
    out
}

pub fn uninstall(id: &str) -> Result<(), String> {
    let dir = crate::settings::data_dir().join("extensions").join(id);
    std::fs::remove_dir_all(dir).map_err(|e| e.to_string())
}
