//! Ugin's Mastery — {4} — Enchantment
//! Oracle: Whenever you cast a colorless creature spell, manifest the top card of your library. (Put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
//! Oracle: Whenever you attack with creatures with total power 6 or greater, you may turn a face-down creature you control face up.
//! Set: MKC #53 — Murders at Karlov Manor Commander | Scryfall ID: 995b5a27-6a95-4208-9d6d-3a3801a6d0ae | Oracle ID: d6158860-ada8-4e39-8156-23dee2f68f79
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static COLORLESS_CREATURE_SPELL: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::IsColorless,
    Filter::ControlledByYou,
]);

static YOUR_ATTACKERS: Filter = Filter::And(&[Filter::ATTACKING_CREATURE, Filter::ControlledByYou]);

static YOUR_FACE_DOWN_CREATURE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::FaceDown, Filter::ControlledByYou]);

card!(
    index = index::UGIN_S_MASTERY,
    oracle_id = "d6158860-ada8-4e39-8156-23dee2f68f79",
    scryfall_id = "995b5a27-6a95-4208-9d6d-3a3801a6d0ae",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ugin's Mastery",
        mana_cost = mana!("{4}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::SpellCast(&COLORLESS_CREATURE_SPELL),
            &[Effect::ManifestTop {
                who: PlayerRel::You,
                count: Amount::Fixed(1)
            }]
        ),
        triggered!(
            Trigger::OneOrMoreAttack(&Filter::YOUR_CREATURE),
            &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Battlefield,
                filter: &YOUR_FACE_DOWN_CREATURE,
                min: 0,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[Effect::TurnFaceUp {
                    target: TargetSpec::EventObject
                }],
                for_unchosen: &[]
            }],
            // Part of the event, not an intervening "if": attackers that leave or
            // shrink afterwards do not undo it.
            condition = Some(Condition::TriggerOnly(&Condition::AmountAtLeast(
                Amount::TotalPowerAmong(&YOUR_ATTACKERS),
                6
            )))
        ),
    ],
);
