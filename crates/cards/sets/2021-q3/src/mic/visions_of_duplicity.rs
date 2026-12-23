//! Visions of Duplicity — {2}{U} — Sorcery
//! Oracle: Exchange control of two target creatures you don't control.
//! Oracle: Flashback {8}{U}{U}. This spell costs {X} less to cast this way, where X is the greatest mana value of a commander you own on the battlefield or in the command zone. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
//! Set: MIC #33 — Midnight Hunt Commander | Scryfall ID: f2b7a2ab-4b1b-4ab4-92b6-b6fc842fbea6 | Oracle ID: ba85f0b0-b08c-4e62-a56e-b3ab7d699175
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static YOUR_COMMANDER_NEARBY: Filter = Filter::And(&[
    Filter::IsCommander,
    Filter::OwnedByYou,
    Filter::InZone(ZoneRef::BattlefieldOrCommand),
]);

static NOT_YOURS: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::ControlledByYou)]);

card!(
    index = index::VISIONS_OF_DUPLICITY,
    oracle_id = "ba85f0b0-b08c-4e62-a56e-b3ab7d699175",
    scryfall_id = "f2b7a2ab-4b1b-4ab4-92b6-b6fc842fbea6",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Visions of Duplicity",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::SORCERY,
        flashback = Some(mana!("{8}{U}{U}")),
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
            &[Effect::ExchangeControl],
            targets = Some(TargetReq::one(TargetSpec::Object(&NOT_YOURS))),
            second_targets = Some(
                TargetReq::one(TargetSpec::Object(&NOT_YOURS))
                    .with_constraint(TargetConstraint::DistinctFromPriorTargetGroups)
            )
        ),
    ],
);
