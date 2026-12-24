//! A player's profile as an open book (`docs/client-lobby.md` §"The profile
//! as a book").
//!
//! The chapters are written once, as groups of rows ([`pen`]), and laid out
//! by the pure flow of `client-core`'s `lobby::profilebook`. The book lies in
//! the home's own picture ([`Kind::Home`]), over any other page
//! ([`Kind::Over`]), or fills a small window one page at a time
//! ([`Kind::Page`]).
//!
//! What only a native account knows is told by `ranked_profile` ([`Told`]),
//! and asked of it ([`Ask`]).

mod art;
pub(crate) mod facts;
mod games;
pub(crate) mod keys;
mod ladder;
mod leaves;
mod meant;
mod medals;
mod overview;
mod paper;
mod pen;
#[cfg(any(test, feature = "dev-control"))]
pub(crate) mod samples;
mod shelf;
#[cfg(test)]
mod tests;
mod words;

// Most of these names are for `ranked_profile`, which a browser leaves out.
#[cfg_attr(target_arch = "wasm32", allow(unused_imports))]
pub(crate) use facts::{Best, DeckRating, Listed, Machines, Moving, Person, Played, Pointed, Told};
pub(crate) use meant::Meant;

use super::{Field, LobbyScreen, LobbyState, Mailbox, Press};
use crate::hud::UiFonts;
use crate::rank_art::RankArt;
use crate::shellkit::focus::{Activated, Stop, TabOrder};
use crate::ui_button::Clicks;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::home::{Area, Fit, Place as HomePlace, Thing, View};
use baylee_client_core::lobby::profilebook::{
    self as core, Chapter, Flow, Look, Side, Style, Turner,
};
use baylee_client_core::ranks::api::{Format, Id, Rank};
use baylee_client_kit::motion::ReduceMotion;
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::input_focus::{FocusCause, InputFocus, InputFocusVisible};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use facts::{Facts, Lists, gather};
use leaves::{Place, chapter, listed, places};
use paper::{Foot, PaperMaterial, PaperParams, Tab, Tilt};
use pen::Pen;
use std::cell::Cell;

/// The keys' order of a book that lies over a page. The reader's own among
/// the lobby's pages has the lobby's (`orders::BOOK`).
pub(crate) const ORDER: TabOrder = TabOrder {
    name: "profile-book",
    stops: &keys::STOPS,
    modal: true,
};

/// The name stops take while a sheet lies over the book: no table's.
const COVERED: &str = "profile-book-covered";

/// The row of bookmarks over a small page, its foot, and how far a note that
/// lies over the foot reaches above it.
const TABS_HIGH: f32 = 48.0;
const BAR_HIGH: f32 = 44.0;
const NOTE_ABOVE: f32 = 10.0;

/// The localized anonymous portrait wears the frame belonging to its public ID.
#[derive(Component)]
#[cfg_attr(target_arch = "wasm32", allow(dead_code))] // Read by `ranked_profile`.
pub(crate) struct PortraitKey(pub(crate) String);

/// What the book asks of whoever owns its facts.
#[derive(Message, Clone, PartialEq, Eq, Debug)]
pub(crate) enum Ask {
    /// Put it away.
    Close,
    /// The ladder of this format.
    Format(Format),
    /// An earlier season, or the running one.
    Season(Option<Id>),
    /// The sheet with the seasons, or with the look.
    Sheet(Chapter),
    /// The games before those that stand in the book.
    Older,
    /// The book of the player with this handle.
    Player(String),
}

/// Where a press leads.
#[derive(Component, Clone, PartialEq, Debug)]
enum Lead {
    /// Nowhere: it says more at the page's foot.
    Note,
    /// To a chapter, the ladder's in this format.
    Go(Chapter, Option<Format>),
    /// So many leaves on.
    Leaf(i8),
    /// To a page of the lobby.
    Press(Press),
    Ask(Ask),
    /// This entry of the chapter's list, with all that is known of it.
    Item(usize),
    /// The sleeve and playmat of the deck with this id.
    Wear(uuid::Uuid),
    /// To everything a list can be cut down by, or away from it.
    Unfold,
}

/// What stands at the page's foot while something is pointed at.
#[derive(Clone, PartialEq, Debug)]
struct Note {
    title: String,
    text: String,
    step: Option<String>,
}

/// Something that can be pointed at.
#[derive(Component, Clone, PartialEq, Debug, Default)]
struct Point {
    spoken: String,
    note: Option<Note>,
    /// Whether ink brackets stand at its corners while it is pointed at.
    brackets: bool,
}

impl Point {
    fn plain(spoken: &str) -> Self {
        Self {
            spoken: spoken.to_owned(),
            ..Self::default()
        }
    }
}

/// How the book lies in the window.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    /// In the home's painting, which draws the plate.
    Home,
    /// Over another page, with a plate of its own.
    Over,
    /// One page that fills a small window.
    Page,
}

/// The measures of the book in one window.
#[derive(Clone, PartialEq, Debug)]
struct Mount {
    kind: Kind,
    /// The window in layout units, and how many of the screen's pixels one
    /// is.
    window: (f32, f32),
    dense: f32,
    /// How many layout units a point of the window is.
    point: f32,
    /// Where the painting's master lies.
    master: Area,
    /// Every length of a chapter is this many times its length at a master
    /// 1080 high.
    s: f32,
    /// Where is written, and the foot of each page.
    columns: Vec<Area>,
    feet: Vec<Area>,
    /// The leather round a small page, by its widths.
    rim: Area,
}

impl Mount {
    fn spread(kind: Kind, fit: &Fit, dense: f32) -> Self {
        let foot = |page: Area| Area::of(page.x0, core::FOOT.0, page.x1, core::FOOT.1);
        Self {
            kind,
            window: fit.window,
            dense,
            point: 1.0,
            master: fit.master,
            s: fit.u,
            columns: vec![fit.area(core::LEFT), fit.area(core::RIGHT)],
            feet: vec![fit.area(foot(core::LEFT)), fit.area(foot(core::RIGHT))],
            rim: Area::of(0.0, 0.0, 0.0, 0.0),
        }
    }

    /// One page that fills a window the interface is drawn `ui` times as
    /// large in. The rest of the interface shrinks as a whole there; a page
    /// is read, so it is laid out in the window's own points.
    fn filling((w, h): (f32, f32), safe: Vec2, dense: f32, ui: f32) -> Self {
        let small = Self::page((w * ui, h * ui), safe * ui, dense);
        let k = 1.0 / ui;
        let grown = |a: &Area| Area::of(a.x0 * k, a.y0 * k, a.x1 * k, a.y1 * k);
        Self {
            window: (small.window.0 * k, small.window.1 * k),
            point: k,
            master: grown(&small.master),
            s: small.s * k,
            columns: small.columns.iter().map(grown).collect(),
            feet: small.feet.iter().map(grown).collect(),
            rim: grown(&small.rim),
            ..small
        }
    }

