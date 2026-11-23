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
}

const fn g(id: &'static str, winget: &'static str, page: &'static str, essential: bool) -> Getting {
    Getting { id, winget: Some(winget), with: &[], page, essential }
}

/// Every engine with a way to get it here (engines with their own setup, like Ghidra and its
/// Java, or that install from Craft Anything's own pins, aren't listed).
pub const GETTING: &[Getting] = &[
    Getting { id: "gcc", winget: Some("BrechtSanders.WinLibs.POSIX.UCRT"), with: &["Kitware.CMake"], page: "https://winlibs.com/", essential: true },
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
    g("mitmdump", "mitmproxy.mitmproxy", "https://mitmproxy.org/", false),
    g("ilspy", "icsharpcode.ILSpy", "https://github.com/icsharpcode/ILSpy/releases", false),
    g("tshark", "WiresharkFoundation.Wireshark", "https://www.wireshark.org/download.html", false),
    // The debugger and objdump come with the same GCC tools as the C and C++ compiler.
    g("gdb", "BrechtSanders.WinLibs.POSIX.UCRT", "https://winlibs.com/", false),
    g("objdump", "BrechtSanders.WinLibs.POSIX.UCRT", "https://winlibs.com/", false),
    g("lldb", "LLVM.LLVM", "https://github.com/llvm/llvm-project/releases", false),
    g("rtl433", "BenjaminLarsson.Rtl_433", "https://github.com/merbanan/rtl_433/releases", false),
    // Not in winget: their page says how to get them (Python's pip, or Linux).
    Getting { id: "frida", winget: None, with: &[], page: "https://frida.re/docs/installation/", essential: false },
    Getting { id: "binwalk", winget: None, with: &[], page: "https://github.com/ReFirmLabs/binwalk", essential: false },
    Getting { id: "unblob", winget: None, with: &[], page: "https://unblob.org/", essential: false },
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
    ("lldb", "llvm"),
    // Its own Python environment (`%LOCALAPPDATA%\Programs\frida\Scripts`), apart from other tools.
    ("frida", "frida"),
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

/// Install `id` with winget, quietly: its package, then the ones that come with it (which may
/// already be there). Fails only when the main package fails and `is_there` says it still isn't.
pub fn winget_install(id: &str, is_there: impl Fn() -> bool, report: &dyn Fn(&str)) -> Result<(), craft_anything_evidence::ToolError> {
    use craft_anything_evidence::{ErrorCode, ToolError};
    let g = getting(id).ok_or_else(|| ToolError::new(ErrorCode::NotSupported, format!("{id} can't be installed for you.")))?;
    let page = g.page;
    let main = g.winget.filter(|_| cfg!(windows)).ok_or_else(|| {
        ToolError::new(ErrorCode::NotSupported, format!("{id} can't be installed for you on this system.")).with_remediation(format!("Get it from {page}."))
    })?;
    let winget = craft_anything_platform::which("winget").ok_or_else(|| {
        ToolError::new(ErrorCode::EngineMissing, "winget isn't on this computer.")
            .with_remediation(format!("Get it from {page}, or install App Installer from the Microsoft Store."))
    })?;
    for (i, package) in std::iter::once(main).chain(g.with.iter().copied()).enumerate() {
        report(&format!("Installing {package} with winget. Windows may ask for permission."));
        let r = craft_anything_platform::Process::new(&winget)
            .args(winget_args(package))
            .timeout(std::time::Duration::from_secs(30 * 60))
            .label("winget")
            .remediation(format!("Install it from {page} instead."))
            .run_checked();
        // winget says no when the package is already installed (nothing to upgrade): that's done.
        if let Err(e) = r
            && i == 0
            && !is_there()
            && !winget_has(&winget, package)
        {
            return Err(e);
        }
    }
    Ok(())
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
