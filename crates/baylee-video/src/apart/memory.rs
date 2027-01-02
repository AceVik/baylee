//! Memory both sides see, for pictures on their way.
//!
//! A picture of 3840×2160 has twelve million bytes. A pipe takes them in
//! small pieces, each with a change from one process to the other, and that
//! took longer than decoding them. So the client sets aside some places that
//! the other side writes pictures into, and only says through the pipe where
//! the next one lies. Each place belongs to one side at a time: the other one
//! until it has said so, then the client until it has said so too.
//!
//! The other side gets it as its standard error, which nobody reads anyway: it
//! is the one way to hand something over that needs no more than the standard
//! library. Where there is none, pictures come through the pipe.
//!
//! Whoever the other side became, it can only change what is a picture there.
//! It cannot make the memory smaller, and the client checks each place and
//! size and never takes what lies there for anything but numbers.
#![allow(unsafe_code)]

use std::{
    ffi::c_int,
    io,
    mem::size_of,
    os::fd::{AsRawFd, BorrowedFd, FromRawFd, OwnedFd},
    ptr::{NonNull, null_mut},
    sync::atomic::{AtomicU64, Ordering},
};

use crate::{file::MOST_SIDE, view};

/// One is written, one is read and one waits.
const PLACES: usize = 3;
/// What the largest picture needs, and a whole number of pages everywhere.
const PLACE: usize = view::bytes((MOST_SIDE, MOST_SIDE)).next_multiple_of(64 << 10);
const ALL: usize = PLACES * PLACE;
const WORD: usize = size_of::<AtomicU64>();

pub(super) struct Memory(NonNull<AtomicU64>);

// SAFETY: it belongs to no thread. Whoever has the value reads there with
// atomic loads, or writes to what it has to itself.
unsafe impl Send for Memory {}

impl Drop for Memory {
    fn drop(&mut self) {
        // SAFETY: mapped with this length, and nothing borrowed from it is
        // left.
        unsafe { libc::munmap(self.0.as_ptr().cast(), ALL) };
    }
}

impl Memory {
    /// Sets it aside. The other side gets what comes with it.
    pub(super) fn new() -> Option<(Self, OwnedFd)> {
        let file = file().ok()?;
        Some((Self::map(&file)?, file))
    }

    fn given() -> Option<Self> {
        // SAFETY: nobody here closes it.
        let file = unsafe { BorrowedFd::borrow_raw(libc::STDERR_FILENO) };
        // SAFETY: numbers of which any is a value, filled by the call.
        let about = unsafe {
            let mut about: libc::stat = std::mem::zeroed();
            (libc::fstat(file.as_raw_fd(), &raw mut about) == 0).then_some(about)?
        };
        if usize::try_from(about.st_size).ok()? != ALL {
            return None;
        }
        let memory = Self::map(&file)?;
        // What somebody writes as an error must not land in a picture.
        let nowhere = std::fs::File::options().write(true).open("/dev/null");
        // SAFETY: two open files. The first one stays where it is.
        let put = unsafe { libc::dup2(nowhere.ok()?.as_raw_fd(), libc::STDERR_FILENO) };
        (put == libc::STDERR_FILENO).then_some(memory)
    }

    fn map(file: &impl AsRawFd) -> Option<Self> {
        // SAFETY: a new mapping wherever there is room.
        let base = unsafe {
            libc::mmap(
                null_mut(),
                ALL,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED,
                file.as_raw_fd(),
                0,
            )
        };
        if base == libc::MAP_FAILED {
            return None;
        }
        NonNull::new(base.cast()).map(Self)
    }

    /// Copies `len` bytes from a place, or says that there are not so many.
    pub(super) fn read(&self, place: usize, len: usize, out: &mut Vec<u8>) -> Option<()> {
        if place >= PLACES || len > PLACE {
            return None;
        }
        out.resize(len, 0);
        // SAFETY: inside the mapping, and aligned as its pages are. Whatever
        // the other side does there meanwhile, atomic loads see some number.
        let words = unsafe {
            std::slice::from_raw_parts(
                self.0.as_ptr().add(place * (PLACE / WORD)),
                len.div_ceil(WORD),
            )
        };
        let (whole, rest) = out.as_chunks_mut::<WORD>();
        for (out, word) in whole.iter_mut().zip(words) {
            *out = word.load(Ordering::Relaxed).to_ne_bytes();
        }
        if let Some(last) = words.last() {
            let count = rest.len();
            rest.copy_from_slice(&last.load(Ordering::Relaxed).to_ne_bytes()[..count]);
        }
        Some(())
    }
}

/// The places as the side sees them that writes the pictures.
pub(super) struct Places {
    memory: Memory,
    /// Those the client has done with, or never heard of.
    free: Vec<usize>,
}

impl Places {
    /// What this process was given, if it was. Called while it has one thread.
    pub(super) fn given() -> Option<Self> {
        Memory::given().map(Self::new)
    }

    fn new(memory: Memory) -> Self {
        let free = (0..PLACES).collect();
        Self { memory, free }
    }

