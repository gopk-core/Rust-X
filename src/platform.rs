// 多平台开发/构建环境：Linux 各发行版、Windows 10/11、Android（SDK/API/ABI）目标矩阵与检测。

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Linux,
    Windows,
    Android,
}

pub struct Target {
    pub id: &'static str,
    pub label: &'static str,
    pub group: Group,
    pub os: &'static str,
    pub abi: &'static str,
    pub triple: &'static str,
    pub api: &'static str,
    pub deps: &'static str,
    pub build: &'static str,
    pub run: &'static str,
    pub notes: &'static str,
}

pub const TARGETS: &[Target] = &[
    Target {
        id: "linux-debian",
        label: "Debian / Ubuntu",
        group: Group::Linux,
        os: "Linux (glibc)",
        abi: "x86_64 · SysV ABI",
        triple: "x86_64-unknown-linux-gnu",
        api: "glibc ≥ 2.34 · X11 · 可选 Wayland",
        deps: "sudo apt install build-essential pkg-config libssl-dev libx11-dev libxkbcommon-dev",
        build: "cargo build --release",
        run: "cargo run",
        notes: "deb 打包：dpkg-deb --build --root-owner-group；桌面项放 /usr/share/applications",
    },
    Target {
        id: "linux-fedora",
        label: "Fedora / RHEL",
        group: Group::Linux,
        os: "Linux (glibc)",
        abi: "x86_64 · SysV ABI",
        triple: "x86_64-unknown-linux-gnu",
        api: "glibc ≥ 2.34 · SELinux 注意 $HOME 写入",
        deps: "sudo dnf install @development-tools openssl-devel libxkbcommon-devel",
        build: "cargo build --release",
        run: "cargo run",
        notes: "rpm 打包：cargo rpm / rpmbuild；可加 AppImage",
    },
    Target {
        id: "linux-arch",
        label: "Arch / Manjaro",
        group: Group::Linux,
        os: "Linux (glibc, rolling)",
        abi: "x86_64 · SysV ABI",
        triple: "x86_64-unknown-linux-gnu",
        api: "最新 glibc，需向下兼容时用容器构建",
        deps: "sudo pacman -S base-devel openssl",
        build: "cargo build --release",
        run: "cargo run",
        notes: "PKGBUILD: pkgname=rustx，makedepends=(cargo)",
    },
    Target {
        id: "linux-alpine",
        label: "Alpine (musl)",
        group: Group::Linux,
        os: "Linux (musl)",
        abi: "x86_64 · musl 静态",
        triple: "x86_64-unknown-linux-musl",
        api: "musl 1.2 · 完全静态二进制",
        deps: "sudo apk add build-base openssl-dev musl-dev",
        build: "cargo build --release --target x86_64-unknown-linux-musl",
        run: "./target/x86_64-unknown-linux-musl/release/rustx",
        notes: "musl 目标产物无 glibc 依赖，可直接塞进容器镜像",
    },
    Target {
        id: "linux-suse",
        label: "openSUSE",
        group: Group::Linux,
        os: "Linux (glibc)",
        abi: "x86_64 · SysV ABI",
        triple: "x86_64-unknown-linux-gnu",
        api: "glibc ≥ 2.34",
        deps: "sudo zypper install -t pattern devel_basis && sudo zypper install libopenssl-devel",
        build: "cargo build --release",
        run: "cargo run",
        notes: "OBS (Open Build Service) 可直接出 rpm/deb",
    },
    Target {
        id: "win-msvc",
        label: "Windows 10 / 11 (MSVC)",
        group: Group::Windows,
        os: "Windows NT 10.0",
        abi: "x64 · MSVC ABI · Win32 API",
        triple: "x86_64-pc-windows-msvc",
        api: "Windows SDK 10.0.19041+ · MSVC v143",
        deps: "winget install Microsoft.VisualStudio.2022.BuildTools --override \"--add Microsoft.VisualStudio.Workload.VCTools\"",
        build: "cargo build --release --target x86_64-pc-windows-msvc",
        run: "target\\release\\rustx.exe",
        notes: "在 Windows 上原生构建；CI 用 windows-2022 runner。资源用 .rc + winres",
    },
    Target {
        id: "win-gnu",
        label: "Windows 10 / 11 (MinGW 交叉)",
        group: Group::Windows,
        os: "Windows NT 10.0",
        abi: "x64 · GNU ABI (MinGW-w64)",
        triple: "x86_64-pc-windows-gnu",
        api: "Win32 API · 无需 MSVC 运行时",
        deps: "sudo apt install mingw-w64 && rustup target add x86_64-pc-windows-gnu",
        build: "cargo build --release --target x86_64-pc-windows-gnu",
        run: "wine target/x86_64-pc-windows-gnu/release/rustx.exe",
        notes: "在 Linux 上出 exe，产物不依赖 vcruntime140.dll",
    },
    Target {
        id: "win-arm64",
        label: "Windows on ARM",
        group: Group::Windows,
        os: "Windows NT 10.0 (ARM64)",
        abi: "ARM64 · MSVC ABI",
        triple: "aarch64-pc-windows-msvc",
        api: "Windows SDK 10 · ARM64 工具链",
        deps: "rustup target add aarch64-pc-windows-msvc",
        build: "cargo build --release --target aarch64-pc-windows-msvc",
        run: "target\\aarch64-pc-windows-msvc\\release\\rustx.exe",
        notes: "Surface / Snapdragon X 机型；VS 安装 ARM64 生成工具",
    },
    Target {
        id: "android-arm64",
        label: "Android arm64-v8a",
        group: Group::Android,
        os: "Android 5.0+ (API 21)",
        abi: "arm64-v8a · aarch64",
        triple: "aarch64-linux-android",
        api: "NDK r25+ · API 21..35",
        deps: "rustup target add aarch64-linux-android && cargo install cargo-ndk",
        build: "cargo ndk -t arm64-v8a -P 24 -o ./jniLibs build --release",
        run: "adb install -r app-debug.apk",
        notes: "主流真机；Play Store 要求 64 位，至少提供 arm64",
    },
    Target {
        id: "android-armv7",
        label: "Android armeabi-v7a",
        group: Group::Android,
        os: "Android 4.1+ (API 16)",
        abi: "armeabi-v7a · armv7",
        triple: "armv7-linux-androideabi",
        api: "NDK r25+ · API 16..35",
        deps: "rustup target add armv7-linux-androideabi",
        build: "cargo ndk -t armeabi-v7a -P 21 -o ./jniLibs build --release",
        run: "adb install -r app-debug.apk",
        notes: "老设备兜底；新项目可只发 arm64",
    },
    Target {
        id: "android-x86_64",
        label: "Android x86_64",
        group: Group::Android,
        os: "Android 5.0+ (API 21)",
        abi: "x86_64 · 模拟器",
        triple: "x86_64-linux-android",
        api: "NDK r25+ · API 21..35",
        deps: "rustup target add x86_64-linux-android",
        build: "cargo ndk -t x86_64 -P 24 -o ./jniLibs build --release",
        run: "adb install -r app-debug.apk",
        notes: "x86_64 模拟器调试用；与 arm 产物一起打包成 universal APK",
    },
    Target {
        id: "android-x86",
        label: "Android x86 (32 位)",
        group: Group::Android,
        os: "Android 4.4+ (API 19)",
        abi: "x86 · 老模拟器",
        triple: "i686-linux-android",
        api: "NDK r25+ · API 19..35",
        deps: "rustup target add i686-linux-android",
        build: "cargo ndk -t x86 -P 21 -o ./jniLibs build --release",
        run: "adb install -r app-debug.apk",
        notes: "逐步淘汰，按需保留",
    },
];

