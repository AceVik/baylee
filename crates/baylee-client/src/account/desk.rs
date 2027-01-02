//! What the account page stands on: one read of the account when the page is
//! opened and after every change, the picture being cut, and one request at
//! a time on the account worker. A file is decoded, turned and encoded off
//! the main thread, so no frame waits for a large photo.
//!
//! Every question gets a reply, also from a decoder that panicked and a
//! worker that is gone ([`Owed`]), so nothing waits for ever. What was read
//! before stands only while it is read again: after a change that nobody
//! confirmed, and after a read that failed, it is not shown as current.

pub(crate) mod photo;

use super::{AccountPress, Site};
use crate::filepick::{self, Answer, Kind};
use crate::lobby::LobbyState;
use baylee_account::owner::SessionKind;
use baylee_account::{Error, Own, Part, PictureRefusal, Sent, clerk::Clerk};
use baylee_client_core::i18n::Phrase;
use baylee_client_core::lobby::Field;
use baylee_client_core::picture::{Crop, MAX_ZOOM};
use baylee_client_core::settings_map::{Row, Section};
use bevy::asset::RenderAssetUsages;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use image::RgbaImage;
use photo::Trouble;
use std::sync::{Arc, Mutex, mpsc};

/// Whether this build can have a session at Central of its own.
pub(crate) const SESSIONS: bool = true;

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
    /// Nothing was told, and why.
    Silent(Phrase),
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

/// Why something was not done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The sign-in has ended.
    Ended,
    /// What Central said, or that it said nothing.
    By(Error),
}

impl Refusal {
    /// `Rejected` is Central's answer to what it does not allow and to a
    /// session that has ended; only asking tells them apart.
    async fn of(account: &mut Clerk, error: Error) -> Self {
        if error == Error::Rejected && account.check_active().await == Err(Error::Rejected) {
            Self::Ended
        } else {
            Self::By(error)
        }
    }

    const fn words(self) -> Phrase {
        match self {
            Self::Ended => Phrase::RefusalSessionEnded,
            Self::By(error) => words(error),
        }
    }
}

/// The sentence for what Central said in place of an answer.
pub(crate) const fn words(error: Error) -> Phrase {
    match error {
        Error::Unavailable => Phrase::AccountSilent,
        Error::Busy => Phrase::AccountTooOften,
        Error::TermsRequired => Phrase::AccountTerms,
        Error::UpdateRequired => Phrase::RefusalUpdateRequired,
        Error::Rejected | Error::Conflict => Phrase::AccountRefused,
    }
}

/// The sentence for a picture that Central looked at and did not take.
const fn refused(why: PictureRefusal) -> Phrase {
    match why {
        PictureRefusal::Unsupported | PictureRefusal::WrongType | PictureRefusal::Malformed => {
            Phrase::PictureUnread
        }
        PictureRefusal::TooLarge | PictureRefusal::TooManyPixels => Phrase::PictureHeavy,
        PictureRefusal::TooSmall => Phrase::PictureSmall,
        PictureRefusal::Failed => Phrase::PictureNotStored,
    }
}

/// What a press changes at Central.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Change {
    /// The display name, once.
    Name(String),
    /// Whether the public page is shown.
    PublicPage(bool),
    /// No picture any more.
    NoPicture,
    /// Signed out on the website.
    Website,
    /// Signed out in one browser.
    Browser([u8; 16]),
    /// Signed out everywhere but here.
    Others,
}

impl Change {
    /// The row it is about.
    const fn row(&self) -> Row {
        match self {
            Self::Name(_) => Row::DisplayName,
            Self::PublicPage(_) => Row::PublicProfile,
            Self::NoPicture => Row::Picture,
            Self::Website | Self::Browser(_) | Self::Others => Row::SignedIn,
        }
    }

    async fn ask(&self, account: &mut Clerk) -> Result<(), Error> {
        match self {
            Self::Name(name) => account.set_display_name(name.clone()).await,
            Self::PublicPage(shown) => account.show_public_page(*shown).await,
            Self::NoPicture => account.remove_picture().await,
            Self::Website => account.end_browser_session().await,
            Self::Browser(id) => account.end_play_session(*id).await,
            Self::Others => account.end_others().await,
        }
    }

