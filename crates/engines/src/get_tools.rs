//! Getting the external engines with winget, Windows' own installer, and finding what winget put
//! where PATH doesn't reach yet (this unofficial version).
//!
//! A program installed while Craft Anything is open isn't on its PATH until it restarts, and some
//! winget packages are only unpacked under `%LOCALAPPDATA%\Microsoft\WinGet\Packages`. Both are
//! looked for here, so an install is seen at once.

use std::path::{Path, PathBuf};

/// How an engine is got on each computer: its winget package (Windows) and its download page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Getting {
    /// Engine id in [`crate::ENGINES`].
    pub id: &'static str,
    /// The winget package id, checked with `winget show` when this list was made.
    pub winget: Option<&'static str>,
    /// More winget packages installed with it (CMake beside the C and C++ compiler).
    pub with: &'static [&'static str],
    /// The official download page, for other systems or a computer without winget.
    pub page: &'static str,
    /// Shown in Settings → Engines itself; the rest are in its advanced options.
    pub essential: bool,
    /// Its Python package, installed with pip into a folder of its own when winget can't
    /// (`%LOCALAPPDATA%\Programs\<id>`), so its libraries never clash with other Python programs.
    pub pip: Option<&'static str>,
    /// Its .NET tool package, installed with `dotnet tool` into a folder of its own
    /// (`%LOCALAPPDATA%\Programs\<package>`) when the .NET SDK is here.
    pub dotnet_tool: Option<&'static str>,
}

const fn g(id: &'static str, winget: &'static str, page: &'static str, essential: bool) -> Getting {
    Getting { id, winget: Some(winget), with: &[], page, essential, pip: None, dotnet_tool: None }
}

/// A program got only from Python's pip.
const fn py(id: &'static str, pip: &'static str, page: &'static str) -> Getting {
    Getting { id, winget: None, with: &[], page, essential: false, pip: Some(pip), dotnet_tool: None }
}

/// A program with no install that works here: its page opens instead.
const fn page(id: &'static str, page: &'static str) -> Getting {
    Getting { id, winget: None, with: &[], page, essential: false, pip: None, dotnet_tool: None }
}

