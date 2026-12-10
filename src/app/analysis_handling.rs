use std::{
    fs::File,
    io::Write,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    time::{Instant, SystemTime},
};

use chrono::Duration;
use crossbeam_channel::{Receiver, RecvTimeoutError, Sender, unbounded};
use eframe::egui::{Context, ViewportId};
use log::info;
use notify::{RecommendedWatcher, Watcher, recommended_watcher};

use crate::{
    analyzer::{Analyzer, Combat, CombatSummaries, settings::AnalysisSettings},
    unwrap_or_return,
};

use super::{
    job::{JobProgress, JobStatus, Phase},
    log_consolidation::{Consolidator, MergePause},
};

pub struct AnalysisHandler {
    tx: Sender<Instruction>,
    rx: Receiver<AnalysisInfo>,
    is_busy: Arc<AtomicBool>,
    /// What the thread is doing, where that is worth showing and stopping. See
    /// [`crate::app::job`].
    job: Arc<JobStatus>,
    /// Why merging the game's rotated logs is paused, if it is. See
    /// [`AnalysisContext::tick_consolidator`].
    merge_pause: Arc<Mutex<Option<MergePause>>>,
    id: u32,
    id_counter: Arc<AtomicU32>,
}

struct AnalysisContext {
    instruction_rx: Receiver<Instruction>,
    instruction_tx: Sender<Instruction>,
    handlers: Vec<HandlerContext>,
    analyzer: Option<Analyzer>,
    ctx: Context,
    is_busy: Arc<AtomicBool>,
    job: Arc<JobStatus>,
    auto_refresh_interval: Duration,
    auto_refresh: Option<AutoRefreshContext>,
    // Size of the log at the last refresh we notified about; used to skip
    // no-op refreshes so auto refresh doesn't rebuild the view when nothing
    // changed. Reset whenever the analyzer is (re)built.
    last_file_size: Option<u64>,
    // Merges STO's rotating logs into one file the analyzer reads (see
    // set_analyzer); None when disabled or nothing to merge.
    consolidator: Option<Consolidator>,
    // The consolidator's reason for pausing, copied out after every pass for
    // the window to show; shared with every AnalysisHandler.
    merge_pause: Arc<Mutex<Option<MergePause>>>,
}

#[derive(Debug)]
struct HandlerContext {
    tx: Sender<AnalysisInfo>,
    /// Follow the log as it grows, combat and all: this handler is put on the
    /// newest fight whenever one appears. What the "Auto Refresh" setting turns
    /// on, and what the overlay always wants.
    auto_refresh: bool,
    /// Follow the log as it grows, but only for the *list* of combats — the
    /// fight on screen is left alone. What the main window's combats panel
    /// wants: a list that is never out of date, under a view that only moves
    /// when the reader moves it.
    list_refresh: bool,
    id: u32,
    viewport: ViewportId,
}

struct AutoRefreshContext {
    _watcher: RecommendedWatcher,
    state: AutoRefreshState,
    interval: Duration,
    last_refresh: SystemTime,
}

enum AutoRefreshState {
    Idle,
    /// The log changed less than one interval ago, so the refresh waits until
    /// this moment. The run loop waits for it on the instruction channel, which
    /// is also what cancels it: anything that refreshes in the meantime puts the
    /// state back to `Idle` and the deadline is simply forgotten.
    RefreshDue(Instant),
}

enum Instruction {
    Refresh(bool),
    // Re-read the log but only send back the combats list to the requesting
    // handler, so the main view's currently-open combat is left untouched.
    RefreshCombatsList(u32),
    AutoRefresh,
    GetCombat(usize, u32),
    GetCombats(Vec<usize>, u32),
    ReadOneLog(PathBuf, u32),
    KeepCombats(Vec<usize>),
    SaveCombat(usize, PathBuf),
    EnableAutoRefresh(bool, u32),
    EnableListRefresh(bool, u32),
    SetAutoRefreshInterval(f64),
    AddHandler(HandlerContext),
    RemoveHandler(u32),
    SetSettings(Arc<AnalysisSettings>),
    RepairMergeNote,
}

#[derive(Clone)]
pub enum AnalysisInfo {
    Combat(Arc<Combat>),
    // Several combats fetched together, each with its index in the combats
    // list so the caller can tell them apart, and what they were asked for.
    Combats(Vec<(usize, Arc<Combat>)>),
    Refreshed {
        latest_combat: Arc<Combat>,
        /// Every combat in the log, oldest first — one entry each, carrying
        /// everything a list of fights shows or filters by.
        combats: CombatSummaries,
        file_size: Option<u64>,
    },
    // Like `Refreshed`, but without a combat to switch the main view to. Used
    // by the combats panel following the log as it grows, by the "Clear Log
    // File" dialog and by the compare view, so all three see the current list
    // without moving off the combat being viewed.
    CombatsListRefreshed {
        combats: CombatSummaries,
        file_size: Option<u64>,
    },
    /// A log read on its own, without the analyzer moving off the one it holds:
    /// a run fetched from the ladder, which is a fight of somebody else's and
    /// has no business replacing the reader's log to be looked at.
    OneLog {
        path: PathBuf,
        /// The fight in it, or `None` when it holds none the analyzer would
        /// keep — a log that could not be read, or one with no damage in it.
        combat: Option<Arc<Combat>>,
    },
    RefreshError,
}

impl AnalysisHandler {
    pub fn new(
        settings: AnalysisSettings,
        ctx: Context,
        auto_refresh_interval_seconds: f64,
        enable_auto_refresh: bool,
    ) -> Self {
        let (instruction_tx, instruction_rx) = unbounded();
        let (info_tx, info_rx) = unbounded();
        let is_busy = Arc::new(AtomicBool::new(false));
        let job = Arc::new(JobStatus::default());
        let handler_ctx = HandlerContext {
            list_refresh: false,
            auto_refresh: enable_auto_refresh,
            id: 0,
            tx: info_tx,
            viewport: ViewportId::ROOT,
        };

        let mut analysis_context = AnalysisContext::new(
            instruction_rx,
            handler_ctx,
            instruction_tx.clone(),
            settings,
            ctx,
            is_busy.clone(),
            job.clone(),
            auto_refresh_interval_seconds,
        );
        let merge_pause = analysis_context.merge_pause.clone();
        std::thread::spawn(move || {
            analysis_context.run();
        });
        Self {
            tx: instruction_tx,
            rx: info_rx,
            is_busy,
            job,
            merge_pause,
            id: 0,
            id_counter: AtomicU32::new(1).into(),
        }
    }

    pub fn is_busy(&self) -> bool {
        self.is_busy.load(Ordering::Relaxed)
    }

    /// Why merging the game's rotated logs is paused — new fights do not turn
    /// up meanwhile, and the reader is the one who can fix it. `None` while it
    /// runs or is switched off.
    pub fn merge_pause(&self) -> Option<MergePause> {
        self.merge_pause.lock().ok().and_then(|p| p.clone())
    }

    /// The reader's answer to a damaged merge note: drop it and carry on. See
    /// [`Consolidator::repair_damaged_note`]. The combats list is read again
    /// after it, so the fights merging lets through show up.
    pub fn repair_merge_note(&self) {
        self.tx.send(Instruction::RepairMergeNote).unwrap();
        self.refresh_combats_list();
    }

    /// What the thread is working on right now, for the window that says so.
    pub fn job_progress(&self) -> JobProgress {
        self.job.progress_snapshot()
    }

    /// Whether the reader has already asked for the job to stop, so the window
    /// can say it is stopping rather than offer the button twice.
    pub fn cancel_requested(&self) -> bool {
        self.job.cancel_requested()
    }

    /// Asks for the running job to stop. Whether it can is the worker's call —
    /// see [`Phase::can_cancel`].
    pub fn cancel_job(&self) {
        self.job.request_cancel();
    }

