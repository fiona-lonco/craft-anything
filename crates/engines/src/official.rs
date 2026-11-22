//! The official Craft Anything on this computer (this unofficial version): found, and, only when
//! the person asks, uninstalled so this version is the one they use.
//!
//! Found two ways on Windows: an installer's entry in Windows' list of installed apps (named
//! Craft Anything, by Learning Machines LLC, the official publisher), or the copy ArtCraft
//! Launcher put in its own folder. A copy of this version (its version has `-fl`) is never taken
//! for the official one. Projects and settings stay: both versions use the same ones.

use craft_anything_evidence::ToolError;
use std::path::PathBuf;
use std::time::Duration;

/// How the official copy goes away.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Removal {
    /// Its Windows Installer package: Windows' own uninstaller runs (`msiexec /x {product}`).
    Msi(String),
    /// Its own uninstaller program, run as Windows lists it.
    Program(String),
    /// The launcher's copy: its folder goes to the Recycle Bin, so it can be brought back.
    Folder(PathBuf),
}

/// One official copy found.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Official {
    pub version: String,
    pub removal: Removal,
}

impl Official {
    /// Which copy this is, to keep or remove it by (`installed:0.6.1`, `folder:0.6.1`).
    pub fn key(&self) -> String {
        let kind = match self.removal {
            Removal::Folder(_) => "folder",
            Removal::Msi(_) | Removal::Program(_) => "installed",
        };
        format!("{kind}:{}", self.version)
    }
}

const SEARCH: &str = r#"
$keys = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*'
Get-ItemProperty $keys -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -like 'Craft Anything*' -and $_.Publisher -like 'Learning Machines*' } | ForEach-Object { "installed`t$($_.DisplayVersion)`t$($_.UninstallString)" }
$exe = Join-Path $env:LOCALAPPDATA 'Programs\ArtCraft\Craft Anything\craft-anything.exe'
if (Test-Path -LiteralPath $exe) { "folder`t$((Get-Item -LiteralPath $exe).VersionInfo.ProductVersion)`t$(Split-Path -LiteralPath $exe)" }
"#;

/// Look for the official copies (Windows; elsewhere there's nothing to find this way).
pub fn find() -> Vec<Official> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let Ok(out) = craft_anything_platform::Process::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", SEARCH])
        .timeout(Duration::from_secs(30))
        .label("powershell")
        .run()
    else {
        return Vec::new();
    };
    let own_dir = std::env::current_exe().ok().and_then(|e| e.parent().map(std::path::Path::to_path_buf));
    parse(&out.stdout_text(), own_dir.as_deref())
}

/// The search's lines (`kind<TAB>version<TAB>how`) as official copies: never this version's own
/// (`-fl` in its version, or the folder this program runs from).
fn parse(text: &str, own_dir: Option<&std::path::Path>) -> Vec<Official> {
    text.lines()
        .filter_map(|line| {
            let mut parts = line.trim_end_matches('\r').splitn(3, '\t');
            let (kind, version, how) = (parts.next()?, parts.next()?.trim(), parts.next()?.trim());
            if version.contains("-fl") || how.is_empty() {
                return None;
            }
            let removal = match kind {
                "folder" => {
                    let dir = PathBuf::from(how);
                    if own_dir.is_some_and(|o| o == dir) {
                        return None;
                    }
                    Removal::Folder(dir)
                }
                "installed" => match msi_product(how) {
                    Some(product) => Removal::Msi(product),
                    None => Removal::Program(how.to_string()),
                },
                _ => return None,
            };
            Some(Official { version: if version.is_empty() { "unknown".to_string() } else { version.to_string() }, removal })
        })
        .collect()
}

/// `{GUID}` from `MsiExec.exe /X{GUID}` or `/I{GUID}`.
fn msi_product(uninstall: &str) -> Option<String> {
    if !uninstall.to_ascii_lowercase().contains("msiexec") {
        return None;
    }
    let start = uninstall.find('{')?;
    let end = uninstall[start..].find('}')? + start;
    let guid = &uninstall[start..=end];
    guid[1..guid.len() - 1].chars().all(|c| c.is_ascii_hexdigit() || c == '-').then(|| guid.to_string())
}

/// Remove one copy. Windows' own uninstaller shows its own window and may ask for permission.
pub fn remove(o: &Official) -> Result<(), ToolError> {
    let run = |program: &str, args: Vec<String>| {
        craft_anything_platform::Process::new(program)
            .args(args)
            .timeout(Duration::from_secs(20 * 60))
            .label("uninstall")
            .remediation("Uninstall it from Windows Settings → Apps instead.")
            .run_checked()
            .map(|_| ())
    };
    match &o.removal {
        Removal::Msi(product) => run("msiexec", vec!["/x".into(), product.clone(), "/passive".into(), "/norestart".into()]),
        // Run as Windows lists it (a quoted program and its arguments).
        Removal::Program(command) => run("cmd", vec!["/C".into(), command.clone()]),
        Removal::Folder(dir) => {
            let script = "Add-Type -AssemblyName Microsoft.VisualBasic; [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteDirectory($env:CA_OFFICIAL_DIR, 'OnlyErrorDialogs', 'SendToRecycleBin')";
            craft_anything_platform::Process::new("powershell")
                .args(["-NoProfile", "-NonInteractive", "-Command", script])
                .env("CA_OFFICIAL_DIR", dir)
                .timeout(Duration::from_secs(5 * 60))
                .label("powershell")
                .remediation("Close the official Craft Anything if it's open, then try again.")
                .run_checked()
                .map(|_| ())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_official_copies_are_offered_for_removal() {
        let own = std::path::Path::new(r"C:\Here");
        let text = "installed\t0.6.1\tMsiExec.exe /X{FB9F21B4-8E3C-4926-8BB5-12E65E7BBE86}\r\n\
                    folder\t0.6.1-fl.1\tC:\\Users\\a\\AppData\\Local\\Programs\\ArtCraft\\Craft Anything\r\n\
                    folder\t0.6.1\tC:\\Here\r\n\
                    folder\t0.6.0\tC:\\Other\r\n\
                    installed\t0.5.0\t\"C:\\Program Files\\Craft Anything\\uninstall.exe\" /S\r\n";
        let found = parse(text, Some(own));
        assert_eq!(found.len(), 3, "this version's copies (-fl, or where it runs from) are never offered: {found:?}");
        assert_eq!(found[0].removal, Removal::Msi("{FB9F21B4-8E3C-4926-8BB5-12E65E7BBE86}".into()));
        assert_eq!(found[1].removal, Removal::Folder(PathBuf::from(r"C:\Other")));
        assert!(matches!(found[2].removal, Removal::Program(_)));
    }

    #[test]
    fn a_product_code_is_only_taken_from_windows_installer() {
        assert_eq!(msi_product("MsiExec.exe /I{AB-12}").as_deref(), Some("{AB-12}"));
        assert_eq!(msi_product("uninstall.exe {AB-12}"), None);
        assert_eq!(msi_product("msiexec /x {AB & del}"), None, "nothing but a product code is passed on");
    }
}
