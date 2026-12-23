//! `Effect::ExileEventCardFromGraveyard` against made-up cards: the card the
//! trigger's event put into a graveyard, and no other object it became
//! before or after (CR 400.7).

use super::*;
use crate::event::Cause;
use baylee_cards_dsl::{
    Amount, CopyCleanup, CopyMod, Filter, PlayerRel, PriceTogether, TargetSlot, TargetSpec,
    TokenDef, Trigger, TriggerZone, ZoneRef, cost, triggered,
};

const VOID: u32 = 99_730;
const LIBRARY_VOID: u32 = 99_731;
const SHEPHERD: u32 = 99_732;
const BEAR: u32 = 99_733;
const MIMIC: u32 = 99_734;
const DRIVER: u32 = 99_735;
const KEEPER: u32 = 99_736;
const CHILL: u32 = 99_737;
const MOURNER: u32 = 99_738;
const BURIER: u32 = 99_739;
const HEIR: u32 = 99_729;

static EXILE_IT: &[Effect] = &[Effect::ExileEventCardFromGraveyard];
static VOIDS: &[AbilityDef] = &[triggered!(
    Trigger::PutIntoGraveyard {
        origin: None,
        filter: &Filter::Another
    },
    EXILE_IT
)];
static LIBRARY_VOIDS: &[AbilityDef] = &[triggered!(
    Trigger::PutIntoGraveyard {
        origin: Some(ZoneRef::Library),
        filter: &Filter::Any
    },
    EXILE_IT
)];
static ANOTHER_CARD_OF_YOURS: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::IsToken),
    Filter::ControlledByYou,
    Filter::Another,
]);
static COPY_IT: Effect = Effect::CreateTokenCopy {
    target: TargetSpec::EventObject,
    controller: PlayerRel::You,
    amount: Amount::Fixed(1),
    mods: &[CopyMod::SetPT(1, 1)],
    tapped: false,
    attacking: false,
    haste_until_eot: false,
    cleanup: CopyCleanup::None,
};
static SHEPHERDS: &[AbilityDef] = &[triggered!(
    Trigger::Dies(&ANOTHER_CARD_OF_YOURS),
    &[Effect::MayDo {
        effects: &[Effect::ExileEventCardFromGraveyard, COPY_IT],
    }]
)];
/// The same said about "the card exiled this way".
static KEEPERS: &[AbilityDef] = &[triggered!(
    Trigger::Dies(&ANOTHER_CARD_OF_YOURS),
    &[Effect::MayDo {
        effects: &[Effect::CaptureAffected {
            first: EXILE_IT,
            then: &[Effect::ForEachRemembered {
                filter: &Filter::Any,
                effects: &[COPY_IT],
            }],
        }],
    }]
)];
/// "Exile it. If you do, create a token that's a copy of that creature."
static MOURNERS: &[AbilityDef] = &[triggered!(
    Trigger::Dies(&ANOTHER_CARD_OF_YOURS),
    &[Effect::CaptureAffected {
        first: EXILE_IT,
        then: &[Effect::IfCondition {
            condition: baylee_cards_dsl::Condition::AmountAtLeast(Amount::RememberedCount, 1),
            then: &[Effect::CreateTokenCopyOfDeparted {
                amount: Amount::Fixed(1),
                mods: &[CopyMod::SetPT(1, 1)],
            }],
            otherwise: &[],
        }],
    }]
)];
/// "You may pay 2 life and exile it. If you do, create a token that's a copy
/// of that creature."
static BURIERS: &[AbilityDef] = &[triggered!(
    Trigger::Dies(&ANOTHER_CARD_OF_YOURS),
    &[Effect::PlayerMayPayTogether(&PriceTogether {
        player: PlayerRel::You,
        cost: cost!(PayLife(2)),
        paid: &[
            Effect::ExileEventCardFromGraveyard,
            Effect::CreateTokenCopyOfDeparted {
                amount: Amount::Fixed(1),
                mods: &[CopyMod::SetPT(1, 1)],
            },
        ],
        unpaid: &[],
    })]
)];
/// "Whenever another creature you control dies, create a token that's a copy
/// of that creature", tokens included; nothing is exiled.
static HEIRS: &[AbilityDef] = &[triggered!(
    Trigger::Dies(&ANOTHER_CREATURE_OF_YOURS),
    &[Effect::CreateTokenCopyOfDeparted {
        amount: Amount::Fixed(1),
        mods: &[CopyMod::SetPT(3, 3)],
    }]
)];
static ANOTHER_CREATURE_OF_YOURS: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Another]);
static CHILLS: &[AbilityDef] = &[triggered!(
    Trigger::PutIntoGraveyard {
        origin: Some(ZoneRef::Library),
        filter: &Filter::This
    },
    &[Effect::MayDo {
        effects: &[Effect::ExileEventCardFromGraveyard, Effect::gain_life(2)],
    }],
    zone = TriggerZone::Graveyard
)];
static MIMICS: &[AbilityDef] = &[free(
    &[Effect::BecomeCopy {
        subject: TargetSlot::This,
        subject_filter: None,
        original: TargetSpec::Object(&Filter::CREATURE),
        original_is_second_target: false,
        until_eot: false,
        mods: &[],
    }],
    Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
)];
static SOLDIER: TokenDef = TokenDef {
    name: "Soldier",
    types: TypeSet::CREATURE,
    power: Some(1),
    toughness: Some(1),
    ..TokenDef::DEFAULT
};