    pub fn check_for_info(&self) -> impl Iterator<Item = AnalysisInfo> + '_ {
        self.rx.try_iter()
    }

    pub fn refresh(&self) {
        self.tx.send(Instruction::Refresh(false)).unwrap();
    }

    /// Re-reads the log and sends back only the refreshed combats list to this
    /// handler, leaving the currently-viewed combat in place.
    pub fn refresh_combats_list(&self) {
        self.tx
            .send(Instruction::RefreshCombatsList(self.id))
            .unwrap();
    }

    pub fn get_combat(&self, combat_index: usize) {
        self.tx
            .send(Instruction::GetCombat(combat_index, self.id))
            .unwrap();
    }

    /// Fetch several combats at once (the fights a comparison is built from).
    /// They come back as a single `AnalysisInfo::Combats` on this handler.
    pub fn get_combats(&self, combat_indices: Vec<usize>) {
        self.tx
            .send(Instruction::GetCombats(combat_indices, self.id))
            .unwrap();
    }

    /// Reads a log of its own and hands back the fight in it, leaving the log
    /// the analyzer holds where it is.
    pub fn read_one_log(&self, path: PathBuf) {
        self.tx
            .send(Instruction::ReadOneLog(path, self.id))
            .unwrap();
    }

    /// Rewrites the log to keep only the combats at `keep` (dropping the rest).
    pub fn keep_combats(&self, keep: Vec<usize>) {
        self.tx.send(Instruction::KeepCombats(keep)).unwrap();
    }

    pub fn save_combat(&self, combat_index: usize, file: PathBuf) {
        self.tx
            .send(Instruction::SaveCombat(combat_index, file))
            .unwrap();
    }

    pub fn set_settings(&self, settings: AnalysisSettings) {
        self.tx
            .send(Instruction::SetSettings(settings.into()))
            .unwrap();
    }

    pub fn enable_auto_refresh(&self, enable: bool) {
        self.tx
            .send(Instruction::EnableAutoRefresh(enable, self.id))
            .unwrap();
    }

    /// Keep this handler's combats list current as the log grows, without ever
    /// moving it onto another combat.
    pub fn enable_list_refresh(&self, enable: bool) {
        self.tx
            .send(Instruction::EnableListRefresh(enable, self.id))
            .unwrap();
    }

    pub fn set_auto_refresh_interval(&self, refresh_interval: f64) {
        self.tx
            .send(Instruction::SetAutoRefreshInterval(refresh_interval))
            .unwrap();
    }

    pub fn get_handler(&self, auto_refresh: bool, viewport: ViewportId) -> Self {
        let (tx, rx) = unbounded();
        let id = self.id_counter.fetch_add(1, Ordering::Relaxed);
        let ctx = HandlerContext {
            auto_refresh,
            list_refresh: false,
            id,
            tx,
            viewport,
        };
        self.tx.send(Instruction::AddHandler(ctx)).unwrap();
        Self {
            tx: self.tx.clone(),
            rx,
            is_busy: self.is_busy.clone(),
            job: self.job.clone(),
            merge_pause: self.merge_pause.clone(),
            id,
            id_counter: self.id_counter.clone(),
        }
    }
}

impl Drop for AnalysisHandler {
    fn drop(&mut self) {
        let _ = self.tx.send(Instruction::RemoveHandler(self.id));
    }
}

impl AnalysisContext {
    // One more than clippy's taste, and the one over is the job status the
    // window reads. Bundling it with `is_busy` into a status object would touch
    // every `set_is_busy` in here for a constructor nobody calls but the two
    // places below.
    #[allow(clippy::too_many_arguments)]
    fn new(
        instruction_rx: Receiver<Instruction>,
        handler_ctx: HandlerContext,
        instruction_tx: Sender<Instruction>,
        settings: AnalysisSettings,
        ctx: Context,
        is_busy: Arc<AtomicBool>,
        job: Arc<JobStatus>,
        auto_refresh_interval_seconds: f64,
    ) -> Self {
        let mut _self = Self {
            instruction_rx,
            instruction_tx,
            handlers: vec![handler_ctx],
            analyzer: None,
            ctx,
            is_busy,
            job,
            auto_refresh_interval: AutoRefreshContext::interval(auto_refresh_interval_seconds),
            auto_refresh: None,
            last_file_size: None,
            consolidator: None,
            merge_pause: Arc::default(),
        };
        _self.set_analyzer(settings);
        _self.update_auto_refresh();
        // Load the combats list on startup without waiting for the user to hit
        // Refresh. It is queued so it runs on the analysis thread (the window
        // stays responsive); by the time it computes the list, the initial
        // consolidation pass (in set_analyzer, plus the one at the start of
        // try_refresh) has finished, so the merged combatlog.log is only shown
        // once consolidation is done.
        if _self.analyzer.is_some() {
            let _ = _self.instruction_tx.send(Instruction::Refresh(false));
        }
        _self
    }

    /// Builds the analyzer for `settings`, always reading the configured file
    /// directly (so opening a specific log shows exactly that file). With
    /// consolidation enabled, a background merge keeps a single
    /// combatlog.log up to date so the user can point at it for the live
    /// overlay / all-combats view; the file being read is left untouched.
    fn set_analyzer(&mut self, settings: AnalysisSettings) {
        {
            let dir = std::path::Path::new(&settings.combatlog_file)
                .parent()
                .filter(|dir| dir.is_dir());
            self.consolidator = match (settings.consolidate_combatlog, dir) {
                (true, Some(dir)) => Some(Consolidator::new(dir)),
                _ => None,
            };
            self.tick_consolidator(Some(Path::new(&settings.combatlog_file)));
        }
        self.analyzer = Analyzer::new(settings);
        // Force the next refresh to notify: the file (and its size) just changed.
        self.last_file_size = None;
    }

    /// One consolidation pass, if merging is on, and its outcome published to
    /// the window: a pause it reports is otherwise visible only as new fights
    /// not turning up. Switching merging off clears the report.
    fn tick_consolidator(&mut self, protected: Option<&Path>) {
        if let Some(consolidator) = self.consolidator.as_mut() {
            consolidator.tick(protected);
        }
        let problem = self.consolidator.as_ref().and_then(|c| c.pause().cloned());
        if let Ok(mut shared) = self.merge_pause.lock() {
            *shared = problem;
        }
    }

    /// The reader chose **Repair and continue**; see
    /// [`Consolidator::repair_damaged_note`]. The window learns the outcome
    /// from the refresh the handler sends after this.
    fn repair_merge_note(&mut self) {
        if let Some(consolidator) = self.consolidator.as_mut() {
            consolidator.repair_damaged_note();
        }
    }