/// Every engine with a way to get it here (engines with their own setup, like Ghidra and its
/// Java, or that install from Craft Anything's own pins, aren't listed).
pub const GETTING: &[Getting] = &[
    Getting {
        id: "gcc",
        winget: Some("BrechtSanders.WinLibs.POSIX.UCRT"),
        with: &["Kitware.CMake"],
        page: "https://winlibs.com/",
        essential: true,
        pip: None,
        dotnet_tool: None,
    },
    g("cmake", "Kitware.CMake", "https://cmake.org/download/", true),
    g("dotnet", "Microsoft.DotNet.SDK.10", "https://dotnet.microsoft.com/download", true),
    g("javac", "EclipseAdoptium.Temurin.21.JDK", "https://adoptium.net/", true),
    g("node", "OpenJS.NodeJS.LTS", "https://nodejs.org/", true),
    g("love", "Love2d.Love2d", "https://love2d.org/", true),
    g("lua", "DEVCOM.Lua", "https://www.lua.org/download.html", false),
    g("go", "GoLang.Go", "https://go.dev/dl/", true),
    g("python", "Python.Python.3.13", "https://www.python.org/downloads/", true),
    g("blender", "BlenderFoundation.Blender", "https://www.blender.org/download/", true),
    g("git", "Git.Git", "https://git-scm.com/downloads", false),
    g("gitlfs", "GitHub.GitLFS", "https://git-lfs.com/", false),
    g("ninja", "Ninja-build.Ninja", "https://ninja-build.org/", false),
    g("ffmpeg", "Gyan.FFmpeg", "https://ffmpeg.org/download.html", false),
    g("magick", "ImageMagick.ImageMagick", "https://imagemagick.org/script/download.php", false),
    g("krita", "KDE.Krita", "https://krita.org/en/download/", false),
    g("gimp", "GIMP.GIMP.3", "https://www.gimp.org/downloads/", false),
    g("inkscape", "Inkscape.Inkscape", "https://inkscape.org/release/", false),
    g("audacity", "Audacity.Audacity", "https://www.audacityteam.org/download/", false),
    g("lmms", "LMMS.LMMS", "https://lmms.io/download", false),
    g("tiled", "Tiled.Tiled", "https://www.mapeditor.org/", false),
    g("meshlab", "CNRISTI.MeshLab", "https://www.meshlab.net/#download", false),
    g("blockbench", "JannisX11.Blockbench", "https://www.blockbench.net/downloads", false),
    g("pixelorama", "OramaInteractive.Pixelorama", "https://orama-interactive.itch.io/pixelorama", false),
    g("sevenzip", "7zip.7zip", "https://www.7-zip.org/download.html", false),
    g("chromium", "Hibbiki.Chromium", "https://www.chromium.org/getting-involved/download-chromium/", false),
    g("openscad", "OpenSCAD.OpenSCAD", "https://openscad.org/downloads.html", false),
    g("sox", "ChrisBagwell.SoX", "https://sourceforge.net/projects/sox/files/sox/", false),
    g("musescore", "Musescore.Musescore", "https://musescore.org/download", false),
    g("synfig", "Synfig.SynfigStudio", "https://www.synfig.org/download-stable/", false),
    g("ldtk", "deepnight.LDtk", "https://ldtk.io/download/", false),
    g("graphviz", "Graphviz.Graphviz", "https://graphviz.org/download/", false),
    g("pandoc", "JohnMacFarlane.Pandoc", "https://pandoc.org/installing.html", false),
    g("handbrake", "HandBrake.HandBrake.CLI", "https://handbrake.fr/downloads2.php", false),
    Getting {
        id: "mitmdump",
        winget: Some("mitmproxy.mitmproxy"),
        with: &[],
        page: "https://mitmproxy.org/",
        essential: false,
        pip: Some("mitmproxy"),
        dotnet_tool: None,
    },
    // The command line, a .NET tool: winget's ILSpy is the windowed app only.
    Getting {
        id: "ilspy",
        winget: None,
        with: &[],
        page: "https://github.com/icsharpcode/ILSpy/releases",
        essential: false,
        pip: None,
        dotnet_tool: Some("ilspycmd"),
    },
    g("tshark", "WiresharkFoundation.Wireshark", "https://www.wireshark.org/download.html", false),
    // The debugger and objdump come with the same GCC tools as the C and C++ compiler.
    g("gdb", "BrechtSanders.WinLibs.POSIX.UCRT", "https://winlibs.com/", false),
    g("objdump", "BrechtSanders.WinLibs.POSIX.UCRT", "https://winlibs.com/", false),
    g("lldb", "LLVM.LLVM", "https://github.com/llvm/llvm-project/releases", false),
    g("rtl433", "BenjaminLarsson.Rtl_433", "https://github.com/merbanan/rtl_433/releases", false),
    // Not in winget: Python's pip, each in a folder of its own.
    py("frida", "frida-tools", "https://frida.re/docs/installation/"),
    // pip's binwalk is an old, broken release and unblob needs a library that only builds on Linux
    // and macOS: their pages say how to get them.
    page("binwalk", "https://github.com/ReFirmLabs/binwalk"),
    page("unblob", "https://unblob.org/"),
];

/// How to get the engine `id`, if it's listed.
pub fn getting(id: &str) -> Option<&'static Getting> {
    GETTING.iter().find(|g| g.id == id)
}

