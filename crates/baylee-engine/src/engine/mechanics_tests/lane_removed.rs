//! Triggers on counters that come off a permanent, life lost at one time,
//! excess damage, a Vehicle that becomes crewed, a card foretold and creatures
//! that fight.

use super::*;
use crate::choice::PlayerAction;
use baylee_cards_dsl::{
    Amount, CounterKind, Filter, KeywordAction, Modifier, PlayerRel, TargetSlot, TargetSpec,
    Trigger, ZoneRef, activated, chapter, chapters, crew, static_ability, triggered,
};
use baylee_core::generated::subtypes::{artifact, enchantment};
use baylee_core::ids::Defender;

const WALKER: u32 = 99_790;
const BEAR: u32 = 99_791;
const VEHICLE: u32 = 99_792;
const WATCH: u32 = 99_793;
const RING: u32 = 99_794;
const CARD: u32 = 99_795;

static GAINS: &[Effect] = &[Effect::gain_life(1)];
const fn loyalty(cost: i8) -> AbilityDef {
    AbilityDef::Loyalty {
        cost,
        effects: GAINS,
        targets: None,
        second_targets: None,
        third_targets: None,
    }
}

const fn removed(each: bool, effects: &'static [Effect]) -> AbilityDef {
    triggered!(
        Trigger::CountersRemoved {
            kind: CounterKind::Loyalty,
            filter: &Filter::This,
            each,
        },
        effects,
    )
}

fn bear() -> &'static CardDef {
    card(
        BEAR,
        creature_face("Test bear", "{0}", 2, 9),
        KeywordSet::EMPTY,
        &[],
    )
}

/// How often each of the first `N` abilities of `source` has triggered.
fn fired<const N: usize>(engine: &Bench, source: ObjectId) -> [usize; N] {
    let mut times = [0; N];
    for entry in engine.journal().entries() {
        if let crate::event::GameEvent::AbilityTriggered {
            source: from,
            ability_index,
            ..
        } = entry.event
            && from == source
            && let Some(times) = times.get_mut(usize::try_from(ability_index).expect("an index"))
        {
            *times += 1;
        }
    }
    times
}

#[test]
fn counters_removed_at_one_time_are_one_event_and_each_of_them_one() {
    static LOYAL: &[AbilityDef] = &[
        removed(
            false,
            &[Effect::GainLife {
                amount: Amount::EventAmount,
            }],
        ),
        removed(true, &[Effect::gain_life(100)]),
        loyalty(-3),
        loyalty(1),
    ];
    let walker = card(
        WALKER,
        FaceDef {
            loyalty: Some(9),
            ..face("Test walker", "{0}", TypeSet::PLANESWALKER)
        },
        KeywordSet::EMPTY,
        LOYAL,
    );
    let mut engine = bench_now(
        99_790,
        vec![walker, bear()],
        [Seat::with(&[WALKER]), Seat::with(&[BEAR, BEAR])],
    );
    let walker = the(&engine, ZoneLocation::Battlefield, WALKER);
    engine
        .state
        .object_mut(walker)
        .expect("the walker")
        .counters
        .set(CounterKind::Loyalty, 9);
    to_main(&mut engine, me());
    activate(&mut engine, me(), walker, 2);
    settle(&mut engine, me());
    assert_eq!(fired(&engine, walker), [1, 3], "the cost took three off");
    assert_eq!(life(&engine, me()), 20 + 3 + 300 + 1);

    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == them()),
    );
    let attackers = objects(&engine, ZoneLocation::Battlefield, BEAR)
        .into_iter()
        .map(|bear| (bear, Defender::Planeswalker(walker)))
        .collect();
    engine
        .apply(them(), PlayerAction::DeclareAttackers { attackers })
        .expect("they attack the walker");
    to_main(&mut engine, me());
    assert_eq!(
        fired(&engine, walker),
        [2, 7],
        "two attackers deal their damage at one time"
    );
    assert_eq!(life(&engine, me()), 324 + 4 + 400);

    // Counters put on are none removed.
    activate(&mut engine, me(), walker, 3);
    settle(&mut engine, me());
    assert_eq!(fired(&engine, walker), [2, 7]);
}

