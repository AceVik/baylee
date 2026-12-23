//! Matoc, Lavamancer — {3}{R} — Legendary Creature — Human Barbarian Wizard
//! Oracle: Whenever a source you control deals damage, if at least one permanent or player was dealt exactly 2 of that damage, exile the top card of your library. You may play it until the end of your next turn.
//! Oracle: {R}, {T}, Exile two cards from your graveyard: Matoc deals 2 damage to any other target.
//! Set: MBC #25 — Mystery Booster Commander Edition | Scryfall ID: 9acfac7e-11c9-4b5b-8cad-03923024d837 | Oracle ID: bbe79ca2-8f05-4f1b-b5d3-84724d3eff3a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ANOTHER: Filter = Filter::Or(&[
    Filter::And(&[Filter::CREATURE, Filter::Another]),
    Filter::And(&[Filter::PLANESWALKER, Filter::Another]),
    Filter::And(&[Filter::HasType(TypeSet::BATTLE), Filter::Another]),
]);

card!(
    index = index::MATOC_LAVAMANCER,
    oracle_id = "bbe79ca2-8f05-4f1b-b5d3-84724d3eff3a",
    scryfall_id = "9acfac7e-11c9-4b5b-8cad-03923024d837",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Matoc, Lavamancer",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::BARBARIAN,
            subtypes::creature::WIZARD
        ],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::DealsDamageOfExactly {
                source: &Filter::ControlledByYou,
                amount: 2
            },
            &[Effect::ExileTopToPlay {
                who: PlayerRel::You,
                play: ExilePlay {
                    count: 1,
                    window: PlayWindow::ThroughYourNextTurn,
                    free: false,
                    mana_any_type: false,
                    spell_types: None
                }
            }]
        ),
        activated!(
            cost!(
                "{R}",
                TapSelf,
                ExileFromGraveyard(&Filter::Any),
                ExileFromGraveyard(&Filter::Any)
            ),
            &[Effect::DealDamage {
                amount: Amount::Fixed(2),
                target: TargetSpec::PlayerOrObject(&ANOTHER)
            }],
            target = Some(TargetSpec::PlayerOrObject(&ANOTHER))
        ),
    ],
);
