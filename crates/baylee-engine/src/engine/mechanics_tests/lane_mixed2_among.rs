//! Choosing among the cards a step has just moved or revealed, and counting
//! them: how many, of what quality, the greatest number among them, the mana
//! symbols in their costs, and one search through every zone of a player.

use super::*;
use crate::event::Cause;
use crate::zone::ZonePosition;
use baylee_cards_dsl::{
    Amount, AmountCmp, CardNumber, ChooseMove, ChooseZone, Condition, CounterKind, DelayedStep,
    DelayedTriggerWhen, Duration, ExilePermission, Filter, Modifier, MoveSubject, PlayCostMode,
    PlayCount, PlaySource, PlayWindow, PlayerRel, PtCount, StepKind, TargetReq, TargetSlot,
    TargetSpec, ThisWay, Trigger, TriggerRemember, ZoneRef, ZoneSel, spell, static_ability,
    triggered,
};
use baylee_core::color::{Color, ColorSet};

const CARD: u32 = 9974;
/// A 5/5 for {5}, a 2/2 for {2}, and an artifact.
const GIANT: u32 = 9975;
const BEAR: u32 = 9976;
const IDOL: u32 = 9977;
/// An instant for {1} that gains its caster 1 life.
const ONE: u32 = 9978;
/// Costs {G}{G/U}, and is a sorcery that does nothing.
const HYBRID: u32 = 9979;

fn others() -> Vec<&'static CardDef> {
    static ONE_ABILITIES: &[AbilityDef] = &[spell!(&[Effect::GainLife {
        amount: Amount::Fixed(1),
    }])];
    static NOTHING: &[AbilityDef] = &[spell!(&[])];
    let plain = |index, face| card(index, face, KeywordSet::EMPTY, &[]);
    vec![
        plain(GIANT, creature_face("Giant", "{5}", 5, 5)),
        plain(BEAR, creature_face("Bear", "{2}", 2, 2)),
        plain(IDOL, face("Idol", "{0}", TypeSet::ARTIFACT)),
        card(
            ONE,
            face("One", "{1}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            ONE_ABILITIES,
        ),
        card(
            HYBRID,
            face("Hybrid", "{G}{G/U}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            NOTHING,
        ),
    ]
}

fn sorcery(abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        CARD,
        face("Rite", "{0}", TypeSet::SORCERY),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn begin(seed: u64, under_test: &'static CardDef, mine: Seat, theirs: Seat) -> Bench {
    let mut cards = others();
    cards.push(under_test);
    bench_now(seed, cards, [mine, theirs])
}

fn put(engine: &mut Bench, id: ObjectId, zone: ZoneLocation) {
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .move_object(id, zone, ZonePosition::Top, Cause::Effect)
        .expect("it moves");
}

/// Puts cards from a hand on top of that player's library, the first of them
/// uppermost.
fn stack(engine: &mut Bench, seat: PlayerId, cards: &[u32]) -> Vec<ObjectId> {
    let mut ids = Vec::new();
    for &index in cards.iter().rev() {
        let id = objects(engine, ZoneLocation::Hand(seat), index)[0];
        put(engine, id, ZoneLocation::Library(seat));
        ids.push(id);
    }
    ids.reverse();
    ids
}

fn cast(engine: &mut Bench) {
    to_main(engine, me());
    let rite = the(engine, ZoneLocation::Hand(me()), CARD);
    engine
        .apply(me(), PlayerAction::CastSpell { card: rite })
        .expect("the spell is offered");
}

fn aim(engine: &mut Bench, object: ObjectId) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![object],
                players: Vec::new(),
            },
        )
        .expect("a legal target");
}

/// The cards I am asked to choose from, once I am.
fn offered(engine: &mut Bench) -> Vec<ObjectId> {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == me()),
    );
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        unreachable!("walked to a choice");
    };
    options
}

fn choose(engine: &mut Bench, objects: &[ObjectId]) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: objects.to_vec(),
            },
        )
        .expect("a legal choice");
}

/// Answers the next question I am asked with yes or no.
fn answer(engine: &mut Bench, yes: bool) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == me()),
    );
    engine
        .apply(me(), PlayerAction::YesNo(yes))
        .expect("a yes or a no");
}

fn zone_of(engine: &Bench, id: ObjectId) -> Zone {
    engine.state().object(id).expect("a card stays one").zone
}

fn size(engine: &Bench, id: ObjectId) -> (Option<i16>, Option<i16>) {
    let chars = engine
        .state()
        .object(id)
        .expect("on the battlefield")
        .characteristics();
    (chars.power, chars.toughness)
}

// ------------------------------------------------ one of them is moved on