pub struct HostInfo {
    pub os_name: String,
    pub os_version: String,
    pub arch: String,
    pub kernel: String,
    pub has_mingw: bool,
    pub has_wine: bool,
    pub has_docker: bool,
    pub has_gradle: bool,
    pub has_java: Option<String>,
    pub has_adb: bool,
    pub has_cargo_ndk: bool,
}

pub fn detect_host() -> HostInfo {
    let (mut os_name, mut os_version) = ("Linux".to_string(), String::new());
    if let Ok(text) = std::fs::read_to_string("/etc/os-release") {
        for line in text.lines() {
            if let Some(v) = line.strip_prefix("PRETTY_NAME=") {
                os_name = v.trim_matches('"').to_string();
            } else if let Some(v) = line.strip_prefix("VERSION_ID=") {
                os_version = v.trim_matches('"').to_string();
            }
        }
    }
    let kernel = std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "-".into());
    HostInfo {
        os_name,
        os_version,
        arch: std::env::consts::ARCH.to_string(),
        kernel,
        has_mingw: has_cmd("x86_64-w64-mingw32-gcc"),
        has_wine: has_cmd("wine"),
        has_docker: has_cmd("docker"),
        has_gradle: has_cmd("gradle"),
        has_java: java_version(),
        has_adb: has_cmd("adb"),
        has_cargo_ndk: has_cargo_subcommand("cargo-ndk"),
    }
}

