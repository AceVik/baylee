//! The chat files a device keeps: pictures, recordings and videos exactly as
//! Baylee Central has them, sealed. What opens one is in its message, in the
//! sealed history, and never beside it.
//!
//! | In the account's folder | What it is |
//! | --- | --- |
//! | `files-1/<16 hex>` | a whole file |
//! | `files-1/<16 hex>.part` | its beginning, as far as it came |
//! | `files-1/<16 hex>.left` | a whole file no message names just now |
//! | `files-1.lock` | held by the one client that uses the folder |
//! | `files-1.<uuid>.gone` | a folder on its way out |
//!
//! The number is the layout's: another layout has a folder of its own, and no
//! client touches one it does not know. A name comes from the account's vault
//! key ([`super::names`]), so it says nothing of who, what or when.
//!
//! There is no list beside the files. The folder is the list, and a file's
//! modification time says when it was last looked at, so a crash leaves
//! nothing that could disagree. What a name holds is believed only once the
//! message's key has opened it ([`Media::open`]): a changed, cut or exchanged
//! file is no file.
//!
//! A file goes at once when its message is removed ([`Shelf::forget`]). One
//! that is only not named is another matter ([`Shelf::hold_to`]): a damaged
//! history, a later version's message or another device's archive that has not
//! come yet look the same, and Baylee Central may have the file no more.
//!
//! Every function here may wait for the disk, except those that only ask
//! ([`Shelf::has`], [`Shelf::total`], [`Shelf::changes`], [`Shelf::clock`]).

use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::{self, Read as _, Seek as _, SeekFrom, Write as _},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, SystemTime},
};

use super::{DAMAGED, DirDisk, names::FileName};
use crate::social::{
    media::api,
    vault::password::{ACCOUNTS, RETIRED},
};

/// The folder in the account's own, with the layout's number.
const FOLDER: &str = "files-1";
/// What the beginning of a file ends in.
const PART: &str = ".part";
/// What a whole file ends in that no message names.
const LEFT: &str = ".left";
/// What a folder on its way out ends in.
const GONE: &str = ".gone";
/// More files than this are never looked at. At the smallest size they take
/// 17 GB, which is more than the largest limit.
const MOST_FILES: usize = 1 << 18;

/// How much the disk under a folder has left, where the system says.
pub type Room = Box<dyn Fn(&Path) -> Option<u64> + Send + Sync>;

/// How much the disk under `dir` has left for this user.
#[cfg(unix)]
#[must_use]
pub fn free(dir: &Path) -> Option<u64> {
    let fs = rustix::fs::statvfs(dir).ok()?;
    Some(fs.f_bavail.saturating_mul(fs.f_frsize))
}

/// Under which name a file lies there.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum State {
    Whole,
    /// Whole, and named by no message since then.
    Left(SystemTime),
    Part,
}

impl State {
    const fn end(self) -> &'static str {
        match self {
            Self::Whole => "",
            Self::Left(_) => LEFT,
            Self::Part => PART,
        }
    }

    const fn whole(self) -> bool {
        !matches!(self, Self::Part)
    }
}

struct Entry {
    /// What it takes, or will once it is here.
    bytes: u64,
    state: State,
    /// The later somebody looked at it, the higher.
    seen: u64,
    /// When it came, by [`Book::clock`].
    came: u64,
}

/// What lies in the folder.
#[derive(Default)]
struct Book {
    files: BTreeMap<FileName, Entry>,
    /// Being written or removed.
    busy: BTreeSet<FileName>,
    /// Those of them that were written when somebody removed them.
    lost: BTreeSet<FileName>,
    total: u64,
    clock: u64,
    changes: u64,
    /// The account leaves this device: nothing is written any more.
    closed: bool,
}

impl Book {
    fn tick(&mut self) -> u64 {
        self.clock += 1;
        self.clock
    }

