//! Private chat files. The session owns all work, views and outstanding receipts.
// PLATFORM(browser): the native file worker is absent on a page.
#![cfg_attr(target_arch = "wasm32", allow(dead_code))]
mod ahead;
mod away;
mod draw;
mod edit;
mod film;
mod input;
// PLATFORM(browser): a page keeps no file of an account, since whoever serves
// it could read them.
#[cfg_attr(target_arch = "wasm32", path = "kept/page.rs")]
mod kept;
mod pictures;
#[cfg(feature = "dev-control")]
pub(crate) mod scene;
mod stage;
mod video;
mod viewer;
pub(super) mod voice;
mod worker;

use super::{ChatUi, SocialHost, sheet::Sheet};
use crate::{
    filepick,
    lobby::{LobbyState, central::Handle as Account},
};
use baylee_client_core::halves::Halves;
use baylee_client_core::{
    Lang,
    social::{
        ChatPhrase as P, ConvId, LineKey, Social,
        media::{Failure, FileId, Media, Policy, Sealed, Transfer, api},
    },
    textbuf::TextBuffer,
};
use baylee_client_table::beside::Beside;
use bevy::{asset::RenderAssetUsages, prelude::*};
use image::RgbaImage;
use kept::{Cipher, Kept, Spot};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
use worker::{Done, Flight, Reel, Work};

pub(super) use away::place as place_away;
pub(super) use draw::{caption, place};
pub(super) use input::{Press, paste, question};
pub(super) use viewer::build as view;
pub use worker::{FLAG, VIDEO_FLAG, helper_if_asked, video_helper_if_asked};

/// At most two workers, including preparation. Only visible lines start a download.
const WORKERS: usize = 2;
const BUDGET: usize = 200_000_000;
/// A video comes by itself while it is no larger than this. Any other waits
/// until somebody wants to see it, comes alone, and is not held in memory once
/// the disk has it.
const LIGHT: u32 = 8 << 20;
/// When a file whose transfer broke off is asked for again without the player,
/// in milliseconds after it did.
const LATER: [u64; 3] = [4_000, 20_000, 120_000];
/// The longer side of a line's picture, twice what is drawn of it.
const TILE: u32 = 560;
/// The films that play at once. Each is a process that decodes.
const MOST_REELS: usize = 3;
/// What a tile takes at most with its halves.
const TILE_BYTES: usize = 560 * 560 * 4 * 4 / 3;

#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // none of them follows from another
pub(super) struct Files {
    asked: bool,
    pub ready: bool,
    retry_at: u64,
    task: Option<Flight>,
    /// Files on their way from Baylee Central.
    reads: BTreeMap<LineKey, Flight>,
    /// Files that are opened from the disk.
    looks: BTreeMap<LineKey, Flight>,
    /// The large one among `reads`. There is one at a time, so that a picture
    /// does not wait for it.
    large: Option<LineKey>,
    /// How often one broke off, and when it is tried again.
    later: BTreeMap<LineKey, (usize, u64)>,
    gone: BTreeSet<FileId>,
    /// What this device keeps.
    kept: Kept,
    /// What [`Kept::changes`] said when the lines were last held against it.
    kept_changes: u64,
    /// The player pressed "empty" once.
    armed: bool,
    /// The folder was held against the history, and the removals since
    /// ([`Social::files_lost`]) whose files are gone too.
    swept: Option<u64>,
    once: BTreeSet<LineKey>,
    /// Let go of for newer ones. They come back when they are asked for.
    parked: BTreeSet<LineKey>,
    failed: BTreeMap<LineKey, Failure>,
    history: BTreeMap<LineKey, Opened>,
    /// The films of the lines on the glass.
    reels: BTreeMap<LineKey, Reel>,
    /// A video that is shown as soon as it is here.
    opening: Option<LineKey>,
    /// Videos play without their sound.
    muted: bool,
    seen: BTreeSet<LineKey>,
    history_revision: Option<u64>,
    voice: voice::Player,
    page: Page,
    away: away::Away,
    /// Keys that do what a button does, for the next pass over the presses.
    keyed: Vec<Press>,
    /// What the sheet shows.
    pub revision: u64,
    /// What the lines show.
    lines: u64,
}