/// The driver's abilities, by index.
const MILL_ONE: u32 = 0;
const MILL_THEN_RETURN_LANDS: u32 = 1;
const MAKE_SOLDIER: u32 = 2;
const DESTROY_ONE: u32 = 3;
const DESTROY_ENCHANTMENTS: u32 = 4;
static MILL_YOURSELF: Effect = Effect::Mill {
    amount: Amount::Fixed(1),
    target: PlayerRel::You,
};
static ENCHANTMENTS: Filter = Filter::HasType(TypeSet::ENCHANTMENT);
static DRIVE: &[AbilityDef] = &[
    free(&[MILL_YOURSELF], None),
    free(
        &[
            MILL_YOURSELF,
            Effect::YourGraveyardToBattlefield {
                filter: &Filter::LAND,
                tapped: false,
            },
        ],
        None,
    ),
    free(&[Effect::CreateToken { token: &SOLDIER }], None),
    free(
        &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    ),
    free(&[Effect::destroy_all(&ENCHANTMENTS)], None),
];

fn board(seed: u64, battlefield: &[u32]) -> Bench {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let cards = vec![
        plain(VOID, face("Void", "{0}", TypeSet::ENCHANTMENT), VOIDS),
        plain(
            LIBRARY_VOID,
            face("Library Void", "{0}", TypeSet::ENCHANTMENT),
            LIBRARY_VOIDS,
        ),
        plain(SHEPHERD, creature_face("Shepherd", "{0}", 4, 4), SHEPHERDS),
        plain(KEEPER, creature_face("Keeper", "{0}", 4, 4), KEEPERS),
        plain(MOURNER, creature_face("Mourner", "{0}", 4, 4), MOURNERS),
        plain(BURIER, creature_face("Burier", "{0}", 4, 4), BURIERS),
        plain(HEIR, creature_face("Heir", "{0}", 4, 4), HEIRS),
        plain(CHILL, creature_face("Chill", "{0}", 1, 1), CHILLS),
        plain(BEAR, creature_face("Bear", "{0}", 2, 2), &[]),
        plain(MIMIC, creature_face("Mimic", "{0}", 3, 3), MIMICS),
        plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), DRIVE),
    ];
    let mut engine = bench(seed, cards, [Seat::with(battlefield), Seat::default()]);
    to_main(&mut engine, me());
    engine
}

fn use_driver(engine: &mut Bench, ability: u32) {
    let driver = the(engine, ZoneLocation::Battlefield, DRIVER);
    activate(engine, me(), driver, ability);
}

fn aim(engine: &mut Bench, object: ObjectId) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![object],
                players: vec![],
            },
        )
        .expect("a legal target");
}

fn zone_len(engine: &Bench, zone: ZoneLocation) -> usize {
    engine.state().zones.list(zone).len()
}

fn move_to(engine: &mut Bench, object: ObjectId, zone: ZoneLocation) {
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .move_object(object, zone, ZonePosition::Top, Cause::DevCommand)
        .expect("the move");
}

/// Passes until the stack holds one ability, another card's than the driver's,
/// and seat one has priority.
fn with_a_trigger_waiting(engine: &mut Bench) {
    walk_until(engine, |e| {
        let stack = e.state().zones.list(ZoneLocation::Stack);
        stack.len() == 1
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
            && e.state()
                .object(stack[0])
                .and_then(|object| object.ability)
                .is_some_and(|ability| ability.card != Some(CardIndex::new(DRIVER)))
    });
}

