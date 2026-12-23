//! What the account page stands on: one read of the account when the page is
//! opened and after every change, the picture being cut, and one request at
//! a time on the account worker. A file is decoded, turned and encoded off
//! the main thread, so no frame waits for a large photo.

use super::photo::{self, Trouble};
use super::{AccountPress, Site};
use crate::filepick::{self, Answer, Kind};
use crate::lobby::LobbyState;
use baylee_account::{Account, Error, Own, Sent};
use baylee_client_core::i18n::Phrase;
use baylee_client_core::picture::{Crop, MAX_ZOOM};
use baylee_client_core::settings_map::{Row, Section};
use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use image::RgbaImage;
use std::sync::{Arc, Mutex, mpsc};

/// How far the account was read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Page {
    /// To be read once the page is seen.
    #[default]
    Due,
    /// Asked, no answer yet.
    Asked,
    /// Read.
    Read,
    /// Central did not answer.
    Silent,
}

/// What is under way. One thing at a time: the page's other buttons wait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Work {
    /// Decoding a chosen file.
    Reading,
    /// Turning the picture.
    Turning,
    /// Encoding and sending the square.
    Sending,
    /// Anything Central answers with yes or no.
    Asking,
}

/// The picture being cut.
pub(crate) struct Photo {
    pixels: Arc<RgbaImage>,
    /// The same pixels, for the screen.
    pub(crate) image: Handle<Image>,
    /// The square.
    pub(crate) crop: Crop,
}

impl Photo {
    fn new(pixels: RgbaImage, crop: Crop, images: &mut Assets<Image>) -> Self {
        Self {
            image: images.add(shown(&pixels)),
            pixels: Arc::new(pixels),
            crop,
        }
    }
}

/// What the worker and the decoding threads bring back.
enum Reply {
    Page(Box<Result<Own, Error>>),
    Picture(Result<RgbaImage, Trouble>),
    Turned(RgbaImage),
    /// What became of the square that was sent, with its own pixels.
    Sent(Result<Sent, Error>, Option<RgbaImage>),
    Removed(Result<(), Error>),
    Changed(Result<(), Error>),
    Exported(Result<Result<String, String>, Error>),
}

/// The account page's state (`LobbyState::account`).
pub(crate) struct Desk {
    /// How far the account was read.
    pub(crate) page: Page,
    /// What was read last; it stands while it is read again.
    pub(crate) own: Option<Own>,
    /// The picture being cut.
    pub(crate) photo: Option<Photo>,
    /// What is under way.
    pub(crate) work: Option<Work>,
    /// How the last thing went, and whether it went wrong.
    pub(crate) said: Option<(String, bool)>,
    /// The row it is about, under which it is said.
    pub(crate) about: Row,
    /// How often the picture was changed here, so that the lookup of
    /// everybody's pictures (`portraits`) knows it is out of date.
    pub(crate) changes: u32,
    /// Which sign-in the replies are for: a late one for another is dropped.
    epoch: u64,
    send: mpsc::Sender<(u64, Reply)>,
    receive: Mutex<mpsc::Receiver<(u64, Reply)>>,
}

impl Default for Desk {
    fn default() -> Self {
        let (send, receive) = mpsc::channel();
        Self {
            page: Page::Due,
            own: None,
            photo: None,
            work: None,
            said: None,
            about: Row::Picture,
            changes: 0,
            epoch: 0,
            send,
            receive: Mutex::new(receive),
        }
    }
}

impl Desk {
    /// Whether this Central takes a picture from this account now.
    pub(crate) fn takes_pictures(&self) -> bool {
        self.own
            .as_ref()
            .and_then(|own| own.picture.as_ref())
            .is_some_and(|picture| picture.block.is_none())
    }

    /// Forgets everything of the account that was signed in.
    fn forget(&mut self) {
        *self = Self {
            changes: self.changes,
            epoch: self.epoch + 1,
            ..Self::default()
        };
    }

