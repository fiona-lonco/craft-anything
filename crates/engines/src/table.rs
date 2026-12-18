//! The external engine table: one typed entry per optional program Craft Anything can use.
//!
//! Everything about an engine lives in its entry: the id, the name people see, the executables to
//! look for on each OS, standard install folders, what it is needed for, and how it gets installed
//! (by hand, a pinned download, or a guided setup). [`crate::locate`], the Settings → Engines page,
//! the `ToolPaths` overrides (checked against this table by a test in the engine crate), the doctor
//! and [`crate::install`] all read it. Adding an engine is one entry here, plus a pin if it is managed.
//!
//! The table is a `const` array rather than a data file: the strings are `'static` (no parsing, no
//! fallback path), a typo in a field is a compile error, and the SHA-256 pins can't be lost to a
//! file that failed to load.

/// The archive container of a pinned download.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ArchiveFormat {
    Zip,
    /// A gzip-compressed tar.
    TarGz,
    /// An xz-compressed tar.
    TarXz,
    /// Not an archive: the download itself, saved as `name` (a single `.jar`). [`crate::locate`]
    /// finds it in the engine's store folder by that name.
    File {
        name: &'static str,
    },
}

/// A pinned download for one engine on one host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pin {
    /// Host OS as in `std::env::consts::OS` (`linux`, `macos`, `windows`); `None` = any.
    pub os: Option<&'static str>,
    /// Host architecture as in `std::env::consts::ARCH` (`x86_64`, `aarch64`); `None` = any.
    pub arch: Option<&'static str>,
    /// The exact, versioned download URL (never a moving "latest" link).
    pub url: &'static str,
    /// The SHA-256 of that file (lowercase hex), checked against the publisher's own checksum.
    pub sha256: &'static str,
    pub format: ArchiveFormat,
    /// A leading archive folder to strip (platform-tools zips wrap everything in `platform-tools/`).
    pub strip_prefix: Option<&'static str>,
}

impl Pin {
    pub fn matches(&self, os: &str, arch: &str) -> bool {
        self.os.is_none_or(|o| o == os) && self.arch.is_none_or(|a| a == arch)
    }
}

/// How an engine gets onto the computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Install {
    /// The person installs it; we only find it.
    Manual,
    /// [`crate::install::install`] downloads, verifies and unpacks one of these pins.
    Pinned(&'static [Pin]),
    /// A dedicated setup flow uses these pins (Ghidra and the Java it runs on); `how` says where.
    /// `folder` is where that flow unpacks it in the engine store, which is where it's found.
    Guided { pins: &'static [Pin], how: &'static str, folder: &'static str },
}

/// Where a standard install folder starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base {
    /// An environment variable naming a folder (`ProgramFiles`, `LOCALAPPDATA`, `HOME`).
    Env(&'static str),
    /// A fixed folder (`/Applications`).
    Dir(&'static str),
}

/// A standard install location for a program that doesn't put itself on PATH.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnownPath {
    /// Host OS as in `std::env::consts::OS`.
    pub os: &'static str,
    pub base: Base,
    /// The executable, relative to `base`.
    pub rel: &'static str,
}

/// A folder that may hold an unpacked install: any sub-folder named after the engine (`ghidra_12.1.4_PUBLIC`,
/// `ghidra/11.4/…`) is searched, down to `depth` levels. Where people unzip a release, or where a
/// package manager unpacks one, when it isn't on PATH.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnownRoot {
    /// Host OS as in `std::env::consts::OS`.
    pub os: &'static str,
    pub base: Base,
    /// Folder relative to `base` (`""` for `base` itself, `"Downloads"`).
    pub rel: &'static str,
    /// How many folder levels below the root to look (1: the root's own sub-folders).
    pub depth: usize,
}

/// One optional external engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExternalEngine {
    /// Stable id: settings keys, `Requires::Engine`, the engine store folder.
    pub id: &'static str,
    /// The name people see ("Install {name} from Settings → Engines").
    pub name: &'static str,
    /// What Craft Anything uses it for, in a few plain words.
    pub needed_for: &'static str,
    /// Executable names on macOS and Linux, preferred first.
    pub exes: &'static [&'static str],
    /// Executable names on Windows, preferred first.
    pub exes_windows: &'static [&'static str],
    /// Standard install locations, searched after PATH.
    pub known_paths: &'static [KnownPath],
    /// Folders searched for an unpacked install of this engine, after the standard install locations.
    pub known_roots: &'static [KnownRoot],
    /// Whether Settings → Engines has a path override for it (`ToolPaths`). Ghidra has its own folder setting.
    pub path_setting: bool,
    pub install: Install,
}

impl ExternalEngine {
    /// The executable names to look for on this computer.
    pub fn host_exes(&self) -> &'static [&'static str] {
        if cfg!(windows) { self.exes_windows } else { self.exes }
    }

    /// Its folder in the engine store: named after its id, unless a guided setup unpacks it
    /// elsewhere (the Java Ghidra's setup brings goes in `jdk`).
    pub fn store_folder(&self) -> &'static str {
        match self.install {
            Install::Guided { folder, .. } => folder,
            Install::Manual | Install::Pinned(_) => self.id,
        }
    }

    /// The pins for this engine, whether a generic or a guided install uses them.
    pub fn pins(&self) -> &'static [Pin] {
        match self.install {
            Install::Manual => &[],
            Install::Pinned(p) | Install::Guided { pins: p, .. } => p,
        }
    }

    /// The pin for a host OS and architecture, if there is one.
    pub fn pin_for(&self, os: &str, arch: &str) -> Option<&'static Pin> {
        self.pins().iter().find(|p| p.matches(os, arch))
    }

    /// The pin for this computer, if there is one.
    pub fn host_pin(&self) -> Option<&'static Pin> {
        self.pin_for(std::env::consts::OS, std::env::consts::ARCH)
    }

    /// Standard install locations on this computer, most common first (they may not exist).
    pub fn known_install_paths(&self) -> Vec<std::path::PathBuf> {
        let os = std::env::consts::OS;
        self.known_paths
            .iter()
            .filter(|k| k.os == os)
            .filter_map(|k| match k.base {
                Base::Env(var) => std::env::var_os(var).map(|v| std::path::Path::new(&v).join(k.rel)),
                Base::Dir(dir) => Some(std::path::Path::new(dir).join(k.rel)),
            })
            .collect()
    }

    /// The folders to search for an unpacked install on this OS, with how many levels down to look.
    pub fn known_root_folders(&self) -> Vec<(std::path::PathBuf, usize)> {
        let os = std::env::consts::OS;
        self.known_roots
            .iter()
            .filter(|k| k.os == os)
            .filter_map(|k| {
                let base = match k.base {
                    Base::Env(var) => std::path::PathBuf::from(std::env::var_os(var)?),
                    Base::Dir(dir) => std::path::PathBuf::from(dir),
                };
                Some((base.join(k.rel), k.depth))
            })
            .collect()
    }
}

const fn win(base: &'static str, rel: &'static str) -> KnownPath {
    KnownPath { os: "windows", base: Base::Env(base), rel }
}

const fn mac(base: Base, rel: &'static str) -> KnownPath {
    KnownPath { os: "macos", base, rel }
}

const fn linux(dir: &'static str, rel: &'static str) -> KnownPath {
    KnownPath { os: "linux", base: Base::Dir(dir), rel }
}

const fn linux_home(rel: &'static str) -> KnownPath {
    KnownPath { os: "linux", base: Base::Env("HOME"), rel }
}

const NO_PATHS: &[KnownPath] = &[];

/// Linux packages put Ghidra in a folder of its own and only a start script on PATH (`/usr/bin/ghidra`):
/// Arch and its derivatives in `/opt/ghidra`, Debian and Kali in `/usr/share/ghidra` (#85).
const GHIDRA_PATHS: &[KnownPath] = &[linux("/opt/ghidra", "support/analyzeHeadless"), linux("/usr/share/ghidra", "support/analyzeHeadless")];

const NO_ROOTS: &[KnownRoot] = &[];

const fn root(os: &'static str, base: Base, rel: &'static str, depth: usize) -> KnownRoot {
    KnownRoot { os, base, rel, depth }
}

/// Ghidra is unzipped by hand almost anywhere (#740): Program Files, the home folder, Downloads and
/// Desktop, and `/Applications`. Homebrew's cask unpacks to `Caskroom/ghidra/<version>/ghidra_…`, two
/// levels down. Linux packages and the Arch/Debian folders sit under the system's share and library
/// folders, one level down.
const GHIDRA_ROOTS: &[KnownRoot] = &[
    root("windows", Base::Env("ProgramFiles"), "", 1),
    root("windows", Base::Env("ProgramFiles(x86)"), "", 1),
    root("windows", Base::Env("USERPROFILE"), "", 1),
    root("windows", Base::Env("USERPROFILE"), "Downloads", 1),
    root("windows", Base::Env("USERPROFILE"), "Desktop", 1),
    root("macos", Base::Dir("/Applications"), "", 1),
    root("macos", Base::Env("HOME"), "", 1),
    root("macos", Base::Env("HOME"), "Downloads", 1),
    root("macos", Base::Env("HOME"), "Desktop", 1),
    root("macos", Base::Dir("/opt/homebrew/Caskroom/ghidra"), "", 2),
    root("macos", Base::Dir("/usr/local/Caskroom/ghidra"), "", 2),
    root("linux", Base::Dir("/opt"), "", 1),
    root("linux", Base::Dir("/usr/share"), "", 1),
    root("linux", Base::Dir("/usr/lib"), "", 1),
    root("linux", Base::Dir("/usr/local/share"), "", 1),
    root("linux", Base::Dir("/usr/local/lib"), "", 1),
    root("linux", Base::Env("HOME"), "", 1),
    root("linux", Base::Env("HOME"), "Downloads", 1),
    root("linux", Base::Env("HOME"), "Desktop", 1),
];