#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // Independent choices on the preview and confirmation sheets.
struct Page {
    recording: Option<voice::Recording>,
    samples: Option<Arc<Vec<i16>>>,
    levels: Vec<u8>,
    time_ms: u32,
    /// A recording, also before there is one.
    sound: bool,
    refused: bool,
    target: Option<ConvId>,
    line: Option<LineKey>,
    input: TextBuffer,
    /// The chosen file as it is on the disk.
    file: Option<Arc<Vec<u8>>>,
    /// The picture's size, or its film's.
    dims: (u32, u32),
    /// All of its pixels; of a film the first frame.
    source: Option<Arc<RgbaImage>>,
    /// It moves.
    moves: bool,
    /// It is a video, with its sound.
    film: bool,
    video: Option<video::Video>,
    /// The chosen one and the part of it that goes out.
    clip: Option<video::part::Clip>,
    reel: Option<Reel>,
    image: Option<Handle<Image>>,
    /// The image is the page's alone, and frames may go into it.
    own: bool,
    edit: edit::Edit,
    /// What would go out as the page stands, made already.
    ahead: Option<ahead::Ahead>,
    crop: bool,
    /// The room the picture was last given, and how large it stands in it.
    room: Vec2,
    scale: f32,
    /// What the frame is pulled by, and where it was when that began.
    pull: Option<(IVec2, Rect)>,
    look: viewer::Look,
    /// The whole picture on its way, while the small one stands in for it.
    sharp: Option<Beside<Option<(RgbaImage, Image)>>>,
    transfer: Transfer,
    report: bool,
    share: bool,
    delete: bool,
    notice: Option<P>,
    picking: bool,
}

impl Page {
    fn size(&self) -> (u32, u32) {
        self.dims
    }
}

/// What was opened: the sealed bytes, and a small picture for the line. The
/// whole of a picture is made again from them when somebody looks at it.
struct Opened {
    samples: Option<Arc<Vec<i16>>>,
    at: u64,
    cipher: Cipher,
    tile: Handle<Image>,
}

