//! "Target creature and all other creatures with the same name as that
//! creature": the target and its namesakes, said of all of them at once
//! (`Effect::RememberTargetsThen` over `Filter::SharesNameWithRemembered`).

use super::*;
use crate::zone::ZoneLocation;
use baylee_cards_dsl::{Amount, Duration, Filter, TargetSpec};

const ECHO: u32 = 99_787;
const KIN: u32 = 99_788;
const STRANGER: u32 = 99_789;
const RELIC: u32 = 99_790;

static KINDRED: Filter = Filter::Or(&[
    Filter::IsRemembered,
    Filter::And(&[Filter::CREATURE, Filter::SharesNameWithRemembered]),
]);

fn board() -> Bench {
    static SAY: &[AbilityDef] = &[
        free(
            &[Effect::RememberTargetsThen {
                then: &[Effect::DealDamageEach {
                    amount: Amount::Fixed(1),
                    filter: &KINDRED,
                }],
            }],
            Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        ),
        free(
            &[Effect::RememberTargetsThen {
                then: &[Effect::PumpFilter {
                    filter: &KINDRED,
                    controlled_by: None,
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(2),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn,
                }],
            }],
            Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        ),
    ];
    let creature = |index, name, abilities| {
        card(
            index,
            creature_face(name, "{0}", 2, 2),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let cards = vec![
        creature(ECHO, "Namesakes Echo", SAY),
        creature(KIN, "Namesakes Kin", &[]),
        creature(STRANGER, "Namesakes Stranger", &[]),
        // Not a creature, though it is called the same.
        card(
            RELIC,
            face("Namesakes Kin", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let mut engine = bench(
        7805,
        cards,
        [
            Seat::with(&[ECHO, KIN, KIN, RELIC]).holding(&[KIN]),
            Seat::with(&[KIN, STRANGER]),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn say(engine: &mut Bench, index: u32, target: baylee_core::ids::ObjectId) {
    let source = the(engine, ZoneLocation::Battlefield, ECHO);
    activate(engine, me(), source, index);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .expect("a creature is a legal target");
    settle(engine, me());
}

#[test]
fn damage_reaches_the_target_and_its_namesakes_on_every_side() {
    let mut engine = board();
    let kin = objects(&engine, ZoneLocation::Battlefield, KIN);
    assert_eq!(kin.len(), 3);
    say(&mut engine, 0, kin[0]);
    let damage = |id| engine.state().object(id).unwrap().damage;
    assert!(kin.iter().all(|&id| damage(id) == 1));
    for other in [ECHO, STRANGER, RELIC] {
        let id = the(&engine, ZoneLocation::Battlefield, other);
        assert_eq!(damage(id), 0, "{other}");
    }
}

/// Which creatures grow is settled as the ability resolves (CR 611.2c): one
/// that comes later is not among them.
#[test]
fn a_namesake_that_comes_later_does_not_grow() {
    let mut engine = board();
    let kin = objects(&engine, ZoneLocation::Battlefield, KIN);
    say(&mut engine, 1, kin[2]);
    let held = the(&engine, ZoneLocation::Hand(me()), KIN);
    engine
        .apply(me(), PlayerAction::CastSpell { card: held })
        .expect("a free creature");
    settle(&mut engine, me());
    let power = |id| engine.state().object(id).unwrap().characteristics().power;
    assert!(kin.iter().all(|&id| power(id) == Some(4)));
    let late: Vec<_> = objects(&engine, ZoneLocation::Battlefield, KIN)
        .into_iter()
        .filter(|id| !kin.contains(id))
        .collect();
    assert_eq!(late.len(), 1);
    assert_eq!(power(late[0]), Some(2));
    let stranger = the(&engine, ZoneLocation::Battlefield, STRANGER);
    assert_eq!(power(stranger), Some(2));
}
