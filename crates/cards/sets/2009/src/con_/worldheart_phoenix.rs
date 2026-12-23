//! Worldheart Phoenix — {3}{R} — Creature — Phoenix
//! Oracle: Flying
//! Oracle: You may cast this card from your graveyard by paying {W}{U}{B}{R}{G} rather than paying its mana cost. If you do, it enters with two +1/+1 counters on it.
//! Set: MM2 #135 — Modern Masters 2015 | Scryfall ID: 1927081a-4eea-48dd-a81a-2e751552751d | Oracle ID: 67c50af9-bb8e-40b6-8b25-c209784b6865
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::WORLDHEART_PHOENIX,
    oracle_id = "67c50af9-bb8e-40b6-8b25-c209784b6865",
    scryfall_id = "1927081a-4eea-48dd-a81a-2e751552751d",
    color_identity = ColorSet::from_slice(&[
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green
    ]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING,
    faces = &[face!(
        name = "Worldheart Phoenix",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::PHOENIX],
        power = Some(2),
        toughness = Some(2),
        enter_modifiers = &[EnterModifier::WithCountersIf {
            kind: CounterKind::P1P1,
            count: Amount::Fixed(2),
            condition: Condition::All(&[
                Condition::AltCostPaid,
                Condition::SourceCastFromZone(ZoneRef::Graveyard)
            ])
        }],
    ),],
    abilities = &[static_ability!(
        Filter::This,
        Modifier::MayCastWithAltCost {
            who: PlayerRel::You,
            zones: AltCastZones::Zones(&[ZoneRef::Graveyard]),
            grant_zone_permission: true,
            allow_lands: false,
            with_flash: false,
            max_mana_value: None,
            once_per_turn: false,
            price: AltCastPrice::Mana(mana!("{W}{U}{B}{R}{G}"))
        },
        zone = ZoneRef::Graveyard
    ),],
);
