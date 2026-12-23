//! What a capture remembers of an amass and of an attachment, tokens that
//! enter tapped under several players, and "can't attack you during their
//! next turn".

use super::*;
use crate::object::Status;
use baylee_cards_dsl::{ReflexiveWhen, TokenDef, TriggerRemember};
use baylee_core::generated::subtypes::{artifact, creature};
use baylee_core::ids::Defender;

const SOURCE: u32 = 99_760;
const ARMY: u32 = 99_761;
const HOST: u32 = 99_762;
const FOE: u32 = 99_763;
const GEAR: u32 = 99_765;

static ARMY_TOKEN: TokenDef = TokenDef {
    name: "Army",
    types: TypeSet::CREATURE,
    subtypes: &[creature::ARMY],
    power: Some(0),
    toughness: Some(0),
    ..TokenDef::DEFAULT
};
static PLOT: TokenDef = TokenDef {
    name: "Plot",
    types: TypeSet::LAND,
    ..TokenDef::DEFAULT
};

/// "Amass 2. When you do, this deals damage equal to the amassed Army's
/// power to target creature an opponent controls."
const AMASS_THEN: &[Effect] = &[Effect::CaptureAffected {
    first: &[Effect::Amass {
        token: &ARMY_TOKEN,
        subtype: creature::GOBLIN,
        amount: Amount::Fixed(2),
    }],
    then: &[
        Effect::GainLife {
            amount: Amount::RememberedPower,
        },
        Effect::ForEachRemembered {
            filter: &Filter::Any,
            effects: &[Effect::ReflexiveTrigger {
                when: ReflexiveWhen::Always,
                once: true,
                condition: None,
                targets: Some(TargetReq::one(TargetSpec::Object(&THEIRS))),
                remember: TriggerRemember::EventObject,
                effects: &[Effect::DealDamage {
                    amount: Amount::EventPower,
                    target: TargetSpec::Object(&THEIRS),
                }],
            }],
        },
    ],
}];
static THEIRS: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledBy(PlayerRel::EachOpponent),
]);
static MY_GEAR: Filter = Filter::And(&[
    Filter::HasSubtype(artifact::EQUIPMENT),
    Filter::ControlledBy(PlayerRel::You),
]);
static MY_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledBy(PlayerRel::You)]);

/// "Attach any number of target Equipment you control to target creature you
/// control. When one or more become attached to it this way, you gain life
/// equal to its power." Five life for each that did.
const ATTACH_THEN: &[Effect] = &[Effect::CaptureAffected {
    first: &[Effect::AttachSlot {
        object: baylee_cards_dsl::TargetSlot::First,
        to: baylee_cards_dsl::TargetSlot::Second,
        optional: false,
    }],
    then: &[Effect::GainLife {
        amount: Amount::Times {
            base: &Amount::RememberedCount,
            factor: 5,
        },
    }],
}];

fn driver(
    effects: &'static [Effect],
    first: Option<TargetReq>,
    second: Option<TargetReq>,
) -> &'static CardDef {
    let ability = AbilityDef::Activated {
        cost: Cost::FREE,
        effects,
        targets: first,
        second_targets: second,
        third_targets: None,
        timing: ActivationTiming::InstantSpeed,
        mana_ability: false,
        zone: baylee_cards_dsl::ActivationZone::Battlefield,
        limit: ActivationLimit::Unlimited,
        x_value: baylee_cards_dsl::ActivationX::Any,
        cost_reduction: None,
    };
    card(
        SOURCE,
        face("Driver", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        Vec::leak(vec![ability]),
    )
}

fn board(source: &'static CardDef, mine: &[u32], theirs: &[u32]) -> Bench {
    let army = {
        let mut face = creature_face("Old Army", "{1}", 3, 3);
        face.subtypes = &[creature::ARMY];
        card(ARMY, face, KeywordSet::EMPTY, &[])
    };
    let gear = {
        let mut face = face("Gear", "{1}", TypeSet::ARTIFACT);
        face.subtypes = &[artifact::EQUIPMENT];
        card(GEAR, face, KeywordSet::EMPTY, &[])
    };
    let cards = vec![
        source,
        army,
        gear,
        card(
            HOST,
            creature_face("Host", "{1}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            FOE,
            creature_face("Foe", "{1}", 1, 9),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let mut engine = bench(7300, cards, [Seat::with(mine), Seat::with(theirs)]);
    to_main(&mut engine, me());
    engine
}

fn run_driver(engine: &mut Bench) {
    let driver = the(engine, ZoneLocation::Battlefield, SOURCE);
    activate(engine, me(), driver, 0);
}

fn aim(engine: &mut Bench, objects: &[ObjectId]) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: objects.to_vec(),
                players: vec![],
            },
        )
        .expect("legal targets");
}

fn damage(engine: &Bench, id: ObjectId) -> u32 {
    engine.state().object(id).map_or(0, |o| u32::from(o.damage))
}

