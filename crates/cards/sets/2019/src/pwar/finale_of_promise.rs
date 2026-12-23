//! Finale of Promise — {X}{R}{R} — Sorcery
//! Oracle: You may cast up to one target instant card and/or up to one target sorcery card from your graveyard each with mana value X or less without paying their mana costs. If a spell cast this way would be put into your graveyard, exile it instead. If X is 10 or more, copy each of those spells twice. You may choose new targets for the copies.
//! Set: OTC #166 — Outlaws of Thunder Junction Commander | Scryfall ID: 0dbbb636-96c2-472c-a51d-d527e8e97798 | Oracle ID: d6fafb50-9531-4fbf-bb1e-ebb4dd39281c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static CHEAP_INSTANT: Filter = Filter::And(&[
    Filter::HasType(TypeSet::INSTANT),
    Filter::CmcAtMostAmount(&Amount::X),
]);
static CHEAP_SORCERY: Filter = Filter::And(&[
    Filter::HasType(TypeSet::SORCERY),
    Filter::CmcAtMostAmount(&Amount::X),
]);

card!(
    index = index::FINALE_OF_PROMISE,
    oracle_id = "d6fafb50-9531-4fbf-bb1e-ebb4dd39281c",
    scryfall_id = "0dbbb636-96c2-472c-a51d-d527e8e97798",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Finale of Promise",
        mana_cost = mana!("{X}{R}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::CaptureAffected {
            // Both are offered at once: you say which of them is cast first.
            first: &[Effect::Play {
                source: PlaySource::EveryTarget,
                filter: &Filter::CmcAtMostAmount(&Amount::X),
                controller: PlayerRel::You,
                count: PlayCount::All,
                cost: PlayCostMode::WithoutPayingManaCost,
                cast_only: true,
                copy: false,
                exile_instead_of_graveyard: true,
                optional: true
            }],
            then: &[Effect::IfCondition {
                condition: Condition::XAtLeast(10),
                then: &[Effect::ForEachRemembered {
                    filter: &Filter::Any,
                    effects: &[Effect::CopySpellOrAbility {
                        target: TargetSpec::EventObject,
                        controller: PlayerRel::You,
                        amount: Amount::Fixed(2),
                        mods: &[],
                        may_choose_new_targets: true
                    }]
                }],
                otherwise: &[]
            }]
        }],
        targets = Some(TargetReq::up_to_one(TargetSpec::CardInGraveyard(
            &CHEAP_INSTANT,
            PlayerRel::You
        ))),
        second_targets = Some(TargetReq::up_to_one(TargetSpec::CardInGraveyard(
            &CHEAP_SORCERY,
            PlayerRel::You
        )))
    ),],
);
