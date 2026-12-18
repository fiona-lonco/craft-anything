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
    /// Another installer, when winget can't (or as well as winget, used when winget isn't here).
    pub via: Option<Via>,
}

/// Another installer for a program, into a folder of its own (`%LOCALAPPDATA%\Programs\<folder>`),
/// so its libraries never clash with other programs'.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Via {
    /// A Python package, with pip in a Python environment of its own (folder: the engine id).
    Pip(&'static str),
    /// A .NET tool, with `dotnet tool` (folder: the package).
    DotnetTool(&'static str),
    /// A Node.js package, with npm (folder: the package, `@scope/name` as `scope-name`).
    Npm(&'static str),
    /// A Rust crate, with `cargo install` (folder: the crate).
    Cargo(&'static str),
}

impl Via {
    /// The engine that installs it.
    pub fn needs(self) -> &'static str {
        match self {
            Via::Pip(_) => "python",
            Via::DotnetTool(_) => "dotnet",
            Via::Npm(_) => "node",
            Via::Cargo(_) => "rust",
        }
    }

    pub fn package(self) -> &'static str {
        match self {
            Via::Pip(p) | Via::DotnetTool(p) | Via::Npm(p) | Via::Cargo(p) => p,
        }
    }

    /// The installer's name, for messages.
    fn installer(self) -> &'static str {
        match self {
            Via::Pip(_) => "Python",
            Via::DotnetTool(_) => ".NET",
            Via::Npm(_) => "Node.js",
            Via::Cargo(_) => "Rust",
        }
    }
}

const fn g(id: &'static str, winget: &'static str, page: &'static str, essential: bool) -> Getting {
    Getting { id, winget: Some(winget), with: &[], page, essential, via: None }
}

/// A program got with another installer than winget.
const fn by(id: &'static str, via: Via, page: &'static str) -> Getting {
    Getting { id, winget: None, with: &[], page, essential: false, via: Some(via) }
}

/// A program got only from Python's pip.
const fn py(id: &'static str, pip: &'static str, page: &'static str) -> Getting {
    by(id, Via::Pip(pip), page)
}

/// A program got only from npm.
const fn npm(id: &'static str, package: &'static str, page: &'static str) -> Getting {
    by(id, Via::Npm(package), page)
}

/// A program with no install that works here: its page opens instead.
const fn page(id: &'static str, page: &'static str) -> Getting {
    Getting { id, winget: None, with: &[], page, essential: false, via: None }
}

/// The folder of its own that `g`'s other installer puts it in.
fn own_dir(g: &Getting) -> Option<PathBuf> {
    let name = match g.via? {
        // Named for the engine, as the first pip installs were.
        Via::Pip(_) => g.id.to_string(),
        other => other.package().trim_start_matches('@').replace('/', "-"),
    };
    std::env::var_os("LOCALAPPDATA").map(|l| PathBuf::from(l).join("Programs").join(name))
}

/// Where `g`'s own folder keeps its programs, and how deep to look there.
fn own_programs(g: &Getting) -> Option<(PathBuf, usize)> {
    let dir = own_dir(g)?;
    Some(match g.via? {
        Via::Pip(_) => (dir.join("Scripts"), 0),
        Via::Npm(_) => (dir, 0),
        Via::Cargo(_) => (dir.join("bin"), 0),
        // `dotnet tool` keeps the program deep in its store:
        // `<package>\.store\<package>\<v>\<package>.win-x64\<v>\tools\any\win-x64\<program>.exe`.
        Via::DotnetTool(_) => (dir, 8),
    })
}