    fn put(&mut self, name: FileName, entry: Entry) {
        self.total += entry.bytes;
        if let Some(old) = self.files.insert(name, entry) {
            self.total -= old.bytes;
        }
        self.changes += 1;
    }

    fn take(&mut self, name: FileName) {
        if let Some(old) = self.files.remove(&name) {
            self.total -= old.bytes;
            self.changes += 1;
        }
    }

    /// Takes the files off the list for which `go` says so. Until
    /// [`Shelf::clear`] has removed them they are busy. One that is being
    /// written goes when its [`Writer`] is done.
    fn strike(&mut self, go: impl Fn(FileName, &Entry) -> bool) -> Vec<FileName> {
        let (lost, names): (Vec<_>, Vec<_>) = self
            .files
            .iter()
            .filter(|(name, entry)| go(**name, entry))
            .map(|(name, _)| *name)
            .partition(|name| self.busy.contains(name));
        self.lost.extend(lost);
        for name in &names {
            self.take(*name);
            self.busy.insert(*name);
        }
        names
    }

    /// The files nobody looked at for longest, `bytes` of them together, but
    /// not `but`. Those that no message names come first. `None` if all of
    /// them are not enough, and then none goes.
    fn oldest(&mut self, bytes: u64, but: Option<FileName>) -> Option<Vec<FileName>> {
        let mut all: Vec<_> = self
            .files
            .iter()
            .filter(|(name, _)| !self.busy.contains(name) && Some(**name) != but)
            .map(|(name, entry)| {
                let named = !matches!(entry.state, State::Left(_));
                ((named, entry.seen), *name, entry.bytes)
            })
            .collect();
        all.sort_unstable();
        let mut freed = 0;
        let mut go = BTreeSet::new();
        for (_, name, size) in all {
            if freed >= bytes {
                break;
            }
            freed += size;
            go.insert(name);
        }
        (freed >= bytes).then(|| self.strike(|name, _| go.contains(&name)))
    }
}

/// An account's folder, in use by this client alone.
pub struct Shelf {
    dir: PathBuf,
    /// Left free on the disk, whatever the limit allows.
    floor: u64,
    most: AtomicU64,
    room: Room,
    book: Mutex<Book>,
    _lock: File,
}

impl std::fmt::Debug for Shelf {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Shelf(..)")
    }
}

impl Shelf {
    /// Opens the folder in `account`, the account's own on this device, and
    /// clears away what a crash left. The files take at most `most` bytes and
    /// leave `floor` bytes of the disk free, of which `room` says how much
    /// there is.
    ///
    /// # Errors
    ///
    /// [`io::ErrorKind::WouldBlock`] while another client has it, or anything
    /// the file system says.
    pub fn open(account: &Path, most: u64, floor: u64, room: Room) -> io::Result<Self> {
        let lock = options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(account.join(format!("{FOLDER}.lock")))?;
        lock.try_lock()?;
        sweep_gone(account);
        let dir = account.join(FOLDER);
        DirDisk::make_dir(&dir).map_err(io::Error::other)?;
        // A link would lead to files that are not the chat's.
        if !fs::symlink_metadata(&dir)?.is_dir() {
            return Err(io::ErrorKind::NotADirectory.into());
        }
        let shelf = Self {
            book: Mutex::new(look_through(&dir)?),
            dir,
            floor,
            most: AtomicU64::new(most),
            room,
            _lock: lock,
        };
        shelf.keep_to(most);
        Ok(shelf)
    }

    fn book(&self) -> MutexGuard<'_, Book> {
        self.book.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn path(&self, name: FileName, state: State) -> PathBuf {
        self.dir.join(format!("{name}{}", state.end()))
    }

    fn state(&self, name: FileName) -> Option<State> {
        Some(self.book().files.get(&name)?.state)
    }

    /// Whether the whole file is here.
    #[must_use]
    pub fn has(&self, name: FileName) -> bool {
        self.state(name).is_some_and(State::whole)
    }

