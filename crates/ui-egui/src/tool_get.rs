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
/// The look runs in the background, never while a frame is drawn (it reads many folders).
const FRESH: Duration = Duration::from_secs(30);

/// Where each tool was found, the last time we looked.
#[derive(Debug, Default)]
pub struct ToolLook {
    at: Option<Instant>,
    found: HashMap<&'static str, Option<PathBuf>>,
    /// A look is running in the background.
    looking: bool,
    /// Something changed while a look ran (an install finished): look again after it.
    again: bool,
    /// Installs running now, by engine id, with their job.
    pub installing: Vec<(&'static str, u64)>,
    /// What the person typed in the tools' search box.
    pub search: String,
}

impl ToolLook {
    /// Look again at the next frame (after an install).
    pub fn forget(&mut self) {
        self.at = None;
        self.again = self.looking;
    }
}

/// Where the tool `id` was found at the last look; an old look starts a new one in the background.
/// `None` inside: not looked at yet.
fn found(app: &mut CraftApp, id: &'static str) -> Option<Option<PathBuf>> {
    if !app.tools.looking && app.tools.at.is_none_or(|at| at.elapsed() > FRESH) {
        app.tools.looking = true;
        let settings = app.settings.clone();
        app.jobs.spawn("Look for tools", false, move |_| {
            let found = craft_anything_engines::ENGINES.iter().map(|e| (e.id, settings.engine_path(e.id))).collect();
            Ok(crate::Done::ToolsFound(found))
        });
    }
    // While looking again, the last look still shows (no flicker back to "Looking…").
    (app.tools.at.is_some() || !app.tools.found.is_empty()).then(|| app.tools.found.get(id).cloned().flatten())
}

/// The background look finished.
pub fn looked(app: &mut CraftApp, found: HashMap<&'static str, Option<PathBuf>>) {
    app.tools.found = found;
    app.tools.looking = false;
    // A look that started before an install may have missed it: the next frame looks again.
    app.tools.at = if std::mem::take(&mut app.tools.again) { None } else { Some(Instant::now()) };
}

/// Whether winget, Windows' own installer, is on this computer (looked for once).
pub fn winget_here() -> bool {
    static HERE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *HERE.get_or_init(|| cfg!(windows) && craft_anything_platform::which("winget").is_some())
}

/// The winget packages that install `id` here (the main one first), if winget can.
pub fn winget_packages(id: &str) -> Option<Vec<&'static str>> {
    let g = get_tools::getting(id)?;
    let main = g.winget.filter(|_| winget_here())?;
    Some(std::iter::once(main).chain(g.with.iter().copied()).collect())
}

/// Whether the tool `id` installs from here: winget, pip, `dotnet tool`, npm or cargo (with the
/// engine that installs it found at the last look), or Craft Anything's own checked download.
fn can_install(app: &CraftApp, id: &str) -> bool {
    let has = |e: &str| app.tools.found.get(e).is_some_and(Option::is_some);
    winget_packages(id).is_some()
        || craft_anything_engines::engine(id).is_some_and(|e| e.host_pin().is_some())
        || cfg!(windows) && get_tools::getting(id).and_then(|g| g.via).is_some_and(|v| has(v.needs()))
}

/// Start installing the tool `id` the best way this computer allows; with no way, its page opens.
/// Many can be started at once: they install one after another.
pub fn install(app: &mut CraftApp, ui: &Ui, id: &'static str) {
    let Some(e) = craft_anything_engines::engine(id) else { return };
    if app.tools.installing.iter().any(|(i, _)| *i == id) {
        return;
    }
    let name = e.name;
    // Through the engines_install tool, as from the CLI or an agent: winget or pip for most
    // programs, Craft Anything's own checked download for the rest.
    let job = if can_install(app, id) {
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
    if !app.tools.installing.is_empty() {
        let running: Vec<u64> = app.jobs.running().map(|j| j.id).collect();
        app.tools.installing.retain(|(_, job)| running.contains(job));
    }
    if let Some((_, job)) = app.tools.installing.iter().find(|(i, _)| *i == id) {
        // What the install says now: waiting for the one before it, or its own step.
        let said = app.jobs.running().find(|j| j.id == *job).and_then(|j| j.progress.lock().ok().and_then(|p| p.as_ref().map(|p| p.message.clone())));
        let waiting = said.as_deref().is_some_and(|m| m.starts_with("Waiting"));
        ui.add(crate::widgets::Spinner::new().size(theme::icon::SM).color(t.accent));
        let label = ui.label(RichText::new(tr(if waiting { "Waiting…" } else { "Installing…" })).color(t.text_dim).size(theme::CAPTION));
        if let Some(m) = said {
            label.on_hover_text(tr(&m));
        }
        return;
    }
    match found(app, id) {
        None => {
            ui.add(crate::widgets::Spinner::new().size(theme::icon::SM).color(t.accent));
            ui.label(RichText::new(tr("Looking…")).color(t.text_dim).size(theme::CAPTION));
        }
        Some(Some(path)) => {
            icons::show(ui, "check", theme::icon::SM, t.success);
            ui.label(RichText::new(tr("Installed")).color(t.success).size(theme::CAPTION)).on_hover_text(path.display().to_string());
        }
        Some(None) => {
            if can_install(app, id) {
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

/// Whether the tool `id` was found at the last look (without starting a new look).
pub fn is_found(app: &CraftApp, id: &str) -> bool {
    app.tools.found.get(id).is_some_and(Option::is_some)
}

/// Whether the tool `id` matches what was typed in the search box (its id, name or purpose, in
/// English or in the person's language). An empty search matches everything.
pub fn matches(id: &str, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let Some(e) = craft_anything_engines::engine(id) else { return id.contains(query) };
    [id.to_string(), e.name.to_lowercase(), e.needed_for.to_lowercase(), tr(e.name).to_lowercase(), tr(e.needed_for).to_lowercase()]
        .iter()
        .any(|s| s.contains(query))
}

/// The tools `ids` in their groups, in the groups' order; tools of no group come last.
pub fn grouped(ids: &[&'static str]) -> Vec<(&'static str, Vec<&'static str>)> {
    let mut out: Vec<(&'static str, Vec<&'static str>)> = Vec::new();
    for id in ids {
        let group = get_tools::group(id);
        match out.iter_mut().find(|(g, _)| *g == group) {
            Some((_, members)) => members.push(id),
            None => out.push((group, vec![id])),
        }
    }
    out.sort_by_key(|(g, _)| get_tools::GROUPS.iter().position(|(name, _)| name == g).unwrap_or(usize::MAX));
    out
}

/// The essential tools that aren't a "Build with" choice of their own, for Settings → Engines.
pub fn essentials_without_builder() -> impl Iterator<Item = &'static get_tools::Getting> {
    let builders: Vec<&str> = craft_anything_engines::game::Builder::ALL.iter().filter_map(|b| b.tool()).collect();
    get_tools::GETTING.iter().filter(move |g| g.essential && !builders.contains(&g.id))
}
