//! Lightmine Field — {2}{W}{W} — Enchantment
//! Oracle: Whenever one or more creatures attack, this enchantment deals damage to each of those creatures equal to the number of attacking creatures.
//! Set: ROE #32 — Rise of the Eldrazi | Scryfall ID: 5602b52a-5904-4780-9192-72990d07c975 | Oracle ID: 20490b29-4f08-48a2-bf54-2ba118e746ac
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::LIGHTMINE_FIELD,
    oracle_id = "20490b29-4f08-48a2-bf54-2ba118e746ac",
    scryfall_id = "5602b52a-5904-4780-9192-72990d07c975",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Lightmine Field",
        mana_cost = mana!("{2}{W}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::AtOnce {
            what: AtOnce::Attack(AttackedTargetKind::Any),
            filter: &Filter::CREATURE
        },
        &[Effect::DealDamageEach {
            amount: Amount::CountOf {
                filter: &Filter::Attacking,
                zone: ZoneSel::Battlefield
            },
            filter: &Filter::IsRemembered
        }]
    )],
);