    /// Whether the page left something that goes when it is left.
    fn shows(&self) -> bool {
        self.page != Page::Due || self.photo.is_some() || self.said.is_some()
    }

    /// Whether there is anything of an account here.
    fn holds(&self) -> bool {
        self.page != Page::Due || self.own.is_some() || self.photo.is_some()
    }

    fn reply(&self) -> Option<(u64, Reply)> {
        self.receive.lock().ok()?.try_recv().ok()
    }

    /// Runs `work` off the main thread.
    fn aside(&mut self, what: Work, work: impl FnOnce() -> Reply + Send + 'static) {
        self.work = Some(what);
        self.about = Row::Picture;
        self.said = None;
        let (send, epoch) = (self.send.clone(), self.epoch);
        blocking::unblock(move || {
            let _ = send.send((epoch, work()));
        })
        .detach();
    }

    fn read_file(&mut self, bytes: Vec<u8>) {
        self.aside(Work::Reading, move || Reply::Picture(photo::read(&bytes)));
    }
}

/// Puts a question to the account worker: whether it took it.
fn submit(
    state: &LobbyState,
    question: impl FnOnce(&mut Account) -> Reply + Send + 'static,
) -> bool {
    let (send, epoch) = (state.account.send.clone(), state.account.epoch);
    state.central_handle().is_some_and(|handle| {
        handle.submit(move |account| {
            let _ = send.send((epoch, question(account)));
        })
    })
}

/// Asks for something the player pressed, and says so when it cannot.
fn ask(
    state: &mut LobbyState,
    (what, about): (Work, Row),
    question: impl FnOnce(&mut Account) -> Reply + Send + 'static,
) {
    state.account.about = about;
    if submit(state, question) {
        state.account.work = Some(what);
        state.account.said = None;
    } else {
        say(state, Phrase::AccountSilent, true);
    }
}

fn say(state: &mut LobbyState, phrase: Phrase, wrong: bool) {
    state.account.said = Some((phrase.text(state.lobby.lang()).to_owned(), wrong));
}

/// The sentence for a refusal that is no answer to the question itself.
const fn trouble(error: Error) -> Phrase {
    match error {
        Error::Busy => Phrase::PictureTooOften,
        _ => Phrase::AccountSilent,
    }
}

/// Carries out a press on the page.
pub(super) fn press(press: AccountPress, state: &mut LobbyState) {
    if state.account.work.is_some() {
        return;
    }
    match press {
        AccountPress::Open(_) => {}
        AccountPress::Retry => {
            state.account.page = Page::Due;
            state.account.said = None;
        }
        AccountPress::Choose if !filepick::AVAILABLE || !state.account.takes_pictures() => {
            AccountPress::Open(Site::Profile).handle(state);
        }
        AccountPress::Choose => {
            let title = Phrase::RowPicture.text(state.lobby.lang());
            state.account.about = Row::Picture;
            state.account.said = None;
            state.files.ask(Kind::Picture, title);
        }
        AccountPress::Turn => {
            if let Some(photo) = &state.account.photo {
                let pixels = Arc::clone(&photo.pixels);
                state.account.aside(Work::Turning, move || {
                    Reply::Turned(image::imageops::rotate90(&*pixels))
                });
            }
        }
        AccountPress::Save => {
            if let Some(photo) = &state.account.photo {
                let (pixels, crop) = (Arc::clone(&photo.pixels), photo.crop);
                ask(state, (Work::Sending, Row::Picture), move |account| {
                    let Ok(png) = photo::cut(&pixels, &crop) else {
                        return Reply::Sent(Ok(Sent::Refused), None);
                    };
                    let sent = account.send_picture(&png);
                    let square = photo::read(&png).ok();
                    Reply::Sent(sent, square)
                });
            }
        }
        AccountPress::Cancel => {
            state.account.photo = None;
            state.account.said = None;
        }
        AccountPress::Remove => {
            state.confirmation = Some(crate::lobby::confirm::Destructive::RemovePicture);
        }
        AccountPress::PublicPage(shown) => {
            ask(state, (Work::Asking, Row::PublicProfile), move |account| {
                Reply::Changed(account.show_public_page(shown))
            });
        }
        AccountPress::EndWebsite => ask(state, (Work::Asking, Row::SignedIn), |account| {
            Reply::Changed(account.end_browser_session())
        }),
        AccountPress::EndBrowser(id) => ask(state, (Work::Asking, Row::SignedIn), move |account| {
            Reply::Changed(account.end_play_session(id))
        }),
        AccountPress::Export => ask(state, (Work::Asking, Row::DataExport), |account| {
            Reply::Exported(account.export_file().map(|text| keep(&text)))
        }),
    }
}

