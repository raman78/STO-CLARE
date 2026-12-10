use crate::custom_widgets::dialog::{centred, escape_closes};
use std::ffi::OsStr;

pub use app_settings::{DebugSettings, Settings, WindowGeometry};
pub use columns::{ColumnVisibility, TableKind};
pub use combat_notes::{CombatNotes, MAX_NOTE_CHARS};
use eframe::{Frame, egui::*};
pub use sections::SectionChoices;

use crate::analyzer::Combat;

use self::{
    analysis::AnalysisTab, debug::DebugTab, general::GeneralTab, shortcuts::ShortcutsTab,
    upload::UploadTab, visuals::VisualsTab,
};

use super::{logging, overlay::Overlay, shortcuts::GlobalState, state::AppState};
use crate::custom_widgets::toggle::Toggle;

mod analysis;
mod app_settings;
mod columns;
mod combat_notes;
mod debug;
mod general;
mod sections;
mod shortcuts;
mod upload;
mod visuals;

pub struct SettingsWindow {
    is_open: bool,
    modified_settings: Settings,
    selected_tab: SettingsTab,
    general_tab: GeneralTab,
    analysis_tab: AnalysisTab,
    visuals_tab: VisualsTab,
    upload_tab: UploadTab,
    debug_tab: DebugTab,
    shortcuts_tab: ShortcutsTab,
    /// Title bar + frame margins, measured from the previous frame. The
    /// remembered size describes the window's *content*, so this is what has to
    /// be added to it to know how much room the whole window takes.
    window_chrome: Vec2,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    #[default]
    General,
    Analysis,
    Visuals,
    Upload,
    Shortcuts,
    Debug,
}

impl SettingsWindow {
    pub fn new(ctx: &Context, native_pixels_per_point: Option<f32>) -> Self {
        let mut visuals_tab = VisualsTab::default();
        let settings = Settings::load_or_default();
        visuals_tab.update_visuals(ctx, native_pixels_per_point, &settings);
        Self {
            is_open: false,
            modified_settings: settings.clone(),
            selected_tab: Default::default(),
            general_tab: Default::default(),
            analysis_tab: Default::default(),
            debug_tab: Default::default(),
            upload_tab: Default::default(),
            shortcuts_tab: Default::default(),
            visuals_tab,
            window_chrome: Vec2::ZERO,
        }
    }

    /// `global` is what the desktop-wide shortcut is actually doing right now,
    /// which the Shortcuts tab reports. Passed in rather than read from the
    /// settings: the settings say what was *asked* for, and the two differ
    /// exactly when the reader needs to be told.
    pub fn show(
        &mut self,
        state: &mut AppState,
        selected_combat: Option<&Combat>,
        detected_owner: Option<&str>,
        global: &GlobalState,
        ui: &mut Ui,
        frame: &Frame,
    ) {
        if ui.steady_toggle(self.is_open, "Settings").clicked() && !self.is_open {
            self.initialize(state);
        }

        self.handle_dropped_file(ui, state);
        if !self.is_open {
            return;
        }
        // Preview the overlay's opacity while the dialog is open, so the slider
        // shows what it does as it is dragged. Ok keeps it (below); Cancel puts
        // the live value back (see `discard_setting_changes`).
        state
            .overlay
            .set_opacity(self.modified_settings.visuals.overlay_opacity);
        Overlay::request_repaint(ui.ctx());
        // Restore the last size. The window is freely resizable, but capped to
        // the viewport so that expanding a collapsed section (which grows the
        // content) cannot push the window off-screen.
        let default_size = state
            .settings
            .general
            .settings_window_size
            .unwrap_or([760.0, 560.0]);
        // `Window::max_size` caps the *content*, while the title bar and frame
        // sit outside it — so the chrome has to come off here too, or the whole
        // window ends up taller than the viewport.
        let max_size = (ui.ctx().content_rect().size() - vec2(16.0, 16.0) - self.window_chrome)
            .at_least(vec2(200.0, 150.0));
        let window_response = centred(Window::new("Settings"), ui.ctx())
            .collapsible(false)
            .resizable(true)
            .default_size(default_size)
            // Wide enough for the widest thing the window has to hold: a rules
            // table with the list of live matches beside it. Dragged narrower
            // than that, the Analysis tab could only be read by scrolling it
            // sideways.
            .min_size([680.0, 300.0])
            .max_size(max_size)
            .constrain(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.steady_toggle_value(&mut self.selected_tab, SettingsTab::General, "General");
                    ui.steady_toggle_value(
                        &mut self.selected_tab,
                        SettingsTab::Analysis,
                        "Analysis",
                    );
                    ui.steady_toggle_value(&mut self.selected_tab, SettingsTab::Visuals, "Visuals");
                    ui.steady_toggle_value(&mut self.selected_tab, SettingsTab::Upload, "Upload");
                    ui.steady_toggle_value(
                        &mut self.selected_tab,
                        SettingsTab::Shortcuts,
                        "Shortcuts",
                    );
                    ui.steady_toggle_value(&mut self.selected_tab, SettingsTab::Debug, "Debug");
                });