/// "Destroy all artifacts you don't control, then exile the top X cards of your
/// library, where X is the number of artifacts that were put into graveyards
/// from the battlefield this turn. You may put a creature card exiled this way
/// onto the battlefield. It gains haste. Return it to your hand at the beginning
/// of the next end step."
#[test]
fn one_creature_among_the_exiled_cards_visits_the_battlefield() {
    static THEIR_ARTIFACTS: Filter = Filter::And(&[
        Filter::ARTIFACT,
        Filter::ControlledBy(PlayerRel::EachOpponent),
    ]);
    static RAMPAGE: &[AbilityDef] = &[spell!(&[
        Effect::DestroyAll {
            filter: &THEIR_ARTIFACTS,
            no_regen: false,
        },
        Effect::CaptureAffected {
            first: &[Effect::ExileTop {
                who: PlayerRel::You,
                count: Amount::ThisWay(ThisWay::Destroyed(&Filter::ARTIFACT)),
            }],
            then: &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Remembered,
                filter: &Filter::CREATURE,
                min: 0,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::Battlefield { tapped: false },
                not_chosen_movement: ChooseMove::None,
                then: &[
                    Effect::ModifyEvent {
                        modifier: Modifier::AddKeyword(KeywordSet::HASTE),
                        duration: Duration::Indefinitely,
                    },
                    Effect::RegisterDelayedTrigger {
                        when: DelayedTriggerWhen::AtStep {
                            step: DelayedStep::EndStep,
                            whose: None,
                            this_turn_only: false,
                            recurring: false,
                        },
                        condition: None,
                        targets: None,
                        remember: TriggerRemember::EventObject,
                        effects: &[Effect::ReturnToHand {
                            target: TargetSpec::EventObject,
                        }],
                    },
                ],
                for_unchosen: &[],
            }],
        },
    ])];
    let mut engine = begin(
        9974,
        sorcery(RAMPAGE),
        Seat::with(&[IDOL]).holding(&[CARD, GIANT, IDOL, BEAR]),
        Seat::with(&[IDOL, IDOL]),
    );
    let top = stack(&mut engine, me(), &[GIANT, IDOL, BEAR]);
    cast(&mut engine);
    // Two artifacts were destroyed, so the Bear below them stays where it is.
    assert_eq!(offered(&mut engine), [top[0]]);
    choose(&mut engine, &[top[0]]);
    settle(&mut engine, me());
    assert_eq!(zone_of(&engine, top[0]), Zone::Battlefield);
    assert_eq!(zone_of(&engine, top[1]), Zone::Exile);
    assert_eq!(zone_of(&engine, top[2]), Zone::Library);
    assert!(
        engine
            .state()
            .object(top[0])
            .is_some_and(|giant| giant.characteristics().keywords.contains(KeywordSet::HASTE))
    );
    to_main(&mut engine, them());
    assert_eq!(zone_of(&engine, top[0]), Zone::Hand);
}

/// "Destroy all creatures, then return a creature card put into a graveyard this
/// way to the battlefield under your control. It's a black Zombie in addition to
/// its other colors and types": as it enters, not afterwards.
#[test]
fn one_of_the_destroyed_creatures_comes_back_as_a_zombie() {
    const WATCHER: u32 = 9980;
    static WATCHES: &[AbilityDef] = &[triggered!(
        Trigger::EntersBattlefield(&Filter::HasSubtype(
            baylee_core::generated::subtypes::creature::ZOMBIE
        )),
        &[Effect::GainLife {
            amount: Amount::Fixed(3),
        }]
    )];
    static SELECTION: &[AbilityDef] = &[spell!(&[Effect::CaptureAffected {
        first: &[Effect::DestroyAll {
            filter: &Filter::CREATURE,
            no_regen: false,
        }],
        then: &[Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: ChooseZone::Remembered,
            filter: &Filter::CREATURE,
            min: 1,
            max: Amount::Fixed(1),
            reveal_chosen: false,
            movement: ChooseMove::None,
            not_chosen_movement: ChooseMove::None,
            then: &[Effect::MoveAndModify {
                subject: MoveSubject::Target(TargetSpec::EventObject),
                expected_origin: Some(ZoneRef::Graveyard),
                blink: false,
                owner_control: false,
                tapped: false,
                face: None,
                counters: None,
                modifiers: &[
                    Modifier::AddSubtype(baylee_core::generated::subtypes::creature::ZOMBIE),
                    Modifier::AddColor(ColorSet::from_slice(&[Color::Black])),
                ],
                duration: Duration::Indefinitely,
                attach_source: false,
                when_source_leaves: None,
            }],
            for_unchosen: &[],
        }],
    }])];
    let mut cards = others();
    cards.push(sorcery(SELECTION));
    cards.push(card(
        WATCHER,
        face("Watcher", "{0}", TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        WATCHES,
    ));
    let mut engine = bench_now(
        9975,
        cards,
        [
            Seat::with(&[BEAR, WATCHER]).holding(&[CARD, BEAR]),
            Seat::with(&[GIANT]),
        ],
    );
    // One that was there before is not one put there this way.
    let older = the(&engine, ZoneLocation::Hand(me()), BEAR);
    put(&mut engine, older, ZoneLocation::Graveyard(me()));
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    let giant = the(&engine, ZoneLocation::Battlefield, GIANT);
    cast(&mut engine);
    let mut options = offered(&mut engine);
    options.sort_unstable();
    let mut both = vec![bear, giant];
    both.sort_unstable();
    assert_eq!(options, both, "either player's, and not the older one");
    choose(&mut engine, &[giant]);
    settle(&mut engine, me());
    let back = engine.state().object(giant).expect("a card stays one");
    assert_eq!((back.zone, back.controller), (Zone::Battlefield, me()));
    assert!(back.characteristics().colors.contains(Color::Black));
    assert_eq!(life(&engine, me()), 23, "it entered as a Zombie");
    assert_eq!(zone_of(&engine, bear), Zone::Graveyard);
}