/// Browsers on Windows and macOS rarely put themselves on PATH.
const CHROMIUM_PATHS: &[KnownPath] = &[
    win("ProgramFiles", "Google/Chrome/Application/chrome.exe"),
    win("ProgramFiles(x86)", "Google/Chrome/Application/chrome.exe"),
    win("LOCALAPPDATA", "Google/Chrome/Application/chrome.exe"),
    win("ProgramFiles", "Microsoft/Edge/Application/msedge.exe"),
    win("ProgramFiles(x86)", "Microsoft/Edge/Application/msedge.exe"),
    win("LOCALAPPDATA", "Microsoft/Edge/Application/msedge.exe"),
    win("ProgramFiles", "BraveSoftware/Brave-Browser/Application/brave.exe"),
    win("ProgramFiles(x86)", "BraveSoftware/Brave-Browser/Application/brave.exe"),
    win("LOCALAPPDATA", "BraveSoftware/Brave-Browser/Application/brave.exe"),
    win("ProgramFiles", "Chromium/Application/chrome.exe"),
    win("ProgramFiles(x86)", "Chromium/Application/chrome.exe"),
    win("LOCALAPPDATA", "Chromium/Application/chrome.exe"),
    mac(Base::Dir("/Applications"), "Google Chrome.app/Contents/MacOS/Google Chrome"),
    mac(Base::Env("HOME"), "Applications/Google Chrome.app/Contents/MacOS/Google Chrome"),
    mac(Base::Dir("/Applications"), "Microsoft Edge.app/Contents/MacOS/Microsoft Edge"),
    mac(Base::Env("HOME"), "Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge"),
    mac(Base::Dir("/Applications"), "Chromium.app/Contents/MacOS/Chromium"),
    mac(Base::Env("HOME"), "Applications/Chromium.app/Contents/MacOS/Chromium"),
    mac(Base::Dir("/Applications"), "Brave Browser.app/Contents/MacOS/Brave Browser"),
    mac(Base::Env("HOME"), "Applications/Brave Browser.app/Contents/MacOS/Brave Browser"),
    // Flatpak puts only a start script, named after the app, in its exports folder (#747).
    linux("/var/lib/flatpak/exports/bin", "com.google.Chrome"),
    linux("/var/lib/flatpak/exports/bin", "com.brave.Browser"),
    linux("/var/lib/flatpak/exports/bin", "org.chromium.Chromium"),
    linux("/var/lib/flatpak/exports/bin", "com.microsoft.Edge"),
    linux_home(".local/share/flatpak/exports/bin/com.google.Chrome"),
    linux_home(".local/share/flatpak/exports/bin/com.brave.Browser"),
    linux_home(".local/share/flatpak/exports/bin/org.chromium.Chromium"),
    linux_home(".local/share/flatpak/exports/bin/com.microsoft.Edge"),
];

/// Android platform-tools r37.0.1. SHA-256 computed from Google's files, whose size and SHA-1
/// match Google's SDK repository manifest (`dl.google.com/android/repository/repository2-3.xml`).
const ADB_PINS: &[Pin] = &[
    Pin {
        os: Some("linux"),
        arch: None,
        url: "https://dl.google.com/android/repository/platform-tools_r37.0.1-linux.zip",
        sha256: "d230f13842f60f782a8645f9c813f8f845bf36089ea7289f28c48f17979313f1",
        format: ArchiveFormat::Zip,
        strip_prefix: Some("platform-tools/"),
    },
    Pin {
        os: Some("macos"),
        arch: None,
        url: "https://dl.google.com/android/repository/platform-tools_r37.0.1-darwin.zip",
        sha256: "ee39ad5967e95c2a07f04dbcbde96b1a0c916ba376096db5d2f498b7727a5d1d",
        format: ArchiveFormat::Zip,
        strip_prefix: Some("platform-tools/"),
    },
    Pin {
        os: Some("windows"),
        arch: None,
        url: "https://dl.google.com/android/repository/platform-tools_r37.0.1-win.zip",
        sha256: "45f4d63113e895ebde0c90f194099a4676b6ac653bd28d54314a9e022bbc1a99",
        format: ArchiveFormat::Zip,
        strip_prefix: Some("platform-tools/"),
    },
];

/// Vineflower 1.12.0 (runs on Java; one .jar for every OS). SHA-256 as published on Maven Central
/// (`.jar.sha256`), the same as the GitHub release's asset digest.
const VINEFLOWER_PINS: &[Pin] = &[Pin {
    os: None,
    arch: None,
    url: "https://github.com/Vineflower/vineflower/releases/download/1.12.0/vineflower-1.12.0.jar",
    sha256: "1dfcfe974395734fa467ce620661c7623d05ba83670de0529b1fbd63ff548b9d",
    format: ArchiveFormat::File { name: "vineflower.jar" },
    strip_prefix: None,
}];

/// Rizin 0.9.1 for Windows x64 (the static build: one zip of 652 files, `rizin.exe` in its
/// `bin/`). SHA-256 as published in the GitHub release's asset digest. Other hosts install it by
/// hand: the Linux tar.xz unpacks to ~800 MB, more than an archive is unpacked in memory.
const RIZIN_PINS: &[Pin] = &[Pin {
    os: Some("windows"),
    arch: Some("x86_64"),
    url: "https://github.com/rizinorg/rizin/releases/download/v0.9.1/rizin-windows-static-v0.9.1.zip",
    sha256: "2d14e0a6ecba1196dcd742d63de83bbaffed2a7a78ef5a0a9b4e92a0f73d1d28",
    format: ArchiveFormat::Zip,
    strip_prefix: Some("rizin-win-installer-vs2019_static-64/"),
}];

/// Apktool 3.0.3 (runs on Java; one .jar for every OS). SHA-256 as published in the GitHub
/// release's asset digest.
const APKTOOL_PINS: &[Pin] = &[Pin {
    os: None,
    arch: None,
    url: "https://github.com/iBotPeaches/Apktool/releases/download/v3.0.3/apktool_3.0.3.jar",
    sha256: "dbf930b076c6b9be08d57c449cacefc3bdd6b71ebd59b3066fc0e1f5b14f9423",
    format: ArchiveFormat::File { name: "apktool.jar" },
    strip_prefix: None,
}];

/// JADX 1.5.6 (runs on Java; one zip for every OS). SHA-256 as published in the GitHub release's
/// asset digest.
const JADX_PINS: &[Pin] = &[Pin {
    os: None,
    arch: None,
    url: "https://github.com/skylot/jadx/releases/download/v1.5.6/jadx-1.5.6.zip",
    sha256: "545ea2be9c242511bc145755cf4bda2485ade42966e096f8b4d3da2a230e8974",
    format: ArchiveFormat::Zip,
    strip_prefix: None,
}];

/// Ghidra 12.1.4 (any OS), as published in Ghidra's release notes. Installed by `ghidra::get`.
const GHIDRA_PINS: &[Pin] = &[Pin {
    os: None,
    arch: None,
    url: "https://github.com/NationalSecurityAgency/ghidra/releases/download/Ghidra_12.1.4_build/ghidra_12.1.4_PUBLIC_20260921.zip",
    sha256: "ddac49f903da9d5bac833e5cc79395098b9c33cfd3279be5f31bd00387d2d4db",
    format: ArchiveFormat::Zip,
    strip_prefix: None,
}];