                // Above the tabs rather than on one of them: it is not about
                // any single page, every page below it is showing a default
                // instead of what the player set, and pressing Ok would
                // otherwise write those defaults over the file without warning.
                // The whole message comes from the reading itself: what it did
                // about the file depends on whether it could be moved, and a
                // fixed preamble here would contradict the half that knows.
                if let Some(problem) = self.modified_settings.settings_file_problem() {
                    ui.colored_label(crate::app::theme::palette().warn, format!("⚠ {problem}"));
                }

                ui.separator();
                // Leave room for the separator and the Ok/Cancel row below, and
                // stop the area auto-sizing to its contents. Without both, the
                // scroll area sizes itself to everything inside it: the buttons
                // are pushed past the bottom edge and the window springs back to
                // full content height whenever it is dragged smaller.
                let bottom_bar = ui.spacing().interact_size.y + ui.spacing().item_spacing.y * 4.0;
                // A tab may want a standing bar of its own under the scroll
                // area — the Analysis tab's clash bar. Its room is kept here,
                // with the Ok/Cancel row's, or the scroll area would take it
                // and the bar would be pushed off the bottom of the window.
                let tab_footer = match self.selected_tab {
                    SettingsTab::Analysis => self.analysis_tab.footer_height(ui),
                    _ => 0.0,
                };
                ScrollArea::both()
                    // Only the height is pinned. Pinned width made the contents
                    // as wide as the view, which the vertical bar had just made
                    // narrower — so every tab drew a horizontal bar for the few
                    // points it overflowed by, under contents that fitted.
                    .auto_shrink([true, false])
                    .max_height((ui.available_height() - bottom_bar - tab_footer).at_least(80.0))
                    .show(ui, |ui| match self.selected_tab {
                        SettingsTab::General => self.general_tab.show(
                            &mut self.modified_settings,
                            detected_owner,
                            ui,
                            frame,
                        ),
                        SettingsTab::Analysis => self.analysis_tab.show(
                            &mut self.modified_settings,
                            selected_combat,
                            ui,
                            frame,
                        ),
                        SettingsTab::Visuals => {
                            self.visuals_tab.show(&mut self.modified_settings, ui)
                        }
                        SettingsTab::Upload => {
                            self.upload_tab.show(&mut self.modified_settings, ui)
                        }
                        SettingsTab::Shortcuts => {
                            self.shortcuts_tab
                                .show(&mut self.modified_settings, global, ui)
                        }
                        SettingsTab::Debug => self.debug_tab.show(&mut self.modified_settings, ui),
                    });

                if self.selected_tab == SettingsTab::Analysis {
                    self.analysis_tab.show_footer(ui);
                }

                ui.separator();

