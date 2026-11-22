//! Updating this unofficial version in place (Windows, its one-file program).
//!
//! The official self-update only installs a signed program, and this version isn't signed, so it
//! updates itself: the new program comes from this version's own GitHub releases, is checked
//! against the SHA-256 published beside it, and takes the running program's place under the same
//! name. Shortcuts and ArtCraft Launcher keep pointing at it, and nothing else changes: projects
//! and settings live in their own folders, which every version reads.
//!
//! Windows lets a running program be renamed but not overwritten: the running one becomes
//! `<name>.old.exe` (removed at the next start) and the new one takes its name.

use craft_anything_evidence::{ErrorCode, ToolError};
use std::path::{Path, PathBuf};

/// Where this version's releases are: never the official ones, which would replace it.
pub const OWN_REPO: &str = "fiona-lonco/craft-anything";

/// The largest program accepted (today's is about 150 MB).
const MAX_EXE: u64 = 600 * 1024 * 1024;

/// A newer release's program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Available {
    /// `0.6.1-fl.3`
    pub version: String,
    pub exe_url: String,
    pub sha256_url: String,
}

/// The version's parts to compare: `0.6.1-fl.2` is (0, 6, 1) and 2; an official version's own
/// number has no `-fl` part (0).
fn parts(v: &str) -> Option<(Vec<u64>, u64)> {
    let v = v.trim().trim_start_matches('v');
    let (base, fl) = match v.split_once("-fl.") {
        Some((b, n)) => (b, n.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()?),
        None => (v.split('-').next()?, 0),
    };
    let nums: Option<Vec<u64>> = base.split('.').map(|p| p.parse().ok()).collect();
    Some((nums?, fl))
}

/// Whether `candidate` is newer than `current` (`0.6.1-fl.3` after `0.6.1-fl.2`, `0.6.2-fl.1`
/// after both). Unreadable versions are never newer.
pub fn newer(candidate: &str, current: &str) -> bool {
    match (parts(candidate), parts(current)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

/// The newest release of this version, if it's newer than `current` and has the Windows program.
pub fn latest(current: &str, cancel: Option<&craft_anything_platform::process::Cancel>) -> Result<Option<Available>, ToolError> {
    let url = format!("https://api.github.com/repos/{OWN_REPO}/releases/latest");
    let mut body = Vec::new();
    crate::install::download_to(&url, &mut body, 4 * 1024 * 1024, cancel, &|_, _| {})?;
    let doc: serde_json::Value =
        serde_json::from_slice(&body).map_err(|e| ToolError::new(ErrorCode::GarbledOutput, format!("GitHub's answer wasn't readable: {e}")))?;
    Ok(pick(&doc, current))
}

/// The program and its checksum in a release's description from GitHub's API, when newer.
fn pick(doc: &serde_json::Value, current: &str) -> Option<Available> {
    let tag = doc["tag_name"].as_str()?;
    if !newer(tag, current) || doc["draft"].as_bool() == Some(true) {
        return None;
    }
    let assets = doc["assets"].as_array()?;
    let url = |want: &dyn Fn(&str) -> bool| {
        assets.iter().find(|a| a["name"].as_str().is_some_and(want)).and_then(|a| a["browser_download_url"].as_str()).map(str::to_string)
    };
    let is_exe = |n: &str| n.starts_with("CraftAnything-mod-") && n.ends_with("-windows-x64.exe");
    let exe_url = url(&is_exe)?;
    let sha256_url = url(&|n: &str| n.strip_suffix(".sha256").is_some_and(is_exe))?;
    let ok = |u: &str| u.starts_with(&format!("https://github.com/{OWN_REPO}/releases/download/"));
    (ok(&exe_url) && ok(&sha256_url)).then(|| Available { version: tag.trim_start_matches('v').to_string(), exe_url, sha256_url })
}

/// The leftover program from the last update, beside `exe`.
fn old_copy(exe: &Path) -> PathBuf {
    let stem = exe.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "craft-anything".into());
    exe.with_file_name(format!("{stem}.old.exe"))
}

/// Download `a`, check it, and put it in place of the running program. Returns the program's path.
pub fn install(a: &Available, cancel: Option<&craft_anything_platform::process::Cancel>, progress: &dyn Fn(u64, Option<u64>)) -> Result<PathBuf, ToolError> {
    if !cfg!(windows) {
        return Err(ToolError::new(ErrorCode::NotSupported, "This version updates itself only on Windows.")
            .with_remediation("Download the new version from its Releases page."));
    }
    let exe = std::env::current_exe().map_err(|e| ToolError::io("this program", e))?;
    let mut sums = Vec::new();
    crate::install::download_to(&a.sha256_url, &mut sums, 4096, cancel, &|_, _| {})?;
    let sha = String::from_utf8_lossy(&sums)
        .split_whitespace()
        .next()
        .filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| {
            ToolError::new(ErrorCode::GarbledOutput, "The release's checksum file isn't readable, so nothing was installed.")
                .with_remediation("Download the new version from its Releases page.")
        })?;
    let fresh = exe.with_extension("new.exe");
    crate::install::download_verified(&a.exe_url, &fresh, &sha, MAX_EXE, cancel, progress)?;
    replace(&exe, &fresh)?;
    Ok(exe)
}