/// The Army that got the counters is the one remembered, with them on it,
/// whether it was there before or was made.
#[test]
fn the_amassed_army_is_remembered_with_its_counters() {
    for (mine, power) in [(&[SOURCE, ARMY][..], 5), (&[SOURCE][..], 2)] {
        let mut engine = board(driver(AMASS_THEN, None, None), mine, &[FOE]);
        let foe = the(&engine, ZoneLocation::Battlefield, FOE);
        run_driver(&mut engine);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        assert_eq!(life(&engine, me()), 20 + power, "with {mine:?}");
        aim(&mut engine, &[foe]);
        settle(&mut engine, me());
        assert_eq!(damage(&engine, foe), power as u32, "with {mine:?}");
    }
}

/// Of two Armies only the one chosen is the amassed Army (CR 701.47c), and
/// it gets one trigger, not one for each.
#[test]
fn of_two_armies_only_the_chosen_one_was_amassed() {
    let mut engine = board(
        driver(AMASS_THEN, None, None),
        &[SOURCE, ARMY, ARMY],
        &[FOE],
    );
    let armies = objects(&engine, ZoneLocation::Battlefield, ARMY);
    let foe = the(&engine, ZoneLocation::Battlefield, FOE);
    run_driver(&mut engine);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![armies[1]],
            },
        )
        .expect("one Army");
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    aim(&mut engine, &[foe]);
    settle(&mut engine, me());
    assert_eq!(damage(&engine, foe), 5);
    assert_eq!(life(&engine, me()), 25);
}

/// Only an Equipment that was not on that creature yet becomes attached to
/// it (CR 701.3b).
#[test]
fn only_what_was_not_attached_there_becomes_attached() {
    let source = driver(
        ATTACH_THEN,
        Some(TargetReq::up_to(TargetSpec::Object(&MY_GEAR), 3)),
        Some(TargetReq::one(TargetSpec::Object(&MY_CREATURE))),
    );
    let mut engine = board(source, &[SOURCE, GEAR, GEAR, GEAR, HOST], &[FOE]);
    let gear = objects(&engine, ZoneLocation::Battlefield, GEAR);
    let host = the(&engine, ZoneLocation::Battlefield, HOST);
    let mut expected = 20;
    // One, the other two, all again, none.
    for (count, became) in [(1, 1), (3, 2), (3, 0), (0, 0)] {
        let chosen = &gear[..count];
        run_driver(&mut engine);
        aim(&mut engine, chosen);
        aim(&mut engine, &[host]);
        settle(&mut engine, me());
        expected += 5 * became;
        assert_eq!(life(&engine, me()), expected, "{} chosen", chosen.len());
        for &id in chosen {
            let attached = engine.state().object(id).and_then(|o| o.attached_to);
            assert_eq!(attached, Some(host));
        }
    }
}

/// Every player named gets the tokens, and they are tapped; a land among
/// them stays without power and toughness (CR 208.1).
#[test]
fn tokens_for_several_players_enter_tapped() {
    static PLOTS: &[Effect] = &[Effect::CreateTokenSized {
        token: &PLOT,
        amount: Amount::Fixed(2),
        power: Amount::Fixed(0),
        toughness: Amount::Fixed(0),
        who: PlayerRel::EachPlayer,
        tapped: true,
        attacking: false,
        haste_until_eot: false,
        cleanup: baylee_cards_dsl::effect::CopyCleanup::None,
    }];
    let source = driver(PLOTS, None, None);
    let mut engine = board(source, &[SOURCE], &[FOE]);
    run_driver(&mut engine);
    settle(&mut engine, me());
    for seat in [me(), them()] {
        let made: Vec<_> = engine
            .state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .filter_map(|id| engine.state().object(*id))
            .filter(|o| o.controller == seat && o.card.is_none())
            .map(|o| {
                let seen = o.characteristics();
                (
                    o.status.contains(Status::TAPPED),
                    seen.power,
                    seen.toughness,
                )
            })
            .collect();
        assert_eq!(made, [(true, None, None); 2], "{seat:?}");
    }
}

/// Whom `seat`'s `creature` may attack in the attack it is asked about.
fn may_attack(engine: &mut Bench, seat: PlayerId, creature: ObjectId) -> Vec<PlayerId> {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == seat),
    );
    let Pending::ChooseAttackers {
        attackers,
        defenders,
        limits,
        ..
    } = engine.pending()
    else {
        unreachable!("walked there")
    };
    assert!(attackers.contains(&creature));
    limits
        .iter()
        .find(|limit| limit.creature == creature)
        .map_or(defenders, |limit| &limit.defenders)
        .iter()
        .filter_map(|defender| match defender {
            Defender::Player(player) => Some(*player),
            _ => None,
        })
        .collect()
}