    fn run(&mut self) {
        loop {
            let instruction = match self.refresh_due_at() {
                // A refresh is waiting for its interval to pass: take whichever
                // comes first, an instruction or that moment.
                Some(deadline) => match self.instruction_rx.recv_deadline(deadline) {
                    Ok(i) => i,
                    Err(RecvTimeoutError::Timeout) => {
                        self.refresh(true);
                        continue;
                    }
                    Err(RecvTimeoutError::Disconnected) => return,
                },
                None => match self.instruction_rx.recv() {
                    Ok(i) => i,
                    Err(_) => return,
                },
            };

            match instruction {
                Instruction::Refresh(auto_refresh) => self.refresh(auto_refresh),
                Instruction::RefreshCombatsList(handler) => self.refresh_combats_list(handler),
                Instruction::AutoRefresh => self.auto_refresh(),
                Instruction::GetCombat(combat_index, handler) => {
                    self.get_combat(combat_index, handler);
                }
                Instruction::GetCombats(combat_indices, handler) => {
                    self.get_combats(combat_indices, handler);
                }
                Instruction::ReadOneLog(path, handler) => self.read_one_log(path, handler),
                Instruction::KeepCombats(keep) => self.keep_combats(keep),
                Instruction::RepairMergeNote => self.repair_merge_note(),
                Instruction::SaveCombat(combat_index, file) => self.save_combat(combat_index, file),
                Instruction::EnableAutoRefresh(enable, handler) => {
                    self.handler_mut(handler, |h| h.auto_refresh = enable);
                    self.update_auto_refresh();
                    if enable {
                        // Show the latest combat right away on the just-enabled
                        // handler (e.g. the overlay), instead of only after the
                        // next refresh.
                        if let info @ AnalysisInfo::Refreshed { .. } = self.latest_info() {
                            self.send_info(info, handler);
                        }
                    }
                }
                Instruction::EnableListRefresh(enable, handler) => {
                    self.handler_mut(handler, |h| h.list_refresh = enable);
                    self.update_auto_refresh();
                    if enable {
                        // Hand over the list as it stands, so a panel that has
                        // just subscribed is not empty until the log next grows.
                        if let info @ AnalysisInfo::Refreshed { .. } = self.latest_info() {
                            self.send_info(Self::into_list_only(info), handler);
                        }
                    }
                }
                Instruction::SetAutoRefreshInterval(refresh_interval) => {
                    self.set_auto_refresh_interval(refresh_interval)
                }
                Instruction::AddHandler(tx) => {
                    self.handlers.push(tx);
                    self.update_auto_refresh();
                }
                Instruction::RemoveHandler(id) => {
                    if let Some(index) = self.handlers.iter().position(|t| t.id == id) {
                        self.handlers.remove(index);
                        if self.handlers.is_empty() {
                            return;
                        }
                        self.update_auto_refresh();
                    }
                }
                Instruction::SetSettings(settings) => {
                    self.set_analyzer(Arc::into_inner(settings).unwrap());
                    self.update_auto_refresh();
                }
            }

            Self::set_is_busy(&self.is_busy, false);
            // Whatever the instruction was doing, it is not doing it any more.
            // Cleared here rather than where each phase is set so that an
            // instruction that gave up half way — a combat that could not be
            // read out of the log, a cancelled deletion — cannot leave the
            // window holding a progress bar for work nobody is doing.
            self.job.finish();
        }
    }

    fn refresh(&mut self, only_when_auto_refresh: bool) {
        Self::set_is_busy(&self.is_busy, true);
        // An automatic (live) refresh may skip no-op events so it does not
        // collapse an expanded breakdown; a manual refresh (Refresh Now /
        // reload) always rebuilds the list so every combat shows up.
        if let Some(info) = self.try_refresh(only_when_auto_refresh) {
            if only_when_auto_refresh {
                // Each handler gets the half of the news it asked for: the
                // whole thing, which moves it onto the newest fight, or the
                // list alone, which leaves what it is showing where it is.
                let list_only = Self::into_list_only(info.clone());
                for handler in self.handlers.iter() {
                    if handler.auto_refresh {
                        handler.send(info.clone(), &self.ctx);
                    } else if handler.list_refresh {
                        handler.send(list_only.clone(), &self.ctx);
                    }
                }
            } else {
                self.send_info_all(info);
            }
        }
        if let Some(ctx) = &mut self.auto_refresh {
            ctx.state = AutoRefreshState::Idle;
            ctx.last_refresh = SystemTime::now();
        }
        // Done, and said so here rather than left to the bottom of the run
        // loop. A refresh that came from the interval passing rather than from
        // an instruction goes straight back to waiting, and the busy mark it
        // put up stayed up — a permanent hourglass over a program that was
        // doing nothing. It went unseen while the log was only watched with
        // "Auto Refresh" on; the combats list follows the log at all times now,
        // so that path is the ordinary one.
        Self::set_is_busy(&self.is_busy, false);
    }

    /// Runs a consolidation pass and re-parses the log. When
    /// `skip_when_unchanged` is set (automatic refreshes), returns `None` if the
    /// log has not grown since the last notified refresh, so the view is not
    /// rebuilt (which would collapse expanded damage trees) for nothing. A
    /// manual refresh passes `false` so it always rebuilds the combats list.
    /// Re-reads the log (like a manual refresh) but sends only the combats list
    /// back to the requesting handler, so the main view keeps showing the combat
    /// it was on. Reuses `try_refresh` for the actual re-read.
    fn refresh_combats_list(&mut self, handler: u32) {
        Self::set_is_busy(&self.is_busy, true);
        if let Some(info) = self.try_refresh(false) {
            self.send_info(Self::into_list_only(info), handler);
        }
        Self::set_is_busy(&self.is_busy, false);
    }

    fn try_refresh(&mut self, skip_when_unchanged: bool) -> Option<AnalysisInfo> {
        // Keep combatlog.log current in the background, but never touch the file
        // currently being read (the user may have opened a specific old log).
        {
            let protected = self
                .analyzer
                .as_ref()
                .map(|a| a.settings().combatlog_file().to_path_buf());
            self.tick_consolidator(protected.as_deref());
        }
        match self.analyzer.as_mut() {
            Some(a) => a.update(),
            None => {
                self.last_file_size = None;
                return Some(AnalysisInfo::RefreshError);
            }
        }
        let size = self
            .analyzer
            .as_ref()
            .and_then(|a| std::fs::metadata(&a.settings().combatlog_file).ok())
            .map(|m| m.len());
        // Nothing new since the last notified refresh: for an automatic refresh,
        // skip so the view is not rebuilt (which would collapse any expanded tree
        // the user opened). A manual refresh always rebuilds.
        if skip_when_unchanged && size.is_some() && size == self.last_file_size {
            return None;
        }
        self.last_file_size = size;
        Some(self.latest_info())
    }

    /// Builds a `Refreshed` from the analyzer's current results without
    /// re-reading the log; `RefreshError` if nothing is loaded yet.
    fn latest_info(&self) -> AnalysisInfo {
        let analyzer = match self.analyzer.as_ref() {
            Some(a) => a,
            None => return AnalysisInfo::RefreshError,
        };
        let latest_combat = match analyzer.result().last() {
            Some(c) => c.clone(),
            None => return AnalysisInfo::RefreshError,
        };
        AnalysisInfo::Refreshed {
            latest_combat: latest_combat.into(),
            combats: analyzer.result().iter().map(|c| c.summary()).collect(),
            file_size: std::fs::metadata(&analyzer.settings().combatlog_file)
                .ok()
                .map(|m| m.len()),
        }
    }

    /// The same news with the combat to switch to taken out, for the handlers
    /// that only follow the list. Anything else is passed through untouched.
    fn into_list_only(info: AnalysisInfo) -> AnalysisInfo {
        match info {
            AnalysisInfo::Refreshed {
                combats, file_size, ..
            } => AnalysisInfo::CombatsListRefreshed { combats, file_size },
            other => other,
        }
    }

    fn auto_refresh(&mut self) {
        if let Some(ctx) = &mut self.auto_refresh {
            if let AutoRefreshState::RefreshDue(_) = ctx.state {
                return;
            }

            let delta_time = match ctx.last_refresh.elapsed().map(Duration::from_std) {
                Ok(Ok(t)) => t,
                err => {
                    info!("failed to retrieve elapsed time {:?}", err);
                    return;
                }
            };

            if delta_time >= ctx.interval {
                ctx.state = AutoRefreshState::Idle;
                self.refresh(true);
                return;
            }

            let delay = (ctx.interval - delta_time).to_std().unwrap_or_default();
            ctx.state = AutoRefreshState::RefreshDue(Instant::now() + delay);
        }
    }

    fn get_combat(&self, combat_index: usize, handler: u32) {
        let analyzer = match &self.analyzer {
            Some(a) => a,
            None => return,
        };

        let combat = match analyzer.result().get(combat_index) {
            Some(c) => c.clone(),
            None => return,
        };

        self.send_info(AnalysisInfo::Combat(combat.into()), handler);
    }

