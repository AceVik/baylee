//! Veteran Survivor as rules revision 8 holds it: Survival required the tapped
//! creature to remain on the battlefield. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[Filter::InZone(ZoneRef::Battlefield), Filter::Tapped]);

card!(
    index = index::VETERAN_SURVIVOR,
    oracle_id = "cc5b1276-d13e-4392-988d-1315bc90a9b1",
    scryfall_id = "39368ea2-f665-40b1-b042-c0182f7c6df0",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Veteran Survivor",
        mana_cost = mana!("{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SURVIVOR],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::SecondMain,
                whose: PlayerRel::You
            },
            &[Effect::exile_linked(TargetSpec::CardInGraveyard(
                &Filter::Any,
                PlayerRel::EachPlayer
            ))],
            targets = Some(TargetReq::up_to_one(TargetSpec::CardInGraveyard(
                &Filter::Any,
                PlayerRel::EachPlayer
            ))),
            condition = Some(Condition::SourceMatches(&CHECK1))
        ),
        static_ability!(
            Filter::This,
            Modifier::ModifyPT(3, 3),
            condition = Some(Condition::AmountCompare {
                left: &Amount::CountOf {
                    filter: &Filter::Any,
                    zone: ZoneSel::LinkedExile
                },
                op: AmountCmp::AtLeast,
                right: &Amount::Fixed(3)
            })
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::HEXPROOF),
            condition = Some(Condition::AmountCompare {
                left: &Amount::CountOf {
                    filter: &Filter::Any,
                    zone: ZoneSel::LinkedExile
                },
                op: AmountCmp::AtLeast,
                right: &Amount::Fixed(3)
            })
        ),
    ],
);