/// Put `fresh` where `exe` is: the running program steps aside first, and comes back if the new
/// one can't take its place.
fn replace(exe: &Path, fresh: &Path) -> Result<(), ToolError> {
    let old = old_copy(exe);
    let _ = std::fs::remove_file(&old);
    std::fs::rename(exe, &old).map_err(|e| ToolError::io(exe.display(), e).with_remediation("Close other copies of Craft Anything and try again."))?;
    if let Err(e) = std::fs::rename(fresh, exe) {
        let _ = std::fs::rename(&old, exe);
        let _ = std::fs::remove_file(fresh);
        return Err(ToolError::io(exe.display(), e));
    }
    Ok(())
}

/// Remove the program the last update set aside (it's no longer running). Called at start.
pub fn clean_after_update() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(old_copy(&exe));
        let _ = std::fs::remove_file(exe.with_extension("new.exe"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_release_then_by_this_versions_number() {
        assert!(newer("v0.6.1-fl.3", "0.6.1-fl.2"));
        assert!(newer("0.6.2-fl.1", "0.6.1-fl.9"));
        assert!(newer("0.6.1-fl.10", "0.6.1-fl.9"), "numbers, not text");
        assert!(!newer("0.6.1-fl.2", "0.6.1-fl.2"));
        assert!(!newer("0.6.1-fl.1", "0.6.1-fl.2"));
        assert!(!newer("nightly", "0.6.1-fl.2"));
    }

    #[test]
    fn only_a_newer_release_from_this_versions_own_page_is_taken() {
        let base = format!("https://github.com/{OWN_REPO}/releases/download/v0.6.1-fl.3/");
        let doc = |tag: &str, host: &str| {
            serde_json::json!({"tag_name": tag, "assets": [
                {"name": "CraftAnything-mod-0.6.1-fl.3-windows-x64.exe", "browser_download_url": format!("{host}CraftAnything-mod-0.6.1-fl.3-windows-x64.exe")},
                {"name": "CraftAnything-mod-0.6.1-fl.3-windows-x64.exe.sha256", "browser_download_url": format!("{host}CraftAnything-mod-0.6.1-fl.3-windows-x64.exe.sha256")},
                {"name": "LEEME.txt", "browser_download_url": format!("{host}LEEME.txt")}
            ]})
        };
        let a = pick(&doc("v0.6.1-fl.3", &base), "0.6.1-fl.2").expect("a newer release");
        assert_eq!(a.version, "0.6.1-fl.3");
        assert!(a.exe_url.ends_with(".exe") && a.sha256_url.ends_with(".sha256"));
        assert!(pick(&doc("v0.6.1-fl.3", &base), "0.6.1-fl.3").is_none(), "not the same version again");
        assert!(pick(&doc("v0.6.1-fl.3", "https://example.com/"), "0.6.1-fl.2").is_none(), "only from its own releases");
    }

    #[test]
    fn the_running_program_steps_aside_and_the_new_one_takes_its_name() {
        let d = tempfile::tempdir().unwrap();
        let exe = d.path().join("craft-anything.exe");
        let fresh = d.path().join("craft-anything.new.exe");
        std::fs::write(&exe, b"old").unwrap();
        std::fs::write(&fresh, b"new").unwrap();
        replace(&exe, &fresh).unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"new");
        assert_eq!(std::fs::read(old_copy(&exe)).unwrap(), b"old", "kept until the next start removes it");
        assert!(!fresh.exists());
    }
}
