//! What the assistant is told of a list of cards, and what its answer means
//! there (`docs/client/zones.md` §"The zone dialog").
//!
//! The ask is built from the seat's own view and nothing else, so it holds
//! what the player sees and no more. Cards go as the catalogue's own entries,
//! never as text; seats are numbers; a face-down card, a token and a card the
//! catalogue does not list are only counted. The answer marks rows and says a
//! few sentences: it chooses nothing.

use super::{LogCard, LogFinish};
use crate::Interaction;
use crate::browser::BrowseRow;
use crate::interaction::SumTally;
use baylee_core::ids::ObjectId;
use baylee_engine::choice::{ArrangePrompt, ChoicePrompt, Pending};
use baylee_view::{CardIdentity, Finish, GameStatic, PlayerView, PublicObject};
pub use central_api::assistant::zone::{
    Board, MAX_CARDS, MAX_CHOSEN, MAX_COPIES, MAX_FOCUS, MAX_HAND, MAX_OFFERED, MAX_PERMANENTS,
    MAX_PILE, MAX_SEATS, MAX_SUM, MAX_TURN, MAX_UNLISTED, Offered, Permanent, Phase, Question,
    Seat, Sum, Want, ZoneAnswer, ZoneAsk,
};
use std::collections::{BTreeMap, BTreeSet};

/// The printing languages Central's card catalogue holds.
const CATALOGUE_LANGS: [&str; 11] = [
    "en", "de", "fr", "it", "es", "pt", "ru", "ja", "ko", "zhs", "zht",
];

/// The catalogue's name for exactly this printing. `None` for one it cannot
/// have: never another copy of the card in its place.
#[must_use]
pub fn listed(statics: &GameStatic, card: CardIdentity) -> Option<LogCard> {
    let entry = statics.print(card.print)?;
    // A print without a language is left to Central.
    let known = |lang: &str| {
        CATALOGUE_LANGS
            .iter()
            .any(|it| lang.eq_ignore_ascii_case(it))
    };
    if !entry.lang.is_empty() && !known(&entry.lang) {
        return None;
    }
    let finish = match entry.finish {
        Finish::Normal => LogFinish::Nonfoil,
        Finish::Foil => LogFinish::Foil,
        Finish::Etched => LogFinish::Etched,
        // These have no matching finish there. Never silently another one.
        Finish::Holographic | Finish::Glitter | Finish::Galaxy => return None,
    };
    Some(LogCard {
        oracle_id: canonical(baylee_cards::by_index(card.index)?.oracle_id)?,
        printing_id: canonical(&entry.scryfall_id)?,
        finish,
    })
}

fn canonical(value: &str) -> Option<String> {
    let id = uuid::Uuid::parse_str(value).ok()?;
    (!id.is_nil() && value.len() == 36).then(|| id.hyphenated().to_string())
}

/// What the ask is made from.
#[derive(Clone, Copy)]
pub struct Table<'a> {
    /// The table as this seat sees it.
    pub view: &'a PlayerView,
    /// The printings its cards have.
    pub statics: &'a GameStatic,
    /// What the game asks, where the list answers it.
    pub asked: Option<&'a Interaction>,
    /// The list, what passes the filter first.
    pub rows: &'a [BrowseRow],
    /// The cards the player points at.
    pub focus: &'a [ObjectId],
}

/// A line of the ask, and the cards of the list it stands for.
#[derive(Clone, PartialEq, Eq)]
struct Row {
    card: LogCard,
    legal: bool,
    objects: Vec<ObjectId>,
}

/// An ask, and what its answer is read against.
#[derive(Clone, PartialEq, Eq)]
pub struct Asked {
    /// What goes to Central.
    pub ask: ZoneAsk,
    /// The cards that can be marked.
    rows: Vec<Row>,
    /// How many cards of the list are in no line: there were too many, or
    /// the catalogue does not have them.
    pub unseen: usize,
}

