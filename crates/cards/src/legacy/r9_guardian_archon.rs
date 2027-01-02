//! Guardian Archon as rules revision 9 holds it: "activate only once" is an
//! exhaust ability, which other cards listen for. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PROT1: Filter = Filter::ControlledBy(PlayerRel::ChosenBySource);

card!(
    index = index::GUARDIAN_ARCHON,
    oracle_id = "c7748659-0206-448f-8567-83565cb0b51a",
    scryfall_id = "6168ca14-b8d6-4149-bc61-dc1965d2f5b4",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Guardian Archon",
        mana_cost = mana!("{4}{W}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ARCHON],
        power = Some(5),
        toughness = Some(5),
        enter_modifiers = &[EnterModifier::SecretlyChooseOpponent],
    ),],
    abilities = &[activated!(
        cost!(RevealChosenPlayer),
        &[
            Effect::ModifyTargets {
                modifier: Modifier::ProtectionFrom(&PROT1),
                duration: Duration::UntilEndOfTurn
            },
            Effect::continuous(
                &Filter::Any,
                Modifier::PlayerProtectionFrom {
                    who: PlayerRel::You,
                    from: &PROT1
                },
                Duration::UntilEndOfTurn
            )
        ],
        target = Some(TargetSpec::Object(&Filter::ControlledByYou)),
        limit = ActivationLimit::Exhaust
    ),],
);
