//! Leyline of Combustion — {2}{R}{R} — Enchantment
//! Oracle: If this card is in your opening hand, you may begin the game with it on the battlefield.
//! Oracle: Whenever you and/or at least one permanent you control becomes the target of a spell or ability an opponent controls, this enchantment deals 2 damage to that player.
//! Set: M20 #148 — Core Set 2020 | Scryfall ID: 3a93c8e2-fb27-43af-83a7-2bd4d40e0eff | Oracle ID: 49a5c149-5067-4840-8385-c2989d7e5a34
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::LEYLINE_OF_COMBUSTION,
    oracle_id = "49a5c149-5067-4840-8385-c2989d7e5a34",
    scryfall_id = "3a93c8e2-fb27-43af-83a7-2bd4d40e0eff",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Leyline of Combustion",
        mana_cost = mana!("{2}{R}{R}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        AbilityDef::OPENING_HAND_ON_BATTLEFIELD,
        triggered!(
            Trigger::TargetedTogether(&Trigger::BecomesTargetEx {
                target: Some(&Filter::ControlledByYou),
                you: true,
                any_player: false,
                source: TargetSourceKind::SpellOrAbility,
                source_controller: Some(PlayerRel::Opponent),
                first_time_each_turn: false
            }),
            &[Effect::DealDamage {
                amount: Amount::Fixed(2),
                target: TargetSpec::Player(PlayerRel::EventPlayer)
            }]
        ),
    ],
);