    /// What the files take up.
    #[must_use]
    pub fn total(&self) -> u64 {
        self.book().total
    }

    /// Grows when a file came or went.
    #[must_use]
    pub fn changes(&self) -> u64 {
        self.book().changes
    }

    /// The moment a list for [`Self::hold_to`] is begun.
    #[must_use]
    pub fn clock(&self) -> u64 {
        self.book().clock
    }

    /// The sealed bytes of a file whose message says it takes `len`. What is
    /// not as long is removed.
    #[must_use]
    pub fn read(&self, name: FileName, len: u32) -> Option<Vec<u8>> {
        let state = self.state(name).filter(|state| state.whole())?;
        let mut read = read_whole(&self.path(name, state), len);
        if read
            .as_ref()
            .is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
        {
            // It got its other name between the two lines above.
            let other = match state {
                State::Whole => State::Left(SystemTime::UNIX_EPOCH),
                _ => State::Whole,
            };
            read = read_whole(&self.path(name, other), len);
        }
        let bytes = match read {
            Ok(Some(bytes)) => bytes,
            Ok(None) => {
                self.forget(name);
                return None;
            }
            Err(_) => {
                // It may be there and only out of reach now. This session
                // does without it, and the next one looks again.
                self.book().take(name);
                return None;
            }
        };
        self.looked(name);
        Some(bytes)
    }

    /// Somebody looked at it just now. Of one that no message names, the time
    /// says since when that is.
    fn looked(&self, name: FileName) {
        {
            let mut book = self.book();
            let now = book.tick();
            if let Some(file) = book.files.get_mut(&name) {
                file.seen = now;
            }
        }
        let _ = options()
            .write(true)
            .open(self.path(name, State::Whole))
            .and_then(|file| file.set_modified(SystemTime::now()));
    }

