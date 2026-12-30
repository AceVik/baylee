//! Kona, Rescue Beastie as rules revision 8 holds it: Survival required the
//! tapped creature to remain on the battlefield. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[Filter::InZone(ZoneRef::Battlefield), Filter::Tapped]);

static PUT_FROM_HAND2: Filter = Filter::HasType(
    TypeSet::ARTIFACT
        .union(TypeSet::BATTLE)
        .union(TypeSet::CREATURE)
        .union(TypeSet::ENCHANTMENT)
        .union(TypeSet::LAND)
        .union(TypeSet::PLANESWALKER),
);

card!(
    index = index::KONA_RESCUE_BEASTIE,
    oracle_id = "76372327-41ec-4516-abff-3b612e073629",
    scryfall_id = "6f035294-2787-4719-8520-227bf03e84e7",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Kona, Rescue Beastie",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::BEAST, subtypes::creature::SURVIVOR],
        power = Some(4),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::SecondMain,
            whose: PlayerRel::You
        },
        &[Effect::PutFromHandOntoBattlefield {
            tapped: false,
            filter: &PUT_FROM_HAND2,
            mana_value: None,
            optional: true
        }],
        condition = Some(Condition::SourceMatches(&CHECK1))
    ),],
);