    /// The same in a window drawn at its own size, in two columns where it
    /// lies wide.
    fn page((w, h): (f32, f32), safe: Vec2, dense: f32) -> Self {
        let rim = (w * 0.024).clamp(6.0, 18.0);
        let rim = Area::of(rim + safe.x, rim + safe.y, rim + safe.x, rim + safe.y);
        let (iw, ih) = (w - rim.x0 - rim.x1, h - rim.y0 - rim.y1);
        // The painting's right page is stretched over the leaf, a little
        // inside its own edges.
        let paper = Area::of(52.0, 13.0, 80.0, 86.0);
        let (px_w, px_h) = (iw / paper.width() * 100.0, ih / paper.height() * 100.0);
        let master = Area::of(
            -paper.x0 / 100.0 * px_w,
            -paper.y0 / 100.0 * px_h,
            (1.0 - paper.x0 / 100.0) * px_w,
            (1.0 - paper.y0 / 100.0) * px_h,
        );
        let margin = (iw * 0.045).clamp(14.0, 44.0);
        let two = iw >= 640.0 && iw > ih * 0.95;
        let gap = if two { margin * 1.6 } else { 0.0 };
        let n = if two { 2.0 } else { 1.0 };
        let width = ((iw - margin * 2.0 - gap) / n).min(640.0);
        let left = (iw - width * n - gap) * 0.5;
        let top = TABS_HIGH + 8.0;
        let foot = ih - BAR_HIGH;
        let column = |at: f32| {
            let x = left + (width + gap) * at;
            Area::of(x, top, x + width, foot)
        };
        let columns = if two {
            vec![column(0.0), column(1.0)]
        } else {
            vec![column(0.0)]
        };
        Self {
            kind: Kind::Page,
            window: (iw, ih),
            dense,
            point: 1.0,
            master,
            s: (width / 512.0).clamp(0.70, 1.0),
            feet: columns
                .iter()
                .map(|c| Area::of(c.x0, foot - NOTE_ABOVE, c.x1, ih))
                .collect(),
            columns,
            rim,
        }
    }

    /// A rectangle of the master, in the window.
    fn area(&self, a: Area) -> Area {
        let x = |v: f32| self.master.x0 + self.master.width() * v / 100.0;
        let y = |v: f32| self.master.y0 + self.master.height() * v / 100.0;
        Area::of(x(a.x0), y(a.y0), x(a.x1), y(a.y1))
    }

    /// How many of the master's pixels one of the screen covers.
    fn pixels(&self) -> f32 {
        baylee_client_core::lobby::home::MASTER.1 / (self.master.height() * self.dense).max(1.0)
    }

    /// How high a column is, in the page's own units.
    fn high(&self) -> f32 {
        self.columns[0].height() / self.s
    }

    /// The height a chapter may fill, at full size.
    fn flow(&self) -> Flow {
        let high = self.high();
        if self.kind == Kind::Page {
            Flow::Pages(self.columns.len(), high)
        } else {
            Flow::Spread(high)
        }
    }
}

/// Where the keys go once the page is written.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Want {
    /// What waits, else the open bookmark: a book just opened.
    Open,
    /// The bookmark in this place.
    Mark(usize),
    /// This stop.
    Stop(&'static str),
    /// The last entry of the list on this leaf.
    LastRow,
}

/// The book that is read now.
#[derive(Resource, Default)]
pub(crate) struct Reading {
    mount: Option<Mount>,
    /// Whose it is, so that another player's opens at its first page.
    key: Option<String>,
    /// Whether it lies over a page whose keys must rest meanwhile. The
    /// reader's own is one of the lobby's pages.
    over: bool,
    /// Whether a sheet lies over it.
    covered: bool,
    facts: Facts,
    /// Counts what the facts said.
    version: u64,
    lang: Lang,
    turner: Turner,
    places: Vec<Place>,
    /// What is pointed at in the lists.
    pointed: Pointed,
    /// Where a book opens that has not been laid out yet.
    start: (Chapter, usize),
    /// An entry was pressed that has a leaf of its own, for the book to turn
    /// to it.
    about: bool,
    /// Somebody writes in the chapter's search.
    searches: bool,
    /// What cuts the lists down lies open on a small page.
    unfolded: bool,
    /// How far the row of bookmarks over a small page was moved.
    strip: f32,
    /// The reader put the own book away.
    leave: bool,
    /// Where the own book was when another player's was opened out of it.
    kept: Option<(Chapter, usize, Pointed)>,
    /// What a finger last tapped to read more about, and what it was when
    /// the running press began.
    tapped: Option<&'static str>,
    before: Option<&'static str>,
    want: Option<Want>,
    /// Whether nothing is to move, as the last press found it.
    still: bool,
    /// The paper has to sound.
    sounds: bool,
    /// When the facts were last read, and when something they are read from
    /// last changed.
    read_at: f32,
    changed_at: f32,
    /// What has changed since: anything, and what the long lists are read
    /// from.
    old: bool,
    old_lists: Lists,
}

/// Facts laid out by hand, for pictures and measurements.
#[derive(Resource, Default)]
pub(crate) struct StagedFacts(pub(crate) Option<Box<Facts>>);

impl Reading {
    /// Whether the book has the keys and the pointer.
    fn in_front(&self) -> bool {
        self.mount.is_some() && !self.covered
    }

    /// Whether the keys of the lobby must rest under it.
    pub(super) fn holds_keys(&self) -> bool {
        self.mount.is_some() && self.over
    }

    /// The chapter of the reader's own book, while that is open.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))] // Asked by `ranked_profile`.
    pub(crate) fn own_chapter(&self) -> Option<Chapter> {
        (self.mount.is_some() && self.facts.whose != facts::Whose::Other).then(|| self.chapter())
    }

    fn tabs(&self) -> Vec<Chapter> {
        leaves::marks(&self.facts)
    }

