//! Consolidation of STO's rotating combat logs into a single file.
//!
//! STO rotates its combat log by the hour, writing a new
//! `combatlog_<timestamp>.log` each time, and it does so on **every** system:
//! the switch that stops it is `-NoAutoRotateLogs` on the launcher's command
//! line, which is a client option and not a platform difference. This was
//! written believing it to be a Proton quirk, and gated to Linux on that
//! belief; the DPS League's own guide to turning rotation off, and the upstream
//! analyzer telling its Windows users to follow it, say otherwise.
//!
//! Rotation scatters combats across many files, breaking both browsing and the
//! live overlay (which follows one file).
//!
//! [`Consolidator`] rebuilds the Windows-like single `combatlog.log` in the
//! same folder: it appends every *complete* rotated file into it (then deletes
//! the original to avoid duplicating disk space) and mirrors the currently
//! *active* file's new bytes so it stays live. It runs in the background; the
//! analyzer reads whatever file the user configured (which may be
//! `combatlog.log` for the live / all-combats view, or a specific log to
//! review). A `protected` file passed to [`Consolidator::tick`] — the one being
//! read — is left untouched so opening a specific old log keeps working.
//!
//! Safety: the active file (still written by STO) is never deleted; a source is
//! deleted only after its bytes are appended, flushed and synced to disk, and
//! then read back from the merged file and compared byte-for-byte to the
//! source. Any failure rolls the merged file back to its previous length, so a
//! partial append is never left behind and a retry cannot duplicate data. The
//! mirror offset is persisted so a restart never re-appends the same bytes.
//! Verified that STO's rotated files do not duplicate each other's records, so
//! appending them cannot double-count damage.
//!
//! Two details carry that guarantee, and both once failed together (issue #1):
//!
//! - **A pass copies up to the length it measured, not to end of file.** The
//!   active file grows while it is copied; copying to EOF made every pass
//!   during a fight "fail" with more bytes than expected, and the whole
//!   append then hung on the rollback.
//! - **The rollback goes through its own write handle.** On Windows the std
//!   append handle has no `FILE_WRITE_DATA`, which changing a file's length
//!   requires, so `set_len` on it always fails there. With the rollback
//!   failing, each pass left its bytes in place, kept the old offset, and the
//!   next pass appended the same stretch again — combats saved from the merged
//!   log carried repeated blocks and inflated damage.
//!
//! Copying only up to the measured length has a consequence for a *complete*
//! file, which is deleted once merged: if the game was still finishing it,
//! the lines it added after the measurement would go with it. A complete file
//! whose length changed during its pass is therefore not deleted; its append is
//! undone and the next pass takes it whole ([`merge_complete`]).
//!
//! Should a rollback still fail (a full disk, lost permissions, another
//! program holding the file), the merged file holds bytes the offset does not
//! account for, and any further append would repeat them. The consolidator
//! then records where the clean part ends — in memory and in its state file,
//! so a restart does not forget it — and appends nothing until it has cut the
//! file back there. Every later pass tries that cut first; once it succeeds,
//! merging carries on as if nothing had happened. While it cannot, the reason
//! is offered to the window (`app::merge_pause`) through
//! [`Consolidator::pause`], because what the reader sees meanwhile is new
//! fights not turning up, and only they can free the disk or close the other
//! program.
//!
//! The cut is made only if the file is still exactly as the failed pass left
//! it. Deleting combats or clearing the log rewrites `combatlog.log`; after
//! that the bytes past the clean length are fights, not the stray copy, and
//! cutting there would destroy them. The record is then dropped, with a
//! warning, and merging resumes.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// The consolidated file, matching the name STO uses on Windows.
const TARGET_NAME: &str = "combatlog.log";
/// Sidecar remembering which active file we mirror and how far.
const STATE_NAME: &str = ".cla-consolidation";
/// Read-back chunk size when verifying appended bytes against the source.
const VERIFY_CHUNK: usize = 64 * 1024;

pub struct Consolidator {
    dir: PathBuf,
    target: PathBuf,
    /// Active (still-written) file currently mirrored, and how many of its
    /// bytes are already in `target`. Persisted across restarts.
    active: Option<PathBuf>,
    active_offset: u64,
    /// Set when an append could not be undone: `target` then holds bytes the
    /// offsets do not account for, and no pass may append until they are cut
    /// off. Persisted across restarts.
    stray: Option<Stray>,
    /// Why merging is paused; `None` while it runs.
    pause: Option<MergePause>,
}

/// Why merging is paused, for the window that tells the reader — sorted by
/// what they can do about it, since that is what the window has to say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergePause {
    pub cause: PauseCause,
    /// The system's own message, or for a damaged note the line that would
    /// not read.
    pub detail: String,
    /// The file the reader has to do something about.
    pub file: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseCause {
    /// The disk is full: free space.
    DiskFull,
    /// Another program holds the file without letting it be changed (on
    /// Windows): close it, or wait for the scan to end.
    HeldByAnotherProgram,
    /// Not allowed to change the file: read-only, or not ours.
    NotAllowed,
    /// The state file's record of the stray copy does not read. Nothing the
    /// reader can fix by hand; [`Consolidator::repair_damaged_note`] can.
    DamagedNote,
    /// Anything else; the system's message has to speak for itself.
    Other,
}

