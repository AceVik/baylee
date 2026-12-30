//! What a pencil at this seat could have recorded. A page counts copies by
//! rules identity. A handle is never used to follow a card through a move.
use super::{CardIdentity, LogEntry, LogEvent, LogObject, PlayerId, PlayerView};
use baylee_core::ids::CardIndex;
use baylee_view::{LogZone, SeenIn};
use std::collections::BTreeMap;

/// One copy a player has seen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Note {
    /// The printing most recently shown.
    pub card: CardIdentity,
    /// Turn of the sighting.
    pub turn: u32,
    /// Last known place, if any.
    pub zone: Option<LogZone>,
    /// Whether the copy can still be placed there.
    pub certain: bool,
}

/// Cards seen from one seat.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Page {
    /// One row per distinguishable copy.
    pub cards: Vec<Note>,
    /// Initial public count when known.
    pub deck_size: Option<u32>,
    last_hand: Option<u32>,
    balance: i64,
}

impl Page {
    /// Hand sightings still worth showing, including uncertain ones.
    pub fn hand(&self) -> impl Iterator<Item = &Note> {
        self.cards.iter().filter(|n| n.zone == Some(LogZone::Hand))
    }

    /// The hand view excludes guesses. The eye still shows every sighting.
    pub fn known_hand(&self) -> impl Iterator<Item = &Note> {
        self.hand().filter(|n| n.certain)
    }

    fn forget_hand(&mut self, empty: bool) {
        for note in self
            .cards
            .iter_mut()
            .filter(|n| n.zone == Some(LogZone::Hand))
        {
            note.certain = false;
            if empty {
                note.zone = None;
            }
        }
    }

    fn find(&mut self, index: CardIndex, zone: Option<LogZone>) -> Option<&mut Note> {
        self.cards
            .iter_mut()
            .find(|n| n.card.index == index && n.zone == zone)
    }

    fn record(&mut self, card: CardIdentity, turn: u32, zone: Option<LogZone>) {
        let existed = self.cards.iter().any(|n| n.card.index == card.index);
        if zone.is_none() && existed {
            return;
        }
        let note = Note {
            card,
            turn,
            zone,
            certain: zone.is_some(),
        };
        if let Some(old) = self.find(card.index, None) {
            *old = note;
        } else {
            self.cards.push(note);
        }
    }

    fn moved(
        &mut self,
        object: &LogObject,
        turn: u32,
        from: Option<LogZone>,
        to: LogZone,
        public: bool,
    ) {
        let leaves = from == Some(LogZone::Hand);
        if from == Some(LogZone::Library) && (!public || !matches!(object, LogObject::Known { .. }))
        {
            for n in self
                .cards
                .iter_mut()
                .filter(|n| n.zone == Some(LogZone::Library))
            {
                n.zone = None;
                n.certain = false;
            }
        }
        self.balance += i64::from(to == LogZone::Hand) - i64::from(leaves);
        let LogObject::Known {
            card: Some(card), ..
        } = object
        else {
            if leaves {
                self.forget_hand(false);
            }
            return;
        };
        // A private draw tells us nothing about what others know. A hidden
        // departure stays hidden even to the notebook of the hand's owner.
        if !public {
            if leaves {
                self.forget_hand(false);
            }
            return;
        }
        let note = Note {
            card: *card,
            turn,
            zone: Some(to),
            certain: true,
        };
        if let Some(old) = self.find(card.index, from.or(Some(LogZone::Hand))) {
            *old = note;
        } else if let Some(old) = self
            .cards
            .iter_mut()
            .find(|n| n.card.index == card.index && !n.certain)
        {
            *old = note;
        } else {
            self.record(*card, turn, Some(to));
        }
    }

    // Two copies shown together prove there are two. A second sighting
    // under another handle on its own does not.
    fn shown(&mut self, card: CardIdentity, turn: u32, zone: Option<LogZone>, copy: usize) {
        let repeated = self
            .cards
            .iter_mut()
            .filter(|n| {
                n.card.index == card.index && (zone.is_none() || (n.certain && n.zone == zone))
            })
            .nth(copy);
        if let Some(old) = repeated {
            old.card = card;
            old.turn = turn;
            return;
        }
        let note = Note {
            card,
            turn,
            zone,
            certain: zone.is_some(),
        };
        if zone.is_some()
            && let Some(old) = self
                .cards
                .iter_mut()
                .find(|n| !n.certain && n.card.index == card.index)
        {
            *old = note;
        } else {
            self.cards.push(note);
        }
    }

