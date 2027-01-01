use super::super::Sealed;
use super::{
    Arc, Done, Failure, Handle, Ordering, Result, State, Work, api, filepick, picture, prepare,
};
use crate::filepick::clipboard;
use baylee_account::chat_media::{Control as _, Fault, Link};
use baylee_client_core::social::media::sealed_len;

// A cancelled job keeps its place until the worker has actually returned.
static ACTIVE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
struct Permit;

impl super::Flight {
    pub(in crate::social::media) fn start(handle: &Handle, work: Work) -> Option<Self> {
        let permit = Permit::take()?;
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
}

impl Permit {
    pub fn take() -> Option<Self> {
        ACTIVE
            .try_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                (n < super::super::WORKERS).then_some(n + 1)
            })
            .ok()
            .map(|_| Self)
    }
}

impl Drop for Permit {
    fn drop(&mut self) {
        ACTIVE.fetch_sub(1, Ordering::Release);
    }
}

struct Control {
    pub state: Arc<State>,
    pub owner: Handle,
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
        Work::Pick(answer) => prepare(answer),
        Work::Drop(path) => prepare(filepick::read(&path, filepick::Kind::Chat.most())),
        Work::Paste => prepare(clipboard::paste()),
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
        Work::Seal(image, edit) => {
            let (d, bytes) = picture::encode(edit.apply(&image)).ok_or(Failure::Broken)?;
            Sealed::new(d, &bytes)
                .map(|s| Done::Sealed(Arc::new(s)))
                .ok_or(Failure::Broken)
        }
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
        Work::Download(file) => {
            let expected = sealed_len(file.len).ok_or(Failure::Broken)?;
            let bytes = link
                .download(control, &file.download(), expected)
                .map_err(fail)?;
            let plain = file.open(bytes.as_slice()).ok_or(Failure::Broken)?;
            if file.description.what == api::Kind::Voice {
                let samples =
                    baylee_client_core::social::media::voice::decode(&plain, file.description.ms)
                        .ok_or(Failure::Broken)?;
                return Ok(Done::Heard(Arc::new(bytes), samples));
            }
            let pixels = picture::receive(&file, &plain).ok_or(Failure::Broken)?;
            let tile = super::super::sized(&picture::tile(&pixels));
            Ok(Done::Opened(Arc::new(bytes), pixels, tile))
        }
        Work::Delete(id) => match link
            .ask(control, api::Request::Delete { id })
            .map_err(fail)?
        {
            api::Answer::Deleted => Ok(Done::Deleted),
            _ => Err(Failure::Refused),
        },
        Work::Report(file, note, copy) => {
            let plain = copy
                .map(|bytes| file.open(bytes.as_slice()).ok_or(Failure::Broken))
                .transpose()?;
            let request = file.report(note, plain.is_some()).ok_or(Failure::Broken)?;
            let api::Answer::Reported { report } = link.ask(control, request).map_err(fail)? else {
                return Err(Failure::Refused);
            };
            if let Some(bytes) = plain {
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
        |candidate| link.download(control, candidate, file.upload.bytes),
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
    let file = Sealed::new(picture::describe(&image::RgbaImage::new(4, 3)), b"fixture").unwrap();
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
