//! What this device keeps of the chat's files. The window asks what is there
//! and never waits for the disk: whatever does is done on one thread beside
//! it, or by the worker that fetched or reads the file.

use super::{Arc, BTreeSet, LIGHT, Media};
use baylee_client_core::social::{
    disk::{
        files::{self, Shelf, Writer},
        names::{FileName, Namer},
    },
    media::{FileId, sealed_len},
};
use baylee_client_table::quality::MOBILE;
use bevy::app::{App, Startup};
use std::{
    path::{Path, PathBuf},
    sync::{
        OnceLock,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    },
    time::Duration,
};
use zeroize::Zeroizing;

/// The name of a file here.
pub(super) type Name = FileName;

/// Left free on the disk, whatever the limit allows: what a system needs to
/// go on working.
const FLOOR: u64 = if MOBILE { 500_000_000 } else { 2_000_000_000 };
/// How long a file waits that no message names. Its message may be in a copy
/// of the history that has not come yet, or be one that only a later version
/// reads.
const UNNAMED: Duration = Duration::from_hours(30 * 24);
/// How long a folder that somebody else has is left alone: first for as long
/// as the last work of an earlier session may take, then for another client.
const SOON: Duration = Duration::from_millis(200);
const PATIENCE: Duration = Duration::from_secs(2);

/// What the thread is asked to do.
enum Ask {
    Put(Name, Arc<Vec<u8>>),
    HoldTo(BTreeSet<FileId>, u64, Duration),
    KeepTo,
    Forget(Name),
    Empty,
    Burn,
}

/// The thread and what it has told.
struct Desk {
    asks: Sender<Ask>,
    namer: Namer,
    most: Arc<AtomicU64>,
    /// There once the folder is this client's.
    shelf: Arc<OnceLock<Arc<Shelf>>>,
    /// It is known whether there is one.
    tried: Arc<AtomicBool>,
}

/// An account's files on this device.
#[derive(Default)]
pub(super) struct Kept {
    desk: Option<Desk>,
    /// The chat keeps a history. Without one it keeps no files either.
    pub on: bool,
    /// What a harness scene shows instead.
    #[cfg(any(test, feature = "dev-control"))]
    pub staged: Option<u64>,
}

/// One file's place on the disk, whether it is there or not.
#[derive(Clone)]
pub(super) struct Spot {
    shelf: Arc<Shelf>,
    name: Name,
}

impl Spot {
    fn here(&self) -> bool {
        self.shelf.has(self.name)
    }

    /// Its sealed bytes and what they open to. What the message's key does
    /// not open is not the file, and is removed.
    pub fn open(&self, file: &Media) -> Option<(Vec<u8>, Zeroizing<Vec<u8>>)> {
        let len = sealed_len(file.description.what, file.len)?;
        let sealed = self.shelf.read(self.name, len)?;
        let plain = file.open(sealed.as_slice());
        if plain.is_none() {
            self.shelf.forget(self.name);
        }
        Some((sealed, plain?))
    }

    /// Takes in the file as it comes.
    pub fn write(&self, len: u32) -> Option<Writer> {
        self.shelf.write(self.name, len)
    }
}

/// An opened file's sealed bytes: in the memory, or those of a large one on
/// the disk alone.
#[derive(Clone)]
pub(super) enum Cipher {
    Here(Arc<Vec<u8>>),
    Kept(Spot),
}

impl Cipher {
    /// `spot` is where the disk has them too.
    pub fn of(sealed: Vec<u8>, spot: Option<&Spot>) -> Self {
        match spot {
            Some(spot) if large(sealed.len()) => Self::Kept(spot.clone()),
            _ => Self::Here(Arc::new(sealed)),
        }
    }

    /// What the file holds. This may wait for the disk.
    pub fn open(&self, file: &Media) -> Option<Zeroizing<Vec<u8>>> {
        match self {
            Self::Here(sealed) => file.open(sealed.as_slice()),
            Self::Kept(spot) => Some(spot.open(file)?.1),
        }
    }

    /// What it takes of the memory.
    pub fn cost(&self) -> usize {
        match self {
            Self::Here(sealed) => sealed.len(),
            Self::Kept(_) => 0,
        }
    }

    /// Whether it can still be opened.
    pub fn lasts(&self) -> bool {
        match self {
            Self::Here(_) => true,
            Self::Kept(spot) => spot.here(),
        }
    }

    /// A large one leaves the memory once the disk has it.
    pub fn lighten(&mut self, spot: impl FnOnce() -> Option<Spot>) {
        if let Self::Here(sealed) = self
            && large(sealed.len())
            && let Some(spot) = spot()
        {
            *self = Self::Kept(spot);
        }
    }
}

fn large(len: usize) -> bool {
    len > LIGHT as usize
}

impl Kept {
    /// Opens the folder in `account`, beside the window. The files take at
    /// most `most` bytes.
    pub fn open(&mut self, account: PathBuf, namer: Namer, most: u64) {
        let (asks, asked) = channel();
        let desk = Desk {
            asks,
            namer: namer.clone(),
            most: Arc::new(AtomicU64::new(most)),
            shelf: Arc::default(),
            tried: Arc::default(),
        };
        let (most, shelf, tried) = (desk.most.clone(), desk.shelf.clone(), desk.tried.clone());
        let started = std::thread::Builder::new()
            .name("chat files".into())
            .spawn(move || {
                if let Some(here) = opened(&account, &most, &tried, &asked) {
                    let _ = shelf.set(here.clone());
                    tried.store(true, Ordering::Release);
                    work(&here, &namer, &most, &asked);
                }
            });
        if started.is_err() {
            desk.tried.store(true, Ordering::Release);
        }
        self.desk = Some(desk);
    }

