//! Visions of Ruin — {3}{R} — Sorcery
//! Oracle: Each opponent sacrifices an artifact. For each artifact sacrificed this way, you create a Treasure token.
//! Oracle: Flashback {8}{R}{R}. This spell costs {X} less to cast this way, where X is the greatest mana value of a commander you own on the battlefield or in the command zone. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
//! Set: MIC #36 — Midnight Hunt Commander | Scryfall ID: 803a93c7-d8e4-4cda-8fa0-d9cd50b7d977 | Oracle ID: 3570001c-844f-4319-9850-ab997d62a83b
// IMPLEMENTED — written by hand from the Oracle text.

use crate::tokens;
use baylee_cards_dsl::prelude::*;

static YOUR_COMMANDER_NEARBY: Filter = Filter::And(&[
    Filter::IsCommander,
    Filter::OwnedByYou,
    Filter::InZone(ZoneRef::BattlefieldOrCommand),
]);

card!(
    index = index::VISIONS_OF_RUIN,
    oracle_id = "3570001c-844f-4319-9850-ab997d62a83b",
    scryfall_id = "803a93c7-d8e4-4cda-8fa0-d9cd50b7d977",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Visions of Ruin",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::SORCERY,
        flashback = Some(mana!("{8}{R}{R}")),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[Filter::This, Filter::CastForFlashback]),
            Modifier::SpellsCostLessByAmount(Amount::GreatestManaValueAmong(
                &YOUR_COMMANDER_NEARBY
            )),
            zone = ZoneRef::Stack
        ),
        spell!(&[
            Effect::SacrificeFilter {
                who: PlayerRel::Opponent,
                filter: &Filter::ARTIFACT
            },
            Effect::CreateTokenN {
                token: &tokens::TREASURE,
                amount: Amount::ThisWay(ThisWay::SacrificedCount)
            },
        ]),
    ],
);
