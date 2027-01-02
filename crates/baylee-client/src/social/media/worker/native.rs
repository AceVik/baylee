pub(in crate::social::media) mod apart;
mod reel;
mod source;
#[cfg(test)]
mod tests;
pub(in crate::social::media) mod video;

pub use apart::helper_if_asked;
pub(in crate::social::media) use reel::{Reel, whole};

use super::super::{
    Media, RgbaImage, Sealed,
    film::film_image,
    impression,
    pictures::{Cut, small},
    sized,
};
use super::{
    Arc, Cipher, Done, Failure, Handle, Ordering, Result, Spot, State, Work, api, filepick,
};
use crate::filepick::clipboard;
use apart::Order;
use baylee_account::chat_media::{Control as _, Fault, Link};
use baylee_client_core::social::{
    disk::files::Writer,
    media::{Description, most, sealed_len},
};
use std::sync::atomic::AtomicUsize;
use video::PLACE;

// A cancelled job keeps its place until the worker has actually returned.
static ACTIVE: AtomicUsize = AtomicUsize::new(0);
/// Reading from the disk has places of its own: it waits for no transfer.
static LOOKING: AtomicUsize = AtomicUsize::new(0);
struct Permit(&'static AtomicUsize);

impl super::Flight {
    pub(in crate::social::media) fn start(handle: &Handle, work: Work) -> Option<Self> {
        let permit = Permit::take(&ACTIVE)?;
        let state = Arc::<State>::default();
        let (send, receive) = std::sync::mpsc::sync_channel(1);
        let stop = state.clone();
        let owner = handle.clone();
        handle
            .submit(async move |clerk| {
                let Some(link) = clerk.account().and_then(baylee_account::Account::file_link)
                else {
                    return;
                };
                let _ = std::thread::Builder::new()
                    .name("chat file".into())
                    .spawn(move || {
                        let control = Control { state: stop, owner };
                        let result = run(&control, &link, work);
                        drop(permit);
                        let _ = send.send(result);
                    });
            })
            .then_some(Self {
                state,
                receive: std::sync::Mutex::new(receive),
            })
    }

    /// Opens a file this device has. Neither the network nor the account's
    /// worker is asked.
    pub(in crate::social::media) fn look(owner: &Handle, file: Media, spot: Spot) -> Option<Self> {
        let permit = Permit::take(&LOOKING)?;
        let state = Arc::<State>::default();
        let (send, receive) = std::sync::mpsc::sync_channel(1);
        let control = Control {
            state: state.clone(),
            owner: owner.clone(),
        };
        std::thread::Builder::new()
            .name("chat file".into())
            .spawn(move || {
                let result = match spot.open(&file) {
                    Some((sealed, plain)) => {
                        let cipher = Cipher::of(sealed, Some(&spot));
                        shown(&control, &file, plain, cipher)
                    }
                    // Then it is fetched.
                    None => Ok(Done::Nothing),
                };
                drop(permit);
                let _ = send.send(result);
            })
            .ok()?;
        Some(Self {
            state,
            receive: std::sync::Mutex::new(receive),
        })
    }
}

impl Permit {
    pub fn take(places: &'static AtomicUsize) -> Option<Self> {
        places
            .try_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                (n < super::super::WORKERS).then_some(n + 1)
            })
            .ok()
            .map(|_| Self(places))
    }
}

impl Drop for Permit {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Release);
    }
}

struct Control {
    pub state: Arc<State>,
    pub owner: Handle,
}

impl Control {
    /// Whether nobody wants the work any more, for whoever does it.
    fn stop(&self) -> impl Fn() -> bool + Send + 'static {
        let (state, owner) = (self.state.clone(), self.owner.clone());
        move || state.stop.load(Ordering::Acquire) || !owner.is_active()
    }
}

impl baylee_account::chat_media::Control for Control {
    fn cancelled(&self) -> bool {
        self.state.stop.load(Ordering::Acquire) || !self.owner.is_active()
    }

    fn progress(&self, sent: u32, total: u32) {
        self.state.sent.store(sent, Ordering::Relaxed);
        self.state.total.store(total, Ordering::Relaxed);
    }
}

fn failed(control: &Control, link: &Link, fault: Fault) -> Failure {
    match fault {
        Fault::Forbidden => {
            link.active(control);
            Failure::Refused
        }
        Fault::Rejected => Failure::Refused,
        Fault::Gone => Failure::Gone,
        Fault::Broken => Failure::Broken,
        Fault::Busy | Fault::Lost | Fault::Cancelled => Failure::Busy,
    }
}

