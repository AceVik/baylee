//! The chosen file as the object that Media Foundation reads from.
//!
//! The process that reads it cannot open any file, so the system gets the one
//! that was handed over, and never a name.

// What the macro writes.
#![allow(clippy::inline_always, clippy::ref_as_ptr)]

use std::{
    ffi::c_void,
    fs::File,
    os::windows::fs::FileExt,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use windows::Win32::{
    Foundation::{E_NOTIMPL, S_FALSE, S_OK, STG_E_ACCESSDENIED, STG_E_INVALIDPOINTER},
    System::Com::{
        ISequentialStream_Impl, IStream, IStream_Impl, LOCKTYPE, STATFLAG, STATSTG, STGC,
        STGTY_STREAM, STREAM_SEEK, STREAM_SEEK_CUR, STREAM_SEEK_END, STREAM_SEEK_SET,
    },
};
use windows_core::{HRESULT, Ref, Result, implement};

#[implement(IStream)]
pub(super) struct Chosen {
    file: Arc<File>,
    len: u64,
    at: AtomicU64,
}

impl Chosen {
    /// Whoever holds one of these reads from a place of their own.
    pub(super) fn stream(file: &Arc<File>) -> std::io::Result<IStream> {
        let chosen = Self {
            file: file.clone(),
            len: file.metadata()?.len(),
            at: AtomicU64::new(0),
        };
        Ok(chosen.into())
    }
}

impl ISequentialStream_Impl for Chosen_Impl {
    fn Read(&self, to: *mut c_void, count: u32, told: *mut u32) -> HRESULT {
        if to.is_null() {
            return STG_E_INVALIDPOINTER;
        }
        let at = self.at.load(Ordering::Relaxed);
        // SAFETY: who calls gives room for so many bytes and does not touch it
        // until this returns. Any byte is one, also what lay there before.
        let room = unsafe { std::slice::from_raw_parts_mut(to.cast::<u8>(), count as usize) };
        let mut full = 0;
        while full < room.len() {
            match self.file.seek_read(&mut room[full..], at + full as u64) {
                Ok(0) => break,
                Ok(more) => full += more,
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                Err(error) => return windows_core::Error::from(error).code(),
            }
        }
        self.at.store(at + full as u64, Ordering::Relaxed);
        if !told.is_null() {
            // SAFETY: a place of the caller's for a number. No more than
            // `count` were read.
            unsafe { told.write(full as u32) };
        }
        if full < room.len() { S_FALSE } else { S_OK }
    }

    fn Write(&self, _: *const c_void, _: u32, _: *mut u32) -> HRESULT {
        STG_E_ACCESSDENIED
    }
}

impl IStream_Impl for Chosen_Impl {
    fn Seek(&self, by: i64, from: STREAM_SEEK, told: *mut u64) -> Result<()> {
        let from = match from {
            STREAM_SEEK_SET => 0,
            STREAM_SEEK_CUR => self.at.load(Ordering::Relaxed),
            STREAM_SEEK_END => self.len,
            _ => return Err(E_NOTIMPL.into()),
        };
        let at = from.checked_add_signed(by).ok_or(STG_E_INVALIDPOINTER)?;
        self.at.store(at, Ordering::Relaxed);
        if !told.is_null() {
            // SAFETY: a place of the caller's for a number.
            unsafe { told.write(at) };
        }
        Ok(())
    }

    fn Stat(&self, told: *mut STATSTG, _: &STATFLAG) -> Result<()> {
        if told.is_null() {
            return Err(STG_E_INVALIDPOINTER.into());
        }
        let about = STATSTG {
            r#type: STGTY_STREAM.0.cast_unsigned(),
            cbSize: self.len,
            ..STATSTG::default()
        };
        // SAFETY: a place of the caller's for one of these. It has no name.
        unsafe { told.write(about) };
        Ok(())
    }

    fn Clone(&self) -> Result<IStream> {
        let same = Chosen {
            file: self.file.clone(),
            len: self.len,
            at: AtomicU64::new(self.at.load(Ordering::Relaxed)),
        };
        Ok(same.into())
    }

    // Nobody who only reads needs any of these.

    fn SetSize(&self, _: u64) -> Result<()> {
        Err(STG_E_ACCESSDENIED.into())
    }

    fn CopyTo(&self, _: Ref<'_, IStream>, _: u64, _: *mut u64, _: *mut u64) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn Commit(&self, _: &STGC) -> Result<()> {
        Ok(())
    }

    fn Revert(&self) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn LockRegion(&self, _: u64, _: u64, _: &LOCKTYPE) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn UnlockRegion(&self, _: u64, _: u64, _: u32) -> Result<()> {
        Err(E_NOTIMPL.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_reads_where_it_likes() {
        let path = std::env::temp_dir().join(format!("baylee-stream-{}", std::process::id()));
        std::fs::write(&path, [1, 2, 3, 4, 5]).unwrap();
        let file = Arc::new(File::open(&path).unwrap());
        let (stream, other) = (
            Chosen::stream(&file).unwrap(),
            Chosen::stream(&file).unwrap(),
        );
        let (mut room, mut told, mut at) = ([0u8; 4], 0, 0);
        // SAFETY: places of ours, as long as the calls are told.
        unsafe {
            let mut read = |stream: &IStream, count| {
                let code = stream.Read(room.as_mut_ptr().cast(), count, Some(&raw mut told));
                (code, room[..told as usize].to_vec())
            };
            assert_eq!(read(&stream, 2), (S_OK, vec![1, 2]));
            assert_eq!(read(&stream, 4), (S_FALSE, vec![3, 4, 5]));
            assert_eq!(read(&stream, 4), (S_FALSE, vec![]));
            assert_eq!(read(&other, 1), (S_OK, vec![1]));
            stream.Seek(-2, STREAM_SEEK_END, Some(&raw mut at)).unwrap();
            assert_eq!(at, 3);
            assert!(stream.Seek(-9, STREAM_SEEK_CUR, None).is_err());
            assert_eq!(read(&stream.Clone().unwrap(), 4), (S_FALSE, vec![4, 5]));
            let mut about = STATSTG::default();
            stream.Stat(&raw mut about, STATFLAG(0)).unwrap();
            assert_eq!(about.cbSize, 5);
            assert!(stream.Write([0u8].as_ptr().cast(), 1, None).is_err());
        }
        drop((file, stream, other));
        std::fs::remove_file(path).unwrap();
    }
}