pub fn has_cmd(name: &str) -> bool {
    let path = match std::env::var_os("PATH") {
        Some(p) => p,
        None => return false,
    };
    for dir in std::env::split_paths(&path) {
        let cand = dir.join(name);
        if cand.is_file() {
            return true;
        }
    }
    false
}

fn has_cargo_subcommand(name: &str) -> bool {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    if let Some(h) = home {
        if h.join(".cargo/bin").join(name).is_file() {
            return true;
        }
        let ext = std::env::consts::EXE_SUFFIX;
        if h.join(".cargo/bin").join(format!("{}{}", name, ext)).is_file() {
            return true;
        }
    }
    has_cmd(name)
}

fn java_version() -> Option<String> {
    let out = std::process::Command::new("java").arg("-version").output().ok()?;
    let text = String::from_utf8_lossy(&out.stderr);
    let first = text.lines().next()?.trim().to_string();
    let v = first
        .split('"')
        .nth(1)
        .map(|s| s.to_string())
        .unwrap_or(first);
    Some(v)
}


#[derive(Clone)]
pub struct AndroidConfig {
    pub compile_sdk: u32,
    pub min_sdk: u32,
    pub target_sdk: u32,
    pub ndk_api: u32,
    pub abis: Vec<(String, bool, &'static str)>,
    pub release: bool,
}

impl Default for AndroidConfig {
    fn default() -> Self {
        AndroidConfig {
            compile_sdk: 35,
            min_sdk: 24,
            target_sdk: 35,
            ndk_api: 24,
            abis: vec![
                ("arm64-v8a".into(), true, "aarch64-linux-android"),
                ("armeabi-v7a".into(), false, "armv7-linux-androideabi"),
                ("x86_64".into(), false, "x86_64-linux-android"),
                ("x86".into(), false, "i686-linux-android"),
            ],
            release: false,
        }
    }
}

pub struct AndroidEnv {
    pub sdk: Option<PathBuf>,
    pub platforms: Vec<String>,
    pub build_tools: Vec<String>,
    pub ndk: Vec<String>,
    pub platform_tools: bool,
    pub cmdline_tools: bool,
    pub emulator: bool,
    pub devices: Vec<String>,
    pub device_error: Option<String>,
    pub cfg: AndroidConfig,
    pub loaded: bool,
}

impl AndroidEnv {
    pub fn new() -> Self {
        AndroidEnv {
            sdk: None,
            platforms: Vec::new(),
            build_tools: Vec::new(),
            ndk: Vec::new(),
            platform_tools: false,
            cmdline_tools: false,
            emulator: false,
            devices: Vec::new(),
            device_error: None,
            cfg: AndroidConfig::default(),
            loaded: false,
        }
    }

