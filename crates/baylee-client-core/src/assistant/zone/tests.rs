//! What the assistant is told, and what its marks come to stand on.

use super::*;
use crate::browser::{BrowseZone, Browser, Names};
use crate::test_support::{ViewBuilder, statics, token};
use baylee_core::ids::{CardIndex, PlayerId, PrintRef};
use baylee_view::ObjectStatus;
use central_api::assistant::zone::Mark;
use central_api::assistant::{Answer, Ask};

/// A real card: its printing is the one the test's game has at `index`.
fn card(slot: u32, index: u16) -> PublicObject {
    PublicObject {
        card: Some(CardIdentity {
            index: CardIndex::new(u32::from(index)),
            print: PrintRef::new(index),
            face: 0,
        }),
        ..token(slot, 0, &format!("Card {index}"), 1, 1)
    }
}

fn ids(cards: &[PublicObject]) -> Vec<ObjectId> {
    cards.iter().map(|it| it.id).collect()
}

/// A search among `cards`, of which the first `legal` may be taken.
fn search(cards: &[PublicObject], legal: usize) -> Interaction {
    Interaction::new(
        Pending::ChooseCards {
            player: PlayerId::new(0),
            options: ids(&cards[..legal]),
            min: 0,
            max: 1,
            prompt: ChoicePrompt::SearchLibrary,
            total: None,
        },
        PlayerId::new(0),
    )
}

struct Case {
    view: PlayerView,
    statics: GameStatic,
    asked: Option<Interaction>,
    rows: Vec<BrowseRow>,
}

impl Case {
    fn new(view: PlayerView, asked: Option<Interaction>) -> Self {
        let mut browser = Browser::default();
        browser.open_at(BrowseZone::Looking);
        let rows = browser.rows(&view, asked.as_ref(), Names::projected());
        Self {
            view,
            statics: statics(400),
            asked,
            rows,
        }
    }

    fn table<'a>(&'a self, focus: &'a [ObjectId]) -> Table<'a> {
        Table {
            view: &self.view,
            statics: &self.statics,
            asked: self.asked.as_ref(),
            rows: &self.rows,
            focus,
        }
    }
}

fn sendable(asked: &Asked) {
    assert_eq!(Ask::ZoneHelp(asked.ask.clone()).check(), Ok(()));
}

#[test]
fn equal_cards_are_one_line_and_what_may_be_taken_comes_first() {
    let cards = [
        card(10, 9),
        card(11, 4),
        card(12, 9),
        card(13, 7),
        card(14, 9),
    ];
    let asked = search(&cards, 3);
    let case = Case::new(
        ViewBuilder::new(2).with_looking_at(cards.to_vec()).build(),
        Some(asked),
    );
    let asked = case.table(&[]).advise("  What would you take?  ");
    sendable(&asked);
    assert_eq!(asked.ask.prompt, "What would you take?");
    assert_eq!(asked.ask.question, Question::Search);
    assert_eq!((asked.ask.min, asked.ask.max), (0, 1));
    let board = asked.ask.board().expect("advice has a board");
    let mut lines: Vec<_> = board
        .offered
        .iter()
        .map(|it| (it.copies, it.legal))
        .collect();
    // Two of the nines may be taken and one may not.
    lines[..2].sort_unstable();
    lines[2..].sort_unstable();
    assert_eq!(lines, [(1, true), (2, true), (1, false), (1, false)]);
    assert_eq!(asked.ask.cards.len(), 3);
    assert_eq!(asked.unseen, 0);
}

/// The player sees the library while they search it; which card lies above
/// which is nobody else's business.
#[test]
fn an_ask_does_not_tell_how_the_library_lies() {
    let cards: Vec<_> = (0..12).map(|n| card(10 + n, 1 + n as u16)).collect();
    let mut turned = cards.clone();
    turned.reverse();
    let ask = |cards: &[PublicObject]| {
        let case = Case::new(
            ViewBuilder::new(2).with_looking_at(cards.to_vec()).build(),
            Some(search(cards, 12)),
        );
        case.table(&[]).advise("Which?").ask
    };
    assert!(ask(&cards) == ask(&turned));
}

#[test]
fn a_long_list_goes_as_far_as_it_may_and_says_so() {
    let cards: Vec<_> = (0..143).map(|n| card(10 + n, 1 + n as u16)).collect();
    let mut options = search(&cards, 0);
    if let Pending::ChooseCards { options: may, .. } = options.pending().clone() {
        assert!(may.is_empty());
    }
    // What may be taken lies last, and still goes.
    let last = &cards[140..];
    options = search(last, 3);
    let case = Case::new(
        ViewBuilder::new(2).with_looking_at(cards.clone()).build(),
        Some(options),
    );
    let asked = case.table(&[]).advise("Which?");
    sendable(&asked);
    let board = asked.ask.board().expect("advice has a board");
    assert_eq!(board.offered.len(), MAX_OFFERED);
    assert_eq!(board.offered.iter().filter(|it| it.legal).count(), 3);
    assert_eq!(asked.unseen, 23);
}

