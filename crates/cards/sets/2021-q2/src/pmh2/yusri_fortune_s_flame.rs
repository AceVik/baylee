//! Yusri, Fortune's Flame — {1}{U}{R} — Legendary Creature — Efreet
//! Oracle: Flying
//! Oracle: Whenever Yusri attacks, choose a number between 1 and 5. Flip that many coins. For each flip you win, draw a card. For each flip you lose, Yusri deals 2 damage to you. If you won five flips this way, you may cast spells from your hand this turn without paying their mana costs.
//! Set: MH2 #218 — Modern Horizons 2 | Scryfall ID: bfab9e33-0d07-46e6-be06-1eaffe26cbfd | Oracle ID: 2c0a0a7d-b12f-47c8-a6a6-d046f999ec6b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::YUSRI_FORTUNE_S_FLAME,
    oracle_id = "2c0a0a7d-b12f-47c8-a6a6-d046f999ec6b",
    scryfall_id = "bfab9e33-0d07-46e6-be06-1eaffe26cbfd",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Yusri, Fortune's Flame",
        mana_cost = mana!("{1}{U}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::EFREET],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::ChooseNumberEx {
            chooser: PlayerRel::You,
            min: Amount::Fixed(1),
            max: Amount::Fixed(5),
            prompt: NumberChoiceKind::Choice,
            pay_cost: None,
            then: &[
                Effect::FlipCoins {
                    count: Amount::ResolutionChosenNumber,
                    stop_on_loss: false,
                    per_win: &[],
                    if_won_all: &[]
                },
                Effect::DrawCards {
                    amount: Amount::CoinsWonThisResolution
                },
                Effect::DealDamage {
                    amount: Amount::Times {
                        base: &Amount::Difference {
                            left: &Amount::ResolutionChosenNumber,
                            right: &Amount::CoinsWonThisResolution
                        },
                        factor: 2
                    },
                    target: TargetSpec::Player(PlayerRel::You)
                },
                Effect::IfCondition {
                    condition: Condition::AmountAtLeast(Amount::CoinsWonThisResolution, 5),
                    then: &[Effect::continuous(
                        &Filter::OwnedByYou,
                        Modifier::MayCastWithAltCost {
                            who: PlayerRel::You,
                            zones: AltCastZones::Zones(&[ZoneRef::Hand]),
                            grant_zone_permission: false,
                            allow_lands: false,
                            with_flash: false,
                            max_mana_value: None,
                            once_per_turn: false,
                            price: AltCastPrice::Mana(ManaCost::ZERO)
                        },
                        Duration::UntilEndOfTurn
                    )],
                    otherwise: &[]
                },
            ]
        }]
    ),],
);