    /// Starts to take in a file of `len` bytes, which come from its beginning.
    /// What of it is here already is compared and not written again. `None`
    /// when it is here, when it is on its way, and when there is no room.
    #[must_use]
    pub fn write(self: &Arc<Self>, name: FileName, len: u32) -> Option<Writer> {
        if !(api::MIN_FILE..=api::MAX_FILE).contains(&len) {
            return None;
        }
        let len = u64::from(len);
        let spare = (self.room)(&self.dir).map_or(u64::MAX, |free| free.saturating_sub(self.floor));
        let go = {
            let mut book = self.book();
            let here = book.files.get(&name);
            if book.closed
                || book.busy.contains(&name)
                || here.is_some_and(|file| file.state.whole())
            {
                return None;
            }
            let need = len.saturating_sub(here.map_or(0, |file| file.bytes));
            let most = self.most.load(Ordering::Relaxed);
            // On a disk that is nearly full a file takes the place of older
            // ones, so the disk gets no fuller by it.
            let over = (book.total + need)
                .saturating_sub(most)
                .max(need.saturating_sub(spare));
            let go = book.oldest(over, Some(name))?;
            let now = book.tick();
            book.put(
                name,
                Entry {
                    bytes: len,
                    state: State::Part,
                    seen: now,
                    came: now,
                },
            );
            book.busy.insert(name);
            go
        };
        self.clear(&go);
        let mut writer = Writer {
            shelf: self.clone(),
            name,
            len,
            file: None,
            at: 0,
            lies: 0,
            whole: false,
        };
        let file = options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.path(name, State::Part));
        if let Ok(file) = file
            && let Ok(about) = file.metadata()
            && about.is_file()
        {
            writer.lies = about.len().min(len);
            writer.file = Some(file);
            Some(writer)
        } else {
            None
        }
    }

    /// Takes in a whole file that is there already.
    #[must_use]
    pub fn put(self: &Arc<Self>, name: FileName, bytes: &[u8]) -> bool {
        u32::try_from(bytes.len())
            .ok()
            .and_then(|len| self.write(name, len))
            .is_some_and(|mut writer| {
                writer.take(bytes);
                writer.finish()
            })
    }

    /// Removes one file, whole or begun.
    pub fn forget(&self, name: FileName) {
        let go = self.book().strike(|file, _| file == name);
        self.clear(&go);
    }

    /// Holds the folder against `names`, all files that a message names, as
    /// far as the history could be read. Another whole file is set aside, can
    /// still be read, and is back under its own name once `names` has it
    /// again. It goes when it was not for `patience`, but never while a
    /// damaged history lies beside the folder, which may name it. With no
    /// patience at all it goes at once. A file that came after `since`
    /// ([`Self::clock`]) stays as it is: a list begun then knows nothing of it.
    pub fn hold_to(&self, names: &BTreeSet<FileName>, since: u64, patience: Duration) {
        let now = SystemTime::now();
        let damaged = self.dir.parent().is_some_and(has_damaged_history);
        let over = |state| match state {
            // The rest of it may be had as long as the beginning.
            State::Part => true,
            _ if patience.is_zero() => true,
            State::Whole => false,
            State::Left(at) => {
                !damaged
                    && now
                        .duration_since(at)
                        .is_ok_and(|waited| waited >= patience)
            }
        };
        let (go, turn) = {
            let mut book = self.book();
            let unnamed =
                |name: FileName, file: &Entry| file.came <= since && !names.contains(&name);
            let go = book.strike(|name, file| unnamed(name, file) && over(file.state));
            let turn = book.files.iter().filter_map(|(name, file)| {
                let to = match file.state {
                    State::Whole if unnamed(*name, file) => State::Left(now),
                    // By a clock that was ahead it would wait for ever.
                    State::Left(at) if unnamed(*name, file) && at > now => State::Left(now),
                    State::Left(_) if names.contains(name) => State::Whole,
                    _ => return None,
                };
                Some((*name, to))
            });
            (go, turn.collect::<Vec<_>>())
        };
        self.clear(&go);
        for (name, to) in turn {
            self.rename(name, to);
        }
    }

    /// Gives a whole file the name of another state.
    fn rename(&self, name: FileName, to: State) {
        let from = {
            let mut book = self.book();
            let Some(from) = book.files.get(&name).map(|file| file.state) else {
                return;
            };
            if book.closed || !book.busy.insert(name) {
                return;
            }
            from
        };
        let path = self.path(name, from);
        // First the time: a crash in between makes it wait longer, not less.
        let stamped = options()
            .write(true)
            .open(&path)
            .and_then(|file| file.set_modified(SystemTime::now()));
        let done = stamped.and_then(|()| fs::rename(path, self.path(name, to)));
        let gone = {
            let mut book = self.book();
            if done.is_ok()
                && let Some(file) = book.files.get_mut(&name)
            {
                file.state = to;
            }
            // Somebody removed it meanwhile.
            let gone = book.closed || book.lost.remove(&name);
            if gone {
                book.take(name);
            } else {
                book.busy.remove(&name);
            }
            gone
        };
        if gone {
            self.clear(&[name]);
        }
    }

    /// Sets the limit, and lets go of the files nobody looked at for longest
    /// until the others keep to it.
    pub fn keep_to(&self, most: u64) {
        self.most.store(most, Ordering::Relaxed);
        let go = {
            let mut book = self.book();
            let over = book.total.saturating_sub(most);
            book.oldest(over, None)
        };
        self.clear(&go.unwrap_or_default());
    }

    /// Removes all files.
    pub fn empty(&self) {
        let go = self.book().strike(|_, _| true);
        self.clear(&go);
    }

    /// The account leaves this device: the folder goes, and nothing comes
    /// into it again. Renamed first, so that what a crash leaves of it is
    /// found and removed at the next start.
    pub fn burn(&self) {
        {
            let mut book = self.book();
            book.closed = true;
            book.files.clear();
            book.total = 0;
            book.changes += 1;
        }
        burn(&self.dir);
    }

    /// Removes the files [`Book::strike`] took off the list.
    fn clear(&self, names: &[FileName]) {
        for name in names {
            self.remove(*name);
            self.book().busy.remove(name);
        }
    }

    fn remove(&self, name: FileName) {
        for end in ["", LEFT, PART] {
            let _ = fs::remove_file(self.dir.join(format!("{name}{end}")));
        }
    }
}

