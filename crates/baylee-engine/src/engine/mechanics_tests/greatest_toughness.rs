use super::*;
use baylee_cards_dsl::{
    Amount, Condition, Filter, TargetReq, TargetSpec, Trigger, spell, triggered,
};

#[test]
fn greatest_toughness_of_other_creatures_uses_the_triggers_source_incarnation() {
    const SOURCE: u32 = 9660;
    const ALLY: u32 = 9661;
    const OPPONENT: u32 = 9662;
    const BLINK: u32 = 9663;
    static MAXIMUM: Amount = Amount::GreatestToughnessAmong(&Filter::ANOTHER_CREATURE_YOU_CONTROL);
    static SOURCE_ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        &[Effect::GainLife {
            amount: Amount::IfCondition {
                condition: &Condition::AmountAtLeast(MAXIMUM, 3),
                then: &MAXIMUM,
                otherwise: &Amount::Fixed(1),
            },
        }]
    )];
    static BLINK_ABILITIES: &[AbilityDef] = &[spell!(
        &[Effect::blink_to_owner(TargetSpec::Object(
            &Filter::CREATURE
        ))],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    )];
    let source = card(
        SOURCE,
        creature_face("Vitality Caller", "{0}", 1, 5),
        KeywordSet::EMPTY,
        SOURCE_ABILITIES,
    );
    let ally = card(
        ALLY,
        creature_face("Heavy Puncher", "{0}", 7, 2),
        KeywordSet::EMPTY,
        &[],
    );
    let opponent = card(
        OPPONENT,
        creature_face("Tall Rival", "{0}", 0, 9),
        KeywordSet::EMPTY,
        &[],
    );
    let blink = card(
        BLINK,
        face("Brief Absence", "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        BLINK_ABILITIES,
    );

    for (blink_source, expected_life) in [(false, 21), (true, 26)] {
        let mut engine = bench(
            3462,
            vec![source, ally, opponent, blink],
            [
                Seat::with(&[ALLY]).holding(&[SOURCE, BLINK]),
                Seat::with(&[OPPONENT]),
            ],
        );
        to_main(&mut engine, me());
        let source = the(&engine, ZoneLocation::Hand(me()), SOURCE);
        engine
            .apply(me(), PlayerAction::CastSpell { card: source })
            .unwrap();
        if blink_source {
            walk_until(&mut engine, |e| {
                e.state().object(source).unwrap().zone == Zone::Battlefield
                    && !e.state().zones.stack_is_empty()
                    && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
            });
            let version = engine.state().object(source).unwrap().version;
            let blink = the(&engine, ZoneLocation::Hand(me()), BLINK);
            engine
                .apply(me(), PlayerAction::CastSpell { card: blink })
                .unwrap();
            engine
                .apply(
                    me(),
                    PlayerAction::ChooseTargets {
                        objects: vec![source],
                        players: vec![],
                    },
                )
                .unwrap();
            settle(&mut engine, me());
            assert_ne!(engine.state().object(source).unwrap().version, version);
        } else {
            settle(&mut engine, me());
        }
        assert_eq!(life(&engine, me()), expected_life);
    }
}