/// Looks at a file somebody chose, dropped or pasted.
fn prepare(control: &Control, answer: filepick::Answer) -> Result {
    let file = match answer {
        filepick::Answer::Nothing => return Ok(Done::Nothing),
        filepick::Answer::Chosen(bytes) => Arc::new(bytes),
        filepick::Answer::Video(path) => return Ok(Done::Film(path)),
        _ => return Err(Failure::Broken),
    };
    let (first, moves) =
        apart::first(Order::Open, file.clone(), control.stop()).ok_or(Failure::Broken)?;
    let drawn = if moves {
        film_image(first.dimensions(), first.as_raw().clone())
    } else {
        sized(&first)
    };
    Ok(Done::Prepared(file, first, drawn, moves))
}

/// Makes the picture that goes out, and seals it.
fn seal(control: &Control, file: Arc<Vec<u8>>, cut: Cut) -> Result {
    let limit = most(api::Kind::Picture) as usize;
    let told = |share: u8| control.progress(share.into(), 100);
    let made = apart::made(file, cut, limit, &told, control.stop()).ok_or(Failure::Broken)?;
    let about = Description {
        what: api::Kind::Picture,
        width: made.size.0,
        height: made.size.1,
        ms: made.ms,
        frames: u32::try_from(made.frames).map_err(|_| Failure::Broken)?,
        preview: made.preview,
    };
    Sealed::new(about, &made.bytes)
        .map(|s| Done::Sealed(Arc::new(s)))
        .ok_or(Failure::Broken)
}

/// Makes the part of a video that goes out, and seals it.
fn film(control: &Control, path: &std::path::Path, part: (u32, u32)) -> Result {
    let limit = most(api::Kind::Video);
    let told = |share: u8| control.progress(share.into(), 100);
    let made = baylee_video::apart::made(path.into(), part, limit, control.stop(), PLACE, told)
        .ok_or(Failure::Broken)?;
    let about = Description {
        what: api::Kind::Video,
        width: made.size.0,
        height: made.size.1,
        ms: made.ms,
        frames: made.pictures,
        preview: made.preview,
    };
    Sealed::new(about, &made.file)
        .map(|s| Done::Sealed(Arc::new(s)))
        .ok_or(Failure::Broken)
}

/// Pictures from all along a received video, each no larger than `side`.
fn stills(
    control: &Control,
    plain: zeroize::Zeroizing<Vec<u8>>,
    count: u32,
    side: u32,
) -> Vec<RgbaImage> {
    let found =
        baylee_video::apart::stills(move || Some(plain), (count, side), control.stop(), PLACE);
    found
        .into_iter()
        .filter_map(|tile| RgbaImage::from_raw(tile.size.0, tile.size.1, tile.rgba))
        .collect()
}

/// The copy a reporter shares: a recording as it came, and a picture or a
/// video as pictures that the reports' desk reads without a video decoder.
fn evidence(
    control: &Control,
    file: &Media,
    sealed: &Cipher,
) -> Option<zeroize::Zeroizing<Vec<u8>>> {
    let plain = sealed.open(file)?;
    match file.description.what {
        api::Kind::Voice => Some(plain),
        api::Kind::Video => {
            apart::sheet(&stills(control, plain, 16, 512)).map(zeroize::Zeroizing::new)
        }
        api::Kind::Picture => {
            apart::shown(&file.description, plain, control.stop()).map(zeroize::Zeroizing::new)
        }
    }
}

/// What a received video is saved as, by its first bytes. Nothing else is
/// written to the disk.
fn container(film: &[u8]) -> Option<&'static str> {
    if film.get(4..8) == Some(b"ftyp") {
        Some("mp4")
    } else if film.starts_with(&[0x1a, 0x45, 0xdf, 0xa3]) {
        Some("webm")
    } else {
        None
    }
}