/// Folders where an install keeps its program a level or two down, under a folder whose name
/// starts with a word (`Eclipse Adoptium/jdk-21…/bin/javac.exe`, `ImageMagick-7.1…/magick.exe`):
/// (engine id, environment variable, folder under it, start of the sub-folder's name, depth).
const BELOW: &[(&str, &str, &str, &str, usize)] = &[
    ("javac", "ProgramFiles", "Eclipse Adoptium", "jdk", 2),
    ("javac", "ProgramFiles", "Java", "jdk", 2),
    ("javac", "ProgramFiles", "Microsoft", "jdk", 2),
    ("magick", "ProgramFiles", "", "imagemagick", 1),
    ("gimp", "ProgramFiles", "", "gimp", 2),
    ("krita", "ProgramFiles", "", "krita", 2),
    // `pip install --user frida-tools` puts it in `%APPDATA%\Python\Python3xx\Scripts`.
    ("frida", "APPDATA", "Python", "python", 1),
    // Pixelorama's installer puts it in `%APPDATA%\Orama Interactive\Pixelorama`.
    ("pixelorama", "APPDATA", "", "orama interactive", 1),
    // Pandoc's installer for one account puts it in `%LOCALAPPDATA%\Pandoc`.
    ("pandoc", "LOCALAPPDATA", "", "pandoc", 1),
    // `dotnet tool` keeps the program deep in its store:
    // `ilspycmd\.store\ilspycmd\<v>\ilspycmd.win-x64\<v>\tools\any\win-x64\ilspycmd.exe`.
    ("ilspy", "LOCALAPPDATA", "Programs", "ilspycmd", 8),
];

/// The start of the folder name each program's installer uses (`C:\Program Files\Krita (x64)`,
/// `%LOCALAPPDATA%\Programs\Lua`): looked for, three levels deep, in the folders installers put
/// programs in, for everyone or for this account only.
const FOLDERS: &[(&str, &str)] = &[
    ("cmake", "cmake"),
    ("dotnet", "dotnet"),
    ("node", "nodejs"),
    ("love", "love"),
    ("lua", "lua"),
    ("git", "git"),
    ("gitlfs", "git lfs"),
    ("magick", "imagemagick"),
    ("krita", "krita"),
    ("gimp", "gimp"),
    ("inkscape", "inkscape"),
    ("audacity", "audacity"),
    ("lmms", "lmms"),
    ("tiled", "tiled"),
    ("meshlab", "vcg"),
    ("meshlab", "meshlab"),
    ("blockbench", "blockbench"),
    ("pixelorama", "pixelorama"),
    ("sevenzip", "7-zip"),
    ("blender", "blender"),
    ("go", "go"),
    ("openscad", "openscad"),
    ("sox", "sox"),
    ("musescore", "musescore"),
    ("synfig", "synfig"),
    ("ldtk", "ldtk"),
    ("graphviz", "graphviz"),
    ("pandoc", "pandoc"),
    ("lldb", "llvm"),
    ("tshark", "wireshark"),
    // Their own Python environments (`%LOCALAPPDATA%\Programs\<id>\Scripts`), from `pip_install`.
    ("frida", "frida"),
    ("mitmdump", "mitmdump"),
];

/// Where installers put programs: for everyone, and for this account only.
const PROGRAM_ROOTS: &[(&str, &str)] = &[("ProgramFiles", ""), ("ProgramFiles(x86)", ""), ("LOCALAPPDATA", "Programs")];

/// Where winget installs `id`'s package when PATH can't find it yet: its unpacked folder under
/// WinGet\Packages, or one of the usual folders an installer puts it in a level down.
pub fn find_got(id: &str, exes: &[&str]) -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }
    let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
    if let Some(pkg) = getting(id).and_then(|g| g.winget)
        && let Some(packages) = env("LOCALAPPDATA").map(|l| l.join("Microsoft").join("WinGet").join("Packages"))
        && let Some(found) = under_named(&packages, pkg, exes, 4)
    {
        return Some(found);
    }
    if let Some(links) = env("LOCALAPPDATA").map(|l| l.join("Microsoft").join("WinGet").join("Links")) {
        for exe in exes {
            let p = links.join(exe);
            if p.is_file() {
                return Some(real_program(&p));
            }
        }
    }
    BELOW.iter().filter(|b| b.0 == id).find_map(|(_, var, rel, start, depth)| under_named(&env(var)?.join(rel), start, exes, *depth)).or_else(|| {
        FOLDERS
            .iter()
            .filter(|f| f.0 == id)
            .find_map(|(_, start)| PROGRAM_ROOTS.iter().find_map(|(var, rel)| under_named(&env(var)?.join(rel), start, exes, 3)))
    })
}