/// Removes the picture, once the player said yes.
pub(crate) fn remove_picture(state: &mut LobbyState) {
    ask(state, (Work::Asking, Row::Picture), |account| {
        Reply::Removed(account.remove_picture())
    });
}

/// Saves the download where this system keeps downloads.
fn keep(text: &str) -> Result<String, String> {
    use baylee_client_core::userdirs::{Kind, Os, real_env, user_dir};
    let dir = user_dir(Kind::Downloads, Os::current(), &real_env).ok_or("no downloads folder")?;
    baylee_client_core::deckbuilder::transfer::save_to(&dir, "baylee-account.json", text)
        .map(|path| path.display().to_string())
        .map_err(|error| error.to_string())
}

/// Whether the page is on the screen.
fn seen(state: &LobbyState) -> bool {
    state.central_ready()
        && state.settings_open()
        && state.settings_section() == Section::Account
        && state.settings_query().is_empty()
}

/// Reads the page when it is opened, takes the files and the answers.
fn tend(
    mut state: ResMut<LobbyState>,
    images: Option<ResMut<Assets<Image>>>,
    portraits: Option<ResMut<crate::shellkit::avatar::Portraits>>,
    mut drops: MessageReader<bevy::window::FileDragAndDrop>,
) {
    // Headless there is nothing to show a picture on.
    let (Some(mut images), Some(mut portraits)) = (images, portraits) else {
        drops.clear();
        return;
    };
    if !state.central_ready() {
        drops.clear();
        if state.account.holds() {
            state.account.forget();
        }
        return;
    }
    let here = seen(&state);
    if here && state.account.page == Page::Due {
        let asked = submit(&state, |account| Reply::Page(Box::new(account.own())));
        state.account.page = if asked { Page::Asked } else { Page::Silent };
    } else if !here && state.account.page != Page::Asked && state.account.shows() {
        // Left: what was read stands until it is read again, the picture
        // being cut and its memory go.
        let account = &mut state.account;
        account.page = Page::Due;
        account.photo = None;
        account.said = None;
    }
    for drop in drops.read() {
        if let bevy::window::FileDragAndDrop::DroppedFile { path_buf, .. } = drop
            && here
            && state.account.work.is_none()
            && state.confirmation.is_none()
            && state.account.takes_pictures()
        {
            // Opening and reading it is off the main thread as well.
            let path = path_buf.clone();
            state.account.aside(Work::Reading, move || {
                match filepick::read(&path, Kind::Picture.most()) {
                    Answer::Chosen(bytes) => Reply::Picture(photo::read(&bytes)),
                    Answer::TooLarge => Reply::Picture(Err(Trouble::Bytes)),
                    _ => Reply::Picture(Err(Trouble::NoPicture)),
                }
            });
        }
    }
    if state.files.answered(Kind::Picture)
        && let Some(answer) = state.files.take(Kind::Picture)
        && here
    {
        match answer {
            Answer::Chosen(bytes) => state.account.read_file(bytes),
            Answer::TooLarge => say(&mut state, Phrase::PictureTooLarge, true),
            Answer::Unreadable => say(&mut state, Phrase::PictureNoPicture, true),
            Answer::NoDialog => say(&mut state, Phrase::PictureNoDialog, true),
            Answer::Nothing => {}
        }
    }
    while let Some((epoch, reply)) = state.account.reply() {
        if epoch == state.account.epoch {
            answer(&mut state, reply, &mut images, &mut portraits);
        }
    }
}