/// The player's words stay out of a log.
impl std::fmt::Debug for Asked {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Asked")
            .field("rows", &self.rows.len())
            .field("unseen", &self.unseen)
            .finish_non_exhaustive()
    }
}

/// The answer, on the cards it is about.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Said {
    /// The cards marked first, second and third, each with a sentence.
    pub marks: Vec<(Vec<ObjectId>, String)>,
    /// What is said beside them, line by line.
    pub lines: Vec<String>,
}

/// The catalogue entries an ask names, each once.
struct Cards<'a> {
    statics: &'a GameStatic,
    seen: BTreeMap<ObjectId, (CardIdentity, bool)>,
    named: Vec<LogCard>,
    places: BTreeMap<LogCard, u8>,
    unlisted: usize,
}

impl<'a> Cards<'a> {
    fn of(table: Table<'a>) -> Self {
        // Seen in two places, a card is face down when either says so.
        let mut cards: BTreeMap<ObjectId, (CardIdentity, bool)> = BTreeMap::new();
        for it in table.view.identities() {
            if let Some(object) = it.object {
                let known = cards.entry(object).or_insert((it.card, false));
                known.1 |= it.face_down;
            }
        }
        Self {
            statics: table.statics,
            seen: cards,
            named: Vec::new(),
            places: BTreeMap::new(),
            unlisted: 0,
        }
    }

    /// The catalogue's entry for `object`, unless it lies face down.
    fn entry(&self, object: ObjectId) -> Option<LogCard> {
        let (card, face_down) = self.seen.get(&object)?;
        listed(self.statics, *card).filter(|_| !face_down)
    }

    /// Where `card` stands in the ask; one that can stand nowhere is counted.
    fn place(&mut self, card: Option<&LogCard>) -> Option<u8> {
        let place = card.and_then(|card| {
            if let Some(place) = self.places.get(card) {
                return Some(*place);
            }
            let place = u8::try_from(self.named.len())
                .ok()
                .filter(|place| usize::from(*place) < MAX_CARDS)?;
            self.named.push(card.clone());
            self.places.insert(card.clone(), place);
            Some(place)
        });
        if place.is_none() {
            self.unlisted += 1;
        }
        place
    }

    fn unlisted(&self) -> u8 {
        u8::try_from(self.unlisted)
            .unwrap_or(MAX_UNLISTED)
            .min(MAX_UNLISTED)
    }
}