/// A file on its way in. Dropped before its end, it leaves what came.
pub struct Writer {
    shelf: Arc<Shelf>,
    name: FileName,
    len: u64,
    /// `None` after the disk failed.
    file: Option<File>,
    /// Where the stream is.
    at: u64,
    /// How much of the file lies on the disk.
    lies: u64,
    whole: bool,
}

impl Writer {
    /// The next bytes of the stream. A disk that fails ends the keeping and
    /// nothing else.
    pub fn take(&mut self, bytes: &[u8]) {
        if self.add(bytes).is_err() {
            self.file = None;
        }
    }

    fn add(&mut self, bytes: &[u8]) -> io::Result<()> {
        let Some(file) = &mut self.file else {
            return Ok(());
        };
        let end = self.at + bytes.len() as u64;
        if end > self.len {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let mut new = bytes;
        if self.at < self.lies {
            let here = usize::try_from(self.lies - self.at).unwrap_or(usize::MAX);
            let (old, rest) = bytes.split_at(here.min(bytes.len()));
            let mut found = vec![0; old.len()];
            file.seek(SeekFrom::Start(self.at))?;
            if file.read_exact(&mut found).is_ok() && found == old {
                new = rest;
            } else {
                // A crash, or somebody else's hand. From here on it is new.
                self.lies = self.at;
            }
        }
        if !new.is_empty() {
            let from = end - new.len() as u64;
            file.set_len(from)?;
            file.seek(SeekFrom::Start(from))?;
            file.write_all(new)?;
            self.lies = end;
        }
        self.at = end;
        Ok(())
    }

    /// All of it came, and its message's key has opened it. Says whether it
    /// is kept.
    #[must_use]
    pub fn finish(mut self) -> bool {
        let Some(file) = self.file.take().filter(|_| self.at == self.len) else {
            return false;
        };
        let synced = file.set_len(self.len).and_then(|()| file.sync_all());
        // Windows renames no file that is open.
        drop(file);
        let part = self.shelf.path(self.name, State::Part);
        let whole = self.shelf.path(self.name, State::Whole);
        self.whole = synced.and_then(|()| fs::rename(part, whole)).is_ok();
        // Dropped here, it is entered in the list.
        let (shelf, name) = (self.shelf.clone(), self.name);
        drop(self);
        shelf.has(name)
    }

    /// What came is not what its message says.
    pub fn discard(mut self) {
        self.lies = 0;
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        self.file = None;
        let name = self.name;
        let gone = {
            let mut book = self.shelf.book();
            // Somebody removed it meanwhile, or the account.
            let gone = book.closed || book.lost.contains(&name) || self.lies == 0;
            if gone {
                book.take(name);
            } else if let Some(file) = book.files.get_mut(&name) {
                let missing = file.bytes.saturating_sub(self.lies);
                file.bytes -= missing;
                if self.whole {
                    file.state = State::Whole;
                }
                book.total -= missing;
                book.changes += 1;
            }
            gone
        };
        if gone {
            self.shelf.remove(name);
        }
        let mut book = self.shelf.book();
        book.busy.remove(&name);
        book.lost.remove(&name);
    }
}

/// Options for a file of the player's alone, which is never a link.
fn options() -> OpenOptions {
    #[cfg(unix)]
    let mut options = OpenOptions::new();
    #[cfg(not(unix))]
    let options = OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    options
}

/// A file of exactly `len` bytes, and `None` for any other.
fn read_whole(path: &Path, len: u32) -> io::Result<Option<Vec<u8>>> {
    // Asked before it is opened, since a pipe would wait for its writer.
    match fs::symlink_metadata(path) {
        Ok(about) if about.is_file() && about.len() == u64::from(len) => {}
        Ok(_) => return Ok(None),
        Err(e) => return Err(e),
    }
    let mut bytes = vec![0; len as usize];
    let mut file = options().read(true).open(path)?;
    match file.read_exact(&mut bytes) {
        Ok(()) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => Ok(None),
        Err(e) => Err(e),
    }
}

/// Lists the files in `dir`, and removes what no client would read.
fn look_through(dir: &Path) -> io::Result<Book> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir)?.take(MOST_FILES) {
        let entry = entry?;
        let name = entry.file_name();
        let Some(text) = name.to_str() else { continue };
        let (stem, end) = text.split_at(text.find('.').unwrap_or(text.len()));
        // What is not a chat file's name was put there by somebody else.
        let Some(name) = FileName::parse(stem).filter(|_| ["", LEFT, PART].contains(&end)) else {
            continue;
        };
        let Ok(about) = entry.metadata() else {
            continue;
        };
        let fits = (1..=u64::from(api::MAX_FILE)).contains(&about.len());
        if !about.is_file() || !fits {
            let _ = fs::remove_file(entry.path());
            continue;
        }
        let looked = about.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        let state = match end {
            "" => State::Whole,
            LEFT => State::Left(looked),
            _ => State::Part,
        };
        found.push((looked, state, name, about.len()));
    }
    found.sort_unstable();
    let mut book = Book::default();
    for (_, state, name, bytes) in found {
        let seen = book.tick();
        if let Some(other) = book.files.get(&name) {
            // Under two names: the one that is less is left over.
            let less = other.state.max(state);
            let _ = fs::remove_file(dir.join(format!("{name}{}", less.end())));
            if less == state {
                continue;
            }
        }
        let came = 0;
        let entry = Entry {
            bytes,
            state,
            seen,
            came,
        };
        book.put(name, entry);
    }
    Ok(book)
}

