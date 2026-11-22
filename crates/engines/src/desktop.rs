//! Small things done on this computer's desktop for the window: ArtCraft Launcher running or
//! closed, and a console opened for the person to type in.

use std::time::Duration;

/// Whether ArtCraft Launcher is running (it keeps running in the tray when its window is closed).
pub fn launcher_running() -> bool {
    if !cfg!(windows) {
        return false;
    }
    craft_anything_platform::Process::new("tasklist")
        .args(["/FI", "IMAGENAME eq artcraft-launcher.exe", "/NH"])
        .timeout(Duration::from_secs(10))
        .run()
        .is_ok_and(|o| o.stdout_text().to_ascii_lowercase().contains("artcraft-launcher.exe"))
}

/// Close ArtCraft Launcher, so its settings can be changed.
pub fn close_launcher() {
    let _ = craft_anything_platform::Process::new("taskkill").args(["/IM", "artcraft-launcher.exe", "/F"]).timeout(Duration::from_secs(10)).run();
    std::thread::sleep(Duration::from_millis(800));
}

/// Open a console window titled `title` running `command` (PowerShell or cmd), left open for the
/// person. False when there's no console to open here.
pub fn open_console(title: &str, command: &str, powershell: bool) -> bool {
    if !cfg!(windows) {
        return false;
    }
    // `start` opens the console and returns at once, so this doesn't wait for it.
    let mut args = vec!["/c", "start", title];
    if powershell {
        args.extend(["powershell", "-NoExit", "-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", command]);
    } else {
        args.extend(["cmd", "/k", command]);
    }
    craft_anything_platform::Process::new("cmd").args(args).timeout(Duration::from_secs(20)).label("cmd").run().is_ok()
}