    fn reconcile(&mut self, count: u32) {
        if count == 0 {
            self.forget_hand(true);
        } else if self
            .last_hand
            .is_some_and(|last| i64::from(last) + self.balance > i64::from(count))
            || self.known_hand().count() > usize::try_from(count).unwrap_or(usize::MAX)
        {
            self.forget_hand(false);
        }
        self.last_hand = Some(count);
        self.balance = 0;
    }
}

/// Per-game observations, discarded on a replay jump.
#[derive(Clone, Default, Debug)]
pub struct Notebook {
    pages: BTreeMap<PlayerId, Page>,
    /// The seat the player is reading.
    pub open: Option<PlayerId>,
    /// Show just the hand.
    pub hand_only: bool,
    /// Cards kept beside their seats.
    pub pins: Vec<(PlayerId, CardIdentity)>,
    /// Changes to what is drawn.
    pub revision: u64,
}

impl Notebook {
    pub(super) fn changed_since(&mut self, before: &Self) {
        // A reconnect in a later turn no longer has the starting counts.
        // A replay seek replaces the whole notebook before it reaches here.
        for (seat, page) in &mut self.pages {
            if page.deck_size.is_none() {
                page.deck_size = before.page(*seat).and_then(|p| p.deck_size);
            }
        }
        self.revision = before.revision.wrapping_add(u64::from(
            self.pages != before.pages || self.pins != before.pins,
        ));
    }

    /// The given player's observations.
    #[must_use]
    pub fn page(&self, player: PlayerId) -> Option<&Page> {
        self.pages.get(&player)
    }

    /// Turn to a player's hand or whole deck.
    pub fn open(&mut self, player: PlayerId, hand: bool) {
        self.open = Some(player);
        self.hand_only = hand;
    }

    /// Toggle a pin. A fifth pin leaves all four in place.
    pub fn pin(&mut self, player: PlayerId, card: CardIdentity) {
        if let Some(i) = self
            .pins
            .iter()
            .position(|(p, c)| *p == player && c.index == card.index)
        {
            self.pins.remove(i);
        } else if self.pins.len() < 4 {
            self.pins.push((player, card));
        }
        self.revision += 1;
    }

    pub(super) fn previous(&self, player: PlayerId, card: CardIdentity) -> Option<u32> {
        self.page(player)?
            .cards
            .iter()
            .filter(|n| n.card.index == card.index)
            .map(|n| n.turn)
            .max()
    }

    pub(super) fn read(&mut self, line: &LogEntry, viewer: PlayerId, shown: bool) {
        use LogEvent as E;
        use LogZone as Z;
        let turn = line.turn;
        let mut moved = |player, object: &LogObject, from, to| {
            let public = shown
                || (player != viewer && !matches!(object, LogObject::FaceDown { .. }))
                || !matches!(from, Some(Z::Library | Z::Hand | Z::Exile) | None)
                || matches!(to, Z::Graveyard | Z::Stack | Z::Battlefield | Z::Command);
            if public
                && let LogObject::Known {
                    card: Some(card), ..
                } = object
            {
                self.pins
                    .retain(|(p, c)| *p != player || c.index != card.index);
            }
            self.pages
                .entry(player)
                .or_default()
                .moved(object, turn, from, to, public);
        };
        match &line.event {
            E::Revealed {
                player,
                cards,
                reveal_context,
            } => {
                let page = self.pages.entry(*player).or_default();
                let mut copies = BTreeMap::new();
                for object in cards {
                    let LogObject::Known {
                        card: Some(card), ..
                    } = object
                    else {
                        continue;
                    };
                    let copy = copies.entry(card.index).or_insert(0);
                    if let Some(zone) = reveal_context.origin
                        && !page
                            .cards
                            .iter()
                            .any(|n| n.card.index == card.index && n.zone == Some(zone))
                    {
                        self.pins
                            .retain(|(p, c)| *p != *player || c.index != card.index);
                    }
                    page.shown(*card, turn, reveal_context.origin, *copy);
                    *copy += 1;
                }
            }
            E::Moved {
                owner,
                object,
                from,
                to,
                ..
            } => moved(*owner, object, Some(*from), *to),
            E::Cast {
                player,
                spell,
                from,
            }
            | E::LandPlayed {
                player,
                land: spell,
                from,
            } => {
                moved(
                    from.map_or(*player, |f| f.owner),
                    spell,
                    from.map(|f| f.zone),
                    if matches!(line.event, E::Cast { .. }) {
                        Z::Stack
                    } else {
                        Z::Battlefield
                    },
                );
            }
            E::Discarded { player, card } => moved(*player, card, Some(Z::Hand), Z::Graveyard),
            E::Drew { player, cards } => {
                // The host folds revealed library tops into the draw. Only
                // an observer can distinguish those from ordinary draws.
                for card in cards {
                    moved(*player, card, Some(Z::Library), Z::Hand);
                }
            }
            E::Mulliganed { player } => self.pages.entry(*player).or_default().forget_hand(true),
            _ => {}
        }
    }