/// "At the beginning of your upkeep, each player mills three cards. You may
/// exile a creature card from among the cards milled this way. If you do, this
/// becomes a copy of that card, except it has this ability": turn after turn.
#[test]
fn a_shapeshifter_copies_one_of_the_milled_creatures() {
    static MILLS: &[AbilityDef] = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::You,
        },
        &[Effect::CaptureAffected {
            first: &[Effect::Mill {
                target: PlayerRel::EachPlayer,
                amount: Amount::Fixed(3),
            }],
            then: &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Remembered,
                filter: &Filter::CREATURE,
                min: 0,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::Exile,
                not_chosen_movement: ChooseMove::None,
                then: &[Effect::BecomeCopy {
                    subject: TargetSlot::This,
                    subject_filter: None,
                    original: TargetSpec::EventObject,
                    original_is_second_target: false,
                    until_eot: false,
                    mods: &[baylee_cards_dsl::CopyMod::KeepResolvingAbility],
                }],
                for_unchosen: &[],
            }],
        }]
    )];
    let shifter = card(
        CARD,
        creature_face("Shifter", "{0}", 1, 1),
        KeywordSet::EMPTY,
        MILLS,
    );
    let mut engine = begin(
        9976,
        shifter,
        Seat::with(&[CARD]).holding(&[BEAR]),
        Seat::default().holding(&[GIANT, IDOL]),
    );
    to_main(&mut engine, me());
    let shifter = the(&engine, ZoneLocation::Battlefield, CARD);
    let theirs = stack(&mut engine, them(), &[IDOL, GIANT]);
    // They draw the Idol for their turn, and mill the Giant in my next upkeep.
    assert_eq!(offered(&mut engine), [theirs[1]]);
    choose(&mut engine, &[theirs[1]]);
    to_main(&mut engine, me());
    assert_eq!(zone_of(&engine, theirs[1]), Zone::Exile);
    assert_eq!(size(&engine, shifter), (Some(5), Some(5)));
    // A copy that has the ability uses it again.
    let mine = stack(&mut engine, me(), &[BEAR]);
    assert_eq!(offered(&mut engine), mine);
    choose(&mut engine, &[]);
    to_main(&mut engine, me());
    assert_eq!(zone_of(&engine, mine[0]), Zone::Graveyard);
    assert_eq!(size(&engine, shifter), (Some(5), Some(5)), "nothing chosen");
}

// ----------------------------------------------------- what they add up to

/// "As many times as you choose, you may exile the top card of your library. If
/// the total mana value of the cards exiled this way is 7 or less, you may cast
/// any number of spells from among those cards without paying their mana costs."
#[test]
fn cards_are_exiled_until_i_stop_and_cast_if_they_cost_little_together() {
    static CALAMITY: &[AbilityDef] = &[spell!(&[Effect::CaptureAffected {
        first: &[Effect::RepeatProcess {
            effects: &[Effect::ExileTop {
                who: PlayerRel::You,
                count: Amount::Fixed(1),
            }],
            max_times: None,
            pre_condition: Some(Condition::AmountAtLeast(
                Amount::LibrarySize(PlayerRel::You),
                1,
            )),
            post_condition: None,
            optional: true,
            optional_before_first: true,
            per_pass_this_way: false,
        }],
        then: &[Effect::IfCondition {
            condition: Condition::AmountCompare {
                left: &Amount::RememberedManaValue,
                op: AmountCmp::AtMost,
                right: &Amount::Fixed(7),
            },
            then: &[Effect::Play {
                source: PlaySource::Remembered,
                filter: &Filter::Any,
                controller: PlayerRel::You,
                count: PlayCount::All,
                cost: PlayCostMode::WithoutPayingManaCost,
                cast_only: true,
                copy: false,
                exile_instead_of_graveyard: false,
                optional: true,
            }],
            otherwise: &[],
        }],
    }])];
    for (seed, exiled, cast_them) in [(9977, 2, true), (9978, 3, false)] {
        let mut engine = begin(
            seed,
            sorcery(CALAMITY),
            Seat::default().holding(&[CARD, GIANT, BEAR, ONE]),
            Seat::default(),
        );
        let top = stack(&mut engine, me(), &[GIANT, BEAR, ONE]);
        cast(&mut engine);
        for _ in 0..exiled {
            answer(&mut engine, true);
        }
        // What the house AI goes by when it is asked again.
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::YesNo { .. })
        });
        assert!(matches!(
            engine.decision_context().effects,
            [Effect::RepeatProcess { .. }, ..]
        ));
        answer(&mut engine, false);
        if cast_them {
            for left in (1..=2).rev() {
                let options = offered(&mut engine);
                assert_eq!(options.len(), left, "seven together: {options:?}");
                choose(&mut engine, &options[..1]);
            }
        }
        settle(&mut engine, me());
        let zones: Vec<Zone> = top.iter().map(|&id| zone_of(&engine, id)).collect();
        let expected = if cast_them {
            [Zone::Battlefield, Zone::Battlefield, Zone::Library]
        } else {
            [Zone::Exile; 3]
        };
        assert_eq!(zones, expected, "{exiled} cards");
    }
}