/// Every engine with a way to get it here (engines with their own setup, like Ghidra and its
/// Java, or that install from Craft Anything's own pins, aren't listed).
pub const GETTING: &[Getting] = &[
    Getting { id: "gcc", winget: Some("BrechtSanders.WinLibs.POSIX.UCRT"), with: &["Kitware.CMake"], page: "https://winlibs.com/", essential: true, via: None },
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
        via: Some(Via::Pip("mitmproxy")),
    },
    // The command line, a .NET tool: winget's ILSpy is the windowed app only.
    by("ilspy", Via::DotnetTool("ilspycmd"), "https://github.com/icsharpcode/ILSpy/releases"),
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
    // The wide search's tools.
    g("rust", "Rustlang.Rustup", "https://rustup.rs/", false),
    g("zig", "zig.zig", "https://ziglang.org/download/", false),
    g("swift", "Swift.Toolchain", "https://www.swift.org/install/windows/", false),
    g("dart", "Google.DartSDK", "https://dart.dev/get-dart", false),
    page("flutter", "https://docs.flutter.dev/get-started/install/windows"),
    page("kotlin", "https://github.com/JetBrains/kotlin/releases"),
    g("ruby", "RubyInstallerTeam.RubyWithDevKit.3.4", "https://rubyinstaller.org/", false),
    g("php", "PHP.PHP.8.4", "https://windows.php.net/download/", false),
    g("deno", "DenoLand.Deno", "https://deno.com/", false),
    g("bun", "Oven-sh.Bun", "https://bun.sh/", false),
    g("haxe", "HaxeFoundation.Haxe", "https://haxe.org/download/", false),
    g("perl", "StrawberryPerl.StrawberryPerl", "https://strawberryperl.com/", false),
    g("msvc", "Microsoft.VisualStudio.BuildTools", "https://visualstudio.microsoft.com/downloads/", false),
    g("pnpm", "pnpm.pnpm", "https://pnpm.io/installation", false),
    g("yarn", "Yarn.Yarn", "https://yarnpkg.com/", false),
    g("uv", "astral-sh.uv", "https://docs.astral.sh/uv/", false),
    page("gradle", "https://gradle.org/releases/"),
    page("maven", "https://maven.apache.org/download.cgi"),
    g("meson", "mesonbuild.meson", "https://mesonbuild.com/", false),
    g("xmake", "Xmake-io.Xmake", "https://xmake.io/", false),
    g("conan", "JFrog.Conan", "https://conan.io/downloads", false),
    g("bazel", "Bazel.Bazelisk", "https://github.com/bazelbuild/bazelisk", false),
    g("make", "ezwinports.make", "https://www.gnu.org/software/make/", false),
    g("just", "Casey.Just", "https://just.systems/", false),
    g("task", "Task.Task", "https://taskfile.dev/", false),
    g("ccache", "Ccache.Ccache", "https://ccache.dev/", false),
    g("sccache", "Mozilla.sccache", "https://github.com/mozilla/sccache", false),
    g("nuget", "Microsoft.NuGet", "https://www.nuget.org/downloads", false),
    g("innosetup", "JRSoftware.InnoSetup", "https://jrsoftware.org/isinfo.php", false),
    g("nsis", "NSIS.NSIS", "https://nsis.sourceforge.io/", false),
    by("wix", Via::DotnetTool("wix"), "https://wixtoolset.org/"),
    by("velopack", Via::DotnetTool("vpk"), "https://velopack.io/"),
    py("pyinstaller", "pyinstaller", "https://pyinstaller.org/"),
    py("nuitka", "nuitka", "https://nuitka.net/"),
    py("briefcase", "briefcase", "https://briefcase.readthedocs.io/"),
    npm("nodepkg", "@yao-pkg/pkg", "https://github.com/yao-pkg/pkg"),
    npm("electronbuilder", "electron-builder", "https://www.electron.build/"),
    npm("tauri", "@tauri-apps/cli", "https://tauri.app/"),
    g("winsdk", "Microsoft.WindowsSDK.10.0.26100", "https://developer.microsoft.com/windows/downloads/windows-sdk/", false),
    g("winapp", "Microsoft.WinAppCli", "https://github.com/microsoft/winappcli", false),
    g("msys2", "MSYS2.MSYS2", "https://www.msys2.org/", false),
    g("androidcli", "Google.AndroidCLI", "https://developer.android.com/tools", false),
    page("androidsdk", "https://developer.android.com/studio#command-line-tools-only"),
    npm("eas", "eas-cli", "https://docs.expo.dev/build/introduction/"),
    npm("capacitor", "@capacitor/cli", "https://capacitorjs.com/"),
    py("codemagic", "codemagic-cli-tools", "https://github.com/codemagic-ci-cd/cli-tools"),
    g("scrcpy", "Genymobile.scrcpy", "https://github.com/Genymobile/scrcpy", false),
    g("wsl", "Microsoft.WSL", "https://learn.microsoft.com/windows/wsl/install", false),
    page("emsdk", "https://emscripten.org/docs/getting_started/downloads.html"),
    g("gdk", "Microsoft.Gaming.GDK", "https://github.com/microsoft/GDK", false),
    g("pix", "Microsoft.PIX", "https://devblogs.microsoft.com/pix/download/", false),
    page("devkitpro", "https://devkitpro.org/wiki/Getting_Started"),
    g("ppsspp", "PPSSPPTeam.PPSSPP", "https://www.ppsspp.org/", false),
    g("vita3k", "Vita3K.Vita3K", "https://vita3k.org/", false),
    g("pcsx2", "PCSX2Team.PCSX2", "https://pcsx2.net/", false),
    g("xemu", "xemu-project.xemu", "https://xemu.app/", false),
    g("cemu", "Cemu.Cemu", "https://cemu.info/", false),
    g("renpy", "RenPy.RenPySDK", "https://www.renpy.org/", false),
    page("tweego", "https://www.motoslave.net/tweego/"),
    by("monogame", Via::DotnetTool("dotnet-mgcb"), "https://monogame.net/"),
    g("panda3d", "Panda3D.Panda3D", "https://www.panda3d.org/", false),
    g("solar2d", "Corona.Solar2D", "https://solar2d.com/", false),
    page("tic80", "https://tic80.com/create"),
    py("gdtoolkit", "gdtoolkit", "https://github.com/Scony/godot-gdscript-toolkit"),
    g("steamcmd", "Valve.SteamCMD", "https://developer.valvesoftware.com/wiki/SteamCMD", false),
    page("butler", "https://itch.io/docs/butler/"),
    g("tracy", "wolfpld.tracy", "https://github.com/wolfpld/tracy", false),
    g("renderdoc", "BaldurKarlsson.RenderDoc", "https://renderdoc.org/", false),
    g("gettext", "mlocati.GetText", "https://mlocati.github.io/articles/gettext-iconv-windows.html", false),
    g("vulkansdk", "KhronosGroup.VulkanSDK", "https://vulkan.lunarg.com/sdk/home", false),
    g("dxc", "Microsoft.DirectX.ShaderCompiler", "https://github.com/microsoft/DirectXShaderCompiler", false),
    g("slang", "shader-slang.slang", "https://shader-slang.org/", false),
    by("naga", Via::Cargo("naga-cli"), "https://github.com/gfx-rs/wgpu/tree/trunk/naga"),
    g("freecad", "FreeCAD.FreeCAD", "https://www.freecad.org/downloads.php", false),
    g("f3d", "f3d-app.f3d", "https://f3d.app/", false),
    g("cloudcompare", "CloudCompare.CloudCompare", "https://www.cloudcompare.org/", false),
    npm("gltftransform", "@gltf-transform/cli", "https://gltf-transform.dev/cli"),
    npm("gltfpack", "gltfpack", "https://meshoptimizer.org/gltf/"),
    npm("gltfpipeline", "gltf-pipeline", "https://github.com/CesiumGS/gltf-pipeline"),
    npm("obj2gltf", "obj2gltf", "https://github.com/CesiumGS/obj2gltf"),
    page("gltfvalidator", "https://github.khronos.org/glTF-Validator/"),
    page("assimp", "https://github.com/assimp/assimp/releases"),
    page("instantmeshes", "https://github.com/wjakob/instant-meshes"),
    page("colmap", "https://github.com/colmap/colmap/releases"),
    g("materialmaker", "RodZill4.MaterialMaker", "https://www.materialmaker.org/", false),
    g("vips", "libvips.libvips", "https://www.libvips.org/", false),
    g("resvg", "linebender.resvg", "https://github.com/linebender/resvg", false),
    g("texconv", "Microsoft.DirectXTex.Texconv", "https://github.com/microsoft/DirectXTex", false),
    g("pvrtex", "ImaginationTech.PVRTexTool", "https://developer.imaginationtech.com/solutions/pvrtextool/", false),
    page("ktx", "https://github.com/KhronosGroup/KTX-Software/releases"),
    npm("texpacker", "free-tex-packer-cli", "https://github.com/odrick/free-tex-packer-cli"),
    page("libresprite", "https://libresprite.github.io/"),
    py("rembg", "rembg[cli]", "https://github.com/danielgatis/rembg"),
    page("realesrgan", "https://github.com/xinntao/Real-ESRGAN/releases"),
    g("luminancehdr", "LuminanceHDR.LuminanceHDR", "https://qtpfsgui.sourceforge.net/", false),
    g("hugin", "Hugin.Hugin", "https://hugin.sourceforge.io/", false),
    g("fontforge", "FontForge.FontForge", "https://fontforge.org/", false),
    page("msdfatlas", "https://github.com/Chlumsky/msdf-atlas-gen/releases"),
    g("chuck", "CCRMA.ChucK", "https://chuck.stanford.edu/", false),
    g("supercollider", "SuperCollider.SuperCollider", "https://supercollider.github.io/", false),
    g("furnace", "tildearrow.Furnace", "https://tildearrow.org/furnace/", false),
    g("lilypond", "LilyPond.LilyPond", "https://lilypond.org/", false),
    page("fluidsynth", "https://github.com/FluidSynth/fluidsynth/releases"),
    page("csound", "https://csound.com/download.html"),
    py("piper", "piper-tts", "https://github.com/OHF-Voice/piper1-gpl"),
    g("espeak", "eSpeak-NG.eSpeak-NG", "https://github.com/espeak-ng/espeak-ng", false),
    py("demucs", "demucs", "https://github.com/facebookresearch/demucs"),
    py("whisper", "whisper-ctranslate2", "https://github.com/Softcatala/whisper-ctranslate2"),
    g("opus", "Mozilla.opus-tools", "https://opus-codec.org/", false),
    g("flac", "Xiph.FLAC", "https://xiph.org/flac/", false),
    g("lame", "LAME.LAME", "https://lame.sourceforge.io/", false),
    py("manim", "manim", "https://www.manim.community/"),
    g("shotcut", "Meltytech.Shotcut", "https://shotcut.org/", false),
    py("autoeditor", "auto-editor", "https://auto-editor.com/"),
    npm("revideo", "@revideo/cli", "https://re.video/"),
    g("gifski", "ImageOptim.gifski", "https://gif.ski/", false),
    g("obs", "OBSProject.OBSStudio", "https://obsproject.com/", false),
    g("typst", "Typst.Typst", "https://typst.app/", false),
    npm("marp", "@marp-team/marp-cli", "https://marp.app/"),
    npm("mermaid", "@mermaid-js/mermaid-cli", "https://mermaid.js.org/"),
    g("d2", "Terrastruct.D2", "https://d2lang.com/", false),
    g("libreoffice", "TheDocumentFoundation.LibreOffice", "https://www.libreoffice.org/download/", false),
    g("miktex", "MiKTeX.MiKTeX", "https://miktex.org/download", false),
    g("mutool", "ArtifexSoftware.mutool", "https://mupdf.com/", false),
    g("doxygen", "DimitriVanHeesch.Doxygen", "https://www.doxygen.nl/", false),
    g("mdbook", "Rustlang.mdBook", "https://rust-lang.github.io/mdBook/", false),
    py("mkdocs", "mkdocs-material", "https://squidfunk.github.io/mkdocs-material/"),
    py("fonttools", "fonttools[woff]", "https://github.com/fonttools/fonttools"),
    g("zstd", "Meta.Zstandard", "https://github.com/facebook/zstd", false),
    g("brotli", "Google.Brotli", "https://github.com/google/brotli", false),
    g("xz", "TukaaniProject.XZUtils", "https://tukaani.org/xz/", false),
    g("upx", "UPX.UPX", "https://upx.github.io/", false),
    g("oxipng", "Shssoichiro.Oxipng", "https://github.com/shssoichiro/oxipng", false),
    g("ect", "fhanau.Efficient-Compression-Tool", "https://github.com/fhanau/Efficient-Compression-Tool", false),
    g("jpegturbo", "libjpeg-turbo.libjpeg-turbo.VC", "https://libjpeg-turbo.org/", false),
    g("jpegoptim", "TimoKokkonen.Jpegoptim", "https://github.com/tjko/jpegoptim", false),
    g("webp", "Google.Libwebp", "https://developers.google.com/speed/webp", false),
    g("jxl", "libjxl.libjxl", "https://jpegxl.info/", false),
    npm("svgo", "svgo", "https://svgo.dev/"),
    npm("esbuild", "esbuild", "https://esbuild.github.io/"),
    npm("terser", "terser", "https://terser.org/"),
    npm("lightningcss", "lightningcss-cli", "https://lightningcss.dev/"),
    g("gh", "GitHub.cli", "https://cli.github.com/", false),
    g("glab", "GLab.GLab", "https://gitlab.com/gitlab-org/cli", false),
    g("delta", "dandavison.delta", "https://github.com/dandavison/delta", false),
    g("ripgrep", "BurntSushi.ripgrep.MSVC", "https://github.com/BurntSushi/ripgrep", false),
    g("fd", "sharkdp.fd", "https://github.com/sharkdp/fd", false),
    g("jq", "jqlang.jq", "https://jqlang.org/", false),
    g("yq", "MikeFarah.yq", "https://github.com/mikefarah/yq", false),
    g("xh", "ducaale.xh", "https://github.com/ducaale/xh", false),
    npm("bruno", "@usebruno/cli", "https://www.usebruno.com/"),
    npm("playwright", "playwright", "https://playwright.dev/"),
    g("k6", "GrafanaLabs.k6", "https://k6.io/", false),
    g("hyperfine", "sharkdp.hyperfine", "https://github.com/sharkdp/hyperfine", false),
    g("shellcheck", "koalaman.shellcheck", "https://www.shellcheck.net/", false),
    g("hadolint", "hadolint.hadolint", "https://github.com/hadolint/hadolint", false),
    npm("prettier", "prettier", "https://prettier.io/"),
    npm("eslint", "eslint", "https://eslint.org/"),
    g("ruff", "astral-sh.ruff", "https://docs.astral.sh/ruff/", false),
    g("clang", "LLVM.LLVM", "https://github.com/llvm/llvm-project/releases", false),
    g("vscode", "Microsoft.VisualStudioCode", "https://code.visualstudio.com/", false),
    g("age", "FiloSottile.age", "https://age-encryption.org/", false),
    g("sops", "SecretsOPerationS.SOPS", "https://getsops.io/", false),
    g("gpg", "GnuPG.GnuPG", "https://gnupg.org/", false),
    g("gitcrypt", "AGWA.git-crypt", "https://github.com/AGWA/git-crypt", false),
    g("gitleaks", "Gitleaks.Gitleaks", "https://gitleaks.io/", false),
    py("detectsecrets", "detect-secrets", "https://github.com/Yelp/detect-secrets"),
    g("trivy", "AquaSecurity.Trivy", "https://trivy.dev/", false),
    g("osvscanner", "Google.OSVScanner", "https://google.github.io/osv-scanner/", false),
    g("grype", "Anchore.Grype", "https://github.com/anchore/grype", false),
    g("syft", "Anchore.Syft", "https://github.com/anchore/syft", false),
    py("pipaudit", "pip-audit", "https://github.com/pypa/pip-audit"),
    by("cargoaudit", Via::Cargo("cargo-audit"), "https://rustsec.org/"),
    by("cargodeny", Via::Cargo("cargo-deny"), "https://embarkstudios.github.io/cargo-deny/"),
    g("osslsigncode", "MichalTrojnara.osslsigncode", "https://github.com/mtrojnar/osslsigncode", false),
    g("openssl", "ShiningLight.OpenSSL.Light", "https://slproweb.com/products/Win32OpenSSL.html", false),
    g("mkcert", "FiloSottile.mkcert", "https://github.com/FiloSottile/mkcert", false),
    npm("jsobfuscator", "javascript-obfuscator", "https://obfuscator.io/"),
    py("pyarmor", "pyarmor", "https://pyarmor.dashingsoft.com/"),
    by("obfuscar", Via::DotnetTool("Obfuscar.GlobalTool"), "https://www.obfuscar.com/"),
    g("zap", "ZAP.ZAP", "https://www.zaproxy.org/", false),
    page("trufflehog", "https://github.com/trufflesecurity/trufflehog/releases"),
    g("sqlite", "SQLite.SQLite", "https://sqlite.org/", false),
    g("duckdb", "DuckDB.cli", "https://duckdb.org/", false),
    g("postgres", "PostgreSQL.PostgreSQL.17", "https://www.postgresql.org/download/windows/", false),
    g("mariadb", "MariaDB.Server", "https://mariadb.org/download/", false),
    g("memurai", "Memurai.MemuraiDeveloper", "https://www.memurai.com/", false),
    g("mongosh", "MongoDB.Shell", "https://www.mongodb.com/try/download/shell", false),
    g("docker", "Docker.DockerDesktop", "https://www.docker.com/products/docker-desktop/", false),
    g("podman", "RedHat.Podman", "https://podman.io/", false),
    g("kubectl", "Kubernetes.kubectl", "https://kubernetes.io/docs/reference/kubectl/", false),
    g("helm", "Helm.Helm", "https://helm.sh/", false),
    g("tofu", "OpenTofu.Tofu", "https://opentofu.org/", false),
    g("awscli", "Amazon.AWSCLI", "https://aws.amazon.com/cli/", false),
    g("azcli", "Microsoft.AzureCLI", "https://learn.microsoft.com/cli/azure/", false),
    g("gcloud", "Google.CloudSDK", "https://cloud.google.com/sdk", false),
    npm("wrangler", "wrangler", "https://developers.cloudflare.com/workers/wrangler/"),
    npm("vercel", "vercel", "https://vercel.com/docs/cli"),
    npm("netlify", "netlify-cli", "https://docs.netlify.com/cli/get-started/"),
    npm("firebase", "firebase-tools", "https://firebase.google.com/docs/cli"),
    g("cloudflared", "Cloudflare.cloudflared", "https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/", false),
];