/// The restriction waits for the next turn of the player it is about, keeps
/// only that player's creatures from attacking only me, and ends with it.
#[test]
fn a_player_cant_attack_me_during_their_next_turn_only() {
    let source = driver(
        &[Effect::CantAttackYouNextTurn {
            players: PlayerRel::EachOpponent,
        }],
        None,
        None,
    );
    let third = PlayerId::new(2);
    let cards = vec![
        source,
        card(
            FOE,
            creature_face("Foe", "{1}", 1, 9),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let seats = [
        Seat::with(&[SOURCE]),
        Seat::with(&[FOE]),
        Seat::with(&[FOE]),
    ];
    let mut engine = bench(7301, cards, seats);
    to_main(&mut engine, me());
    let foes = objects(&engine, ZoneLocation::Battlefield, FOE);
    let of = |engine: &Bench, seat: PlayerId| {
        *foes
            .iter()
            .find(|id| {
                engine
                    .state()
                    .object(**id)
                    .is_some_and(|o| o.controller == seat)
            })
            .expect("one Foe each")
    };
    let (second, last) = (of(&engine, them()), of(&engine, third));
    run_driver(&mut engine);
    settle(&mut engine, me());
    assert_eq!(may_attack(&mut engine, them(), second), [third]);
    skip_attack(&mut engine, them());
    assert_eq!(may_attack(&mut engine, third, last), [them()]);
    skip_attack(&mut engine, third);
    // One round later both may again.
    skip_attack(&mut engine, me());
    assert_eq!(may_attack(&mut engine, them(), second), [me(), third]);
    skip_attack(&mut engine, them());
    assert_eq!(may_attack(&mut engine, third, last), [me(), them()]);
}

/// "Their next turn" is not the turn it is already: made on that turn, the
/// restriction lets its attack go on and waits for the one after.
#[test]
fn the_turn_it_is_made_on_is_not_the_next_one() {
    let source = driver(
        &[Effect::CantAttackYouNextTurn {
            players: PlayerRel::EachOpponent,
        }],
        None,
        None,
    );
    let foe = card(
        FOE,
        creature_face("Foe", "{1}", 1, 9),
        KeywordSet::EMPTY,
        &[],
    );
    let seats = [
        Seat::with(&[SOURCE]),
        Seat::with(&[FOE]),
        Seat::with(&[FOE]),
    ];
    let mut engine = bench(7302, vec![source, foe], seats);
    let third = PlayerId::new(2);
    walk_until(&mut engine, |e| {
        e.state().turn.active == them()
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    let second = objects(&engine, ZoneLocation::Battlefield, FOE)
        .into_iter()
        .find(|id| {
            engine
                .state()
                .object(*id)
                .is_some_and(|o| o.controller == them())
        })
        .expect("their Foe");
    run_driver(&mut engine);
    assert_eq!(may_attack(&mut engine, them(), second), [me(), third]);
    skip_attack(&mut engine, them());
    let turn = engine.state().turn.number;
    walk_until(&mut engine, |e| {
        e.state().turn.number != turn && e.state().turn.active == them()
    });
    assert_eq!(may_attack(&mut engine, them(), second), [third]);
}

/// Ends the attack `seat` is asked about without one.
fn skip_attack(engine: &mut Bench, seat: PlayerId) {
    if matches!(engine.pending(), Pending::ChooseAttackers { player, .. } if *player == seat) {
        engine
            .apply(seat, PlayerAction::DeclareAttackers { attackers: vec![] })
            .expect("no attack");
    }
}

/// "Amass 2, then the Army you amassed deals damage equal to its power to
/// each non-Army creature": all at once, with the counters on it.
#[test]
fn the_amassed_army_deals_its_power_to_every_other_kind() {
    static NON_ARMY: Filter = Filter::And(&[
        Filter::CREATURE,
        Filter::Not(&Filter::HasSubtype(creature::ARMY)),
    ]);
    const AMASS_AND_HIT: &[Effect] = &[Effect::CaptureAffected {
        first: &[Effect::Amass {
            token: &ARMY_TOKEN,
            subtype: creature::GOBLIN,
            amount: Amount::Fixed(2),
        }],
        then: &[Effect::ForEachRemembered {
            filter: &Filter::Any,
            effects: &[Effect::EventObjectDealsDamageEach {
                amount: Amount::EventPower,
                filter: &NON_ARMY,
                players: None,
                exclude_event_object: false,
            }],
        }],
    }];
    let mut engine = board(
        driver(AMASS_AND_HIT, None, None),
        &[SOURCE, ARMY, HOST],
        &[FOE],
    );
    let army = the(&engine, ZoneLocation::Battlefield, ARMY);
    let host = the(&engine, ZoneLocation::Battlefield, HOST);
    let foe = the(&engine, ZoneLocation::Battlefield, FOE);
    run_driver(&mut engine);
    settle(&mut engine, me());
    assert_eq!(damage(&engine, foe), 5, "three and two counters");
    assert_eq!(damage(&engine, army), 0, "an Army is spared");
    assert_eq!(zone_of(&engine, host), Zone::Graveyard, "mine are not");
}