/// winget's Links folder holds shortcuts to unpacked programs: the program itself, so it finds
/// the files beside it (a compiler finds its own libraries).
pub fn real_program(p: &Path) -> PathBuf {
    match std::fs::read_link(p) {
        Ok(target) if target.is_absolute() && target.is_file() => target,
        Ok(target) => p.parent().map(|d| d.join(&target)).filter(|t| t.is_file()).unwrap_or_else(|| p.to_path_buf()),
        Err(_) => p.to_path_buf(),
    }
}

/// The program in a sub-folder of `dir` whose name starts with `start` (any case), looking `depth`
/// levels inside it, `bin` folders first; the newest-named folder wins.
fn under_named(dir: &Path, start: &str, exes: &[&str], depth: usize) -> Option<PathBuf> {
    let start = start.to_ascii_lowercase();
    let mut subs: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir() && p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.to_ascii_lowercase().starts_with(&start)))
        .collect();
    subs.sort();
    subs.iter().rev().find_map(|d| inside(d, exes, depth))
}

fn inside(dir: &Path, exes: &[&str], depth: usize) -> Option<PathBuf> {
    if let Some(p) = exes.iter().map(|x| dir.join(x)).find(|p| p.is_file()) {
        return Some(p);
    }
    if depth == 0 {
        return None;
    }
    let mut subs: Vec<PathBuf> = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    // `bin` first, then the rest; big library folders are only reached when nothing else has it.
    subs.sort_by_key(|p| (p.file_name().is_none_or(|n| !n.eq_ignore_ascii_case("bin")), p.clone()));
    subs.iter().find_map(|d| inside(d, exes, depth - 1))
}

/// Whether `id` can be installed here: with winget, with pip when Python is here, or with
/// `dotnet tool` when the .NET SDK is. `has` says whether an engine (`python`, `dotnet`) is here.
pub fn can_get(id: &str, has: &dyn Fn(&str) -> bool) -> bool {
    getting(id).is_some_and(|g| {
        cfg!(windows)
            && ((g.winget.is_some() && craft_anything_platform::which("winget").is_some())
                || (g.pip.is_some() && has("python"))
                || (g.dotnet_tool.is_some() && has("dotnet")))
    })
}

/// Install `id` the best way this computer has: winget, or else pip or `dotnet tool` (into a folder
/// of its own). `find` gives where an engine (`python`, `dotnet`) is. Many can be asked for at once:
/// they wait their turn, since two installers at once trip over each other. `cancel` stops it,
/// waiting or running.
pub fn get(
    id: &str,
    find: &dyn Fn(&str) -> Option<PathBuf>,
    is_there: impl Fn() -> bool,
    report: &dyn Fn(&str),
    cancel: Option<craft_anything_platform::process::Cancel>,
) -> Result<(), craft_anything_evidence::ToolError> {
    use craft_anything_evidence::{ErrorCode, ToolError};
    let g = getting(id).ok_or_else(|| ToolError::new(ErrorCode::NotSupported, format!("{id} can't be installed for you.")))?;
    if !cfg!(windows) {
        return Err(ToolError::new(ErrorCode::NotSupported, format!("{id} can't be installed for you on this system."))
            .with_remediation(format!("Get it from {}.", g.page)));
    }
    let cancelled = || cancel.as_ref().is_some_and(|c| c());
    let _turn = Turn::wait(report, &cancelled)?;
    if let Some(winget) = craft_anything_platform::which("winget").filter(|_| g.winget.is_some()) {
        return winget_install(g, &winget, is_there, report, cancel);
    }
    if let Some(package) = g.pip {
        let python = find("python").ok_or_else(|| {
            ToolError::new(ErrorCode::EngineMissing, format!("{id} is installed with Python, which isn't on this computer."))
                .with_remediation(format!("Install Python first (Settings → Engines), or get it from {}.", g.page))
        })?;
        return pip_install(g, package, &python, report, cancel);
    }
    if let Some(package) = g.dotnet_tool {
        let dotnet = find("dotnet").ok_or_else(|| {
            ToolError::new(ErrorCode::EngineMissing, format!("{id} is installed with .NET, which isn't on this computer."))
                .with_remediation(format!("Install .NET first (Settings → Engines), or get it from {}.", g.page))
        })?;
        return dotnet_tool_install(g, package, &dotnet, report, cancel);
    }
    Err(ToolError::new(ErrorCode::NotSupported, format!("{id} can't be installed for you on this system."))
        .with_remediation(format!("Get it from {}.", g.page)))
}

