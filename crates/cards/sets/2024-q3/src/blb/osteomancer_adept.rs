//! Osteomancer Adept — {1}{B} — Creature — Squirrel Warlock
//! Oracle: Deathtouch
//! Oracle: {T}: Until end of turn, you may cast creature spells from your graveyard by foraging in addition to paying their other costs. If you cast a spell this way, that creature enters with a finality counter on it. (To forage, exile three cards from your graveyard or sacrifice a Food. If a creature with a finality counter on it would die, exile it instead.)
//! Set: BLB #103 — Bloomburrow | Scryfall ID: 7d8238dd-858f-466c-96de-986bd66861d7 | Oracle ID: 791cbb7c-7935-4902-b050-9ea9d030e9fa
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_CREATURE_CARD: Filter = Filter::And(&[Filter::CREATURE, Filter::OwnedByYou]);

card!(
    index = index::OSTEOMANCER_ADEPT,
    oracle_id = "791cbb7c-7935-4902-b050-9ea9d030e9fa",
    scryfall_id = "7d8238dd-858f-466c-96de-986bd66861d7",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::DEATHTOUCH,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Osteomancer Adept",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SQUIRREL, subtypes::creature::WARLOCK],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[activated!(
        Cost::TAP,
        &[Effect::continuous(
            &YOUR_CREATURE_CARD,
            Modifier::ZonePlayGrant(ZonePlayGrant {
                who: PlayerRel::You,
                zones: AltCastZones::Zones(&[ZoneRef::Graveyard]),
                grant_zone_permission: true,
                allow_lands: false,
                with_flash: false,
                max_mana_value: None,
                once_per_turn: false,
                price: AltCastPrice::NormalPlus(cost!(Forage)),
                mana_spending: ZonePlayManaSpending::Exact,
                rider: ZonePlayCastRider::EntryFinality,
                your_turn_only: false,
                as_sorcery_only: false,
                mana_cost_must_contain: None
            }),
            Duration::UntilEndOfTurn
        )]
    ),],
);