    /// The order its stops stand in.
    fn order(&self) -> &'static str {
        match (self.covered, self.over) {
            (true, _) => COVERED,
            (false, false) => super::orders::BOOK.name,
            (false, true) => ORDER.name,
        }
    }

    fn style(&self, still: bool) -> Style {
        match self.mount.as_ref().map(|m| m.kind) {
            _ if still => Style::Fade,
            Some(Kind::Page) => Style::Slide,
            _ => Style::Leaf,
        }
    }

    fn place(&self) -> Option<&Place> {
        self.places.get(self.turner.goal())
    }

    /// The chapter that is open, or being turned to.
    pub(crate) fn chapter(&self) -> Chapter {
        self.place().map_or(Chapter::Overview, |p| p.chapter)
    }

    fn turn_to(&mut self, chapter: Chapter, leaf: usize, still: bool) {
        let to = self
            .places
            .iter()
            .position(|p| p.chapter == chapter && p.leaf == leaf);
        let style = self.style(still);
        if let Some(to) = to {
            self.sounds |= self.turner.go(to, style);
        }
    }

    /// Turns so many leaves on. The chapter it leads to, if there is one.
    fn leaf_on(&mut self, by: i8, still: bool) -> Option<Chapter> {
        let to = self.turner.goal().checked_add_signed(by.into())?;
        let chapter = self.places.get(to)?.chapter;
        let style = self.style(still);
        self.sounds |= self.turner.go(to, style);
        Some(chapter)
    }

    /// One step back: from what a list's entry has of its own to the list,
    /// and from a later leaf to the chapter's first. Says whether there was one.
    fn back(&mut self, still: bool) -> bool {
        let Some(place) = self.place().filter(|place| place.leaf > 0) else {
            return false;
        };
        let chapter = place.chapter;
        let leaf = self
            .places
            .iter()
            .filter(|p| place.about && p.chapter == chapter && !p.about)
            .find(|p| p.on == place.on)
            .map_or(0, |p| p.leaf);
        self.turn_to(chapter, leaf, still);
        true
    }

    /// Escape in a book that lies over a page: back, and out of it from a
    /// chapter's first leaf. Among its own pages the lobby answers
    /// (`home::come_back`).
    fn escape(&mut self, still: bool, asks: &mut MessageWriter<Ask>) {
        if self.over && !self.back(still) {
            asks.write(Ask::Close);
        }
    }

    /// Points at an entry of the open chapter's list.
    fn point_at(&mut self, at: usize) {
        let chapter = self.chapter();
        self.pointed.at(&self.facts, chapter, at);
    }

    /// How many pages lie open.
    fn columns(&self) -> usize {
        self.mount.as_ref().map_or(1, |mount| mount.columns.len())
    }

    /// Goes on with a list where its leaf ends: down to the next leaf's first
    /// entry, up to the last one of the leaf before. Says whether there was one.
    fn read_on(&mut self, heading: core::Heading, still: bool) -> bool {
        let (by, want) = match heading {
            core::Heading::Down => (1, Want::Stop(keys::row_id(0))),
            core::Heading::Up => (-1, Want::LastRow),
            _ => return false,
        };
        let goal = self.turner.goal();
        let next = goal.checked_add_signed(by.into());
        let goes = next.and_then(|at| self.places.get(at)).zip(self.place());
        if !goes.is_some_and(|(next, here)| next.chapter == here.chapter && !next.about) {
            return false;
        }
        self.leaf_on(by, still);
        self.want = Some(want);
        true
    }

    /// Whether the open leaf belongs to a chapter's list.
    fn on_a_list(&self) -> bool {
        self.place()
            .is_some_and(|place| !place.about && listed(place.chapter, self.facts.whose))
    }

    /// Does what a press on something in the book does.
    fn follow(&mut self, lead: &Lead, still: bool, asks: &mut MessageWriter<Ask>) {
        match lead {
            Lead::Note => {}
            Lead::Go(chapter, format) => {
                if let Some(format) = format {
                    asks.write(Ask::Format(*format));
                }
                if chapter.written() {
                    self.turn_to(*chapter, 0, still);
                } else {
                    asks.write(Ask::Sheet(*chapter));
                }
            }
            Lead::Leaf(by) => {
                self.leaf_on(*by, still);
            }
            // The own book is the lobby's, which hears nothing of the asks.
            Lead::Ask(Ask::Close) if !self.over => self.leave = true,
            Lead::Ask(ask) => {
                asks.write(ask.clone());
            }
            Lead::Unfold => {
                self.unfolded = !self.unfolded;
                self.version += 1;
            }
            Lead::Item(at) => {
                self.point_at(*at);
                self.about = self.columns() == 1;
            }
            // The lobby hears its own press; a book over a page makes way.
            Lead::Press(_) | Lead::Wear(_) => {
                if self.over {
                    asks.write(Ask::Close);
                }
            }
        }
    }
}

/// What the book is told in a frame has been told.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub(crate) struct Read;

/// The painted insignia of a rank.
pub(crate) fn badge(rank: Rank, deck: bool) -> Option<RankArt> {
    RankArt::badge(
        baylee_client_core::ranks::league_name(rank.league, Lang::En),
        rank.division,
        deck,
        rank.champion_place.map(u32::from),
    )
}

/// A month's name.
fn month(lang: Lang, month: time::Month) -> &'static str {
    lang.month_name(month)
}

pub(super) fn install(app: &mut App) {
    paper::install(app);
    app.init_resource::<Reading>()
        .init_resource::<Told>()
        .init_resource::<StagedFacts>()
        .init_resource::<art::Art>()
        .add_message::<Ask>()
        .add_systems(
            Update,
            (
                art::fetch,
                follow.in_set(Read),
                act,
                keys::keys,
                wheel,
                aim,
                turn,
                write,
                veil,
                rise,
                point,
                settle_focus,
                strip,
                art::arrive,
            )
                .chain()
                .after(super::home::Measured)
                .run_if(resource_exists::<UiFonts>),
        );
}

/// Decides where the book lies and reads what it says.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn follow(
    time: Res<Time<Real>>,
    home: Option<Res<super::home::Home>>,
    state: Option<Res<LobbyState>>,
    told: Res<Told>,
    staged: Res<StagedFacts>,
    (art, server, paintings): (
        Res<art::Art>,
        Option<Res<AssetServer>>,
        Option<Res<super::home::scene::Pictures>>,
    ),
    prefs: Option<Res<crate::prefs::Prefs>>,
    update: Option<Res<crate::update::UpdateNotice>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    (ui, edges): (
        Option<Res<UiScale>>,
        Option<Res<crate::hud::scale::SafeEdges>>,
    ),
    mut reading: ResMut<Reading>,
) {
    let reading = reading.bypass_change_detection();
    let state_changed = state.as_ref().is_some_and(DetectChanges::is_changed);
    let Some((state, window)) = state.as_deref().zip(windows.single().ok()) else {
        reading.mount = None;
        return;
    };
    let dense = window.scale_factor() * ui.as_deref().map_or(1.0, |ui| ui.0);
    // A visitor's book laid out by hand opens by itself, over the page.
    let laid = staged
        .0
        .as_deref()
        .filter(|facts| facts.whose == facts::Whose::Other);
    let over = told
        .over
        .as_ref()
        .map(|(person, _)| person.key.as_str())
        .or_else(|| laid.map(|facts| facts.person.key.as_str()));
    let in_home = home.as_deref().and_then(super::home::Home::open_book);
    let page = || {
        let scale = ui.as_deref().map_or(1.0, |ui| ui.0);
        let safe = edges
            .as_deref()
            .map_or(Vec2::ZERO, |edges| edges.margin(window, scale));
        let space = crate::hud::scale::desktop_dimensions(window, ui.as_deref());
        Mount::filling(space, safe, dense, scale.clamp(0.05, 1.0))
    };
    let own = super::home::reads_the_book(state);
    let mount = match (over, in_home) {
        (Some(_), _) => super::home::fit_of(window, ui.as_deref())
            .filter(|_| state.covered)
            .map(|fit| Mount::spread(Kind::Over, &fit, dense))
            .or_else(|| Some(page())),
        (None, Some(fit)) => Some(Mount::spread(Kind::Home, &fit, dense)),
        // Where the home has no picture the own book is the page itself.
        (None, None) => (own && !state.covered).then(page),
    };
    let (key, over) = (over.unwrap_or_default().to_owned(), over.is_some());
    // It opens once it has its paper.
    let mount = mount.filter(|mount| {
        let drawn = mount.kind != Kind::Home
            || paintings.is_none_or(|paintings| paintings.read(View::Book));
        server.is_none_or(|server| art.ready(&server, drawn))
    });
    if mount.is_none() {
        // Behind a page that was opened out of it the book stays open where
        // it was.
        if state.book_open() {
            reading.mount = None;
        } else if reading.mount.is_some() || reading.key.is_some() {
            *reading = Reading {
                version: reading.version,
                ..Reading::default()
            };
        }
        return;
    }
    let fresh = reading.key.as_deref() != Some(key.as_str());
    if fresh {
        // Whoever comes back from another player's book finds the own one as
        // they left it.
        let own = |reading: &Reading| {
            let place = reading.place()?;
            Some((place.chapter, place.leaf, reading.pointed.clone()))
        };
        let kept = if over {
            reading.kept.take().or_else(|| own(reading))
        } else {
            None
        };
        let back = (!over && !state.book.turn).then(|| reading.kept.take());
        let (chapter, leaf, pointed) = back.flatten().unwrap_or_default();
        let start = match (over, state.book.chapter == chapter) {
            (true, _) => (Chapter::Overview, 0),
            (false, true) => (chapter, leaf),
            (false, false) => (state.book.chapter, 0),
        };
        *reading = Reading {
            version: reading.version,
            key: Some(key),
            want: Some(Want::Open),
            start,
            pointed,
            kept,
            ..Reading::default()
        };
    }
    if reading.mount.is_none() {
        reading.want = Some(Want::Open);
    }
    let lang = state.lobby.lang();
    let turned = reading.mount != mount || reading.lang != lang;
    reading.over = over;
    reading.covered = told.sheet || !over && super::over::covers_the_page(state);
    reading.mount = mount;
    reading.lang = lang;
    // Read when something changed that it is read from, and now and then for
    // the day and the hours it names. Nothing is read while a leaf turns.
    let now = time.elapsed_secs();
    let anew = fresh || turned || told.is_changed() || staged.is_changed();
    let changed = anew
        || state_changed
        || prefs.as_ref().is_some_and(DetectChanges::is_changed)
        || update.as_ref().is_some_and(DetectChanges::is_changed);
    if changed || now - reading.read_at > CLOCK {
        reading.old = true;
        reading.old_lists = Lists::ALL;
        reading.changed_at = now;
    }
    // Of the two long lists only the one that lies open is read at once: the
    // other when it has been quiet for a moment, or somebody turns to it.
    let quiet = fresh || now - reading.changed_at > QUIET;
    let open = reading.chapter();
    let lists = Lists {
        decks: reading.old_lists.decks && (quiet || open == Chapter::Decks),
        games: reading.old_lists.games && (quiet || open == Chapter::Games),
    };
    let due = reading.old || lists != Lists::default();
    if due && (anew || now - reading.read_at > BREATH) && reading.turner.resting() {
        reading.read_at = now;
        reading.old = false;
        reading.old_lists.decks &= !lists.decks;
        reading.old_lists.games &= !lists.games;
        let version =
            super::header::version_news(update.as_deref()).map(crate::update::Shown::version);
        let next = staged.0.as_deref().cloned().unwrap_or_else(|| {
            let prefs = prefs.as_deref();
            gather(state, &told, prefs, version, (lists, &reading.facts))
        });
        if next != reading.facts || fresh {
            reading.version += 1;
        }
        // What is being written in a field is no reason to write the page
        // anew, and has to be in it when that happens for another one.
        reading.facts = next;
    }
}

