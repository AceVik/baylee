//! What the draft page holds between two frames: the last reading, what the
//! player is choosing, and what was asked of the gateway.
use super::http::{Fault, Raw};
use crate::lobby::{Hub, LobbyState};
use baylee_cards::draft::{
    DraftLobby, DraftPhase, DraftSet, DraftSource, DraftStandings, DraftTable, DraftView,
    ProductKind,
};
use baylee_client_core::social::{self, Invitation, Key, Offer};
use baylee_client_core::{
    i18n::Phrase,
    lobby::{
        Field,
        draft::{DraftDesk, SetShelf, journey::Journey, pool::Order},
    },
};
use baylee_core::ids::CardIndex;
use bevy::math::Vec2;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use web_time::Instant;

pub(super) type Reply = Arc<Mutex<Option<Result<DraftLobby, Fault>>>>;

/// The parts of the door.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tab {
    /// Sets with their real boosters.
    #[default]
    Sets,
    /// Packs dealt from the cards Baylee has.
    Baylee,
    /// A list of the player's own.
    Cube,
    /// The open pods, where they do not fit beside the list.
    Pods,
}

/// A set's code, small enough to travel in a press.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct SetCode([u8; 5]);

/// As the harness names it: `Draft(Set(DRK))`.
impl std::fmt::Debug for SetCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl SetCode {
    pub(super) fn of(code: &str) -> Option<Self> {
        let mut bytes = [0; 5];
        bytes
            .get_mut(..code.len())?
            .copy_from_slice(code.as_bytes());
        Some(Self(bytes))
    }

    pub(super) fn as_str(&self) -> &str {
        let end = self.0.iter().position(|b| *b == 0).unwrap_or(5);
        std::str::from_utf8(&self.0[..end]).unwrap_or_default()
    }
}

/// One card of the open pack. A press made for an older pack fits no later
/// one.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Slot {
    pub round: u8,
    pub pick: u8,
    pub index: usize,
}

/// As the harness names it: `Draft(Choose(1.5.0))`, the pack, the pick and
/// the card.
impl std::fmt::Debug for Slot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.round, self.pick, self.index)
    }
}

/// A card that stands in a list and can be read large there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Spot {
    /// One of the cards the chosen set is shown by.
    Fan(usize),
    /// The newest card of the pool.
    Last,
    /// A row of the pool, or of the deck that stands.
    Row(usize),
}

/// A question that has to be answered before its action happens
/// (`confirm::Destructive::Draft`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Ask {
    /// Leave the pod or the draft.
    Leave,
    /// Register the deck for good.
    Ready,
    /// Put the suggested deck in place of the player's own.
    Suggest,
}

/// The choice of what to draft.
#[derive(Default)]
pub(super) struct Door {
    pub tab: Tab,
    pub product: Option<ProductKind>,
    pub chaos: Vec<SetCode>,
    /// The decade the list is cut to.
    pub decade: Option<u16>,
    pub chosen: Option<SetCode>,
    /// How often the list was made longer by scrolling to its end.
    pub more: usize,
    pub seats: Option<usize>,
    /// The chosen set's sheet stands open, on a window with one column.
    pub sheet: bool,
    pub deck: Option<String>,
    pub cube: Vec<String>,
    /// The pod that would not take the player, and why.
    pub refused: Option<(String, String)>,
    /// The locked pod whose password is asked for: its id and its name.
    pub asks: Option<(String, String)>,
}

/// What was asked of the gateway.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum What {
    /// The state of things, unasked by the player.
    Read,
    /// One card.
    Pick,
    /// A chair in this pod.
    Join(String),
    /// The way out, for good.
    Leave,
    /// The deck, handed in by the player or for them in the last seconds.
    Deck,
    /// Everything else the player pressed.
    Act,
}

pub(super) struct InFlight {
    pub reply: Reply,
    pub what: What,
    pub age: f32,
}

impl InFlight {
    pub fn writing(&self) -> bool {
        self.what != What::Read
    }
}