#[test]
fn a_vehicle_becomes_crewed_with_each_crew_ability_and_first_once_a_turn() {
    static CREWED: &[AbilityDef] = &[
        performs(KeywordAction::BecomeCrewed, &Filter::This),
        performs(KeywordAction::BecomeCrewedFirst, &Filter::This),
        crew!(2),
    ];
    let mut vehicle = creature_face("Vehicle", "{0}", 2, 5);
    vehicle.types = TypeSet::ARTIFACT;
    vehicle.subtypes = &[artifact::VEHICLE];
    let mut engine = bench_now(
        99_791,
        vec![card(VEHICLE, vehicle, KeywordSet::EMPTY, CREWED), bear()],
        [
            Seat::with(&[VEHICLE, BEAR, BEAR, BEAR]),
            Seat::with(&[VEHICLE]),
        ],
    );
    let vehicle = objects(&engine, ZoneLocation::Battlefield, VEHICLE)
        .into_iter()
        .find(|id| engine.state().object(*id).expect("it").controller == me())
        .expect("my Vehicle");
    let bears = objects(&engine, ZoneLocation::Battlefield, BEAR);
    let ride = |engine: &mut Bench, bear: usize| {
        activate(engine, me(), vehicle, 2);
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![bears[bear]],
                },
            )
            .unwrap_or_else(|error| panic!("{error:?} for {:?}", engine.pending()));
    };
    to_main(&mut engine, me());
    ride(&mut engine, 0);
    assert_eq!(fired(&engine, vehicle), [0, 0], "not as the cost is paid");
    settle(&mut engine, me());
    assert_eq!(fired(&engine, vehicle), [1, 1]);
    ride(&mut engine, 1);
    settle(&mut engine, me());
    assert_eq!(fired(&engine, vehicle), [2, 1]);
    to_main(&mut engine, them());
    to_main(&mut engine, me());
    ride(&mut engine, 2);
    settle(&mut engine, me());
    assert_eq!(fired(&engine, vehicle), [3, 2], "a new turn");
}

const fn performs(action: KeywordAction, filter: &'static Filter) -> AbilityDef {
    triggered!(
        Trigger::Performs {
            action,
            who: PlayerRel::You,
            filter,
        },
        &[],
    )
}