/// How long the book waits, in seconds: between two readings while somebody
/// writes or presses, until it looks at a list that is not open, and until it
/// looks whether another day has begun.
const BREATH: f32 = 0.04;
const QUIET: f32 = 0.4;
const CLOCK: f32 = 60.0;

/// Presses, by the pointer and by the keys.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn act(
    mut clicks: Clicks<Lead>,
    mut activated: MessageReader<Activated>,
    mut touched: Clicks<Stop>,
    (fingers, buttons): (Option<Res<Touches>>, Option<Res<ButtonInput<MouseButton>>>),
    leads: Query<&Lead>,
    reduce: Option<Res<ReduceMotion>>,
    mut reading: ResMut<Reading>,
    mut asks: MessageWriter<Ask>,
) {
    // A tap shows a note, the next one anywhere takes it away.
    if fingers.is_some_and(|f| f.any_just_pressed())
        || buttons.is_some_and(|b| b.just_pressed(MouseButton::Left))
    {
        reading.before = reading.tapped.take();
    }
    for stop in touched.read() {
        if stop.table == reading.order() && reading.before != Some(stop.id) {
            reading.tapped = Some(stop.id);
        }
    }
    let keyed: Vec<Lead> = activated
        .read()
        .filter(|a| a.by_key)
        .filter_map(|a| leads.get(a.entity).ok().cloned())
        .collect();
    let all: Vec<Lead> = clicks.read().into_iter().chain(keyed).collect();
    if all.is_empty() || !reading.in_front() {
        return;
    }
    let still = ReduceMotion::on(reduce.as_deref());
    reading.still = still;
    for lead in all {
        reading.follow(&lead, still, &mut asks);
    }
}

/// How far the wheel turns for a leaf: a notch, or as far as two fingers go
/// on a trackpad. A flick turns one leaf and rests for a moment.
const NOTCH: f32 = 40.0;
const FLICK: f32 = 0.28;

/// Turns the leaves of the open list by the wheel.
fn wheel(
    time: Res<Time<Real>>,
    turned: Option<MessageReader<MouseWheel>>,
    reduce: Option<Res<ReduceMotion>>,
    mut reading: ResMut<Reading>,
    mut far: Local<(f32, f32)>,
) {
    let Some(mut turned) = turned else { return };
    let by: f32 = turned
        .read()
        .map(|wheel| match wheel.unit {
            MouseScrollUnit::Line => wheel.y * NOTCH,
            MouseScrollUnit::Pixel => wheel.y,
        })
        .sum();
    far.1 -= time.delta_secs();
    if by == 0.0 || !reading.in_front() || far.1 > 0.0 {
        return;
    }
    // The other way begins anew.
    far.0 = if far.0 * by < 0.0 { by } else { far.0 + by };
    if far.0.abs() < NOTCH {
        return;
    }
    let on: i8 = if far.0 < 0.0 { 1 } else { -1 };
    *far = (0.0, FLICK);
    let Some(place) = reading.place() else { return };
    let goes = place.leaf.checked_add_signed(on.into());
    if goes.is_some_and(|leaf| leaf < place.leaves) {
        reading.leaf_on(on, ReduceMotion::on(reduce.as_deref()));
    }
}

/// The entry the keys come to is pointed at: what is known of it is read
/// beside the list while they go down it.
fn aim(
    keys: (Option<Res<InputFocus>>, Option<Res<InputFocusVisible>>),
    leads: Query<&Lead>,
    mut reading: ResMut<Reading>,
) {
    if !reading.in_front() || reading.columns() == 1 || !reading.turner.resting() {
        return;
    }
    if let Some(Lead::Item(at)) = focused(&keys).and_then(|at| leads.get(at).ok()) {
        reading.point_at(*at);
    }
}

/// The lobby and the book tell each other which chapter is open.
fn agree(
    reading: &mut Reading,
    state: &mut ResMut<LobbyState>,
    mailbox: Option<&Mailbox>,
    still: bool,
) {
    if reading.mount.is_none() || reading.over {
        return;
    }
    if std::mem::take(&mut reading.leave) {
        state.shut_the_book();
        return;
    }
    if state.book.back {
        state.book.back = false;
        reading.back(still);
    }
    // The line to write on stands on the chapter's first leaf.
    let searches = match reading.chapter() {
        Chapter::Decks => state.lobby.focus() == Field::DeckSearch,
        Chapter::Games => state.lobby.focus() == Field::ReplaySearch,
        _ => false,
    };
    let searches = searches && state.lobby.typing_here();
    if searches && !std::mem::replace(&mut reading.searches, searches) {
        let chapter = reading.chapter();
        reading.turn_to(chapter, 0, still);
    }
    reading.searches = searches;
    if state.book.turn {
        state.book.turn = false;
        let to = state.book.chapter;
        if reading.places.is_empty() {
            reading.start = (to, 0);
        } else if reading.chapter() != to {
            reading.turn_to(to, 0, still);
        }
    }
    let Some(place) = reading.place() else {
        return;
    };
    let (chapter, deep) = (place.chapter, place.leaf > 0);
    if state.book.deep != deep {
        state.book.deep = deep;
    }
    if state.book.chapter != chapter {
        state.book.chapter = chapter;
        if let Some(mailbox) = mailbox {
            super::home::read_again(state, mailbox);
        }
    }
}