#[test]
fn the_board_is_what_everybody_sees_and_the_own_hand() {
    let mut hidden = card(31, 6);
    hidden.status = ObjectStatus::FACE_DOWN;
    let mut tapped = card(32, 8);
    tapped.status = ObjectStatus::TAPPED;
    let view = ViewBuilder::new(3)
        .with_hand(vec![("Card 5", 1, 5), ("Card 5", 1, 5)])
        .with_battlefield(0, [card(30, 2), hidden, tapped])
        .with_battlefield(1, [card(33, 2), token(34, 1, "Soldier", 1, 1)])
        .with_graveyard(1, vec![card(35, 3)])
        .with_looking_at(vec![card(36, 4)])
        .build();
    let case = Case::new(view, None);
    let asked = case.table(&[]).advise("What is worth getting back?");
    sendable(&asked);
    assert_eq!(asked.ask.question, Question::Look);
    let board = asked.ask.board().expect("advice has a board");
    // Nothing is asked: every card may be spoken of.
    assert!(board.offered.iter().all(|it| it.legal));
    assert_eq!(board.hand.len(), 2);
    assert_eq!(board.seats.len(), 3);
    assert_eq!(board.seats.iter().filter(|seat| seat.me).count(), 1);
    assert!(board.seats[0].me);
    let taps: Vec<_> = board.seats[0]
        .permanents
        .iter()
        .map(|it| it.tapped)
        .collect();
    let shown: Vec<_> = board.seats[0]
        .permanents
        .iter()
        .map(|it| asked.ask.cards[usize::from(it.card)].printing_id.clone())
        .collect();
    assert_eq!(taps, [false, true], "{shown:?}");
    assert_eq!(board.seats[1].graveyard, 1);
    // The face-down permanent and the token are counted and not named.
    assert_eq!(asked.ask.unlisted, 2);
    let named: Vec<_> = asked.ask.cards.iter().map(|it| &it.printing_id).collect();
    let hidden = listed(
        &case.statics,
        case.view.battlefield[1].card.expect("a card"),
    );
    assert!(!named.contains(&&hidden.expect("listed").printing_id));
}

#[test]
fn an_explanation_names_the_cards_pointed_at_and_no_others() {
    let cards = [card(10, 1), card(11, 2), card(12, 3)];
    let case = Case::new(
        ViewBuilder::new(2)
            .with_hand(vec![("Card 9", 1, 9)])
            .with_looking_at(cards.to_vec())
            .build(),
        Some(search(&cards, 3)),
    );
    let focus = [cards[1].id, cards[2].id];
    let asked = case
        .table(&focus)
        .explain("How do these two work together?");
    sendable(&asked);
    assert!(asked.ask.board().is_none());
    assert_eq!(asked.ask.cards.len(), 2);
    assert_eq!(asked.ask.focus, [0, 1]);
    let answer = ZoneAnswer {
        marks: vec![Mark {
            at: 1,
            why: "It pays for the other.".into(),
        }],
        say: "One.\nTwo.".into(),
    };
    assert_eq!(
        Answer::ZoneHelp(answer.clone()).check(&Ask::ZoneHelp(asked.ask.clone())),
        Ok(())
    );
    let said = asked.read(&answer);
    assert_eq!(
        said.marks,
        [(vec![cards[2].id], "It pays for the other.".to_owned())]
    );
    assert_eq!(said.lines, ["One.", "Two."]);
}

/// Central lacks some of the cards: the ask goes once more without them, and
/// the marks of its answer still find their rows.
#[test]
fn an_ask_without_what_the_catalogue_lacks_still_marks_the_right_cards() {
    let cards = [card(10, 1), card(11, 2), card(12, 3), card(13, 2)];
    let case = Case::new(
        ViewBuilder::new(2)
            .with_hand(vec![("Card 2", 1, 2)])
            .with_battlefield(0, [card(20, 1)])
            .with_looking_at(cards.to_vec())
            .build(),
        Some(search(&cards, 4)),
    );
    let asked = case.table(&[]).advise("Which?");
    let lost = listed(&case.statics, cards[1].card.expect("a card")).expect("listed");
    let place = asked.ask.cards.iter().position(|it| *it == lost);
    let place = u8::try_from(place.expect("named")).expect("few");
    assert!(asked.ask.may_lack(&[place]));
    let left = asked.without(&[place]);
    sendable(&left);
    // Two in the list, one in the hand.
    assert_eq!(left.ask.unlisted, 3);
    assert_eq!(left.unseen, 2);
    assert_eq!(left.ask.cards.len(), 2);
    let board = left.ask.board().expect("advice has a board");
    assert!(board.hand.is_empty());
    for (at, offered) in board.offered.iter().enumerate() {
        let answer = ZoneAnswer {
            marks: vec![Mark {
                at: u8::try_from(at).expect("few"),
                why: "This one.".into(),
            }],
            say: String::new(),
        };
        let marked = left.read(&answer).marks[0].0[0];
        let shown = case.view.object(marked).and_then(|it| it.card);
        assert!(
            listed(&case.statics, shown.expect("a card")).as_ref()
                == left.ask.cards.get(usize::from(offered.card))
        );
    }
}