/// "Choose target creature. Exile the top card of your library. You may have
/// this deal damage to that creature equal to the exiled card's mana value. If
/// you don't, you may play that card until end of turn."
#[test]
fn an_exiled_card_is_damage_or_a_card_to_play_this_turn() {
    static SPARK: &[AbilityDef] = &[spell!(
        &[Effect::CaptureAffected {
            first: &[Effect::ExileTop {
                who: PlayerRel::You,
                count: Amount::Fixed(1),
            }],
            then: &[Effect::MayDoElse {
                then: &[Effect::DealDamage {
                    amount: Amount::RememberedManaValue,
                    target: TargetSpec::Object(&Filter::CREATURE),
                }],
                otherwise: &[Effect::GrantRememberedExilePermission {
                    filter: &Filter::Any,
                    permission: ExilePermission::play(PlayWindow::ThisTurn),
                }],
            }],
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    )];
    for (seed, burns) in [(9979, true), (9980, false)] {
        let mut engine = begin(
            seed,
            sorcery(SPARK),
            Seat::default().holding(&[CARD, BEAR, IDOL]),
            Seat::with(&[BEAR]),
        );
        let top = stack(&mut engine, me(), if burns { &[BEAR] } else { &[IDOL] });
        let target = the(&engine, ZoneLocation::Battlefield, BEAR);
        cast(&mut engine);
        aim(&mut engine, target);
        answer(&mut engine, burns);
        settle(&mut engine, me());
        let playable = |engine: &mut Bench| {
            engine
                .apply(me(), PlayerAction::CastSpell { card: top[0] })
                .is_ok()
        };
        assert_eq!(zone_of(&engine, top[0]), Zone::Exile);
        if burns {
            assert_eq!(zone_of(&engine, target), Zone::Graveyard);
            assert!(!playable(&mut engine), "one or the other");
        } else {
            assert_eq!(zone_of(&engine, target), Zone::Battlefield);
            assert!(playable(&mut engine));
            settle(&mut engine, me());
            assert_eq!(zone_of(&engine, top[0]), Zone::Battlefield);
        }
    }
}

/// "Look at the top cards, put them into your graveyard. You gain life equal to
/// the greatest power among creature cards put into your graveyard this way."
#[test]
fn the_greatest_power_among_the_cards_put_into_the_graveyard() {
    static TASTE: &[AbilityDef] = &[spell!(&[
        Effect::Mill {
            target: PlayerRel::EachPlayer,
            amount: Amount::Fixed(2),
        },
        Effect::GainLife {
            amount: Amount::GreatestThisWay {
                what: ThisWay::Milled(&Filter::CREATURE),
                of: CardNumber::Power,
                who: PlayerRel::You,
            },
        },
        Effect::LoseLife {
            amount: Amount::GreatestThisWay {
                what: ThisWay::Milled(&Filter::Any),
                of: CardNumber::ManaValue,
                who: PlayerRel::EachPlayer,
            },
            target: PlayerRel::Opponent,
        },
    ])];
    let mut engine = begin(
        9981,
        sorcery(TASTE),
        Seat::default().holding(&[CARD, BEAR, BEAR, GIANT]),
        Seat::default().holding(&[GIANT, IDOL]),
    );
    // A Giant that was there before counts for nothing.
    let older = the(&engine, ZoneLocation::Hand(me()), GIANT);
    put(&mut engine, older, ZoneLocation::Graveyard(me()));
    stack(&mut engine, them(), &[GIANT, IDOL]);
    to_main(&mut engine, me());
    stack(&mut engine, me(), &[BEAR, BEAR]);
    cast(&mut engine);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 22, "my Bears, not their Giant");
    assert_eq!(life(&engine, them()), 15, "the Giant's mana value of all");
}

/// "Exile the top card of each player's library and put a fetch counter on each
/// of them. Put a +1/+1 counter on [this] for each noncreature card exiled this
/// way."
#[test]
fn every_exiled_card_is_marked_and_some_of_them_count() {
    static FETCHES: &[AbilityDef] = &[triggered!(
        Trigger::EntersBattlefield(&Filter::This),
        &[Effect::CaptureAffected {
            first: &[Effect::ExileTop {
                who: PlayerRel::EachPlayer,
                count: Amount::Fixed(1),
            }],
            then: &[
                Effect::ForEachRemembered {
                    filter: &Filter::Any,
                    effects: &[Effect::CountersInExile {
                        card: TargetSpec::EventObject,
                        kind: CounterKind::Charge,
                        amount: Amount::Fixed(1),
                    }],
                },
                Effect::AddCounterSource {
                    kind: CounterKind::P1P1,
                    amount: Amount::ThisWay(ThisWay::Exiled(&Filter::NONCREATURE)),
                },
            ],
        }]
    )];
    let dog = card(
        CARD,
        creature_face("Dog", "{0}", 3, 3),
        KeywordSet::EMPTY,
        FETCHES,
    );
    let mut engine = begin(
        9982,
        dog,
        Seat::default().holding(&[CARD, GIANT]),
        Seat::default().holding(&[IDOL]),
    );
    let theirs = stack(&mut engine, them(), &[IDOL]);
    to_main(&mut engine, me());
    let mine = stack(&mut engine, me(), &[GIANT]);
    cast(&mut engine);
    settle(&mut engine, me());
    for id in [mine[0], theirs[0]] {
        let object = engine.state().object(id).expect("a card stays one");
        assert_eq!(object.zone, Zone::Exile);
        assert_eq!(object.counters.get(CounterKind::Charge), 1);
    }
    let dog = the(&engine, ZoneLocation::Battlefield, CARD);
    assert_eq!(size(&engine, dog), (Some(4), Some(4)), "one Idol");
}

/// "You may reveal a Dinosaur card from your hand. If you do or if you control
/// another Dinosaur, you gain 3 life."
#[test]
fn a_revealed_card_or_one_in_play_is_enough() {
    static OTHER: Filter =
        Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou]);
    static REVEALS: &[AbilityDef] = &[triggered!(
        Trigger::EntersBattlefield(&Filter::This),
        &[Effect::CaptureAffected {
            first: &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Hand(PlayerRel::You),
                filter: &Filter::CREATURE,
                min: 0,
                max: Amount::Fixed(1),
                reveal_chosen: true,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[],
                for_unchosen: &[],
            }],
            then: &[Effect::IfCondition {
                condition: Condition::Any(&[
                    Condition::AmountAtLeast(Amount::RememberedCount, 1),
                    Condition::BattlefieldCount(&OTHER, 1),
                ]),
                then: &[Effect::GainLife {
                    amount: Amount::Fixed(3),
                }],
                otherwise: &[],
            }],
        }]
    )];
    let kincaller = || {
        card(
            CARD,
            creature_face("Kincaller", "{0}", 3, 3),
            KeywordSet::EMPTY,
            REVEALS,
        )
    };
    for (seed, reveals, companion, gained) in [
        (9983, true, false, 3),
        (9984, false, true, 3),
        (9985, false, false, 0),
        (9986, true, true, 3),
    ] {
        let mine = if companion {
            Seat::with(&[BEAR])
        } else {
            Seat::default()
        };
        let mut engine = begin(
            seed,
            kincaller(),
            mine.holding(&[CARD, GIANT]),
            Seat::with(&[BEAR]),
        );
        let giant = the(&engine, ZoneLocation::Hand(me()), GIANT);
        cast(&mut engine);
        assert_eq!(offered(&mut engine), [giant]);
        let shown = [giant];
        choose(&mut engine, if reveals { &shown } else { &[] });
        settle(&mut engine, me());
        assert_eq!(
            life(&engine, me()),
            20 + gained,
            "revealed {reveals}, in play {companion}"
        );
        assert_eq!(zone_of(&engine, giant), Zone::Hand);
    }
}

