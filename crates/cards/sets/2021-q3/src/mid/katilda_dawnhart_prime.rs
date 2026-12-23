//! Katilda, Dawnhart Prime — {G}{W} — Legendary Creature — Human Warlock
//! Oracle: Protection from Werewolves
//! Oracle: Human creatures you control have "{T}: Add one mana of any of this creature's colors."
//! Oracle: {4}{G}{W}, {T}: Put a +1/+1 counter on each creature you control.
//! Set: MID #230 — Innistrad: Midnight Hunt | Scryfall ID: 673cd775-d417-4652-a91d-825ad5c89e8a | Oracle ID: 6c728edd-ab67-44ce-b19d-aa98dfce68bb
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_HUMAN: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::HUMAN),
    Filter::ControlledByYou,
]);

card!(
    index = index::KATILDA_DAWNHART_PRIME,
    oracle_id = "6c728edd-ab67-44ce-b19d-aa98dfce68bb",
    scryfall_id = "673cd775-d417-4652-a91d-825ad5c89e8a",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Katilda, Dawnhart Prime",
        mana_cost = mana!("{G}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARLOCK],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::ProtectionFrom(&Filter::HasSubtype(subtypes::creature::WEREWOLF))
        ),
        static_ability!(
            YOUR_HUMAN,
            Modifier::GrantActivated {
                cost: Cost::TAP,
                effects: &[Effect::AddMana {
                    source: ManaSource::ColorsAmong {
                        filter: &Filter::This,
                        zone: ZoneSel::Battlefield
                    },
                    amount: Amount::Fixed(1),
                    distribution: ManaDistribution::OneColor,
                    restriction: None
                }],
                mana_ability: true
            }
        ),
        activated!(
            cost!("{4}{G}{W}", TapSelf),
            &[Effect::AddCounterFilter {
                filter: &Filter::YOUR_CREATURE,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }]
        ),
    ],
);