/// Temurin JDK 21 for Ghidra, as published in Adoptium's `.sha256.txt` (the same as the GitHub
/// asset digests). Installed by `ghidra::get` into `<store>/jdk/<one folder>/bin/java`: the archives
/// hold `jdk-21.0.12.1+1/`, and on macOS the JDK itself is in its `Contents/Home/`, so that part is
/// stripped down to `Home/`.
const JAVA_PINS: &[Pin] = &[
    Pin {
        os: Some("windows"),
        arch: Some("x86_64"),
        url: "https://github.com/adoptium/temurin21-binaries/releases/download/jdk-21.0.12.1%2B1/OpenJDK21U-jdk_x64_windows_hotspot_21.0.12.1_1.zip",
        sha256: "f9d6e191ab098c0d416e7d588a24420a8621cd2f4720dab2459b8b7b2d2d8b4e",
        format: ArchiveFormat::Zip,
        strip_prefix: None,
    },
    Pin {
        os: Some("linux"),
        arch: Some("x86_64"),
        url: "https://github.com/adoptium/temurin21-binaries/releases/download/jdk-21.0.12.1%2B1/OpenJDK21U-jdk_x64_linux_hotspot_21.0.12.1_1.tar.gz",
        sha256: "ce79869e1307ed8ee1e2baa86a412b1eb5b75d10a01006d788a6f968bcfaee94",
        format: ArchiveFormat::TarGz,
        strip_prefix: None,
    },
    Pin {
        os: Some("linux"),
        arch: Some("aarch64"),
        url: "https://github.com/adoptium/temurin21-binaries/releases/download/jdk-21.0.12.1%2B1/OpenJDK21U-jdk_aarch64_linux_hotspot_21.0.12.1_1.tar.gz",
        sha256: "23e37e026f12f3e706f18938ff611db3032d075b09d0879a25d06718c773e223",
        format: ArchiveFormat::TarGz,
        strip_prefix: None,
    },
    Pin {
        os: Some("macos"),
        arch: Some("x86_64"),
        url: "https://github.com/adoptium/temurin21-binaries/releases/download/jdk-21.0.12.1%2B1/OpenJDK21U-jdk_x64_mac_hotspot_21.0.12.1_1.tar.gz",
        sha256: "44db0f08196daf19a47f90d13388b0c943b67663cb537f998fe29e836fa842ce",
        format: ArchiveFormat::TarGz,
        strip_prefix: Some("jdk-21.0.12.1+1/Contents/"),
    },
    Pin {
        os: Some("macos"),
        arch: Some("aarch64"),
        url: "https://github.com/adoptium/temurin21-binaries/releases/download/jdk-21.0.12.1%2B1/OpenJDK21U-jdk_aarch64_mac_hotspot_21.0.12.1_1.tar.gz",
        sha256: "3623232f33a9c3baadf304480b2535f9a3cba8a58d42ecbb438ba267315d9998",
        format: ArchiveFormat::TarGz,
        strip_prefix: Some("jdk-21.0.12.1+1/Contents/"),
    },
];

const GHIDRA_SETUP: &str = "Set up Ghidra from Settings → Engines (Deep mode); it brings its own Java.";

const fn manual(
    id: &'static str,
    name: &'static str,
    needed_for: &'static str,
    exes: &'static [&'static str],
    exes_windows: &'static [&'static str],
) -> ExternalEngine {
    ExternalEngine { id, name, needed_for, exes, exes_windows, known_paths: NO_PATHS, known_roots: NO_ROOTS, path_setting: true, install: Install::Manual }
}

