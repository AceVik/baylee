//! "If you control … as you cast this spell, you may choose two instead", and
//! the dilemma a choice of modes is.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::choice::CastModeKind;
use lk::{P0, P1};

type Game = Engine<RegistryLookup>;

/// Casts `card` for player 0 and answers which sets of modes are offered, as
/// bits.
#[track_caller]
fn ways(e: &mut Game, card: CardIndex, mana: &[(ManaColor, u32)]) -> Vec<u32> {
    lk::float(e, P0, mana);
    cast_with_floating(e, P0, card);
    let Pending::ChooseCastMode { options, .. } = e.pending() else {
        panic!("a choice of modes, got {:?}", e.pending());
    };
    options
        .iter()
        .map(|option| match option.kind {
            CastModeKind::Mode(mode) => 1_u32 << mode,
            CastModeKind::Modes(modes) => u32::from(modes),
            other => panic!("a mode, got {other:?}"),
        })
        .collect()
}

/// Flame of Anor (LTR #203): "Choose one. If you control a Wizard as you cast
/// this spell, you may choose two instead. • Target player draws two cards. •
/// Destroy target artifact. • Flame of Anor deals 5 damage to target creature."
#[test]
fn flame_of_anor_does_two_things_beside_a_wizard() {
    let card = index::FLAME_OF_ANOR;
    let mana = [
        (ManaColor::Colorless, 1),
        (ManaColor::Blue, 1),
        (ManaColor::Red, 1),
    ];
    let theirs = [index::ROD_OF_RUIN, index::HILL_GIANT];
    let mut e = lk::game_now(SEED, &[], &theirs, &[card], &[]);
    assert_eq!(ways(&mut e, card, &mana), [0b001, 0b010, 0b100]);

    let wizard = [index::FUGITIVE_WIZARD];
    let mut e = lk::game_now(SEED, &wizard, &theirs, &[card], &[]);
    let rod = lk::obj(&e, P1, index::ROD_OF_RUIN);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);
    let offered = ways(&mut e, card, &mana);
    let mut every = [0b001, 0b010, 0b100, 0b011, 0b101, 0b110].to_vec();
    every.sort_unstable();
    let mut sorted = offered.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, every, "one or two");
    let both = offered.iter().position(|modes| *modes == 0b101).unwrap();
    e.apply(P0, PlayerAction::ChooseMode(both)).unwrap();
    lk::aim(&mut e, &[], &[P0]);
    lk::aim(&mut e, &[giant], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::cards_in_hand(&e, P0), 2);
    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, rod), Zone::Battlefield);
}

/// Jeska's Will (CMR #187): "Choose one. If you control a commander as you cast
/// this spell, you may choose both instead. • Add {R} for each card in target
/// opponent's hand. • Exile the top three cards of your library. You may play
/// them this turn."
#[test]
fn jeska_s_will_does_both_beside_a_commander() {
    let card = index::JESKA_S_WILL;
    let mana = [(ManaColor::Red, 3)];
    let bolt = index::LIGHTNING_BOLT;
    for commander in [false, true] {
        let mut e = Duel::new(SEED, forest())
            .hand(0, &[card])
            .hand(1, &[bolt; 4])
            .commander(0, &[index::ISAMARU_HOUND_OF_KONDA])
            .house_rules(baylee_core::preset::HouseRules {
                rules_revision: baylee_core::preset::RULES_REVISION,
                ..baylee_core::preset::HouseRules::default()
            })
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        if commander {
            lk::float(&mut e, P0, &[(ManaColor::White, 1)]);
            let hound = e.state().zones.list(ZoneLocation::Command(P0))[0];
            e.apply(P0, PlayerAction::CastSpell { card: hound })
                .unwrap();
            lk::settle(&mut e);
        }
        let offered = ways(&mut e, card, &mana);
        if !commander {
            assert_eq!(offered, [0b01, 0b10]);
            continue;
        }
        let both = offered.iter().position(|modes| *modes == 0b11);
        let both = both.expect("both may be chosen");
        let top = lk::top_of(&e, P0, 3);
        e.apply(P0, PlayerAction::ChooseMode(both)).unwrap();
        if matches!(e.pending(), Pending::ChooseTargets { .. }) {
            lk::aim(&mut e, &[], &[P1]);
        }
        lk::settle(&mut e);
        assert_eq!(lk::pool_of(&e, P0, ManaColor::Red), 4);
        let Pending::Priority { legal, .. } = e.pending() else {
            panic!("priority expected, got {:?}", e.pending());
        };
        for card in top {
            assert_eq!(lk::zone_of(&e, card), Zone::Exile);
            assert!(legal.lands.contains(&card), "a Forest to play this turn");
        }
    }
}

/// Seven of Nine (TRK): "Whenever you face a dilemma, draw a card. (You face a
/// dilemma as you choose one or more modes for a spell or ability.)" Healing
/// Salve has modes, Lightning Bolt has none.
#[test]
fn seven_of_nine_draws_for_a_choice_of_modes() {
    let [salve, bolt] = [index::HEALING_SALVE, index::LIGHTNING_BOLT];
    let board = [index::SEVEN_OF_NINE];
    let mut e = lk::game_now(SEED, &board, &[], &[salve, bolt], &[]);
    lk::float(&mut e, P0, &[(ManaColor::White, 1), (ManaColor::Red, 1)]);
    lk::cast_at(&mut e, P0, bolt, &[], &[P1]);
    assert_eq!(lk::cards_in_hand(&e, P0), 1, "no modes, no dilemma");
    lk::cast_modal(&mut e, P0, salve, 0, 0, &[], &[P0]);
    assert_eq!(lk::life(&e, P0), 23);
    assert_eq!(lk::cards_in_hand(&e, P0), 1, "the Salve gone, one drawn");
}
