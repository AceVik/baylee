//! Chandra, Flameshaper as rules revision 5 holds it: the token had no ability
//! of its own to sacrifice it; whoever made it did that, if they still
//! controlled it. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A verbatim
//! copy of the definition from before the fix, so a record from before it
//! replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::CHANDRA_FLAMESHAPER,
    oracle_id = "818f908c-9af6-4edc-bb0e-193bc830e2e4",
    scryfall_id = "a22d21ec-0fb3-4574-a803-6442ec13167e",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Chandra, Flameshaper",
        mana_cost = mana!("{5}{R}{R}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::CHANDRA],
        loyalty = Some(6),
    ),],
    abilities = &[
        loyalty!(
            2,
            &[
                Effect::mana(ManaColor::Red, 3),
                Effect::RevealUntilThen {
                    library: PlayerRel::You,
                    filter: &Filter::Any,
                    count: Amount::Fixed(3),
                    max_revealed: Some(Amount::Fixed(3)),
                    exile_while_revealing: true,
                    found: RevealUntilFound::Exile,
                    rest: RevealUntilRest::Exile,
                    then: &[Effect::ChooseCardEx {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Found,
                        filter: &Filter::Any,
                        min: 1,
                        max: Amount::Fixed(1),
                        reveal_chosen: false,
                        movement: ChooseMove::None,
                        not_chosen_movement: ChooseMove::None,
                        then: &[Effect::ExileWithPermission {
                            target: TargetSpec::EventObject,
                            until: None,
                            permission: ExilePermission::play(PlayWindow::ThisTurn)
                        }],
                        for_unchosen: &[]
                    }]
                }
            ]
        ),
        loyalty!(
            1,
            &[Effect::CreateTokenCopy {
                target: TargetSpec::Object(&Filter::YOUR_CREATURE),
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[CopyMod::AddKeyword(KeywordSet::HASTE)],
                tapped: false,
                attacking: false,
                haste_until_eot: false,
                cleanup: CopyCleanup::SacrificeAtNextEndStep
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
        ),
        loyalty!(
            -4,
            &[Effect::DealDamageDivided {
                amount: DivisionAmount::Fixed(8)
            }],
            targets = Some(TargetReq::up_to(
                TargetSpec::Object(&Filter::CREATURE_OR_PLANESWALKER),
                8
            ))
        ),
    ],
);