    pub const fn begun(&self) -> bool {
        self.desk.is_some()
    }

    /// The account is not this session's any more.
    pub fn close(&mut self) {
        self.desk = None;
    }

    /// Whether it is known what is here. Until then nothing is fetched that
    /// might be.
    pub fn settled(&self) -> bool {
        self.desk
            .as_ref()
            .is_none_or(|desk| desk.tried.load(Ordering::Acquire))
    }

    fn shelf(&self) -> Option<&Arc<Shelf>> {
        self.desk.as_ref()?.shelf.get()
    }

    /// What `file` is called here. Worked out once for each line.
    pub fn name(&self, file: &FileId) -> Option<Name> {
        Some(self.desk.as_ref()?.namer.name(file))
    }

    /// Where the whole file is.
    pub fn here(&self, name: Option<Name>) -> Option<Spot> {
        self.spot(name).filter(Spot::here)
    }

    /// Where a file that comes may be kept.
    pub fn place(&self, name: Option<Name>) -> Option<Spot> {
        self.spot(name).filter(|_| self.on)
    }

    fn spot(&self, name: Option<Name>) -> Option<Spot> {
        Some(Spot {
            shelf: self.shelf()?.clone(),
            name: name?,
        })
    }

    /// Hands `ask` to the thread, if there is a folder.
    fn ask(&self, ask: impl FnOnce(&Desk, &Shelf) -> Ask) -> bool {
        self.desk.as_ref().is_some_and(|desk| {
            let shelf = desk.shelf.get();
            shelf.is_some_and(|shelf| desk.asks.send(ask(desk, shelf)).is_ok())
        })
    }

    /// Keeps what was sent from here, as it went out.
    pub fn put(&self, file: &FileId, sealed: &Arc<Vec<u8>>) {
        if self.on {
            self.ask(|desk, _| Ask::Put(desk.namer.name(file), sealed.clone()));
        }
    }

    /// Sets the files aside that no message names, or lets go of them where
    /// there is no history any more ([`Shelf::hold_to`]). Says whether it
    /// could.
    pub fn hold_to(&self, named: impl FnOnce() -> BTreeSet<FileId>) -> bool {
        let patience = if self.on { UNNAMED } else { Duration::ZERO };
        self.ask(|_, shelf| {
            // Before the list: what comes after it must stay.
            let since = shelf.clock();
            Ask::HoldTo(named(), since, patience)
        })
    }

    /// Sets what the files may take up at most.
    pub fn keep_to(&self, most: u64) {
        if let Some(desk) = &self.desk
            && desk.most.swap(most, Ordering::Relaxed) != most
        {
            self.ask(|_, _| Ask::KeepTo);
        }
    }

    pub fn forget(&self, file: &FileId) {
        self.ask(|desk, _| Ask::Forget(desk.namer.name(file)));
    }

    pub fn empty(&self) {
        self.ask(|_, _| Ask::Empty);
    }

    /// The account leaves this device.
    pub fn burn(&self) {
        self.ask(|_, _| Ask::Burn);
    }

    /// What the files take up, where there are any to speak of.
    pub fn size(&self) -> Option<u64> {
        #[cfg(any(test, feature = "dev-control"))]
        if self.staged.is_some() {
            return self.staged;
        }
        Some(self.shelf()?.total())
    }

    /// Grows when a file came or went.
    pub fn changes(&self) -> u64 {
        self.shelf().map_or(0, |shelf| shelf.changes())
    }
}

/// Opens the folder, again and again while another client has it. `None` once
/// nobody waits for it any more.
fn opened(
    account: &Path,
    most: &AtomicU64,
    tried: &AtomicBool,
    asked: &Receiver<Ask>,
) -> Option<Arc<Shelf>> {
    let mut patience = SOON;
    loop {
        let most = most.load(Ordering::Relaxed);
        if let Ok(shelf) = Shelf::open(account, most, FLOOR, Box::new(free)) {
            return Some(Arc::new(shelf));
        }
        if patience > SOON {
            tried.store(true, Ordering::Release);
        }
        // Nothing is asked of a folder that is not open.
        if let Err(RecvTimeoutError::Disconnected) = asked.recv_timeout(patience) {
            return None;
        }
        patience = PATIENCE;
    }
}

/// Does what it is asked, in that order, until nobody asks any more.
fn work(shelf: &Arc<Shelf>, namer: &Namer, most: &AtomicU64, asked: &Receiver<Ask>) {
    // It may have changed while the folder was opened.
    shelf.keep_to(most.load(Ordering::Relaxed));
    for ask in asked {
        match ask {
            Ask::Put(name, sealed) => {
                let _ = shelf.put(name, &sealed);
            }
            Ask::HoldTo(named, since, patience) => {
                let names = named.iter().map(|file| namer.name(file)).collect();
                shelf.hold_to(&names, since, patience);
            }
            Ask::KeepTo => shelf.keep_to(most.load(Ordering::Relaxed)),
            Ask::Forget(name) => shelf.forget(name),
            Ask::Empty => shelf.empty(),
            Ask::Burn => shelf.burn(),
        }
    }
}

/// How much the disk under `dir` has left.
fn free(dir: &Path) -> Option<u64> {
    #[cfg(unix)]
    return files::free(dir);
    #[cfg(not(unix))]
    baylee_client_table::cachefill::worker::room(dir)
}

pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, clean);
}

/// Removes what accounts left that are not on this device any more, once for
/// each start and beside it.
fn clean() {
    if let Some(config) = crate::social::config_dir() {
        let _ = std::thread::Builder::new()
            .name("chat files".into())
            .spawn(move || files::clean(&config));
    }
}

#[cfg(test)]
pub(super) mod tests;