/// A list that is read beside the draft itself.
#[derive(Default)]
pub(super) struct Side {
    pub reply: Option<Raw>,
    pub age: f32,
    /// It did not arrive.
    pub failed: bool,
}

/// The table of results, once the matches run.
#[derive(Default)]
pub(super) struct Board {
    pub rows: DraftStandings,
    /// This gateway keeps none.
    pub missing: bool,
    pub side: Side,
}

#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // independent facts about one page
pub(in crate::lobby) struct Desk {
    pub(super) open: bool,
    pub(super) epoch: u64,
    pub(super) session: u64,
    /// This session's draft was asked about once, for the lobby's strip.
    pub(super) asked: bool,
    pub(super) request: Option<InFlight>,
    pub(super) interval: f32,
    pub(super) data: DraftLobby,
    pub(super) version: u64,
    pub(super) edit: DraftDesk,
    pub(super) door: Door,
    /// The pod a friend invited to and what opens it, until they are sent.
    pub(super) invited: Option<(String, social::Door)>,
    /// The password of the pod this player waits in, where they set or typed it, for
    /// the friends they invite; and the one a request on its way was sent with.
    pub(super) key: Option<(String, Key)>,
    pub(super) key_asked: Option<Key>,
    pub(super) shelf: SetShelf,
    /// The newest complete set: the one the door shows until another is chosen.
    pub(super) newest: Option<SetCode>,
    pub(super) shelf_side: Side,
    pub(super) board: Board,
    pub(super) paste: bool,
    pub(super) error: String,
    /// The error is a background reading's, so the next one that arrives
    /// takes it back; a refused action's stands until the next press.
    pub(super) unreached: bool,
    /// This gateway has no drafts at all: nothing is offered and nothing is
    /// asked again until the page is opened anew.
    pub(super) absent: bool,
    /// Readings in a row that did not arrive.
    pub(super) failures: u8,
    /// The draft whose changed deck was sent as the time ran out: once,
    /// whatever came of it.
    pub(super) in_time: Option<String>,
    /// When the time the gateway last named runs out, by this device's
    /// clock: in another game nobody counts [`Self::clock`] down.
    pub(super) ends: Option<Instant>,
    /// The match the draft has put this player into, as last heard: what
    /// follows it is the next round here.
    pub(super) game: Option<String>,
    /// The building time ran out before the player was ready.
    pub(super) ran_out: bool,
    pub(super) journey: Journey,
    /// The card chosen but not taken yet.
    pub(super) card: Option<usize>,
    /// The chosen card is shown large without a pointer over it.
    pub(super) look: bool,
    /// The card of a list that is shown large without a pointer over it.
    pub(super) reading: Option<Spot>,
    /// The player was somewhere else since the last reading of the draft.
    pub(super) turned_away: bool,
    /// A pick came too late for its pack.
    pub(super) moved: bool,
    /// The pod is gone from the gateway.
    pub(super) vanished: Option<Phrase>,
    pub(super) order: Order,
    pub(super) pool_open: bool,
    /// Seconds left, counted on between two readings.
    pub(super) clock: Option<f32>,
    /// Cards in a full pack of this round.
    pub(super) size: usize,
    /// The room the pack stands in, once it was laid out.
    pub(super) area: Option<Vec2>,
    pub(super) window: Vec2,
    /// The page has one column: what stands beside the list elsewhere opens
    /// as a sheet.
    pub(super) single: bool,
    /// The last thing that pointed was a finger.
    pub(super) touch: bool,
    /// How far the sideways row was moved.
    pub(super) along: f32,
    /// A long press showed a card: letting go of it chooses nothing.
    pub(super) held: bool,
    /// Seconds since a card was chosen.
    pub(super) since: f32,
    /// The builder opened once by itself for this deck.
    pub(super) opened: bool,
    /// The deck before its lands were filled up, and how long the way back
    /// stands open.
    pub(super) undo: Option<(Vec<CardIndex>, f32)>,
    /// The finished deck was put into the player's library.
    pub(super) saved: bool,
}