/// Every external engine. Ghidra first, then in the order of the Settings → Engines path list
/// (the `tool_paths!` list in the engine crate, which a test keeps identical to this order).
pub const ENGINES: &[ExternalEngine] = &[
    ExternalEngine {
        id: crate::ghidra::get::ID,
        name: "Ghidra",
        needed_for: "Deep mode: richer decompiled code",
        exes: &["analyzeHeadless"],
        exes_windows: &["analyzeHeadless.bat"],
        known_paths: GHIDRA_PATHS,
        known_roots: GHIDRA_ROOTS,
        path_setting: false,
        install: Install::Guided { pins: GHIDRA_PINS, how: GHIDRA_SETUP, folder: crate::ghidra::get::ID },
    },
    ExternalEngine {
        id: "adb",
        name: "Android platform tools (adb)",
        needed_for: "Android devices: apps, logs, screenshots",
        exes: &["adb"],
        exes_windows: &["adb.exe"],
        known_paths: NO_PATHS,
        known_roots: NO_ROOTS,
        path_setting: true,
        install: Install::Pinned(ADB_PINS),
    },
    ExternalEngine {
        id: "jadx",
        name: "JADX",
        needed_for: "Decompiling Android apps to Java (needs Java)",
        exes: &["jadx"],
        exes_windows: &["jadx.bat"],
        known_paths: NO_PATHS,
        known_roots: NO_ROOTS,
        path_setting: true,
        install: Install::Pinned(JADX_PINS),
    },
    ExternalEngine {
        id: "apktool",
        name: "Apktool",
        needed_for: "Decoding Android resources (needs Java)",
        exes: &["apktool"],
        exes_windows: &["apktool.bat"],
        known_paths: NO_PATHS,
        known_roots: NO_ROOTS,
        path_setting: true,
        install: Install::Pinned(APKTOOL_PINS),
    },
    ExternalEngine {
        id: "chromium",
        name: "a Chromium-based browser",
        needed_for: "Studying websites in a live browser",
        // Linux packages differ: Arch's Chrome is only google-chrome-stable, Debian's Brave only brave-browser (#841).
        exes: &[
            "chromium",
            "chromium-browser",
            "google-chrome",
            "google-chrome-stable",
            "chrome",
            "msedge",
            "microsoft-edge",
            "microsoft-edge-stable",
            "brave",
            "brave-browser",
            "brave-browser-stable",
        ],
        exes_windows: &["chrome.exe", "msedge.exe", "brave.exe"],
        known_paths: CHROMIUM_PATHS,
        known_roots: NO_ROOTS,
        path_setting: true,
        install: Install::Manual,
    },
    manual("frida", "Frida", "Tracing apps while they run", &["frida"], &["frida.exe"]),
    manual("gdb", "GDB", "Debugging native programs", &["gdb"], &["gdb.exe"]),
    manual("lldb", "LLDB", "Debugging Apple apps", &["lldb"], &["lldb.exe"]),
    manual("mitmdump", "mitmproxy (mitmdump)", "Recording an app's network traffic", &["mitmdump"], &["mitmdump.exe"]),
    manual("binwalk", "Binwalk", "Firmware carving (a second opinion)", &["binwalk"], &["binwalk.exe"]),
    manual("unblob", "Unblob", "Firmware unpacking (a second opinion)", &["unblob"], &[]),
    manual("ilspy", "ILSpy command line (ilspycmd)", ".NET decompiling (a second opinion)", &["ilspycmd"], &["ilspycmd.exe"]),
    ExternalEngine {
        id: "java",
        name: "Java runtime",
        needed_for: "Runs Ghidra, JADX and Apktool",
        exes: &["java"],
        exes_windows: &["java.exe"],
        known_paths: NO_PATHS,
        known_roots: NO_ROOTS,
        path_setting: true,
        install: Install::Guided { pins: JAVA_PINS, how: GHIDRA_SETUP, folder: crate::ghidra::get::JAVA_FOLDER },
    },
    manual("tshark", "Wireshark (tshark)", "Reading packet captures (a second opinion)", &["tshark"], &["tshark.exe"]),
    manual("objdump", "objdump (GNU binutils or LLVM)", "Disassembly (a second opinion)", &["objdump", "llvm-objdump"], &["objdump.exe", "llvm-objdump.exe"]),
    ExternalEngine {
        id: "rizin",
        name: "Rizin",
        needed_for: "Disassembly (a second opinion)",
        exes: &["rizin"],
        exes_windows: &["rizin.exe"],
        known_paths: NO_PATHS,
        known_roots: NO_ROOTS,
        path_setting: true,
        install: Install::Pinned(RIZIN_PINS),
    },
    manual("rtl433", "rtl_433", "Decoding radio recordings", &["rtl_433"], &["rtl_433.exe"]),
    ExternalEngine {
        id: "vineflower",
        name: "Vineflower",
        needed_for: "Decompiling Java classes and JARs (needs Java)",
        exes: &["vineflower"],
        exes_windows: &["vineflower.bat", "vineflower.cmd"],
        known_paths: NO_PATHS,
        known_roots: NO_ROOTS,
        path_setting: true,
        install: Install::Pinned(VINEFLOWER_PINS),
    },
    ExternalEngine {
        id: "go",
        name: "Go",
        needed_for: "Building projects written in Go",
        exes: &["go"],
        exes_windows: &["go.exe"],
        known_paths: GO_PATHS,
        known_roots: NO_ROOTS,
        path_setting: true,
        install: Install::Manual,
    },
    ExternalEngine {
        id: "blender",
        name: "Blender",
        needed_for: "Making and converting 3D models for games, for free",
        exes: &["blender"],
        exes_windows: &["blender.exe"],
        known_paths: NO_PATHS,
        known_roots: BLENDER_ROOTS,
        path_setting: true,
        install: Install::Manual,
    },
    ExternalEngine {
        id: "python",
        name: "Python",
        needed_for: "Building projects written in Python",
        exes: &["python3", "python"],
        exes_windows: &["python.exe", "py.exe"],
        known_paths: PYTHON_PATHS,
        known_roots: NO_ROOTS,
        path_setting: true,
        install: Install::Manual,
    },
    // This unofficial version: more languages to build with, and the programs a big game or
    // program is made with (models, pictures, sound, maps, versions). Found on PATH, in their
    // usual folders, or where winget put them; installed from Settings → Engines.
    tool("gcc", "C and C++ compiler (GCC)", "Building projects written in C or C++", &["gcc"], &["gcc.exe"], GCC_PATHS),
    tool("cmake", "CMake", "Building C and C++ projects with their libraries", &["cmake"], &["cmake.exe"], CMAKE_PATHS),
    tool("dotnet", ".NET SDK (C#)", "Building projects written in C#", &["dotnet"], &["dotnet.exe"], DOTNET_PATHS),
    tool("javac", "Java JDK", "Building projects written in Java", &["javac"], &["javac.exe"], JAVAC_PATHS),
    tool("node", "Node.js", "Building projects written in JavaScript, and web tools", &["node"], &["node.exe"], NODE_PATHS),
    tool("love", "LÖVE (Lua)", "Building games written in Lua", &["love"], &["love.exe"], LOVE_PATHS),
    tool("lua", "Lua", "Running Lua scripts and programs", &["lua", "lua54"], &["lua.exe", "lua54.exe"], LUA_PATHS),
    tool("git", "Git", "Keeping every version of a project", &["git"], &["git.exe"], GIT_PATHS),
    tool("gitlfs", "Git LFS", "Keeping big files (models, sounds) in a project's versions", &["git-lfs"], &["git-lfs.exe"], GITLFS_PATHS),
    tool("ninja", "Ninja", "Faster C and C++ builds", &["ninja"], &["ninja.exe"], NINJA_PATHS),
    tool("ffmpeg", "FFmpeg", "Converting and cutting video and sound", &["ffmpeg"], &["ffmpeg.exe"], FFMPEG_PATHS),
    tool("magick", "ImageMagick", "Resizing and converting pictures and textures", &["magick"], &["magick.exe"], NO_PATHS),
    tool("krita", "Krita", "Painting textures, sprites and concept art", &["krita"], &["krita.exe"], KRITA_PATHS),
    tool("gimp", "GIMP", "Editing pictures and textures", &["gimp"], &["gimp-3.0.exe", "gimp-3.exe", "gimp-2.10.exe", "gimp.exe"], GIMP_PATHS),
    tool("inkscape", "Inkscape", "Drawing icons, logos and vector art", &["inkscape"], &["inkscape.exe"], INKSCAPE_PATHS),
    tool("audacity", "Audacity", "Recording and editing sound effects", &["audacity"], &["audacity.exe"], AUDACITY_PATHS),
    tool("lmms", "LMMS", "Making music for games", &["lmms"], &["lmms.exe"], LMMS_PATHS),
    tool("tiled", "Tiled", "Drawing 2D game maps and levels", &["tiled"], &["tiled.exe"], TILED_PATHS),
    tool("meshlab", "MeshLab", "Cleaning, repairing and simplifying 3D meshes", &["meshlab"], &["meshlab.exe"], MESHLAB_PATHS),
    tool("blockbench", "Blockbench", "Making low-poly and voxel-style 3D models", &["blockbench"], &["blockbench.exe"], BLOCKBENCH_PATHS),
    tool("pixelorama", "Pixelorama", "Drawing pixel art and sprite animations", &["pixelorama"], &["pixelorama.exe"], NO_PATHS),
    tool("sevenzip", "7-Zip", "Packing and unpacking archives", &["7z", "7zz"], &["7z.exe"], SEVENZIP_PATHS),
    tool("openscad", "OpenSCAD", "Making 3D models from code (STL) for free", &["openscad"], &["openscad.exe"], NO_PATHS),
    tool("sox", "SoX", "Making and changing sound effects from the command line", &["sox"], &["sox.exe"], NO_PATHS),
    tool(
        "musescore",
        "MuseScore",
        "Writing music as sheet music and turning it into sound files",
        &["mscore", "musescore4", "musescore"],
        &["MuseScore4.exe", "MuseScore3.exe"],
        NO_PATHS,
    ),
    tool("synfig", "Synfig Studio", "Making and rendering 2D vector animations", &["synfig"], &["synfig.exe"], NO_PATHS),
    tool("ldtk", "LDtk", "Drawing 2D game levels, saved as JSON", &["ldtk"], &["LDtk.exe"], NO_PATHS),
    tool("graphviz", "Graphviz", "Drawing diagrams (screens, menus, trees) from text", &["dot"], &["dot.exe"], NO_PATHS),
    tool("pandoc", "Pandoc", "Turning text into manuals and help pages (PDF, Word, HTML)", &["pandoc"], &["pandoc.exe"], NO_PATHS),
    tool("handbrake", "HandBrake (command line)", "Shrinking and converting videos (trailers, cutscenes)", &["HandBrakeCLI"], &["HandBrakeCLI.exe"], NO_PATHS),
    // Found by a wide search for what professionals use to make apps, games and websites, each
    // usable from the command line (this unofficial version).
    tool("rust", "Rust (rustup)", "Building projects written in Rust, and Rust tools", &["cargo"], &["cargo.exe"], NO_PATHS),
    tool("zig", "Zig", "Compiling C, C++ and Zig for Windows, Linux and macOS", &["zig"], &["zig.exe"], NO_PATHS),
    tool("swift", "Swift", "Building projects written in Swift", &["swift"], &["swift.exe"], NO_PATHS),
    tool("dart", "Dart SDK", "Building projects written in Dart", &["dart"], &["dart.exe"], NO_PATHS),
    tool("flutter", "Flutter", "Apps for phones, desktop and web from one Dart project", &["flutter"], &["flutter.bat"], NO_PATHS),
    tool("kotlin", "Kotlin", "Building projects written in Kotlin", &["kotlinc"], &["kotlinc.bat"], NO_PATHS),
    tool("ruby", "Ruby", "Building projects written in Ruby", &["ruby"], &["ruby.exe"], NO_PATHS),
    tool("php", "PHP", "Building websites written in PHP", &["php"], &["php.exe"], NO_PATHS),
    tool("deno", "Deno", "Running and compiling JavaScript and TypeScript", &["deno"], &["deno.exe"], NO_PATHS),
    tool("bun", "Bun", "Fast JavaScript runtime, bundler and test runner", &["bun"], &["bun.exe"], NO_PATHS),
    tool("haxe", "Haxe", "Building games with Haxe (HaxeFlixel, Heaps)", &["haxe"], &["haxe.exe"], NO_PATHS),
    tool("perl", "Perl", "Running Perl scripts some builds need", &["perl"], &["perl.exe"], NO_PATHS),
    tool("msvc", "Visual Studio Build Tools (MSVC)", "Microsoft's C and C++ compiler for Windows", &["cl"], &["cl.exe"], NO_PATHS),
    tool("pnpm", "pnpm", "Installing JavaScript packages, fast", &["pnpm"], &["pnpm.exe"], NO_PATHS),
    tool("yarn", "Yarn", "Installing JavaScript packages", &["yarn"], &["yarn.cmd"], NO_PATHS),
    tool("uv", "uv", "Installing Python packages and versions, fast", &["uv"], &["uv.exe"], NO_PATHS),
    tool("gradle", "Gradle", "Building Java, Kotlin and Android projects", &["gradle"], &["gradle.bat"], NO_PATHS),
    tool("maven", "Maven", "Building Java projects with their libraries", &["mvn"], &["mvn.cmd"], NO_PATHS),
    tool("meson", "Meson", "Building C and C++ projects", &["meson"], &["meson.exe"], NO_PATHS),
    tool("xmake", "Xmake", "Building C and C++ projects with their libraries", &["xmake"], &["xmake.exe"], NO_PATHS),
    tool("conan", "Conan", "Getting C and C++ libraries", &["conan"], &["conan.exe"], NO_PATHS),
    tool("bazel", "Bazelisk (Bazel)", "Building very big projects", &["bazelisk"], &["bazelisk.exe"], NO_PATHS),
    tool("make", "GNU Make", "Running Makefiles", &["make"], &["make.exe"], NO_PATHS),
    tool("just", "just", "Running a project's commands (a task list)", &["just"], &["just.exe"], NO_PATHS),
    tool("task", "Task", "Running a project's commands (Taskfile)", &["task"], &["task.exe"], NO_PATHS),
    tool("ccache", "ccache", "Faster C and C++ rebuilds", &["ccache"], &["ccache.exe"], NO_PATHS),
    tool("sccache", "sccache", "Faster Rust and C++ rebuilds", &["sccache"], &["sccache.exe"], NO_PATHS),
    tool("nuget", "NuGet", "Getting .NET libraries", &["nuget"], &["nuget.exe"], NO_PATHS),
    tool("innosetup", "Inno Setup", "Making installers for Windows programs", &["iscc"], &["ISCC.exe"], NO_PATHS),
    tool("nsis", "NSIS", "Making installers for Windows programs", &["makensis"], &["makensis.exe"], NO_PATHS),
    tool("wix", "WiX Toolset", "Making MSI installers", &["wix"], &["wix.exe"], NO_PATHS),
    tool("velopack", "Velopack", "Installers with automatic updates", &["vpk"], &["vpk.exe"], NO_PATHS),
    tool("pyinstaller", "PyInstaller", "Turning a Python program into an .exe", &["pyinstaller"], &["pyinstaller.exe"], NO_PATHS),
    tool("nuitka", "Nuitka", "Compiling a Python program into a fast .exe", &["nuitka"], &["nuitka.cmd", "nuitka.exe"], NO_PATHS),
    tool("briefcase", "Briefcase", "Packaging Python apps for every system", &["briefcase"], &["briefcase.exe"], NO_PATHS),
    tool("nodepkg", "pkg (Node.js)", "Turning a Node.js program into an .exe", &["pkg"], &["pkg.cmd"], NO_PATHS),
    tool("electronbuilder", "electron-builder", "Packaging Electron apps", &["electron-builder"], &["electron-builder.cmd"], NO_PATHS),
    tool("tauri", "Tauri CLI", "Small desktop and phone apps with Rust and web pages", &["tauri"], &["tauri.cmd"], NO_PATHS),
    tool("winsdk", "Windows SDK", "Windows headers, signing (signtool) and app packages", &["signtool"], &["signtool.exe"], NO_PATHS),
    tool("winapp", "Windows App CLI", "Packaging Windows apps (MSIX)", &["winapp"], &["winapp.exe"], NO_PATHS),
    tool("msys2", "MSYS2", "A Unix shell and its packages on Windows", &["pacman"], &["pacman.exe"], NO_PATHS),
    tool("androidcli", "Android CLI", "Making and building Android apps from the command line", &["android"], &["android.exe"], NO_PATHS),
    tool("androidsdk", "Android SDK command-line tools", "Android SDK, emulator and NDK (sdkmanager)", &["sdkmanager"], &["sdkmanager.bat"], NO_PATHS),
    tool("eas", "EAS CLI (Expo)", "Building iPhone and Android apps in the cloud", &["eas"], &["eas.cmd"], NO_PATHS),
    tool("capacitor", "Capacitor CLI", "Turning a web app into a phone app", &["cap"], &["cap.cmd"], NO_PATHS),
    tool("codemagic", "Codemagic CLI tools", "Signing and publishing iPhone apps from Windows", &["app-store-connect"], &["app-store-connect.exe"], NO_PATHS),
    tool("scrcpy", "scrcpy", "Showing and recording an Android phone's screen", &["scrcpy"], &["scrcpy.exe"], NO_PATHS),
    tool("wsl", "WSL (Linux on Windows)", "Building and testing Linux programs on Windows", &["wsl"], &["wsl.exe"], NO_PATHS),
    tool("emsdk", "Emscripten", "Turning C and C++ into WebAssembly for the web", &["emcc"], &["emcc.bat"], NO_PATHS),
    tool("gdk", "Microsoft GDK (Xbox on PC)", "Games for Xbox on PC and Game Pass for PC", &["makepkg"], &["makepkg.exe"], NO_PATHS),
    tool("pix", "PIX", "Measuring DirectX 12 games' speed", &["pixtool"], &["pixtool.exe"], NO_PATHS),
    tool("devkitpro", "devkitPro", "Homebrew for Nintendo consoles (learning only)", &["aarch64-none-elf-gcc"], &["aarch64-none-elf-gcc.exe"], NO_PATHS),
    tool("ppsspp", "PPSSPP", "Testing PSP homebrew", &["ppsspp"], &["PPSSPPWindows64.exe"], NO_PATHS),
    tool("vita3k", "Vita3K", "Testing PS Vita homebrew", &["vita3k"], &["Vita3K.exe"], NO_PATHS),
    tool("pcsx2", "PCSX2", "Testing PS2 homebrew", &["pcsx2"], &["pcsx2-qt.exe"], NO_PATHS),
    tool("xemu", "xemu", "Testing original Xbox homebrew", &["xemu"], &["xemu.exe"], NO_PATHS),
    tool("cemu", "Cemu", "Testing Wii U homebrew", &["cemu"], &["Cemu.exe"], NO_PATHS),
    tool("renpy", "Ren'Py", "Making visual novels", &["renpy"], &["renpy.exe"], NO_PATHS),
    tool("tweego", "Tweego", "Making interactive stories (Twine) from text", &["tweego"], &["tweego.exe"], NO_PATHS),
    tool("monogame", "MonoGame content builder", "Building assets for MonoGame games (C#)", &["mgcb"], &["mgcb.exe"], NO_PATHS),
    tool("panda3d", "Panda3D", "Making 3D games in Python", &["ppython"], &["ppython.exe"], NO_PATHS),
    tool("solar2d", "Solar2D", "Making 2D games in Lua", &["solar2d"], &["Corona Simulator.exe"], NO_PATHS),
    tool("tic80", "TIC-80", "Making tiny retro games", &["tic80"], &["tic80.exe"], NO_PATHS),
    tool("gdtoolkit", "gdtoolkit (GDScript lint)", "Checking and formatting Godot scripts", &["gdlint"], &["gdlint.exe"], NO_PATHS),
    tool("steamcmd", "SteamCMD", "Uploading a game to Steam", &["steamcmd"], &["steamcmd.exe"], NO_PATHS),
    tool("butler", "butler (itch.io)", "Uploading a game to itch.io", &["butler"], &["butler.exe"], NO_PATHS),
    tool("tracy", "Tracy", "Measuring a game's speed frame by frame", &["tracy-capture"], &["tracy-capture.exe"], NO_PATHS),
    tool("renderdoc", "RenderDoc", "Finding graphics bugs, frame by frame", &["renderdoccmd"], &["renderdoccmd.exe"], NO_PATHS),
    tool("gettext", "gettext", "Translating a game or app into other languages", &["msgfmt"], &["msgfmt.exe"], NO_PATHS),
    tool("vulkansdk", "Vulkan SDK", "Compiling shaders (glslc, glslang, SPIRV-Cross)", &["glslc"], &["glslc.exe"], NO_PATHS),
    tool("dxc", "DirectX Shader Compiler", "Compiling HLSL shaders", &["dxc"], &["dxc.exe"], NO_PATHS),
    tool("slang", "Slang", "Writing shaders once for every graphics API", &["slangc"], &["slangc.exe"], NO_PATHS),
    tool("naga", "naga", "Translating shaders (WGSL, GLSL, SPIR-V)", &["naga"], &["naga.exe"], NO_PATHS),
    tool("freecad", "FreeCAD", "Exact 3D parts (CAD) made with Python", &["freecadcmd"], &["FreeCADCmd.exe"], NO_PATHS),
    tool("f3d", "F3D", "Pictures of 3D models, to check them", &["f3d"], &["f3d.exe"], NO_PATHS),
    tool("cloudcompare", "CloudCompare", "Working with 3D scans and point clouds", &["CloudCompare"], &["CloudCompare.exe"], NO_PATHS),
    tool("gltftransform", "glTF-Transform", "Shrinking and converting glTF 3D models", &["gltf-transform"], &["gltf-transform.cmd"], NO_PATHS),
    tool("gltfpack", "gltfpack", "Making glTF models smaller and faster", &["gltfpack"], &["gltfpack.cmd"], NO_PATHS),
    tool("gltfpipeline", "glTF Pipeline", "Compressing glTF models (Draco)", &["gltf-pipeline"], &["gltf-pipeline.cmd"], NO_PATHS),
    tool("obj2gltf", "obj2gltf", "Converting OBJ models to glTF", &["obj2gltf"], &["obj2gltf.cmd"], NO_PATHS),
    tool("gltfvalidator", "glTF Validator", "Checking glTF models for mistakes", &["gltf_validator"], &["gltf_validator.exe"], NO_PATHS),
    tool("assimp", "Assimp", "Converting between 40 kinds of 3D files", &["assimp"], &["assimp.exe"], NO_PATHS),
    tool("instantmeshes", "Instant Meshes", "Rebuilding a 3D model with clean squares", &["instant-meshes"], &["Instant Meshes.exe"], NO_PATHS),
    tool("colmap", "COLMAP", "3D models from photos (photogrammetry)", &["colmap"], &["colmap.exe"], NO_PATHS),
    tool("materialmaker", "Material Maker", "Making textures for 3D materials", &["material_maker"], &["material_maker.exe"], NO_PATHS),
    tool("vips", "libvips", "Fast picture resizing and converting, in bulk", &["vips"], &["vips.exe"], NO_PATHS),
    tool("resvg", "resvg", "Turning SVG drawings into exact pictures", &["resvg"], &["resvg.exe"], NO_PATHS),
    tool("texconv", "texconv (DirectXTex)", "Making DDS textures for games", &["texconv"], &["texconv.exe"], NO_PATHS),
    tool("pvrtex", "PVRTexTool", "Making textures for phones (ASTC, ETC)", &["PVRTexToolCLI"], &["PVRTexToolCLI.exe"], NO_PATHS),
    tool("ktx", "KTX-Software", "Making KTX2 and Basis textures for every device", &["toktx"], &["toktx.exe"], NO_PATHS),
    tool("texpacker", "free-tex-packer", "Packing sprites into one sheet", &["free-tex-packer-cli"], &["free-tex-packer-cli.cmd"], NO_PATHS),
    tool("libresprite", "LibreSprite", "Drawing and exporting pixel art animations", &["libresprite"], &["libresprite.exe"], NO_PATHS),
    tool("rembg", "rembg", "Removing a picture's background, offline", &["rembg"], &["rembg.exe"], NO_PATHS),
    tool("realesrgan", "Real-ESRGAN", "Making small pictures bigger with AI, offline", &["realesrgan-ncnn-vulkan"], &["realesrgan-ncnn-vulkan.exe"], NO_PATHS),
    tool("luminancehdr", "Luminance HDR", "Making HDR pictures and sky lighting", &["luminance-hdr-cli"], &["luminance-hdr-cli.exe"], NO_PATHS),
    tool("hugin", "Hugin", "Joining photos into panoramas", &["nona"], &["nona.exe"], NO_PATHS),
    tool("fontforge", "FontForge", "Making and changing fonts", &["fontforge"], &["fontforge.exe"], NO_PATHS),
    tool("msdfatlas", "msdf-atlas-gen", "Making sharp font textures for games", &["msdf-atlas-gen"], &["msdf-atlas-gen.exe"], NO_PATHS),
    tool("chuck", "ChucK", "Making music and sounds with code", &["chuck"], &["chuck.exe"], NO_PATHS),
    tool("supercollider", "SuperCollider", "Making sounds and music with code", &["sclang"], &["sclang.exe"], NO_PATHS),
    tool("furnace", "Furnace", "Making retro (chiptune) music", &["furnace"], &["furnace.exe"], NO_PATHS),
    tool("lilypond", "LilyPond", "Writing sheet music as text", &["lilypond"], &["lilypond.exe"], NO_PATHS),
    tool("fluidsynth", "FluidSynth", "Turning MIDI music into sound files", &["fluidsynth"], &["fluidsynth.exe"], NO_PATHS),
    tool("csound", "Csound", "Making sounds with code", &["csound"], &["csound.exe"], NO_PATHS),
    tool("piper", "Piper", "Offline voices that read text aloud", &["piper"], &["piper.exe"], NO_PATHS),
    tool("espeak", "eSpeak NG", "Simple offline voices in many languages", &["espeak-ng"], &["espeak-ng.exe"], NO_PATHS),
    tool("demucs", "Demucs", "Splitting a song into voice and instruments", &["demucs"], &["demucs.exe"], NO_PATHS),
    tool("whisper", "Whisper (faster-whisper)", "Writing subtitles from speech", &["whisper-ctranslate2"], &["whisper-ctranslate2.exe"], NO_PATHS),
    tool("opus", "Opus tools", "Small, good-quality sound files (Opus)", &["opusenc"], &["opusenc.exe"], NO_PATHS),
    tool("flac", "FLAC", "Lossless sound files", &["flac"], &["flac.exe"], NO_PATHS),
    tool("lame", "LAME", "Making MP3 files", &["lame"], &["lame.exe"], NO_PATHS),
    tool("manim", "Manim", "Animations and explainer videos made with code", &["manim"], &["manim.exe"], NO_PATHS),
    tool("shotcut", "Shotcut (melt)", "Editing videos from a script", &["melt"], &["melt.exe"], NO_PATHS),
    tool("autoeditor", "auto-editor", "Cutting silences out of videos", &["auto-editor"], &["auto-editor.exe"], NO_PATHS),
    tool("revideo", "Revideo", "Videos made with TypeScript code", &["revideo"], &["revideo.cmd"], NO_PATHS),
    tool("gifski", "gifski", "Making high-quality GIFs", &["gifski"], &["gifski.exe"], NO_PATHS),
    tool("obs", "OBS Studio", "Recording the screen and gameplay", &["obs"], &["obs64.exe"], NO_PATHS),
    tool("typst", "Typst", "Making PDFs and printed documents from text", &["typst"], &["typst.exe"], NO_PATHS),
    tool("marp", "Marp", "Making slide presentations from text", &["marp"], &["marp.cmd"], NO_PATHS),
    tool("mermaid", "Mermaid CLI", "Drawing diagrams from text", &["mmdc"], &["mmdc.cmd"], NO_PATHS),
    tool("d2", "D2", "Drawing diagrams from text", &["d2"], &["d2.exe"], NO_PATHS),
    tool("libreoffice", "LibreOffice", "Making and converting Word, Excel and PowerPoint files", &["soffice"], &["soffice.exe"], NO_PATHS),
    tool("miktex", "MiKTeX (LaTeX)", "Making PDFs with formulas (LaTeX)", &["pdflatex"], &["pdflatex.exe"], NO_PATHS),
    tool("mutool", "MuPDF (mutool)", "Reading, joining and changing PDFs", &["mutool"], &["mutool.exe"], NO_PATHS),
    tool("doxygen", "Doxygen", "Documentation for C and C++ code", &["doxygen"], &["doxygen.exe"], NO_PATHS),
    tool("mdbook", "mdBook", "Making a book or manual from Markdown", &["mdbook"], &["mdbook.exe"], NO_PATHS),
    tool("mkdocs", "MkDocs", "Making a documentation website", &["mkdocs"], &["mkdocs.exe"], NO_PATHS),
    tool("fonttools", "fontTools", "Shrinking fonts for games and websites", &["pyftsubset"], &["pyftsubset.exe"], NO_PATHS),
    tool("zstd", "Zstandard", "Fast, small archives for game files", &["zstd"], &["zstd.exe"], NO_PATHS),
    tool("brotli", "Brotli", "Compressing web files", &["brotli"], &["brotli.exe"], NO_PATHS),
    tool("xz", "XZ Utils", "Very small archives (xz)", &["xz"], &["xz.exe"], NO_PATHS),
    tool("upx", "UPX", "Making program files smaller (some antivirus programs flag the result)", &["upx"], &["upx.exe"], NO_PATHS),
    tool("oxipng", "Oxipng", "Making PNG pictures smaller without losing quality", &["oxipng"], &["oxipng.exe"], NO_PATHS),
    tool("ect", "Efficient Compression Tool", "Making PNG, JPEG and ZIP files as small as possible", &["ect"], &["ect.exe"], NO_PATHS),
    tool("jpegturbo", "libjpeg-turbo", "Making and shrinking JPEG pictures", &["jpegtran"], &["jpegtran.exe"], NO_PATHS),
    tool("jpegoptim", "jpegoptim", "Making JPEG pictures smaller", &["jpegoptim"], &["jpegoptim.exe"], NO_PATHS),
    tool("webp", "WebP tools", "Making WebP pictures for the web", &["cwebp"], &["cwebp.exe"], NO_PATHS),
    tool("jxl", "JPEG XL tools", "Making JPEG XL pictures", &["cjxl"], &["cjxl.exe"], NO_PATHS),
    tool("svgo", "SVGO", "Making SVG drawings smaller", &["svgo"], &["svgo.cmd"], NO_PATHS),
    tool("esbuild", "esbuild", "Bundling and shrinking JavaScript and CSS", &["esbuild"], &["esbuild.cmd"], NO_PATHS),
    tool("terser", "Terser", "Shrinking JavaScript", &["terser"], &["terser.cmd"], NO_PATHS),
    tool("lightningcss", "Lightning CSS", "Shrinking and modernising CSS", &["lightningcss"], &["lightningcss.cmd"], NO_PATHS),
    tool("gh", "GitHub CLI", "Working with GitHub (code, releases, automatic builds)", &["gh"], &["gh.exe"], NO_PATHS),
    tool("glab", "GitLab CLI", "Working with GitLab", &["glab"], &["glab.exe"], NO_PATHS),
    tool("delta", "delta", "Easy-to-read code changes", &["delta"], &["delta.exe"], NO_PATHS),
    tool("ripgrep", "ripgrep", "Searching code, fast", &["rg"], &["rg.exe"], NO_PATHS),
    tool("fd", "fd", "Finding files, fast", &["fd"], &["fd.exe"], NO_PATHS),
    tool("jq", "jq", "Reading and changing JSON", &["jq"], &["jq.exe"], NO_PATHS),
    tool("yq", "yq", "Reading and changing YAML, TOML and XML", &["yq"], &["yq.exe"], NO_PATHS),
    tool("xh", "xh", "Trying web APIs", &["xh"], &["xh.exe"], NO_PATHS),
    tool("bruno", "Bruno CLI", "Running saved API tests", &["bru"], &["bru.cmd"], NO_PATHS),
    tool("playwright", "Playwright", "Testing websites in real browsers", &["playwright"], &["playwright.cmd"], NO_PATHS),
    tool("k6", "k6", "Testing how much traffic a server can take", &["k6"], &["k6.exe"], NO_PATHS),
    tool("hyperfine", "hyperfine", "Measuring how fast a command is", &["hyperfine"], &["hyperfine.exe"], NO_PATHS),
    tool("shellcheck", "ShellCheck", "Finding mistakes in shell scripts", &["shellcheck"], &["shellcheck.exe"], NO_PATHS),
    tool("hadolint", "hadolint", "Finding mistakes in Dockerfiles", &["hadolint"], &["hadolint.exe"], NO_PATHS),
    tool("prettier", "Prettier", "Tidying web code (JS, CSS, HTML, Markdown)", &["prettier"], &["prettier.cmd"], NO_PATHS),
    tool("eslint", "ESLint", "Finding mistakes in JavaScript", &["eslint"], &["eslint.cmd"], NO_PATHS),
    tool("ruff", "Ruff", "Finding mistakes in and tidying Python", &["ruff"], &["ruff.exe"], NO_PATHS),
    tool("clang", "LLVM (clang, clang-format, clang-tidy)", "C and C++ compiler, tidying and checks", &["clang-format"], &["clang-format.exe"], NO_PATHS),
    tool("vscode", "Visual Studio Code", "Opening the code to read it yourself", &["code"], &["code.cmd"], NO_PATHS),
    tool("age", "age", "Encrypting files", &["age"], &["age.exe"], NO_PATHS),
    tool("sops", "SOPS", "Keeping passwords and keys encrypted in a project", &["sops"], &["sops.exe"], NO_PATHS),
    tool("gpg", "GnuPG", "Signing and encrypting files", &["gpg"], &["gpg.exe"], NO_PATHS),
    tool("gitcrypt", "git-crypt", "Encrypting secret files inside Git", &["git-crypt"], &["git-crypt.exe"], NO_PATHS),
    tool("gitleaks", "Gitleaks", "Finding passwords and keys left in code", &["gitleaks"], &["gitleaks.exe"], NO_PATHS),
    tool("detectsecrets", "detect-secrets", "Stopping passwords from being saved in code", &["detect-secrets"], &["detect-secrets.exe"], NO_PATHS),
    tool("trivy", "Trivy", "Finding known security holes in a project", &["trivy"], &["trivy.exe"], NO_PATHS),
    tool("osvscanner", "OSV-Scanner", "Finding libraries with known security holes", &["osv-scanner"], &["osv-scanner.exe"], NO_PATHS),
    tool("grype", "Grype", "Finding known security holes in programs and images", &["grype"], &["grype.exe"], NO_PATHS),
    tool("syft", "Syft", "Listing everything a program contains (SBOM)", &["syft"], &["syft.exe"], NO_PATHS),
    tool("pipaudit", "pip-audit", "Finding Python libraries with security holes", &["pip-audit"], &["pip-audit.exe"], NO_PATHS),
    tool("cargoaudit", "cargo-audit", "Finding Rust libraries with security holes", &["cargo-audit"], &["cargo-audit.exe"], NO_PATHS),
    tool("cargodeny", "cargo-deny", "Checking Rust libraries' licences and holes", &["cargo-deny"], &["cargo-deny.exe"], NO_PATHS),
    tool("osslsigncode", "osslsigncode", "Signing Windows programs", &["osslsigncode"], &["osslsigncode.exe"], NO_PATHS),
    tool("openssl", "OpenSSL", "Certificates, keys and encryption", &["openssl"], &["openssl.exe"], NO_PATHS),
    tool("mkcert", "mkcert", "Trusted HTTPS on your own computer", &["mkcert"], &["mkcert.exe"], NO_PATHS),
    tool("jsobfuscator", "javascript-obfuscator", "Hiding how JavaScript code works", &["javascript-obfuscator"], &["javascript-obfuscator.cmd"], NO_PATHS),
    tool("pyarmor", "PyArmor", "Hiding how Python code works", &["pyarmor"], &["pyarmor.exe"], NO_PATHS),
    tool("obfuscar", "Obfuscar", "Hiding how .NET (C#) code works", &["obfuscar-console"], &["obfuscar.console.exe"], NO_PATHS),
    tool("zap", "ZAP", "Testing a website for security holes", &["zap"], &["zap.bat"], NO_PATHS),
    tool("trufflehog", "TruffleHog", "Finding passwords and keys left in code and history", &["trufflehog"], &["trufflehog.exe"], NO_PATHS),
    tool("sqlite", "SQLite", "A small database in one file", &["sqlite3"], &["sqlite3.exe"], NO_PATHS),
    tool("duckdb", "DuckDB", "Fast questions over data files (CSV, Parquet)", &["duckdb"], &["duckdb.exe"], NO_PATHS),
    tool("postgres", "PostgreSQL", "A full database server", &["psql"], &["psql.exe"], NO_PATHS),
    tool("mariadb", "MariaDB", "A MySQL-compatible database server", &["mariadb"], &["mariadb.exe"], NO_PATHS),
    tool("memurai", "Memurai", "A Redis-compatible cache", &["memurai-cli"], &["memurai-cli.exe"], NO_PATHS),
    tool("mongosh", "MongoDB Shell", "Working with MongoDB databases", &["mongosh"], &["mongosh.exe"], NO_PATHS),
    tool("docker", "Docker", "Running programs in containers", &["docker"], &["docker.exe"], NO_PATHS),
    tool("podman", "Podman", "Running programs in containers (free)", &["podman"], &["podman.exe"], NO_PATHS),
    tool("kubectl", "kubectl", "Running programs on Kubernetes", &["kubectl"], &["kubectl.exe"], NO_PATHS),
    tool("helm", "Helm", "Installing programs on Kubernetes", &["helm"], &["helm.exe"], NO_PATHS),
    tool("tofu", "OpenTofu", "Setting up servers from text files", &["tofu"], &["tofu.exe"], NO_PATHS),
    tool("awscli", "AWS CLI", "Working with Amazon Web Services", &["aws"], &["aws.exe"], NO_PATHS),
    tool("azcli", "Azure CLI", "Working with Microsoft Azure", &["az"], &["az.cmd"], NO_PATHS),
    tool("gcloud", "Google Cloud CLI", "Working with Google Cloud", &["gcloud"], &["gcloud.cmd"], NO_PATHS),
    tool("wrangler", "Wrangler (Cloudflare)", "Publishing websites and servers on Cloudflare", &["wrangler"], &["wrangler.cmd"], NO_PATHS),
    tool("vercel", "Vercel CLI", "Publishing websites on Vercel", &["vercel"], &["vercel.cmd"], NO_PATHS),
    tool("netlify", "Netlify CLI", "Publishing websites on Netlify", &["netlify"], &["netlify.cmd"], NO_PATHS),
    tool("firebase", "Firebase CLI", "Publishing apps on Firebase", &["firebase"], &["firebase.cmd"], NO_PATHS),
    tool("cloudflared", "cloudflared", "Showing a project on your computer to the internet", &["cloudflared"], &["cloudflared.exe"], NO_PATHS),
];