// ------------------------------------------------------------ mana symbols

/// "Reveal any number of cards in your hand. You gain 2 life for each green mana
/// symbol in those cards' mana costs", and "reveal the top two cards of your
/// library. For each blue mana symbol in the mana costs of the revealed cards,
/// target opponent mills a card. Then put the cards you revealed this way on the
/// bottom of your library in any order." A hybrid symbol is both of its colors.
#[test]
fn mana_symbols_are_counted_among_revealed_cards() {
    static FEAST: &[AbilityDef] = &[spell!(
        &[
            Effect::CaptureAffected {
                first: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Hand(PlayerRel::You),
                    filter: &Filter::Any,
                    min: 0,
                    max: Amount::HandSize(PlayerRel::You),
                    reveal_chosen: true,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[],
                }],
                then: &[Effect::GainLife {
                    amount: Amount::Times {
                        base: &Amount::ManaSymbolsIn {
                            zone: ZoneSel::HandYou,
                            filter: &Filter::IsRemembered,
                            color: Color::Green,
                        },
                        factor: 2,
                    },
                }],
            },
            Effect::CaptureAffected {
                first: &[Effect::RevealTop {
                    player: PlayerRel::You,
                    count: Amount::Fixed(2),
                    filter: &Filter::Any,
                    if_matches: &[],
                    otherwise: &[],
                }],
                then: &[
                    Effect::Mill {
                        target: PlayerRel::Chosen,
                        amount: Amount::ManaSymbolsIn {
                            zone: ZoneSel::LibraryYou,
                            filter: &Filter::IsRemembered,
                            color: Color::Blue,
                        },
                    },
                    Effect::ChooseCardEx {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Remembered,
                        filter: &Filter::Any,
                        min: 0,
                        max: Amount::Fixed(0),
                        reveal_chosen: false,
                        movement: ChooseMove::None,
                        not_chosen_movement: ChooseMove::BottomOfLibraryChosenOrder,
                        then: &[],
                        for_unchosen: &[],
                    },
                ],
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    )];
    let mut engine = begin(
        9987,
        sorcery(FEAST),
        Seat::default().holding(&[CARD, HYBRID, HYBRID, HYBRID, BEAR, ONE]),
        Seat::default(),
    );
    to_main(&mut engine, me());
    let top = stack(&mut engine, me(), &[ONE, HYBRID]);
    let hybrids = objects(&engine, ZoneLocation::Hand(me()), HYBRID);
    let below = engine
        .state()
        .zones
        .list(ZoneLocation::Library(me()))
        .iter()
        .rev()
        .nth(2)
        .copied()
        .expect("a library of sixty");
    cast(&mut engine);
    if matches!(
        engine.pending(),
        Pending::ChooseTargets { .. } | Pending::ChoosePlayer { .. }
    ) {
        let action = if matches!(engine.pending(), Pending::ChoosePlayer { .. }) {
            PlayerAction::ChoosePlayer(them())
        } else {
            PlayerAction::ChooseTargets {
                objects: Vec::new(),
                players: vec![them()],
            }
        };
        engine.apply(me(), action).expect("a legal target");
    }
    assert_eq!(offered(&mut engine).len(), 3, "both Hybrids and the Bear");
    choose(&mut engine, &hybrids[..1]);
    settle(&mut engine, me());
    // {G}{G/U} is two green symbols, and one blue one.
    assert_eq!(life(&engine, me()), 24);
    let milled = engine
        .state()
        .zones
        .list(ZoneLocation::Graveyard(them()))
        .len();
    assert_eq!(milled, 1);
    let library = engine.state().zones.list(ZoneLocation::Library(me()));
    assert_eq!(library.last(), Some(&below), "the next card is on top now");
    let mut bottom = library[..2].to_vec();
    bottom.sort_unstable();
    let mut revealed = top;
    revealed.sort_unstable();
    assert_eq!(bottom, revealed);
}