/// Fetches a file, keeps it in its `spot` and makes what its line shows or
/// plays. What came of one that breaks off stays there.
fn download(control: &Control, link: &Link, file: &Media, spot: Option<&Spot>) -> Result {
    let about = &file.description;
    let expected = sealed_len(about.what, file.len).ok_or(Failure::Broken)?;
    let mut writer = spot.and_then(|spot| spot.write(expected));
    let bytes = link
        .download(control, &file.download(), expected, |block| {
            if let Some(writer) = &mut writer {
                writer.take(block);
            }
        })
        .map_err(|fault| failed(control, link, fault))?;
    let Some(plain) = file.open(bytes.as_slice()) else {
        if let Some(writer) = writer {
            writer.discard();
        }
        return Err(Failure::Broken);
    };
    let kept = writer.is_some_and(Writer::finish);
    let cipher = Cipher::of(bytes, spot.filter(|_| kept));
    shown(control, file, plain, cipher)
}

/// Makes what the line of an opened file shows or plays.
fn shown(
    control: &Control,
    file: &Media,
    plain: zeroize::Zeroizing<Vec<u8>>,
    cipher: Cipher,
) -> Result {
    let about = &file.description;
    if about.what == api::Kind::Voice {
        let samples = baylee_client_core::social::media::voice::decode(&plain, about.ms)
            .ok_or(Failure::Broken)?;
        return Ok(Done::Heard(cipher, samples));
    }
    if about.what == api::Kind::Video {
        // Where nothing plays it, it can still be saved.
        let first = stills(control, plain, 1, super::super::TILE).pop();
        let tile = first.map_or_else(|| impression(&about.preview), |first| sized(&first));
        return Ok(Done::Opened(cipher, tile));
    }
    let side = if about.frames > 1 {
        small((about.width, about.height))
    } else {
        super::super::TILE
    };
    let (first, moves) =
        apart::first(Order::show(about, side), plain, control.stop()).ok_or(Failure::Broken)?;
    let tile = if moves {
        film_image(first.dimensions(), first.into_raw())
    } else {
        sized(&first)
    };
    Ok(Done::Opened(cipher, tile))
}

fn run(control: &Control, link: &Link, work: Work) -> Result {
    if control.cancelled() {
        return Ok(Done::Nothing);
    }
    let fail = |fault| failed(control, link, fault);
    match work {
        Work::Probe => match link
            .ask(control, api::Request::List { after: None })
            .map_err(fail)?
        {
            api::Answer::List { .. } => Ok(Done::Offered),
            _ => Err(Failure::Refused),
        },
        Work::Pick(answer) => prepare(control, answer),
        Work::Drop(path) => prepare(control, filepick::chosen(&path, filepick::Kind::Chat)),
        Work::Paste => prepare(control, clipboard::paste()),
        Work::Copy(image) => clipboard::copy(&image)
            .then_some(Done::Exported)
            .ok_or(Failure::Broken),
        Work::Save(image, path) => {
            let file = std::fs::File::create_new(path).map_err(|_| Failure::Broken)?;
            let mut writer = std::io::BufWriter::new(file);
            image
                .write_to(&mut writer, image::ImageFormat::Png)
                .map_err(|_| Failure::Broken)?;
            std::io::Write::flush(&mut writer).map_err(|_| Failure::Broken)?;
            Ok(Done::Exported)
        }
        Work::Keep(media, cipher, mut path) => {
            let film = cipher.open(&media).ok_or(Failure::Broken)?;
            if media.description.what == api::Kind::Video {
                path.set_extension(container(&film).ok_or(Failure::Broken)?);
            }
            std::fs::File::create_new(path)
                .and_then(|mut file| std::io::Write::write_all(&mut file, &film))
                .map_err(|_| Failure::Broken)?;
            Ok(Done::Exported)
        }
        Work::Seal(file, cut) => seal(control, file, cut),
        Work::Film(path, part) => film(control, &path, part),
        Work::Voice(samples) => {
            let (d, bytes) = baylee_client_core::social::media::voice::encode(&samples)
                .ok_or(Failure::Broken)?;
            Sealed::new(d, &bytes)
                .map(|s| Done::Sealed(Arc::new(s)))
                .ok_or(Failure::Broken)
        }
        Work::Upload(sealed, reconcile) => {
            if !reconcile {
                match link.upload(control, &sealed.upload, &sealed.bytes) {
                    Ok(receipt) if sealed.stored(receipt).is_some() => {
                        return Ok(Done::Stored(receipt));
                    }
                    Err(Fault::Lost) | Ok(_) => (),
                    Err(fault) => return Err(fail(fault)),
                }
            }
            recover(control, link, &sealed).map(Done::Stored)
        }
        Work::Download(file, spot) => download(control, link, &file, spot.as_ref()),
        Work::Delete(id) => match link
            .ask(control, api::Request::Delete { id })
            .map_err(fail)?
        {
            api::Answer::Deleted => Ok(Done::Deleted),
            _ => Err(Failure::Refused),
        },
        Work::Report(file, note, copy) => {
            let copy = copy
                .map(|bytes| evidence(control, &file, &bytes).ok_or(Failure::Broken))
                .transpose()?;
            let request = file
                .report(note, copy.as_ref().map(|copy| copy.as_slice()))
                .ok_or(Failure::Broken)?;
            let api::Answer::Reported { report } = link.ask(control, request).map_err(fail)? else {
                return Err(Failure::Refused);
            };
            if let Some(bytes) = copy {
                link.evidence(control, &report, &bytes).map_err(|fault| {
                    fail(fault);
                    Failure::Evidence
                })?;
            }
            Ok(Done::Reported)
        }
    }
}

