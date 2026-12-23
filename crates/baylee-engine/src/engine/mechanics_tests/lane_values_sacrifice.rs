//! "Sacrifice it at the beginning of the next end step", about a creature
//! that has changed its controller by then (CR 701.21a), beside "its
//! controller sacrifices it".

use super::*;
use baylee_cards_dsl::{Duration, Filter, PlayerRel, TargetSpec, activated};

const FORGE: u32 = 99_775;
const BEAR: u32 = 99_776;

const A_CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
const YOU_SACRIFICE: u32 = 0;
const CONTROLLER_SACRIFICES: u32 = 1;
const GIVE_AWAY: u32 = 2;

static FORGES: &[AbilityDef] = &[
    activated!(
        Cost::FREE,
        &[Effect::AtNextEndStep {
            effects: &[Effect::SacrificeObject {
                target: TargetSpec::EventObject,
            }],
        }],
        target = Some(A_CREATURE)
    ),
    activated!(
        Cost::FREE,
        &[Effect::AtNextEndStep {
            effects: &[Effect::SacrificeEvent],
        }],
        target = Some(A_CREATURE)
    ),
    activated!(
        Cost::FREE,
        &[Effect::GainControlEx {
            target: A_CREATURE,
            to: PlayerRel::EachOpponent,
            duration: Duration::Indefinitely,
            untap: false,
            haste_until_eot: false,
        }],
        target = Some(A_CREATURE)
    ),
];

/// Whether the creature is still on the battlefield in the next turn.
fn survives(doom: u32, given_away: bool) -> bool {
    let cards = vec![
        card(
            FORGE,
            face("Forge", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            FORGES,
        ),
        card(
            BEAR,
            creature_face("Bear", "{0}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let mut engine = bench_now(775, cards, [Seat::with(&[FORGE, BEAR]), Seat::default()]);
    to_main(&mut engine, me());
    let (forge, bear) = (
        the(&engine, ZoneLocation::Battlefield, FORGE),
        the(&engine, ZoneLocation::Battlefield, BEAR),
    );
    let abilities = [Some(doom), given_away.then_some(GIVE_AWAY)];
    for ability in abilities.into_iter().flatten() {
        activate(&mut engine, me(), forge, ability);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![bear],
                    players: vec![],
                },
            )
            .expect("a legal target");
        settle(&mut engine, me());
    }
    let holder = if given_away { them() } else { me() };
    assert_eq!(
        engine.state().object(bear).map(|o| o.controller),
        Some(holder)
    );
    to_main(&mut engine, them());
    !objects(&engine, ZoneLocation::Battlefield, BEAR).is_empty()
}

#[test]
fn you_cannot_sacrifice_what_another_player_controls() {
    assert!(!survives(YOU_SACRIFICE, false));
    assert!(survives(YOU_SACRIFICE, true), "it is not mine any more");
    assert!(!survives(CONTROLLER_SACRIFICES, false));
    assert!(!survives(CONTROLLER_SACRIFICES, true), "they sacrifice it");
}