/// How to get the engine `id`, if it's listed.
pub fn getting(id: &str) -> Option<&'static Getting> {
    GETTING.iter().find(|g| g.id == id)
}

/// The groups Settings → Engines shows its tools in (this unofficial version), in order.
pub const GROUPS: &[(&str, &[&str])] = &[
    (
        "Languages and compilers",
        &[
            "gcc", "dotnet", "javac", "node", "python", "go", "lua", "rust", "zig", "swift", "dart", "kotlin", "ruby", "php", "deno", "bun", "haxe", "perl",
            "msvc",
        ],
    ),
    (
        "Building, packages and installers",
        &[
            "cmake",
            "ninja",
            "git",
            "gitlfs",
            "pnpm",
            "yarn",
            "uv",
            "gradle",
            "maven",
            "meson",
            "xmake",
            "conan",
            "bazel",
            "make",
            "just",
            "task",
            "ccache",
            "sccache",
            "nuget",
            "innosetup",
            "nsis",
            "wix",
            "velopack",
            "pyinstaller",
            "nuitka",
            "briefcase",
            "nodepkg",
            "electronbuilder",
            "tauri",
            "winsdk",
            "winapp",
            "msys2",
        ],
    ),
    ("Phones, web and other systems", &["flutter", "androidcli", "androidsdk", "eas", "capacitor", "codemagic", "scrcpy", "wsl", "emsdk"]),
    ("Consoles", &["gdk", "pix", "devkitpro", "ppsspp", "vita3k", "pcsx2", "xemu", "cemu"]),
    (
        "Game making",
        &[
            "love",
            "tiled",
            "ldtk",
            "renpy",
            "tweego",
            "monogame",
            "panda3d",
            "solar2d",
            "tic80",
            "gdtoolkit",
            "steamcmd",
            "butler",
            "tracy",
            "renderdoc",
            "gettext",
            "vulkansdk",
            "dxc",
            "slang",
            "naga",
        ],
    ),
    (
        "3D",
        &[
            "blender",
            "meshlab",
            "blockbench",
            "openscad",
            "freecad",
            "f3d",
            "cloudcompare",
            "gltftransform",
            "gltfpack",
            "gltfpipeline",
            "obj2gltf",
            "gltfvalidator",
            "assimp",
            "instantmeshes",
            "colmap",
        ],
    ),
    (
        "Pictures, 2D and textures",
        &[
            "magick",
            "krita",
            "gimp",
            "inkscape",
            "pixelorama",
            "materialmaker",
            "vips",
            "resvg",
            "texconv",
            "pvrtex",
            "ktx",
            "texpacker",
            "libresprite",
            "rembg",
            "realesrgan",
            "luminancehdr",
            "hugin",
            "msdfatlas",
        ],
    ),
    (
        "Sound, music and voices",
        &[
            "audacity",
            "lmms",
            "sox",
            "musescore",
            "chuck",
            "supercollider",
            "furnace",
            "lilypond",
            "fluidsynth",
            "csound",
            "piper",
            "espeak",
            "demucs",
            "whisper",
            "opus",
            "flac",
            "lame",
        ],
    ),
    ("Video and animation", &["ffmpeg", "handbrake", "synfig", "manim", "shotcut", "autoeditor", "revideo", "gifski", "obs"]),
    (
        "Documents, diagrams and fonts",
        &["graphviz", "pandoc", "fontforge", "typst", "marp", "mermaid", "d2", "libreoffice", "miktex", "mutool", "doxygen", "mdbook", "mkdocs", "fonttools"],
    ),
    (
        "Compression and optimisation",
        &["sevenzip", "zstd", "brotli", "xz", "upx", "oxipng", "ect", "jpegturbo", "jpegoptim", "webp", "jxl", "svgo", "esbuild", "terser", "lightningcss"],
    ),
    (
        "Code, tests and search",
        &[
            "gh",
            "glab",
            "delta",
            "ripgrep",
            "fd",
            "jq",
            "yq",
            "xh",
            "bruno",
            "playwright",
            "k6",
            "hyperfine",
            "shellcheck",
            "hadolint",
            "prettier",
            "eslint",
            "ruff",
            "clang",
            "vscode",
        ],
    ),
    (
        "Security and protection",
        &[
            "age",
            "sops",
            "gpg",
            "gitcrypt",
            "gitleaks",
            "detectsecrets",
            "trivy",
            "osvscanner",
            "grype",
            "syft",
            "pipaudit",
            "cargoaudit",
            "cargodeny",
            "osslsigncode",
            "openssl",
            "mkcert",
            "jsobfuscator",
            "pyarmor",
            "obfuscar",
            "zap",
            "trufflehog",
        ],
    ),
    ("Databases", &["sqlite", "duckdb", "postgres", "mariadb", "memurai", "mongosh"]),
    (
        "Servers, containers and cloud",
        &["docker", "podman", "kubectl", "helm", "tofu", "awscli", "azcli", "gcloud", "wrangler", "vercel", "netlify", "firebase", "cloudflared"],
    ),
    (
        "Looking inside programs",
        &[
            "adb",
            "jadx",
            "apktool",
            "chromium",
            "frida",
            "gdb",
            "lldb",
            "mitmdump",
            "binwalk",
            "unblob",
            "ilspy",
            "java",
            "tshark",
            "objdump",
            "rizin",
            "rtl433",
            "vineflower",
        ],
    ),
];