/// One install at a time: the turn is kept until it's dropped.
struct Turn;

static BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

impl Turn {
    fn wait(report: &dyn Fn(&str), cancelled: &dyn Fn() -> bool) -> Result<Turn, craft_anything_evidence::ToolError> {
        use std::sync::atomic::Ordering;
        let mut said = false;
        while BUSY.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).is_err() {
            if cancelled() {
                return Err(craft_anything_evidence::ToolError::new(craft_anything_evidence::ErrorCode::Cancelled, "The install was cancelled."));
            }
            if !said {
                report("Waiting for the install before it to finish.");
                said = true;
            }
            std::thread::sleep(std::time::Duration::from_millis(300));
        }
        Ok(Turn)
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        BUSY.store(false, std::sync::atomic::Ordering::Release);
    }
}

/// How long a download may stand still before it's started again.
const STALL: std::time::Duration = std::time::Duration::from_secs(3 * 60);

/// Install `g` with winget, quietly: its package, then the ones that come with it (which may
/// already be there). Fails only when the main package fails and `is_there` says it still isn't.
/// A download that stands still (Windows' downloader sometimes hangs) is started again once.
fn winget_install(
    g: &Getting,
    winget: &Path,
    is_there: impl Fn() -> bool,
    report: &dyn Fn(&str),
    cancel: Option<craft_anything_platform::process::Cancel>,
) -> Result<(), craft_anything_evidence::ToolError> {
    use craft_anything_evidence::{ErrorCode, ToolError};
    let page = g.page;
    let Some(main) = g.winget else { return Err(ToolError::new(ErrorCode::NotSupported, format!("{} isn't in winget.", g.id))) };
    for (i, package) in std::iter::once(main).chain(g.with.iter().copied()).enumerate() {
        let mut tries = 0;
        let r = loop {
            tries += 1;
            // After a download stood still, the next try downloads without Windows' downloader.
            let _plain = (tries > 1).then(PlainDownloads::start);
            report(&format!("Installing {package} with winget. Windows may ask for permission."));
            let stalled = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let watch = Stall::new(package);
            let (flag, user) = (stalled.clone(), cancel.clone());
            let stop: craft_anything_platform::process::Cancel = std::sync::Arc::new(move || {
                if user.as_ref().is_some_and(|c| c()) {
                    return true;
                }
                if watch.stalled() {
                    flag.store(true, std::sync::atomic::Ordering::Relaxed);
                    return true;
                }
                false
            });
            let r = craft_anything_platform::Process::new(winget)
                .args(winget_args(package))
                .timeout(std::time::Duration::from_secs(30 * 60))
                .cancel(stop)
                .label("winget")
                .remediation(format!("Install it from {page} instead."))
                .run_checked();
            if !stalled.load(std::sync::atomic::Ordering::Relaxed) {
                break r;
            }
            clear_download(package);
            if tries >= 2 {
                break Err(ToolError::new(ErrorCode::TimedOut, format!("The download of {package} stood still twice."))
                    .with_remediation(format!("Try again later, or install it from {page}.")));
            }
            report(&format!("The download of {package} stood still: starting it again another way."));
        };
        // winget says no when the package is already installed (nothing to upgrade): that's done.
        if let Err(e) = r
            && i == 0
            && !is_there()
            && !winget_has(winget, package)
        {
            return Err(permission_refused(e, package));
        }
    }
    Ok(())
}

