//! Ashiok's Erasure — {2}{U}{U} — Enchantment
//! Oracle: Flash
//! Oracle: When this enchantment enters, exile target spell.
//! Oracle: Your opponents can't cast spells with the same name as the exiled card.
//! Oracle: When this enchantment leaves the battlefield, return the exiled card to its owner's hand.
//! Set: THB #43 — Theros Beyond Death | Scryfall ID: d568c679-8421-4184-a73c-b18c4164fea5 | Oracle ID: 13cf3ef7-d88e-4cc7-a4d8-cedc671f356a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::ASHIOK_S_ERASURE,
    oracle_id = "13cf3ef7-d88e-4cc7-a4d8-cedc671f356a",
    scryfall_id = "d568c679-8421-4184-a73c-b18c4164fea5",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ashiok's Erasure",
        mana_cost = mana!("{2}{U}{U}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::exile_linked(TargetSpec::Spell(&Filter::Any))],
            targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any)))
        ),
        static_ability!(
            Filter::Any,
            Modifier::OpponentsCantCast(&Filter::SameNameAsLinkedExile)
        ),
        triggered!(
            Trigger::LeavesBattlefield(&Filter::This),
            &[Effect::ReturnLinkedExile { to: ZoneRef::Hand }]
        ),
    ],
);
