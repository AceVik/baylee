//! Visions of Dominance — {2}{G} — Sorcery
//! Oracle: Put a +1/+1 counter on target creature, then double the number of +1/+1 counters on it.
//! Oracle: Flashback {8}{G}{G}. This spell costs {X} less to cast this way, where X is the greatest mana value of a commander you own on the battlefield or in the command zone. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
//! Set: MIC #37 — Midnight Hunt Commander | Scryfall ID: 15947810-9a38-417f-84dc-5a83446deb81 | Oracle ID: 14290772-ca17-4a55-86b2-7a638929b12d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static YOUR_COMMANDER_NEARBY: Filter = Filter::And(&[
    Filter::IsCommander,
    Filter::OwnedByYou,
    Filter::InZone(ZoneRef::BattlefieldOrCommand),
]);

card!(
    index = index::VISIONS_OF_DOMINANCE,
    oracle_id = "14290772-ca17-4a55-86b2-7a638929b12d",
    scryfall_id = "15947810-9a38-417f-84dc-5a83446deb81",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Visions of Dominance",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::SORCERY,
        flashback = Some(mana!("{8}{G}{G}")),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[Filter::This, Filter::CastForFlashback]),
            Modifier::SpellsCostLessByAmount(Amount::GreatestManaValueAmong(
                &YOUR_COMMANDER_NEARBY
            )),
            zone = ZoneRef::Stack
        ),
        spell!(
            &[
                Effect::AddCounter {
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1)
                },
                Effect::DoubleCountersFilter {
                    filter: &Filter::Reference,
                    kind: CounterKind::P1P1
                },
            ],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
    ],
);