/// winget's "the user cancelled" (0x800704C7): Windows asked for permission to install and nobody
/// said yes, so the person is told that plainly instead of winget's own words.
fn permission_refused(e: craft_anything_evidence::ToolError, package: &str) -> craft_anything_evidence::ToolError {
    let said = format!("{} {}", e.message, e.details.as_ref().map(ToString::to_string).unwrap_or_default()).to_ascii_lowercase();
    if !said.contains("0x800704c7") && !said.contains("-2147023673") {
        return e;
    }
    craft_anything_evidence::ToolError::new(
        craft_anything_evidence::ErrorCode::Cancelled,
        format!("Windows asked for permission to install {package} and it wasn't given."),
    )
    .with_remediation("Press Install again and choose Yes when Windows asks.")
}

/// Install `g`'s pip `package` into `%LOCALAPPDATA%\Programs\<id>`, a Python environment of its own
/// made with `python`, where the engine lookup finds its programs.
fn pip_install(
    g: &Getting,
    package: &str,
    python: &Path,
    report: &dyn Fn(&str),
    cancel: Option<craft_anything_platform::process::Cancel>,
) -> Result<(), craft_anything_evidence::ToolError> {
    use craft_anything_evidence::{ErrorCode, ToolError};
    let dir = std::env::var_os("LOCALAPPDATA")
        .map(|l| PathBuf::from(l).join("Programs").join(g.id))
        .ok_or_else(|| ToolError::new(ErrorCode::NotSupported, "There's no folder for programs on this computer."))?;
    let run = |program: &Path, args: Vec<std::ffi::OsString>, what: &str| {
        let mut p = craft_anything_platform::Process::new(program)
            .args(args)
            .timeout(std::time::Duration::from_secs(30 * 60))
            .label(what)
            .remediation(format!("Install it from {} instead.", g.page));
        if let Some(c) = &cancel {
            p = p.cancel(c.clone());
        }
        p.run_checked().map(|_| ())
    };
    report(&format!("Making a Python folder of its own for {package}."));
    run(python, vec!["-m".into(), "venv".into(), dir.clone().into_os_string()], "python")?;
    report(&format!("Installing {package} with pip."));
    let venv_python = dir.join("Scripts").join("python.exe");
    run(&venv_python, ["-m", "pip", "install", "--disable-pip-version-check", "--upgrade", package].map(Into::into).to_vec(), "pip")
}

/// Install `g`'s .NET tool `package` into `%LOCALAPPDATA%\Programs\<package>` with `dotnet`, where
/// the engine lookup finds it (`update` installs it too when it isn't there yet).
fn dotnet_tool_install(
    g: &Getting,
    package: &str,
    dotnet: &Path,
    report: &dyn Fn(&str),
    cancel: Option<craft_anything_platform::process::Cancel>,
) -> Result<(), craft_anything_evidence::ToolError> {
    use craft_anything_evidence::{ErrorCode, ToolError};
    let dir = std::env::var_os("LOCALAPPDATA")
        .map(|l| PathBuf::from(l).join("Programs").join(package))
        .ok_or_else(|| ToolError::new(ErrorCode::NotSupported, "There's no folder for programs on this computer."))?;
    report(&format!("Installing {package} with dotnet tool."));
    let args: Vec<std::ffi::OsString> = vec!["tool".into(), "update".into(), package.into(), "--tool-path".into(), dir.into_os_string()];
    let mut p = craft_anything_platform::Process::new(dotnet)
        .args(args)
        .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
        .env("DOTNET_NOLOGO", "1")
        .timeout(std::time::Duration::from_secs(15 * 60))
        .label("dotnet")
        .remediation(format!("Install it from {} instead.", g.page));
    if let Some(c) = &cancel {
        p = p.cancel(c.clone());
    }
    p.run_checked().map(|_| ())
}

