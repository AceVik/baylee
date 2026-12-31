//! From the Rubble before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FROM_THE_RUBBLE,
    oracle_id = "76d07c99-8c6b-4c2c-a0f6-47541999015b",
    scryfall_id = "9f7f7c5c-592b-4d22-968b-e5162b024b6e",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "From the Rubble",
        mana_cost = mana!("{4}{W}{W}"),
        types = TypeSet::ENCHANTMENT,
        enter_modifiers = &[EnterModifier::ChooseSubtype],
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::End,
            whose: PlayerRel::You
        },
        &[Effect::GraveyardToBattlefield {
            target: TargetSpec::CardInGraveyard(&Filter::MatchesChosenTypeOfSource, PlayerRel::You),
            owner_control: false,
            counters: Some((CounterKind::Finality, 1))
        }],
        targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
            &Filter::MatchesChosenTypeOfSource,
            PlayerRel::You
        )))
    ),],
);