impl PauseCause {
    fn of(error: &io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Self::DiskFull,
            _ if is_sharing_violation(error) => Self::HeldByAnotherProgram,
            io::ErrorKind::PermissionDenied => Self::NotAllowed,
            _ => Self::Other,
        }
    }
}

/// Windows' ERROR_SHARING_VIOLATION (32) and ERROR_LOCK_VIOLATION (33):
/// another process has the file open, or part of it locked, in a way that
/// keeps others from writing. std gives them no `ErrorKind` of their own.
fn is_sharing_violation(error: &io::Error) -> bool {
    cfg!(windows) && matches!(error.raw_os_error(), Some(32 | 33))
}

/// Bytes in the merged file that no offset accounts for: everything past
/// `clean_len`, left by an append that could not be undone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Stray {
    clean_len: u64,
    /// The file's length right after the failed append, so the cut is made
    /// only if nothing has rewritten the file since. `None` when it could not
    /// be read then; the first later look is taken as that length.
    dirty_len: Option<u64>,
}

impl Consolidator {
    pub fn new(dir: &Path) -> Self {
        let target = dir.join(TARGET_NAME);
        let mut consolidator = Self {
            dir: dir.to_path_buf(),
            target,
            active: None,
            active_offset: 0,
            stray: None,
            pause: None,
        };
        consolidator.load_state();
        consolidator
    }

    /// Runs one consolidation pass; logs and swallows I/O errors so a transient
    /// failure never takes down analysis. `protected` is a file currently being
    /// analyzed directly (e.g. an old log the user opened): it is left entirely
    /// untouched — neither merged nor deleted — so it stays available to read.
    pub fn tick(&mut self, protected: Option<&Path>) {
        if !self.cut_off_stray() {
            return;
        }
        match self.run(protected) {
            Ok(()) => {}
            Err(AppendError::Retry(e)) => log::warn!("combatlog consolidation: {e}"),
            Err(AppendError::Stuck {
                cause,
                rollback,
                target_len,
            }) => {
                let dirty_len = fs::metadata(&self.target).ok().map(|m| m.len());
                self.stray = Some(Stray {
                    clean_len: target_len,
                    dirty_len,
                });
                self.save_state();
                log::error!(
                    "combatlog consolidation paused: an append to '{}' failed ({cause}) \
                     and could not be undone ({rollback}); the file should end at byte \
                     {target_len} but is {dirty_len:?} long. Nothing more is appended \
                     until the extra bytes are cut off; every pass retries that.",
                    self.target.display()
                );
                self.pause = Some(self.paused_by(&rollback));
            }
        }
    }

    /// Why merging is paused, for the window to show; `None` while it runs.
    pub fn pause(&self) -> Option<&MergePause> {
        self.pause.as_ref()
    }

    /// The reader's way out of a damaged note, which they cannot repair by
    /// hand: forget the unreadable record and carry on. The cost, which the
    /// window states, is that one stray copy — if there was one — stays in the
    /// merged file. Does nothing for any other pause, whose cause is outside
    /// the program and has to be dealt with there.
    pub fn repair_damaged_note(&mut self) {
        if self
            .pause
            .as_ref()
            .is_some_and(|p| p.cause == PauseCause::DamagedNote)
        {
            log::warn!(
                "combatlog consolidation: the reader chose to drop the unreadable record in \
                 '{}'; merging resumes, and a stray copy it described, if any, stays",
                self.state_path().display()
            );
            self.stray = None;
            self.pause = None;
            self.save_state();
        }
    }

    fn paused_by(&self, error: &io::Error) -> MergePause {
        MergePause {
            cause: PauseCause::of(error),
            detail: error.to_string(),
            file: self.target.clone(),
        }
    }

    /// Cuts off what a failed append left behind, before anything else is
    /// appended. Returns whether the pass may go on.
    fn cut_off_stray(&mut self) -> bool {
        let Some(stray) = self.stray else {
            return self.pause.is_none();
        };
        let len = match fs::metadata(&self.target) {
            Ok(m) => m.len(),
            Err(e) => {
                self.pause = Some(self.paused_by(&e));
                return false;
            }
        };
        if len < stray.clean_len || stray.dirty_len.is_some_and(|dirty| dirty != len) {
            // Rewritten since — combats deleted or the log cleared. The bytes
            // past the clean length are fights now, not the stray copy.
            log::warn!(
                "combatlog consolidation: '{}' changed (now {len} bytes, expected {:?}) \
                 before its stray bytes past {} could be cut off; leaving it as it is \
                 and resuming. A fight kept by that change may still hold a repeated part.",
                self.target.display(),
                stray.dirty_len,
                stray.clean_len
            );
        } else if let Err(e) = roll_back(&self.target, stray.clean_len) {
            self.pause = Some(self.paused_by(&e));
            return false;
        } else {
            log::info!(
                "combatlog consolidation: cut '{}' back to {} bytes; merging resumes",
                self.target.display(),
                stray.clean_len
            );
        }
        self.stray = None;
        self.pause = None;
        self.save_state();
        true
    }

