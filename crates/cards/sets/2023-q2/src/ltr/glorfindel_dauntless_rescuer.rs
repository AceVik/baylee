//! Glorfindel, Dauntless Rescuer — {2}{G} — Legendary Creature — Elf Noble
//! Oracle: Whenever you scry, choose one and Glorfindel gets +1/+1 until end of turn.
//! Oracle: • Glorfindel must be blocked this turn if able.
//! Oracle: • Glorfindel can't be blocked by more than one creature each combat this turn.
//! Set: LTR #171 — The Lord of the Rings: Tales of Middle-earth | Scryfall ID: baf7a546-8a8b-4396-ab64-9a5b9abffe79 | Oracle ID: 93842030-2017-4233-a7ac-7112361c019f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "… and Glorfindel gets +1/+1 until end of turn", whichever was chosen.
const RESCUER: Effect = Effect::PumpFilter {
    filter: &Filter::This,
    controlled_by: None,
    power: Amount::Fixed(1),
    toughness: Amount::Fixed(1),
    keywords: KeywordSet::EMPTY,
    duration: Duration::UntilEndOfTurn,
};

card!(
    index = index::GLORFINDEL_DAUNTLESS_RESCUER,
    oracle_id = "93842030-2017-4233-a7ac-7112361c019f",
    scryfall_id = "baf7a546-8a8b-4396-ab64-9a5b9abffe79",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Glorfindel, Dauntless Rescuer",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ELF, subtypes::creature::NOBLE],
        power = Some(3),
        toughness = Some(2),
    ),],
    abilities = &[modal_triggered!(
        Trigger::Scried {
            who: PlayerRel::You
        },
        &[
            mode!(&[
                Effect::continuous(
                    &Filter::This,
                    Modifier::MustBeBlockedByAtLeastIfAble(1),
                    Duration::UntilEndOfTurn
                ),
                RESCUER
            ]),
            mode!(&[
                Effect::continuous(
                    &Filter::This,
                    Modifier::MaxBlockers(1),
                    Duration::UntilEndOfTurn
                ),
                RESCUER
            ])
        ]
    ),],
);
