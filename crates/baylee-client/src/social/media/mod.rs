//! Private chat files. The session owns all work, views and outstanding receipts.
// PLATFORM(browser): the native file worker is absent on a page.
#![cfg_attr(target_arch = "wasm32", allow(dead_code))]
mod draw;
mod edit;
mod input;
mod picture;
#[cfg(feature = "dev-control")]
pub(crate) mod scene;
pub(super) mod voice;
mod worker;

use super::{ChatUi, SocialHost, sheet::Sheet};
use crate::{
    filepick,
    lobby::{LobbyState, central::Handle as Account},
};
use baylee_client_core::{
    Lang,
    social::{
        ChatPhrase as P, ConvId, Intent, LineKey, Social,
        media::{Failure, Media, Policy, Sealed, Transfer, api},
    },
    textbuf::TextBuffer,
};
use bevy::prelude::*;
use image::RgbaImage;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
use worker::{Done, Flight, Work};

pub(super) use draw::place;
pub(super) use input::{Press, paste};

/// At most two workers, including preparation. Only visible lines start a download.
const WORKERS: usize = 2;
const BUDGET: usize = 200_000_000;

#[derive(Default)]
pub(super) struct Files {
    asked: bool,
    pub ready: bool,
    retry_at: u64,
    task: Option<Flight>,
    reads: BTreeMap<LineKey, Flight>,
    gone: BTreeSet<[u8; 16]>,
    once: BTreeSet<LineKey>,
    failed: BTreeMap<LineKey, Failure>,
    history: BTreeMap<LineKey, Opened>,
    history_revision: Option<u64>,
    voice: voice::Player,
    page: Page,
    pub revision: u64,
}

#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // Independent choices on the preview and confirmation sheets.
struct Page {
    recording: Option<voice::Recording>,
    samples: Option<Arc<Vec<i16>>>,
    levels: Vec<u8>,
    time_ms: u32,
    refused: bool,
    target: Option<ConvId>,
    line: Option<LineKey>,
    input: TextBuffer,
    source: Option<Arc<RgbaImage>>,
    image: Option<Handle<Image>>,
    edit: edit::Edit,
    crop: bool,
    sealed: Option<Arc<Sealed>>,
    transfer: Transfer,
    report: bool,
    share: bool,
    delete: bool,
    notice: Option<P>,
    picking: bool,
}

/// Only sealed bytes are retained for evidence. Pixels are transient display assets.
struct Opened {
    samples: Option<Arc<Vec<i16>>>,
    at: u64,
    cipher: Arc<Vec<u8>>,
    pixels: Arc<RgbaImage>,
    texture: Handle<Image>,
}

impl Opened {
    fn cost(&self) -> usize {
        self.cipher.len() + self.pixels.len() * 2 + self.samples.as_ref().map_or(0, |v| v.len() * 2)
    }
}

fn line<'a>(m: &'a Social, key: &LineKey) -> Option<(&'a Media, &'a str)> {
    let entry = m.conversation(&key.conv)?.line(&key.id)?;
    let sender = entry.from_tag()?;
    if entry.hidden || m.contacts().is_blocked(sender) {
        return None;
    }
    Some((entry.body()?.media()?, sender))
}

fn destination(m: &Social) -> Option<ConvId> {
    m.target_conv(m.composer().target())
        .filter(|conv| m.media_allowed(conv))
}

fn asset(images: &mut Assets<Image>, pixels: &RgbaImage) -> Handle<Image> {
    images.add(Image::from_dynamic(pixels.clone().into(), true, default()))
}