    fn run(&mut self, protected: Option<&Path>) -> Result<(), AppendError> {
        let rotated = self.rotated_files()?;
        if rotated.is_empty() {
            // Nothing to consolidate — e.g. on Windows, or before STO ran.
            return Ok(());
        }

        // The active file is the one STO still writes: most recently modified.
        let active = rotated
            .iter()
            .max_by_key(|(_, mtime)| *mtime)
            .map(|(path, _)| path.clone())
            .expect("rotated is non-empty");

        // Complete files: everything except the active one (and the protected
        // one being read), oldest first so the merged log stays in order.
        let mut complete: Vec<PathBuf> = rotated
            .into_iter()
            .map(|(path, _)| path)
            .filter(|path| path != &active && Some(path.as_path()) != protected)
            .collect();
        complete.sort_by_cached_key(|path| first_record_key(path));

        let mut target = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.target)?;

        for file in &complete {
            // If this was the file we had been mirroring, only its tail beyond
            // the mirror offset is still missing from the target.
            let from = if self.active.as_ref() == Some(file) {
                self.active_offset
            } else {
                0
            };
            let len = fs::metadata(file)?.len();
            merge_complete(file, from, len, &mut target, &self.target)?;
        }

        // If the previously-mirrored active file was just merged & deleted,
        // drop that state before mirroring the new active file.
        if self
            .active
            .as_ref()
            .is_some_and(|prev| complete.contains(prev))
        {
            self.active = None;
            self.active_offset = 0;
        }

        // Mirror the active file's new bytes so the overlay follows it live.
        let from = if self.active.as_deref() == Some(active.as_path()) {
            self.active_offset
        } else {
            0
        };
        let new_offset = append_verified(&active, from, &mut target, &self.target)?;
        self.active = Some(active);
        self.active_offset = new_offset;
        self.save_state();
        Ok(())
    }

    fn rotated_files(&self) -> io::Result<Vec<(PathBuf, SystemTime)>> {
        let mut files = Vec::new();
        for entry in fs::read_dir(&self.dir)? {
            let entry = entry?;
            let name = entry.file_name();
            // Matched without regard to case. The game writes the name in
            // lower case, but the guides that tell players about rotation show
            // it as `Combatlog_..._.Log`, and Windows would not care either
            // way — a case-sensitive test that happened to be wrong would find
            // nothing at all and leave the whole feature quietly dead.
            let name = name.to_string_lossy().to_lowercase();
            // The consolidated target ("combatlog.log") has no '_', so the
            // "combatlog_" prefix excludes it from being consumed.
            if name.starts_with("combatlog_") && name.ends_with(".log") {
                let mtime = entry
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(SystemTime::UNIX_EPOCH);
                files.push((entry.path(), mtime));
            }
        }
        Ok(files)
    }

    fn state_path(&self) -> PathBuf {
        self.dir.join(STATE_NAME)
    }

    fn load_state(&mut self) {
        let Ok(content) = fs::read_to_string(self.state_path()) else {
            return;
        };
        let mut lines = content.lines();
        if let (Some(name), Some(offset)) = (lines.next(), lines.next())
            && !name.is_empty()
        {
            self.active = Some(self.dir.join(name));
            self.active_offset = offset.trim().parse().unwrap_or(0);
        }
        match lines.next().map(parse_stray) {
            None | Some(Ok(None)) => {}
            Some(Ok(Some(stray))) => self.stray = Some(stray),
            // Not knowing where the clean part ends, any append might repeat
            // a stray copy and any cut might destroy fights: do neither.
            Some(Err(line)) => {
                log::error!(
                    "combatlog consolidation paused: unreadable third line {line:?} in '{}'",
                    self.state_path().display()
                );
                self.pause = Some(MergePause {
                    cause: PauseCause::DamagedNote,
                    detail: format!("unreadable line: {line:?}"),
                    file: self.state_path(),
                });
            }
        }
    }

    fn save_state(&self) {
        let name = self
            .active
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut content = format!("{}\n{}\n", name, self.active_offset);
        if let Some(stray) = self.stray {
            content.push_str(&format_stray(stray));
            content.push('\n');
        }
        // Write + rename so a crash mid-write can't leave a torn state file.
        let tmp = self.dir.join(format!("{STATE_NAME}.tmp"));
        if fs::write(&tmp, content).is_ok() {
            let _ = fs::rename(&tmp, self.state_path());
        }
    }
}

/// The state file's optional third line: `stray <clean_len> <dirty_len|->`.
/// Versions before it read only the first two lines and ignore it.
fn format_stray(stray: Stray) -> String {
    let dirty = stray
        .dirty_len
        .map_or_else(|| "-".to_string(), |len| len.to_string());
    format!("stray {} {dirty}", stray.clean_len)
}

/// Reads the third line back: `Ok(None)` for an empty one, `Err` with the line
/// when it is not one [`format_stray`] wrote.
fn parse_stray(line: &str) -> Result<Option<Stray>, String> {
    let line = line.trim();
    if line.is_empty() {
        return Ok(None);
    }
    let mut parts = line.split_whitespace();
    let parsed = match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some("stray"), Some(clean), Some(dirty), None) => {
            clean.parse().ok().and_then(|clean_len| {
                let dirty_len = match dirty {
                    "-" => Some(None),
                    _ => dirty.parse().ok().map(Some),
                }?;
                Some(Stray {
                    clean_len,
                    dirty_len,
                })
            })
        }
        _ => None,
    };
    parsed.map(Some).ok_or_else(|| line.to_string())
}

/// Why a pass stopped, which decides whether the next one may try again.
#[derive(Debug)]
enum AppendError {
    /// Nothing is left behind in the merged file: either nothing was written,
    /// or what was written has been cut off again. The next pass retries.
    Retry(io::Error),
    /// The append failed and cutting it off failed too, so the merged file
    /// ends past `target_len` with bytes no offset accounts for.
    Stuck {
        cause: io::Error,
        rollback: io::Error,
        target_len: u64,
    },
}