/// "Power and toughness are each equal to the number of green mana symbols in
/// the mana costs of cards in your graveyard" and "each creature you control
/// gets +1/+1 for each green mana symbol in its mana cost."
#[test]
fn mana_symbols_give_sizes() {
    const LEAF: u32 = 9981;
    static STALKS: &[AbilityDef] = &[static_ability!(
        Filter::This,
        Modifier::SetPTToCount(PtCount::Of(&Amount::ManaSymbolsIn {
            zone: ZoneSel::GraveyardYou,
            filter: &Filter::Any,
            color: Color::Green,
        }))
    )];
    static LIGHT: &[AbilityDef] = &[static_ability!(
        Filter::YOUR_CREATURE,
        Modifier::ModifyPTByCount(PtCount::ManaSymbolsOfAffected(Color::Green))
    )];
    let mut cards = others();
    cards.push(card(
        CARD,
        creature_face("Stalker", "{0}", 1, 1),
        KeywordSet::EMPTY,
        STALKS,
    ));
    cards.push(card(
        9982,
        face("Light", "{0}", TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        LIGHT,
    ));
    cards.push(card(
        LEAF,
        creature_face("Leaf", "{G}{G/U}{W}", 1, 1),
        KeywordSet::EMPTY,
        &[],
    ));
    let mut engine = bench_now(
        9988,
        cards,
        [
            Seat::with(&[CARD, 9982, LEAF, BEAR]).holding(&[HYBRID, HYBRID, LEAF]),
            Seat::with(&[LEAF]),
        ],
    );
    for id in objects(&engine, ZoneLocation::Hand(me()), HYBRID) {
        put(&mut engine, id, ZoneLocation::Graveyard(me()));
    }
    to_main(&mut engine, me());
    let stalker = the(&engine, ZoneLocation::Battlefield, CARD);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    assert_eq!(size(&engine, stalker), (Some(4), Some(4)));
    assert_eq!(size(&engine, bear), (Some(2), Some(2)));
    for leaf in objects(&engine, ZoneLocation::Battlefield, LEAF) {
        let mine = engine
            .state()
            .object(leaf)
            .is_some_and(|leaf| leaf.controller == me());
        let expected = if mine { 3 } else { 1 };
        assert_eq!(size(&engine, leaf), (Some(expected), Some(expected)));
    }
    let leaf = the(&engine, ZoneLocation::Hand(me()), LEAF);
    put(&mut engine, leaf, ZoneLocation::Graveyard(me()));
    to_main(&mut engine, them());
    assert_eq!(size(&engine, stalker), (Some(6), Some(6)), "two more");
}

// ------------------------------------------- one search through all zones

/// "Exile a card from an opponent's graveyard. Then search its owner's
/// graveyard, hand, and library for any number of cards with that name and
/// exile them. That player shuffles, then draws a card for each card exiled
/// from their hand this way."
#[test]
fn what_shares_a_name_with_the_exiled_card_is_searched_for_and_drawn_for() {
    static COVERS: &[AbilityDef] = &[spell!(&[Effect::CaptureAffected {
        first: &[Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: ChooseZone::Graveyard(PlayerRel::EachOpponent),
            filter: &Filter::Any,
            min: 1,
            max: Amount::Fixed(1),
            reveal_chosen: false,
            movement: ChooseMove::Exile,
            not_chosen_movement: ChooseMove::None,
            then: &[],
            for_unchosen: &[],
        }],
        then: &[Effect::ForEachRemembered {
            filter: &Filter::Any,
            effects: &[
                Effect::NameOf {
                    card: TargetSpec::EventObject,
                },
                Effect::CaptureAffected {
                    first: &[Effect::ExileNamed {
                        whose: PlayerRel::OwnerOfEvent,
                        most: None,
                        all: false,
                        from_hand: true,
                    }],
                    then: &[Effect::DrawCardsFor {
                        who: PlayerRel::OwnerOfEvent,
                        amount: Amount::RememberedCount,
                    }],
                },
            ],
        }],
    }])];
    let mut engine = begin(
        9989,
        sorcery(COVERS),
        Seat::default().holding(&[CARD, BEAR]),
        Seat::with(&[BEAR]).holding(&[BEAR, BEAR, BEAR, BEAR, BEAR, IDOL]),
    );
    let theirs = objects(&engine, ZoneLocation::Hand(them()), BEAR);
    put(&mut engine, theirs[0], ZoneLocation::Graveyard(them()));
    put(&mut engine, theirs[1], ZoneLocation::Graveyard(them()));
    put(&mut engine, theirs[2], ZoneLocation::Library(them()));
    cast(&mut engine);
    let mut buried = offered(&mut engine);
    buried.sort_unstable();
    let mut both = vec![theirs[0], theirs[1]];
    both.sort_unstable();
    assert_eq!(buried, both, "any card of their graveyard, and none of mine");
    choose(&mut engine, &[theirs[0]]);
    let mut options = offered(&mut engine);
    options.sort_unstable();
    let mut named = theirs[1..].to_vec();
    named.sort_unstable();
    assert_eq!(options, named, "every other Bear of theirs but the one in play");
    let count = |engine: &Bench, zone| engine.state().zones.list(zone).len();
    let library = count(&engine, ZoneLocation::Library(them()));
    choose(&mut engine, &[theirs[1], theirs[2], theirs[3]]);
    settle(&mut engine, me());
    let zones: Vec<Zone> = theirs.iter().map(|&id| zone_of(&engine, id)).collect();
    assert_eq!(zones[..4], [Zone::Exile; 4]);
    assert_eq!(zones[4], Zone::Hand, "nobody has to find it");
    let hand = count(&engine, ZoneLocation::Hand(them()));
    assert_eq!(hand, 3, "a Bear, the Idol and one card for the Bear exiled from it");
    assert_eq!(count(&engine, ZoneLocation::Library(them())), library - 2);
}

