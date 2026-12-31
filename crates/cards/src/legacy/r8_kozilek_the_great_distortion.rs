//! Kozilek, the Great Distortion before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::KOZILEK_THE_GREAT_DISTORTION,
    oracle_id = "4c1c1537-e519-4e2f-9bc2-d34b289d4487",
    scryfall_id = "c41554e7-2a07-4cc7-b01b-44deed08e588",
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::MENACE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Kozilek, the Great Distortion",
        mana_cost = mana!("{8}{C}{C}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ELDRAZI],
        power = Some(12),
        toughness = Some(12),
    ),],
    abilities = &[
        triggered!(
            Trigger::SpellCast(&Filter::This),
            &[Effect::DrawCards {
                amount: Amount::ConstantMinus {
                    constant: 7,
                    subtract: &Amount::HandSize(PlayerRel::You)
                }
            }],
            condition = Some(Condition::HandSizeAtMost(6))
        ),
        activated!(
            cost!(Discard(&Filter::CmcExactlyX)),
            &[Effect::CounterTargetSpell],
            target = Some(TargetSpec::Spell(&Filter::Any))
        ),
    ],
);
