//! Justice — {2}{W}{W} — Enchantment
//! Oracle: At the beginning of your upkeep, sacrifice this enchantment unless you pay {W}{W}.
//! Oracle: Whenever a red creature or spell deals damage, this enchantment deals that much damage to that creature's or spell's controller.
//! Set: 5ED #41 — Fifth Edition | Scryfall ID: bb11e16f-edf5-4e0e-862b-b055fd800682 | Oracle ID: 0586fdc7-3025-4040-8eaf-f8a57a21aff0
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static RED_CREATURE_OR_SPELL: Filter = Filter::And(&[
    Filter::HasColor(ColorSet::from_slice(&[Color::Red])),
    Filter::Or(&[Filter::CREATURE, Filter::InZone(ZoneRef::Stack)]),
]);

card!(
    index = index::JUSTICE,
    oracle_id = "0586fdc7-3025-4040-8eaf-f8a57a21aff0",
    scryfall_id = "bb11e16f-edf5-4e0e-862b-b055fd800682",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Justice",
        mana_cost = mana!("{2}{W}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::PlayerMayPayManaOr {
                player: PlayerRel::You,
                cost: mana!("{W}{W}"),
                effect: &Effect::SacrificeSelf
            }]
        ),
        triggered!(
            Trigger::DamageAtOnce {
                source: &RED_CREATURE_OR_SPELL,
                to: DealtTo::Anything,
                combat: None,
                once: OncePer::Source
            },
            &[Effect::DealDamage {
                amount: Amount::EventAmount,
                target: TargetSpec::Player(PlayerRel::EventSourceController)
            }]
        ),
    ],
);
