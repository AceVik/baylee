//! Visions of Dread — {2}{B} — Sorcery
//! Oracle: Target opponent puts a creature card of their choice from their graveyard onto the battlefield under your control.
//! Oracle: Flashback {8}{B}{B}. This spell costs {X} less to cast this way, where X is the greatest mana value of a commander you own on the battlefield or in the command zone. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
//! Set: MIC #34 — Midnight Hunt Commander | Scryfall ID: 2716d5b6-9ca7-4c8f-a363-1934221606a6 | Oracle ID: 0b12fee3-1ad1-4dc3-bd19-e9ccce5cb829
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static YOUR_COMMANDER_NEARBY: Filter = Filter::And(&[
    Filter::IsCommander,
    Filter::OwnedByYou,
    Filter::InZone(ZoneRef::BattlefieldOrCommand),
]);

card!(
    index = index::VISIONS_OF_DREAD,
    oracle_id = "0b12fee3-1ad1-4dc3-bd19-e9ccce5cb829",
    scryfall_id = "2716d5b6-9ca7-4c8f-a363-1934221606a6",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Visions of Dread",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::SORCERY,
        flashback = Some(mana!("{8}{B}{B}")),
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
            &[Effect::ChooseCard {
                chooser: PlayerRel::Chosen,
                zone: ChooseZone::Graveyard(PlayerRel::Chosen),
                filter: &Filter::CREATURE,
                min: 1,
                max: Amount::Fixed(1),
                movement: ChooseMove::Battlefield { tapped: false },
                then: &[]
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
        ),
    ],
);