#[test]
fn a_card_put_there_is_exiled_and_the_void_itself_is_not() {
    let mut engine = board(730, &[VOID, DRIVER]);
    use_driver(&mut engine, MILL_ONE);
    settle(&mut engine, me());
    let (graveyard, exile) = (ZoneLocation::Graveyard(me()), ZoneLocation::Exile(me()));
    assert_eq!(
        (zone_len(&engine, graveyard), zone_len(&engine, exile)),
        (0, 1)
    );
    use_driver(&mut engine, DESTROY_ENCHANTMENTS);
    settle(&mut engine, me());
    assert_eq!(
        (zone_len(&engine, graveyard), zone_len(&engine, exile)),
        (1, 1)
    );
}

/// A card that left the graveyard in response is another object, wherever it
/// is, the same graveyard included.
#[test]
fn a_card_that_moved_on_is_left_alone() {
    let (graveyard, exile) = (ZoneLocation::Graveyard(me()), ZoneLocation::Exile(me()));
    for returned in [false, true] {
        let mut engine = board(731, &[LIBRARY_VOID, DRIVER]);
        use_driver(&mut engine, MILL_ONE);
        with_a_trigger_waiting(&mut engine);
        let milled = engine.state().zones.list(graveyard)[0];
        move_to(&mut engine, milled, ZoneLocation::Hand(me()));
        if returned {
            move_to(&mut engine, milled, graveyard);
        }
        settle(&mut engine, me());
        assert_eq!(zone_len(&engine, exile), 0, "returned: {returned}");
    }
}

/// The same where the instruction that milled the card moved it on before
/// anything could trigger: the land that came back is no card that was
/// milled, not even after it was put into the graveyard once more.
#[test]
fn a_card_moved_on_by_the_same_instruction_is_left_alone() {
    let mut engine = board(732, &[LIBRARY_VOID, DRIVER]);
    use_driver(&mut engine, MILL_THEN_RETURN_LANDS);
    with_a_trigger_waiting(&mut engine);
    let land = *engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .find(|id| {
            engine
                .state()
                .object(**id)
                .is_some_and(|o| o.characteristics().types.contains(TypeSet::LAND))
        })
        .expect("the milled land is on the battlefield");
    move_to(&mut engine, land, ZoneLocation::Graveyard(me()));
    settle(&mut engine, me());
    assert_eq!(zone_len(&engine, ZoneLocation::Exile(me())), 0);
    assert_eq!(zone_len(&engine, ZoneLocation::Graveyard(me())), 1);
}

/// "You may exile it. If you do, create a token that's a copy of that card":
/// the token copies it, though the card has moved again. No, and a card that is gone, buy no token, and the latter asks nobody.
#[test]
fn if_you_do_asks_for_the_exile() {
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Way {
        Yes,
        No,
        Gone,
    }
    let ways = [Way::Yes, Way::No, Way::Gone];
    for (watcher, way) in [SHEPHERD, KEEPER]
        .into_iter()
        .flat_map(|watcher| ways.map(|way| (watcher, way)))
    {
        let mut engine = board(733, &[watcher, BEAR, DRIVER]);
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        use_driver(&mut engine, DESTROY_ONE);
        aim(&mut engine, bear);
        with_a_trigger_waiting(&mut engine);
        if way == Way::Gone {
            move_to(&mut engine, bear, ZoneLocation::Hand(me()));
        } else {
            walk_until(&mut engine, |e| {
                matches!(e.pending(), Pending::YesNo { .. })
            });
            engine
                .apply(me(), PlayerAction::YesNo(way == Way::Yes))
                .expect("an answer");
        }
        settle(&mut engine, me());
        let sizes = token_sizes(&engine);
        let expected: &[_] = if way == Way::Yes {
            &[("Bear".to_string(), Some(1), Some(1))]
        } else {
            &[]
        };
        assert_eq!(sizes, expected, "{watcher} {way:?}");
        assert_eq!(
            zone_len(&engine, ZoneLocation::Exile(me())),
            usize::from(way == Way::Yes),
            "{watcher} {way:?}"
        );
    }
}

/// Name, power and toughness of every token on the battlefield.
fn token_sizes(engine: &Bench) -> Vec<(String, Option<i16>, Option<i16>)> {
    let state = engine.state();
    state
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .filter_map(|id| state.object(*id))
        .filter(|object| !object.is_card())
        .map(|object| {
            let it = object.characteristics();
            (state.names.get(it.name).to_string(), it.power, it.toughness)
        })
        .collect()
}

