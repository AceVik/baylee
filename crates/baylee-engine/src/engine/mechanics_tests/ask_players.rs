//! "Each player may …": everybody decides in turn order before anything
//! happens (CR 101.4); and "return this card and target card", which moves
//! both in one event.

use super::*;
use crate::choice::{ArrangePlace, YesNoPrompt};
use crate::event::{Cause, GameEvent};
use baylee_cards_dsl::{
    ActivationZone, Amount, AskNeeds, Duration, Filter, Find, Modifier, MoveSubject, PlayerRel,
    SearchShuffle, StaticRule, TargetReq, TargetSpec, Trigger, ZoneRef, spell, static_ability,
    triggered,
};

const DRIVER: u32 = 99_770;
const BEAR: u32 = 99_771;
const RETURNER: u32 = 99_772;
const COUNTING: u32 = 99_773;
const SEALED: u32 = 99_774;
const OWN_SEALED: u32 = 99_775;
const DOUBT: u32 = 99_776;

const WHEEL: u32 = 0;
const TOLL: u32 = 1;
const OMEN: u32 = 2;
const QUEST: u32 = 3;
const ALL_SEARCH: u32 = 4;
const SEARCHERS_SHUFFLE: u32 = 5;
const ANY_CARD: u32 = 6;
const MAY_SEARCH: u32 = 7;
const SETTLE: u32 = 8;
static DRIVE: &[AbilityDef] = &[
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::AskPlayers {
                players: PlayerRel::EachPlayer,
                needs: AskNeeds::Nothing,
            }],
            then: &[
                Effect::DiscardHand {
                    who: PlayerRel::RememberedPlayer,
                },
                Effect::DrawCardsFor {
                    amount: Amount::Fixed(3),
                    who: PlayerRel::RememberedPlayer,
                },
                Effect::LoseLife {
                    amount: Amount::Fixed(5),
                    target: PlayerRel::RememberedOpponent,
                },
                Effect::GainLife {
                    amount: Amount::Players(PlayerRel::RememberedPlayer),
                },
            ],
        }],
        None,
    ),
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::AskPlayers {
                players: PlayerRel::EachPlayer,
                needs: AskNeeds::CardsInHand(1),
            }],
            then: &[
                Effect::DiscardForPlayers {
                    who: PlayerRel::RememberedPlayer,
                    count: 1,
                },
                Effect::LoseLife {
                    amount: Amount::Fixed(3),
                    target: PlayerRel::UnrememberedPlayer,
                },
            ],
        }],
        None,
    ),
    free(
        &[Effect::MayDoFor {
            player: PlayerRel::EachOpponent,
            effects: &[Effect::PlayerScries {
                player: PlayerRel::EachOpponent,
                amount: Amount::Fixed(1),
            }],
        }],
        None,
    ),
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::AskPlayers {
                players: PlayerRel::EachPlayer,
                needs: AskNeeds::Search,
            }],
            then: &[
                Effect::PlayersSearch {
                    players: PlayerRel::RememberedPlayer,
                    filter: &Filter::LAND,
                    count: Amount::Fixed(2),
                    find: &Find::BATTLEFIELD_TAPPED,
                    shuffle: SearchShuffle::Searched,
                },
                Effect::GainLife {
                    amount: Amount::Players(PlayerRel::RememberedPlayer),
                },
            ],
        }],
        None,
    ),
    free(
        &[everybody_searches(&Filter::LAND, SearchShuffle::Named)],
        None,
    ),
    free(
        &[everybody_searches(&Filter::LAND, SearchShuffle::Searched)],
        None,
    ),
    free(
        &[everybody_searches(&Filter::Any, SearchShuffle::Named)],
        None,
    ),
    free(
        &[Effect::MayDo {
            effects: &[Effect::SearchLibrary {
                filter: &Filter::LAND,
                finds: &[Find::HAND],
                optional: false,
            }],
        }],
        None,
    ),
    free(
        &[Effect::ExileAttackingForThenMaySearchBasicLands {
            player: PlayerRel::You,
        }],
        None,
    ),
];