    /// Central did it: what was read before is brought up to it at once.
    fn done(&self, own: &mut Own) {
        match self {
            Self::Name(name) => {
                if let Some(summary) = own.summary.told_mut() {
                    summary.display_name = Some(name.clone());
                }
            }
            Self::PublicPage(shown) => own.public_page = Part::Told(*shown),
            Self::NoPicture => {
                if let Some(mine) = own.picture.told_mut() {
                    mine.picture = None;
                }
            }
            Self::Website | Self::Browser(_) | Self::Others => {
                let Some(signed_in) = own.signed_in.told_mut() else {
                    return;
                };
                signed_in.sessions.retain(|session| {
                    session.current
                        || match self {
                            Self::Website => session.kind != SessionKind::Browser,
                            Self::Others => false,
                            _ => true,
                        }
                });
                signed_in.plays.retain(|play| match self {
                    Self::Browser(id) => play.id != *id,
                    Self::Others => false,
                    _ => true,
                });
            }
        }
    }

    /// Whether it was done is not known: what was read before is not shown as
    /// current any more.
    fn unknown(&self, own: &mut Own) {
        let error = Error::Unavailable;
        match self {
            Self::Name(_) => own.summary = Part::Failed(error),
            Self::PublicPage(_) => own.public_page = Part::Failed(error),
            Self::NoPicture => own.picture = Part::Failed(error),
            Self::Website | Self::Browser(_) | Self::Others => {
                own.signed_in = Part::Failed(error);
            }
        }
    }
}

/// What the worker and the decoding threads bring back.
enum Reply {
    Page(Box<Result<Own, Error>>),
    Picture(Result<RgbaImage, Trouble>),
    Turned(RgbaImage),
    /// What became of the square that was sent, with its own pixels.
    Sent(Result<Sent, Refusal>, Option<RgbaImage>),
    Changed(Change, Result<(), Refusal>),
    Exported(Result<Result<String, String>, Refusal>),
}

/// Who waits for a reply: the sign-in it is for, and which visit to the page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Asker {
    epoch: u64,
    visit: u64,
}

/// A reply that comes in any case: work that ends without one (it panicked,
/// or nobody took it up) sends this one instead.
struct Owed {
    by: Asker,
    send: mpsc::Sender<(Asker, Reply)>,
    reply: Option<Reply>,
}

impl Owed {
    /// Sends `reply`, as this is dropped.
    fn pay(mut self, reply: Reply) {
        self.reply = Some(reply);
    }
}