/// "A copy of that creature" is what died: a copy of a Bear makes a Bear,
/// though the card in exile is itself again. A card that left the graveyard
/// before is not exiled, and there is no token; the price is not asked for
/// then. Where nothing is exiled the token does not wait for the card.
#[test]
fn what_died_is_copied_as_it_was() {
    let watchers = [MOURNER, BURIER, HEIR];
    for (watcher, gone) in watchers.into_iter().flat_map(|w| [(w, false), (w, true)]) {
        let mut engine = board(737, &[watcher, BEAR, MIMIC, DRIVER]);
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        let mimic = the(&engine, ZoneLocation::Battlefield, MIMIC);
        activate(&mut engine, me(), mimic, 0);
        aim(&mut engine, bear);
        settle(&mut engine, me());
        use_driver(&mut engine, DESTROY_ONE);
        aim(&mut engine, mimic);
        with_a_trigger_waiting(&mut engine);
        if gone {
            move_to(&mut engine, mimic, ZoneLocation::Hand(me()));
        } else if watcher == BURIER {
            walk_until(&mut engine, |e| {
                matches!(e.pending(), Pending::YesNo { .. })
            });
            engine
                .apply(me(), PlayerAction::YesNo(true))
                .expect("the price");
        }
        settle(&mut engine, me());
        let size = if watcher == HEIR { Some(3) } else { Some(1) };
        let token = ("Bear".to_string(), size, size);
        let nothing = gone && watcher != HEIR;
        let expected = if nothing { vec![] } else { vec![token] };
        assert_eq!(token_sizes(&engine), expected, "{watcher} gone: {gone}");
        let paid = if watcher == BURIER && !gone { 2 } else { 0 };
        assert_eq!(life(&engine, me()), 20 - paid, "{watcher} gone: {gone}");
    }
}

/// A token that died is gone by the time it is copied.
#[test]
fn a_token_that_died_is_copied() {
    let mut engine = board(738, &[HEIR, DRIVER]);
    use_driver(&mut engine, MAKE_SOLDIER);
    settle(&mut engine, me());
    let soldier = *engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .find(|id| engine.state().object(**id).is_some_and(|o| !o.is_card()))
        .expect("the token");
    use_driver(&mut engine, DESTROY_ONE);
    aim(&mut engine, soldier);
    settle(&mut engine, me());
    let copy = ("Soldier".to_string(), Some(3), Some(3));
    assert_eq!(token_sizes(&engine), [copy]);
}

/// After the exile the event's object is the card in exile ("a copy of that
/// card", Myrkul, Lord of Bones): one that died as a copy of a Bear is
/// itself again there, and the token copies what is printed on it.
#[test]
fn what_is_copied_after_the_exile_is_the_exiled_card() {
    let mut engine = board(734, &[SHEPHERD, BEAR, MIMIC, DRIVER]);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    let mimic = the(&engine, ZoneLocation::Battlefield, MIMIC);
    activate(&mut engine, me(), mimic, 0);
    aim(&mut engine, bear);
    settle(&mut engine, me());
    use_driver(&mut engine, DESTROY_ONE);
    aim(&mut engine, mimic);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine
        .apply(me(), PlayerAction::YesNo(true))
        .expect("an answer");
    settle(&mut engine, me());
    assert_eq!(
        token_sizes(&engine),
        [("Mimic".to_string(), Some(1), Some(1))]
    );
}

/// "When this is put into your graveyard from your library, you may exile it.
/// If you do, …": the card watches from the graveyard it was milled into.
#[test]
fn a_milled_card_pays_with_itself() {
    for paid in [true, false] {
        let mut engine = board(736, &[CHILL, DRIVER]);
        let chill = the(&engine, ZoneLocation::Battlefield, CHILL);
        move_to(&mut engine, chill, ZoneLocation::Library(me()));
        let life = engine.state().players[0].life;
        use_driver(&mut engine, MILL_ONE);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::YesNo { .. })
        });
        engine
            .apply(me(), PlayerAction::YesNo(paid))
            .expect("an answer");
        settle(&mut engine, me());
        assert_eq!(
            (
                engine.state().players[0].life - life,
                zone_len(&engine, ZoneLocation::Exile(me())),
                zone_len(&engine, ZoneLocation::Graveyard(me())),
            ),
            if paid { (2, 1, 0) } else { (0, 0, 1) }
        );
    }
}

/// A token that dies is no card and leaves nothing to exile.
#[test]
fn a_token_leaves_nothing_to_exile() {
    let mut engine = board(735, &[VOID, DRIVER]);
    use_driver(&mut engine, MAKE_SOLDIER);
    settle(&mut engine, me());
    let soldier = *engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .find(|id| engine.state().object(**id).is_some_and(|o| !o.is_card()))
        .expect("the token");
    use_driver(&mut engine, DESTROY_ONE);
    aim(&mut engine, soldier);
    settle(&mut engine, me());
    assert_eq!(zone_len(&engine, ZoneLocation::Exile(me())), 0);
}
