//! Telling the reader that merging the game's rotated logs is paused, and what
//! they can do about it. The pause itself is `log_consolidation`'s: it stops
//! appending to `combatlog.log` while that file holds a stray copy it could not
//! cut off, so nothing is counted twice.
//!
//! What the reader notices of a pause is only an absence — new fights do not
//! turn up — and every cause of one lies outside the program, where only they
//! can deal with it. So the window opens by itself, once per pause, says what
//! will be missing and how to fix this particular cause, and offers the way
//! out. A marker in the toolbar stays for as long as the pause does and opens
//! the window again; a window re-opening on every refresh would be shut
//! unread.

use eframe::egui::*;

use crate::app::{
    log_consolidation::{MergePause, PauseCause},
    theme, tuning,
};
use crate::custom_widgets::tooltip::CloseTooltip;

/// What the reader chose in the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergePauseAction {
    /// Look again now rather than at the next refresh.
    TryAgain,
    /// Drop a damaged note and carry on — the only way out of that cause.
    Repair,
    /// Stop merging altogether.
    TurnMergingOff,
}

#[derive(Default)]
pub struct MergePauseWindow {
    open: bool,
    /// The pause the window last opened itself for, so it does so once per
    /// pause and not on every frame the pause lasts.
    opened_for: Option<MergePause>,
}

impl MergePauseWindow {
    /// Follows the pause the analysis thread reports: opens for a new one,
    /// closes when merging runs again.
    pub fn follow(&mut self, pause: Option<&MergePause>) {
        match pause {
            None => {
                self.open = false;
                self.opened_for = None;
            }
            Some(pause) if self.opened_for.as_ref() != Some(pause) => {
                self.open = true;
                self.opened_for = Some(pause.clone());
            }
            Some(_) => {}
        }
    }

    /// The toolbar marker, drawn while merging is paused. Clicking it brings
    /// the window back after it was closed.
    pub fn show_marker(&mut self, ui: &mut Ui) {
        let marker = RichText::new("⚠ New fights not being added").color(theme::palette().warn);
        if ui
            .button(marker)
            .hover("Click for what happened and how to fix it.")
            .clicked()
        {
            self.open = true;
        }
    }

    pub fn show(&mut self, pause: &MergePause, ctx: &Context) -> Option<MergePauseAction> {
        if !self.open {
            return None;
        }
        let mut action = None;
        let mut open = true;
        Window::new("Your new fights are not being added")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_max_width(tuning::MERGE_PAUSE_WINDOW_WIDTH);
                ui.label(what_happened(pause.cause));
                ui.add_space(6.0);
                ui.label(
                    "Joining is paused so that nothing is counted twice. Fights already in \
                     the list are safe; fights you play from now on will not show up until \
                     this is solved.",
                );
                ui.add_space(10.0);
                ui.label(RichText::new("How to fix it").strong());
                ui.label(how_to_fix(pause.cause));
                ui.add_space(10.0);
                ui.label(RichText::new(format!("File: {}", pause.file.display())).weak());
                ui.label(RichText::new(format!("System message: {}", pause.detail)).weak());
                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    if pause.cause == PauseCause::DamagedNote {
                        if ui
                            .button("Repair and continue")
                            .hover(
                                "Throw the damaged note away and carry on joining. At worst, \
                                 one short piece of a fight may then appear twice.",
                            )
                            .clicked()
                        {
                            action = Some(MergePauseAction::Repair);
                        }
                    } else if ui
                        .button("Try again now")
                        .hover("Check again straight away rather than at the next refresh.")
                        .clicked()
                    {
                        action = Some(MergePauseAction::TryAgain);
                    }
                    if ui
                        .button("Turn merging off")
                        .hover(
                            "Stop joining the hourly files. New fights then stay in the \
                             game's hourly log files, which you would have to open one by one. \
                             It can be turned back on in Settings → General.",
                        )
                        .clicked()
                    {
                        action = Some(MergePauseAction::TurnMergingOff);
                    }
                    if ui.button("Close").clicked() {
                        self.open = false;
                    }
                });
            });
        if !open {
            self.open = false;
        }
        action
    }
}

/// The first paragraph: what went wrong, in terms of what the reader knows.
fn what_happened(cause: PauseCause) -> &'static str {
    match cause {
        PauseCause::DamagedNote => {
            "The game starts a new log file every hour, and STO-CLARE joins them into one \
             file, combatlog.log. It keeps a small note of how far it has got. That note is \
             damaged, so it cannot tell where the joined file ends cleanly."
        }
        _ => {
            "The game starts a new log file every hour, and STO-CLARE joins them into one \
             file, combatlog.log. The last join failed part way, and the half-written piece \
             could not be removed again."
        }
    }
}