/// The group Settings → Engines shows the tool `id` in.
pub fn group(id: &str) -> &'static str {
    GROUPS.iter().find(|(_, ids)| ids.contains(&id)).map_or("Other tools", |(name, _)| name)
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
    ("rust", "USERPROFILE", "", ".cargo", 1),
    ("swift", "LOCALAPPDATA", "Programs", "swift", 5),
    ("flutter", "USERPROFILE", "", "flutter", 1),
    ("kotlin", "USERPROFILE", "", "kotlinc", 1),
    ("ruby", "SystemDrive", "\\", "ruby", 1),
    ("deno", "USERPROFILE", "", ".deno", 1),
    ("bun", "USERPROFILE", "", ".bun", 1),
    ("perl", "SystemDrive", "\\", "strawberry", 2),
    ("msvc", "ProgramFiles(x86)", "Microsoft Visual Studio", "", 8),
    ("pnpm", "LOCALAPPDATA", "", "pnpm", 0),
    ("uv", "USERPROFILE", "", ".local", 1),
    ("winsdk", "ProgramFiles(x86)", "Windows Kits", "10", 4),
    ("msys2", "SystemDrive", "\\", "msys64", 2),
    ("androidsdk", "LOCALAPPDATA", "Android", "sdk", 4),
    ("emsdk", "USERPROFILE", "", "emsdk", 3),
    ("gdk", "ProgramFiles(x86)", "Microsoft GDK", "2", 4),
    ("pix", "ProgramFiles", "Microsoft PIX", "", 2),
    ("devkitpro", "SystemDrive", "\\", "devkitpro", 3),
    ("panda3d", "SystemDrive", "\\", "panda3d", 1),
    ("butler", "APPDATA", "itch", "broth", 4),
    ("vulkansdk", "SystemDrive", "\\", "vulkansdk", 2),
    ("pvrtex", "ProgramFiles", "", "imagination", 7),
    ("jpegturbo", "SystemDrive", "\\", "libjpeg-turbo", 1),
    ("azcli", "ProgramFiles", "Microsoft SDKs", "azure", 3),
    ("gcloud", "LOCALAPPDATA", "Google", "cloud sdk", 3),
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
    ("dart", "dart"),
    ("haxe", "haxetoolkit"),
    ("yarn", "yarn"),
    ("gradle", "gradle"),
    ("maven", "maven"),
    ("meson", "meson"),
    ("xmake", "xmake"),
    ("conan", "conan"),
    ("innosetup", "inno setup"),
    ("nsis", "nsis"),
    ("ppsspp", "ppsspp"),
    ("vita3k", "vita3k"),
    ("pcsx2", "pcsx2"),
    ("xemu", "xemu"),
    ("cemu", "cemu"),
    ("renpy", "renpy"),
    ("tweego", "tweego"),
    ("solar2d", "corona"),
    ("tic80", "tic-80"),
    ("renderdoc", "renderdoc"),
    ("gettext", "gettext"),
    ("freecad", "freecad"),
    ("f3d", "f3d"),
    ("cloudcompare", "cloudcompare"),
    ("assimp", "assimp"),
    ("instantmeshes", "instant"),
    ("colmap", "colmap"),
    ("ktx", "ktx-software"),
    ("libresprite", "libresprite"),
    ("realesrgan", "realesrgan"),
    ("luminancehdr", "luminancehdr"),
    ("hugin", "hugin"),
    ("fontforge", "fontforge"),
    ("msdfatlas", "msdf"),
    ("chuck", "chuck"),
    ("supercollider", "supercollider"),
    ("fluidsynth", "fluidsynth"),
    ("csound", "csound"),
    ("espeak", "espeak ng"),
    ("shotcut", "shotcut"),
    ("gifski", "gifski"),
    ("obs", "obs-studio"),
    ("d2", "d2"),
    ("libreoffice", "libreoffice"),
    ("miktex", "miktex"),
    ("doxygen", "doxygen"),
    ("gh", "github cli"),
    ("glab", "glab"),
    ("k6", "k6"),
    ("clang", "llvm"),
    ("vscode", "microsoft vs code"),
    ("gpg", "gnupg"),
    ("openssl", "openssl"),
    ("zap", "zap"),
    ("trufflehog", "trufflehog"),
    ("postgres", "postgresql"),
    ("mariadb", "mariadb"),
    ("memurai", "memurai"),
    ("mongosh", "mongosh"),
    ("docker", "docker"),
    ("podman", "redhat"),
    ("awscli", "amazon"),
    ("cloudflared", "cloudflared"),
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
    // Its own folder, from pip, npm, `dotnet tool` or cargo.
    if let Some((dir, depth)) = getting(id).and_then(own_programs)
        && let Some(found) = inside(&dir, exes, depth)
    {
        return Some(found);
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
    getting(id)
        .is_some_and(|g| cfg!(windows) && ((g.winget.is_some() && craft_anything_platform::which("winget").is_some()) || g.via.is_some_and(|v| has(v.needs()))))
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
    if let Some(via) = g.via {
        let engine = find(via.needs()).ok_or_else(|| {
            ToolError::new(ErrorCode::EngineMissing, format!("{id} is installed with {}, which isn't on this computer.", via.installer()))
                .with_remediation(format!("Install {} first (Settings → Engines), or get it from {}.", via.installer(), g.page))
        })?;
        return via_install(g, via, &engine, report, cancel);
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

/// Install `g`'s package with its other installer (`engine` is Python, `dotnet`, Node.js or
/// `cargo`) into its folder of its own, where the engine lookup finds its programs.
fn via_install(
    g: &Getting,
    via: Via,
    engine: &Path,
    report: &dyn Fn(&str),
    cancel: Option<craft_anything_platform::process::Cancel>,
) -> Result<(), craft_anything_evidence::ToolError> {
    use craft_anything_evidence::{ErrorCode, ToolError};
    let dir = own_dir(g).ok_or_else(|| ToolError::new(ErrorCode::NotSupported, "There's no folder for programs on this computer."))?;
    let run = |program: &Path, args: Vec<std::ffi::OsString>, what: &str| {
        let mut p = craft_anything_platform::Process::new(program)
            .args(args)
            .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
            .env("DOTNET_NOLOGO", "1")
            .timeout(std::time::Duration::from_secs(30 * 60))
            .label(what)
            .remediation(format!("Install it from {} instead.", g.page));
        if let Some(c) = &cancel {
            p = p.cancel(c.clone());
        }
        p.run_checked().map(|_| ())
    };
    let package = via.package();
    let os = |s: &str| std::ffi::OsString::from(s);
    match via {
        Via::Pip(_) => {
            report(&format!("Making a Python folder of its own for {package}."));
            run(engine, vec![os("-m"), os("venv"), dir.clone().into_os_string()], "python")?;
            report(&format!("Installing {package} with pip."));
            let scripts = if cfg!(windows) { dir.join("Scripts").join("python.exe") } else { dir.join("bin").join("python") };
            run(&scripts, ["-m", "pip", "install", "--disable-pip-version-check", "--upgrade", package].map(os).to_vec(), "pip")
        }
        // `update` installs it too when it isn't there yet.
        Via::DotnetTool(_) => {
            report(&format!("Installing {package} with dotnet tool."));
            run(engine, vec![os("tool"), os("update"), os(package), os("--tool-path"), dir.into_os_string()], "dotnet")
        }
        // npm sits beside Node.js (`npm.cmd` on Windows).
        Via::Npm(_) => {
            let npm = engine.with_file_name(if cfg!(windows) { "npm.cmd" } else { "npm" });
            report(&format!("Installing {package} with npm."));
            run(&npm, vec![os("install"), os("--global"), os("--no-fund"), os("--no-audit"), os("--prefix"), dir.into_os_string(), os(package)], "npm")
        }
        Via::Cargo(_) => {
            report(&format!("Building {package} with cargo. This can take several minutes."));
            run(engine, vec![os("install"), os("--locked"), os("--root"), dir.into_os_string(), os(package)], "cargo")
        }
    }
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
pub fn winget_args(package: &str) -> Vec<&str> {
    let mut args = vec![
        "install",
        "--exact",
        "--id",
        package,
        "--silent",
        "--accept-package-agreements",
        "--accept-source-agreements",
        "--disable-interactivity",
        "--source=winget",
    ];
    // Visual Studio's Build Tools install nothing useful on their own: the C and C++ compiler is a
    // "workload" that has to be asked for.
    if package == "Microsoft.VisualStudio.BuildTools" {
        args.extend(["--override", "--wait --quiet --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"]);
    }
    args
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
    fn every_tool_with_a_way_to_get_it_is_in_exactly_one_group() {
        let mut seen = std::collections::HashSet::new();
        for (_, ids) in GROUPS {
            for id in *ids {
                assert!(crate::engine(id).is_some(), "{id} is grouped but isn't an engine");
                assert!(seen.insert(*id), "{id} is in two groups");
            }
        }
        for g in GETTING {
            assert_ne!(group(g.id), "Other tools", "{} has no group", g.id);
        }
    }

    #[test]
    fn other_installers_put_each_tool_in_a_folder_of_its_own() {
        let Some(scoped) = GETTING.iter().find(|g| g.via == Some(Via::Npm("@gltf-transform/cli"))) else { panic!("an npm tool with a scope") };
        let dir = own_dir(scoped).expect("a folder");
        assert_eq!(dir.file_name().and_then(|n| n.to_str()), Some("gltf-transform-cli"), "a scope can't make a folder inside a folder");
        // pip folders keep the engine's id: the first ones were made that way.
        let pip = GETTING.iter().find(|g| matches!(g.via, Some(Via::Pip(_))) && g.winget.is_none()).expect("a pip tool");
        assert_eq!(own_dir(pip).and_then(|d| d.file_name().map(|n| n.to_owned())), Some(pip.id.into()));
        let mut dirs = std::collections::HashSet::new();
        for g in GETTING.iter().filter(|g| g.via.is_some()) {
            assert!(dirs.insert(own_dir(g)), "{} shares its folder with another tool", g.id);
        }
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