    fn get_combats(&self, combat_indices: Vec<usize>, handler: u32) {
        let combats: Vec<(usize, Arc<Combat>)> = self
            .analyzer
            .as_ref()
            .map(|analyzer| {
                combat_indices
                    .into_iter()
                    .filter_map(|i| analyzer.result().get(i).map(|c| (i, Arc::new(c.clone()))))
                    .collect()
            })
            .unwrap_or_default();

        if combats.is_empty() {
            return;
        }

        self.send_info(AnalysisInfo::Combats(combats), handler);
    }

    /// Reads a log of its own — a run fetched from the ladder — and hands back
    /// the fight in it.
    ///
    /// On this thread rather than the drawing one: it is a whole file to parse,
    /// and the window has no business stopping while it happens. A second
    /// analyzer is built for it and thrown away; the one holding the reader's
    /// log is not touched, which is the point — the run is a fight to look at,
    /// not a log to move to.
    fn read_one_log(&self, path: PathBuf, handler: u32) {
        Self::set_is_busy(&self.is_busy, true);
        let settings = AnalysisSettings {
            combatlog_file: path.display().to_string(),
            // A run is a single fight in a scratch directory; there is nothing
            // beside it to merge in.
            consolidate_combatlog: false,
            ..self
                .analyzer
                .as_ref()
                .map(|analyzer| analyzer.settings().clone())
                .unwrap_or_default()
        };
        let combat = Analyzer::new(settings).and_then(|mut analyzer| {
            analyzer.update();
            // The last of them: a run holds one fight, and a log that somehow
            // holds several is being looked at for the one it ends on.
            analyzer.result().last().cloned().map(Arc::new)
        });
        if combat.is_none() {
            log::error!("could not read a fight out of {}", path.display());
        }
        self.send_info(AnalysisInfo::OneLog { path, combat }, handler);
        Self::set_is_busy(&self.is_busy, false);
    }

    /// Rewrites the log so it keeps only the combats at `keep` (their byte
    /// ranges), dropping the rest. The background consolidator is left
    /// intact: its persisted offset means the deleted combats are not merged
    /// back in from the still-growing active log, and the active file (which STO
    /// keeps open) is never touched.
    ///
    /// Three phases, because they fail and stop differently: reading the kept
    /// fights out of the log (counted, and the only one the reader may call
    /// off — nothing has been written yet), writing the file again, and reading
    /// it back. The window follows [`JobStatus`]; the run loop puts it back to
    /// idle whichever way this returns, including the two aborts below.
    fn keep_combats(&mut self, mut keep: Vec<usize>) {
        let analyzer = match &self.analyzer {
            Some(a) => a,
            None => return,
        };
        let settings = analyzer.settings().clone();

        keep.sort_unstable();
        keep.dedup();
        // Held up for the whole of this, not only for the read at the end. The
        // reading and the rewrite below are the long half on a large log, and
        // the toolbar said nothing at all while they ran.
        Self::set_is_busy(&self.is_busy, true);
        self.job.start(Phase::CopyingKept, keep.len());
        let mut data = Vec::new();
        for (done, &index) in keep.iter().enumerate() {
            // Asked before each fight rather than once: this is the loop that
            // takes the time. Nothing has been written yet, so giving up here
            // leaves the log exactly as it was — which is why this is the only
            // phase that offers it.
            if self.job.cancelled() {
                log::info!("combat deletion cancelled; the log is untouched");
                return;
            }
            match analyzer
                .result()
                .get(index)
                .and_then(|combat| combat.read_log_combat_data(settings.combatlog_file()))
            {
                Some(bytes) => data.extend_from_slice(&bytes),
                None => {
                    // Abort rather than risk dropping a combat the user wanted
                    // to keep; leave the log untouched.
                    log::error!(
                        "aborting combat deletion: could not read combat {index} from the log"
                    );
                    return;
                }
            }
            self.job.progress(done + 1);
        }

        // Past this line the log is being replaced and there is no going back,
        // which is what `Phase::can_cancel` says by leaving these two out.
        self.job.start(Phase::RewritingLog, 0);
        self.analyzer = None;
        if let Err(e) = rewrite_file(settings.combatlog_file(), &data) {
            log::error!("failed to rewrite combat log while deleting combats: {e}");
        }
        self.job.start(Phase::ReadingLogAgain, 0);
        self.set_analyzer(settings);
        // The rewrite replaces the file (new inode), so the auto-refresh watcher
        // must be re-created or it would keep watching the old, deleted file.
        self.update_auto_refresh();
        self.refresh(false);
    }

    fn save_combat(&self, combat_index: usize, file: PathBuf) {
        let analyzer = unwrap_or_return!(&self.analyzer);
        let combat = unwrap_or_return!(analyzer.result().get(combat_index));
        Self::set_is_busy(&self.is_busy, true);
        let combat_data = match combat.read_log_combat_data(analyzer.settings().combatlog_file()) {
            Some(d) => d,
            None => {
                Self::set_is_busy(&self.is_busy, false);
                return;
            }
        };
        let _ = std::fs::write(file, combat_data.as_slice());
        Self::set_is_busy(&self.is_busy, false);
    }

    fn send_info(&self, info: AnalysisInfo, handler: u32) {
        self.handler(handler, |handler| handler.send(info, &self.ctx));
    }

    fn send_info_all(&self, info: AnalysisInfo) {
        for handler in self.handlers.iter() {
            handler.send(info.clone(), &self.ctx);
        }
    }

    fn handler(&self, handler: u32, action: impl FnOnce(&HandlerContext)) {
        if let Some(handler) = self.handlers.iter().find(|h| h.id == handler) {
            action(handler);
        }
    }

    fn handler_mut(&mut self, handler: u32, action: impl FnOnce(&mut HandlerContext)) {
        if let Some(handler) = self.handlers.iter_mut().find(|h| h.id == handler) {
            action(handler);
        }
    }

    fn set_is_busy(is_busy: &AtomicBool, value: bool) {
        is_busy.store(value, Ordering::Relaxed);
    }

    fn set_auto_refresh_interval(&mut self, refresh_interval: f64) {
        self.auto_refresh_interval = AutoRefreshContext::interval(refresh_interval);
        self.update_auto_refresh();
    }

    fn update_auto_refresh(&mut self) {
        let file = match &self.analyzer {
            Some(analyzer) => PathBuf::from(&analyzer.settings().combatlog_file),
            None => return,
        };
        if !self.auto_refresh_enabled() {
            self.auto_refresh = None;
            return;
        }
        // With consolidation running, the game writes to a rotating combatlog_*
        // file rather than the combatlog.log we read, so those writes would
        // never change the watched file. Watch the whole folder instead, so a
        // game write still triggers a refresh (which consolidates + reparses).
        let watch_dir = self.consolidator.is_some();
        self.auto_refresh = AutoRefreshContext::new(
            self.instruction_tx.clone(),
            self.auto_refresh_interval,
            &file,
            watch_dir,
        );
    }

    /// When the next automatic refresh is due, if one is waiting.
    fn refresh_due_at(&self) -> Option<Instant> {
        match self.auto_refresh.as_ref()?.state {
            AutoRefreshState::Idle => None,
            AutoRefreshState::RefreshDue(deadline) => Some(deadline),
        }
    }

    /// Whether anything is following the log. The watcher runs for a handler
    /// that only wants the list too: a combats list that goes stale the moment
    /// the reader turns "Auto Refresh" off is a list they cannot trust, and
    /// what it costs is one incremental read of what the log has grown by.
    fn auto_refresh_enabled(&self) -> bool {
        self.handlers
            .iter()
            .any(|h| h.auto_refresh || h.list_refresh)
    }
}

