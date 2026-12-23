//! `Modifier::PlayerProtectionFrom` with `Filter::ChosenColor`, created by a
//! resolving ability: "you gain protection from the color of your choice until
//! end of turn" is about the color chosen then (CR 608.2h, 611.2c).

use super::*;
use baylee_cards_dsl::{Duration, Filter, Modifier, PlayerRel, TargetSpec};
use baylee_core::mana::ManaColor;

/// "{0}: You gain protection from the color of your choice until end of turn."
const WARD: u32 = 99_818;
/// "{0}: This creature deals 1 damage to each opponent", in red and in green.
const RED: u32 = 99_819;
const GREEN: u32 = 99_821;

static WARDS: &[AbilityDef] = &[free(
    &[
        Effect::ChooseColor,
        Effect::continuous(
            &Filter::Any,
            Modifier::PlayerProtectionFrom {
                who: PlayerRel::You,
                from: &Filter::ChosenColor,
            },
            Duration::UntilEndOfTurn,
        ),
    ],
    None,
)];
static STINGS: &[AbilityDef] = &[free(
    &[Effect::DealDamage {
        amount: baylee_cards_dsl::Amount::Fixed(1),
        target: TargetSpec::Player(PlayerRel::EachOpponent),
    }],
    None,
)];

fn cards() -> Vec<&'static CardDef> {
    let none = KeywordSet::EMPTY;
    vec![
        card(WARD, face("Ward", "{0}", TypeSet::ARTIFACT), none, WARDS),
        card(RED, creature_face("Red", "{R}", 1, 1), none, STINGS),
        card(GREEN, creature_face("Green", "{G}", 1, 1), none, STINGS),
    ]
}

/// The first seat's life after it chose `colors` one after the other and
/// `stinger` of the other seat stung once.
fn stung_after(colors: &[ManaColor], stinger: u32) -> i32 {
    let seats = [Seat::with(&[WARD]), Seat::with(&[RED, GREEN])];
    let mut engine = bench(0xC0102, cards(), seats);
    to_main(&mut engine, me());
    let ward = the(&engine, ZoneLocation::Battlefield, WARD);
    for color in colors {
        activate(&mut engine, me(), ward, 0);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseColor { .. })
        });
        engine
            .apply(me(), PlayerAction::ChooseColor(*color))
            .unwrap();
        settle(&mut engine, me());
    }
    engine.apply(me(), PlayerAction::PassPriority).unwrap();
    let stinger = the(&engine, ZoneLocation::Battlefield, stinger);
    activate(&mut engine, them(), stinger, 0);
    settle(&mut engine, me());
    life(&engine, me())
}

#[test]
fn a_player_is_protected_from_the_chosen_color_alone() {
    let red = [ManaColor::Red];
    assert_eq!([RED, GREEN].map(|s| stung_after(&red, s)), [20, 19]);
}

/// The second choice does not move the first one's protection to its color.
#[test]
fn an_earlier_choice_keeps_its_color() {
    let both = [ManaColor::Red, ManaColor::Green];
    assert_eq!([RED, GREEN].map(|s| stung_after(&both, s)), [20, 20]);
}