/// "Each player searches their library for a card and puts it into their
/// hand", and who shuffles then.
const fn everybody_searches(filter: &'static Filter, shuffle: SearchShuffle) -> Effect {
    Effect::PlayersSearch {
        players: PlayerRel::EachPlayer,
        filter,
        count: Amount::Fixed(1),
        find: &Find::HAND,
        shuffle,
    }
}
static RETURNS: &[AbilityDef] = &[AbilityDef::Activated {
    cost: Cost::FREE,
    effects: &[Effect::MoveAndModify {
        subject: MoveSubject::SourceAndTargets(TargetSpec::CardInGraveyard(
            &Filter::CREATURE,
            PlayerRel::You,
        )),
        expected_origin: Some(ZoneRef::Graveyard),
        blink: false,
        owner_control: false,
        tapped: true,
        face: None,
        counters: None,
        modifiers: &[],
        duration: Duration::Indefinitely,
        attach_source: false,
        when_source_leaves: None,
    }],
    targets: Some(TargetReq::one(TargetSpec::CardInGraveyard(
        &Filter::CREATURE,
        PlayerRel::You,
    ))),
    second_targets: None,
    third_targets: None,
    timing: ActivationTiming::InstantSpeed,
    mana_ability: false,
    zone: ActivationZone::Graveyard,
    limit: ActivationLimit::Unlimited,
    x_value: baylee_cards_dsl::ActivationX::Any,
    cost_reduction: None,
}];
/// Ten life for each time one or more permanents enter.
static COUNTS: &[AbilityDef] = &[triggered!(
    Trigger::ChangesZoneAll {
        origin: Some(ZoneRef::Graveyard),
        destination: Some(ZoneRef::Battlefield),
        filter: &Filter::Any,
        exclude_self: false,
    },
    &[Effect::gain_life(10)]
)];

/// "Your opponents can't search libraries."
static SEALS: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::Rule(StaticRule::CantSearchLibraries {
        who: PlayerRel::EachOpponent,
    })
)];
/// "Players can't search libraries this turn", from an instant.
static DOUBTS: &[AbilityDef] = &[spell!(&[Effect::continuous(
    &Filter::Any,
    Modifier::Rule(StaticRule::CantSearchLibraries {
        who: PlayerRel::EachPlayer,
    }),
    Duration::UntilEndOfTurn,
)])];
/// "Spells and abilities your opponents control can't cause their controller
/// to search their library."
static OWN_SEALS: &[AbilityDef] = &[static_ability!(Filter::Any, Modifier::OpponentsCantSearch)];

fn third() -> PlayerId {
    PlayerId::new(2)
}

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    vec![
        plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), DRIVE),
        plain(BEAR, creature_face("Bear", "{2}", 2, 2), &[]),
        plain(RETURNER, creature_face("Returner", "{2}", 2, 2), RETURNS),
        plain(
            COUNTING,
            face("Counting", "{1}", TypeSet::ENCHANTMENT),
            COUNTS,
        ),
        plain(SEALED, face("Sealed", "{1}", TypeSet::ARTIFACT), SEALS),
        plain(
            OWN_SEALED,
            face("Own Sealed", "{1}", TypeSet::ARTIFACT),
            OWN_SEALS,
        ),
        plain(DOUBT, face("Doubt", "{0}", TypeSet::INSTANT), DOUBTS),
    ]
}

/// Three players, the first with the driver; how many Bears each holds.
fn table(seed: u64, held: [usize; 3]) -> Bench {
    let hand = |n: usize| vec![BEAR; n];
    let mut engine = bench(
        seed,
        cards(),
        [
            Seat::with(&[DRIVER]).holding(&hand(held[0])),
            Seat::default().holding(&hand(held[1])),
            Seat::default().holding(&hand(held[2])),
        ],
    );
    to_main(&mut engine, me());
    engine
}

