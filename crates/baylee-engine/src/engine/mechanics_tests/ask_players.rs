//! "Each player may …": everybody decides in turn order before anything
//! happens (CR 101.4); and "return this card and target card", which moves
//! both in one event.

use super::*;
use crate::choice::{ArrangePlace, YesNoPrompt};
use crate::event::Cause;
use baylee_cards_dsl::{
    ActivationZone, Amount, Duration, Filter, Find, MoveSubject, PlayerRel, TargetReq, TargetSpec,
    Trigger, ZoneRef, triggered,
};

const DRIVER: u32 = 99_770;
const BEAR: u32 = 99_771;
const RETURNER: u32 = 99_772;
const COUNTING: u32 = 99_773;

const WHEEL: u32 = 0;
const TOLL: u32 = 1;
const OMEN: u32 = 2;
const QUEST: u32 = 3;
static DRIVE: &[AbilityDef] = &[
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::AskPlayers {
                players: PlayerRel::EachPlayer,
                hand: 0,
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
                hand: 1,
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
                hand: 0,
            }],
            then: &[Effect::PlayersSearch {
                players: PlayerRel::RememberedPlayer,
                filter: &Filter::LAND,
                count: Amount::Fixed(2),
                find: &Find::BATTLEFIELD_TAPPED,
            }],
        }],
        None,
    ),
];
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