/// Watches winget's download of `package` (`%TEMP%\WinGet\<package>.<version>`): it stood still
/// when its unfinished file (`*.tmp`) hasn't been written for [`STALL`]. Its size alone can't
/// tell, since Windows' downloader makes the file full size before filling it. Looks at most
/// every few seconds.
struct Stall {
    package: String,
    seen: craft_anything_platform::sync::Mutex<(Option<Mark>, std::time::Instant, std::time::Instant)>,
}

impl Stall {
    fn new(package: &str) -> Self {
        let now = std::time::Instant::now();
        Stall { package: package.to_ascii_lowercase(), seen: craft_anything_platform::sync::Mutex::new((None, now, now)) }
    }

    fn stalled(&self) -> bool {
        let Ok(mut s) = self.seen.lock() else { return false };
        let now = std::time::Instant::now();
        if now.duration_since(s.2) < std::time::Duration::from_secs(5) {
            return false;
        }
        s.2 = now;
        let mark = downloads(&self.package).and_then(|d| unfinished(&d));
        if mark != s.0 {
            *s = (mark, now, now);
            return false;
        }
        mark.is_some() && now.duration_since(s.1) >= STALL
    }
}

/// How far the unfinished downloads are: their bytes and when one was last written.
type Mark = (u64, Option<std::time::SystemTime>);

/// While winget installs, its downloads use winget's own downloader instead of Windows' Delivery
/// Optimization, which sometimes hangs on a server. Only when the person has no winget settings of
/// their own; the file made for it is removed afterwards.
struct PlainDownloads(Option<PathBuf>);

impl PlainDownloads {
    fn start() -> Self {
        let Some(file) = std::env::var_os("LOCALAPPDATA")
            .map(|l| PathBuf::from(l).join("Packages").join("Microsoft.DesktopAppInstaller_8wekyb3d8bbwe").join("LocalState").join("settings.json"))
        else {
            return PlainDownloads(None);
        };
        if file.exists() || !file.parent().is_some_and(Path::is_dir) {
            return PlainDownloads(None);
        }
        let made = std::fs::write(&file, "{\n  \"network\": { \"downloader\": \"wininet\" }\n}\n").is_ok();
        PlainDownloads(made.then_some(file))
    }
}

impl Drop for PlainDownloads {
    fn drop(&mut self) {
        if let Some(f) = &self.0 {
            let _ = std::fs::remove_file(f);
        }
    }
}

/// winget's download folders for `package` (`%TEMP%\WinGet\<package>.<version>`).
fn downloads(package: &str) -> Option<Vec<PathBuf>> {
    let root = std::env::temp_dir().join("WinGet");
    let start = format!("{}.", package.to_ascii_lowercase());
    Some(
        std::fs::read_dir(root)
            .ok()?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir() && p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.to_ascii_lowercase().starts_with(&start)))
            .collect(),
    )
}

/// The unfinished downloads (`*.tmp`) in `dirs`, or `None` when nothing is downloading (an
/// installer that's running is no longer a `.tmp`).
fn unfinished(dirs: &[PathBuf]) -> Option<Mark> {
    let mut mark: Option<Mark> = None;
    for d in dirs {
        for f in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let p = f.path();
            if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("tmp")) {
                // The file's own metadata: a folder listing's copy of the time can lag behind.
                let meta = std::fs::metadata(&p).ok();
                let m = mark.get_or_insert((0, None));
                m.0 += meta.as_ref().map_or(0, std::fs::Metadata::len);
                m.1 = m.1.max(meta.and_then(|m| m.modified().ok()));
            }
        }
    }
    mark
}