    // Public permanents, including a spell that resolved without a Moved
    // line, are authoritative. Reuse an existing copy before adding one.
    pub(super) fn observe(&mut self, view: &PlayerView) {
        use LogZone as Z;
        for seat in &view.seats {
            let page = self.pages.entry(seat.player).or_default();
            if view.turn <= 1
                && page.deck_size.is_none()
                && view.battlefield.is_empty()
                && view.graveyards.iter().all(Vec::is_empty)
                && view.exile.iter().all(Vec::is_empty)
                && view.stack.is_empty()
            {
                page.deck_size = seat
                    .library_count
                    .checked_add(seat.hand_count)
                    .filter(|n| *n > 0);
            }
            page.reconcile(seat.hand_count);
            for n in &mut page.cards {
                if matches!(
                    n.zone,
                    Some(Z::Battlefield | Z::Exile | Z::Graveyard | Z::Command | Z::Stack)
                ) {
                    n.zone = None;
                    n.certain = false;
                }
            }
        }
        for seen in view.identities().filter(|s| !s.face_down) {
            let Some(player) = seen.owner else { continue };
            if view
                .seats
                .iter()
                .find(|s| s.player == player)
                .is_some_and(|s| s.commanders.iter().any(|c| Some(c.object) == seen.object))
            {
                continue;
            }
            let zone = match seen.zone {
                SeenIn::Battlefield => Z::Battlefield,
                SeenIn::Graveyard => Z::Graveyard,
                SeenIn::Exile => Z::Exile,
                SeenIn::Command => Z::Command,
                SeenIn::Stack => Z::Stack,
                // A private look at the top is granted only to the owner
                // (casting::library_top_visible_to). Other tops are public.
                SeenIn::LibraryTop if player != view.seat => {
                    self.pages.entry(player).or_default().shown(
                        seen.card,
                        view.turn,
                        Some(Z::Library),
                        0,
                    );
                    continue;
                }
                _ => continue,
            };
            let page = self.pages.entry(player).or_default();
            if let Some(note) = page.find(seen.card.index, None) {
                note.zone = Some(zone);
                note.card = seen.card;
                note.certain = true;
            } else if let Some(note) = page
                .cards
                .iter_mut()
                .find(|n| n.card.index == seen.card.index && !n.certain)
            {
                self.pins
                    .retain(|(p, c)| *p != player || c.index != seen.card.index);
                note.zone = Some(zone);
                note.turn = view.turn;
                note.certain = true;
            } else {
                page.record(seen.card, view.turn, Some(zone));
            }
        }
        for shared in view.shared_hands.iter().filter(|h| h.public) {
            let page = self.pages.entry(shared.player).or_default();
            // Some rules expose just one card. Only a full public hand
            // supersedes all previous sightings.
            if page.last_hand.and_then(|n| usize::try_from(n).ok()) == Some(shared.cards.len()) {
                page.forget_hand(true);
            }
            let mut copies = BTreeMap::new();
            for hand in &shared.cards {
                let copy = copies.entry(hand.card.index).or_insert(0);
                page.shown(hand.card, view.turn, Some(Z::Hand), *copy);
                *copy += 1;
            }
        }
    }
}