impl AutoRefreshContext {
    fn new(
        tx: Sender<Instruction>,
        interval: Duration,
        file: &Path,
        watch_dir: bool,
    ) -> Option<Self> {
        let tx_watcher = tx;
        // When watching the whole folder, the game's logs dir holds unrelated
        // files too, so only react to combat log files. When watching a single
        // file every event on it is already relevant.
        let mut watcher = recommended_watcher(move |res: notify::Result<notify::Event>| {
            let relevant = match res {
                Ok(event) => !watch_dir || event.paths.iter().any(|p| is_combatlog_path(p)),
                Err(_) => false,
            };
            if relevant {
                let _ = tx_watcher.send(Instruction::AutoRefresh);
            }
        })
        .ok()?;

        let target = if watch_dir {
            file.parent().unwrap_or_else(|| Path::new("."))
        } else {
            file
        };
        watcher
            .watch(target, notify::RecursiveMode::NonRecursive)
            .ok()?;

        Some(Self {
            state: AutoRefreshState::Idle,
            interval,
            _watcher: watcher,
            last_refresh: SystemTime::now(),
        })
    }

    fn interval(interval_seconds: f64) -> Duration {
        Duration::milliseconds((interval_seconds * 1.0e3) as _)
    }
}

impl HandlerContext {
    fn send(&self, info: AnalysisInfo, ctx: &Context) {
        if self.tx.send(info).is_ok() {
            ctx.request_repaint_of(self.viewport)
        }
    }
}

/// Whether `path` is a combat log (the consolidated `combatlog.log` or a
/// rotating `combatlog_<timestamp>.log`), used to filter folder watch events.
fn is_combatlog_path(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .map(|n| n.to_lowercase())
        .is_some_and(|n| n.starts_with("combatlog") && n.ends_with(".log"))
}