impl LobbyState {
    /// The draft this player waits in, while a friend can be invited to it.
    pub(crate) fn draft_takes_friends(&self) -> Option<String> {
        self.draft
            .takes_friends()
            .filter(|_| self.draft.owned(self) && Desk::reachable(self))
            .map(str::to_owned)
    }
}

impl LobbyState {
    /// The same as an invitation, for a friend whom only Baylee Central knows.
    pub(crate) fn draft_offer(&self) -> Option<Invitation> {
        let id = self.draft_takes_friends()?;
        let room = &self.draft.data.current.as_ref()?.room;
        let key = self.draft.key.as_ref().filter(|(at, _)| *at == id);
        Invitation::new(
            &self.gateway,
            &id,
            &room.name,
            Offer::Draft,
            room.locked,
            key.map(|(_, key)| key.clone()),
        )
    }
}

impl Desk {
    pub(super) fn owned(&self, state: &LobbyState) -> bool {
        self.epoch == state.gateway_epoch && self.session == state.lobby.session_serial()
    }

    /// Whether a draft can be played in this session at all.
    pub(super) fn reachable(state: &LobbyState) -> bool {
        state.lobby.token().is_some() && !state.lobby.offline()
    }

    /// Whether this gateway has drafts to start, as far as it was asked.
    pub(in crate::lobby) fn offered(&self, state: &LobbyState) -> bool {
        Self::reachable(state) && !self.absent
    }

    /// Whether this gateway opens such packs; an ordinary draft names no
    /// product. The list of sets says the others.
    pub(in crate::lobby) fn opens(&self, state: &LobbyState, product: Option<ProductKind>) -> bool {
        self.offered(state) && product.is_none_or(|product| self.shelf.offers(product))
    }

    /// Whether its page was opened, whatever lies over it.
    pub(in crate::lobby) const fn opened_page(&self) -> bool {
        self.open
    }

    pub(in crate::lobby) fn visible(&self, state: &LobbyState) -> bool {
        self.open
            && self.owned(state)
            && Self::reachable(state)
            && (state.hub == Hub::Tables || state.hub == Hub::Play && !state.book_open())
    }

    /// Whether the door's search box is on the page.
    pub(in crate::lobby) fn searches(&self, state: &LobbyState) -> bool {
        self.visible(state)
            && !self.absent
            && self.data.current.is_none()
            && matches!(self.door.tab, Tab::Sets | Tab::Baylee)
            && !self.sheet_up()
            && self.door.asks.is_none()
    }

    /// Whether a password box is on the page: a new pod's, or the one that
    /// asks for a locked pod's. A gateway from before passwords has neither.
    pub(in crate::lobby) fn takes_a_password(&self, state: &LobbyState) -> bool {
        self.visible(state)
            && !self.absent
            && self.data.doors
            && self.data.current.is_none()
            && (self.door.asks.is_some()
                || match self.door.tab {
                    Tab::Cube => true,
                    Tab::Sets | Tab::Baylee => !self.single || self.door.sheet,
                    Tab::Pods => false,
                })
    }

    /// The pod this player waits in, while a friend can be invited to it.
    fn takes_friends(&self) -> Option<&str> {
        let table = self.data.current.as_ref()?;
        (self.data.doors
            && !self.absent
            && table.view.is_none()
            && table.room.players.len() < table.room.seats)
            .then_some(table.room.id.as_str())
    }

    /// Whether `game` is this draft's own match: what follows it is the next
    /// round here, never another game at the same table.
    pub(in crate::lobby) fn plays(&self, game: &str) -> bool {
        self.game.as_deref() == Some(game)
    }