                ui.horizontal(|ui| {
                    if ui.button("Ok").clicked() {
                        self.apply_setting_changes(state);
                    }

                    // Escape is Cancel. Asked after the tab's contents are drawn,
                    // so a popup opened inside one of them takes the key first.
                    if ui.button("Cancel").clicked() || escape_closes(ui.ctx()) {
                        self.discard_setting_changes(ui, state);
                    }
                });

                // The content size, which is what `default_size` expects back.
                ui.min_rect().size()
            });

        // Remember the current size (persisted with the app settings on apply and
        // on exit). Written to both the working copy and the live settings so it
        // survives regardless of whether the dialog is closed with Ok or Cancel.
        if let Some(window_response) = window_response {
            let Some(content_size) = window_response.inner else {
                return;
            };
            // Measure the chrome for the next frame's cap.
            self.window_chrome = window_response.response.rect.size() - content_size;
            // Store the *content* size. Storing the outer size instead fed the
            // title bar back in as content on the next launch, so the window
            // grew by its own title bar every time the app was restarted.
            let size = [content_size.x, content_size.y];
            if state.settings.general.settings_window_size != Some(size) {
                self.modified_settings.general.settings_window_size = Some(size);
                state.settings.general.settings_window_size = Some(size);
            }
        }
    }

    fn handle_dropped_file(&mut self, ui: &mut Ui, state: &mut AppState) {
        ui.ctx().input(|i| {
            let file = i.raw.dropped_files.last().and_then(|f| f.path.as_ref());
            if let Some(file) = file {
                if file.extension() != Some(OsStr::new("log")) {
                    return;
                }
                if !self.is_open {
                    self.initialize(state);
                }
                self.modified_settings.analysis.combatlog_file = file.to_string_lossy().into();
                self.apply_setting_changes(state);
            }
        });
    }

    /// Opens the window on whichever tab it was last left on, as the keyboard
    /// shortcut asks for it.
    ///
    /// A window already open is left exactly as it is — not closed, and not
    /// re-initialized. The window is left by Ok or Cancel, which is what the
    /// toolbar button does too (its toggle only opens), and a key that threw
    /// away a half-written rule would be a trap.
    pub fn open(&mut self, state: &AppState) {
        if !self.is_open {
            self.initialize(state);
        }
    }

    /// The same, on the grouping rules themselves.
    ///
    /// Both steps are needed: the Analysis tab holds four rule sets as sections
    /// of its own and opens on Combat Names, so stopping at the tab would land
    /// the reader on a different rule set from the one the key names.
    /// Merging was turned off from the window that says it is paused. The
    /// working copy is taken when this window opens, so without this an OK
    /// pressed in a window already open would turn it back on.
    pub fn merging_turned_off(&mut self) {
        self.modified_settings.analysis.consolidate_combatlog = false;
    }

    pub fn open_grouping(&mut self, state: &AppState) {
        self.open(state);
        self.selected_tab = SettingsTab::Analysis;
        self.analysis_tab.show_custom_grouping();
    }

    fn initialize(&mut self, state: &AppState) {
        self.is_open = true;
        self.modified_settings = state.settings.clone();
    }

    fn apply_setting_changes(&mut self, state: &mut AppState) {
        self.is_open = false;
        // The two halves cost wildly different amounts, so they are gated
        // separately:
        //
        // - `set_settings` replaces the `Analyzer`, which re-parses the whole
        //   combat log from scratch (seconds on a large one). Only the analysis
        //   settings can invalidate it — the analyzer is never given `general`.
        // - `refresh` reuses the existing analyzer and only reads what the log
        //   has grown by, then re-sends the result so the views rebuild.
        //
        // A `general` change still needs the second one, because the tables bake
        // `more_decimals` into their formatted strings when they are built
        // (`ShieldAndHullTextValue::new`) rather than at draw time. It must not
        // trigger the first: moving the overlay writes `overlay_position` into
        // `general` every frame, so applying any setting after nudging the
        // overlay used to re-parse the entire log for nothing.
        let analysis_changed = self.modified_settings.analysis != state.settings.analysis;
        let general_changed = self.modified_settings.general != state.settings.general;
        // Visuals reach the overlay too — it carries its own opacity — but they
        // must not drag in the re-analysis the other two trigger below.
        let visuals_changed = self.modified_settings.visuals != state.settings.visuals;

        if analysis_changed || general_changed || visuals_changed {
            state.overlay.settings_changed(&self.modified_settings);
        }
        if analysis_changed {
            state
                .analysis_handler
                .set_settings(self.modified_settings.analysis.clone());
        }
        if analysis_changed || general_changed {
            state.analysis_handler.refresh();
        }

        if self.modified_settings.auto_refresh != state.settings.auto_refresh {
            state
                .analysis_handler
                .set_auto_refresh_interval(self.modified_settings.auto_refresh.interval_seconds);
            state
                .analysis_handler
                .enable_auto_refresh(self.modified_settings.auto_refresh.enable);
        }

        // Logging is switched here rather than at the next start: the log is
        // wanted for whatever is happening now (see `logging::apply`).
        if self.modified_settings.debug != state.settings.debug {
            logging::apply(&self.modified_settings.debug);
        }

        keep_what_the_window_does_not_edit(&mut self.modified_settings, &state.settings);
        state.settings = self.modified_settings.clone();
        self.modified_settings.save();
    }

    fn discard_setting_changes(&mut self, ui: &Ui, state: &AppState) {
        self.is_open = false;
        if self.modified_settings.visuals != state.settings.visuals {
            self.visuals_tab.update_visuals(
                ui.ctx(),
                ui.ctx().native_pixels_per_point(),
                &state.settings,
            );
        }
        // Unconditional, unlike the theme above: the overlay has been showing a
        // live preview of the working copy for as long as the dialog was open,
        // so the live value goes back whether or not anything else changed.
        state
            .overlay
            .set_opacity(state.settings.visuals.overlay_opacity);
        Overlay::request_repaint(ui.ctx());

        self.modified_settings = state.settings.clone();
    }
}