    /// Whether the client has every one.
    pub(super) fn full(&self) -> bool {
        self.free.is_empty()
    }

    /// The client has read what lay there.
    pub(super) fn free(&mut self, place: u32) {
        let place = place as usize;
        if place < PLACES && !self.free.contains(&place) {
            self.free.push(place);
        }
    }

    /// Where the next picture goes, of `len` bytes.
    pub(super) fn room(&mut self, len: usize) -> Option<&mut [u8]> {
        let place = *self.free.last()?;
        if len > PLACE {
            return None;
        }
        // SAFETY: inside the mapping. Only this process writes there, only
        // here, and the client does not read: it hears of this place from
        // `give`, when this is no longer borrowed.
        Some(unsafe {
            let base = self.memory.0.as_ptr().cast::<u8>();
            std::slice::from_raw_parts_mut(base.add(place * PLACE), len)
        })
    }

    /// That place, which the client gets now.
    pub(super) fn give(&mut self) -> Option<u32> {
        self.free.pop().map(|place| place as u32)
    }
}

fn done(code: c_int) -> io::Result<c_int> {
    if code < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(code)
}

/// A file without a name that lies in memory, as long as it will ever be.
#[cfg(target_os = "linux")]
fn file() -> io::Result<OwnedFd> {
    let flags = libc::MFD_CLOEXEC | libc::MFD_ALLOW_SEALING;
    // SAFETY: a name that ends with a zero. The new file is ours.
    let file =
        unsafe { OwnedFd::from_raw_fd(done(libc::memfd_create(c"baylee-video".as_ptr(), flags))?) };
    // SAFETY: an open file. Once it cannot get shorter, reading it never
    // fails.
    unsafe {
        done(libc::ftruncate(file.as_raw_fd(), ALL as libc::off_t))?;
        let seals = libc::F_SEAL_SHRINK | libc::F_SEAL_GROW | libc::F_SEAL_SEAL;
        done(libc::fcntl(file.as_raw_fd(), libc::F_ADD_SEALS, seals))?;
    }
    Ok(file)
}

/// The same there. Its length can be set once.
#[cfg(target_os = "macos")]
fn file() -> io::Result<OwnedFd> {
    use std::sync::atomic::AtomicU32;
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let next = NEXT.fetch_add(1, Ordering::Relaxed);
    let name = std::ffi::CString::new(format!("/baylee.{}.{next}", std::process::id()))?;
    let (flags, mode) = (libc::O_CREAT | libc::O_EXCL | libc::O_RDWR, 0o600 as c_int);
    // SAFETY: a name that ends with a zero. The new file is ours, and nobody
    // finds it any more after the second call.
    unsafe {
        let file = OwnedFd::from_raw_fd(done(libc::shm_open(name.as_ptr(), flags, mode))?);
        done(libc::shm_unlink(name.as_ptr()))?;
        done(libc::ftruncate(file.as_raw_fd(), ALL as libc::off_t))?;
        Ok(file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_one_side_writes_the_other_one_reads() {
        let (one, file) = Memory::new().unwrap();
        let mut other = Places::new(Memory::map(&file).unwrap());
        let bytes: Vec<u8> = (0..100_003u32).map(|at| (at * 7 % 251) as u8).collect();
        let mut out = vec![9; 200_000];
        for round in 0..3 {
            let mut given = Vec::new();
            while !other.full() {
                let to = other.room(bytes.len()).unwrap();
                to.copy_from_slice(&bytes);
                to[0] = given.len() as u8 + round;
                given.push(other.give().unwrap());
            }
            assert_eq!(given.len(), PLACES);
            assert!(other.room(1).is_none() && other.give().is_none());
            for (at, place) in given.iter().enumerate() {
                // Memory that had something longer before, or shorter.
                out.resize(5 + at * 200_000, 9);
                one.read(*place as usize, bytes.len(), &mut out).unwrap();
                assert_eq!(out.len(), bytes.len());
                assert!(out[0] == at as u8 + round && out[1..] == bytes[1..]);
                // Said twice it is still one.
                other.free(*place);
                other.free(*place);
            }
            other.free(PLACES as u32);
            assert_eq!(other.free.len(), PLACES);
        }
    }

    #[test]
    fn nothing_lies_beside_it_and_it_keeps_its_length() {
        let (memory, file) = Memory::new().unwrap();
        let mut out = Vec::new();
        assert!(memory.read(PLACES - 1, PLACE, &mut out).is_some());
        assert!(out.iter().all(|byte| *byte == 0));
        assert!(memory.read(PLACES, 1, &mut out).is_none());
        assert!(memory.read(0, PLACE + 1, &mut out).is_none());
        for len in [0, ALL / 2, 2 * ALL] {
            // SAFETY: an open file.
            assert!(unsafe { libc::ftruncate(file.as_raw_fd(), len as libc::off_t) } < 0);
        }
        memory.read(PLACES - 1, PLACE, &mut out).unwrap();
        let mut places = Places::new(memory);
        assert_eq!(places.room(PLACE).unwrap().len(), PLACE);
        assert!(places.room(PLACE + 1).is_none());
    }
}
