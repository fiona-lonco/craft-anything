//! The official Craft Anything on this computer (this unofficial version): found when the app
//! opens, and, only if the person says so, uninstalled so this version is the one they use.
//!
//! Found two ways on Windows: an installer's entry in Windows' list of installed apps (named
//! Craft Anything, by Learning Machines LLC, the official publisher), or the copy ArtCraft
//! Launcher put in its own folder. A copy of this version (its version has `-fl`) is never taken
//! for the official one. Projects and settings are kept: both versions use the same ones.

use crate::i18n::{tr, trf};
use crate::theme::{self, Tokens};
use crate::{CraftApp, widgets};
use egui::RichText;

use craft_anything_engines::official::{Official, Removal};

/// Where a copy is, in words.
fn place(o: &Official) -> String {
    match &o.removal {
        Removal::Folder(dir) => trf("Installed by ArtCraft Launcher in {path}", &[("path", &dir.display().to_string())]),
        Removal::Msi(_) | Removal::Program(_) => tr("In Windows' list of installed apps"),
        Removal::Older(exe) => exe.display().to_string(),
    }
}

/// What the search found, and what the window is doing.
#[derive(Debug, Default)]
pub struct OriginalLook {
    pub started: bool,
    pub found: Vec<Official>,
    /// The window was answered in this run.
    pub answered: bool,
    pub removing: Option<u64>,
    pub note: Option<(String, bool)>,
}

/// Start the search once, after the first-start window was answered. Not in tests.
fn start(app: &mut CraftApp) {
    if app.original.started || app.headless {
        return;
    }
    app.original.started = true;
    app.act("setup_official_find", serde_json::json!({}), tr("Look for the official Craft Anything"));
}

/// The search finished: ask about what it found, unless the person kept those copies before.
pub fn found(app: &mut CraftApp, v: &serde_json::Value) {
    let found: Vec<Official> = serde_json::from_value(v["copies"].clone()).unwrap_or_default();
    let kept = &app.settings.unofficial.original_kept;
    app.original.found = found.into_iter().filter(|o| !kept.contains(&o.key())).collect();
}

/// The window that asks. Nothing is uninstalled without the person pressing the button.
pub fn show(app: &mut CraftApp, ctx: &egui::Context) {
    if app.headless || !app.settings.unofficial.asked {
        return;
    }
    start(app);
    if app.original.found.is_empty() || app.original.answered {
        return;
    }
    let t = Tokens::get(ctx);
    let removing = app.original.removing.is_some_and(|id| app.jobs.running().any(|j| j.id == id));
    // The official copies are asked about first; an older copy of this version after them.
    let official = app.original.found.iter().any(|o| !matches!(o.removal, Removal::Older(_)));
    let shown: Vec<Official> = app.original.found.iter().filter(|o| official != matches!(o.removal, Removal::Older(_))).cloned().collect();
    let words = if official {
        (
            "The official Craft Anything is also installed",
            "Do you want to uninstall it and use only this version? Your projects and settings stay: both versions use the same ones.",
            "Windows' own uninstaller removes an installed copy, and may ask for permission. The launcher's copy goes to the Recycle Bin, so you can bring it back.",
            "Uninstall the official version",
        )
    } else {
        (
            "An older copy of this version is on this computer",
            "Replace it with this one? Its shortcuts and ArtCraft Launcher then open the new version. Your projects and settings stay: they aren't inside the program.",
            "Close the older copy first if it's open.",
            "Replace it with this version",
        )
    };
    let (mut remove_all, mut keep) = (false, false);
    egui::Modal::new(egui::Id::new("unofficial-original"))
        .frame(egui::Frame::new().fill(t.card).corner_radius(t.r_lg()).inner_margin(theme::pad::CARD).stroke(egui::Stroke::new(1.0, t.card_border)))
        .show(ctx, |ui| {
            ui.set_width(520.0_f32.min(ctx.content_rect().width() - 48.0));
            ui.label(theme::heading(tr(words.0), theme::SECTION));
            ui.add_space(theme::space::XS);
            ui.add(egui::Label::new(RichText::new(tr(words.1)).color(t.text_dim)).wrap());
            ui.add_space(theme::space::SM);
            for o in &shown {
                ui.label(RichText::new(trf("Version {version}", &[("version", &o.version)])).font(theme::semibold(theme::SMALL)));
                ui.add(egui::Label::new(RichText::new(place(o)).color(t.text_faint).size(theme::CAPTION)).wrap());
                ui.add_space(theme::space::XS);
            }
            ui.add(egui::Label::new(RichText::new(tr(words.2)).color(t.text_faint).size(theme::CAPTION)).wrap());
            if let Some((note, bad)) = &app.original.note {
                ui.add_space(theme::space::SM);
                ui.add(egui::Label::new(RichText::new(note).color(if *bad { t.warning } else { t.text_dim })).wrap());
            }
            ui.add_space(theme::space::MD);
            ui.horizontal(|ui| {
                if removing {
                    ui.add(crate::widgets::Spinner::new().size(theme::icon::SM).color(t.accent));
                    ui.label(RichText::new(tr(if official { "Uninstalling…" } else { "Replacing…" })).color(t.text_dim));
                    return;
                }
                if widgets::primary(ui, words.3).clicked() {
                    remove_all = true;
                }
                if widgets::secondary(ui, None, if official { "Keep both" } else { "Leave it" }).clicked() {
                    keep = true;
                }
            });
        });
    let keys: Vec<String> = shown.iter().map(Official::key).collect();
    if keep {
        app.original.found.retain(|o| !keys.contains(&o.key()));
        app.settings.unofficial.original_kept.extend(keys.iter().cloned());
        app.settings_changed();
        app.original.answered = app.original.found.is_empty();
    }
    if remove_all {
        app.original.note = None;
        app.original.removing = Some(app.act("setup_official_uninstall", serde_json::json!({"keys": keys}), tr("Uninstall the official Craft Anything")));
    }
}

/// Removal finished: what's left is asked about again, with why it stayed.
pub fn removed(app: &mut CraftApp, result: Result<serde_json::Value, craft_anything_engine::evidence::ToolError>) {
    app.original.removing = None;
    let v = match result {
        Ok(v) => v,
        Err(e) => {
            app.original.note = Some((format!("{} {}", tr("It couldn't be uninstalled:"), e.for_people()), true));
            return;
        }
    };
    let failed = v["failed"].as_array().cloned().unwrap_or_default();
    let done: Vec<&str> = v["removed"].as_array().map(|r| r.iter().filter_map(serde_json::Value::as_str).collect()).unwrap_or_default();
    if failed.is_empty() {
        let replaced = done.iter().any(|k| k.starts_with("older:"));
        app.original.found.retain(|o| !done.contains(&o.key().as_str()));
        app.original.answered = app.original.found.is_empty();
        app.toast(
            tr(if replaced { "The older copy now opens this version." } else { "The official version was uninstalled. You're using this version." }),
            false,
        );
    } else {
        let why: Vec<&str> = failed.iter().filter_map(|f| f["error"].as_str()).collect();
        let left: Vec<&str> = failed.iter().filter_map(|f| f["key"].as_str()).collect();
        app.original.note = Some((format!("{} {}", tr("It couldn't be uninstalled:"), why.join(" ")), true));
        app.original.found.retain(|o| left.contains(&o.key().as_str()));
    }
}