/// Lets the leaves fly, and the paper sound once for each turn.
fn turn(
    time: Res<Time>,
    mut reading: ResMut<Reading>,
    state: Option<ResMut<LobbyState>>,
    mailbox: Option<Res<Mailbox>>,
    reduce: Option<Res<ReduceMotion>>,
    mut effects: Option<crate::sound::Effects>,
) {
    if let Some(mut state) = state {
        let still = ReduceMotion::on(reduce.as_deref());
        agree(&mut reading, &mut state, mailbox.as_deref(), still);
    }
    if !reading.turner.resting() {
        // A page written anew takes a long frame, which is no part of the
        // turn.
        let step = time.delta_secs().min(0.05);
        let again = reading.turner.tick(step);
        reading.sounds |= again;
    }
    if std::mem::take(&mut reading.sounds)
        && let Some(effects) = &mut effects
    {
        effects.open(Thing::Place(HomePlace::Profile));
    }
}

/// The layer of a book over everything the lobby has, and of the own one,
/// which is a page: menus, sheets and notices of the lobby lie over it.
const OVER_ALL: i32 = crate::social::window::G_PANEL + 87;
const A_PAGE: i32 = crate::shellkit::tokens::z::PAGE + 1;

/// The book's root, and what it was built for.
#[derive(Component, Clone, PartialEq, Debug)]
struct Root {
    mount: Mount,
    lang: Lang,
    over: bool,
}

/// The bookmarks, the ribbon and a small page's foot.
#[derive(Component, Clone, PartialEq, Debug)]
struct Furniture {
    order: &'static str,
    marks: Vec<Chapter>,
    chapter: Chapter,
    foot: (usize, usize, Option<Vec<String>>),
    /// What the way back to a table that waits is called.
    back: Option<String>,
    metal: Option<Color>,
}

/// One place's ink (on a small page, its paper too).
#[derive(Component, Clone, PartialEq, Debug)]
struct Page {
    order: &'static str,
    place: usize,
    version: u64,
    /// The entry that is pointed at on it, and how much is known of it.
    on: Option<usize>,
}

/// The row of bookmarks over a small page, and whether it was seen to that
/// the open one stands in the window.
#[derive(Component, Default)]
struct TabRow {
    seen: bool,
}

/// The hiding and turning paper.
#[derive(Component)]
struct Veil;

const Z_TABS: i32 = 1;
/// The pages' painted edge, over the bookmarks that come out from behind it.
const Z_EDGE: i32 = 2;
const Z_PAGE: i32 = 3;
const Z_VEIL: i32 = 5;
const Z_RIBBON: i32 = 6;
const Z_TOP: i32 = 8;

type Standing<'w, 's, T> = Query<'w, 's, (Entity, &'static T)>;

/// What the leaves were last laid out from: the facts' version, what is
/// pointed at, where the book lies and its language.
type Written = (u64, Pointed, Mount, Lang);

/// Lays the leaves out anew where the book changed; the same leaf stays open.
fn lay_out(
    reading: &mut ResMut<Reading>,
    hand: &Pen,
    mount: &Mount,
    written: &mut Option<Written>,
) {
    let as_it_is = |reading: &Reading| {
        let pointed = reading.pointed.clone();
        (reading.version, pointed, mount.clone(), reading.lang)
    };
    // Twice where the open leaf points at something else than before: the
    // leaves behind the list tell of what is pointed at.
    for _ in 0..2 {
        if written.as_ref() != Some(&as_it_is(reading)) {
            let reading = reading.bypass_change_detection();
            let facts = &reading.facts;
            let pointed = |chapter| reading.pointed.find(facts, chapter);
            let all = places(facts, &pointed, hand, mount);
            let here = match reading.place() {
                // What it told of is no longer there.
                Some(was) if was.about && pointed(was.chapter).is_none() => {
                    leaves::nearest(&all, (was.chapter, 0))
                }
                Some(was) => leaves::same(&all, was),
                None => leaves::nearest(&all, reading.start),
            };
            if reading.places != all {
                // The same leaf lies open, wherever it stands in the book now.
                if here != reading.turner.goal() || reading.places.is_empty() {
                    reading.turner.lay(here);
                }
                reading.places = all;
            }
            *written = Some(as_it_is(reading));
        }
        let on = reading.place().filter(|_| reading.on_a_list());
        let on = on.and_then(|place| Some((place.chapter, place.on?)));
        let Some((chapter, at)) = on else { break };
        if reading.pointed.find(&reading.facts, chapter) == Some(at) {
            break;
        }
        reading.bypass_change_detection().point_at(at);
    }
}

/// Builds what is missing and takes away what no longer stands.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn write(
    mut commands: Commands,
    mut reading: ResMut<Reading>,
    fonts: Res<UiFonts>,
    roots: Standing<Root>,
    furniture: Standing<Furniture>,
    pages: Standing<Page>,
    (staged, mut state): (Res<StagedFacts>, Option<ResMut<LobbyState>>),
    mut written: Local<Option<Written>>,
) {
    let c = &mut commands;
    let mut mean = |meant| {
        if let Some(state) = &mut state {
            // No reason to draw the lobby anew: it is read when something is
            // pressed.
            state.bypass_change_detection().meant = meant;
        }
    };
    let Some(mount) = reading.mount.clone() else {
        for (root, _) in &roots {
            c.entity(root).try_despawn();
        }
        *written = None;
        mean(None);
        return;
    };
    let league = pen::metal_of(&reading.facts);
    let metal = league.unwrap_or(pen::BRASS);
    let order = reading.order();
    let lang = reading.lang;
    let folded = mount.kind == Kind::Page && !reading.unfolded;
    let pen = || Pen {
        folded,
        ink: pen::league_ink(metal),
        bright: pen::league_ink_large(metal),
        metal,
        order,
        page: Cell::new(Side::Left),
        stops: [const { Cell::new(0) }; 3],
        ..Pen::on(&fonts, lang, &mount)
    };
    let hand = pen();
    let was = written.as_ref().map(|(version, ..)| *version);
    lay_out(&mut reading, &hand, &mount, &mut written);
    if was != Some(reading.version) {
        // Facts laid out by hand stand for nothing in the library.
        mean(staged.0.is_none().then(|| Meant::of(&reading.facts)));
    }
    if std::mem::take(&mut reading.about) {
        let chapter = reading.chapter();
        let about = |p: &&Place| p.chapter == chapter && p.about;
        if let Some(leaf) = reading.places.iter().find(about).map(|p| p.leaf) {
            // Without motion only where nothing moves at all: `act` knew.
            let still = reading.still;
            reading.turn_to(chapter, leaf, still);
        }
    }
    let key = Root {
        mount: mount.clone(),
        lang: reading.lang,
        over: reading.over,
    };
    let root = roots.iter().find(|(_, old)| **old == key).map(|(at, _)| at);
    for (old, _) in roots.iter().filter(|(at, _)| Some(*at) != root) {
        c.entity(old).try_despawn();
    }
    let fresh = root.is_none();
    let root = root.unwrap_or_else(|| stand_up(c, key));
    let look = reading.turner.look();
    let place = reading.place();
    let next = reading
        .places
        .get(reading.turner.goal() + 1)
        .filter(|_| mount.kind == Kind::Page)
        .map(|next| ahead(&reading.facts, place, next, lang));
    let want = Furniture {
        order,
        marks: reading.tabs(),
        chapter: reading.chapter(),
        foot: place.map_or((0, 1, None), |p| (p.leaf, p.leaves, next)),
        back: reading.facts.back.clone(),
        metal: league,
    };
    let same = furniture.iter().any(|(_, old)| *old == want);
    if fresh || !same {
        for (old, _) in furniture.iter().filter(|_| !fresh) {
            c.entity(old).try_despawn();
        }
        furnish(c, &hand, root, &mount, (want, reading.strip));
    }
    let shown = match look.slide {
        Some((moves, lies, _)) => vec![lies, moves],
        None => vec![look.shows],
    };
    for (old, page) in pages.iter().filter(|_| !fresh) {
        let stays = shown.contains(&page.place)
            && page.version == reading.version
            && reading
                .places
                .get(page.place)
                .is_some_and(|p| p.on == page.on)
            && page.order == order;
        if !stays {
            c.entity(old).try_despawn();
        }
    }
    for (z, at) in shown.iter().enumerate() {
        let want = Page {
            order,
            place: *at,
            version: reading.version,
            on: reading.places.get(*at).and_then(|place| place.on),
        };
        if !fresh && pages.iter().any(|(_, old)| *old == want) {
            continue;
        }
        let z = Z_PAGE + i32::try_from(z).unwrap_or(0);
        ink(c, &pen(), root, (&reading, &mount), (want, z));
    }
}