/// An engine found in its usual folders (this unofficial version's extra tools).
const fn tool(
    id: &'static str,
    name: &'static str,
    needed_for: &'static str,
    exes: &'static [&'static str],
    exes_windows: &'static [&'static str],
    known_paths: &'static [KnownPath],
) -> ExternalEngine {
    ExternalEngine { id, name, needed_for, exes, exes_windows, known_paths, known_roots: NO_ROOTS, path_setting: true, install: Install::Manual }
}

const fn win_dir(dir: &'static str, rel: &'static str) -> KnownPath {
    KnownPath { os: "windows", base: Base::Dir(dir), rel }
}

const GCC_PATHS: &[KnownPath] = &[
    win_dir("C:/msys64", "ucrt64/bin/gcc.exe"),
    win_dir("C:/msys64", "mingw64/bin/gcc.exe"),
    win_dir("C:/mingw64", "bin/gcc.exe"),
    mac(Base::Dir("/opt/homebrew"), "bin/gcc"),
    linux("/usr", "bin/gcc"),
];
const CMAKE_PATHS: &[KnownPath] = &[
    win("ProgramFiles", "CMake/bin/cmake.exe"),
    mac(Base::Dir("/Applications"), "CMake.app/Contents/bin/cmake"),
    mac(Base::Dir("/opt/homebrew"), "bin/cmake"),
    linux("/usr", "bin/cmake"),
];
const DOTNET_PATHS: &[KnownPath] =
    &[win("ProgramFiles", "dotnet/dotnet.exe"), mac(Base::Dir("/usr/local/share/dotnet"), "dotnet"), linux("/usr", "bin/dotnet"), linux_home(".dotnet/dotnet")];