/// Whether `account` has a history beside its own that could not be read. It
/// was set aside and another device's copy took its place.
fn has_damaged_history(account: &Path) -> bool {
    let mut lies = fs::read_dir(account).into_iter().flatten().flatten();
    lies.any(|entry| {
        let name = entry.file_name();
        name.to_str().is_some_and(|name| name.contains(DAMAGED))
    })
}

/// Takes a folder of files off the disk.
fn burn(dir: &Path) {
    let gone = dir.with_file_name(format!("{FOLDER}.{}{GONE}", uuid::Uuid::now_v7()));
    let dir = if fs::rename(dir, &gone).is_ok() {
        &gone
    } else {
        // Windows keeps a folder's name while a file in it is open.
        dir
    };
    let _ = fs::remove_dir_all(dir);
}

/// Removes the folders in `account` that were on their way out.
fn sweep_gone(account: &Path) {
    for entry in fs::read_dir(account).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let leaves = name.to_str().is_some_and(|name| {
            name.starts_with(FOLDER) && name.ends_with(GONE) && name.len() > FOLDER.len()
        });
        if leaves && entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

/// Removes the files of the accounts that were taken off this device, whose
/// folders are in the client's folder `config`, and those that were on their
/// way out. Nobody else would find them: such an account is not opened here
/// again.
pub fn clean(config: &Path) {
    for account in fs::read_dir(config.join(ACCOUNTS))
        .into_iter()
        .flatten()
        .flatten()
    {
        if !account.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let account = account.path();
        sweep_gone(&account);
        let files = account.join(FOLDER);
        let there = fs::symlink_metadata(&files).is_ok_and(|about| about.is_dir());
        if there && account.join(RETIRED).exists() {
            burn(&files);
        }
    }
}

#[cfg(test)]
mod tests;