impl Opened {
    /// The sealed bytes that are in memory, the sound and the tile with its
    /// halves.
    fn cost(&self) -> usize {
        let tile = if self.samples.is_some() {
            0
        } else {
            TILE_BYTES
        };
        self.cipher.cost() + tile + self.samples.as_ref().map_or(0, |v| v.len() * 2)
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

/// The twelve colours that stand in for a file until it is there.
fn impression(preview: &[u8]) -> Image {
    let pixels = image::RgbImage::from_raw(4, 3, preview.to_vec()).unwrap_or_default();
    Image::from_dynamic(pixels.into(), true, default())
}

/// A picture with its halves, for the graphics memory alone: it is drawn far
/// smaller than it is, and fine lines would break up without them. Worked out
/// beside the frames.
fn sized(pixels: &RgbaImage) -> Image {
    let mut image =
        Image::from_dynamic(pixels.clone().into(), true, RenderAssetUsages::RENDER_WORLD);
    let (width, height) = pixels.dimensions();
    if let Some(data) = &mut image.data {
        let mut halves = Halves::of(width, height, true);
        while halves.row(data) {}
        image.texture_descriptor.mip_level_count = halves.sizes();
    }
    image
}

impl Files {
    /// The sheet and the lines show something else.
    fn bump(&mut self) {
        self.lines = self.lines.wrapping_add(1);
        self.touch();
    }

    /// Only the sheet does.
    fn touch(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    /// What the files on this device take up, where it keeps any.
    pub(super) fn kept_size(&self) -> Option<u64> {
        self.kept.size()
    }

    /// Files that take up so much, for a picture of the sheet.
    #[cfg(any(test, feature = "dev-control"))]
    pub(super) const fn stage_kept(&mut self, size: u64) {
        self.kept.staged = Some(size);
    }

    /// Opens the account's folder once it is known, and lets go of what it
    /// may not hold any more.
    fn shelve(
        &mut self,
        vault: &super::vault_access::Access,
        m: &Social,
        settings: Option<&crate::settings::ClientSettings>,
        ui: &ChatUi,
    ) {
        let most = settings.map_or_else(
            || crate::settings::ClientSettings::default().chat_files(),
            crate::settings::ClientSettings::chat_files,
        );
        if !self.kept.begun()
            && let Some(folder) = vault.folder()
        {
            self.kept.open(folder, m.file_names(), most);
        }
        // While the sheet is open the player is still choosing, and a smaller
        // limit on the way to a larger one must not cost a file.
        let choosing = ui.sheet == Some(Sheet::Privacy);
        if !choosing {
            self.kept.keep_to(most);
            self.armed = false;
        }
        self.tidy(m, choosing);
    }

    /// Leaves the account's folder. The next machine may be another account's.
    fn leave_folder(&mut self) {
        self.kept.close();
        self.swept = None;
    }

    /// Whether the next press on "empty" does it.
    pub(super) const fn armed(&self) -> bool {
        self.armed
    }

    pub(super) fn arm(&mut self, on: bool) {
        self.armed = on;
        self.touch();
    }

    /// Removes the files from this device. What is on the glass stays there
    /// for this session.
    pub(super) fn empty(&mut self) {
        self.kept.empty();
        self.touch();
    }

    fn busy(&self) -> usize {
        let ahead = self.page.ahead.as_ref().is_some_and(ahead::Ahead::works);
        self.reads.len() + self.carried() + usize::from(self.task.is_some()) + usize::from(ahead)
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
        self.touch();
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
                self.once.remove(&first);
                self.parked.insert(first);
            }
        }
    }

    /// Opens a line's file, from the disk if it is there, and otherwise from
    /// Baylee Central while that can be asked (`online`). Says whether it is
    /// on its way.
    fn read(
        &mut self,
        account: &Account,
        key: &LineKey,
        (file, name): (&Media, Option<kept::Name>),
        online: bool,
    ) -> bool {
        if self.reads.contains_key(key)
            || self.looks.contains_key(key)
            || self.failed.contains_key(key)
            || self.history.contains_key(key)
        {
            return false;
        }
        if let Some(spot) = self.kept.here(name) {
            if let Some(flight) = Flight::look(account, file.clone(), spot) {
                self.looks.insert(key.clone(), flight);
                return true;
            }
            return false;
        }
        let large = file.len > LIGHT;
        let second = |files: &Self| {
            let first = files.large.as_ref();
            large && first.is_some_and(|key| files.reads.contains_key(key))
        };
        if !online
            || !self.ready
            || !self.kept.settled()
            || self.busy() >= WORKERS
            || second(self)
            || self.gone.contains(&file.file_id())
        {
            return false;
        }
        let work = Work::Download(file.clone(), self.kept.place(name));
        let Some(flight) = Flight::start(account, work) else {
            return false;
        };
        self.reads.insert(key.clone(), flight);
        if large {
            self.large = Some(key.clone());
        }
        true
    }

    /// Asks again for what broke off, when its time has come.
    fn resume(&mut self, account: &Account, m: &Social) {
        let now = super::now_ms();
        let due = self.later.iter().find(|(_, (_, at))| *at <= now);
        let Some(key) = due.map(|(key, _)| key.clone()) else {
            return;
        };
        let Some((file, _)) = line(m, &key) else {
            self.later.remove(&key);
            return;
        };
        let failed = self.failed.remove(&key);
        let name = self.kept.name(&file.file_id());
        if self.read(account, &key, (file, name), true) {
            // Counted, and never due again by itself.
            self.later.entry(key).and_modify(|later| later.1 = u64::MAX);
            self.bump();
        } else if let Some(failed) = failed {
            self.failed.insert(key, failed);
        } else {
            self.later.remove(&key);
        }
    }

    /// Notes that a transfer broke off, and when it goes on.
    fn broke_off(&mut self, key: &LineKey, now: u64) {
        let (tries, at) = self.later.entry(key.clone()).or_default();
        *at = LATER.get(*tries).map_or(u64::MAX, |wait| now + wait);
        *tries += 1;
    }

    /// Lets go of the files whose messages were removed. Once for each start
    /// what this device keeps is held against all of the account's messages.
    /// `choosing` is true while the player may be on the way through "off" to
    /// another length of the history.
    fn tidy(&mut self, m: &Social, choosing: bool) {
        self.kept.on = m.prefs().history_days > 0;
        if self.swept.is_none() && !choosing && self.kept.hold_to(|| m.files()) {
            self.swept = Some(0);
        }
        if self.swept.is_some_and(|swept| swept != m.files_lost()) {
            self.swept = Some(m.files_lost());
            for file in m.lost_files() {
                self.kept.forget(&file);
            }
        }
        let changes = self.kept.changes();
        if self.kept_changes == changes {
            return;
        }
        self.kept_changes = changes;
        for (key, opened) in &mut self.history {
            let kept = &self.kept;
            opened.cipher.lighten(|| {
                let (file, _) = line(m, key)?;
                kept.here(kept.name(&file.file_id()))
            });
        }
        let went = self.history.extract_if(.., |_, file| !file.cipher.lasts());
        for (key, _) in went {
            // It comes back when it is asked for.
            self.once.remove(&key);
            self.parked.insert(key);
        }
        self.bump();
    }

    fn poll_reads(&mut self, m: &Social, images: &mut Assets<Image>) {
        let all = self.reads.iter().chain(&self.looks);
        let answers: Vec<_> = all
            .filter_map(|(key, f)| Some((key.clone(), f.poll()?)))
            .collect();
        for (key, result) in answers {
            self.reads.remove(&key);
            self.looks.remove(&key);
            let Some((file, _)) = line(m, &key) else {
                continue;
            };
            if !matches!(result, Err(Failure::Busy)) {
                self.later.remove(&key);
            }
            match result {
                Ok(Done::Opened(cipher, tile)) => {
                    let tile = images.add(tile);
                    self.keep(
                        key,
                        Opened {
                            samples: None,
                            at: super::now_ms(),
                            cipher,
                            tile,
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
                            tile: default(),
                        },
                    );
                }
                Err(reason) => {
                    if reason == Failure::Gone {
                        self.gone.insert(file.file_id());
                    }
                    if reason == Failure::Busy {
                        self.broke_off(&key, super::now_ms());
                    }
                    // One file says nothing about the service: whether the
                    // session still stands is asked elsewhere.
                    self.failed.insert(key, reason);
                    self.bump();
                }
                _ => (),
            }
        }
    }

    /// The video somebody wanted to see is here, or will not be.
    fn open_what_came(&mut self, m: &Social, ui: &mut ChatUi) {
        let Some(key) = self.opening.clone() else {
            return;
        };
        if self.history.contains_key(&key) {
            self.opening = None;
            if ui.sheet.is_none() && ui.shown() && self.look_at(m, &key) {
                ui.sheet = Some(Sheet::Media);
            }
        } else if self.failed.contains_key(&key) || line(m, &key).is_none() {
            self.opening = None;
        }
    }

    fn finish(
        &mut self,
        result: Result<Done, Failure>,
        m: &Social,
        ui: &mut ChatUi,
        images: &mut Assets<Image>,
    ) {
        self.touch();
        if !self.asked {
            self.ready = matches!(result, Ok(Done::Offered));
            self.asked = !matches!(result, Err(Failure::Busy));
            self.retry_at = super::now_ms() + 60_000;
            return;
        }
        match result {
            Ok(Done::Nothing) => self.close(ui),
            Ok(Done::Prepared(file, first, drawn, moves)) => {
                let page = &mut self.page;
                page.dims = first.dimensions();
                page.edit = edit::Edit::all(page.dims);
                (page.image, page.own) = (Some(images.add(drawn)), true);
                page.source = Some(Arc::new(first));
                page.moves = moves;
                page.reel = moves.then(|| Reel::chosen(file.clone())).flatten();
                page.file = Some(file);
                page.transfer = Transfer::Prepared;
                ui.sheet = Some(Sheet::Media);
            }
            Ok(Done::Film(path)) => {
                self.clip(path);
                ui.sheet = Some(Sheet::Media);
            }
            Ok(Done::Deleted) => {
                let Some(key) = self.page.line.clone() else {
                    return;
                };
                if let Some((file, _)) = line(m, &key) {
                    self.gone.insert(file.file_id());
                    self.kept.forget(&file.file_id());
                }
                self.history.remove(&key);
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
    }

    /// One step back inside the sheet, if there is one: from the frame to the
    /// picture, or from a question to the picture it was asked about.
    pub(super) fn back(&mut self) -> bool {
        let p = &mut self.page;
        if p.crop {
            p.crop = false;
        } else if p.image.is_some() && (p.report || p.delete) && self.task.is_none() {
            (p.report, p.delete) = (false, false);
            p.transfer = Transfer::default();
            p.input = TextBuffer::default();
        } else {
            return false;
        }
        self.touch();
        true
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
            || (p.samples.is_none()
                && p.target.is_some()
                && !p.crop
                && p.transfer == Transfer::Prepared))
            .then_some(&p.input)
    }

    pub(super) fn type_in(&mut self, edit: impl FnOnce(&mut TextBuffer)) {
        if self.typing().is_some() {
            edit(&mut self.page.input);
            self.touch();
        }
    }
}

/// Nobody is signed in, or not yet. In most frames nothing changes.
fn signed_out(files: &mut Files, lobby: &mut ResMut<LobbyState>, ui: &mut ResMut<ChatUi>) {
    files.leave_folder();
    if files.asked || files.task.is_some() {
        *files = Files::default();
        lobby.files.leave(filepick::Kind::Chat);
        if ui.sheet == Some(Sheet::Media) {
            ui.sheet = None;
        }
    }
    if ui.media_ready {
        ui.media_ready = false;
    }
}

fn tick(
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    lobby: Option<ResMut<LobbyState>>,
    images: Option<ResMut<Assets<Image>>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
) {
    let (Some(mut images), Some(mut lobby)) = (images, lobby) else {
        return;
    };
    let host = host.bypass_change_detection();
    let (Some(bridge), Some(m)) = (
        host.central.as_ref().filter(|b| b.handle.is_active()),
        host.machine.as_ref(),
    ) else {
        signed_out(&mut host.files, &mut lobby, &mut ui);
        return;
    };
    let files = &mut host.files;
    let account = &bridge.handle;
    files.shelve(&host.vault, m, settings.as_deref(), &ui);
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
    if ready {
        files.resume(account, m);
    }
    files.open_what_came(m, &mut ui);
    if let Some(whole) = files.page.sharp.as_mut().and_then(Beside::arrived) {
        files.page.sharp = None;
        if let Some((pixels, drawn)) = whole {
            files.page.source = Some(Arc::new(pixels));
            files.page.image = Some(images.add(drawn));
        }
        files.touch();
    }
    files.look_ahead(account);
    if let Some(task) = &files.task {
        files.page.transfer = files.page.transfer.at(task.progress());
        if let Some(result) = task.poll() {
            files.task = None;
            files.finish(result, m, &mut ui, &mut images);
        }
    }
    let intent = files.carry(account, m, &mut images, lobby.lobby.lang());
    files.tell(&mut ui);
    if let Some(intent) = intent {
        host.act(intent);
        // Its message is there now, so the file belongs to one.
        host.files.keep_sent();
    }
}

/// A standing choice to show somebody's pictures ends with the friendship.
fn strangers(
    mut host: ResMut<SocialHost>,
    mut prefs: Option<ResMut<crate::prefs::Prefs>>,
    mut seen: Local<Option<u64>>,
) {
    let Some(m) = host.machine() else { return };
    if *seen == Some(m.revision()) || !m.contacts_heard() {
        return;
    }
    *seen = Some(m.revision());
    let knows = |tag: &String| m.contacts().is_friend(tag) && !m.contacts().is_blocked(tag);
    if m.prefs().pictures.allowed.iter().all(knows) {
        return;
    }
    let mut chat = m.prefs().clone();
    chat.pictures.allowed.retain(knows);
    super::window::save_prefs(&mut host, prefs.as_deref_mut(), chat);
}

pub(super) fn install(app: &mut App) {
    voice::install(app);
    video::install(app);
    kept::install(app);
    app.add_message::<bevy::window::FileDragAndDrop>()
        .add_systems(
            Update,
            (
                strangers,
                tick,
                input::presses,
                input::drops,
                stage::hold,
                stage::lay,
                (video::bar::hold, video::part::hold, viewer::look).chain(),
                video::play,
                (video::bar::lay, video::bar::rest, video::part::lay).chain(),
                viewer::lay,
                draw::refresh,
                film::play,
                draw::progress,
                away::lay,
            )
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
                    cipher: Cipher::of(vec![0; 64], None),
                    tile: default(),
                },
            );
        }
        files.trim(2 * (TILE_BYTES + 64));
        assert!(files.history.contains_key(&make("a")));
        assert!(!files.history.contains_key(&make("b")));
        assert!(files.history.contains_key(&make("c")));
        // It waits to be asked for again. Nothing went wrong with it.
        assert!(files.parked.contains(&make("b")) && files.failed.is_empty());
        files.trim(0);
        assert!(files.history.is_empty());
    }
}