    /// Takes the time left and the match from an answer. The last match
    /// stays known when the next round has none yet: its end may still be on
    /// the screen.
    pub(super) fn noted(&mut self, data: &DraftLobby) {
        let table = data.current.as_ref();
        self.ends = table
            .and_then(|table| table.seconds_left)
            .and_then(|left| Instant::now().checked_add(Duration::from_secs(left)));
        if let Some(game) = table.and_then(|table| table.game_id.as_ref()) {
            self.game = Some(game.clone());
        }
    }

    /// Whether the chosen set stands in a sheet over the list.
    pub(super) fn sheet_up(&self) -> bool {
        self.single && self.door.sheet && self.data.current.is_none()
    }

    /// Whether the pool stands in a sheet over the pack.
    pub(super) fn pool_up(&self) -> bool {
        self.single && self.pool_open && self.picking().is_some()
    }

    /// Whether a sheet of the draft stands over its page.
    pub(in crate::lobby) fn sheet(&self) -> Option<&'static str> {
        if self.door.asks.is_some() {
            Some("draft_password")
        } else if self.sheet_up() {
            Some("draft_set")
        } else if self.pool_up() {
            Some("draft_pool")
        } else {
            None
        }
    }

    /// The page closed. The draft goes on, and so does everything about it:
    /// whoever looks into their library for a moment comes back to the deck
    /// as they left it. Another session never sees it.
    pub(super) fn closed(self, state: &LobbyState) -> Self {
        if self.owned(state) {
            Self {
                open: false,
                look: false,
                reading: None,
                pool_open: false,
                door: Door::default(),
                error: String::new(),
                unreached: false,
                paste: false,
                ..self
            }
        } else {
            Self::default()
        }
    }

    pub(super) fn reopened(self, state: &LobbyState) -> Self {
        Self {
            open: true,
            epoch: state.gateway_epoch,
            session: state.lobby.session_serial(),
            // A gateway without drafts is asked again: it may be newer now.
            asked: self.asked && !self.absent,
            ..self.closed(state)
        }
    }

    /// The seat's own reading, once the cards are dealt.
    pub(super) fn view(&self) -> Option<&DraftView> {
        self.data.current.as_ref()?.view.as_ref()
    }

    /// The player's own chair. Before the cards are dealt the gateway only says
    /// who is the host, so a guest is found by name.
    pub(super) fn own_chair(&self, state: &LobbyState) -> Option<usize> {
        let table = self.data.current.as_ref()?;
        if let Some(view) = &table.view {
            return Some(view.seat);
        }
        if table.host {
            return Some(0);
        }
        let own = crate::lobby::header::handle(state)?;
        table.room.players.iter().position(|name| *name == own)
    }

    /// Whether the cards are dealt.
    pub(in crate::lobby) fn dealt(&self) -> bool {
        self.view().is_some()
    }

    /// The reading while packs go round.
    pub(super) fn picking(&self) -> Option<&DraftView> {
        self.view().filter(|v| v.phase == DraftPhase::Picking)
    }

    /// Whether the page is a running draft: it takes the whole window.
    pub(in crate::lobby) fn fills(&self, state: &LobbyState) -> bool {
        self.visible(state) && self.data.current.is_some()
    }

    /// Whether something the player asked for is on its way. Nothing else can
    /// be asked until it is answered.
    pub(super) fn sending(&self) -> bool {
        self.request.as_ref().is_some_and(InFlight::writing)
    }

    /// Whether the draft is over and only its table of results is left.
    pub(in crate::lobby) fn finished(&self) -> bool {
        self.data.current.as_ref().is_some_and(|table| table.done)
    }

    /// Whether the line to the gateway is down in a running draft.
    pub(super) fn line_down(&self) -> bool {
        self.failures > 0 && self.data.current.is_some()
    }

    /// The whole length of the timer that runs, as the gateway says it. The
    /// numbers here are those of a gateway that does not.
    pub(super) fn full_time(&self) -> f32 {
        let said = |seconds: Option<u32>, usual: u32| {
            #[allow(clippy::cast_precision_loss)] // seconds, never that many
            let full = seconds.unwrap_or(usual) as f32;
            full
        };
        match self.view().map(|v| v.phase) {
            Some(DraftPhase::Building) => said(self.shelf.build_seconds(), 600),
            Some(DraftPhase::Complete) => said(None, 120),
            _ => said(self.shelf.pick_seconds(), 60),
        }
    }

    /// Takes a reading in. `known` is how much of the pool an earlier visit
    /// had seen.
    pub(super) fn apply(&mut self, data: DraftLobby, known: Option<(String, usize)>) {
        if self.data.rooms != data.rooms {
            self.version = self.version.wrapping_add(1);
        }
        let id = |data: &DraftLobby| data.current.as_ref().map(|t| t.room.id.clone());
        let (before, after) = (id(&self.data), id(&data));
        if before != after {
            self.vanished = before.as_ref().filter(|_| after.is_none()).map(|_| {
                if self.dealt() {
                    Phrase::DraftGone
                } else {
                    Phrase::DraftPodClosed
                }
            });
            self.ran_out = false;
            self.opened = false;
            self.undo = None;
            self.saved = false;
            self.card = None;
            self.look = false;
            self.reading = None;
            self.moved = false;
            self.pool_open = false;
            self.size = 0;
            self.clock = None;
            self.board = Board::default();
            self.door = Door::default();
            self.journey = Journey::default();
        }
        if let Some(table) = &data.current {
            self.note(table, known, before == after);
        }
        // A match or a round that ended is in the table at once, and not when
        // its next reading is due: the last one names the winner.
        let match_of = |data: &DraftLobby| {
            let table = data.current.as_ref()?;
            Some((table.round, table.done, table.game_id.clone()))
        };
        if match_of(&self.data) != match_of(&data) {
            self.board.side.age = f32::INFINITY;
        }
        let step = |data: &DraftLobby| {
            data.current
                .as_ref()
                .and_then(|t| t.view.as_ref())
                .map(|v| (v.phase, v.round, v.pick))
        };
        if step(&self.data) != step(&data) {
            self.card = None;
            self.look = false;
            self.reading = None;
            self.along = 0.;
            self.moved = false;
            self.clock = None;
        }
        self.edit.sync(&data);
        self.data = data;
    }

    fn note(&mut self, table: &DraftTable, known: Option<(String, usize)>, same: bool) {
        let known = known.and_then(|(id, n)| (id == table.room.id).then_some(n));
        self.journey.read(table, known, !self.turned_away);
        let Some(view) = &table.view else { return };
        if view.phase == DraftPhase::Picking && !view.pack.is_empty() {
            self.size = view.pack.len() + usize::from(view.pick) - 1;
        }
        let ready = |view: &DraftView| view.ready.get(view.seat) == Some(&true);
        // The deck was registered, and not because this player said so.
        if same
            && view.phase != DraftPhase::Picking
            && self
                .view()
                .is_some_and(|before| before.phase == DraftPhase::Building && !ready(before))
            && (view.phase == DraftPhase::Complete || ready(view))
            && self.clock.is_some_and(|left| left < 1.5)
            && self.in_time.as_ref() != Some(&table.room.id)
        {
            self.ran_out = true;
        }
    }

    /// Takes the seconds of a reading over. The clock on the page is not set
    /// back by a reading that was on its way for a moment.
    pub(super) fn wind(&mut self, left: Option<u64>) {
        #[allow(clippy::cast_precision_loss)] // seconds, never that many
        let left = left.map(|s| s as f32);
        self.clock = match (self.clock, left) {
            (Some(shown), Some(said)) if said > shown && said - shown < 2.0 => Some(shown),
            (_, said) => said,
        };
    }

    /// The sets the list shows, newest first.
    pub(super) fn sets(&self, state: &LobbyState) -> Vec<&DraftSet> {
        let [real, unfinished] = self.shelf.search(state.lobby.field(Field::DraftSearch));
        let mut sets = match self.door.tab {
            Tab::Sets => real,
            Tab::Baylee => unfinished,
            Tab::Cube | Tab::Pods => Vec::new(),
        };
        if let Some(decade) = self.door.decade {
            sets.retain(|set| {
                set.year()
                    .parse::<u16>()
                    .is_ok_and(|year| year / 10 * 10 == decade)
            });
        }
        sets
    }

    /// The chosen set. The door opens with the newest one, so that it shows
    /// what a draft is made of before anything was pressed.
    pub(super) fn choice(&self) -> Option<SetCode> {
        let newest = self.newest.filter(|_| self.door.tab == Tab::Sets);
        self.door.chosen.or(newest)
    }

    pub(super) fn chosen_set(&self) -> Option<&DraftSet> {
        self.shelf.get(self.choice()?.as_str())
    }

    /// Cards in the chosen cube, copies counted.
    pub(super) fn cube_cards(&self, state: &LobbyState) -> Option<usize> {
        if let Some(id) = &self.door.deck {
            let deck = state.lobby.decks().iter().find(|deck| deck.id == *id)?;
            return Some((deck.copies + deck.side_copies) as usize);
        }
        (!self.door.cube.is_empty()).then(|| {
            self.door
                .cube
                .iter()
                .map(|row| {
                    if baylee_cards::decks::by_name(row).is_some() {
                        return 1;
                    }
                    baylee_core::deckrow::parse(row).map_or(1, |row| row.count as usize)
                })
                .sum()
        })
    }

    pub(super) fn seats(&self) -> usize {
        let count = self.door.seats.unwrap_or(8);
        if self.door.product == Some(ProductKind::Sealed) {
            count
        } else {
            count.next_multiple_of(2)
        }
    }

    /// What Create sends: the source, the pod's name and the deck whose
    /// cards are to be read first.
    pub(super) fn product(
        &self,
        state: &LobbyState,
    ) -> Option<(DraftSource, String, Option<String>)> {
        let name = |p: Phrase| p.text(state.lobby.lang()).to_owned();
        match self.door.tab {
            Tab::Baylee if self.door.chosen.is_none() => Some((
                DraftSource::Baylee { set: None },
                name(Phrase::DraftBaylee),
                None,
            )),
            Tab::Sets | Tab::Baylee => {
                let set = self.chosen_set()?;
                if let Some(kind) = self.door.product {
                    if self.door.tab != Tab::Sets || !self.shelf.offers(kind) || !set.full_size() {
                        return None;
                    }
                    return match kind {
                        ProductKind::Sealed => Some((
                            DraftSource::Sealed {
                                set: set.code.clone(),
                            },
                            format!("{} · {}", name(Phrase::DraftSealed), set.name),
                            None,
                        )),
                        ProductKind::Chaos => {
                            let sets = match self.door.chaos.as_slice() {
                                [] => None,
                                [a, b, c]
                                    if self.door.chaos.iter().all(|code| {
                                        self.shelf
                                            .get(code.as_str())
                                            .is_some_and(DraftSet::full_size)
                                    }) =>
                                {
                                    Some([a, b, c].map(|code| code.as_str().to_owned()))
                                }
                                _ => return None,
                            };
                            Some((DraftSource::Chaos { sets }, name(Phrase::DraftChaos), None))
                        }
                        _ => None,
                    };
                }
                Some((self.shelf.source(set)?, set.name.clone(), None))
            }
            Tab::Cube => {
                if self.cube_cards(state)? < self.seats() * CUBE_EACH {
                    return None;
                }
                Some((
                    DraftSource::Cube {
                        cards: self.door.cube.clone(),
                    },
                    name(Phrase::DraftCube),
                    self.door.deck.clone(),
                ))
            }
            Tab::Pods => None,
        }
    }
}

/// Tiles the list of sets begins with, and that each scroll to its end adds.
/// Hundreds of sets drawn at once would make every press on the page slow.
pub(super) const TILES: usize = 60;

/// Cards of a cube each player opens.
pub(super) const CUBE_EACH: usize = 45;