/// The same table in the first main phase of `active`, where the first player
/// holds priority.
fn table_in_the_turn_of(active: PlayerId, seed: u64) -> Bench {
    let mut engine = table(seed, [1, 1, 1]);
    walk_until(&mut engine, |e| {
        e.state().turn.active == active
            && e.state().turn.step == crate::turn::Step::Main
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    engine
}

fn library(engine: &Bench, seat: PlayerId) -> Vec<ObjectId> {
    engine
        .state()
        .zones
        .list(ZoneLocation::Library(seat))
        .clone()
}

/// Who searches now, and finds nothing.
fn search_in_vain(engine: &mut Bench) -> PlayerId {
    let Pending::ChooseCards { player, min: 0, .. } = engine.pending().clone() else {
        panic!("a search, not {:?}", engine.pending())
    };
    engine
        .apply(player, PlayerAction::ChooseObjects { objects: vec![] })
        .expect("nothing found");
    player
}

fn use_driver(engine: &mut Bench, ability: u32) {
    let driver = the(engine, ZoneLocation::Battlefield, DRIVER);
    activate(engine, me(), driver, ability);
    walk_until(engine, |e| !matches!(e.pending(), Pending::Priority { .. }));
}

/// The player asked now, who then answers.
fn answer(engine: &mut Bench, yes: bool) -> PlayerId {
    let Pending::YesNo { player, prompt, .. } = engine.pending().clone() else {
        panic!("a yes or no, not {:?}", engine.pending())
    };
    assert_eq!(prompt, YesNoPrompt::MayDo);
    engine
        .apply(player, PlayerAction::YesNo(yes))
        .expect("an answer");
    player
}

fn hand(engine: &Bench, seat: PlayerId) -> usize {
    engine.state().zones.list(ZoneLocation::Hand(seat)).len()
}

fn seats() -> [PlayerId; 3] {
    [me(), them(), third()]
}

/// CR 101.4: asked in turn order, nothing moves before the last answer, and
/// only those who said yes discard and draw.
#[test]
fn each_player_decides_before_anybody_discards_and_draws() {
    let mut engine = table(770, [1, 2, 2]);
    let lives = seats().map(|seat| life(&engine, seat));
    let before = seats().map(|seat| hand(&engine, seat));
    use_driver(&mut engine, WHEEL);
    assert_eq!(answer(&mut engine, true), me());
    assert_eq!(seats().map(|seat| hand(&engine, seat)), before);
    assert_eq!(answer(&mut engine, false), them());
    assert_eq!(seats().map(|seat| hand(&engine, seat)), before);
    assert_eq!(answer(&mut engine, true), third());
    settle(&mut engine, me());
    assert_eq!(seats().map(|seat| hand(&engine, seat)), [3, before[1], 3]);
    // Two said yes; of the two opponents only the third did.
    assert_eq!(
        seats().map(|seat| life(&engine, seat)),
        [lives[0] + 2, lives[1], lives[2] - 5]
    );
}

/// CR 101.4b: whoever is asked next already reads what the others answered.
#[test]
fn each_answer_is_told_before_the_next_player_is_asked() {
    let mut engine = table(786, [1, 1, 1]);
    use_driver(&mut engine, WHEEL);
    let source = the(&engine, ZoneLocation::Battlefield, DRIVER);
    let mut told = Vec::new();
    for (seat, yes) in seats().into_iter().zip([true, false, true]) {
        assert!(matches!(engine.pending(), Pending::YesNo { player, .. } if *player == seat));
        assert_eq!(answers(&engine), told, "before {seat:?} answers");
        answer(&mut engine, yes);
        told.push((seat, source, yes));
    }
    assert_eq!(answers(&engine), told);
}

/// Every answer in the journal: who, to what, and whether it was a yes.
fn answers(engine: &Bench) -> Vec<(PlayerId, ObjectId, bool)> {
    let entries = engine.state().journal.entries().iter();
    entries
        .filter_map(|entry| match entry.event {
            GameEvent::Answered {
                player,
                source,
                yes,
            } => Some((player, source, yes)),
            _ => None,
        })
        .collect()
}

/// "Players can't search libraries this turn": nobody can for the rest of
/// this turn, the player who said so included, and everybody can in the next.
#[test]
fn a_ban_on_searching_for_a_turn_ends_with_it() {
    let mut engine = bench(
        787,
        cards(),
        [
            Seat::with(&[DRIVER]).holding(&[DOUBT]),
            Seat::default(),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let doubt = the(&engine, ZoneLocation::Hand(me()), DOUBT);
    engine
        .apply(me(), PlayerAction::CastSpell { card: doubt })
        .expect("the instant is cast");
    settle(&mut engine, me());
    let before = life(&engine, me());
    let turn = engine.state().turn.number;
    let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
    activate(&mut engine, me(), driver, QUEST);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before, "nobody was asked");
    walk_until(&mut engine, |e| {
        e.state().turn.number > turn
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    use_driver(&mut engine, QUEST);
    for _ in seats() {
        answer(&mut engine, true);
    }
    for _ in seats() {
        search_in_vain(&mut engine);
    }
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before + 3);
}

/// CR 101.4: the order starts with the active player, not with the player
/// whose ability it is and not with the first seat; the searches keep it.
#[test]
fn the_active_player_is_asked_and_searches_first() {
    for (seed, active, order) in [
        (776, them(), [them(), third(), me()]),
        (777, third(), [third(), me(), them()]),
    ] {
        let mut engine = table_in_the_turn_of(active, seed);
        use_driver(&mut engine, WHEEL);
        for seat in order {
            assert_eq!(answer(&mut engine, false), seat);
        }
        let mut engine = table_in_the_turn_of(active, seed);
        use_driver(&mut engine, QUEST);
        for seat in order {
            assert_eq!(answer(&mut engine, true), seat);
        }
        for seat in order {
            assert_eq!(search_in_vain(&mut engine), seat);
        }
    }
}

/// CR 800.4f: a player who leaves before or while being asked has not said
/// yes, and the next one is asked; one who said yes and left before the last
/// answer does nothing any more and is not counted.
#[test]
fn a_player_who_concedes_is_passed_over() {
    for answers_before in 0..3 {
        let mut engine = table(778, [1, 2, 2]);
        let lives = seats().map(|seat| life(&engine, seat));
        let before = seats().map(|seat| hand(&engine, seat));
        use_driver(&mut engine, WHEEL);
        let mut order = [(me(), false), (them(), true), (third(), true)].into_iter();
        for (seat, yes) in order.by_ref().take(answers_before) {
            assert_eq!(answer(&mut engine, yes), seat);
        }
        engine
            .apply(them(), PlayerAction::Concede)
            .expect("a player may concede");
        for (seat, yes) in order.filter(|(seat, _)| *seat != them()) {
            assert_eq!(answer(&mut engine, yes), seat);
        }
        settle(&mut engine, me());
        assert_eq!(
            [me(), third()].map(|seat| hand(&engine, seat)),
            [before[0], 3]
        );
        assert_eq!(
            [me(), third()].map(|seat| life(&engine, seat)),
            [lives[0] + 1, lives[2] - 5],
            "one player said yes and is still here"
        );
    }
}

/// The driver beside an opponent's `seal`, from rules revision 6 on or before.
fn sealed_table(seed: u64, seal: u32, now: bool) -> Bench {
    let start = if now { bench_now } else { bench };
    let mut engine = start(
        seed,
        cards(),
        [Seat::with(&[DRIVER]), Seat::default(), Seat::with(&[seal])],
    );
    to_main(&mut engine, me());
    engine
}

/// "Your opponents can't search libraries" stops every opponent, also one whom
/// another player's ability tells to search. "Can't cause their controller to
/// search" stops the controller of that ability alone. A player who can't
/// search can't choose to (CR 608.2d): not asked, not counted, no shuffle.
#[test]
fn a_player_who_cannot_search_is_not_asked_whether_to() {
    for (seal, searchers) in [
        (SEALED, &[third()][..]),
        (OWN_SEALED, &[them(), third()][..]),
    ] {
        let mut engine = sealed_table(779, seal, false);
        let before = seats().map(|seat| library(&engine, seat));
        let lives = life(&engine, me());
        use_driver(&mut engine, QUEST);
        for &seat in searchers {
            assert_eq!(answer(&mut engine, true), seat);
        }
        for &seat in searchers {
            assert_eq!(search_in_vain(&mut engine), seat);
        }
        settle(&mut engine, me());
        for (seat, before) in seats().into_iter().zip(before) {
            assert_eq!(
                library(&engine, seat) != before,
                searchers.contains(&seat),
                "{seat:?} shuffles only after a search"
            );
        }
        let counted = i32::try_from(searchers.len()).expect("three seats");
        assert_eq!(life(&engine, me()), lives + counted);
    }
}

/// "Each player searches ..., then shuffles" shuffles also the library that
/// can't be searched (CR 101.3); "each player who searched this way" does not.
#[test]
fn a_player_who_cannot_search_still_shuffles_where_everybody_does() {
    for (ability, shuffled) in [
        (ALL_SEARCH, [true, true, true]),
        (SEARCHERS_SHUFFLE, [false, false, true]),
    ] {
        let mut engine = sealed_table(774, SEALED, false);
        let before = seats().map(|seat| library(&engine, seat));
        use_driver(&mut engine, ability);
        assert_eq!(search_in_vain(&mut engine), third());
        settle(&mut engine, me());
        let mut after = seats().map(|seat| library(&engine, seat));
        for (seat, before) in before.iter().enumerate() {
            assert_eq!(after[seat] != *before, shuffled[seat], "seat {seat}");
            // The same cards in another order.
            let mut before = before.clone();
            before.sort_unstable();
            after[seat].sort_unstable();
            assert_eq!(after[seat], before);
        }
    }
}

/// CR 701.23d: a search for "a card", without a stated quality, finds one.
#[test]
fn a_search_for_any_card_finds_one() {
    let mut engine = table(775, [0, 0, 0]);
    let before = seats().map(|seat| hand(&engine, seat));
    use_driver(&mut engine, ANY_CARD);
    for seat in seats() {
        let Pending::ChooseCards {
            player,
            options,
            min: 1,
            max: 1,
            ..
        } = engine.pending().clone()
        else {
            panic!("exactly one card, not {:?}", engine.pending())
        };
        assert_eq!(player, seat);
        engine
            .apply(
                player,
                PlayerAction::ChooseObjects {
                    objects: vec![options[0]],
                },
            )
            .expect("a card found");
    }
    settle(&mut engine, me());
    assert_eq!(
        seats().map(|seat| hand(&engine, seat)),
        before.map(|cards| cards + 1)
    );
}

/// "You may search your library ..., then shuffle" for a player who can't
/// search: no question and no shuffle from rules revision 6 on. Older games
/// asked where the card did, and shuffled.
#[test]
fn an_offer_to_search_is_not_made_to_a_player_who_cannot() {
    for (ability, asked_before) in [(MAY_SEARCH, true), (SETTLE, false)] {
        let mut engine = sealed_table(780, SEALED, true);
        let before = library(&engine, me());
        let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
        activate(&mut engine, me(), driver, ability);
        settle(&mut engine, me());
        assert_eq!(library(&engine, me()), before, "ability {ability}");

        let mut engine = sealed_table(780, SEALED, false);
        let before = library(&engine, me());
        let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
        activate(&mut engine, me(), driver, ability);
        if asked_before {
            walk_until(&mut engine, |e| {
                !matches!(e.pending(), Pending::Priority { .. })
            });
            assert_eq!(answer(&mut engine, true), me());
        }
        settle(&mut engine, me());
        assert_ne!(library(&engine, me()), before, "ability {ability}");
    }
}

/// Nobody says yes: nothing happens to anybody, and the resolution ends.
#[test]
fn nobody_has_to() {
    let mut engine = table(771, [1, 2, 2]);
    let lives = seats().map(|seat| life(&engine, seat));
    let before = seats().map(|seat| hand(&engine, seat));
    use_driver(&mut engine, WHEEL);
    for seat in seats() {
        assert_eq!(answer(&mut engine, false), seat);
    }
    settle(&mut engine, me());
    assert_eq!(seats().map(|seat| hand(&engine, seat)), before);
    assert_eq!(seats().map(|seat| life(&engine, seat)), lives);
}

/// "Each player may discard a card. Each player who doesn't loses 3 life":
/// a player with an empty hand cannot, is not asked, and pays.
#[test]
fn a_player_who_cannot_counts_as_one_who_did_not() {
    let mut engine = table(772, [1, 0, 1]);
    let empty = engine
        .state()
        .zones
        .list(ZoneLocation::Hand(them()))
        .clone();
    for card in empty {
        engine
            .dev_state_mut(me())
            .expect("dev commands")
            .move_object(
                card,
                ZoneLocation::Library(them()),
                ZonePosition::Bottom,
                Cause::DevCommand,
            )
            .expect("the move");
    }
    let lives = seats().map(|seat| life(&engine, seat));
    use_driver(&mut engine, TOLL);
    assert_eq!(answer(&mut engine, false), me());
    assert_eq!(answer(&mut engine, true), third(), "the second has no card");
    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        panic!("a discard, not {:?}", engine.pending())
    };
    assert_eq!((player, options.len()), (third(), 1));
    engine
        .apply(third(), PlayerAction::ChooseObjects { objects: options })
        .expect("the discard");
    settle(&mut engine, me());
    assert_eq!(
        seats().map(|seat| life(&engine, seat)),
        [lives[0] - 3, lives[1] - 3, lives[2]]
    );
    assert_eq!(
        objects(&engine, ZoneLocation::Graveyard(third()), BEAR).len(),
        1
    );
}

/// CR 701.22a: the player who scries looks at their own library and orders
/// it; the controller of the ability learns nothing.
#[test]
fn another_player_scries_in_their_own_library() {
    let mut engine = table(773, [0, 1, 0]);
    let library = |engine: &Bench| {
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(them()))
            .clone()
    };
    let top = *library(&engine).last().expect("a library");
    use_driver(&mut engine, OMEN);
    assert_eq!(answer(&mut engine, true), them());
    let Pending::Arrange { player, cards, .. } = engine.pending().clone() else {
        panic!("a scry, not {:?}", engine.pending())
    };
    assert_eq!((player, cards), (them(), vec![top]));
    assert!(engine.information_pending_for(me()).is_none());
    let place = |place| {
        let Pending::Arrange { piles, .. } = engine.pending() else {
            unreachable!("just matched")
        };
        piles.iter().position(|pile| pile.place == place)
    };
    let bottom = place(ArrangePlace::LibraryBottom).expect("a bottom");
    let mut piles = vec![Vec::new(), Vec::new()];
    piles[bottom].push(top);
    engine
        .apply(them(), PlayerAction::Arrange { piles })
        .expect("the bottom");
    settle(&mut engine, me());
    assert_eq!(library(&engine).first(), Some(&top));
}

/// "Each player may search their library for up to two lands and put them
/// onto the battlefield tapped": nothing moves before the last search is
/// over, and only those who searched shuffle.
#[test]
fn those_who_say_yes_search_and_everything_found_enters_at_once() {
    let mut engine = table(775, [0, 0, 0]);
    let library = |engine: &Bench, seat| {
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(seat))
            .clone()
    };
    let before = seats().map(|seat| library(&engine, seat));
    let board = |engine: &Bench| engine.state().zones.list(ZoneLocation::Battlefield).len();
    let lands = board(&engine);
    use_driver(&mut engine, QUEST);
    assert_eq!(answer(&mut engine, true), me());
    assert_eq!(answer(&mut engine, false), them());
    assert_eq!(answer(&mut engine, true), third());
    let mut found = Vec::new();
    for (seat, take) in [(me(), 2), (third(), 1)] {
        let Pending::ChooseCards {
            player,
            options,
            min,
            max,
            ..
        } = engine.pending().clone()
        else {
            panic!("a search, not {:?}", engine.pending())
        };
        assert_eq!((player, min, max), (seat, 0, 2));
        assert_eq!(board(&engine), lands, "nothing has moved yet");
        let cards = options[..take].to_vec();
        found.extend(cards.clone());
        engine
            .apply(seat, PlayerAction::ChooseObjects { objects: cards })
            .expect("the finds");
    }
    settle(&mut engine, me());
    assert_eq!(board(&engine), lands + 3);
    for card in found {
        assert!(engine.state().object(card).is_some_and(|o| {
            o.zone == crate::zone::Zone::Battlefield
                && o.status.contains(crate::object::Status::TAPPED)
        }));
    }
    let after = seats().map(|seat| library(&engine, seat));
    assert_eq!(after[1], before[1], "who did not search does not shuffle");
    for seat in [0, 2] {
        let kept: Vec<ObjectId> = before[seat]
            .iter()
            .copied()
            .filter(|card| after[seat].contains(card))
            .collect();
        assert_eq!(kept.len(), after[seat].len());
        assert_ne!(kept, after[seat], "shuffled");
    }
}

/// Moves this seat's only card of that name into its graveyard.
fn bury(engine: &mut Bench, index: u32) -> ObjectId {
    let card = the(engine, ZoneLocation::Hand(me()), index);
    relocate(engine, card, ZoneLocation::Graveyard(me()));
    card
}

fn relocate(engine: &mut Bench, card: ObjectId, zone: ZoneLocation) {
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .move_object(card, zone, ZonePosition::Top, Cause::DevCommand)
        .expect("the move");
}

/// "Return this card and target creature card …": one event, so "whenever one
/// or more enter" triggers once; and a source that has left the graveyard is
/// a new object (CR 400.7) and stays away while the target still comes.
#[test]
fn this_card_and_its_target_return_in_one_event() {
    for source_leaves in [false, true] {
        let mut engine = bench(
            774,
            cards(),
            [
                Seat::with(&[COUNTING]).holding(&[RETURNER, BEAR]),
                Seat::default(),
            ],
        );
        // Before the main phase, whose offer then knows of the two.
        let [returner, bear] = [RETURNER, BEAR].map(|index| bury(&mut engine, index));
        to_main(&mut engine, me());
        let before = life(&engine, me());
        activate(&mut engine, me(), returner, 0);
        let Pending::ChooseTargets { .. } = engine.pending() else {
            panic!("a target, not {:?}", engine.pending())
        };
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![bear],
                    players: Vec::new(),
                },
            )
            .expect("the target");
        if source_leaves {
            relocate(&mut engine, returner, ZoneLocation::Exile(me()));
        }
        settle(&mut engine, me());
        let there = |card| {
            engine
                .state()
                .zones
                .list(ZoneLocation::Battlefield)
                .contains(&card)
        };
        assert_eq!((there(returner), there(bear)), (!source_leaves, true));
        assert_eq!(life(&engine, me()), before + 10, "one event");
        assert!(
            engine
                .state()
                .object(bear)
                .is_some_and(|o| { o.status.contains(crate::object::Status::TAPPED) })
        );
    }
}