#[test]
fn creatures_fight_each_for_itself_and_a_foretold_card_is_heard() {
    static WATCHES: &[AbilityDef] = &[
        performs(KeywordAction::Fight, &Filter::CREATURE),
        performs(KeywordAction::Foretell, &Filter::Any),
        static_ability!(
            Filter::This,
            Modifier::ForetellActionCostsLess {
                who: PlayerRel::You,
                amount: 2,
                first_each_turn_only: false,
            }
        ),
    ];
    static FIGHTS: &[AbilityDef] = &[activated!(
        Cost::FREE,
        &[Effect::Fight {
            fighter: TargetSlot::First,
            foe: TargetSlot::Second,
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        second_targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    )];
    let foretold = card(
        CARD,
        FaceDef {
            foretell: Some(ManaCost::parse("{U}")),
            ..face("Later", "{2}{U}", TypeSet::INSTANT)
        },
        KeywordSet::EMPTY,
        &[],
    );
    let mut engine = bench_now(
        99_792,
        vec![
            card(
                WATCH,
                face("Watcher", "{2}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                WATCHES,
            ),
            card(
                RING,
                face("Ring", "{2}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                FIGHTS,
            ),
            bear(),
            foretold,
        ],
        [
            Seat::with(&[WATCH, RING, BEAR, BEAR]).holding(&[CARD]),
            Seat::with(&[BEAR]),
        ],
    );
    let watch = the(&engine, ZoneLocation::Battlefield, WATCH);
    let ring = the(&engine, ZoneLocation::Battlefield, RING);
    let bears = objects(&engine, ZoneLocation::Battlefield, BEAR);
    let (mine, theirs): (Vec<_>, Vec<_>) = bears
        .into_iter()
        .partition(|id| engine.state().object(*id).expect("a bear").controller == me());
    to_main(&mut engine, me());
    for (one, other, times) in [(mine[0], theirs[0], 1), (mine[0], mine[1], 3)] {
        activate(&mut engine, me(), ring, 0);
        for target in [one, other] {
            engine
                .apply(
                    me(),
                    PlayerAction::ChooseTargets {
                        objects: vec![target],
                        players: vec![],
                    },
                )
                .unwrap_or_else(|error| panic!("{error:?} for {:?}", engine.pending()));
        }
        settle(&mut engine, me());
        assert_eq!(fired(&engine, watch), [times, 0]);
    }
    let held = objects(&engine, ZoneLocation::Hand(me()), CARD)[0];
    engine
        .apply(me(), PlayerAction::Foretell { card: held })
        .expect("it costs nothing here");
    settle(&mut engine, me());
    assert_eq!(fired(&engine, watch), [3, 1]);
}

#[test]
fn life_lost_at_one_time_is_one_event_and_each_player_s_loss_its_sum() {
    const fn lost(exactly: Option<u8>) -> AbilityDef {
        triggered!(
            Trigger::LifeLostAtOnce {
                who: PlayerRel::EachOpponent,
                exactly,
            },
            &[],
        )
    }
    const fn each_loses(n: u32) -> Effect {
        Effect::LoseLife {
            amount: Amount::Fixed(n),
            target: PlayerRel::EachOpponent,
        }
    }
    static WATCHES: &[AbilityDef] = &[lost(None), lost(Some(2))];
    static DRAINS: &[AbilityDef] = &[
        activated!(Cost::FREE, const { &[each_loses(2)] }),
        activated!(Cost::FREE, const { &[each_loses(2), each_loses(1)] }),
        activated!(
            Cost::FREE,
            &[Effect::DealDamage {
                amount: Amount::Fixed(2),
                target: TargetSpec::Player(PlayerRel::EachOpponent),
            }]
        ),
    ];
    let mut engine = bench_now(
        99_793,
        vec![
            card(
                WATCH,
                face("Watcher", "{2}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                WATCHES,
            ),
            card(
                RING,
                face("Ring", "{2}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                DRAINS,
            ),
            bear(),
        ],
        [
            Seat::with(&[WATCH, RING, BEAR, BEAR]),
            Seat::default(),
            Seat::default(),
        ],
    );
    let watch = the(&engine, ZoneLocation::Battlefield, WATCH);
    let ring = the(&engine, ZoneLocation::Battlefield, RING);
    to_main(&mut engine, me());
    for (drain, told) in [(0, [1, 1]), (1, [3, 2]), (2, [4, 3])] {
        activate(&mut engine, me(), ring, drain);
        settle(&mut engine, me());
        assert_eq!(fired(&engine, watch), told, "ability {drain}");
    }
    // Two attackers take four from one player at one time: not twice two.
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    let attackers = objects(&engine, ZoneLocation::Battlefield, BEAR)
        .into_iter()
        .map(|bear| (bear, Defender::Player(them())))
        .collect();
    engine
        .apply(me(), PlayerAction::DeclareAttackers { attackers })
        .expect("a legal attack");
    walk_until(&mut engine, |e| {
        holds_priority_in(e, me(), crate::turn::Step::End)
    });
    assert_eq!(fired(&engine, watch), [5, 3]);
}

#[test]
fn excess_damage_is_counted_for_each_permanent_and_once_for_all() {
    const THEIRS: Filter = Filter::ControlledBy(PlayerRel::EachOpponent);
    static WATCHES: &[AbilityDef] = &[
        triggered!(
            Trigger::ExcessDamage {
                to: &THEIRS,
                combat: Some(false),
                together: false,
            },
            &[Effect::GainLife {
                amount: Amount::EventAmount,
            }],
        ),
        triggered!(
            Trigger::ExcessDamage {
                to: &THEIRS,
                combat: None,
                together: true,
            },
            &[Effect::gain_life(100)],
        ),
        activated!(
            Cost::FREE,
            &[
                Effect::damage_each(11, &Filter::CREATURE),
                Effect::DestroyAll {
                    filter: &Filter::CREATURE,
                    no_regen: false,
                },
            ]
        ),
    ];
    let mut engine = bench_now(
        99_794,
        vec![
            card(
                WATCH,
                face("Watcher", "{2}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                WATCHES,
            ),
            bear(),
        ],
        [Seat::with(&[WATCH, BEAR]), Seat::with(&[BEAR, BEAR])],
    );
    let watch = the(&engine, ZoneLocation::Battlefield, WATCH);
    to_main(&mut engine, me());
    activate(&mut engine, me(), watch, 2);
    settle(&mut engine, me());
    assert_eq!(fired(&engine, watch), [2, 1]);
    assert_eq!(life(&engine, me()), 20 + 2 + 2 + 100);
}

#[test]
fn exactly_lethal_damage_is_no_excess() {
    static WATCHES: &[AbilityDef] = &[
        triggered!(
            Trigger::ExcessDamage {
                to: &Filter::CREATURE,
                combat: None,
                together: false,
            },
            &[],
        ),
        activated!(Cost::FREE, &[Effect::damage_each(9, &Filter::CREATURE)]),
    ];
    let mut engine = bench_now(
        99_795,
        vec![
            card(
                WATCH,
                face("Watcher", "{2}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                WATCHES,
            ),
            bear(),
        ],
        [Seat::with(&[WATCH]), Seat::with(&[BEAR])],
    );
    let watch = the(&engine, ZoneLocation::Battlefield, WATCH);
    to_main(&mut engine, me());
    activate(&mut engine, me(), watch, 1);
    settle(&mut engine, me());
    assert_eq!(fired(&engine, watch), [0]);
    assert!(objects(&engine, ZoneLocation::Battlefield, BEAR).is_empty());
}

#[test]
fn cards_exiled_from_two_zones_at_one_time_are_one_event() {
    static MINE: Filter = Filter::OwnedBy(PlayerRel::You);
    static WATCHES: &[AbilityDef] = &[
        triggered!(
            Trigger::ChangesZoneAll {
                origin: Some(ZoneRef::LibraryOrGraveyard),
                destination: Some(ZoneRef::Exile),
                filter: &MINE,
                exclude_self: false,
            },
            &[],
        ),
        triggered!(
            Trigger::ChangesZoneAll {
                origin: Some(ZoneRef::BattlefieldOrGraveyard),
                destination: Some(ZoneRef::Exile),
                filter: &MINE,
                exclude_self: false,
            },
            &[],
        ),
        activated!(Cost::FREE, &[Effect::gain_life(0)]),
    ];
    let mut engine = bench_now(
        99_796,
        vec![
            card(
                WATCH,
                face("Watcher", "{2}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                WATCHES,
            ),
            bear(),
        ],
        [
            Seat::with(&[WATCH, BEAR]).holding(&[BEAR]),
            Seat::with(&[BEAR]),
        ],
    );
    let watch = the(&engine, ZoneLocation::Battlefield, WATCH);
    to_main(&mut engine, me());
    // These cards at one time; what triggers is found at the next priority.
    let exile = |engine: &mut Bench, cards: &[ObjectId]| {
        for &id in cards {
            let to = ZoneLocation::Exile(me());
            engine
                .state
                .move_object(
                    id,
                    to,
                    crate::zone::ZonePosition::Bottom,
                    crate::event::Cause::Effect,
                )
                .expect("a card to exile");
        }
        activate(engine, me(), watch, 2);
        settle(engine, me());
        fired(engine, watch)
    };
    let top = |engine: &Bench, seat: PlayerId| {
        *engine
            .state()
            .zones
            .list(ZoneLocation::Library(seat))
            .last()
            .expect("a library")
    };
    let mine = objects(&engine, ZoneLocation::Battlefield, BEAR)
        .into_iter()
        .find(|id| engine.state().object(*id).unwrap().owner == me())
        .expect("my bear");
    let held = the(&engine, ZoneLocation::Hand(me()), BEAR);
    let library = [top(&engine, me()), top(&engine, them())];
    assert_eq!(exile(&mut engine, &[held]), [0, 0], "from the hand");
    assert_eq!(exile(&mut engine, &[library[0], mine]), [1, 1]);
    assert_eq!(exile(&mut engine, &[library[1]]), [1, 1], "not my card");
}

#[test]
fn a_final_chapter_triggers_and_resolves_once_and_no_other_does() {
    const SAGA: u32 = 99_796;
    static SAGAS: Filter = Filter::HasSubtype(enchantment::SAGA);
    static WATCHES: &[AbilityDef] = &[
        performs(KeywordAction::FinalChapterTrigger, &SAGAS),
        triggered!(
            Trigger::Performs {
                action: KeywordAction::FinalChapterResolve,
                who: PlayerRel::EachPlayer,
                filter: &SAGAS,
            },
            &[Effect::GainLife {
                amount: Amount::EventManaValue,
            }],
        ),
    ];
    // The second ability stands for the last two chapters.
    static CHAPTERS: &[AbilityDef] = &[
        chapter!(1, &[Effect::gain_life(0)]),
        chapters!(&[2, 3], &[Effect::gain_life(0)]),
    ];
    let mut engine = bench_now(
        99_797,
        vec![
            card(
                WATCH,
                face("Watcher", "{2}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                WATCHES,
            ),
            card(
                SAGA,
                FaceDef {
                    subtypes: &[enchantment::SAGA],
                    ..face("Test saga", "{5}", TypeSet::ENCHANTMENT)
                },
                KeywordSet::EMPTY,
                CHAPTERS,
            ),
        ],
        [Seat::with(&[WATCH, SAGA]), Seat::default()],
    );
    let watch = the(&engine, ZoneLocation::Battlefield, WATCH);
    let saga = the(&engine, ZoneLocation::Battlefield, SAGA);
    let lore = |engine: &Bench| {
        let saga = engine.state().object(saga).expect("the Saga");
        saga.counters.get(CounterKind::Lore)
    };
    to_main(&mut engine, me());
    settle(&mut engine, me());
    let began = lore(&engine);
    assert!(began < 3, "the last chapter is still to come: {began}");
    assert_eq!(fired(&engine, watch), [0, 0]);
    for next in began + 1..=3 {
        to_main(&mut engine, them());
        to_main(&mut engine, me());
        settle(&mut engine, me());
        let told = usize::from(next == 3);
        assert_eq!(fired(&engine, watch), [told, told], "chapter {next}");
    }
    assert!(objects(&engine, ZoneLocation::Battlefield, SAGA).is_empty());
    assert_eq!(life(&engine, me()), 25);
}