/// What the reader can do about this particular cause.
fn how_to_fix(cause: PauseCause) -> &'static str {
    match cause {
        PauseCause::DiskFull => {
            "The disk holding your game logs is full. Free some space on it, then press \
             Try again now — or just wait: joining checks again on every refresh."
        }
        PauseCause::HeldByAnotherProgram => {
            "Another program has combatlog.log open and will not let it be changed — most \
             often an antivirus scan, a backup tool or a text editor. Close that program or \
             let the scan finish, then press Try again now."
        }
        PauseCause::NotAllowed => {
            "STO-CLARE is not allowed to change combatlog.log. Check that the file is not \
             marked read-only and that it belongs to you, then press Try again now. On \
             Windows an antivirus or backup tool holding the file can look the same, so \
             closing those is worth a try too."
        }
        PauseCause::DamagedNote => {
            "This cannot be fixed by hand. Press Repair and continue: the damaged note is \
             thrown away and joining carries on. At worst, one short piece of a fight may \
             then appear twice in combatlog.log."
        }
        PauseCause::Other => {
            "Something unexpected stopped it; the system's message below says what. Once \
             that is dealt with, press Try again now. If it keeps happening, turn merging \
             off and let us know."
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{Harness, kittest::Queryable};
    use std::path::PathBuf;

    const TITLE: &str = "Your new fights are not being added";

    /// What a frame of the main window does with the pause: follow it, draw
    /// the marker, draw the window, and keep what the reader chose.
    struct Screen {
        window: MergePauseWindow,
        pause: Option<MergePause>,
        chosen: Vec<MergePauseAction>,
    }

    fn screen(cause: PauseCause) -> Harness<'static, Screen> {
        let state = Screen {
            window: MergePauseWindow::default(),
            pause: Some(pause(cause)),
            chosen: Vec::new(),
        };
        let mut harness = Harness::new_ui_state(
            |ui, screen: &mut Screen| {
                screen.window.follow(screen.pause.as_ref());
                if screen.pause.is_some() {
                    screen.window.show_marker(ui);
                }
                if let Some(pause) = &screen.pause
                    && let Some(action) = screen.window.show(pause, ui.ctx())
                {
                    screen.chosen.push(action);
                }
            },
            state,
        );
        harness.run();
        harness
    }

    #[test]
    fn close_shuts_the_window_and_the_marker_brings_it_back() {
        let mut harness = screen(PauseCause::DiskFull);
        assert!(
            harness.query_by_label(TITLE).is_some(),
            "it opens by itself"
        );

        harness.get_by_label("Close").click();
        harness.run();
        assert!(
            harness.query_by_label(TITLE).is_none(),
            "Close must close it"
        );
        assert!(harness.state().chosen.is_empty(), "Close is not a choice");

        // A few more frames of the same pause: it must stay closed.
        harness.run();
        assert!(harness.query_by_label(TITLE).is_none());

        harness.get_by_label("⚠ New fights not being added").click();
        harness.run();
        assert!(
            harness.query_by_label(TITLE).is_some(),
            "the marker reopens it"
        );
    }

    #[test]
    fn the_buttons_report_what_the_reader_chose() {
        let mut harness = screen(PauseCause::HeldByAnotherProgram);
        assert!(harness.query_by_label("Repair and continue").is_none());
        harness.get_by_label("Try again now").click();
        harness.run();
        harness.get_by_label("Turn merging off").click();
        harness.run();
        assert_eq!(
            harness.state().chosen,
            [MergePauseAction::TryAgain, MergePauseAction::TurnMergingOff]
        );
    }

    /// For a damaged note, retrying would change nothing; the window offers
    /// the repair instead.
    #[test]
    fn a_damaged_note_offers_repair_instead_of_retry() {
        let mut harness = screen(PauseCause::DamagedNote);
        assert!(harness.query_by_label("Try again now").is_none());
        harness.get_by_label("Repair and continue").click();
        harness.run();
        assert_eq!(harness.state().chosen, [MergePauseAction::Repair]);
    }

    /// The pause over, window and marker go together.
    #[test]
    fn window_and_marker_go_when_merging_resumes() {
        let mut harness = screen(PauseCause::DiskFull);
        harness.state_mut().pause = None;
        harness.run();
        assert!(harness.query_by_label(TITLE).is_none());
        assert!(
            harness
                .query_by_label("⚠ New fights not being added")
                .is_none()
        );
    }

    fn pause(cause: PauseCause) -> MergePause {
        MergePause {
            cause,
            detail: "No space left on device (os error 28)".into(),
            file: PathBuf::from("combatlog.log"),
        }
    }

    /// Once per pause: a window that came back on every frame could not be
    /// closed, and one that never came back would leave only the marker.
    #[test]
    fn the_window_opens_once_per_pause_and_goes_with_it() {
        let mut window = MergePauseWindow::default();
        window.follow(Some(&pause(PauseCause::DiskFull)));
        assert!(window.open, "a new pause opens the window");

        window.open = false; // closed by the reader
        window.follow(Some(&pause(PauseCause::DiskFull)));
        assert!(!window.open, "the same pause must not reopen it");

        window.follow(Some(&pause(PauseCause::NotAllowed)));
        assert!(window.open, "a different cause is news");

        window.follow(None);
        assert!(!window.open, "the window goes when merging resumes");
        window.follow(Some(&pause(PauseCause::NotAllowed)));
        assert!(window.open, "a pause after a resume is a new one");
    }
}
