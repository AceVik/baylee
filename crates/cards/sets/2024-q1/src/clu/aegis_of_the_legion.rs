//! Aegis of the Legion — {R}{W} — Artifact — Equipment
//! Oracle: Equipped creature gets +1/+1 and has mentor. (Whenever it attacks, put a +1/+1 counter on target attacking creature with lesser power.)
//! Oracle: Whenever equipped creature mentors a creature, put a shield counter on that creature. (If that creature would be dealt damage or destroyed, remove a shield counter from it instead.)
//! Oracle: Equip {3}
//! Set: CLU #22 — Ravnica: Clue Edition | Scryfall ID: 76cd4e45-30a0-4a24-9612-adeb8fddff23 | Oracle ID: 99eb05eb-11ef-456f-9132-166a0691dd04
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EQUIPPED: Filter = Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]);

card!(
    index = index::AEGIS_OF_THE_LEGION,
    oracle_id = "99eb05eb-11ef-456f-9132-166a0691dd04",
    scryfall_id = "76cd4e45-30a0-4a24-9612-adeb8fddff23",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Aegis of the Legion",
        mana_cost = mana!("{R}{W}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        static_ability!(EQUIPPED, Modifier::ModifyPT(1, 1)),
        static_ability!(EQUIPPED, Modifier::AddKeyword(KeywordSet::MENTOR)),
        triggered!(
            Trigger::Performs {
                action: KeywordAction::Mentor,
                who: PlayerRel::EachPlayer,
                filter: &Filter::AttachedToBySource
            },
            &[Effect::AddCounterFilter {
                filter: &Filter::Reference,
                kind: CounterKind::Shield,
                amount: Amount::Fixed(1)
            }]
        ),
        equip!(cost!("{3}")),
    ],
);