/// Atomically replaces `path`'s contents with `data` (write to a sibling temp
/// file, flush and sync, then rename over the target) so a crash mid-write
/// cannot leave a truncated log behind.
fn rewrite_file(path: &Path, data: &[u8]) -> std::io::Result<()> {
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let tmp = dir.join(".cla-log-rewrite.tmp");
    {
        let mut file = File::create(&tmp)?;
        file.write_all(data)?;
        file.flush()?;
        file.sync_data()?;
    }
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The app should populate the combats list on startup on its own (no manual
    /// Refresh). Creates a handler exactly like the app does and waits for the
    /// automatic first refresh to deliver the combats. Point
    /// `CLA_TEST_COMBATLOG` at a real combatlog.log to run it.
    #[test]
    #[ignore = "reads a real STO log"]
    fn loads_combats_on_startup() {
        // Work on a copy in a scratch dir: pointing the handler at the real log
        // folder would let its consolidator touch the real files.
        let Some(src) = std::env::var_os("CLA_TEST_COMBATLOG") else {
            println!("set CLA_TEST_COMBATLOG to a combatlog.log to run this test");
            return;
        };
        let dir = std::env::temp_dir().join(format!("cla-startup-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let work = dir.join("combatlog.log");
        std::fs::copy(src, &work).unwrap();

        let settings = AnalysisSettings {
            combatlog_file: work.to_string_lossy().into_owned(),
            ..Default::default()
        };
        let handler = AnalysisHandler::new(settings, Context::default(), 1.0, false);

        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            if let Some(info) = handler.check_for_info().last() {
                match info {
                    AnalysisInfo::Refreshed { combats, .. } => {
                        assert!(!combats.is_empty(), "startup refresh produced no combats");
                        println!("startup loaded {} combats", combats.len());
                        let _ = std::fs::remove_dir_all(&dir);
                        return;
                    }
                    AnalysisInfo::RefreshError => panic!("startup refresh errored"),
                    AnalysisInfo::Combat(_)
                    | AnalysisInfo::Combats(..)
                    | AnalysisInfo::OneLog { .. }
                    | AnalysisInfo::CombatsListRefreshed { .. } => {}
                }
            }
            assert!(
                std::time::Instant::now() <= deadline,
                "no startup refresh within timeout"
            );
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }

    /// A scratch directory of this test's own, with nothing else in it: the
    /// consolidator merges whatever it finds beside the log.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "cla-{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A log of `count` fights, an hour apart so the analyzer splits them (the
    /// separation time is 60s). Two damage lines each, since a fight with no
    /// damage in it is not one the analyzer keeps.
    fn write_log(path: &Path, count: usize) {
        let mut text = String::new();
        for fight in 0..count {
            for line in 0..2 {
                text.push_str(&format!(
                    "26:07:23:{:02}:{:02}:00.0::Kestrel,P[1@2 Kestrel@handle],,*,\
                     Target,C[1 Npc_Foo],Phaser Beam,Pn.abc,Phaser,,100,100\n",
                    fight, line
                ));
            }
        }
        std::fs::write(path, text).unwrap();
    }

    /// An analysis context reading `log`, with the consolidator off so the test
    /// is only about the file it was given.
    fn context_for(log: &Path) -> AnalysisContext {
        let settings = AnalysisSettings {
            combatlog_file: log.to_string_lossy().into_owned(),
            consolidate_combatlog: false,
            ..Default::default()
        };
        let (instruction_tx, instruction_rx) = unbounded();
        let (main_tx, _main_rx) = unbounded();
        let mut context = AnalysisContext::new(
            instruction_rx,
            HandlerContext {
                tx: main_tx,
                list_refresh: true,
                auto_refresh: false,
                id: 0,
                viewport: ViewportId::ROOT,
            },
            instruction_tx,
            settings,
            Context::default(),
            Arc::new(AtomicBool::new(false)),
            Arc::new(JobStatus::default()),
            60.0,
        );
        context.refresh(false);
        context
    }

    /// A paused merge is otherwise visible only as fights not turning up, so
    /// its reason has to reach the window — and go away with merging off.
    #[test]
    fn a_paused_merge_is_published_for_the_window() {
        let dir = std::env::temp_dir().join(format!("cla-merge-problem-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("combatlog.log");
        std::fs::write(&log, "").unwrap();
        std::fs::write(dir.join("combatlog_2026-07-19_12-00-00.log"), "").unwrap();
        // A state file the consolidator cannot read pauses it on any system.
        std::fs::write(
            dir.join(".cla-consolidation"),
            "combatlog_2026-07-19_12-00-00.log\n0\nstray ten\n",
        )
        .unwrap();
        let settings = AnalysisSettings {
            combatlog_file: log.to_string_lossy().into_owned(),
            consolidate_combatlog: true,
            ..Default::default()
        };
        let (instruction_tx, instruction_rx) = unbounded();
        let (main_tx, _main_rx) = unbounded();
        let mut context = AnalysisContext::new(
            instruction_rx,
            HandlerContext {
                tx: main_tx,
                list_refresh: true,
                auto_refresh: false,
                id: 0,
                viewport: ViewportId::ROOT,
            },
            instruction_tx,
            settings.clone(),
            Context::default(),
            Arc::new(AtomicBool::new(false)),
            Arc::new(JobStatus::default()),
            60.0,
        );
        let shown = |context: &AnalysisContext| context.merge_pause.lock().unwrap().clone();
        assert!(shown(&context).is_some(), "the pause must reach the window");

        // Repair and continue: what the handler sends — the repair, then a
        // list refresh — clears the pause and mends the note on disk.
        context.repair_merge_note();
        context.refresh_combats_list(0);
        assert_eq!(
            shown(&context),
            None,
            "the window must learn merging resumed"
        );
        let note = std::fs::read_to_string(dir.join(".cla-consolidation")).unwrap();
        assert_eq!(note.lines().count(), 2, "the note was not mended: {note:?}");

        // Damage it again, for turning merging off below.
        std::fs::write(
            dir.join(".cla-consolidation"),
            "combatlog_2026-07-19_12-00-00.log\n0\nstray ten\n",
        )
        .unwrap();
        context.set_analyzer(settings.clone());
        assert!(shown(&context).is_some());

        context.set_analyzer(AnalysisSettings {
            consolidate_combatlog: false,
            ..settings
        });
        assert_eq!(context.merge_pause.lock().unwrap().clone(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn combats_in(context: &AnalysisContext) -> usize {
        context
            .analyzer
            .as_ref()
            .map(|analyzer| analyzer.result().len())
            .unwrap_or(0)
    }

    /// The whole of clearing the log, on a real file: the fights that were
    /// ticked go, the ones that were not stay, and the context is left reading
    /// the *new* file rather than holding anything of the old one.
    #[test]
    fn deleting_combats_rewrites_the_log_and_reads_it_back() {
        let dir = scratch("keep");
        let log = dir.join("combatlog.log");
        write_log(&log, 3);
        let mut context = context_for(&log);
        assert_eq!(3, combats_in(&context), "the log starts with three fights");

        context.keep_combats(vec![0, 2]);

        assert_eq!(2, combats_in(&context), "the middle fight was deleted");
        assert!(
            context.analyzer.is_some(),
            "the context reads the rewritten log, rather than being left with none"
        );
        assert!(
            !dir.join(".cla-log-rewrite.tmp").exists(),
            "no half-written log is left behind"
        );
        // And it keeps working afterwards: this is the call that would reach a
        // file that is no longer there.
        context.refresh(false);
        assert_eq!(2, combats_in(&context));

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Deleting the last fight in the log — the case that leaves nothing to
    /// read. The file is emptied, the analyzer is rebuilt on it, and asking it
    /// for the list must come back empty rather than panic on a log with
    /// nothing in it.
    #[test]
    fn deleting_every_combat_leaves_a_readable_empty_log() {
        let dir = scratch("keep-none");
        let log = dir.join("combatlog.log");
        write_log(&log, 2);
        let mut context = context_for(&log);
        assert_eq!(2, combats_in(&context));

        context.keep_combats(Vec::new());

        assert_eq!(0, combats_in(&context));
        assert!(context.analyzer.is_some());
        assert_eq!(0, std::fs::metadata(&log).unwrap().len(), "log emptied");
        // Everything the window does after a deletion, against the empty log.
        context.refresh(false);
        context.update_auto_refresh();
        assert_eq!(0, combats_in(&context));

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A place in the list that no longer holds a fight — which is what a stale
    /// list on screen hands over. Nothing is written: keeping "everything that
    /// is left" would silently delete the fights it could not find.
    #[test]
    fn an_index_that_is_not_there_leaves_the_log_alone() {
        let dir = scratch("keep-stale");
        let log = dir.join("combatlog.log");
        write_log(&log, 2);
        let before = std::fs::read(&log).unwrap();
        let mut context = context_for(&log);

        context.keep_combats(vec![0, 99]);

        assert_eq!(
            before,
            std::fs::read(&log).unwrap(),
            "the log is untouched, to the byte"
        );
        assert_eq!(2, combats_in(&context), "and still readable");

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Cancelling while the kept fights are being read: nothing has been
    /// written at that point, so the log has to come out of it untouched and
    /// the context has to be left reading it — the analyzer is dropped a few
    /// lines later, and giving up after that would leave the window with
    /// nothing to show and a file it no longer holds.
    #[test]
    fn a_cancelled_deletion_leaves_the_log_and_the_analyzer_alone() {
        let dir = scratch("keep-cancel");
        let log = dir.join("combatlog.log");
        write_log(&log, 3);
        let before = std::fs::read(&log).unwrap();
        let mut context = context_for(&log);

        context.job.request_cancel();
        context.keep_combats(vec![0]);

        assert_eq!(
            before,
            std::fs::read(&log).unwrap(),
            "a cancelled deletion writes nothing"
        );
        assert!(
            !dir.join(".cla-log-rewrite.tmp").exists(),
            "and leaves no temporary file"
        );
        assert_eq!(3, combats_in(&context), "every fight is still there");
        context.refresh(false);
        assert_eq!(3, combats_in(&context), "and the log still reads");

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The window is taken down by the run loop, not by the code that put it
    /// up, so an instruction that gave up half way cannot strand it. Both
    /// aborts above return early, and both have to leave the status idle.
    #[test]
    fn the_run_loop_puts_the_job_status_back_to_idle() {
        let dir = scratch("keep-idle");
        let log = dir.join("combatlog.log");
        write_log(&log, 2);
        let mut context = context_for(&log);
        let job = context.job.clone();

        // Cancelled: `keep_combats` returns from inside the counted phase.
        job.request_cancel();
        context.keep_combats(vec![0]);
        assert!(
            job.progress_snapshot().is_running(),
            "the phase is still set when the instruction returns"
        );

        // What the run loop does after every instruction.
        job.finish();
        assert!(!job.progress_snapshot().is_running());
        assert!(!job.cancel_requested(), "the next job starts uncancelled");

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The delayed half of automatic refreshing. A change that lands inside the
    /// interval must not refresh at once — it sets a deadline the run loop waits
    /// for on the instruction channel — and one deadline is kept however many
    /// changes arrive, until something refreshes and clears it.
    #[test]
    fn a_change_inside_the_interval_waits_for_one_deadline() {
        let dir = std::env::temp_dir().join(format!("cla-refresh-due-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("combatlog.log");
        std::fs::write(
            &log,
            "26:07:23:20:00:00.0::Kestrel,P[1@2 Kestrel@handle],,*,Target,C[1 Npc_Foo],Phaser Beam,Pn.abc,Phaser,,100,100\n",
        )
        .unwrap();

        let settings = AnalysisSettings {
            combatlog_file: log.to_string_lossy().into_owned(),
            ..Default::default()
        };
        let (instruction_tx, instruction_rx) = unbounded();
        let (main_tx, _main_rx) = unbounded();
        let mut context = AnalysisContext::new(
            instruction_rx,
            HandlerContext {
                tx: main_tx,
                list_refresh: false,
                auto_refresh: true,
                id: 0,
                viewport: ViewportId::ROOT,
            },
            instruction_tx,
            settings,
            Context::default(),
            Arc::new(AtomicBool::new(false)),
            Arc::new(JobStatus::default()),
            // A whole minute, so the change below is well inside the interval
            // and the deadline cannot pass while the test runs.
            60.0,
        );
        context.update_auto_refresh();
        assert!(
            context.auto_refresh.is_some(),
            "the watcher context must exist for the rest of this test to mean anything"
        );
        assert_eq!(None, context.refresh_due_at(), "nothing is waiting yet");

        // A refresh happens, then the log changes right after it.
        context.refresh(false);
        context.auto_refresh();
        let deadline = context
            .refresh_due_at()
            .expect("a change inside the interval must leave a refresh waiting");
        assert!(deadline > Instant::now(), "the deadline is in the future");

        // More changes while one is already waiting keep the same deadline
        // rather than piling up.
        context.auto_refresh();
        context.auto_refresh();
        assert_eq!(
            Some(deadline),
            context.refresh_due_at(),
            "one deadline, not a queue of them"
        );

        // Anything that refreshes in the meantime cancels it.
        context.refresh(false);
        assert_eq!(
            None,
            context.refresh_due_at(),
            "a refresh clears the waiting one"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Regression: an automatic (live) refresh feeds only the overlay and
    /// advances the "did the log grow" marker. A later manual refresh must still
    /// rebuild the main window's combat list so every combat shows up —
    /// otherwise the list gets stuck at the last combat it saw while the overlay
    /// moves on to the current fight.
    #[test]
    fn manual_refresh_rebuilds_list_after_auto_refresh_consumed_change() {
        let dir =
            std::env::temp_dir().join(format!("cla-refresh-gate-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("combatlog.log");

        // One record per combat, far enough apart to stay separate (default
        // separation is 90s); the target is the player so the combat has data.
        let combat = |hh: u32, mm: u32| {
            format!(
                "26:07:23:{hh:02}:{mm:02}:00.0::Kestrel,P[1@2 Kestrel@handle],,*,Target,C[1 Npc_Foo],Phaser Beam,Pn.abc,Phaser,,100,100\n"
            )
        };
        std::fs::write(&log, format!("{}{}", combat(20, 0), combat(20, 5))).unwrap();

        let settings = AnalysisSettings {
            combatlog_file: log.to_string_lossy().into_owned(),
            ..Default::default()
        };

        // Build the analysis context by hand with two handlers, mirroring the
        // app: the main window (no auto refresh) and the overlay (auto refresh).
        let (instruction_tx, instruction_rx) = unbounded();
        let (main_tx, main_rx) = unbounded();
        let main_handler = HandlerContext {
            tx: main_tx,
            list_refresh: false,
            auto_refresh: false,
            id: 0,
            viewport: ViewportId::ROOT,
        };
        let mut context = AnalysisContext::new(
            instruction_rx,
            main_handler,
            instruction_tx,
            settings,
            Context::default(),
            Arc::new(AtomicBool::new(false)),
            Arc::new(JobStatus::default()),
            1.0,
        );
        let (overlay_tx, overlay_rx) = unbounded();
        context.handlers.push(HandlerContext {
            tx: overlay_tx,
            list_refresh: false,
            auto_refresh: true,
            id: 1,
            viewport: ViewportId::ROOT,
        });

        let latest_count = |rx: &Receiver<AnalysisInfo>| {
            rx.try_iter()
                .filter_map(|info| match info {
                    AnalysisInfo::Refreshed { combats, .. } => Some(combats.len()),
                    _ => None,
                })
                .last()
        };

        // Initial manual refresh: both windows see the two combats.
        context.refresh(false);
        assert_eq!(latest_count(&main_rx), Some(2));
        assert_eq!(latest_count(&overlay_rx), Some(2));

        // A new combat is logged live.
        {
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new().append(true).open(&log).unwrap();
            f.write_all(combat(20, 10).as_bytes()).unwrap();
        }

        // Automatic (live) refresh: only the overlay is notified, and the "did
        // it grow" marker advances past the new combat.
        context.refresh(true);
        assert_eq!(
            latest_count(&overlay_rx),
            Some(3),
            "overlay follows the live combat"
        );
        assert_eq!(
            latest_count(&main_rx),
            None,
            "auto refresh leaves the main window alone"
        );

        // Manual refresh (Refresh Now): the main window must now show all three
        // combats even though the log has not grown since the auto refresh.
        context.refresh(false);
        assert_eq!(
            latest_count(&main_rx),
            Some(3),
            "manual refresh must rebuild the list after an auto refresh consumed the change"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The combats panel follows the log as it grows without the view ever
    /// moving: a handler subscribed to the list alone must be told about a new
    /// combat, and told about it as a `CombatsListRefreshed` — a `Refreshed`
    /// would put the main window on the fight the reader is still in the middle
    /// of, whatever they had opened to look at.
    #[test]
    fn a_list_subscriber_hears_about_a_new_combat_without_being_moved_onto_it() {
        let dir = std::env::temp_dir().join(format!("cla-list-live-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("combatlog.log");

        let combat = |hh: u32, mm: u32| {
            format!(
                "26:07:23:{hh:02}:{mm:02}:00.0::Kestrel,P[1@2 Kestrel@handle],,*,Target,C[1 Npc_Foo],Phaser Beam,Pn.abc,Phaser,,100,100\n"
            )
        };
        std::fs::write(&log, combat(20, 0)).unwrap();

        let settings = AnalysisSettings {
            combatlog_file: log.to_string_lossy().into_owned(),
            ..Default::default()
        };
        let (instruction_tx, instruction_rx) = unbounded();
        let (main_tx, main_rx) = unbounded();
        // The main window as the app sets it up: not following the newest
        // combat, but following the list.
        let mut context = AnalysisContext::new(
            instruction_rx,
            HandlerContext {
                tx: main_tx,
                auto_refresh: false,
                list_refresh: true,
                id: 0,
                viewport: ViewportId::ROOT,
            },
            instruction_tx,
            settings,
            Context::default(),
            Arc::new(AtomicBool::new(false)),
            Arc::new(JobStatus::default()),
            1.0,
        );

        // The watcher has to be running for a change to reach anyone at all,
        // and nothing here wants the newest combat on screen.
        context.update_auto_refresh();
        assert!(
            context.auto_refresh.is_some(),
            "following the list alone still has to watch the log"
        );

        context.refresh(false);
        let _ = main_rx.try_iter().count();

        {
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new().append(true).open(&log).unwrap();
            f.write_all(combat(20, 10).as_bytes()).unwrap();
        }
        context.refresh(true);

        let infos: Vec<_> = main_rx.try_iter().collect();
        assert_eq!(1, infos.len(), "one message about the new combat");
        match &infos[0] {
            AnalysisInfo::CombatsListRefreshed { combats, .. } => {
                assert_eq!(2, combats.len(), "the new fight is in the list");
            }
            AnalysisInfo::Refreshed { .. } => {
                panic!("a list subscriber must not be moved onto the newest combat")
            }
            _ => panic!("expected CombatsListRefreshed"),
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A handler that wants both — the main window with "Auto Refresh" ticked —
    /// hears about a change once, as the whole thing. Two messages would mean
    /// the list arriving a second time right after the view had already moved.
    #[test]
    fn wanting_both_kinds_of_news_still_means_one_message() {
        let dir = std::env::temp_dir().join(format!("cla-list-both-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("combatlog.log");
        std::fs::write(
            &log,
            "26:07:23:20:00:00.0::Kestrel,P[1@2 Kestrel@handle],,*,Target,C[1 Npc_Foo],Phaser Beam,Pn.abc,Phaser,,100,100\n",
        )
        .unwrap();

        let settings = AnalysisSettings {
            combatlog_file: log.to_string_lossy().into_owned(),
            ..Default::default()
        };
        let (instruction_tx, instruction_rx) = unbounded();
        let (main_tx, main_rx) = unbounded();
        let mut context = AnalysisContext::new(
            instruction_rx,
            HandlerContext {
                tx: main_tx,
                auto_refresh: true,
                list_refresh: true,
                id: 0,
                viewport: ViewportId::ROOT,
            },
            instruction_tx,
            settings,
            Context::default(),
            Arc::new(AtomicBool::new(false)),
            Arc::new(JobStatus::default()),
            1.0,
        );
        context.refresh(false);
        let _ = main_rx.try_iter().count();

        {
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new().append(true).open(&log).unwrap();
            f.write_all(
                "26:07:23:20:10:00.0::Kestrel,P[1@2 Kestrel@handle],,*,Target,C[1 Npc_Foo],Phaser Beam,Pn.abc,Phaser,,100,100\n".as_bytes(),
            )
            .unwrap();
        }
        context.refresh(true);

        let infos: Vec<_> = main_rx.try_iter().collect();
        assert_eq!(1, infos.len(), "one message, not one of each kind");
        assert!(matches!(infos[0], AnalysisInfo::Refreshed { .. }));

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The busy mark comes down when the work is done — including for a
    /// refresh the interval asked for rather than the reader.
    ///
    /// That one goes straight back to waiting for the next instruction, so
    /// anything left to the bottom of the run loop never happens: the hourglass
    /// stayed up over a program sitting idle, for as long as nothing else was
    /// asked of it.
    #[test]
    fn the_busy_mark_comes_down_after_every_refresh() {
        let dir = std::env::temp_dir().join(format!("cla-busy-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("combatlog.log");
        std::fs::write(
            &log,
            "26:07:23:20:00:00.0::Kestrel,P[1@2 Kestrel@handle],,*,Target,C[1 Npc_Foo],Phaser Beam,Pn.abc,Phaser,,100,100\n",
        )
        .unwrap();

        let settings = AnalysisSettings {
            combatlog_file: log.to_string_lossy().into_owned(),
            ..Default::default()
        };
        let (instruction_tx, instruction_rx) = unbounded();
        let (tx, _rx) = unbounded();
        let is_busy = Arc::new(AtomicBool::new(false));
        let mut context = AnalysisContext::new(
            instruction_rx,
            HandlerContext {
                tx,
                auto_refresh: false,
                list_refresh: true,
                id: 0,
                viewport: ViewportId::ROOT,
            },
            instruction_tx,
            settings,
            Context::default(),
            is_busy.clone(),
            Arc::new(JobStatus::default()),
            1.0,
        );

        context.refresh(false);
        assert!(!is_busy.load(Ordering::Relaxed), "after a manual refresh");
        context.refresh(true);
        assert!(!is_busy.load(Ordering::Relaxed), "after an automatic one");
        context.refresh_combats_list(0);
        assert!(!is_busy.load(Ordering::Relaxed), "after a list refresh");

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A log read on its own leaves the one the analyzer holds alone.
    ///
    /// That is the whole point of it: a run fetched from the ladder is a fight
    /// to look at, not a log to move to. Reading it used to mean pointing the
    /// analyzer at it, which put the reader's own log down — and everything
    /// that had to be carried across that switch was where this feature's bugs
    /// lived.
    #[test]
    fn reading_one_log_leaves_the_analyzer_where_it_is() {
        let dir = std::env::temp_dir().join(format!("cla-one-log-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let fight = |hh: u32, name: &str| {
            format!(
                "26:07:23:{hh:02}:00:00.0::{name},P[1@2 {name}@handle],,*,Target,C[1 Npc_Foo],Phaser Beam,Pn.abc,Phaser,,100,100\n"
            )
        };
        let mine = dir.join("combatlog.log");
        std::fs::write(
            &mine,
            format!("{}{}", fight(20, "Kestrel"), fight(22, "Kestrel")),
        )
        .unwrap();
        let run = dir.join("run.log");
        std::fs::write(&run, fight(21, "Somebody")).unwrap();

        let settings = AnalysisSettings {
            combatlog_file: mine.to_string_lossy().into_owned(),
            ..Default::default()
        };
        let (instruction_tx, instruction_rx) = unbounded();
        let (tx, rx) = unbounded();
        let mut context = AnalysisContext::new(
            instruction_rx,
            HandlerContext {
                tx,
                auto_refresh: false,
                list_refresh: true,
                id: 0,
                viewport: ViewportId::ROOT,
            },
            instruction_tx,
            settings,
            Context::default(),
            Arc::new(AtomicBool::new(false)),
            Arc::new(JobStatus::default()),
            1.0,
        );
        context.refresh(false);
        let _ = rx.try_iter().count();

        context.read_one_log(run.clone(), 0);
        let answered: Vec<_> = rx.try_iter().collect();
        assert_eq!(1, answered.len(), "one answer, about the log it was given");
        match &answered[0] {
            AnalysisInfo::OneLog { path, combat } => {
                assert_eq!(&run, path);
                let combat = combat.as_ref().expect("the run holds a fight");
                assert!(
                    combat.players.len() == 1,
                    "the fight read is the one in the run"
                );
            }
            _ => panic!("expected the run to come back as OneLog"),
        }

        // And the analyzer is still holding the reader's log.
        context.refresh(false);
        let mine_again = rx
            .try_iter()
            .filter_map(|info| match info {
                AnalysisInfo::Refreshed { combats, .. } => Some(combats),
                _ => None,
            })
            .last()
            .expect("the reader's own log is still the one being read");
        assert_eq!(2, mine_again.len(), "both of the reader's fights, still");

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The "Clear Log File" dialog refreshes the combats list via
    /// `refresh_combats_list`. That must deliver the list only to the requesting
    /// handler (the main window) as a `CombatsListRefreshed` — never a
    /// `Refreshed`, which would move the main view onto the newest combat, and
    /// never to the overlay.
    #[test]
    fn refresh_combats_list_updates_only_requesting_handler_without_switching_view() {
        let dir =
            std::env::temp_dir().join(format!("cla-list-refresh-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("combatlog.log");

        let combat = |hh: u32, mm: u32| {
            format!(
                "26:07:23:{hh:02}:{mm:02}:00.0::Kestrel,P[1@2 Kestrel@handle],,*,Target,C[1 Npc_Foo],Phaser Beam,Pn.abc,Phaser,,100,100\n"
            )
        };
        std::fs::write(&log, format!("{}{}", combat(20, 0), combat(20, 5))).unwrap();

        let settings = AnalysisSettings {
            combatlog_file: log.to_string_lossy().into_owned(),
            ..Default::default()
        };

        let (instruction_tx, instruction_rx) = unbounded();
        let (main_tx, main_rx) = unbounded();
        let main_handler = HandlerContext {
            tx: main_tx,
            list_refresh: false,
            auto_refresh: false,
            id: 0,
            viewport: ViewportId::ROOT,
        };
        let mut context = AnalysisContext::new(
            instruction_rx,
            main_handler,
            instruction_tx,
            settings,
            Context::default(),
            Arc::new(AtomicBool::new(false)),
            Arc::new(JobStatus::default()),
            1.0,
        );
        let (overlay_tx, overlay_rx) = unbounded();
        context.handlers.push(HandlerContext {
            tx: overlay_tx,
            list_refresh: false,
            auto_refresh: true,
            id: 1,
            viewport: ViewportId::ROOT,
        });

        context.refresh_combats_list(0);

        let main_infos: Vec<_> = main_rx.try_iter().collect();
        assert_eq!(main_infos.len(), 1, "main window gets exactly one message");
        match &main_infos[0] {
            AnalysisInfo::CombatsListRefreshed { combats, .. } => {
                assert_eq!(combats.len(), 2, "the refreshed list holds every combat");
                // Each entry describes its own fight. What the views filter and
                // sort by travels with the combat rather than in a list beside
                // it, so a refresh cannot leave the two out of step.
                assert!(
                    combats.iter().all(|combat| !combat.base_name.is_empty()),
                    "every combat says which map it was"
                );
            }
            AnalysisInfo::Refreshed { .. } => {
                panic!("list-only refresh must not send Refreshed (it switches the main view)")
            }
            _ => panic!("expected CombatsListRefreshed"),
        }
        assert!(
            overlay_rx.try_iter().next().is_none(),
            "the overlay is left untouched by a list-only refresh"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn recognizes_combatlog_paths() {
        assert!(is_combatlog_path(Path::new("/logs/combatlog.log")));
        assert!(is_combatlog_path(Path::new(
            "/logs/combatlog_2026-07-22_00-00-00.log"
        )));
        assert!(!is_combatlog_path(Path::new("/logs/chat.log")));
        assert!(!is_combatlog_path(Path::new("/logs/.cla-consolidation")));
        assert!(!is_combatlog_path(Path::new("/logs/combatlog.log.tmp")));
    }

    #[test]
    fn rewrite_file_replaces_contents_atomically() {
        let dir = std::env::temp_dir().join(format!("cla-rewrite-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let target = dir.join("combatlog.log");

        std::fs::write(&target, b"old contents that are longer").unwrap();
        rewrite_file(&target, b"new").unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"new");
        // No temp file is left behind.
        assert!(!dir.join(".cla-log-rewrite.tmp").exists());

        // Rewriting to empty truncates the file.
        rewrite_file(&target, b"").unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
