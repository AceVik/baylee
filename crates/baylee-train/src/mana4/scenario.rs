//! Small hand-built tables for the labeler's tests (`explore`, the census):
//! a seat with a given hand, board and library, taken to its own first main
//! phase. Only the tests and the census's own tests read it.
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::preset::{AIProfile, FormatId};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_gamehost::Session;
use baylee_view::{Phase, PlayerView};

/// The seat the scenarios are read for.
pub const ME: PlayerId = PlayerId::new(0);
/// Its opponent.
pub const THEM: PlayerId = PlayerId::new(1);

/// A two-seat freeform table: `me` and `them` are each `(hand, battlefield)`
/// by card name, `library` the cards `me` draws from (the house deck's top
/// cards, as many as given; `None` keeps the whole deck). `ME` goes first.
///
/// # Panics
/// On a card name the catalogue does not know, or a table the host refuses.
#[must_use]
pub fn table(me: (&[&str], &[&str]), them: (&[&str], &[&str]), library: Option<usize>) -> Session {
    table_with(me, them, library, None)
}

/// [`table`], and `commander` (a card name) waits in `ME`'s command zone.
///
/// # Panics
/// As [`table`].
#[must_use]
pub fn table_with(
    me: (&[&str], &[&str]),
    them: (&[&str], &[&str]),
    library: Option<usize>,
    commander: Option<&str>,
) -> Session {
    let deck = crate::housedeck::HouseDeck::named("victory").expect("house deck");
    let mut preset = crate::selfplay::table_for(915, &[&deck, &deck], &[AIProfile::STEADY; 2], &[]);
    preset.format = FormatId::Freeform;
    preset.modifiers.clear();
    preset.house_rules.starting_player = Some(ME.get());
    let card = |name: &str| {
        let mut entry = preset.seats[0].deck[0];
        entry.card = baylee_cards::decks::by_name(name).unwrap_or_else(|| panic!("card {name}"));
        entry.rule_print = None;
        entry.choices = baylee_core::card_metadata::DeckChoices::default();
        entry
    };
    let sides = [me, them].map(|(hand, board)| {
        (
            hand.iter().map(|name| card(name)).collect::<Vec<_>>(),
            board.iter().map(|name| card(name)).collect::<Vec<_>>(),
        )
    });
    let leader = commander.map(card);
    for (at, (spec, (hand, board))) in preset.seats.iter_mut().zip(sides).enumerate() {
        spec.commanders.clear();
        if at == 0
            && let Some(leader) = leader
        {
            spec.commanders.push(leader);
        }
        spec.starting_hand = Some(hand);
        spec.starting_battlefield = board;
    }
    if let Some(library) = library {
        preset.seats[0].deck.truncate(library);
    }
    let mut session = Session::new(&preset).expect("table");
    session.take_over(ME);
    session.take_over(THEM);
    session
}

/// Passes (keeping every hand) until `ME` has priority in a main phase with
/// an empty stack, and returns what it is asked and sees there.
///
/// # Panics
/// When the moment is not reached, or the game asks something else.
pub fn first_main(session: &mut Session) -> (Pending, PlayerView) {
    for _ in 0..96 {
        if let Pending::Priority { player, .. } = session.pending()
            && *player == ME
        {
            let (pending, view) = session.view_for_with_context(ME).expect("view");
            if view.active == ME && matches!(view.phase, Phase::FirstMain) && view.stack.is_empty()
            {
                return (pending, view);
            }
        }
        let player = session.pending().asked().expect("someone is asked");
        let action = match session.pending() {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers {
                attackers: Vec::new(),
            },
            other => panic!("unexpected setup decision {other:?}"),
        };
        session.act(player, action).expect("setup answer");
    }
    panic!("the main phase was not reached");
}

/// The id of the first object named `name` in `view` (hand or battlefield).
///
/// # Panics
/// When there is none.
#[must_use]
pub fn find(view: &PlayerView, name: &str) -> ObjectId {
    view.hand
        .iter()
        .find(|hand| hand.name == name)
        .map(|hand| hand.id)
        .or_else(|| {
            view.battlefield
                .iter()
                .find(|object| &*object.name == name)
                .map(|object| object.id)
        })
        .unwrap_or_else(|| panic!("no {name} in view"))
}