/// A list contains no digest. Verify both the capability and the entire ciphertext.
fn recover(
    control: &Control,
    link: &Link,
    file: &Sealed,
) -> std::result::Result<api::Stored, Failure> {
    let uncertain = |fault| {
        if matches!(fault, Fault::Forbidden | Fault::Rejected) {
            failed(control, link, fault)
        } else {
            Failure::Uncertain
        }
    };
    reconcile(
        file,
        |after| link.ask(control, api::Request::List { after }),
        |candidate| link.download(control, candidate, file.upload.bytes, |_| ()),
    )
    .map_err(uncertain)
}

fn reconcile(
    file: &Sealed,
    mut list: impl FnMut(Option<[u8; 16]>) -> std::result::Result<api::Answer, Fault>,
    mut download: impl FnMut(&api::Download) -> std::result::Result<Vec<u8>, Fault>,
) -> std::result::Result<api::Stored, Fault> {
    let mut after = None;
    let mut candidates = Vec::new();
    let mut remaining = api::ACCOUNT_FILES;
    loop {
        let api::Answer::List { files, more, .. } = list(after)? else {
            return Err(Fault::Lost);
        };
        if files.len() > api::PAGE || (more && files.is_empty()) {
            return Err(Fault::Lost);
        }
        for item in files {
            remaining = remaining.checked_sub(1).ok_or(Fault::Lost)?;
            if after.is_some_and(|id| item.stored.id <= id) {
                return Err(Fault::Lost);
            }
            after = Some(item.stored.id);
            if item.kind == file.upload.kind && item.bytes == file.upload.bytes {
                candidates.push(item.stored);
            }
        }
        if !more {
            break;
        }
    }
    for receipt in candidates.into_iter().rev() {
        let Some(candidate) = file.candidate(receipt.id) else {
            continue;
        };
        match download(&candidate) {
            Ok(bytes) if bytes == file.bytes && file.stored(receipt).is_some() => {
                return Ok(receipt);
            }
            Err(Fault::Gone) | Ok(_) => file.unavailable(receipt.id),
            Err(fault) => return Err(fault),
        }
    }
    Err(Fault::Lost)
}

#[test]
fn a_missing_receipt_needs_the_entire_file_and_ignores_known_misses() {
    let about = Description {
        what: api::Kind::Picture,
        width: 4,
        height: 3,
        ms: 0,
        frames: 1,
        preview: vec![0; 36],
    };
    let file = Sealed::new(about, b"fixture").unwrap();
    let mut first = uuid::Uuid::now_v7().into_bytes();
    first[15] = 1;
    let mut other = first;
    other[15] = 2;
    let pages = |after: Option<[u8; 16]>| {
        Ok(api::Answer::List {
            files: vec![api::File {
                stored: api::Stored {
                    id: if after.is_some() { other } else { first },
                    expires: 10,
                },
                bytes: file.upload.bytes,
                kind: file.upload.kind,
            }],
            more: after.is_none(),
            room: 0,
        })
    };
    let mut calls = Vec::new();
    let mut fetch = |candidate: &api::Download| {
        calls.push(candidate.id);
        if candidate.id == other {
            Err(Fault::Gone)
        } else {
            Ok(file.bytes.clone())
        }
    };
    for _ in 0..2 {
        assert_eq!(reconcile(&file, pages, &mut fetch).unwrap().id, first);
    }
    assert_eq!(calls, [other, first, first]);
    assert!(reconcile(&file, pages, |_| Ok(vec![0; file.bytes.len()])).is_err());
}