/// What the next leaf is, for the way there.
fn ahead(facts: &Facts, here: Option<&Place>, next: &Place, lang: Lang) -> Vec<String> {
    let said = |text: &str| vec![text.to_owned()];
    if here.is_none_or(|here| here.chapter != next.chapter) {
        return said(next.chapter.name().text(lang));
    }
    let deck = || facts.shelf.decks.get(next.on?);
    if next.about {
        if let Some(deck) = deck().filter(|_| next.heads.is_empty()) {
            return said(&deck.deck.name);
        }
    } else if listed(next.chapter, facts.whose) {
        return said(Phrase::RankedNextPage.text(lang));
    }
    if next.heads.is_empty() {
        return said(next.chapter.name().text(lang));
    }
    next.heads.clone()
}

/// The book's own tree, over the painting or over the page.
fn stand_up(c: &mut Commands, key: Root) -> Entity {
    let mount = key.mount.clone();
    let key_layer = if key.over { OVER_ALL } else { A_PAGE };
    let root = c.spawn((LobbyScreen, super::home::full(), key)).id();
    if mount.kind == Kind::Home {
        c.entity(root)
            .insert((super::home::OVER_THE_PAINTING, Pickable::IGNORE));
    } else {
        c.entity(root).insert((
            GlobalZIndex(key_layer),
            BackgroundColor(Color::srgb(0.051, 0.035, 0.027)),
            bevy::ui::FocusPolicy::Block,
        ));
    }
    paper::plate(c, root, &mount, mount.pixels());
    root
}

/// The bookmarks, the ribbon, the way out and a small page's foot.
fn furnish(
    c: &mut Commands,
    pen: &Pen,
    root: Entity,
    mount: &Mount,
    (what, strip): (Furniture, f32),
) {
    // A layer counts among its siblings only, and the pages are the root's
    // children: so each of these is one as well.
    let mut layer = |z: i32| {
        c.spawn((
            ChildOf(root),
            super::home::full(),
            what.clone(),
            ZIndex(z),
            Pickable::IGNORE,
        ))
        .id()
    };
    let small = mount.kind == Kind::Page;
    let marks = layer(if small { Z_TOP } else { Z_TABS });
    let edge = layer(Z_EDGE);
    let ribbon = layer(Z_RIBBON);
    let top = layer(Z_TOP);
    paper::tabs(c, pen, marks, mount, (&what.marks, what.chapter), strip);
    paper::edge(c, edge, mount);
    paper::ribbon(c, ribbon, mount, what.metal, 0);
    paper::close(c, pen, top, mount, 0);
    if small {
        paper::bar(c, pen, top, mount, (what.foot, what.back), 0);
    }
}