impl From<io::Error> for AppendError {
    fn from(e: io::Error) -> Self {
        Self::Retry(e)
    }
}

/// Appends `src[from..]`, as long as `src` is at this moment, to the
/// consolidated `target`. See [`append_range`].
fn append_verified(
    src: &Path,
    from: u64,
    target: &mut File,
    target_path: &Path,
) -> Result<u64, AppendError> {
    let len = fs::metadata(src)?.len();
    append_range(src, from, len, target, target_path)
}

/// Appends `src[from..to]` to the consolidated `target`, then proves the bytes
/// landed before the caller trusts (and may delete) the source. Returns `to` so
/// the caller can record the new mirror offset.
///
/// `to` is the source's length measured before copying, and the copy stops
/// there even when the file has grown since — the active file is being
/// written while it is read, and the bytes beyond `to` are the next pass's.
///
/// Safety: on ANY failure the target is cut back to its pre-append length, so a
/// partial write is never left behind and a retry re-appends cleanly without
/// duplicating. On success the freshly appended range is read back from the
/// merged file and compared byte-for-byte to the source, so a source is only
/// ever deleted once its data is provably present in the merged file.
fn append_range(
    src: &Path,
    from: u64,
    to: u64,
    target: &mut File,
    target_path: &Path,
) -> Result<u64, AppendError> {
    let base = target.metadata()?.len();
    match append_and_verify(src, from, to, target, target_path, base) {
        Ok(()) => Ok(to),
        Err(cause) => Err(undo(target_path, base, cause)),
    }
}

/// Appends a complete file's `src[from..len]` and deletes it. `len` was
/// measured before the copy, and the copy stops there: had the game still been
/// finishing the file, whatever it added since would be deleted with it. So
/// the length is checked again first, and a file that grew is not deleted —
/// the append is undone and the next pass takes it whole.
fn merge_complete(
    file: &Path,
    from: u64,
    len: u64,
    target: &mut File,
    target_path: &Path,
) -> Result<(), AppendError> {
    let base = target.metadata()?.len();
    append_range(file, from, len, target, target_path)?;
    let now = fs::metadata(file)?.len();
    if now != len {
        return Err(undo(
            target_path,
            base,
            io::Error::other(format!(
                "'{}' grew from {len} to {now} bytes while being merged; retrying",
                file.display()
            )),
        ));
    }
    fs::remove_file(file)?;
    Ok(())
}

/// Cuts the merged file back to `base` after `cause` stopped an append, and
/// says whether that left it clean.
fn undo(target_path: &Path, base: u64, cause: io::Error) -> AppendError {
    match roll_back(target_path, base) {
        Ok(()) => AppendError::Retry(cause),
        Err(rollback) => AppendError::Stuck {
            cause,
            rollback,
            target_len: base,
        },
    }
}

/// Cuts the merged file back to `len` through a handle of its own. The append
/// handle cannot do it on Windows: std opens it without `FILE_WRITE_DATA`,
/// which changing a file's length requires, so `set_len` on it always fails
/// there. A plain write handle has that right on every platform.
fn roll_back(target_path: &Path, len: u64) -> io::Result<()> {
    let file = OpenOptions::new().write(true).open(target_path)?;
    file.set_len(len)?;
    file.sync_data()
}

fn append_and_verify(
    src: &Path,
    from: u64,
    to: u64,
    target: &mut File,
    target_path: &Path,
    base: u64,
) -> io::Result<()> {
    if from >= to {
        return Ok(()); // nothing new to copy
    }
    let wanted = to - from;
    let mut source = File::open(src)?;
    source.seek(SeekFrom::Start(from))?;
    let copied = io::copy(&mut (&mut source).take(wanted), target)?;
    target.flush()?;
    target.sync_data()?;
    if copied != wanted {
        return Err(io::Error::other(format!(
            "short read while consolidating combat log: {copied} of {wanted} bytes"
        )));
    }
    if base + copied != target.metadata()?.len() {
        return Err(io::Error::other(
            "short write while consolidating combat log",
        ));
    }
    verify_range(src, from, target_path, base, copied)
}

/// Streams `target[base..base + count]` and `src[from..from + count]` and errors
/// unless every byte matches, so a mismatch stops the source from being deleted.
fn verify_range(
    src: &Path,
    from: u64,
    target_path: &Path,
    base: u64,
    count: u64,
) -> io::Result<()> {
    let mut source = File::open(src)?;
    source.seek(SeekFrom::Start(from))?;
    let mut merged = File::open(target_path)?;
    merged.seek(SeekFrom::Start(base))?;

    let mut source_buf = vec![0u8; VERIFY_CHUNK];
    let mut merged_buf = vec![0u8; VERIFY_CHUNK];
    let mut remaining = count;
    while remaining > 0 {
        let chunk = remaining.min(VERIFY_CHUNK as u64) as usize;
        source.read_exact(&mut source_buf[..chunk])?;
        merged.read_exact(&mut merged_buf[..chunk])?;
        if source_buf[..chunk] != merged_buf[..chunk] {
            return Err(io::Error::other(
                "merged combat log does not match source; keeping the original",
            ));
        }
        remaining -= chunk as u64;
    }
    Ok(())
}

