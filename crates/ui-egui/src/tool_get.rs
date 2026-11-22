//! Settings → Engines' tools (this unofficial version): whether each is on this computer, and a
//! button that installs it with winget (Windows' own installer), Craft Anything's own checked
//! download, or its download page.

use crate::i18n::{tr, trf};
use crate::{CraftApp, icons, theme, widgets};
use craft_anything_engines::get_tools;
use egui::{RichText, Ui};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// How long a look around the computer is trusted: an install made outside the app shows by then.
const FRESH: Duration = Duration::from_secs(5);

/// Where each tool was found, the last time we looked.
#[derive(Debug, Default)]
pub struct ToolLook {
    at: Option<Instant>,
    found: HashMap<&'static str, Option<PathBuf>>,
    /// Installs running now, by engine id, with their job.
    pub installing: Vec<(&'static str, u64)>,
}

impl ToolLook {
    /// Look again at the next frame (after an install).
    pub fn forget(&mut self) {
        self.at = None;
    }
}

/// Where the tool `id` is, looking again when the last look is old.
pub fn found(app: &mut CraftApp, id: &'static str) -> Option<PathBuf> {
    if app.tools.at.is_none_or(|at| at.elapsed() > FRESH) {
        let mut found = HashMap::new();
        for e in craft_anything_engines::ENGINES {
            found.insert(e.id, app.settings.engine_path(e.id));
        }
        app.tools.found = found;
        app.tools.at = Some(Instant::now());
    }
    app.tools.found.get(id).cloned().flatten()
}

/// Whether winget, Windows' own installer, is on this computer.
pub fn winget_here() -> bool {
    cfg!(windows) && craft_anything_platform::which("winget").is_some()
}

/// The winget packages that install `id` here (the main one first), if winget can.
pub fn winget_packages(id: &str) -> Option<Vec<&'static str>> {
    let g = get_tools::getting(id)?;
    let main = g.winget.filter(|_| winget_here())?;
    Some(std::iter::once(main).chain(g.with.iter().copied()).collect())
}

/// Start installing the tool `id` the best way this computer allows; with no way, its page opens.
pub fn install(app: &mut CraftApp, ui: &Ui, id: &'static str) {
    let Some(e) = craft_anything_engines::engine(id) else { return };
    if app.tools.installing.iter().any(|(i, _)| *i == id) {
        return;
    }
    let name = e.name;
    // Through the engines_install tool, as from the CLI or an agent: winget for most programs,
    // Craft Anything's own checked download for the rest.
    let job = if winget_packages(id).is_some() || e.host_pin().is_some() {
        app.act("engines_install", serde_json::json!({"engine": id}), trf("Installing {name}", &[("name", name)]))
    } else {
        if let Some(page) = get_tools::getting(id).map(|g| g.page) {
            ui.ctx().open_url(egui::OpenUrl::new_tab(page));
        }
        return;
    };
    app.tools.installing.push((id, job));
}

/// An install from the engines_install tool finished: look again, and say how it went.
pub fn installed(app: &mut CraftApp, params: &serde_json::Value, result: Result<serde_json::Value, craft_anything_engine::evidence::ToolError>) {
    let id = params["engine"].as_str().unwrap_or_default();
    app.tools.installing.retain(|(i, _)| *i != id);
    app.tools.forget();
    let name = craft_anything_engines::engine(id).map_or(id, |e| e.name).to_string();
    match result {
        Ok(v) if v["restart_may_be_needed"].as_bool() == Some(true) => {
            app.toast(trf("{name} was installed. If it isn't found yet, restart Craft Anything.", &[("name", &name)]), false)
        }
        Ok(_) => app.toast(trf("{name} is ready.", &[("name", &name)]), false),
        Err(e) => app.toast(e.for_people(), true),
    }
    app.refresh_game_engines();
}

/// The tool's state on one line: found (where, on hover), installing, or a button to get it.
pub fn status(app: &mut CraftApp, ui: &mut Ui, id: &'static str) {
    let t = crate::theme::Tokens::get(ui.ctx());
    // A job that ended without telling us (failed or cancelled) no longer counts as installing.
    let running: Vec<u64> = app.jobs.running().map(|j| j.id).collect();
    app.tools.installing.retain(|(_, job)| running.contains(job));
    if app.tools.installing.iter().any(|(i, _)| *i == id) {
        ui.add(crate::widgets::Spinner::new().size(theme::icon::SM).color(t.accent));
        ui.label(RichText::new(tr("Installing…")).color(t.text_dim).size(theme::CAPTION));
        return;
    }
    match found(app, id) {
        Some(path) => {
            icons::show(ui, "check", theme::icon::SM, t.success);
            ui.label(RichText::new(tr("Installed")).color(t.success).size(theme::CAPTION)).on_hover_text(path.display().to_string());
        }
        None => {
            let can = winget_packages(id).is_some() || craft_anything_engines::engine(id).is_some_and(|e| e.host_pin().is_some());
            if can {
                if widgets::secondary(ui, Some("download"), "Install").clicked() {
                    install(app, ui, id);
                }
            } else if get_tools::getting(id).is_some() {
                if widgets::secondary(ui, Some("external-link"), "Download page").clicked() {
                    install(app, ui, id);
                }
            } else {
                ui.label(RichText::new(tr("Not found")).color(t.text_faint).size(theme::CAPTION));
            }
        }
    }
}

/// The essential tools that aren't a "Build with" choice of their own, for Settings → Engines.
pub fn essentials_without_builder() -> impl Iterator<Item = &'static get_tools::Getting> {
    let builders: Vec<&str> = craft_anything_engines::game::Builder::ALL.iter().filter_map(|b| b.tool()).collect();
    get_tools::GETTING.iter().filter(move |g| g.essential && !builders.contains(&g.id))
}