const JAVAC_PATHS: &[KnownPath] = &[mac(Base::Dir("/opt/homebrew"), "opt/openjdk/bin/javac"), linux("/usr", "bin/javac")];
const NODE_PATHS: &[KnownPath] =
    &[win("ProgramFiles", "nodejs/node.exe"), mac(Base::Dir("/opt/homebrew"), "bin/node"), mac(Base::Dir("/usr/local"), "bin/node"), linux("/usr", "bin/node")];
const LOVE_PATHS: &[KnownPath] =
    &[win("ProgramFiles", "LOVE/love.exe"), mac(Base::Dir("/Applications"), "love.app/Contents/MacOS/love"), linux("/usr", "bin/love")];
const LUA_PATHS: &[KnownPath] = &[
    win("ProgramFiles", "Lua/bin/lua.exe"),
    win("ProgramFiles(x86)", "Lua/bin/lua.exe"),
    mac(Base::Dir("/opt/homebrew"), "bin/lua"),
    linux("/usr", "bin/lua"),
];
const GIT_PATHS: &[KnownPath] = &[win("ProgramFiles", "Git/cmd/git.exe"), mac(Base::Dir("/opt/homebrew"), "bin/git"), linux("/usr", "bin/git")];
const GITLFS_PATHS: &[KnownPath] = &[
    win("ProgramFiles", "Git LFS/git-lfs.exe"),
    win("ProgramFiles", "Git/mingw64/bin/git-lfs.exe"),
    mac(Base::Dir("/opt/homebrew"), "bin/git-lfs"),
    linux("/usr", "bin/git-lfs"),
];
const NINJA_PATHS: &[KnownPath] = &[mac(Base::Dir("/opt/homebrew"), "bin/ninja"), linux("/usr", "bin/ninja")];
const FFMPEG_PATHS: &[KnownPath] = &[mac(Base::Dir("/opt/homebrew"), "bin/ffmpeg"), linux("/usr", "bin/ffmpeg")];
const KRITA_PATHS: &[KnownPath] =
    &[win("ProgramFiles", "Krita (x64)/bin/krita.exe"), mac(Base::Dir("/Applications"), "krita.app/Contents/MacOS/krita"), linux("/usr", "bin/krita")];