/// Sort key for chronological ordering. STO records start with a fixed-width
/// `YY:MM:DD:HH:MM:SS.s` timestamp that sorts lexicographically in time order;
/// falls back to the file name when the first line can't be read.
fn first_record_key(path: &Path) -> String {
    if let Ok(mut file) = File::open(path) {
        let mut buf = [0u8; 24];
        if let Ok(read) = file.read(&mut buf)
            && let Ok(text) = std::str::from_utf8(&buf[..read])
            && let Some(timestamp) = text.split("::").next()
            && !timestamp.is_empty()
        {
            return timestamp.to_string();
        }
    }
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(dir: &Path, name: &str, content: &str) {
        std::fs::write(dir.join(name), content).unwrap();
    }

    #[test]
    fn merges_complete_files_and_mirrors_active() {
        let dir =
            std::env::temp_dir().join(format!("cla-consolidation-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        // Two complete (older) files and one active (newest) one. Give the
        // active file the latest mtime by writing it last.
        write(
            &dir,
            "combatlog_2026-07-19_10-00-00.log",
            "26:07:19:10:00:00.0::a\n",
        );
        write(
            &dir,
            "combatlog_2026-07-19_11-00-00.log",
            "26:07:19:11:00:00.0::b\n",
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
        write(
            &dir,
            "combatlog_2026-07-19_12-00-00.log",
            "26:07:19:12:00:00.0::c\n",
        );

        let mut consolidator = Consolidator::new(&dir);
        consolidator.tick(None);

        // Complete files are merged and deleted; the active one is kept.
        assert!(!dir.join("combatlog_2026-07-19_10-00-00.log").exists());
        assert!(!dir.join("combatlog_2026-07-19_11-00-00.log").exists());
        assert!(dir.join("combatlog_2026-07-19_12-00-00.log").exists());

        let merged = std::fs::read_to_string(&consolidator.target).unwrap();
        assert_eq!(
            merged,
            "26:07:19:10:00:00.0::a\n26:07:19:11:00:00.0::b\n26:07:19:12:00:00.0::c\n"
        );

        // Active file grows; a second tick appends only the new bytes (no dup).
        std::fs::OpenOptions::new()
            .append(true)
            .open(dir.join("combatlog_2026-07-19_12-00-00.log"))
            .unwrap()
            .write_all(b"26:07:19:12:00:01.0::d\n")
            .unwrap();
        consolidator.tick(None);
        let merged = std::fs::read_to_string(&consolidator.target).unwrap();
        assert_eq!(
            merged.matches("::c").count(),
            1,
            "active must not be duplicated"
        );
        assert!(merged.ends_with("26:07:19:12:00:01.0::d\n"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Safety check against a COPY of the real rotating logs: every line must
    /// survive consolidation exactly once (no loss, no duplication). Point
    /// `CLA_TEST_LOG_DIR` at the game's GameClient log folder and run with:
    /// `CLA_TEST_LOG_DIR=<path> cargo test verify_against_real_logs -- --ignored --nocapture`.
    #[test]
    #[ignore = "reads the real STO log folder"]
    fn verify_against_real_logs() {
        let Some(real) = std::env::var_os("CLA_TEST_LOG_DIR") else {
            println!("set CLA_TEST_LOG_DIR to the GameClient log folder to run this test");
            return;
        };
        let real = Path::new(&real);
        let dir = std::env::temp_dir().join("cla-consolidation-real");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let mut total_lines = 0usize;
        for entry in std::fs::read_dir(real).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with("combatlog_") && name.ends_with(".log") {
                let content = std::fs::read(entry.path()).unwrap();
                total_lines += content.iter().filter(|&&b| b == b'\n').count();
                std::fs::write(dir.join(name), content).unwrap();
            }
        }

        let mut consolidator = Consolidator::new(&dir);
        consolidator.tick(None);

        let merged = std::fs::read(&consolidator.target).unwrap();
        let merged_lines = merged.iter().filter(|&&b| b == b'\n').count();
        println!("source lines: {total_lines}, merged lines: {merged_lines}");
        assert_eq!(
            merged_lines, total_lines,
            "line count changed after consolidation"
        );

        // Only the active file should remain alongside the consolidated target.
        let remaining: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| n.starts_with("combatlog_") && n.ends_with(".log"))
            .collect();
        println!("remaining rotated files: {remaining:?}");
        assert_eq!(remaining.len(), 1, "exactly the active file should remain");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn verify_range_detects_mismatch_and_accepts_match() {
        let dir =
            std::env::temp_dir().join(format!("cla-consolidation-verify-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let src = dir.join("src");
        std::fs::write(&src, b"hello world").unwrap();

        // A merged file whose tail matches the source: verification passes.
        let good = dir.join("good");
        std::fs::write(&good, b"XXXXhello world").unwrap();
        assert!(verify_range(&src, 0, &good, 4, 11).is_ok());

        // A merged file whose tail differs: verification must reject it, so the
        // caller never deletes the original.
        let bad = dir.join("bad");
        std::fs::write(&bad, b"XXXXhello WORLD").unwrap();
        assert!(verify_range(&src, 0, &bad, 4, 11).is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn preserves_every_byte_including_large_files() {
        let dir =
            std::env::temp_dir().join(format!("cla-consolidation-large-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        // One complete file larger than the verification chunk, to exercise the
        // multi-chunk read-back path, plus a small one; newest is active.
        let big: String = (0..5000)
            .map(|i| format!("26:07:19:10:{:02}:{:02}.0::line-{i}\n", i / 60 % 60, i % 60))
            .collect();
        assert!(
            big.len() > VERIFY_CHUNK,
            "big file must span multiple chunks"
        );
        write(&dir, "combatlog_2026-07-19_10-00-00.log", &big);
        write(
            &dir,
            "combatlog_2026-07-19_11-00-00.log",
            "26:07:19:11:00:00.0::mid\n",
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
        write(
            &dir,
            "combatlog_2026-07-19_12-00-00.log",
            "26:07:19:12:00:00.0::active\n",
        );

        let expected = format!("{big}26:07:19:11:00:00.0::mid\n26:07:19:12:00:00.0::active\n");

        let mut consolidator = Consolidator::new(&dir);
        consolidator.tick(None);

        let merged = std::fs::read_to_string(&consolidator.target).unwrap();
        assert_eq!(merged, expected, "every byte must survive exactly once");
        // Only the active (newest) rotated file remains.
        assert!(dir.join("combatlog_2026-07-19_12-00-00.log").exists());
        assert!(!dir.join("combatlog_2026-07-19_10-00-00.log").exists());
        assert!(!dir.join("combatlog_2026-07-19_11-00-00.log").exists());

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A fresh, empty scratch directory for one test.
    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("cla-consolidation-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn open_target(path: &Path) -> File {
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap()
    }

    /// The active file grows between measuring it and copying it. The pass must
    /// copy what it measured and succeed, leaving the rest to the next pass —
    /// issue #1 began with this case counted as a failure.
    #[test]
    fn a_source_that_grows_while_copied_is_copied_up_to_its_measured_length() {
        let dir = scratch("grows");
        let src = dir.join("combatlog_active.log");
        let target_path = dir.join(TARGET_NAME);
        // Measured at 6 bytes; by the time the copy runs, 6 more were written.
        std::fs::write(&src, b"first\nlater\n").unwrap();
        let mut target = open_target(&target_path);

        let reached = append_range(&src, 0, 6, &mut target, &target_path).unwrap();
        assert_eq!(reached, 6);
        assert_eq!(std::fs::read(&target_path).unwrap(), b"first\n");

        // The next pass takes the rest, and nothing appears twice.
        let reached = append_range(&src, reached, 12, &mut target, &target_path).unwrap();
        assert_eq!(reached, 12);
        assert_eq!(std::fs::read(&target_path).unwrap(), b"first\nlater\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A complete file the game was still finishing must not be deleted with
    /// its last lines missing: the append is undone and the file kept whole.
    #[test]
    fn a_complete_file_that_grew_after_measuring_is_kept_and_not_merged() {
        let dir = scratch("late");
        let file = dir.join("combatlog_2026-07-19_11-00-00.log");
        let target_path = dir.join(TARGET_NAME);
        std::fs::write(&target_path, b"earlier\n").unwrap();
        // Measured at 6 bytes; the game has written 5 more since.
        std::fs::write(&file, b"first\nlate\n").unwrap();
        let mut target = open_target(&target_path);

        let result = merge_complete(&file, 0, 6, &mut target, &target_path);
        assert!(matches!(result, Err(AppendError::Retry(_))), "{result:?}");
        assert!(file.exists(), "a file that grew must not be deleted");
        assert_eq!(std::fs::read(&target_path).unwrap(), b"earlier\n");

        // Measured again, it merges whole and goes.
        merge_complete(&file, 0, 11, &mut target, &target_path).unwrap();
        assert!(!file.exists());
        assert_eq!(
            std::fs::read(&target_path).unwrap(),
            b"earlier\nfirst\nlate\n"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The file being mirrored rotates out: only its tail beyond the mirror
    /// offset is still missing, and only that may be appended.
    #[test]
    fn a_mirrored_file_that_rotates_out_contributes_only_its_tail() {
        let dir = scratch("rotate");
        let first = "combatlog_2026-07-19_11-00-00.log";
        write(&dir, first, "26:07:19:11:00:00.0::a\n");
        let mut consolidator = Consolidator::new(&dir);
        consolidator.tick(None);

        // The game finishes the file, then starts the next one.
        std::fs::OpenOptions::new()
            .append(true)
            .open(dir.join(first))
            .unwrap()
            .write_all(b"26:07:19:11:59:59.0::b\n")
            .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        write(
            &dir,
            "combatlog_2026-07-19_12-00-00.log",
            "26:07:19:12:00:00.0::c\n",
        );
        consolidator.tick(None);

        let merged = std::fs::read_to_string(&consolidator.target).unwrap();
        assert_eq!(
            merged,
            "26:07:19:11:00:00.0::a\n26:07:19:11:59:59.0::b\n26:07:19:12:00:00.0::c\n"
        );
        assert!(!dir.join(first).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The cause of issue #1, measured where it lives: on Windows a handle
    /// opened for appending cannot change the file's length, which is why
    /// [`roll_back`] opens its own. If this starts failing, std has changed
    /// how it opens append handles, and the comment on `roll_back` is stale.
    #[cfg(windows)]
    #[test]
    fn an_append_handle_cannot_change_a_files_length_on_windows() {
        let dir = scratch("append-handle");
        let path = dir.join(TARGET_NAME);
        std::fs::write(&path, b"0123456789").unwrap();
        let append = open_target(&path);
        assert!(append.set_len(4).is_err(), "the append handle cut the file");
        roll_back(&path, 4).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"0123");
        drop(append);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A failed append is cut off again, so the next pass, which starts from
    /// the same offset, does not write the same bytes a second time.
    #[test]
    fn a_failed_append_leaves_the_merged_file_as_it_was() {
        let dir = scratch("rollback");
        let src = dir.join("combatlog_active.log");
        let target_path = dir.join(TARGET_NAME);
        std::fs::write(&target_path, b"earlier\n").unwrap();
        // The source is shorter than the length the pass believes it has.
        std::fs::write(&src, b"short\n").unwrap();
        let mut target = open_target(&target_path);

        let result = append_range(&src, 0, 100, &mut target, &target_path);
        assert!(matches!(result, Err(AppendError::Retry(_))), "{result:?}");
        assert_eq!(std::fs::read(&target_path).unwrap(), b"earlier\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// When the cut-off itself fails, the merged file holds bytes no offset
    /// accounts for. That has to be reported as such, not as a retryable error.
    #[cfg(unix)]
    #[test]
    fn an_append_that_cannot_be_undone_is_reported_as_stuck() {
        use std::os::unix::fs::PermissionsExt;
        let dir = scratch("stuck");
        let src = dir.join("combatlog_active.log");
        let target_path = dir.join(TARGET_NAME);
        std::fs::write(&target_path, b"earlier\n").unwrap();
        std::fs::write(&src, b"short\n").unwrap();
        // The append handle is already open; a new write handle is refused.
        let mut target = open_target(&target_path);
        std::fs::set_permissions(&target_path, std::fs::Permissions::from_mode(0o444)).unwrap();

        let result = append_range(&src, 0, 100, &mut target, &target_path);
        std::fs::set_permissions(&target_path, std::fs::Permissions::from_mode(0o644)).unwrap();
        match result {
            Err(AppendError::Stuck { target_len, .. }) => assert_eq!(target_len, 8),
            other => panic!("expected Stuck, got {other:?}"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    const ACTIVE: &str = "combatlog_2026-07-19_12-00-00.log";
    const LINE_C: &str = "26:07:19:12:00:00.0::c\n";
    const LINE_D: &str = "26:07:19:12:00:01.0::d\n";

    /// A merged file whose first `LINE_C` is mirrored, followed by `stray`, and
    /// a state file saying so: what a stuck pass leaves behind.
    fn left_stuck(dir: &Path, stray: &str) -> u64 {
        write(dir, ACTIVE, &format!("{LINE_C}{LINE_D}"));
        write(dir, TARGET_NAME, &format!("{LINE_C}{stray}"));
        let clean_len = LINE_C.len() as u64;
        let mut consolidator = Consolidator::new(dir);
        consolidator.active = Some(dir.join(ACTIVE));
        consolidator.active_offset = clean_len;
        consolidator.stray = Some(Stray {
            clean_len,
            dirty_len: Some((LINE_C.len() + stray.len()) as u64),
        });
        consolidator.save_state();
        clean_len
    }

    /// The stray copy is cut off before anything is appended — also after a
    /// restart, which is why the record is in the state file and not only in
    /// memory — and merging then carries on with every line once.
    #[test]
    fn a_stray_copy_is_cut_off_after_a_restart_and_merging_resumes() {
        let dir = scratch("stray");
        left_stuck(&dir, "26:07:19:12:00:01.0::d-partial");

        let mut restarted = Consolidator::new(&dir);
        assert!(
            restarted.stray.is_some(),
            "the record must survive a restart"
        );
        restarted.tick(None);

        let merged = std::fs::read_to_string(dir.join(TARGET_NAME)).unwrap();
        assert_eq!(merged, format!("{LINE_C}{LINE_D}"));
        assert_eq!(restarted.pause(), None);
        let state = std::fs::read_to_string(dir.join(STATE_NAME)).unwrap();
        assert_eq!(
            state.lines().count(),
            2,
            "the record goes once cut: {state:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Deleting combats rewrites the merged file. What lies past the clean
    /// length is then fights, and cutting there would destroy them.
    #[test]
    fn a_merged_file_rewritten_since_is_not_cut() {
        let dir = scratch("rewritten");
        left_stuck(&dir, "stray\n");
        let rewritten = format!("{LINE_C}a fight that was kept, longer than the stray\n");
        write(&dir, TARGET_NAME, &rewritten);

        let mut consolidator = Consolidator::new(&dir);
        consolidator.tick(None);

        let merged = std::fs::read_to_string(dir.join(TARGET_NAME)).unwrap();
        assert!(
            merged.starts_with(&rewritten),
            "the rewritten file was cut: {merged:?}"
        );
        assert_eq!(consolidator.stray, None);
        assert_eq!(consolidator.pause(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// While the cut cannot be made, nothing is appended and the window is
    /// told why; once it can, merging resumes and the message goes.
    #[cfg(unix)]
    #[test]
    fn a_cut_that_fails_pauses_merging_and_says_so_until_it_succeeds() {
        use std::os::unix::fs::PermissionsExt;
        let dir = scratch("paused");
        let stray = "stray\n";
        left_stuck(&dir, stray);
        let target = dir.join(TARGET_NAME);
        let mut consolidator = Consolidator::new(&dir);

        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o444)).unwrap();
        consolidator.tick(None);
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(
            std::fs::read_to_string(&target).unwrap(),
            format!("{LINE_C}{stray}"),
            "nothing may be appended while the stray copy is there"
        );
        let pause = consolidator.pause().expect("the pause must be reported");
        assert_eq!(pause.cause, PauseCause::NotAllowed, "{pause:?}");
        assert_eq!(pause.file, target);

        consolidator.tick(None);
        assert_eq!(
            std::fs::read_to_string(&target).unwrap(),
            format!("{LINE_C}{LINE_D}")
        );
        assert_eq!(consolidator.pause(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// What the window tells the reader to do follows from the error, so the
    /// sorting is pinned for the causes a reader can act on.
    #[test]
    fn a_pause_is_sorted_by_what_the_reader_can_do() {
        use io::ErrorKind;
        let cause = |kind| PauseCause::of(&io::Error::from(kind));
        assert_eq!(cause(ErrorKind::StorageFull), PauseCause::DiskFull);
        assert_eq!(cause(ErrorKind::QuotaExceeded), PauseCause::DiskFull);
        assert_eq!(cause(ErrorKind::PermissionDenied), PauseCause::NotAllowed);
        assert_eq!(cause(ErrorKind::Other), PauseCause::Other);
        let sharing = PauseCause::of(&io::Error::from_raw_os_error(32));
        if cfg!(windows) {
            assert_eq!(sharing, PauseCause::HeldByAnotherProgram);
        } else {
            // 32 is EPIPE elsewhere; it must not read as a held file.
            assert_ne!(sharing, PauseCause::HeldByAnotherProgram);
        }
    }

    /// Repairing is only for the damaged note: any other pause has its cause
    /// outside the program, and dropping the record there would let the next
    /// append repeat the stray copy.
    #[test]
    fn repair_does_nothing_to_a_pause_it_cannot_fix() {
        let dir = scratch("repair-other");
        left_stuck(&dir, "stray\n");
        let mut consolidator = Consolidator::new(&dir);
        let pause = MergePause {
            cause: PauseCause::DiskFull,
            detail: String::new(),
            file: dir.join(TARGET_NAME),
        };
        consolidator.pause = Some(pause.clone());
        consolidator.repair_damaged_note();
        assert_eq!(consolidator.pause(), Some(&pause));
        assert!(consolidator.stray.is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Pins the state file. Its first two lines are what every earlier version
    /// wrote and reads; the third is optional and those versions ignore it.
    /// If this fails, the format changed: keep old files readable (a missing
    /// third line must stay "no stray"), and never let a line that does not
    /// parse be read as "no stray" — that is the one reading that can repeat
    /// or destroy data.
    #[test]
    fn the_state_file_format_is_pinned() {
        let stray = Stray {
            clean_len: 10,
            dirty_len: Some(25),
        };
        assert_eq!(format_stray(stray), "stray 10 25");
        assert_eq!(parse_stray("stray 10 25"), Ok(Some(stray)));
        let unknown = Stray {
            clean_len: 10,
            dirty_len: None,
        };
        assert_eq!(format_stray(unknown), "stray 10 -");
        assert_eq!(parse_stray("stray 10 -"), Ok(Some(unknown)));
        assert_eq!(parse_stray(""), Ok(None));
        for bad in [
            "stray",
            "stray 10",
            "stray x 25",
            "stray 10 25 1",
            "junk 10 25",
        ] {
            assert!(
                parse_stray(bad).is_err(),
                "{bad:?} must not read as no stray"
            );
        }

        // A file from before the third line: no stray, merging runs.
        let dir = scratch("format");
        write(&dir, STATE_NAME, &format!("{ACTIVE}\n7\n"));
        let old = Consolidator::new(&dir);
        assert_eq!((old.stray, old.pause()), (None, None));
        assert_eq!(old.active_offset, 7);

        // A third line that does not parse pauses merging, and says so.
        write(&dir, STATE_NAME, &format!("{ACTIVE}\n7\nstray ten\n"));
        write(&dir, ACTIVE, LINE_C);
        let mut damaged = Consolidator::new(&dir);
        assert_eq!(
            damaged.pause().map(|p| p.cause),
            Some(PauseCause::DamagedNote)
        );
        damaged.tick(None);
        assert!(!dir.join(TARGET_NAME).exists(), "nothing may be merged");

        // The reader's way out: the record goes, merging resumes, and the
        // note is whole again for the next start.
        damaged.repair_damaged_note();
        assert_eq!(damaged.pause(), None);
        damaged.tick(None);
        assert!(dir.join(TARGET_NAME).exists(), "merging must resume");
        let note = std::fs::read_to_string(dir.join(STATE_NAME)).unwrap();
        assert_eq!(note.lines().count(), 2, "{note:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn restart_does_not_reduplicate_active() {
        let dir =
            std::env::temp_dir().join(format!("cla-consolidation-restart-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        write(
            &dir,
            "combatlog_2026-07-19_12-00-00.log",
            "26:07:19:12:00:00.0::c\n",
        );

        let mut consolidator = Consolidator::new(&dir);
        consolidator.tick(None);
        // Simulate a restart: a fresh Consolidator loads the persisted offset.
        let mut restarted = Consolidator::new(&dir);
        restarted.tick(None);

        let merged = std::fs::read_to_string(&restarted.target).unwrap();
        assert_eq!(
            merged.matches("::c").count(),
            1,
            "restart re-appended active"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