    pub fn refresh(&mut self, project_root: Option<&Path>) {
        self.loaded = true;
        let sdk = find_sdk(project_root);
        self.sdk = sdk.clone();
        self.platforms.clear();
        self.build_tools.clear();
        self.ndk.clear();
        if let Some(sdk) = &sdk {
            self.platforms = list_dirs(&sdk.join("platforms"))
                .into_iter()
                .map(|p| p.trim_start_matches("android-").to_string())
                .collect();
            self.platforms.sort_by(|a, b| b.cmp(a));
            self.build_tools = list_dirs(&sdk.join("build-tools"));
            self.build_tools.sort_by(|a, b| b.cmp(a));
            self.ndk = list_dirs(&sdk.join("ndk"));
            self.ndk.sort_by(|a, b| b.cmp(a));
            self.platform_tools = sdk.join("platform-tools").is_dir();
            self.cmdline_tools = sdk.join("cmdline-tools").is_dir();
            self.emulator = sdk.join("emulator").is_dir();
            if let Some(p) = self.platforms.first().and_then(|p| p.parse::<u32>().ok()) {
                self.cfg.compile_sdk = p;
                if self.cfg.target_sdk < p {
                    self.cfg.target_sdk = p;
                }
            }
        }
        self.refresh_devices(sdk.as_ref());
    }

    pub fn adb(&self) -> Option<PathBuf> {
        if let Some(sdk) = &self.sdk {
            let p = sdk.join("platform-tools").join("adb");
            if p.is_file() {
                return Some(p);
            }
        }
        if has_cmd("adb") {
            return Some(PathBuf::from("adb"));
        }
        None
    }

    pub fn sdkmanager(&self) -> Option<PathBuf> {
        let sdk = self.sdk.as_ref()?;
        let p = sdk
            .join("cmdline-tools")
            .join("latest")
            .join("bin")
            .join("sdkmanager");
        p.is_file().then_some(p)
    }

    pub fn refresh_devices(&mut self, sdk: Option<&PathBuf>) {
        self.devices.clear();
        self.device_error = None;
        let adb = sdk
            .map(|s| s.join("platform-tools").join("adb"))
            .filter(|p| p.is_file())
            .or_else(|| (has_cmd("adb")).then(|| PathBuf::from("adb")));
        let adb = match adb {
            Some(a) => a,
            None => {
                self.device_error = Some("未找到 adb（SDK platform-tools 未安装）".into());
                return;
            }
        };
        match std::process::Command::new(adb).arg("devices").arg("-l").output() {
            Ok(out) => {
                let text = String::from_utf8_lossy(&out.stdout);
                for line in text.lines().skip(1) {
                    let line = line.trim();
                    if line.is_empty() || line.starts_with('*') {
                        continue;
                    }
                    self.devices.push(line.to_string());
                }
                if self.devices.is_empty() {
                    self.device_error = Some("adb 已就绪，但没有连接的设备/模拟器".into());
                }
            }
            Err(e) => self.device_error = Some(format!("adb 执行失败: {}", e)),
        }
    }

    fn selected_abis(&self) -> Vec<(String, &'static str)> {
        self.cfg
            .abis
            .iter()
            .filter(|(_, on, _)| *on)
            .map(|(name, _, triple)| (name.clone(), *triple))
            .collect()
    }

    pub fn gradle_cmd(&self, task: &str) -> String {
        format!(
            "./gradlew {} -PcompileSdk={} -PminSdk={} -PtargetSdk={} -PndkApi={}",
            task, self.cfg.compile_sdk, self.cfg.min_sdk, self.cfg.target_sdk, self.cfg.ndk_api
        )
    }

    pub fn gradle_build_cmd(&self) -> String {
        self.gradle_cmd(if self.cfg.release {
            "assembleRelease"
        } else {
            "assembleDebug"
        })
    }

