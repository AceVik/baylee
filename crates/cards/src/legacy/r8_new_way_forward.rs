//! New Way Forward before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

card!(
    index = index::NEW_WAY_FORWARD,
    oracle_id = "429368e6-3de1-4a44-a062-86cbbb73e243",
    scryfall_id = "d9d48f9e-79f0-478c-9db0-ff7ac4a8f401",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue, Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "New Way Forward",
        mana_cost = mana!("{2}{U}{R}{W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[Effect::PreventNextFromChosenSourceWithThen {
        target: TargetSpec::Player(PlayerRel::You),
        sources: &Filter::Any,
        combat_only: false,
        then: DamageRider::sequence(&[
            Effect::DealDamageToEventSourceOrController {
                amount: Amount::ThisWay(ThisWay::DamagePrevented),
                creature_source_takes_damage: false
            },
            Effect::DrawCardsFor {
                who: PlayerRel::You,
                amount: Amount::ThisWay(ThisWay::DamagePrevented)
            }
        ])
    }]),],
);
