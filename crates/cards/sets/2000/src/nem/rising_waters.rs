//! Rising Waters — {3}{U} — Enchantment
//! Oracle: Lands don't untap during their controllers' untap steps.
//! Oracle: At the beginning of each player's upkeep, that player untaps a land they control.
//! Set: NEM #38 — Nemesis | Scryfall ID: ec9c84db-cf45-43e1-b38f-8bbf53cf088b | Oracle ID: d4cbf380-1a05-48ea-9187-de931b00866d

use baylee_cards_dsl::prelude::*;

static THAT_PLAYERS_LANDS: Filter = Filter::And(&[Filter::LAND, Filter::ControlledByActivePlayer]);

card!(
    index = index::RISING_WATERS,
    oracle_id = "d4cbf380-1a05-48ea-9187-de931b00866d",
    scryfall_id = "ec9c84db-cf45-43e1-b38f-8bbf53cf088b",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rising Waters",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        static_ability!(Filter::LAND, Modifier::DoesNotUntap),
        // Any land of that player's may be chosen, an untapped one too.
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::EachPlayer
            },
            &[Effect::CaptureAffected {
                first: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::ActivePlayer,
                    zone: ChooseZone::Battlefield,
                    filter: &THAT_PLAYERS_LANDS,
                    min: 1,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[]
                }],
                then: &[Effect::UntapAll {
                    filter: &Filter::IsRemembered
                }],
            }],
        ),
    ],
);