impl Drop for Owed {
    fn drop(&mut self) {
        if let Some(reply) = self.reply.take() {
            let _ = self.send.send((self.by, reply));
        }
    }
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
    /// Whom the replies are for. One for another sign-in is dropped; one for
    /// an earlier visit changes what is known, and nothing on the page.
    asker: Asker,
    send: mpsc::Sender<(Asker, Reply)>,
    receive: Mutex<mpsc::Receiver<(Asker, Reply)>>,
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
            asker: Asker::default(),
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
            .and_then(|own| own.picture.told())
            .is_some_and(|picture| picture.block.is_none())
    }

    /// Whether the account has no display name yet and may choose one.
    pub(crate) fn chooses_name(&self) -> bool {
        self.own
            .as_ref()
            .and_then(|own| own.summary.told())
            .is_some_and(|summary| summary.display_name.is_none() && summary.tag.is_some())
    }

    /// How many sign-ins *Sign out everywhere else* ends: the website's and
    /// every browser's. Another client's is the website's to end.
    pub(crate) fn others(&self) -> usize {
        let signed_in = self.own.as_ref().and_then(|own| own.signed_in.told());
        signed_in.map_or(0, |signed_in| {
            let website = |session: &&baylee_account::owner::SessionInfo| {
                !session.current && session.kind == SessionKind::Browser
            };
            signed_in.sessions.iter().filter(website).count() + signed_in.plays.len()
        })
    }

    /// Forgets everything of the account that was signed in.
    fn forget(&mut self) {
        *self = Self {
            changes: self.changes,
            asker: Asker {
                epoch: self.asker.epoch + 1,
                visit: 0,
            },
            ..Self::default()
        };
    }

    /// The page was left: what was read stands until it is read again; the
    /// picture being cut and its memory go, and nothing is waited for.
    fn leave(&mut self) {
        self.asker.visit += 1;
        if self.page != Page::Asked {
            self.page = Page::Due;
        }
        self.photo = None;
        self.said = None;
        self.work = None;
    }

    /// Whether the page left something that goes when it is left.
    fn shows(&self) -> bool {
        !matches!(self.page, Page::Due | Page::Asked)
            || self.photo.is_some()
            || self.said.is_some()
            || self.work.is_some()
    }

    /// Whether there is anything of an account here.
    fn holds(&self) -> bool {
        self.page != Page::Due || self.own.is_some() || self.shows()
    }

    fn reply(&self) -> Option<(Asker, Reply)> {
        self.receive.lock().ok()?.try_recv().ok()
    }

    /// The reply to something asked now: `lost`, unless there is a better one.
    fn owed(&self, lost: Reply) -> Owed {
        Owed {
            by: self.asker,
            send: self.send.clone(),
            reply: Some(lost),
        }
    }

    /// Runs `work` off the main thread.
    fn aside(&mut self, what: Work, work: impl FnOnce() -> Reply + Send + 'static) {
        self.work = Some(what);
        self.about = Row::Picture;
        self.said = None;
        let owed = self.owed(Reply::Picture(Err(Trouble::NoPicture)));
        // PLATFORM(browser): one thread, which a small picture holds for a moment.
        #[cfg(not(target_arch = "wasm32"))]
        blocking::unblock(move || owed.pay(work())).detach();
        #[cfg(target_arch = "wasm32")]
        owed.pay(work());
    }

    fn read_file(&mut self, bytes: Vec<u8>) {
        self.aside(Work::Reading, move || Reply::Picture(photo::read(&bytes)));
    }
}

/// Puts a question to the account worker. `lost` is the reply when it does
/// not take it, or ends without answering.
fn submit(
    state: &LobbyState,
    lost: Reply,
    question: impl AsyncFnOnce(&mut Clerk) -> Reply + Send + 'static,
) {
    let owed = state.account.owed(lost);
    if let Some(handle) = state.central_handle() {
        handle.submit(async move |account| owed.pay(question(account).await));
    }
}

/// Asks for something the player pressed.
fn ask(
    state: &mut LobbyState,
    (what, about): (Work, Row),
    lost: Reply,
    question: impl AsyncFnOnce(&mut Clerk) -> Reply + Send + 'static,
) {
    state.account.about = about;
    state.account.work = Some(what);
    state.account.said = None;
    submit(state, lost, question);
}

/// What a question answers that nobody took up.
const LOST: Refusal = Refusal::By(Error::Unavailable);

/// Has Central change something.
fn change(state: &mut LobbyState, change: Change) {
    let lost = Reply::Changed(change.clone(), Err(LOST));
    ask(
        state,
        (Work::Asking, change.row()),
        lost,
        async move |account| {
            let done = match change.ask(account).await {
                Ok(()) => Ok(()),
                Err(error) => Err(Refusal::of(account, error).await),
            };
            Reply::Changed(change, done)
        },
    );
}