impl Table<'_> {
    /// What the game asks, in the ask's one word.
    #[must_use]
    pub fn question(self) -> Question {
        let Some(asked) = self.asked else {
            return Question::Look;
        };
        match asked.pending() {
            Pending::ChooseCards { prompt, .. } => of_prompt(prompt),
            Pending::Arrange { prompt, .. } => match prompt {
                ArrangePrompt::Order | ArrangePrompt::TriggerOrder => Question::Order,
                _ => Question::Arrange,
            },
            Pending::ChooseTargets { .. } => Question::Take,
            Pending::ChoosePile { .. } => Question::Piles,
            Pending::DiscardChoice { .. } => Question::Discard,
            _ => Question::Other,
        }
    }

    /// The fewest and the most cards to choose.
    fn bounds(self) -> (u8, u8) {
        let (least, most) = self.asked.and_then(Interaction::bounds).unwrap_or_default();
        let most = u8::try_from(most).unwrap_or(MAX_CHOSEN).min(MAX_CHOSEN);
        (u8::try_from(least).unwrap_or(most).min(most), most)
    }

    /// The card that asks.
    fn source(self) -> Option<ObjectId> {
        self.asked?.note()?.source
    }

    /// What is asked about the question or a card: it holds the card that
    /// asks and those the player points at.
    #[must_use]
    pub fn explain(self, prompt: &str) -> Asked {
        let mut cards = Cards::of(self);
        let mut rows: Vec<Row> = Vec::new();
        let source = self.source().and_then(|id| {
            let card = cards.entry(id);
            let place = cards.place(card.as_ref())?;
            rows.extend(card.map(|card| Row {
                card,
                legal: true,
                objects: vec![id],
            }));
            Some(place)
        });
        let mut focus = Vec::new();
        for id in self.focus.iter().copied().take(MAX_FOCUS) {
            let card = cards.entry(id);
            let Some(place) = cards.place(card.as_ref()) else {
                continue;
            };
            if !focus.contains(&place) {
                focus.push(place);
            }
            let known = rows.iter_mut().find(|row| Some(&row.card) == card.as_ref());
            match (known, card) {
                (Some(row), _) => row.objects.push(id),
                (None, Some(card)) => rows.push(Row {
                    card,
                    legal: true,
                    objects: vec![id],
                }),
                (None, None) => {}
            }
        }
        self.asked_of(prompt, Want::Explain, cards, (source, focus), (rows, 0))
    }

    /// What is asked about a choice: the offer, the own hand and the board
    /// come along. Only where no other person plays
    /// (`docs/client/zones.md` §"The assistant beside the list").
    #[must_use]
    pub fn advise(self, prompt: &str) -> Asked {
        let mut cards = Cards::of(self);
        let source = self.source().and_then(|id| {
            let card = cards.entry(id);
            cards.place(card.as_ref())
        });
        let (rows, offered, unseen) = self.offered(&mut cards);
        let mut focus = Vec::new();
        for id in self.focus.iter().take(MAX_FOCUS) {
            // One that is not in the list is nothing to choose.
            let place = cards.entry(*id).and_then(|card| cards.places.get(&card));
            if let Some(place) = place.filter(|place| !focus.contains(*place)) {
                focus.push(*place);
            }
        }
        let view = self.view;
        let hand = view.hand.iter().take(MAX_HAND).filter_map(|card| {
            let card = listed(cards.statics, card.card);
            cards.place(card.as_ref())
        });
        let hand = hand.collect();
        let board = Board {
            offered,
            hand,
            seats: self.seats(&mut cards),
            turn: u16::try_from(view.turn)
                .unwrap_or(MAX_TURN)
                .clamp(1, MAX_TURN),
            phase: match view.phase {
                baylee_view::Phase::Beginning => Phase::Beginning,
                baylee_view::Phase::FirstMain => Phase::FirstMain,
                baylee_view::Phase::Combat => Phase::Combat,
                baylee_view::Phase::SecondMain => Phase::SecondMain,
                baylee_view::Phase::Ending => Phase::Ending,
            },
            my_turn: view.is_active(view.seat),
        };
        self.asked_of(
            prompt,
            Want::Advise(board),
            cards,
            (source, focus),
            (rows, unseen),
        )
    }

    /// The list as the ask has it: equal cards in one line, and what may be
    /// chosen before what may not when there are too many. The lines stand by
    /// their catalogue entry, never in the order a library has.
    fn offered(self, cards: &mut Cards<'_>) -> (Vec<Row>, Vec<Offered>, usize) {
        let looks = self.bounds().1 == 0;
        let mut rows: Vec<Row> = Vec::new();
        let mut lost = 0;
        let mut places: BTreeMap<(LogCard, bool), usize> = BTreeMap::new();
        for row in self.rows.iter().filter(|row| row.secret.is_none()) {
            let Some(card) = cards.entry(row.id) else {
                cards.unlisted += 1;
                lost += 1;
                continue;
            };
            let legal =
                looks || row.standing.selectable || row.standing.selected || row.place.is_some();
            let place = *places.entry((card.clone(), legal)).or_insert_with(|| {
                rows.push(Row {
                    card,
                    legal,
                    objects: Vec::new(),
                });
                rows.len() - 1
            });
            rows[place].objects.push(row.id);
        }
        rows.sort_by_key(|row| !row.legal);
        let too_many = rows.iter().skip(MAX_OFFERED);
        let unseen = lost + too_many.map(|row| row.objects.len()).sum::<usize>();
        rows.truncate(MAX_OFFERED);
        rows.sort_by(|a, b| (!a.legal, &a.card).cmp(&(!b.legal, &b.card)));
        let mut offered = Vec::new();
        for row in &rows {
            // The first cards to be named: there is always a place.
            if let Some(card) = cards.place(Some(&row.card)) {
                offered.push(Offered {
                    card,
                    copies: u8::try_from(row.objects.len())
                        .unwrap_or(MAX_COPIES)
                        .min(MAX_COPIES),
                    legal: row.legal,
                });
            }
        }
        (rows, offered, unseen)
    }

    /// The seats still in the game, the player's own permanents named first:
    /// where the cards are too many for one ask, the others' are left out.
    fn seats(self, cards: &mut Cards<'_>) -> Vec<Seat> {
        let view = self.view;
        let mut mine_first: Vec<_> = view
            .seats
            .iter()
            .filter(|seat| seat.loss.is_none() || seat.player == view.seat)
            .take(MAX_SEATS)
            .collect();
        let order: Vec<_> = mine_first.iter().map(|seat| seat.player).collect();
        mine_first.sort_by_key(|seat| seat.player != view.seat);
        let mut seats: Vec<_> = mine_first
            .into_iter()
            .map(|seat| {
                let pile = |piles: &[Vec<PublicObject>]| {
                    count(
                        piles
                            .get(usize::from(seat.player.get()))
                            .map_or(0, Vec::len),
                    )
                };
                let permanents = view
                    .battlefield
                    .iter()
                    .filter(|it| it.controller == seat.player)
                    .take(MAX_PERMANENTS)
                    .filter_map(|it| {
                        let card = cards.entry(it.id);
                        Some(Permanent {
                            card: cards.place(card.as_ref())?,
                            tapped: it.status.is_tapped(),
                        })
                    })
                    .collect();
                let life = seat.life.clamp(-999, 9_999);
                let place = order.iter().position(|it| *it == seat.player);
                let seat = Seat {
                    me: seat.player == view.seat,
                    life: i16::try_from(life).unwrap_or_default(),
                    permanents,
                    graveyard: pile(&view.graveyards),
                    exile: pile(&view.exile),
                    library: count(seat.library_count as usize),
                    hand: count(seat.hand_count as usize),
                };
                (place, seat)
            })
            .collect();
        seats.sort_by_key(|(place, _)| *place);
        seats.into_iter().map(|(_, seat)| seat).collect()
    }

    /// The whole ask.
    fn asked_of(
        self,
        prompt: &str,
        want: Want,
        cards: Cards<'_>,
        (source, focus): (Option<u8>, Vec<u8>),
        (rows, unseen): (Vec<Row>, usize),
    ) -> Asked {
        let (min, max) = self.bounds();
        let least = |need: i64| u16::try_from(need).unwrap_or(MAX_SUM).min(MAX_SUM);
        let sum = self.asked.and_then(Interaction::sum_tally);
        let unlisted = cards.unlisted();
        Asked {
            ask: ZoneAsk {
                want,
                prompt: prompt
                    .trim()
                    .chars()
                    .take(super::MAX_PROMPT_CHARS)
                    .collect(),
                question: self.question(),
                min,
                max,
                sum: sum.map(|sum| match sum {
                    SumTally::Symbols(of) => Sum::Count(least(of.need.into())),
                    SumTally::Power { need, .. } => Sum::Power(least(need)),
                    SumTally::ManaValue { need, .. } => Sum::ManaValue(least(need)),
                }),
                cards: cards.named,
                source,
                focus,
                unlisted,
            },
            rows,
            unseen,
        }
    }
}