impl Files {
    pub(super) fn recording(&self) -> bool {
        self.page.recording.is_some()
    }
    fn bump(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    fn busy(&self) -> usize {
        self.reads.len() + usize::from(self.task.is_some())
    }

    fn start(&mut self, account: &Account, work: Work) -> bool {
        if self.task.is_some() || self.busy() >= WORKERS {
            return false;
        }
        self.task = Flight::start(account, work);
        self.task.is_some()
    }

    pub(super) fn stop(&mut self) {
        self.voice.stop();
        if self.asked {
            self.task = None;
        }
        self.page = Page::default();
        self.bump();
    }

    fn refuse(&mut self, reason: Failure) {
        if reason == Failure::Refused {
            self.ready = false;
        }
        self.page.transfer = Transfer::Failed(reason);
        self.bump();
    }

    fn keep(&mut self, key: LineKey, opened: Opened) {
        self.history.insert(key, opened);
        self.trim(BUDGET);
        self.bump();
    }

    fn trim(&mut self, budget: usize) {
        let mut size: usize = self.history.values().map(Opened::cost).sum();
        while size > budget {
            let Some(first) = self
                .history
                .iter()
                .min_by_key(|(_, file)| file.at)
                .map(|(k, _)| k.clone())
            else {
                break;
            };
            if let Some(old) = self.history.remove(&first) {
                size -= old.cost();
                self.failed.insert(first, Failure::Gone);
            }
        }
    }

    fn read(&mut self, account: &Account, key: &LineKey, file: &Media) {
        if !self.ready
            || self.busy() >= WORKERS
            || self.reads.contains_key(key)
            || self.failed.contains_key(key)
            || self.gone.contains(&file.id)
            || self.history.contains_key(key)
        {
            return;
        }
        if let Some(flight) = Flight::start(account, Work::Download(file.clone())) {
            self.reads.insert(key.clone(), flight);
        }
    }

    fn poll_reads(&mut self, m: &Social, images: &mut Assets<Image>) {
        let answers: Vec<_> = self
            .reads
            .iter()
            .filter_map(|(key, f)| Some((key.clone(), f.poll()?)))
            .collect();
        for (key, result) in answers {
            self.reads.remove(&key);
            let Some((file, _)) = line(m, &key) else {
                continue;
            };
            match result {
                Ok(Done::Opened(cipher, pixels)) => {
                    let texture = asset(images, &pixels);
                    self.keep(
                        key,
                        Opened {
                            samples: None,
                            at: super::now_ms(),
                            cipher,
                            pixels: Arc::new(pixels),
                            texture,
                        },
                    );
                }
                Ok(Done::Heard(cipher, samples)) => {
                    self.keep(
                        key,
                        Opened {
                            samples: Some(Arc::new(samples)),
                            at: super::now_ms(),
                            cipher,
                            pixels: default(),
                            texture: default(),
                        },
                    );
                }
                Err(reason) => {
                    if reason == Failure::Gone {
                        self.gone.insert(file.id);
                    }
                    if reason == Failure::Refused {
                        self.ready = false;
                    }
                    self.failed.insert(key, reason);
                    self.bump();
                }
                _ => (),
            }
        }
    }

    fn finish(
        &mut self,
        result: Result<Done, Failure>,
        account: &Account,
        m: &Social,
        ui: &mut ChatUi,
        images: &mut Assets<Image>,
        lang: Lang,
    ) -> Option<Intent> {
        self.bump();
        if !self.asked {
            self.ready = matches!(result, Ok(Done::Offered));
            self.asked = !matches!(result, Err(Failure::Busy));
            self.retry_at = super::now_ms() + 60_000;
            return None;
        }
        match result {
            Ok(Done::Nothing) => self.close(ui),
            Ok(Done::Prepared(pixels)) => {
                let page = &mut self.page;
                page.edit = edit::Edit::all(pixels.dimensions());
                page.image = Some(asset(images, &pixels));
                page.source = Some(Arc::new(pixels));
                page.transfer = Transfer::Prepared;
                ui.sheet = Some(Sheet::Media);
            }
            Ok(Done::Sealed(file)) => {
                self.page.sealed = Some(file.clone());
                self.upload(account, file, false);
            }
            Ok(Done::Stored(receipt)) => {
                let page = &mut self.page;
                let file = page.sealed.as_ref()?;
                let conv = page.target.clone()?;
                if !m.media_allowed(&conv) {
                    self.refuse(Failure::Refused);
                    return None;
                }
                let media = page.transfer.publish(file, receipt)?;
                let word = if page.samples.is_some() {
                    P::VoiceMessage
                } else {
                    P::MediaPicture
                };
                let Some(body) = media.body(word.text(lang), page.input.text()) else {
                    page.notice = Some(P::LinkTooBig);
                    return None;
                };
                self.close(ui);
                ui.follow = true;
                return Some(Intent::Share(conv, body));
            }
            Ok(Done::Deleted) => {
                let key = self.page.line.as_ref()?;
                let (file, _) = line(m, key)?;
                self.gone.insert(file.id);
                self.history.remove(key);
                self.close(ui);
            }
            Ok(Done::Reported) => {
                self.page.report = false;
                self.page.notice = Some(P::ToastReported);
            }
            Ok(Done::Exported) => self.page.notice = Some(P::MediaSaved),
            Err(error) => {
                self.refuse(error);
                ui.sheet = Some(Sheet::Media);
            }
            _ => (),
        }
        None
    }

    fn upload(&mut self, account: &Account, file: Arc<Sealed>, reconcile: bool) {
        self.page.transfer = Transfer::Sending(0, file.upload.bytes);
        if !self.start(account, Work::Upload(file, reconcile)) {
            self.refuse(if reconcile {
                Failure::Uncertain
            } else {
                Failure::Busy
            });
        }
    }

    fn close(&mut self, ui: &mut ChatUi) {
        self.stop();
        ui.sheet = None;
        ui.swallow = true;
        ui.typing = false;
    }

    pub(super) fn typing(&self) -> Option<&TextBuffer> {
        let p = &self.page;
        (p.report
            || (p.samples.is_none() && p.target.is_some() && p.transfer == Transfer::Prepared))
            .then_some(&p.input)
    }

    pub(super) fn type_in(&mut self, edit: impl FnOnce(&mut TextBuffer)) {
        if self.typing().is_some() {
            edit(&mut self.page.input);
            self.bump();
        }
    }
}

fn tick(
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    lobby: Option<ResMut<LobbyState>>,
    images: Option<ResMut<Assets<Image>>>,
) {
    let (Some(mut images), Some(mut lobby)) = (images, lobby) else {
        return;
    };
    let host = host.bypass_change_detection();
    let (Some(bridge), Some(m)) = (
        host.central.as_ref().filter(|b| b.handle.is_active()),
        host.machine.as_ref(),
    ) else {
        if host.files.asked || host.files.task.is_some() {
            host.files = Files::default();
            lobby.files.leave(filepick::Kind::Chat);
            if ui.sheet == Some(Sheet::Media) {
                ui.sheet = None;
            }
        }
        if ui.media_ready {
            ui.media_ready = false;
        }
        return;
    };
    let files = &mut host.files;
    let account = &bridge.handle;
    if files.asked
        && (files.page.target.is_some() || files.page.line.is_some())
        && (ui.sheet != Some(Sheet::Media)
            || files
                .page
                .line
                .as_ref()
                .is_some_and(|key| line(m, key).is_none()))
    {
        files.stop();
        if ui.sheet == Some(Sheet::Media) {
            ui.sheet = None;
        }
    }
    if !files.page.picking && lobby.files.awaits(filepick::Kind::Chat) {
        lobby.files.leave(filepick::Kind::Chat);
    }
    if m.prefs().history_days == 0 && !ui.shown() && !files.history.is_empty() {
        files.history.clear();
        files.once.clear();
        files.bump();
    }
    if files.history_revision != Some(m.revision()) {
        files.history_revision = Some(m.revision());
        let before = files.history.len();
        files.history.retain(|key, _| line(m, key).is_some());
        if files.history.len() != before {
            files.bump();
        }
    }
    if !files.asked
        && files.task.is_none()
        && bridge.trouble().is_none()
        && super::now_ms() >= files.retry_at
        && !files.start(account, Work::Probe)
    {
        files.retry_at = super::now_ms() + 60_000;
    }
    let ready = files.ready && bridge.trouble().is_none();
    if ui.media_ready != ready {
        ui.media_ready = ready;
    }
    if files.page.picking && lobby.files.answered(filepick::Kind::Chat) {
        files.page.picking = false;
        if let Some(answer) = lobby.files.take(filepick::Kind::Chat)
            && !files.start(account, Work::Pick(answer))
        {
            files.refuse(Failure::Busy);
        }
    }
    files.poll_reads(m, &mut images);
    if let Some(task) = &files.task {
        let (sent, total) = task.progress();
        if total > 0
            && matches!(files.page.transfer, Transfer::Sending(..))
            && files.page.transfer != Transfer::Sending(sent, total)
        {
            files.page.transfer = Transfer::Sending(sent, total);
            files.revision = files.revision.wrapping_add(1);
        }
        if let Some(result) = task.poll() {
            files.task = None;
            if let Some(intent) =
                files.finish(result, account, m, &mut ui, &mut images, lobby.lobby.lang())
            {
                host.act(intent);
            }
        }
    }
}

pub(super) fn install(app: &mut App) {
    voice::install(app);
    app.add_message::<bevy::window::FileDragAndDrop>()
        .add_systems(
            Update,
            (tick, input::presses, input::drops, draw::refresh)
                .chain()
                .run_if(resource_exists::<crate::hud::UiFonts>),
        );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_full_history_releases_the_oldest_opened_file_first() {
        let mut files = Files::default();
        let make = |id: &str| LineKey {
            conv: ConvId::dm("0001", "0002").unwrap(),
            id: id.to_owned(),
        };
        for (id, at) in [("a", 2), ("b", 1), ("c", 3)] {
            files.keep(
                make(id),
                Opened {
                    samples: None,
                    at,
                    cipher: Arc::new(vec![0; 64]),
                    pixels: Arc::new(RgbaImage::new(1, 1)),
                    texture: default(),
                },
            );
        }
        files.trim(144);
        assert!(files.history.contains_key(&make("a")));
        assert!(!files.history.contains_key(&make("b")));
        assert!(files.history.contains_key(&make("c")));
        files.trim(0);
        assert!(files.history.is_empty());
    }
}