/// Writes one place.
fn ink(
    c: &mut Commands,
    pen: &Pen,
    root: Entity,
    (reading, mount): (&Reading, &Mount),
    (key, layer): (Page, i32),
) {
    let at = key.place;
    let Some(place) = reading.places.get(at) else {
        return;
    };
    let small = mount.kind == Kind::Page;
    let page = c
        .spawn((
            ChildOf(root),
            Node {
                position_type: PositionType::Absolute,
                left: px(mount.rim.x0),
                top: px(mount.rim.y0),
                width: px(mount.window.0),
                height: px(mount.window.1),
                ..default()
            },
            UiTransform::IDENTITY,
            ZIndex(layer),
            Pickable::IGNORE,
            key,
        ))
        .id();
    if small {
        c.entity(page).insert(BoxShadow::new(
            Color::srgba(0.05, 0.02, 0.0, 0.55),
            px(4),
            px(0),
            px(0),
            px(14),
        ));
        paper::page(c, page, mount, mount.pixels());
    }
    let (groups, _) = chapter(place.chapter, &reading.facts, place.on, pen);
    for line in &place.lines {
        let column = &mount.columns[line.column];
        let (top, high) = (line.y * mount.s, line.h * mount.s);
        // All of the page's width: nothing lies on the paper but writing.
        let wide = column.width();
        let side = if line.column == 0 {
            Side::Left
        } else {
            Side::Right
        };
        pen.page.set(side);
        let row = c
            .spawn((
                ChildOf(page),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(column.x0),
                    top: px(column.y0 + top),
                    width: px(wide),
                    height: px(high),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let group = &groups[line.block];
        match line.row {
            None => pen.heading(c, row, group, wide),
            Some(at) => (group.rows[at].draw)(c, pen, row, wide),
        }
    }
    let list = reading
        .places
        .iter()
        .filter(|p| p.chapter == place.chapter && !p.about)
        .count();
    if !small && list > 1 && !place.about && listed(place.chapter, reading.facts.whose) {
        how_far(c, pen, page, &mount.columns[0], (place.leaf, list));
    }
    for (n, area) in mount.feet.iter().enumerate() {
        let side = if n == 0 { Side::Left } else { Side::Right };
        paper::foot(c, page, side, area, small);
    }
}

/// How far the list has been read, under it, and the ways to its other leaves.
fn how_far(c: &mut Commands, pen: &Pen, page: Entity, column: &Area, (leaf, of): (usize, usize)) {
    let high = pen.px(leaves::TURNS);
    let row = c
        .spawn((
            ChildOf(page),
            Node {
                position_type: PositionType::Absolute,
                left: px(column.x0),
                top: px(column.y1 - high),
                width: px(column.width()),
                height: px(high),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let side = high.max(pen.least(30.0, 24.0));
    let middle = column.width() * 0.5;
    let size = pen.size(17.0);
    let says = format!("{} / {}", leaf + 1, of);
    let half = pen.breadth_of(&says, 15.0) * 0.5;
    let top = (high - size * 1.25) * 0.5 / pen.s;
    pen.word(
        c,
        row,
        (pen::Hand::Sans, 15.0, pen::FADED),
        says,
        (pen::At::Left(middle - half), top),
    );
    let ways = [
        (
            leaf > 0,
            "\u{2039}",
            -1,
            "leaf-back",
            Phrase::RankedPrevPage,
        ),
        (
            leaf + 1 < of,
            "\u{203a}",
            1,
            "leaf-next",
            Phrase::RankedNextPage,
        ),
    ];
    for (_, sign, by, stop, says) in ways.into_iter().filter(|(there, ..)| *there) {
        let x = middle + f32::from(by) * (half + pen.px(14.0) + side * 0.5) - side * 0.5;
        let at = pen::boxed(c, row, (x, 0.0, side, high));
        pen.named(c, at, stop, Lead::Leaf(by), says.text(pen.lang));
        pen.word(
            c,
            at,
            (pen::Hand::Bold, 19.0, pen.ink),
            sign,
            (
                pen::At::Left((side - pen.breadth_of(sign, 19.0)) * 0.5),
                top - 1.0,
            ),
        );
    }
}

/// Lays the paper over the ink while a page turns, and moves a small page.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn veil(
    mut commands: Commands,
    reading: Res<Reading>,
    roots: Query<Entity, With<Root>>,
    veils: Query<(Entity, Option<&MaterialNode<PaperMaterial>>), With<Veil>>,
    materials: Option<ResMut<Assets<PaperMaterial>>>,
    mut pages: Query<(&Page, &mut UiTransform)>,
) {
    let Some(mount) = &reading.mount else {
        return;
    };
    let look: Look = reading.turner.look();
    for (page, mut at) in &mut pages {
        let off = match look.slide {
            Some((moves, _, off)) if page.place == moves => -off * (mount.window.0 + 20.0),
            _ => 0.0,
        };
        at.set_if_neq(UiTransform::from_translation(Val2::px(off, 0.0)));
    }
    let needed = !reading.turner.resting() && look.slide.is_none();
    if !needed {
        for (veil, _) in &veils {
            commands.entity(veil).try_despawn();
        }
        return;
    }
    let params = PaperParams::over(mount, mount.pixels(), &look);
    let Some((_, handle)) = veils.iter().next() else {
        if let Some(root) = roots.iter().next() {
            paper::papered(&mut commands, root, params, (Veil, ZIndex(Z_VEIL)));
        }
        return;
    };
    if let (Some(mut materials), Some(handle)) = (materials, handle)
        && let Some(mut material) = materials.get_mut(&handle.0)
    {
        material.params = params;
    }
}

/// How far a bookmark is drawn out from behind its page under the pointer or
/// the keys, and in how many seconds.
const RISE: f32 = 5.0;
const RISE_IN: f32 = 0.1;

/// Lifts the bookmark under the pointer or the keys.
fn rise(
    time: Res<Time>,
    reduce: Option<Res<ReduceMotion>>,
    keys: (Option<Res<InputFocus>>, Option<Res<InputFocusVisible>>),
    mut tabs: Query<(Entity, &Tab, Option<&Tilt>, &Hovered, &mut UiTransform)>,
) {
    let keyed = focused(&keys);
    let still = ReduceMotion::on(reduce.as_deref());
    for (entity, tab, tilt, hovered, mut at) in &mut tabs {
        let hot = !tab.open && (hovered.get() || keyed == Some(entity));
        let to = if hot { -RISE } else { 0.0 };
        let Val::Px(now) = at.translation.y else {
            continue;
        };
        let step = RISE * time.delta_secs() / RISE_IN;
        let next = if still {
            to
        } else {
            now + (to - now).clamp(-step, step)
        };
        // It keeps the tilt it was sewn in with.
        at.set_if_neq(UiTransform {
            translation: Val2::px(0.0, next),
            rotation: Rot2::degrees(tilt.map_or(0.0, |tilt| tilt.0)),
            ..UiTransform::IDENTITY
        });
    }
}

/// The stop the keys stand on, while that is shown.
fn focused(
    (focus, visible): &(Option<Res<InputFocus>>, Option<Res<InputFocusVisible>>),
) -> Option<Entity> {
    visible
        .as_ref()
        .is_some_and(|v| v.0)
        .then(|| focus.as_ref().and_then(|focus| focus.get()))
        .flatten()
}

/// The ink brackets round what is pointed at.
#[derive(Component)]
struct Brackets;

type Points<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Lead,
        &'static Point,
        &'static Stop,
        &'static Hovered,
        &'static ComputedNode,
        Has<Tab>,
    ),
>;

/// Says at the foot of its page what the pointed thing is, and marks it.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn point(
    mut commands: Commands,
    reading: Res<Reading>,
    fonts: Res<UiFonts>,
    keys: (Option<Res<InputFocus>>, Option<Res<InputFocusVisible>>),
    points: Points,
    feet: Query<(Entity, &Foot, &ChildOf)>,
    pages: Query<&Page>,
    marks: Query<Entity, With<Brackets>>,
    outlines: Query<Entity, (With<Point>, Added<Outline>)>,
    mut told: Local<Option<(Option<Entity>, Vec<Entity>)>>,
) {
    // Where the keys are is drawn by the book itself, not by the kit's ring.
    for ringed in &outlines {
        commands.entity(ringed).try_remove::<Outline>();
    }
    let Some(mount) = &reading.mount else {
        *told = None;
        return;
    };
    let keyed = focused(&keys);
    let hot = points
        .iter()
        .find(|(_, _, _, _, hovered, ..)| hovered.get())
        .or_else(|| keyed.and_then(|at| points.get(at).ok()))
        .or_else(|| {
            let tapped = reading.tapped?;
            points
                .iter()
                .find(|(_, _, point, stop, ..)| stop.id == tapped && point.note.is_some())
        });
    let at = hot.map(|(entity, ..)| entity);
    let here = reading.turner.look().shows;
    let shown: Vec<(Entity, Side, usize)> = feet
        .iter()
        .filter_map(|(foot, side, page)| {
            let page = pages.get(page.parent()).ok()?;
            Some((foot, side.0, page.place))
        })
        .collect();
    let all: Vec<Entity> = shown.iter().map(|(foot, ..)| *foot).collect();
    if told.as_ref() == Some(&(at, all.clone())) {
        return;
    }
    *told = Some((at, all));
    for mark in &marks {
        commands.entity(mark).try_despawn();
    }
    let note = hot.and_then(|(_, _, point, stop, ..)| {
        let side = if stop.id.starts_with("right") {
            Side::Right
        } else {
            Side::Left
        };
        point.note.as_ref().map(|note| (side, note))
    });
    for (foot, side, place) in shown {
        let column = usize::from(side == Side::Right);
        let Some(area) = mount.feet.get(column) else {
            continue;
        };
        let number = if mount.kind == Kind::Page {
            0
        } else {
            place * 2 + column + 1
        };
        let says = note
            .filter(|(on, _)| *on == side && place == here)
            .map(|(_, note)| note)
            .ok_or(number);
        paper::write_foot(
            &mut commands,
            (&fonts, reading.lang, mount),
            (foot, area.width()),
            says,
        );
    }
    if let Some((entity, lead, point, _, _, node, tab)) = hot {
        let size = node.size() * node.inverse_scale_factor();
        mark(
            &mut commands,
            entity,
            size,
            match lead {
                _ if tab => Mark::Brass,
                _ if point.brackets => Mark::Brackets,
                Lead::Note => Mark::None,
                _ if keyed == Some(entity) => Mark::Ink,
                _ => Mark::Wash,
            },
            (
                keyed == Some(entity),
                mount.point,
                paper::TONGUE_RIM * paper::stitch_of(mount.s, mount.point),
            ),
        );
    }
}

/// How a pointed thing is marked.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    None,
    /// Small corners of ink, round a drawing.
    Brackets,
    /// A line of ink round words the keys stand on.
    Ink,
    /// A breath of ink over words under the pointer.
    Wash,
    /// Brass round a bookmark the keys stand on.
    Brass,
}

fn mark(
    c: &mut Commands,
    on: Entity,
    size: Vec2,
    how: Mark,
    (keyed, point, rim): (bool, f32, f32),
) {
    let whole = |c: &mut Commands, outset: f32, edge: Color, width: f32, wash: Color| {
        let (outset, width) = (outset * point, width * point);
        c.spawn((
            ChildOf(on),
            Brackets,
            Node {
                position_type: PositionType::Absolute,
                left: px(-outset),
                top: px(-outset),
                width: px(size.x + outset * 2.0),
                height: px(size.y + outset * 2.0),
                border: UiRect::all(px(width)),
                border_radius: BorderRadius::all(px(4)),
                ..default()
            },
            BorderColor::all(edge),
            BackgroundColor(wash),
            Pickable::IGNORE,
        ));
    };
    match how {
        Mark::Wash => whole(c, 0.0, Color::NONE, 0.0, pen::INK.with_alpha(0.08)),
        Mark::Ink => whole(c, 0.0, pen::INK, 1.5, Color::NONE),
        Mark::Brass if keyed => {
            // A line of brass round the tongue itself: its rounded head and
            // its sides, open below where it goes in behind the page.
            let (line, out) = (2.0 * point, rim - 3.0 * point);
            let round = px(rim * 2.0 + 3.0 * point);
            c.spawn((
                ChildOf(on),
                Brackets,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(out),
                    top: px(out),
                    width: px(size.x - out * 2.0),
                    height: px(size.y - out),
                    border: UiRect {
                        bottom: px(0),
                        ..UiRect::all(px(line))
                    },
                    border_radius: BorderRadius::top(round),
                    ..default()
                },
                BorderColor::all(Color::srgb(0.96, 0.82, 0.50)),
                Pickable::IGNORE,
            ));
        }
        Mark::Brackets => {
            let (leg, line) = (10.0 * point, if keyed { 2.0 } else { 1.5 } * point);
            for (right, low) in [(false, false), (true, false), (false, true), (true, true)] {
                let edge = |on: bool| if on { px(line) } else { px(0) };
                c.spawn((
                    ChildOf(on),
                    Brackets,
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(if right { size.x - leg } else { 0.0 }),
                        top: px(if low { size.y - leg } else { 0.0 }),
                        width: px(leg),
                        height: px(leg),
                        border: UiRect {
                            left: edge(!right),
                            right: edge(right),
                            top: edge(!low),
                            bottom: edge(low),
                        },
                        ..default()
                    },
                    BorderColor::all(pen::INK.with_alpha(0.75)),
                    Pickable::IGNORE,
                ));
            }
        }
        Mark::None | Mark::Brass => {}
    }
}

