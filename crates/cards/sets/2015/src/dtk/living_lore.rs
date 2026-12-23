//! Living Lore — {3}{U} — Creature — Avatar
//! Oracle: As this creature enters, exile an instant or sorcery card from your graveyard.
//! Oracle: Living Lore's power and toughness are each equal to the exiled card's mana value.
//! Oracle: Whenever this creature deals combat damage, you may sacrifice it. If you do, you may cast the exiled card without paying its mana cost.
//! Set: C21 #121 — Commander 2021 | Scryfall ID: 15b137fb-3f90-4a44-a225-cff5ca153190 | Oracle ID: 7c48c341-1d56-4210-9d86-181ebb206098
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ONE_SPELL_EXILED: EntryCards = EntryCards {
    from: EntryFrom::Graveyard,
    filter: &Filter::INSTANT_OR_SORCERY,
    count: EntryCount::Exactly(1),
    deed: EntryDeed::Exile,
    reward: EntryReward::Nothing,
};
static ITS_MANA_VALUE: Amount = Amount::TotalManaValueInZone {
    zone: ZoneSel::LinkedExile,
    filter: &Filter::Any,
};

card!(
    index = index::LIVING_LORE,
    oracle_id = "7c48c341-1d56-4210-9d86-181ebb206098",
    scryfall_id = "15b137fb-3f90-4a44-a225-cff5ca153190",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Living Lore",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::AVATAR],
        power = Some(0),
        toughness = Some(0),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::CharacteristicPT {
                count: PtCount::Of(&ITS_MANA_VALUE),
                toughness_plus: 0,
            }
        ),
        triggered!(
            Trigger::DealsCombatDamage(&Filter::This),
            &[Effect::MayDo {
                effects: &[Effect::SacrificeSelfThen {
                    then: &[Effect::Play {
                        source: PlaySource::LinkedExile,
                        filter: &Filter::Any,
                        controller: PlayerRel::You,
                        count: PlayCount::One,
                        cost: PlayCostMode::WithoutPayingManaCost,
                        cast_only: true,
                        copy: false,
                        exile_instead_of_graveyard: false,
                        optional: true
                    }]
                }]
            }]
        ),
    ],
);
