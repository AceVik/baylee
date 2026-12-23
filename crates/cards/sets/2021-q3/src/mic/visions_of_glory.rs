//! Visions of Glory — {4}{W} — Sorcery
//! Oracle: Create a 1/1 white Human creature token for each creature you control.
//! Oracle: Flashback {8}{W}{W}. This spell costs {X} less to cast this way, where X is the greatest mana value of a commander you own on the battlefield or in the command zone. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
//! Set: MIC #32 — Midnight Hunt Commander | Scryfall ID: 11675d8a-cd81-4055-bdbd-2e709e12ba66 | Oracle ID: ef47c447-bd7f-43c6-b4db-4a848c39820c
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

static YOUR_COMMANDER_NEARBY: Filter = Filter::And(&[
    Filter::IsCommander,
    Filter::OwnedByYou,
    Filter::InZone(ZoneRef::BattlefieldOrCommand),
]);

card!(
    index = index::VISIONS_OF_GLORY,
    oracle_id = "ef47c447-bd7f-43c6-b4db-4a848c39820c",
    scryfall_id = "11675d8a-cd81-4055-bdbd-2e709e12ba66",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Visions of Glory",
        mana_cost = mana!("{4}{W}"),
        types = TypeSet::SORCERY,
        flashback = Some(mana!("{8}{W}{W}")),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[Filter::This, Filter::CastForFlashback]),
            Modifier::SpellsCostLessByAmount(Amount::GreatestManaValueAmong(
                &YOUR_COMMANDER_NEARBY
            )),
            zone = ZoneRef::Stack
        ),
        spell!(&[Effect::CreateTokenN {
            token: &generated_tokens::HUMAN_1_1_WHITE,
            amount: Amount::CountOf {
                filter: &Filter::YOUR_CREATURE,
                zone: ZoneSel::Battlefield
            }
        }]),
    ],
);
