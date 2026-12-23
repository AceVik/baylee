//! Who names a target where it is not the controller (`TargetChooser`): the
//! player a trigger is about, an opponent, the defending player, the first
//! target's controller. What may be named is still the
//! controller's to target (CR 115.4, 702.11b).

use super::*;
use crate::zone::{Zone, ZoneLocation};
use baylee_cards_dsl::prelude::{activated, triggered};
use baylee_cards_dsl::{Amount, Cost, Filter, PlayerRel, Standing, StepKind, TargetSpec, Trigger};

const SOURCE: u32 = 99_720;
const RIG: u32 = 99_721;
const BEARS: u32 = 99_722;
const CUB: u32 = 99_723;
/// A creature its controller's opponents can't target.
const SLY: u32 = 99_724;

const CREATURES: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
const THEIRS: TargetSpec = TargetSpec::ObjectOfEventPlayer(&Filter::CREATURE);
static DESTROY: &[Effect] = &[Effect::destroy(CREATURES)];

fn third() -> PlayerId {
    PlayerId::new(2)
}

fn permanent(abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        SOURCE,
        creature_face("Chooser Source", "{0}", 3, 3),
        KeywordSet::HASTE,
        abilities,
    )
}

fn board<const N: usize>(seed: u64, source: &'static CardDef, seats: [Seat; N]) -> Bench {
    static TAKES: &[AbilityDef] = &[free(
        &[Effect::GainControlEx {
            target: CREATURES,
            to: PlayerRel::You,
            duration: baylee_cards_dsl::Duration::Permanent,
            untap: false,
            haste_until_eot: false,
        }],
        Some(TargetReq::one(CREATURES)),
    )];
    bench(
        seed,
        vec![
            source,
            card(
                BEARS,
                creature_face("Chooser Bears", "{1}", 2, 2),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                CUB,
                creature_face("Chooser Cub", "{1}", 1, 1),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                SLY,
                creature_face("Chooser Sly", "{1}", 1, 1),
                KeywordSet::HEXPROOF,
                &[],
            ),
            card(
                RIG,
                face("Chooser Rig", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                TAKES,
            ),
        ],
        seats,
    )
}

fn on_table(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

/// Who is asked for targets, and what they are offered.
#[track_caller]
fn asked(engine: &Bench) -> (PlayerId, Vec<ObjectId>, Vec<PlayerId>) {
    let Pending::ChooseTargets {
        player,
        options,
        player_options,
        ..
    } = engine.pending()
    else {
        panic!("expected a target question, got {:?}", engine.pending())
    };
    let mut options = options.clone();
    options.sort_unstable();
    (*player, options, player_options.clone())
}

fn name(engine: &mut Bench, objects: &[ObjectId], players: &[PlayerId]) -> Result<(), EngineError> {
    let player = engine.pending().asked().expect("somebody is asked");
    engine.apply(
        player,
        PlayerAction::ChooseTargets {
            objects: objects.to_vec(),
            players: players.to_vec(),
        },
    )
}

fn questions(engine: &Bench) -> bool {
    matches!(
        engine.pending(),
        Pending::ChooseTargets { .. } | Pending::ChoosePlayer { .. }
    )
}

fn cast(engine: &mut Bench) {
    let held = the(engine, ZoneLocation::Hand(me()), SOURCE);
    engine
        .apply(me(), PlayerAction::CastSpell { card: held })
        .expect("the source is castable");
    walk_until(engine, |e| {
        questions(e)
            || (e.state().zones.stack_is_empty()
                && !objects(e, ZoneLocation::Battlefield, SOURCE).is_empty())
    });
}

fn sorted<const N: usize>(mut ids: [ObjectId; N]) -> Vec<ObjectId> {
    ids.sort_unstable();
    ids.to_vec()
}

/// "Destroy target creature of an opponent's choice" as a creature enters:
/// with one opponent they are asked at once, with two the controller names
/// one of them first. The offer is the controller's (their own hexproof
/// creature is in it, an opponent's is not).
#[test]
fn an_opponent_names_the_target_of_a_trigger() {
    static ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        DESTROY,
        targets = Some(TargetReq::one(CREATURES).chosen_by_opponent())
    )];
    let source = permanent(ABILITIES);
    let mut engine = board(
        7301,
        source,
        [
            Seat::with(&[BEARS]).holding(&[SOURCE]),
            Seat::with(&[CUB, SLY]),
        ],
    );
    to_main(&mut engine, me());
    cast(&mut engine);
    let all = sorted([
        on_table(&engine, BEARS),
        on_table(&engine, CUB),
        on_table(&engine, SOURCE),
    ]);
    assert_eq!(asked(&engine), (them(), all, vec![]));
    let bears = on_table(&engine, BEARS);
    assert!(
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![bears],
                    players: vec![]
                }
            )
            .is_err(),
        "the controller does not choose"
    );
    name(&mut engine, &[bears], &[]).expect("their choice");
    settle(&mut engine, me());
    assert!(objects(&engine, ZoneLocation::Battlefield, BEARS).is_empty());

    let mut engine = board(
        7302,
        source,
        [
            Seat::with(&[BEARS]).holding(&[SOURCE]),
            Seat::with(&[CUB]),
            Seat::with(&[]),
        ],
    );
    to_main(&mut engine, me());
    cast(&mut engine);
    let Pending::ChoosePlayer { player, options } = engine.pending().clone() else {
        panic!("who chooses is asked first: {:?}", engine.pending())
    };
    assert_eq!((player, options), (me(), vec![them(), third()]));
    engine
        .apply(me(), PlayerAction::ChoosePlayer(third()))
        .expect("an opponent");
    assert_eq!(asked(&engine).0, third());
    let cub = on_table(&engine, CUB);
    name(&mut engine, &[cub], &[]).expect("their choice");
    settle(&mut engine, me());
    assert!(objects(&engine, ZoneLocation::Battlefield, CUB).is_empty());
}