/// Throw away a download that stood still, so the next try starts clean.
fn clear_download(package: &str) {
    for d in downloads(package).unwrap_or_default() {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// Whether winget lists `package` as installed.
fn winget_has(winget: &Path, package: &str) -> bool {
    craft_anything_platform::Process::new(winget)
        .args(["list", "--exact", "--id", package, "--accept-source-agreements", "--disable-interactivity"])
        .timeout(std::time::Duration::from_secs(60))
        .label("winget")
        .run()
        .is_ok_and(|o| o.stdout_text().to_ascii_lowercase().contains(&package.to_ascii_lowercase()))
}

/// winget's arguments for a quiet install of `package`.
pub fn winget_args(package: &str) -> [&str; 9] {
    [
        "install",
        "--exact",
        "--id",
        package,
        "--silent",
        "--accept-package-agreements",
        "--accept-source-agreements",
        "--disable-interactivity",
        "--source=winget",
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_engine_is_an_engine_with_a_path_setting() {
        for g in GETTING {
            let e = crate::engine(g.id).unwrap_or_else(|| panic!("{} is not in ENGINES", g.id));
            assert!(e.path_setting, "{}", g.id);
            assert!(g.page.starts_with("https://"), "{}", g.id);
        }
    }

    #[test]
    fn only_an_unfinished_download_counts_as_downloading() {
        let d = std::env::temp_dir().join(format!("ca-get-tools-dl-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("setup.exe"), b"installer").unwrap();
        let dirs = std::slice::from_ref(&d);
        assert_eq!(unfinished(dirs), None, "a finished installer isn't a download");
        // Windows' downloader makes the file full size first: a write shows though the size stays.
        let tmp = d.join("DO1234.tmp");
        std::fs::write(&tmp, [0u8; 64]).unwrap();
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(600);
        std::fs::File::options().write(true).open(&tmp).unwrap().set_modified(old).unwrap();
        let before = unfinished(dirs);
        std::fs::write(&tmp, [1u8; 64]).unwrap();
        let after = unfinished(dirs);
        assert!(before.is_some() && after.is_some() && before != after, "a download being written is seen moving: {before:?} {after:?}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn installs_asked_for_together_take_turns_and_a_cancelled_one_leaves_the_queue() {
        let first = Turn::wait(&|_| {}, &|| false).unwrap();
        let said = std::sync::Arc::new(craft_anything_platform::sync::Mutex::new(Vec::<String>::new()));
        let log = said.clone();
        let cancelled = Turn::wait(&move |m| log.lock().unwrap().push(m.to_string()), &|| true);
        assert!(cancelled.is_err(), "cancelling while waiting gives up");
        drop(first);
        assert!(Turn::wait(&|_| {}, &|| false).is_ok(), "the next one gets its turn once the first is done");
    }

    #[test]
    fn a_refused_permission_prompt_is_said_plainly_and_other_errors_are_kept() {
        use craft_anything_evidence::{ErrorCode, ToolError};
        let refused = ToolError::new(ErrorCode::Internal, "winget stopped with exit code -2147023673: 0x800704c7 : cancelled");
        let said = permission_refused(refused, "Graphviz.Graphviz");
        assert_eq!(said.code, ErrorCode::Cancelled);
        assert!(said.message.contains("permission") && said.message.contains("Graphviz.Graphviz"), "{}", said.message);
        let other = ToolError::new(ErrorCode::Internal, "winget stopped with exit code 1");
        assert_eq!(permission_refused(other.clone(), "x").message, other.message, "other failures keep winget's words");
    }

    #[test]
    fn a_program_kept_a_level_down_is_found_in_its_bin_folder() {
        let d = std::env::temp_dir().join(format!("ca-get-tools-{}", std::process::id()));
        let bin = d.join("Pkg.Name_source").join("tool-1.0").join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::create_dir_all(d.join("Pkg.Name_source").join("tool-1.0").join("lib")).unwrap();
        std::fs::write(bin.join("tool.exe"), b"").unwrap();
        assert_eq!(under_named(&d, "pkg.name", &["tool.exe"], 2), Some(bin.join("tool.exe")));
        assert_eq!(under_named(&d, "other", &["tool.exe"], 2), None, "only folders named for the package");
        assert_eq!(under_named(&d, "pkg.name", &["tool.exe"], 1), None, "not deeper than asked");
        let _ = std::fs::remove_dir_all(&d);
    }
}