fn answer(
    state: &mut LobbyState,
    reply: Reply,
    images: &mut Assets<Image>,
    portraits: &mut crate::shellkit::avatar::Portraits,
) {
    if let Reply::Page(read) = reply {
        match *read {
            Ok(own) => {
                state.account.own = Some(own);
                state.account.page = Page::Read;
            }
            Err(_) => state.account.page = Page::Silent,
        }
        return;
    }
    state.account.work = None;
    let own_handle = crate::lobby::header::own_handle(state).map(str::to_owned);
    match reply {
        Reply::Page(_) => {}
        Reply::Picture(Ok(pixels)) => {
            let crop = Crop::new(pixels.width(), pixels.height());
            state.account.photo = Some(Photo::new(pixels, crop, images));
        }
        Reply::Turned(pixels) => {
            if let Some(crop) = state
                .account
                .photo
                .as_ref()
                .map(|photo| photo.crop.turned())
            {
                state.account.photo = Some(Photo::new(pixels, crop, images));
            }
        }
        Reply::Picture(Err(why)) => {
            let phrase = match why {
                Trouble::NoPicture => Phrase::PictureNoPicture,
                Trouble::Sides => Phrase::PictureSides,
                Trouble::Bytes => Phrase::PictureTooLarge,
            };
            say(state, phrase, true);
        }
        Reply::Sent(Ok(Sent::Stored), square) => {
            state.account.photo = None;
            state.account.page = Page::Due;
            say(state, Phrase::PictureSaved, false);
            // The player's own discs show it at once; the lookup, told that
            // it is out of date, brings what the others get.
            if let (Some(handle), Some(square)) = (own_handle, square) {
                portraits.set(&handle, images.add(shown(&square)));
            }
            state.account.changes += 1;
        }
        Reply::Sent(Ok(Sent::Blocked), _) => {
            state.account.photo = None;
            state.account.page = Page::Due;
            say(state, Phrase::PictureBlocked, true);
        }
        Reply::Sent(Ok(Sent::Refused), _) => say(state, Phrase::PictureNoPicture, true),
        Reply::Removed(Ok(())) => {
            state.account.page = Page::Due;
            say(state, Phrase::PictureRemoved, false);
            if let Some((_, tag)) = own_handle.as_deref().and_then(|h| h.rsplit_once('#')) {
                portraits.forget(tag);
            }
            state.account.changes += 1;
        }
        Reply::Changed(Ok(())) => state.account.page = Page::Due,
        Reply::Exported(Ok(Ok(path))) => {
            let said = Phrase::ExportSaved.fill(state.lobby.lang(), &[&path]);
            state.account.said = Some((said, false));
        }
        Reply::Exported(Ok(Err(_))) => say(state, Phrase::ExportFailed, true),
        Reply::Exported(Err(Error::Rejected)) => say(state, Phrase::ExportSignIn, true),
        Reply::Sent(Err(error), _)
        | Reply::Removed(Err(error))
        | Reply::Changed(Err(error))
        | Reply::Exported(Err(error)) => {
            // What is drawn may no longer be so.
            state.account.page = Page::Due;
            say(state, trouble(error), true);
        }
    }
}

