//! Memory Worm as rules revision 2 holds it: its +1/+1 counter line followed
//! the ability's target instead of going on the card itself. The reader has
//! written the source since Nurturing Pixie's rule (06.12.2026); this file was
//! not regenerated until the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter =
    Filter::And(&[Filter::Not(&Filter::CastFromHand), Filter::ControlledByYou]);

card!(
    index = index::MEMORY_WORM,
    oracle_id = "8fb39f48-10a1-4d9c-870a-eeda070bf12b",
    scryfall_id = "63837f16-8157-43c7-8da0-88441ac62f04",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Memory Worm",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ALIEN, subtypes::creature::WORM],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&TRIGGER1),
        &[
            Effect::DealDamage {
                amount: Amount::Fixed(2),
                target: TargetSpec::Player(PlayerRel::Chosen)
            },
            Effect::DiscardForPlayers {
                who: PlayerRel::Chosen,
                count: 1
            },
            Effect::DrawCardsFor {
                amount: Amount::Fixed(1),
                who: PlayerRel::Chosen
            },
            Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    ),],
);
