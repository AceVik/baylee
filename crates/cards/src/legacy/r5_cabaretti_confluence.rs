//! Cabaretti Confluence as rules revision 5 holds it: a gain or a change
//! without a printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::CABARETTI_CONFLUENCE,
    oracle_id = "99c32f20-da98-477d-9eb2-9c0b189d8d88",
    scryfall_id = "374198ef-91b6-45ad-acc9-adf659b5763b",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red, Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Cabaretti Confluence",
        mana_cost = mana!("{3}{R}{G}{W}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[AbilityDef::Modal {
        modes: &[
            mode!(
                &[Effect::CreateTokenCopy {
                    target: TargetSpec::Object(&Filter::YOUR_CREATURE),
                    controller: PlayerRel::You,
                    amount: Amount::Fixed(1),
                    mods: &[],
                    tapped: false,
                    attacking: false,
                    haste_until_eot: true,
                    cleanup: CopyCleanup::SacrificeAtNextEndStep
                }],
                targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
            ),
            mode!(
                &[Effect::exile(TargetSpec::Object(
                    &Filter::ARTIFACT_OR_ENCHANTMENT
                ))],
                targets = Some(TargetReq::one(TargetSpec::Object(
                    &Filter::ARTIFACT_OR_ENCHANTMENT
                )))
            ),
            mode!(
                &[Effect::PumpFilter {
                    filter: &Filter::CREATURE,
                    controlled_by: Some(PlayerRel::Chosen),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                    keywords: KeywordSet::FIRST_STRIKE,
                    duration: Duration::UntilEndOfTurn
                }],
                targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
            )
        ],
        choose: ModeCount::THREE,
        can_repeat_modes: true
    },],
);
