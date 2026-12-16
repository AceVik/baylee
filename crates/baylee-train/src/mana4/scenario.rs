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

/// One moment of a hand-built table: what `ME` sees and is offered at
/// priority, and the card a payment is asked for.
pub struct Moment {
    /// The table, at that priority.
    pub session: Session,
    /// What `ME` sees.
    pub view: PlayerView,
    /// What `ME` is offered.
    pub legal: baylee_engine::choice::LegalActions,
    /// The card to be cast from outside the hand.
    pub card: ObjectId,
}

/// Answers what the table asks with the plainest answer until `ME` has
/// priority with an empty stack: yes to a question, the first cards a
/// choice allows.
fn settle(session: &mut Session) {
    for _ in 0..80 {
        let who = session.pending().asked().expect("someone is asked");
        let action = match session.pending() {
            Pending::Priority { .. } => {
                let (_, view) = session.view_for_with_context(who).expect("view");
                if who == ME && view.stack.is_empty() {
                    return;
                }
                PlayerAction::PassPriority
            }
            Pending::YesNo { .. } => PlayerAction::YesNo(true),
            Pending::ChooseCards { options, min, .. } => PlayerAction::ChooseObjects {
                objects: options.iter().copied().take(usize::from(*min)).collect(),
            },
            other => panic!("while the stack resolves: {other:?}"),
        };
        session.act(who, action).expect("answer");
    }
    panic!("the stack did not empty");
}

/// `ME`'s priority now: the view and what it is offered.
fn priority(session: &Session) -> (PlayerView, baylee_engine::choice::LegalActions) {
    let Pending::Priority { legal, .. } = session.pending() else {
        panic!("no priority: {:?}", session.pending());
    };
    let legal = (**legal).clone();
    let (_, view) = session.view_for_with_context(ME).expect("view");
    (view, legal)
}

/// Taps `times` untapped lands of `ME` named `name`.
fn tap(session: &mut Session, name: &str, times: usize) {
    for _ in 0..times {
        let (_, seen) = session.view_for_with_context(ME).expect("view");
        let source = seen
            .battlefield
            .iter()
            .find(|o| {
                &*o.name == name
                    && o.controller == ME
                    && !o.status.contains(baylee_view::ObjectStatus::TAPPED)
            })
            .unwrap_or_else(|| panic!("no untapped {name}"))
            .id;
        session
            .act(ME, PlayerAction::ActivateManaAbility { source })
            .expect("tap");
    }
}

/// Passes until `ME` has priority in a precombat main phase of a turn after
/// `after` with an empty stack.
fn main_after(session: &mut Session, after: u32) -> PlayerView {
    for _ in 0..600 {
        if let Pending::Priority { player, .. } = session.pending()
            && *player == ME
        {
            let (_, view) = session.view_for_with_context(ME).expect("view");
            if view.stack.is_empty()
                && view.turn > after
                && view.active == ME
                && matches!(view.phase, Phase::FirstMain)
            {
                return view;
            }
        }
        let player = session.pending().asked().expect("someone is asked");
        let action = match session.pending() {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers {
                attackers: Vec::new(),
            },
            Pending::YesNo { .. } => PlayerAction::YesNo(true),
            other => panic!("unexpected decision {other:?}"),
        };
        session.act(player, action).expect("answer");
    }
    panic!("no main phase after turn {after}");
}

/// The commander (Isamaru, `{W}`) of `ME` in the command zone after `casts`
/// earlier casts (each one cast for real and killed by a Bolt, so the tax
/// is `{2}` per cast), at the next main phase, with six lands and a Bolt in
/// the hand.
///
/// # Panics
/// When the table does not play out as written.
#[must_use]
pub fn commander_moment(casts: u32) -> Moment {
    let lands = [
        "Plains", "Plains", "Plains", "Mountain", "Mountain", "Mountain",
    ];
    let mut session = table_with(
        (
            &["Lightning Bolt", "Lightning Bolt", "Lightning Bolt"],
            &lands,
        ),
        (&[], &[]),
        None,
        Some("Isamaru, Hound of Konda"),
    );
    let mut turn = 0;
    let mut now = main_after(&mut session, turn);
    for _ in 0..casts {
        turn = now.turn;
        let commander = now.seat(ME).expect("seat").commanders[0].object;
        tap(&mut session, "Plains", 1);
        let tax =
            usize::try_from(2 * now.seat(ME).expect("seat").commanders[0].casts).expect("small");
        tap(&mut session, "Plains", tax);
        session
            .act(ME, PlayerAction::CastSpell { card: commander })
            .expect("cast the commander");
        settle(&mut session);
        let (_, seen) = session.view_for_with_context(ME).expect("view");
        let bolt = seen
            .hand
            .iter()
            .find(|h| h.name == "Lightning Bolt")
            .expect("a Bolt")
            .id;
        tap(&mut session, "Mountain", 1);
        session
            .act(ME, PlayerAction::CastSpell { card: bolt })
            .expect("cast the Bolt");
        session
            .act(
                ME,
                PlayerAction::ChooseTargets {
                    objects: vec![commander],
                    players: Vec::new(),
                },
            )
            .expect("target the commander");
        settle(&mut session);
        now = main_after(&mut session, turn);
    }
    let (view, legal) = priority(&session);
    let card = view.seat(ME).expect("seat").commanders[0].object;
    assert_eq!(
        view.seat(ME).expect("seat").commanders[0].casts,
        casts,
        "casts so far"
    );
    Moment {
        session,
        view,
        legal,
        card,
    }
}

/// A Think Twice cast from the hand and resolved (it is in the graveyard), a
/// Bolt in the hand, and the flashback on offer with four of six lands
/// untapped.
///
/// # Panics
/// When the table does not play out as written.
#[must_use]
pub fn flashback_moment() -> Moment {
    let lands = [
        "Island", "Island", "Island", "Island", "Mountain", "Mountain",
    ];
    let mut session = table(
        (&["Think Twice", "Lightning Bolt"], &lands),
        (&[], &[]),
        None,
    );
    // ME's second turn: the first card drawn in a turn opens a miracle
    // window the census cannot fork across.
    let view = main_after(&mut session, 1);
    let looting = find(&view, "Think Twice");
    tap(&mut session, "Island", 1);
    tap(&mut session, "Mountain", 1);
    session
        .act(ME, PlayerAction::CastSpell { card: looting })
        .expect("cast Think Twice");
    settle(&mut session);
    let (view, legal) = priority(&session);
    let card = view
        .graveyards
        .iter()
        .flatten()
        .find(|o| &*o.name == "Think Twice")
        .expect("Think Twice in the graveyard")
        .id;
    Moment {
        session,
        view,
        legal,
        card,
    }
}

/// The same table as [`flashback_moment`] before the cast: Think Twice is in
/// the hand, a hand cast to compare the outside-hand ones with.
///
/// # Panics
/// When the table does not play out as written.
#[must_use]
pub fn hand_moment() -> Moment {
    let lands = [
        "Island", "Island", "Island", "Island", "Mountain", "Mountain",
    ];
    let mut session = table(
        (&["Think Twice", "Lightning Bolt"], &lands),
        (&[], &[]),
        None,
    );
    main_after(&mut session, 1);
    let (view, legal) = priority(&session);
    let card = find(&view, "Think Twice");
    Moment {
        session,
        view,
        legal,
        card,
    }
}
