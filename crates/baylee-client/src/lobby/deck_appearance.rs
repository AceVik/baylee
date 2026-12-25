//! The private library's appearance picker. An earned reward can open this sheet
//! over the calendar or the owner can change either slot from the deck builder.
use super::{
    LobbyState,
    advent::{Book, LoadReward, RefreshInventory},
    central, deck_picker,
};
use crate::{
    shellkit::focus::{Activated, TabOrder},
    sound::tower::TowerSound,
    ui_button::Clicks,
};
use baylee_account::{
    Error,
    advent::{Id, Kind},
};
use bevy::prelude::*;
use std::sync::{
    Mutex,
    mpsc::{Receiver, TryRecvError},
};
use uuid::Uuid;
pub(super) mod banner;
mod draw;
mod picker;
#[cfg(test)]
mod tests;
mod worker;
use worker::{Deck, Job, Reply};

pub(crate) const ORDER: TabOrder = TabOrder {
    name: "deck-appearance",
    stops: &[
        "close", "sleeve", "mat", "banner", "position", "zoom", "default", "format", "sort",
        "item", "previous", "next", "undo", "back", "apply", "retry",
    ],
    modal: true,
};

#[derive(Message)]
pub(crate) struct EquipReward {
    pub item: Id,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
#[require(crate::ui_button::UiButton)]
pub(crate) struct OpenEditor;

/// Open the same picker directly on a concrete private shelf entry.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
#[require(crate::ui_button::UiButton)]
pub(super) struct OpenShelf(pub Uuid);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[require(crate::ui_button::UiButton)]
enum Action {
    Close,
    Back,
    Format,
    Sort,
    Deck(Uuid),
    Slot(Kind),
    Banner,
    Shift(i8, i8),
    Zoom,
    Select(Option<Id>),
    Undo,
    GallerySort(bool),
    Apply,
    Retry,
    RetryImage,
    Page(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Origin {
    Editor(Uuid),
    Shelf(Uuid),
    Reward(Id, Kind),
}

#[derive(Resource, Default)]
pub(crate) struct Page {
    origin: Option<Origin>,
    owner: Option<central::Handle>,
    decks: Vec<baylee_client_core::lobby::DeckSummary>,
    picker: deck_picker::State,
    format: Option<String>,
    deck: Option<Deck>,
    reading: Option<Uuid>,
    last_viewed: Option<Uuid>,
    kind: Option<Kind>,
    selected: Option<Id>,
    framing: Option<banner::Framing>,
    pending: Option<Mutex<Receiver<Result<Reply, Error>>>>,
    problem: Option<Error>,
    list_index: usize,
    // None follows the selected design across sorting and inventory refresh.
    gallery_index: Option<usize>,
    by_name: bool,
    drafts: Vec<(Kind, Option<Id>)>,
    banner_draft: Option<(banner::Framing, Option<Id>)>,
    saved: bool,
    escape_held: bool,
}

impl Page {
    #[cfg(feature = "dev-control")]
    pub(crate) fn dev_gallery(&mut self) {
        let look = baylee_account::advent::Equipment {
            sleeve: Some([2; 16]),
            playmat: Some([3; 16]),
        };
        self.dev_gallery_of("Wintersonne", look);
    }

    /// The same offline page over a deck of this name and look.
    #[cfg(feature = "dev-control")]
    pub(crate) fn dev_gallery_of(&mut self, name: &str, look: baylee_account::advent::Equipment) {
        let id = Uuid::now_v7();
        *self = Self {
            origin: Some(Origin::Editor(id)),
            reading: Some(id),
            kind: Some(Kind::Sleeve),
            selected: look.sleeve,
            deck: Some(Deck {
                id,
                name: name.into(),
                look,
            }),
            ..Self::default()
        };
    }

    #[cfg(feature = "dev-control")]
    fn fixture(&self, book: &Book) -> bool {
        self.owner.is_none() && self.editing() && book.dev_prize(2).is_some()
    }

    fn authorized(&self, book: &Book) -> bool {
        #[cfg(feature = "dev-control")]
        if self.fixture(book) {
            return true;
        }
        self.owner
            .as_ref()
            .is_some_and(|owner| book.belongs_to(owner))
    }

    fn remember(&mut self) {
        if let Some(frame) = self.framing {
            self.banner_draft = Some((frame, self.selected));
        } else if let Some(kind) = self.kind {
            self.drafts.retain(|(k, _)| *k != kind);
            if self
                .deck
                .as_ref()
                .is_some_and(|deck| worker::slot(deck.look, kind) != self.selected)
            {
                self.drafts.push((kind, self.selected));
            }
        }
    }

    fn undo(&mut self) {
        if self.framing.is_some() {
            self.reset_banner();
        } else if let (Some(deck), Some(kind)) = (&self.deck, self.kind) {
            self.selected = worker::slot(deck.look, kind);
        }
        self.saved = false;
        self.gallery_index = None;
    }

    fn switch(&mut self, kind: Kind) {
        self.remember();
        self.framing = None;
        self.kind = Some(kind);
        self.gallery_index = None;
        self.saved = false;
        self.problem = None;
        self.selected = self.drafts.iter().find(|(k, _)| *k == kind).map_or_else(
            || self.deck.as_ref().and_then(|d| worker::slot(d.look, kind)),
            |(_, id)| *id,
        );
    }

    fn editing(&self) -> bool {
        matches!(self.origin, Some(Origin::Editor(_) | Origin::Shelf(_)))
    }

    pub(crate) fn holds_keys(&self) -> bool {
        self.origin.is_some() || self.escape_held
    }
    fn request(&mut self, job: Job) {
        self.problem = None;
        self.saved = false;
        if let Some(owner) = &self.owner {
            match worker::submit(owner, job) {
                Ok(reply) => self.pending = Some(Mutex::new(reply)),
                Err(e) => self.problem = Some(e),
            }
        }
    }

    fn read(&mut self, id: Uuid) {
        self.reading = Some(id);
        self.deck = None;
        if self.editing() {
            self.gallery_index = None;
            self.drafts.clear();
            self.banner_draft = None;
            self.framing = None;
        }
        self.request(Job::Read(id));
    }

    fn apply(&mut self, book: &Book) {
        let (Some(deck), Some(kind)) = (&self.deck, self.kind) else {
            return;
        };
        let current = worker::slot(deck.look, kind);
        if current == self.selected {
            return;
        }
        let selected = self.selected.and_then(|id| {
            book.inventory()
                .iter()
                .find(|r| r.id == id && r.kind == kind)
                .map(|r| Box::new((id, r.asset)))
        });
        if selected.is_none() && self.selected.is_some() {
            return;
        }
        #[cfg(feature = "dev-control")]
        if self.fixture(book) {
            // The offline page has no account to ask: it keeps the choice.
            let chosen = self.selected;
            if let Some(deck) = &mut self.deck {
                self.saved = worker::replace(&mut deck.look, kind, current, chosen).is_ok();
            }
            return;
        }
        self.request(Job::Apply {
            deck: deck.id,
            kind,
            previous: current,
            selected,
        });
    }

    fn open(&mut self, owner: central::Handle, origin: Origin) {
        *self = Self {
            owner: Some(owner),
            origin: Some(origin),
            ..Self::default()
        };
        match origin {
            Origin::Editor(id) | Origin::Shelf(id) => self.read(id),
            Origin::Reward(id, kind) => {
                self.kind = Some(kind);
                self.selected = Some(id);
                self.request(Job::List);
            }
        }
    }

    fn loaded(&mut self, deck: Deck, saved: bool, images: &mut MessageWriter<LoadReward>) {
        let (kind, selected) = if let Some(Origin::Reward(id, kind)) = self.origin {
            (kind, Some(id))
        } else if self.framing.is_some() {
            (self.kind.unwrap_or(Kind::Playmat), self.selected)
        } else {
            let kind = self.kind.unwrap_or(Kind::Sleeve);
            (kind, worker::slot(deck.look, kind))
        };
        self.kind = Some(kind);
        self.selected = selected;
        self.deck = Some(deck);
        self.saved = saved;
        if let Some(id) = selected {
            images.write(LoadReward(id));
        }
    }
}

pub(crate) fn install(app: &mut App) {
    app.init_resource::<Page>()
        .add_message::<EquipReward>()
        .add_systems(
            Update,
            (
                open,
                act,
                poll,
                draw::render,
                draw::fill.before(crate::event_cosmetics::PaintPreviews),
            )
                .chain(),
        )
        .add_systems(PostUpdate, banner::paint.after(bevy::ui::UiSystems::Layout));
}

#[allow(clippy::too_many_arguments)] // Bevy provides keyboard, pointer, worker and inventory separately.
fn open(
    mut page: ResMut<Page>,
    lobby: Res<LobbyState>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    book: Res<Book>,
    mut requests: MessageReader<EquipReward>,
    mut clicks: Clicks<OpenEditor>,
    mut shelf_clicks: Clicks<OpenShelf>,
    mut keys: MessageReader<Activated>,
    openers: Query<&OpenEditor>,
    shelf_openers: Query<&OpenShelf>,
    mut refresh: MessageWriter<RefreshInventory>,
) {
    let reward = requests.read().last().map(|m| m.item);
    let mut editor = !clicks.read().is_empty();
    let mut shelf = shelf_clicks.read().last().map(|opening| opening.0);
    for key in keys.read().filter(|a| a.by_key) {
        editor |= openers.contains(key.entity);
        if let Ok(opening) = shelf_openers.get(key.entity) {
            shelf = Some(opening.0);
        }
    }
    if !editor && shelf.is_none() && reward.is_none() && page.origin.is_none() {
        return;
    }
    if phase
        .as_ref()
        .is_some_and(|s| *s.get() != crate::DuelPhase::Closed)
    {
        if page.origin.is_some() {
            *page = Page::default();
        }
        return;
    }
    #[cfg(feature = "dev-control")]
    if page.fixture(&book) && lobby.central_handle().is_none() {
        return;
    }
    if let Some(Origin::Editor(id)) = page.origin
        && (!matches!(
            lobby.lobby.screen(),
            baylee_client_core::lobby::Screen::Build
        ) || lobby
            .lobby
            .builder()
            .editing()
            .and_then(|v| Uuid::parse_str(v).ok())
            != Some(id))
    {
        *page = Page::default();
    }
    let on_shelf = |id: &Uuid| {
        lobby.reads(super::Chapter::Decks)
            && matches!(
                lobby.lobby.screen(),
                baylee_client_core::lobby::Screen::Table
            )
            && lobby
                .lobby
                .decks()
                .iter()
                .any(|d| Uuid::parse_str(&d.id).ok().as_ref() == Some(id))
    };
    if let Some(Origin::Shelf(id)) = page.origin
        && !on_shelf(&id)
    {
        *page = Page::default();
    }
    let handle = lobby.central_handle().filter(central::Handle::is_active);
    if page
        .owner
        .as_ref()
        .is_some_and(|old| handle.as_ref().is_none_or(|now| !now.same_session(old)))
    {
        *page = Page::default();
    }
    let Some(handle) = handle else {
        return;
    };
    let origin = reward
        .filter(|_| book.belongs_to(&handle))
        .and_then(|id| {
            book.inventory()
                .iter()
                .find(|r| r.id == id)
                .map(|r| Origin::Reward(id, r.kind))
        })
        .or_else(|| shelf.filter(on_shelf).map(Origin::Shelf))
        .or_else(|| {
            let deck = lobby.lobby.builder();
            (editor
                && matches!(
                    lobby.lobby.screen(),
                    baylee_client_core::lobby::Screen::Build
                )
                && deck.limited().is_none())
            .then(|| deck.editing().and_then(|id| Uuid::parse_str(id).ok()))
            .flatten()
            .map(Origin::Editor)
        });
    if let Some(origin) = origin {
        page.open(handle, origin);
        refresh.write(RefreshInventory);
    }
}

fn poll(
    mut page: ResMut<Page>,
    mut images: MessageWriter<LoadReward>,
    mut sounds: Option<MessageWriter<TowerSound>>,
) {
    let Some(recv) = &page.pending else {
        return;
    };
    let answer = match recv.lock().map(|r| r.try_recv()) {
        Ok(Err(TryRecvError::Empty)) => return,
        Ok(Ok(r)) => r,
        _ => Err(Error::Unavailable),
    };
    page.pending = None;
    match answer {
        Ok(Reply::Decks(decks)) => page.decks = decks,
        Ok(Reply::Loaded(deck)) => page.loaded(deck, false, &mut images),
        Ok(Reply::Saved(deck)) => {
            page.loaded(deck, true, &mut images);
            if let Some(sounds) = &mut sounds {
                sounds.write(TowerSound::RewardClaim);
            }
        }
        Err(e) => page.problem = Some(e),
    }
}

#[allow(clippy::too_many_arguments)] // The modal shares ownership and image loading with the inventory.
fn act(
    mut page: ResMut<Page>,
    book: Res<Book>,
    mut prefs: ResMut<crate::prefs::Prefs>,
    mut clicks: Clicks<Action>,
    mut keys: MessageReader<Activated>,
    actions: Query<&Action>,
    codes: Option<Res<ButtonInput<KeyCode>>>,
    mut images: MessageWriter<LoadReward>,
    mut refresh: MessageWriter<RefreshInventory>,
) {
    if page.origin.is_none() {
        keys.clear();
        if page.escape_held && !codes.as_ref().is_some_and(|k| k.pressed(KeyCode::Escape)) {
            page.escape_held = false;
        }
        return;
    }
    let presses = clicks.read().into_iter().chain(
        keys.read()
            .filter(|a| a.by_key)
            .filter_map(|a| actions.get(a.entity).ok().copied()),
    );
    for action in presses {
        if matches!(action, Action::Close) {
            *page = Page::default();
            return;
        }
        if page.pending.is_some() || !page.authorized(&book) {
            continue;
        }
        #[cfg(feature = "dev-control")]
        if page.fixture(&book)
            && (action == Action::Retry || (action == Action::Apply && page.framing.is_some()))
        {
            continue;
        }
        match action {
            Action::Deck(_) | Action::Back | Action::Sort | Action::Format | Action::Page(_)
                if matches!(page.origin, Some(Origin::Reward(..))) =>
            {
                page.navigate(action);
            }
            Action::Banner if page.editing() && page.framing.is_none() => {
                page.remember();
                if let Some((frame, selected)) = page.banner_draft.take() {
                    page.framing = Some(frame);
                    page.selected = selected;
                    page.saved = false;
                } else {
                    page.begin_banner(&prefs, &mut images);
                }
                page.gallery_index = None;
            }
            Action::GallerySort(by_name) if page.editing() && by_name != page.by_name => {
                page.by_name = by_name;
                page.gallery_index = None;
            }
            Action::Undo if page.editing() => page.undo(),
            Action::Shift(x, y) => page.shift(x, y),
            Action::Zoom => page.zoom(),
            Action::Slot(kind)
                if page.editing() && (page.kind != Some(kind) || page.framing.is_some()) =>
            {
                page.switch(kind);
            }
            Action::Select(selected)
                if page.editing()
                    && selected != page.selected
                    && selected.is_none_or(|id| {
                        book.inventory().iter().any(|r| {
                            r.id == id && (page.framing.is_some() || Some(r.kind) == page.kind)
                        })
                    }) =>
            {
                page.saved = false;
                page.problem = None;
                page.selected = selected;
            }
            Action::Page(n) if page.editing() => page.gallery_index = Some(n),
            Action::Retry => {
                refresh.write(RefreshInventory);
                if page.framing.is_some() && page.problem == Some(Error::Conflict) {
                    page.begin_banner(&prefs, &mut images);
                } else if let Some(id) = page.reading {
                    page.read(id);
                } else {
                    page.request(Job::List);
                }
            }
            Action::RetryImage => {
                if let Some(id) = page.selected {
                    images.write(LoadReward(id));
                }
            }
            Action::Apply if page.framing.is_some() => page.save_banner(&book, &mut prefs),
            Action::Apply => page.apply(&book),
            _ => {}
        }
    }
    if codes.is_some_and(|k| k.just_pressed(KeyCode::Escape)) {
        *page = Page {
            escape_held: true,
            ..Page::default()
        };
    }
}