/// Lays open what cuts a list down, by Enter on its word, where that is folded
/// away.
#[cfg(test)]
pub(super) fn lay_the_filters_open(world: &mut World) {
    let mut words = world.query::<(Entity, &Stop, &Lead)>();
    let word = words.iter(world).find(|(.., lead)| **lead == Lead::Unfold);
    if let Some((entity, &stop, _)) = word {
        world.write_message(Activated {
            entity,
            stop,
            by_key: true,
        });
    }
}

/// The chapters of a book that was told this, and what each says instead of
/// its content.
#[cfg(test)]
pub(super) fn said_instead(state: &LobbyState, told: &Told) -> Vec<(Chapter, Vec<Phrase>)> {
    let facts = gather(state, told, None, None, (Lists::ALL, &Facts::default()));
    let fonts = UiFonts::default();
    let mount = Mount::page((844.0, 390.0), Vec2::ZERO, 1.0);
    let pen = pen::Pen::on(&fonts, Lang::En, &mount);
    let said = |which| {
        let (groups, _) = leaves::chapter(which, &facts, None, &pen);
        assert!(!groups.is_empty(), "{which:?} is empty");
        groups.iter().filter_map(|group| group.says).collect()
    };
    leaves::marks(&facts)
        .into_iter()
        .map(|which| (which, said(which)))
        .collect()
}

/// Reads the open book once, for a measurement of what that costs.
#[cfg(test)]
pub(super) fn read_once(world: &World) {
    let state = world.resource::<LobbyState>();
    let lists = Lists {
        decks: state.reads(Chapter::Decks),
        games: state.reads(Chapter::Games),
    };
    let was = &world.resource::<Reading>().facts;
    let prefs = world.get_resource();
    std::hint::black_box(gather(state, world.resource(), prefs, None, (lists, was)));
}

/// Whether this lies in the book, so that a test can tell it from what lies
/// under it.
#[cfg(test)]
pub(super) fn holds(world: &World, entity: Entity) -> bool {
    std::iter::successors(Some(entity), |at| {
        world.get::<ChildOf>(*at).map(ChildOf::parent)
    })
    .any(|at| world.get::<Root>(at).is_some())
}

/// Brings the open bookmark into the window where the row is wider, and keeps
/// where somebody moved the row to.
fn strip(
    mut reading: ResMut<Reading>,
    mut rows: Query<(
        &mut TabRow,
        &mut ScrollPosition,
        &ComputedNode,
        &UiGlobalTransform,
        &Children,
    )>,
    marks: Query<(&Tab, &ComputedNode, &UiGlobalTransform)>,
) {
    for (mut row, mut scroll, node, at, children) in &mut rows {
        if !row.seen {
            let mark = children
                .iter()
                .filter_map(|child| marks.get(child).ok())
                .find(|(tab, ..)| tab.open);
            let Some((_, mark, lies)) = mark.filter(|_| node.size().x > 0.0) else {
                continue;
            };
            row.seen = true;
            let half = (node.size().x - mark.size().x) * 0.5;
            let off = lies.translation.x - at.translation.x;
            if off.abs() > half {
                // The middle of the row, as far as its ends allow.
                let most = (node.content_size().x - node.size().x).max(0.0);
                let scale = node.inverse_scale_factor();
                scroll.x = (scroll.x + off * scale).clamp(0.0, most * scale);
            }
        }
        if (reading.strip - scroll.x).abs() > 0.5 {
            reading.bypass_change_detection().strip = scroll.x;
        }
    }
}

/// Puts the keys where the book wants them once that is written.
fn settle_focus(
    mut reading: ResMut<Reading>,
    stops: Query<(Entity, &Stop, &Lead)>,
    focus: Option<ResMut<InputFocus>>,
) {
    let Some(want) = reading.want.filter(|_| reading.in_front()) else {
        return;
    };
    let Some(mut focus) = focus else { return };
    let order = reading.order();
    let mark = |at: usize| {
        stops
            .iter()
            .find(|(_, stop, _)| stop.table == order && stop.id == keys::MARKS[at])
            .map(|(entity, ..)| entity)
    };
    let stop = |id: &str| {
        stops
            .iter()
            .find(|(_, stop, _)| stop.table == order && stop.id == id)
            .map(|(entity, ..)| entity)
    };
    let open = || {
        let tabs = reading.tabs();
        tabs.iter().position(|c| *c == reading.chapter())
    };
    let to = match want {
        Want::Mark(at) => mark(at),
        Want::Stop(id) => stop(id),
        Want::LastRow => stops
            .iter()
            .filter(|(_, stop, _)| stop.table == order && keys::is_row(stop.id))
            .max_by_key(|(_, stop, _)| stop.id)
            .map(|(entity, ..)| entity),
        Want::Open => stops
            .iter()
            .find(|(_, stop, lead)| {
                stop.table == order
                    && matches!(
                        lead,
                        Lead::Press(Press::Header(super::header::HeaderPress::Return))
                    )
            })
            .map(|(entity, ..)| entity)
            .or_else(|| open().and_then(mark)),
    };
    if let Some(to) = to {
        focus.set(to, FocusCause::Navigated);
        reading.want = None;
    }
}