/// The pixels as a texture.
fn shown(pixels: &RgbaImage) -> Image {
    Image::new(
        Extent3d {
            width: pixels.width(),
            height: pixels.height(),
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels.as_raw().clone(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// A node that shows the square being cut: the large one it is dragged in,
/// and the small round ones beside it.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct CropView;

/// The zoom, as a slider of 0 to 100.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct ZoomSlider;

impl ZoomSlider {
    /// The slider's value for a zoom: every step is the same factor.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0 to 100
    pub(crate) fn value(zoom: f32) -> u8 {
        (zoom.max(1.0).ln() / MAX_ZOOM.ln() * 100.0)
            .round()
            .clamp(0.0, 100.0) as u8
    }

    /// The zoom at a slider's value.
    pub(crate) fn zoom(value: u8) -> f32 {
        MAX_ZOOM.powf(f32::from(value) / 100.0)
    }
}

/// The part of the picture a [`CropView`] shows.
pub(crate) fn cut_out(crop: &Crop) -> Rect {
    let (x, y) = crop.corner();
    Rect::new(x, y, x + crop.side(), y + crop.side())
}

/// Lets the player drag the picture under the square.
pub(crate) fn start_dragging(commands: &mut Commands, view: Entity) {
    commands.entity(view).observe(
        |drag: On<PointerDrag>,
         ui: Option<Res<UiScale>>,
         nodes: Query<&ComputedNode>,
         mut state: ResMut<LobbyState>| {
            let Ok(node) = nodes.get(drag.entity) else {
                return;
            };
            let side = node.size().x * node.inverse_scale_factor();
            let scale = ui.as_deref().map_or(1.0, |ui| ui.0);
            // The page is not built again for it: `follow_crop` moves the
            // picture in the nodes that are there.
            if let Some(photo) = &mut state.bypass_change_detection().account.photo
                && side > 0.0
            {
                let by = drag.delta / scale / side;
                photo.crop.drag(by.x, by.y);
            }
        },
    );
}

/// Shows the square as it is dragged and zoomed.
fn follow_crop(
    mut state: ResMut<LobbyState>,
    sliders: Query<
        (Ref<crate::shellkit::controls::Slider>, &ZoomSlider),
        Changed<crate::shellkit::controls::Slider>,
    >,
    mut views: Query<&mut ImageNode, With<CropView>>,
) {
    let Some(photo) = &mut state.bypass_change_detection().account.photo else {
        return;
    };
    for (slider, _) in &sliders {
        // A slider that was only just drawn says what the crop said.
        if slider.is_changed_after(slider.added()) {
            photo.crop.set_zoom(ZoomSlider::zoom(slider.value));
        }
    }
    let rect = cut_out(&photo.crop);
    for mut view in &mut views {
        if view.rect != Some(rect) {
            view.rect = Some(rect);
        }
    }
}

pub(super) fn install(app: &mut App) {
    app.add_message::<bevy::window::FileDragAndDrop>()
        .add_systems(Update, (tend, follow_crop).chain());
}

/// A made-up account for pictures of the page (dev-control's `/shell`
/// `account_page`): with everything a Central answers, or with what one
/// from before 22.12.2026 did.
#[cfg(feature = "dev-control")]
pub(crate) fn show_sample(state: &mut LobbyState, which: Option<&str>) -> Option<String> {
    use baylee_account::email::EmailState;
    use baylee_account::owner::{PlaySession, SessionInfo, SessionKind};
    use baylee_account::{OwnPicture, SignedIn};

    let everything = match which? {
        "all" => true,
        "website" => false,
        _ => return None,
    };
    let began = 1_798_000_000;
    let session = |kind| SessionInfo {
        current: kind == SessionKind::Native,
        kind,
        signed_in_at: began,
        expires_at: began + 86_400,
        gateways: Vec::new(),
    };
    let mut own = Own {
        email: Some(EmailState {
            mail: true,
            address: Some("robin@example.org".to_owned()),
            confirmed_at: Some(began),
            pending: None,
            pending_until: None,
        }),
        ..Own::default()
    };
    if everything {
        own.picture = Some(OwnPicture {
            picture: None,
            notice: None,
            block: None,
        });
        own.public_page = Some(true);
        own.signed_in = Some(SignedIn {
            sessions: vec![session(SessionKind::Native), session(SessionKind::Browser)],
            plays: vec![PlaySession {
                id: [1; 16],
                origin: "https://play.example.org".to_owned(),
                name: "Example gateway".to_owned(),
                official: false,
                started_at: began,
                expires_at: began + 86_400,
                ends_at: began + 86_400,
            }],
        });
    }
    state.account.own = Some(own);
    state.account.page = Page::Read;
    Some(format!("\"account_page\":{everything}"))
}
