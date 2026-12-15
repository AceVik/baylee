//! Armored Skyhunter — {3}{W} — Creature — Cat Knight
//! Oracle: Flying
//! Oracle: Whenever this creature attacks, look at the top six cards of your library. You may put an Aura or Equipment card from among them onto the battlefield. If an Equipment is put onto the battlefield this way, you may attach it to a creature you control. Put the rest of those cards on the bottom of your library in a random order.
//! Set: SOC #138 — Secrets of Strixhaven Commander | Scryfall ID: 707e9d2e-3934-4b90-878d-4699ac1cbe89 | Oracle ID: b4dbbf56-d7df-4183-bb48-cfc6b4d0468f
// IMPLEMENTED — the card is looked at, not revealed; an Aura put onto the
// battlefield this way is attached as it enters (CR 303.4f), an Equipment
// may then be attached (CR 701.3a).

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "An Aura or Equipment card".
static AURA_OR_EQUIPMENT: Filter = Filter::Or(&[
    Filter::HasSubtype(subtypes::enchantment::AURA),
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
]);

/// "If an Equipment is put onto the battlefield this way".
static EQUIPMENT: Filter = Filter::HasSubtype(subtypes::artifact::EQUIPMENT);

card!(
    index = index::ARMORED_SKYHUNTER,
    oracle_id = "b4dbbf56-d7df-4183-bb48-cfc6b4d0468f",
    scryfall_id = "707e9d2e-3934-4b90-878d-4699ac1cbe89",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Armored Skyhunter",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::CAT, subtypes::creature::KNIGHT],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::PeekAndReveal {
            library: PlayerRel::You,
            count: Amount::Fixed(6),
            reveal_all: false,
            reveal_chosen: false,
            filter: &AURA_OR_EQUIPMENT,
            min_pick: 0,
            max_pick: 1,
            picked: PeekPickDest::Battlefield { tapped: false },
            rest: PeekRestDest::BottomOfLibrary { random: true },
            if_picked: &[Effect::IfEventObjectMatches {
                filter: &EQUIPMENT,
                then: &[Effect::RelocateAttachment {
                    attachment: AttachmentSource::Spec(TargetSpec::EventObject),
                    chooser: PlayerRel::You,
                    recipient_filter: &Filter::YOUR_CREATURE,
                    must_change_recipient: false,
                    optional: true,
                    then_if_moved: &[]
                }]
            }]
        }]
    ),],
);
