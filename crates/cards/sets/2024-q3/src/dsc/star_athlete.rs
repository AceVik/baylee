//! Star Athlete — {1}{R}{R} — Creature — Human Warrior
//! Oracle: Menace
//! Oracle: Whenever this creature attacks, choose up to one target nonland permanent. Its controller may sacrifice it. If they don't, this creature deals 5 damage to that player.
//! Oracle: Blitz {3}{R} (If you cast this spell for its blitz cost, it gains haste and "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
//! Set: DSC #29 — Duskmourn: House of Horror Commander | Scryfall ID: 5c7c23a6-53ff-4588-838c-7936cb9eb86b | Oracle ID: fb03befb-b4e4-4ae9-908d-a16d5b03b054
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::STAR_ATHLETE,
    oracle_id = "fb03befb-b4e4-4ae9-908d-a16d5b03b054",
    scryfall_id = "5c7c23a6-53ff-4588-838c-7936cb9eb86b",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::MENACE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Star Athlete",
        mana_cost = mana!("{1}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARRIOR],
        power = Some(3),
        toughness = Some(2),
        blitz = Some(cost!("{3}{R}")),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::PlayerMaySacrificeNOr {
            player: PlayerRel::ControllerOfTarget,
            filter: &Filter::Reference,
            count: 1,
            effect: &Effect::DealDamage {
                amount: Amount::Fixed(5),
                target: TargetSpec::Player(PlayerRel::ControllerOfTarget)
            }
        }],
        targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::NONLAND)))
    ),],
);
