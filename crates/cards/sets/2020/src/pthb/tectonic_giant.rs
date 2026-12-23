//! Tectonic Giant — {2}{R}{R} — Creature — Elemental Giant
//! Oracle: Whenever this creature attacks or becomes the target of a spell an opponent controls, choose one —
//! Oracle: • This creature deals 3 damage to each opponent.
//! Oracle: • Exile the top two cards of your library. Choose one of them. Until the end of your next turn, you may play that card.
//! Set: DSC #168 — Duskmourn: House of Horror Commander | Scryfall ID: 4134a2aa-623c-49fc-bd87-26b861860ad5 | Oracle ID: 0e5e46e3-f9af-47cc-a740-bf808d5cb4b1
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static MODES: &[SpellMode] = &[
    mode!(&[Effect::DealDamage {
        amount: Amount::Fixed(3),
        target: TargetSpec::Player(PlayerRel::EachOpponent),
    }]),
    mode!(&[Effect::CaptureAffected {
        first: &[Effect::ExileTop {
            who: PlayerRel::You,
            count: Amount::Fixed(2),
        }],
        then: &[Effect::CaptureAffected {
            first: &[Effect::ChooseCard {
                chooser: PlayerRel::You,
                zone: ChooseZone::Remembered,
                filter: &Filter::Any,
                min: 1,
                max: Amount::Fixed(1),
                movement: ChooseMove::None,
                then: &[],
            }],
            then: &[Effect::GrantRememberedExilePermission {
                filter: &Filter::Any,
                permission: ExilePermission::play(PlayWindow::ThroughYourNextTurn),
            }],
        }],
    }]),
];

card!(
    index = index::TECTONIC_GIANT,
    oracle_id = "0e5e46e3-f9af-47cc-a740-bf808d5cb4b1",
    scryfall_id = "4134a2aa-623c-49fc-bd87-26b861860ad5",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tectonic Giant",
        mana_cost = mana!("{2}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEMENTAL, subtypes::creature::GIANT],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[
        modal_triggered!(Trigger::Attacks(&Filter::This), MODES),
        modal_triggered!(
            Trigger::BecomesTargetEx {
                target: Some(&Filter::This),
                you: false,
                any_player: false,
                source: TargetSourceKind::Spell,
                source_controller: Some(PlayerRel::Opponent),
                first_time_each_turn: false
            },
            MODES
        ),
    ],
);