/// "Target creature of an opponent's choice they control" on an activated
/// ability: an opponent without such a creature is not named, one who has
/// none the controller may target neither; the chosen opponent picks among
/// their own; and the target must still be theirs as the ability resolves
/// (CR 608.2b).
#[test]
fn an_opponent_names_a_target_among_their_own() {
    static ABILITIES: &[AbilityDef] = &[activated!(
        Cost::TAP,
        DESTROY,
        targets = Some(TargetReq::one(THEIRS).chosen_by_opponent())
    )];
    let source = permanent(ABILITIES);
    let mut engine = board(
        7303,
        source,
        [Seat::with(&[SOURCE, BEARS]), Seat::with(&[SLY])],
    );
    to_main(&mut engine, me());
    let from = on_table(&engine, SOURCE);
    assert!(
        !offer(&engine).1.abilities.contains(&(from, 0)),
        "nothing of theirs can be targeted"
    );

    // Of two opponents one has a creature: nobody is asked who chooses.
    let mut engine = board(
        7304,
        source,
        [
            Seat::with(&[SOURCE, BEARS]),
            Seat::with(&[SLY]),
            Seat::with(&[CUB, BEARS]),
        ],
    );
    to_main(&mut engine, me());
    let from = on_table(&engine, SOURCE);
    activate(&mut engine, me(), from, 0);
    let theirs = |engine: &Bench, seat: PlayerId| {
        let mut ids: Vec<_> = [BEARS, CUB]
            .iter()
            .flat_map(|index| objects(engine, ZoneLocation::Battlefield, *index))
            .filter(|id| engine.state().object(*id).expect("listed").controller == seat)
            .collect();
        ids.sort_unstable();
        ids
    };
    assert_eq!(
        asked(&engine),
        (third(), theirs(&engine, third()), vec![]),
        "only what they control"
    );

    // Both have one: the activator says who chooses, and what is taken from
    // them in response is no legal target any more.
    for taken in [false, true] {
        let mut engine = board(
            7305,
            source,
            [
                Seat::with(&[SOURCE, RIG]),
                Seat::with(&[BEARS]),
                Seat::with(&[CUB]),
            ],
        );
        to_main(&mut engine, me());
        let from = on_table(&engine, SOURCE);
        activate(&mut engine, me(), from, 0);
        let Pending::ChoosePlayer { player, options } = engine.pending().clone() else {
            panic!("who chooses is asked first: {:?}", engine.pending())
        };
        assert_eq!((player, options), (me(), vec![them(), third()]));
        engine
            .apply(me(), PlayerAction::ChoosePlayer(them()))
            .expect("an opponent");
        let bears = on_table(&engine, BEARS);
        assert_eq!(asked(&engine), (them(), vec![bears], vec![]));
        name(&mut engine, &[bears], &[]).expect("their creature");
        if taken {
            let rig = on_table(&engine, RIG);
            activate(&mut engine, me(), rig, 0);
            name(&mut engine, &[bears], &[]).expect("a creature");
        }
        settle(&mut engine, me());
        assert_eq!(
            objects(&engine, ZoneLocation::Battlefield, BEARS).len(),
            usize::from(taken),
            "taken from them first: {taken}"
        );
    }
}