fn count(of: usize) -> u16 {
    u16::try_from(of).unwrap_or(MAX_PILE).min(MAX_PILE)
}

/// A question about cards, in the ask's one word.
const fn of_prompt(prompt: &ChoicePrompt) -> Question {
    match prompt {
        ChoicePrompt::SearchLibrary | ChoicePrompt::Wish => Question::Search,
        ChoicePrompt::LookAtHand | ChoicePrompt::LookAtLibrary => Question::Take,
        ChoicePrompt::RevealDiscard => Question::Discard,
        ChoicePrompt::Delve
        | ChoicePrompt::CostSacrifice
        | ChoicePrompt::CostDiscard
        | ChoicePrompt::CostTap
        | ChoicePrompt::CostReturn
        | ChoicePrompt::CostExile => Question::Pay,
        ChoicePrompt::SacrificeFor { .. } => Question::Sacrifice,
        ChoicePrompt::PutBackOnTop => Question::Arrange,
        ChoicePrompt::EntryOrder => Question::Order,
        _ => Question::Other,
    }
}

impl Asked {
    /// The same ask without what the catalogue lacks, which is then only
    /// counted: Central said so of these places of `cards`, uncharged.
    #[must_use]
    pub fn without(mut self, lacking: &[u8]) -> Self {
        let lacking: BTreeSet<usize> = lacking.iter().copied().map(usize::from).collect();
        let mut gone = 0;
        let mut moved = BTreeMap::new();
        let mut left = Vec::new();
        for (place, card) in std::mem::take(&mut self.ask.cards).into_iter().enumerate() {
            if !lacking.contains(&place) {
                moved.insert(place, u8::try_from(left.len()).unwrap_or(u8::MAX));
                left.push(card);
            }
        }
        self.ask.cards = left;
        let mut now = |place: u8, copies: usize| {
            let there = moved.get(&usize::from(place)).copied();
            if there.is_none() {
                gone += copies;
            }
            there
        };
        self.ask.source = self.ask.source.and_then(|it| now(it, 1));
        self.ask.focus = std::mem::take(&mut self.ask.focus)
            .into_iter()
            .filter_map(|it| now(it, 1))
            .collect();
        if let Want::Advise(board) = &mut self.ask.want {
            board.offered = std::mem::take(&mut board.offered)
                .into_iter()
                .filter_map(|it| {
                    let copies = usize::from(it.copies);
                    let card = now(it.card, copies);
                    if card.is_none() {
                        self.unseen += copies;
                    }
                    Some(Offered { card: card?, ..it })
                })
                .collect();
            board.hand = std::mem::take(&mut board.hand)
                .into_iter()
                .filter_map(|it| now(it, 1))
                .collect();
            for seat in &mut board.seats {
                seat.permanents = std::mem::take(&mut seat.permanents)
                    .into_iter()
                    .filter_map(|it| {
                        Some(Permanent {
                            card: now(it.card, 1)?,
                            ..it
                        })
                    })
                    .collect();
            }
        }
        self.ask.unlisted = u8::try_from(usize::from(self.ask.unlisted) + gone)
            .unwrap_or(MAX_UNLISTED)
            .min(MAX_UNLISTED);
        self
    }

    /// The answer on the cards it is about. A mark no card stands behind any
    /// more is left out: it points at nothing.
    #[must_use]
    pub fn read(&self, answer: &ZoneAnswer) -> Said {
        let marks = answer.marks.iter().filter_map(|mark| {
            let place = match self.ask.board() {
                Some(board) => board.offered.get(usize::from(mark.at))?.card,
                None => mark.at,
            };
            let card = self.ask.cards.get(usize::from(place))?;
            let row = self
                .rows
                .iter()
                .find(|row| row.legal && row.card == *card)?;
            Some((row.objects.clone(), mark.why.clone()))
        });
        Said {
            marks: marks.collect(),
            lines: answer.say.lines().map(str::to_owned).collect(),
        }
    }
}

#[cfg(test)]
mod tests;