// ----------------------------------------------------------------- primes

/// "At the beginning of your end step, if you control a prime number of lands".
#[test]
fn a_prime_number_of_lands_is_asked_for() {
    const FIELD: u32 = 9983;
    static YOUR_LANDS: Filter = Filter::And(&[Filter::LAND, Filter::ControlledByYou]);
    static COUNTS: &[AbilityDef] = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::End,
            whose: PlayerRel::You,
        },
        &[Effect::GainLife {
            amount: Amount::Fixed(1),
        }],
        condition = Some(Condition::AmountIsPrime(Amount::CountOf {
            filter: &YOUR_LANDS,
            zone: ZoneSel::Battlefield,
        }))
    )];
    for (seed, lands, gained) in [(9990, 1, 0), (9991, 2, 1), (9992, 4, 0), (9993, 5, 1)] {
        let mut cards = others();
        cards.push(card(
            CARD,
            face("Counter", "{0}", TypeSet::ENCHANTMENT),
            KeywordSet::EMPTY,
            COUNTS,
        ));
        cards.push(card(
            FIELD,
            face("Field", "", TypeSet::LAND),
            KeywordSet::EMPTY,
            &[],
        ));
        let mut mine = vec![CARD];
        mine.extend(std::iter::repeat_n(FIELD, lands));
        let mut engine = bench_now(seed, cards, [Seat::with(&mine), Seat::with(&[FIELD])]);
        to_main(&mut engine, me());
        to_main(&mut engine, them());
        assert_eq!(life(&engine, me()), 20 + gained, "{lands} lands");
    }
}