const GIMP_PATHS: &[KnownPath] = &[
    win("ProgramFiles", "GIMP 3/bin/gimp-3.0.exe"),
    win("ProgramFiles", "GIMP 3/bin/gimp-3.exe"),
    win("ProgramFiles", "GIMP 2/bin/gimp-2.10.exe"),
    mac(Base::Dir("/Applications"), "GIMP.app/Contents/MacOS/gimp"),
    linux("/usr", "bin/gimp"),
];
const INKSCAPE_PATHS: &[KnownPath] =
    &[win("ProgramFiles", "Inkscape/bin/inkscape.exe"), mac(Base::Dir("/Applications"), "Inkscape.app/Contents/MacOS/inkscape"), linux("/usr", "bin/inkscape")];
const AUDACITY_PATHS: &[KnownPath] =
    &[win("ProgramFiles", "Audacity/Audacity.exe"), mac(Base::Dir("/Applications"), "Audacity.app/Contents/MacOS/Audacity"), linux("/usr", "bin/audacity")];
const LMMS_PATHS: &[KnownPath] = &[win("ProgramFiles", "LMMS/lmms.exe"), linux("/usr", "bin/lmms")];
const TILED_PATHS: &[KnownPath] =
    &[win("ProgramFiles", "Tiled/tiled.exe"), mac(Base::Dir("/Applications"), "Tiled.app/Contents/MacOS/Tiled"), linux("/usr", "bin/tiled")];
