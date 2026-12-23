//! Dawn-Blessed Pennant — {1} — Artifact
//! Oracle: As this artifact enters, choose Elemental, Elf, Faerie, Giant, Goblin, Kithkin, Merfolk, or Treefolk.
//! Oracle: Whenever a permanent you control of the chosen type enters, you gain 1 life.
//! Oracle: {2}, {T}, Sacrifice this artifact: Return target card of the chosen type from your graveyard to your hand.
//! Set: ECL #254 — Lorwyn Eclipsed | Scryfall ID: 294266b6-0343-4fa5-90b8-0adf7df490e4 | Oracle ID: 311eef28-21e9-44fa-96df-d281f0a9ba34
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

use baylee_core::generated::subtypes::creature;

card!(
    index = index::DAWN_BLESSED_PENNANT,
    oracle_id = "311eef28-21e9-44fa-96df-d281f0a9ba34",
    scryfall_id = "294266b6-0343-4fa5-90b8-0adf7df490e4",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dawn-Blessed Pennant",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT,
        enter_modifiers = &[EnterModifier::ChooseSubtypeFrom(&[
            creature::ELEMENTAL,
            creature::ELF,
            creature::FAERIE,
            creature::GIANT,
            creature::GOBLIN,
            creature::KITHKIN,
            creature::MERFOLK,
            creature::TREEFOLK
        ])]
    )],
    abilities = &[
        triggered!(
            Trigger::EntersBattlefield(&Filter::And(&[
                Filter::ControlledByYou,
                Filter::MatchesChosenTypeOfSource
            ])),
            &[Effect::gain_life(1)]
        ),
        activated!(
            cost!("{2}", TapSelf, SacrificeSelf),
            &[Effect::GraveyardToHand {
                target: TargetSpec::CardInGraveyard(
                    &Filter::MatchesChosenTypeOfSource,
                    PlayerRel::You
                )
            }],
            target = Some(TargetSpec::CardInGraveyard(
                &Filter::MatchesChosenTypeOfSource,
                PlayerRel::You
            ))
        )
    ],
);