// ------------------------------------------------- several target players

fn seat(n: u8) -> PlayerId {
    PlayerId::new(n)
}

fn cards_in(engine: &Bench, zone: ZoneLocation) -> usize {
    engine.state().zones.list(zone).len()
}

/// Names `players` as the targets of what is being put on the stack.
fn name(engine: &mut Bench, players: &[PlayerId]) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == me()),
    );
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: Vec::new(),
                players: players.to_vec(),
            },
        )
        .expect("legal targets");
}

/// "Any number of target players each mill half their library, rounded down."
#[test]
fn each_target_player_mills_by_their_own_library() {
    static RUPTURE: &[AbilityDef] = &[spell!(
        &[Effect::Mill {
            amount: Amount::Half {
                base: &Amount::LibrarySize(PlayerRel::Recipient),
                round_up: false,
            },
            target: PlayerRel::Chosen,
        }],
        targets = Some(TargetReq::up_to(TargetSpec::AnyPlayer, u8::MAX))
    )];
    for (seed, chosen) in [(9994, vec![1, 2]), (9995, vec![2]), (9996, vec![])] {
        let mut cards = others();
        cards.push(sorcery(RUPTURE));
        let mut engine = bench_now(
            seed,
            cards,
            [
                Seat::default().holding(&[CARD]),
                Seat::default(),
                Seat::default(),
            ],
        );
        to_main(&mut engine, me());
        engine
            .dev_state_mut(me())
            .expect("dev commands")
            .mill_top(seat(1), 21);
        let before = [1, 2].map(|n| cards_in(&engine, ZoneLocation::Library(seat(n))));
        assert_ne!(before[0], before[1]);
        cast(&mut engine);
        let named: Vec<PlayerId> = chosen.iter().map(|&n| seat(n)).collect();
        name(&mut engine, &named);
        settle(&mut engine, me());
        for (n, before) in [1, 2].into_iter().zip(before) {
            let milled = if chosen.contains(&n) { before / 2 } else { 0 };
            assert_eq!(
                cards_in(&engine, ZoneLocation::Library(seat(n))),
                before - milled,
                "seat {n} of {chosen:?}"
            );
        }
    }
}

/// "Any number of target opponents each discard a card. For each of those
/// opponents who didn't discard a card with mana value 4 or greater, draw a
/// card": a small card, or none at all.
#[test]
fn whoever_did_not_discard_a_large_card_lets_me_draw() {
    static LARGE: Filter = Filter::CmcAtLeast(4);
    static MARAUDS: &[AbilityDef] = &[triggered!(
        Trigger::EntersBattlefield(&Filter::This),
        &[
            Effect::DiscardForPlayers {
                who: PlayerRel::Chosen,
                count: 1,
            },
            Effect::DrawCards {
                amount: Amount::Difference {
                    left: &Amount::Players(PlayerRel::Chosen),
                    right: &Amount::ThisWay(ThisWay::DiscardedMatching(&LARGE)),
                },
            },
        ],
        targets = Some(TargetReq::up_to(TargetSpec::AnyOpponent, u8::MAX))
    )];
    for (seed, chosen, drawn) in [
        (9997, vec![1, 2, 3], 2),
        (9998, vec![1], 0),
        (9999, vec![3], 1),
        (10000, vec![], 0),
    ] {
        let mut cards = others();
        cards.push(card(
            CARD,
            creature_face("Marauder", "{0}", 4, 2),
            KeywordSet::EMPTY,
            MARAUDS,
        ));
        let mut engine = bench_now(
            seed,
            cards,
            [
                Seat::default().holding(&[CARD]),
                Seat::default().holding(&[GIANT]),
                Seat::default().holding(&[BEAR]),
                Seat::default(),
            ],
        );
        cast(&mut engine);
        let named: Vec<PlayerId> = chosen.iter().map(|&n| seat(n)).collect();
        name(&mut engine, &named);
        // Whoever has one card has nothing to choose, asked or not.
        while !holds_priority_in(&engine, me(), crate::turn::Step::Main)
            || !engine.state().zones.stack_is_empty()
        {
            let pending = engine.pending().clone();
            if let Pending::ChooseCards {
                player, options, ..
            } = pending
            {
                engine
                    .apply(player, PlayerAction::ChooseObjects { objects: options })
                    .expect("the only card");
            } else {
                assert!(walk_past(&mut engine, &pending), "{pending:?}");
            }
        }
        for n in [1, 2] {
            let held = usize::from(!chosen.contains(&n));
            assert_eq!(cards_in(&engine, ZoneLocation::Hand(seat(n))), held);
        }
        assert_eq!(
            cards_in(&engine, ZoneLocation::Hand(me())),
            drawn,
            "{chosen:?}"
        );
    }
}