    pub fn ndk_cmd(&self) -> String {
        let abis = self.selected_abis();
        if abis.is_empty() {
            return "cargo ndk -t arm64-v8a -P 24 -o ./jniLibs build --release".into();
        }
        let mut args = String::from("cargo ndk");
        for (name, _) in &abis {
            args.push_str(&format!(" -t {}", name));
        }
        args.push_str(&format!(" -P {}", self.cfg.ndk_api));
        args.push_str(" -o ./jniLibs build");
        if self.cfg.release {
            args.push_str(" --release");
        }
        args
    }

    pub fn install_cmd(&self) -> String {
        let apk = if self.cfg.release {
            "app/build/outputs/apk/release/app-release.apk"
        } else {
            "app/build/outputs/apk/debug/app-debug.apk"
        };
        format!("adb install -r {}", apk)
    }

    pub fn apk_paths(&self) -> String {
        "app/build/outputs/apk/**/*.apk".to_string()
    }

    pub fn sdk_summary(&self) -> String {
        match &self.sdk {
            Some(p) => p.display().to_string(),
            None => "未检测到 Android SDK（设置 ANDROID_HOME 或安装到 ~/Android/Sdk）".into(),
        }
    }

    pub fn gradle_snippet(&self) -> String {
        let abis: Vec<&str> = self
            .cfg
            .abis
            .iter()
            .filter(|(_, on, _)| *on)
            .map(|(n, _, _)| n.as_str())
            .collect();
        format!(
            "android {{\n    compileSdk {}\n    defaultConfig {{\n        minSdk {}\n        targetSdk {}\n        ndk {{ abiFilters {} }}\n    }}\n}}\n// NDK API level: {}\n",
            self.cfg.compile_sdk,
            self.cfg.min_sdk,
            self.cfg.target_sdk,
            abis.iter()
                .map(|a| format!("\"{}\"", a))
                .collect::<Vec<_>>()
                .join(", "),
            self.cfg.ndk_api
        )
    }
}

fn list_dirs(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                out.push(e.file_name().to_string_lossy().to_string());
            }
        }
    }
    out.sort();
    out
}

pub fn find_sdk(project_root: Option<&Path>) -> Option<PathBuf> {
    let mut cands: Vec<PathBuf> = Vec::new();
    for var in ["ANDROID_HOME", "ANDROID_SDK_ROOT", "ANDROID_NDK_HOME"] {
        if let Some(v) = std::env::var_os(var) {
            let p = PathBuf::from(v);
            cands.push(p.clone());
            if let Some(parent) = p.parent().and_then(|x| x.parent()) {
                cands.push(parent.to_path_buf());
            }
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        let h = PathBuf::from(home);
        cands.push(h.join("Android/Sdk"));
        cands.push(h.join("android-sdk"));
        cands.push(h.join(".android/sdk"));
    }
    cands.push(PathBuf::from("/usr/lib/android-sdk"));
    cands.push(PathBuf::from("/opt/android-sdk"));
    if let Some(root) = project_root {
        if let Ok(txt) = std::fs::read_to_string(root.join("local.properties")) {
            for line in txt.lines() {
                if let Some(v) = line.trim().strip_prefix("sdk.dir=") {
                    cands.push(PathBuf::from(v.trim()));
                }
            }
        }
    }
    cands
        .into_iter()
        .find(|p| p.join("platform-tools").is_dir() || p.join("platforms").is_dir() || p.join("ndk").is_dir())
}

pub fn is_android_project(root: &Path) -> bool {
    root.join("settings.gradle").exists()
        || root.join("settings.gradle.kts").exists()
        || root.join("gradlew").exists()
        || root.join("AndroidManifest.xml").exists()
        || root.join("app/src/main/AndroidManifest.xml").exists()
}

pub fn is_ndk_project(root: &Path) -> bool {
    let cargo = std::fs::read_to_string(root.join("Cargo.toml")).unwrap_or_default();
    cargo.contains("[target.aarch64-linux-android]")
        || cargo.contains("jni")
        || root.join("jniLibs").is_dir()
        || root.join(".cargo/config.toml").exists()
}