const MESHLAB_PATHS: &[KnownPath] =
    &[win("ProgramFiles", "VCG/MeshLab/meshlab.exe"), mac(Base::Dir("/Applications"), "MeshLab.app/Contents/MacOS/MeshLab"), linux("/usr", "bin/meshlab")];
const BLOCKBENCH_PATHS: &[KnownPath] = &[
    win("LOCALAPPDATA", "Programs/Blockbench/Blockbench.exe"),
    win("ProgramFiles", "Blockbench/Blockbench.exe"),
    mac(Base::Dir("/Applications"), "Blockbench.app/Contents/MacOS/Blockbench"),
];
const SEVENZIP_PATHS: &[KnownPath] = &[win("ProgramFiles", "7-Zip/7z.exe"), mac(Base::Dir("/opt/homebrew"), "bin/7zz"), linux("/usr", "bin/7z")];

/// Blender's installer folder holds a versioned folder (`Blender 4.5`) with blender.exe in it.
const BLENDER_ROOTS: &[KnownRoot] = &[
    root("windows", Base::Env("ProgramFiles"), "Blender Foundation", 1),
    root("windows", Base::Env("LOCALAPPDATA"), "Programs/Blender Foundation", 1),
    root("macos", Base::Dir("/Applications"), "Blender.app/Contents/MacOS", 0),
];

/// The `py` launcher python.org's installer adds (the versioned folders beside it are found by
/// the game inventory).
const PYTHON_PATHS: &[KnownPath] = &[
    win("LOCALAPPDATA", "Programs/Python/Launcher/py.exe"),
    win("WINDIR", "py.exe"),
    mac(Base::Dir("/opt/homebrew"), "bin/python3"),
    mac(Base::Dir("/usr/local"), "bin/python3"),
    linux("/usr", "bin/python3"),
];

/// Where Go's own installers put it when it isn't on PATH (a terminal opened before the install).
const GO_PATHS: &[KnownPath] = &[
    win("ProgramFiles", "Go/bin/go.exe"),
    win("USERPROFILE", "sdk/go/bin/go.exe"),
    mac(Base::Dir("/usr/local/go"), "bin/go"),
    mac(Base::Dir("/opt/homebrew"), "bin/go"),
    linux("/usr/local/go", "bin/go"),
    linux_home("go/bin/go"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn ids_are_unique_and_well_formed() {
        let mut seen = HashSet::new();
        for e in ENGINES {
            assert!(seen.insert(e.id), "duplicate engine id {}", e.id);
            assert!(!e.id.is_empty() && e.id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()), "bad id {}", e.id);
            assert!(!e.name.is_empty() && !e.needed_for.is_empty(), "{} needs a name and a purpose", e.id);
            assert!(!e.exes.is_empty() || !e.exes_windows.is_empty(), "{} has no executables", e.id);
            assert!(e.exes_windows.iter().all(|x| x.ends_with(".exe") || x.ends_with(".bat") || x.ends_with(".cmd")), "{}", e.id);
            assert!(e.exes.iter().all(|x| !x.contains('.')), "{}: unix names have no extension", e.id);
        }
        // Ghidra's folder is its own setting; every other engine has a path override.
        assert!(ENGINES.iter().all(|e| e.path_setting == (e.id != "ghidra")));
    }

    /// An install replaces its engine's store folder whole, so two engines sharing one (an engine
    /// named `jdk`, say, beside the Java in `jdk`) would delete each other's files.
    #[test]
    fn each_engine_has_its_own_store_folder() {
        let mut seen = HashSet::new();
        for e in ENGINES {
            assert!(seen.insert(e.store_folder()), "{} shares the store folder {}", e.id, e.store_folder());
        }
        assert_eq!(crate::engine("java").map(ExternalEngine::store_folder), Some(crate::ghidra::get::JAVA_FOLDER));
    }

    #[test]
    fn every_pin_is_versioned_https_with_a_sha256() {
        for e in ENGINES {
            if let Install::Pinned(p) | Install::Guided { pins: p, .. } = e.install {
                assert!(!p.is_empty(), "{} is managed but has no pins", e.id);
            }
            for p in e.pins() {
                assert!(p.url.starts_with("https://"), "{}: {}", e.id, p.url);
                assert!(!p.url.contains("latest"), "{}: moving link {}", e.id, p.url);
                assert_eq!(p.sha256.len(), 64, "{}: {}", e.id, p.url);
                assert!(p.sha256.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)), "{}: sha256 must be lowercase hex", e.id);
                assert!(p.os.is_none_or(|o| ["linux", "macos", "windows"].contains(&o)), "{}", e.id);
                assert!(p.arch.is_none_or(|a| ["x86_64", "aarch64"].contains(&a)), "{}", e.id);
            }
        }
    }

    #[test]
    fn a_single_file_pin_installs_and_is_found_by_its_name() {
        let vf = ENGINES.iter().find(|e| e.id == "vineflower").unwrap();
        let pin = vf.host_pin().unwrap();
        assert_eq!(pin.format, ArchiveFormat::File { name: "vineflower.jar" });
        let store = tempfile::tempdir().unwrap();
        let dir = store.path().join("vineflower");
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(crate::install::unpack(b"PK jar bytes", pin.format, &dir, None, None, &|_| {}).unwrap(), 1);
        assert_eq!(std::fs::read(dir.join("vineflower.jar")).unwrap(), b"PK jar bytes");
        assert!(crate::install::unpack(b"x", ArchiveFormat::File { name: "../evil.jar" }, &dir, None, None, &|_| {}).is_err());
        struct None_;
        impl crate::ToolPathLookup for None_ {
            fn override_for(&self, _: &str) -> Option<std::path::PathBuf> {
                None
            }
        }
        assert_eq!(crate::locate("vineflower", &None_, store.path()), Some(dir.join("vineflower.jar")));
    }

    #[test]
    fn pins_pick_the_host() {
        let adb = ENGINES.iter().find(|e| e.id == "adb").unwrap();
        for os in ["linux", "macos", "windows"] {
            assert!(adb.pin_for(os, "x86_64").is_some_and(|p| p.os == Some(os)));
        }
        assert!(adb.pin_for("freebsd", "x86_64").is_none());
        let java = ENGINES.iter().find(|e| e.id == "java").unwrap();
        assert!(java.pin_for("windows", "x86_64").is_some());
        assert!(java.pin_for("windows", "aarch64").is_none());
        let jadx = ENGINES.iter().find(|e| e.id == "jadx").unwrap();
        assert!(jadx.pin_for("freebsd", "riscv64").is_some());
        assert!(ENGINES.iter().find(|e| e.id == "gdb").unwrap().host_pin().is_none());
    }
}