fn say(state: &mut LobbyState, phrase: Phrase, wrong: bool) {
    state.account.said = Some((phrase.text(state.lobby.lang()).to_owned(), wrong));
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
                let lost = Reply::Sent(Err(LOST), None);
                ask(
                    state,
                    (Work::Sending, Row::Picture),
                    lost,
                    async move |account| {
                        let png = match photo::cut(&pixels, &crop) {
                            Ok(png) => png,
                            Err(why) => return Reply::Picture(Err(why)),
                        };
                        let sent = match account.send_picture(png.clone()).await {
                            Ok(sent) => Ok(sent),
                            Err(error) => Err(Refusal::of(account, error).await),
                        };
                        let square = photo::read(&png).ok();
                        Reply::Sent(sent, square)
                    },
                );
            }
        }
        AccountPress::Cancel => {
            state.account.photo = None;
            state.account.said = None;
        }
        AccountPress::Remove => {
            state.confirmation = Some(crate::lobby::confirm::Destructive::RemovePicture);
        }
        AccountPress::TakeName => {
            let name = state.lobby.field(Field::OwnName).trim().to_owned();
            state.account.about = Row::DisplayName;
            if baylee_account::profile::choosable(&name) {
                state.account.said = None;
                state.confirmation = Some(crate::lobby::confirm::Destructive::TakeName(name));
            } else {
                say(state, Phrase::NameRefused, true);
            }
        }
        AccountPress::PublicPage(shown) => change(state, Change::PublicPage(shown)),
        AccountPress::EndWebsite => change(state, Change::Website),
        AccountPress::EndBrowser(id) => change(state, Change::Browser(id)),
        AccountPress::EndOthers => {
            let many = state.account.others();
            state.confirmation = Some(crate::lobby::confirm::Destructive::SignOutOthers(many));
        }
        AccountPress::Export => {
            let lost = Reply::Exported(Err(LOST));
            ask(
                state,
                (Work::Asking, Row::DataExport),
                lost,
                async |account| {
                    Reply::Exported(match account.export_file().await {
                        Ok(text) => Ok(downloads().and_then(|dir| keep(&dir, &text))),
                        Err(error) => Err(Refusal::of(account, error).await),
                    })
                },
            );
        }
    }
}

/// Removes the picture, once the player said yes.
pub(crate) fn remove_picture(state: &mut LobbyState) {
    confirmed(state, Change::NoPicture);
}

/// Signs out everywhere but here, once the player said yes.
pub(crate) fn sign_out_others(state: &mut LobbyState) {
    confirmed(state, Change::Others);
}

/// Takes the display name, once the player said yes.
pub(crate) fn take_name(state: &mut LobbyState, name: String) {
    confirmed(state, Change::Name(name));
}

/// What the player said yes to, unless something else is under way by now.
fn confirmed(state: &mut LobbyState, what: Change) {
    if state.account.work.is_none() {
        change(state, what);
    }
}

/// Where this system keeps downloads.
fn downloads() -> Result<std::path::PathBuf, String> {
    use baylee_client_core::userdirs::{Kind, Os, real_env, user_dir};
    user_dir(Kind::Downloads, Os::current(), &real_env).ok_or_else(|| "no downloads folder".into())
}

/// Saves the download into `dir`, for the player's eyes only.
fn keep(dir: &std::path::Path, text: &str) -> Result<String, String> {
    baylee_client_core::deckbuilder::transfer::save_private(dir, "baylee-account.json", text)
        .map(|path| path.display().to_string())
        .map_err(|error| error.to_string())
}

/// Whether the page is open. A search in the settings lies over it for a
/// while and does not leave it.
fn open(state: &LobbyState) -> bool {
    state.central_ready() && state.settings_open() && state.settings_section() == Section::Account
}

/// Whether the page is on the screen.
fn seen(state: &LobbyState) -> bool {
    open(state) && state.settings_query().is_empty()
}