/// "Put … on target creature of defending player's choice": the player this
/// creature attacks is asked, not another opponent.
#[test]
fn the_defending_player_names_the_target() {
    static ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::Attacks(&Filter::This),
        DESTROY,
        targets = Some(TargetReq::one(CREATURES).chosen_by_defending_player())
    )];
    let mut engine = board(
        7306,
        permanent(ABILITIES),
        [
            Seat::with(&[SOURCE]),
            Seat::with(&[BEARS]),
            Seat::with(&[CUB]),
        ],
    );
    to_main(&mut engine, me());
    let source = on_table(&engine, SOURCE);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(source, baylee_core::ids::Defender::Player(third()))],
            },
        )
        .expect("an attack");
    walk_until(&mut engine, questions);
    let all = sorted([source, on_table(&engine, BEARS), on_table(&engine, CUB)]);
    assert_eq!(asked(&engine), (third(), all, vec![]));
}

/// "You choose target creature an opponent controls, and that opponent
/// chooses target creature."
#[test]
fn the_first_targets_controller_names_the_second() {
    static ABILITIES: &[AbilityDef] = &[AbilityDef::Activated {
        cost: Cost::TAP,
        effects: &[Effect::WithSecondTarget(DESTROY)],
        targets: Some(TargetReq::one(TargetSpec::Object(
            &Filter::OPPONENT_CREATURE,
        ))),
        second_targets: Some(TargetReq::one(CREATURES).chosen_by_first_targets_controller()),
        third_targets: None,
        timing: ActivationTiming::InstantSpeed,
        mana_ability: false,
        zone: ActivationZone::Battlefield,
        limit: ActivationLimit::Unlimited,
        x_value: baylee_cards_dsl::ActivationX::Any,
        cost_reduction: None,
    }];
    let mut engine = board(
        7307,
        permanent(ABILITIES),
        [
            Seat::with(&[SOURCE]),
            Seat::with(&[BEARS]),
            Seat::with(&[CUB]),
        ],
    );
    to_main(&mut engine, me());
    let source = on_table(&engine, SOURCE);
    activate(&mut engine, me(), source, 0);
    let (bears, cub) = (on_table(&engine, BEARS), on_table(&engine, CUB));
    assert_eq!(asked(&engine), (me(), sorted([bears, cub]), vec![]));
    name(&mut engine, &[cub], &[]).expect("a creature of the third seat");
    let (player, options, _) = asked(&engine);
    assert_eq!(player, third(), "the creature's controller goes on");
    assert!(options.contains(&source), "any creature: {options:?}");
    name(&mut engine, &[source], &[]).expect("their choice");
    settle(&mut engine, me());
    assert_eq!(
        engine.state().object(source).map(|o| o.zone),
        Some(Zone::Graveyard)
    );
    assert_eq!(on_table(&engine, CUB), cub);
}

/// "At the beginning of each player's upkeep, that player chooses target
/// player who … and is their opponent": measured against the player whose
/// upkeep it is, and removed from the stack where nobody is.
#[test]
fn a_player_is_measured_by_the_one_whose_step_it_is() {
    const fn upkeep(standing: Standing) -> AbilityDef {
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::EachPlayer,
            },
            &[Effect::DealDamage {
                amount: Amount::Fixed(1),
                target: TargetSpec::AnyPlayer,
            }],
            targets = Some(
                TargetReq::one(TargetSpec::OpponentAgainst(standing, None))
                    .chosen_by_event_player()
            )
        )
    }
    static LIFE: &[AbilityDef] = &[upkeep(Standing::MoreLife)];
    static HAND: &[AbilityDef] = &[upkeep(Standing::MoreCardsInHand)];
    static YARD: &[AbilityDef] = &[upkeep(Standing::FewerInGraveyard(&Filter::CREATURE))];
    for (abilities, who) in [(LIFE, "life"), (HAND, "hand"), (YARD, "graveyard")] {
        // The second seat has less life than the others and fewer cards in
        // hand; no graveyard has a creature card.
        let mut engine = board(
            7308,
            permanent(abilities),
            [
                Seat::with(&[SOURCE]).at(20).holding(&[BEARS, CUB, SLY]),
                Seat::with(&[]).at(10),
                Seat::with(&[]).at(15).holding(&[BEARS, CUB, SLY]),
            ],
        );
        to_main(&mut engine, me());
        // Its first own upkeep passed without a trigger: nobody stood so.
        walk_until(&mut engine, |e| {
            questions(e) || holds_priority_in(e, them(), crate::turn::Step::Main)
        });
        if who == "graveyard" {
            assert!(!questions(&engine), "every graveyard is empty");
            continue;
        }
        assert_eq!(
            asked(&engine),
            (them(), vec![], vec![me(), third()]),
            "by {who}"
        );
        assert_eq!(engine.state().turn.active, them(), "by {who}");
        name(&mut engine, &[], &[third()]).expect("one of them");
        settle(&mut engine, them());
        assert_eq!(life(&engine, third()), 14, "by {who}");
    }
}