/// Copies into the window's working copy the parts of the settings it never
/// edits, from the live ones, before the working copy replaces them on OK.
///
/// The window is not modal: while it is open the main window stays usable,
/// and these parts are changed there — a column hidden from the Columns menu,
/// a note typed above the tabs, Averages switched on in Compare, a row moved
/// to another section. The working copy was taken when the window opened, so
/// without this OK would silently undo every one of those made meanwhile.
///
/// A part of the settings the window does not edit and the main window does
/// belongs here. The window geometry and the overlay's place are kept another
/// way (`App::save_window_geometry`, `App::on_exit`).
fn keep_what_the_window_does_not_edit(working: &mut Settings, live: &Settings) {
    working.columns = live.columns.clone();
    working.combat_notes = live.combat_notes.clone();
    working.compare = live.compare.clone();
    working.sections = live.sections.clone();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analyzer::DamageSection;

    /// What the main window changed while the settings window was open
    /// survives OK, and what the settings window changed is still applied.
    #[test]
    fn ok_keeps_what_the_main_window_changed_meanwhile() {
        let opened = Settings::default();
        let mut working = opened.clone();
        working.general.more_decimals = !opened.general.more_decimals;

        let mut live = opened.clone();
        live.columns
            .set_shown(TableKind::Damage, "Resistance %", false);
        live.combat_notes
            .set("2026-11-04 09:48:23.000", "FAW build");
        live.compare.show_averages = !opened.compare.show_averages;
        live.sections
            .set("Kinetic Cutting Beam", Some(DamageSection::Weapons));

        keep_what_the_window_does_not_edit(&mut working, &live);

        assert_eq!(live.columns, working.columns, "a hidden column came back");
        assert_eq!(live.combat_notes, working.combat_notes, "a note was lost");
        assert_eq!(live.compare, working.compare, "a Compare choice was undone");
        assert_eq!(live.sections, working.sections, "a moved row went back");
        assert_ne!(
            opened.general.more_decimals, working.general.more_decimals,
            "what the window itself changed has to be applied"
        );
    }
}