/// Whether a picture may be taken up now: nothing is under way, no question
/// is open, and Central takes one.
fn free(state: &LobbyState) -> bool {
    seen(state)
        && state.account.work.is_none()
        && state.confirmation.is_none()
        && state.account.takes_pictures()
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
    if state.files.awaits(Kind::Picture) && !open(&state) {
        state.bypass_change_detection().files.leave(Kind::Picture);
    }
    let here = seen(&state);
    if state.lobby.focus() == Field::OwnName
        && !state.lobby.caret_parked()
        && !(here && state.account.chooses_name())
    {
        // Its box is not drawn: nothing is typed into it.
        state.lobby.park_caret();
    }
    if !state.central_ready() {
        drops.clear();
        if state.account.holds() {
            state.account.forget();
            state.lobby.set_field(Field::OwnName, "");
        }
        return;
    }
    if here && state.account.page == Page::Due {
        state.account.page = Page::Asked;
        let lost = Reply::Page(Box::new(Err(Error::Unavailable)));
        submit(&state, lost, async |account| {
            Reply::Page(Box::new(account.own().await))
        });
    } else if !open(&state) && state.account.shows() {
        state.account.leave();
    }
    for drop in drops.read() {
        if let bevy::window::FileDragAndDrop::DroppedFile { path_buf, .. } = drop
            && free(&state)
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
        && free(&state)
    {
        match answer {
            Answer::Chosen(bytes) => state.account.read_file(bytes),
            Answer::TooLarge => say(&mut state, Phrase::PictureTooLarge, true),
            Answer::Unreadable | Answer::Video(_) => {
                say(&mut state, Phrase::PictureNoPicture, true);
            }
            Answer::NoDialog => say(&mut state, Phrase::PictureNoDialog, true),
            Answer::Nothing => {}
        }
    }
    while let Some((by, reply)) = state.account.reply() {
        if by.epoch != state.account.asker.epoch {
            continue;
        }
        if by == state.account.asker && !matches!(reply, Reply::Page(_)) {
            state.account.work = None;
            if let Some((phrase, wrong)) = on_the_page(&mut state, &reply) {
                say(&mut state, phrase, wrong);
            }
            let cut = match reply {
                Reply::Picture(Ok(pixels)) => {
                    let crop = Crop::new(pixels.width(), pixels.height());
                    Some((pixels, crop))
                }
                Reply::Turned(pixels) => {
                    let photo = state.account.photo.as_ref();
                    photo.map(|photo| (pixels, photo.crop.turned()))
                }
                reply => {
                    answer(&mut state, reply, &mut images, &mut portraits);
                    None
                }
            };
            if let Some((pixels, crop)) = cut {
                state.account.photo = Some(Photo::new(pixels, crop, &mut images));
            }
        } else {
            answer(&mut state, reply, &mut images, &mut portraits);
        }
    }
}

/// The sentence for a reply on the page it was asked from; a visit that has
/// ended has no page any more. A square that was sent is put away.
fn on_the_page(state: &mut LobbyState, reply: &Reply) -> Option<(Phrase, bool)> {
    let said = match reply {
        Reply::Page(_) | Reply::Picture(Ok(_)) | Reply::Turned(_) => return None,
        Reply::Picture(Err(why)) => match why {
            Trouble::NoPicture => Phrase::PictureNoPicture,
            Trouble::Sides => Phrase::PictureSides,
            Trouble::Bytes => Phrase::PictureTooLarge,
        },
        Reply::Sent(Ok(Sent::Stored), _) => {
            state.account.photo = None;
            return Some((Phrase::PictureSaved, false));
        }
        Reply::Sent(Ok(Sent::Blocked) | Err(Refusal::By(Error::Conflict)), _) => {
            state.account.photo = None;
            Phrase::PictureBlocked
        }
        Reply::Sent(Ok(Sent::Refused(why)), _) => refused(*why),
        Reply::Sent(Err(Refusal::By(Error::Busy)), _) => Phrase::PictureTooOften,
        Reply::Changed(change, Ok(())) => {
            return (*change == Change::NoPicture).then_some((Phrase::PictureRemoved, false));
        }
        Reply::Changed(Change::Name(_), Err(Refusal::By(Error::Rejected))) => Phrase::NameRefused,
        // Chosen meanwhile, on the website; the next read shows it.
        Reply::Changed(Change::Name(_), Err(Refusal::By(Error::Conflict))) => Phrase::NameChosen,
        Reply::Exported(Ok(Ok(path))) => {
            let said = Phrase::ExportSaved.fill(state.lobby.lang(), &[path]);
            state.account.said = Some((said, false));
            return None;
        }
        Reply::Exported(Ok(Err(_))) => Phrase::ExportFailed,
        Reply::Exported(Err(Refusal::By(Error::Rejected))) => Phrase::ExportSignIn,
        Reply::Sent(Err(why), _) | Reply::Changed(_, Err(why)) | Reply::Exported(Err(why)) => {
            why.words()
        }
    };
    Some((said, true))
}

/// What a reply says of the account, wherever the player is by now.
fn answer(
    state: &mut LobbyState,
    reply: Reply,
    images: &mut Assets<Image>,
    portraits: &mut crate::shellkit::avatar::Portraits,
) {
    match reply {
        Reply::Page(read) => match *read {
            Ok(mut own) => {
                tidy(&mut own);
                state.account.page = Page::Read;
                know(state, own);
            }
            Err(error) => {
                // What was read before may be so no longer.
                state.account.own = None;
                state.account.page = Page::Silent(match error {
                    // `Account::own` says it of an ended session alone.
                    Error::Rejected => Phrase::RefusalSessionEnded,
                    error => words(error),
                });
            }
        },
        Reply::Picture(_) | Reply::Turned(_) | Reply::Exported(_) => {}
        Reply::Sent(sent, square) => {
            state.account.page = Page::Due;
            match sent {
                Ok(Sent::Stored) => {
                    // The player's own discs show it at once; the lookup, told
                    // that it is out of date, brings what the others get.
                    let handle = crate::lobby::header::own_handle(state).map(str::to_owned);
                    if let (Some(handle), Some(square)) = (handle, square) {
                        portraits.set(&handle, images.add(shown(&square)));
                    }
                    state.account.changes += 1;
                }
                Err(LOST) => {
                    if let Some(own) = &mut state.account.own {
                        Change::NoPicture.unknown(own);
                    }
                }
                Ok(Sent::Blocked | Sent::Refused(_)) | Err(_) => {}
            }
        }
        Reply::Changed(change, done) => {
            state.account.page = Page::Due;
            if done.is_ok() {
                if change == Change::NoPicture {
                    let handle = crate::lobby::header::own_handle(state).map(str::to_owned);
                    if let Some((_, tag)) = handle.as_deref().and_then(|h| h.rsplit_once('#')) {
                        portraits.forget(tag);
                    }
                    state.account.changes += 1;
                }
                if matches!(change, Change::Name(_)) {
                    state.lobby.set_field(Field::OwnName, "");
                }
                if let Some(mut own) = state.account.own.take() {
                    change.done(&mut own);
                    know(state, own);
                }
            } else if let Some(own) = &mut state.account.own
                && (done == Err(LOST) || change == Change::Others)
            {
                // Of several sessions some may have ended.
                change.unknown(own);
            }
        }
    }
}

/// Keeps what Central told, and the name everybody knows the player by.
fn know(state: &mut LobbyState, own: Own) {
    if let Some(handle) = own.handle()
        && let Some(central) = &mut state.central
        && central.profile_handle.as_deref() != Some(&*handle)
    {
        central.profile_handle = Some(handle);
    }
    state.account.own = Some(own);
}

/// The most browsers Central lists.
const PLAYS: usize = 100;

/// What others wrote becomes one plain line each, and a list no longer than
/// Central makes it.
fn tidy(own: &mut Own) {
    use baylee_client_core::social::doing::plain;
    const NAME: usize = 80;
    // The longest an administrator writes.
    const NOTE: usize = 500;
    if let Some(summary) = own.summary.told_mut() {
        summary.username = plain(&summary.username, NAME);
        summary.display_name = summary
            .display_name
            .take()
            .map(|name| plain(&name, NAME))
            .filter(|name| !name.is_empty());
    }
    if let Some(notice) = own.picture.told_mut().and_then(|own| own.notice.as_mut()) {
        let note = notice.note.take().map(|note| plain(&note, NOTE));
        notice.note = note.filter(|note| !note.is_empty());
    }
    if let Some(email) = own.email.told_mut() {
        for address in [&mut email.address, &mut email.pending] {
            *address = address.take().map(|address| plain(&address, 254));
        }
    }
    if let Some(signed_in) = own.signed_in.told_mut() {
        // At most one of each kind, this one first.
        signed_in.sessions.sort_by_key(|session| !session.current);
        signed_in.sessions.truncate(2);
        signed_in.plays.truncate(PLAYS);
        for play in &mut signed_in.plays {
            play.name = plain(&play.name, NAME);
            if play.name.is_empty() {
                play.name = plain(&play.origin, NAME);
            }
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

/// The arrows move the picture under the focused square, as dragging does;
/// Shift ten times as far, as on a slider.
fn crop_keys(
    mut keys: MessageReader<KeyboardInput>,
    codes: Option<Res<ButtonInput<KeyCode>>>,
    focus: Option<Res<InputFocus>>,
    squares: Query<(), (With<CropView>, With<crate::shellkit::focus::Stop>)>,
    mut state: ResMut<LobbyState>,
) {
    const STEP: f32 = 0.02;
    let here = focus.and_then(|focus| focus.get());
    if !here.is_some_and(|at| squares.contains(at)) {
        keys.clear();
        return;
    }
    let far =
        codes.is_some_and(|codes| codes.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]));
    let step = if far { STEP * 10.0 } else { STEP };
    for key in keys.read() {
        let (dx, dy) = match key.logical_key {
            _ if key.state != ButtonState::Pressed => continue,
            Key::ArrowLeft => (-step, 0.0),
            Key::ArrowRight => (step, 0.0),
            Key::ArrowUp => (0.0, -step),
            Key::ArrowDown => (0.0, step),
            _ => continue,
        };
        if let Some(photo) = &mut state.bypass_change_detection().account.photo {
            photo.crop.drag(dx, dy);
        }
    }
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
        .add_systems(Update, (tend, crop_keys, follow_crop).chain());
}

/// A made-up account for pictures (dev-control's `/shell`): signed in at
/// Central (`central_lobby`), and what its page read (`account_page`): with everything a Central answers (`all`), before it has
/// a display name (`unnamed`), with parts that got no answer (`silent`), or
/// with what a Central from before 22.12.2026 did (`website`).
#[cfg(feature = "dev-control")]
pub(crate) fn show_sample(
    state: &mut LobbyState,
    sign_in: bool,
    which: Option<&str>,
) -> Vec<String> {
    use baylee_account::email::EmailState;
    use baylee_account::owner::{PlaySession, SessionInfo};
    use baylee_account::{AccountSummary, OwnPicture, SignedIn};

    let mut said = Vec::new();
    if sign_in {
        crate::lobby::central::demo_central_lobby(state);
        said.push("\"central_lobby\":true".to_owned());
    }
    let known = ["all", "unnamed", "silent", "website"];
    let Some(which) = which.filter(|which| known.contains(which)) else {
        return said;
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
        email: Part::Told(EmailState {
            mail: true,
            address: Some("robin@example.org".to_owned()),
            confirmed_at: Some(began),
            pending: None,
            pending_until: None,
        }),
        ..Own::default()
    };
    if which != "website" {
        own.summary = Part::Told(AccountSummary {
            username: "robin".to_owned(),
            display_name: (which != "unnamed").then(|| "Robin".to_owned()),
            tag: Some(0x12af),
            recovery: true,
            signed_in_at: began,
        });
        own.picture = Part::Told(OwnPicture {
            picture: None,
            notice: None,
            block: None,
        });
        own.public_page = Part::Told(true);
        own.signed_in = Part::Told(SignedIn {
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
    if which == "silent" {
        own.public_page = Part::Failed(Error::Unavailable);
        own.signed_in = Part::Failed(Error::Unavailable);
    }
    // A made-up account answers nothing: what was asked of it says no more.
    state.account.asker.visit += 1;
    state.account.asker.epoch += 1;
    know(state, own);
    state.account.page = Page::Read;
    said.push(format!("\"account_page\":\"{which}\""));
    said
}

#[cfg(test)]
pub(super) mod tests;
