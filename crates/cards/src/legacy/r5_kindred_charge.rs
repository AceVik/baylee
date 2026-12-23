//! Kindred Charge as rules revision 5 holds it: a gain or a change without a
//! printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static COPY_EACH1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::MatchesChosenTypeOfSource,
    Filter::ControlledByYou,
]);

card!(
    index = index::KINDRED_CHARGE,
    oracle_id = "eb0b5b5f-54d3-49c6-9ad8-d44a5551acdb",
    scryfall_id = "3e7dc7f0-ba05-4a13-b8e0-7f536fbf0f34",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Kindred Charge",
        mana_cost = mana!("{4}{R}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::ChooseCreatureType { exclude: None },
        Effect::RepeatEachObject {
            zone: ZoneSel::Battlefield,
            filter: &COPY_EACH1,
            only_found: false,
            then: &[Effect::CreateTokenCopy {
                target: TargetSpec::EventObject,
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[],
                tapped: false,
                attacking: false,
                haste_until_eot: true,
                cleanup: CopyCleanup::ExileAtNextEndStep
            }]
        }
    ]),],
);
