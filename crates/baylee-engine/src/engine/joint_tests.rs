//! Choices that stay open across other players' decisions (CR 101.4).
use super::testkit::{
    Duel, RegistryLookup, cast_with_floating, in_hand, keep_mulligans, on_battlefield, pass_until,
    reach_main_phase,
};
use super::*;
use baylee_core::{generated::index, mana::ManaColor, preset::RULES_REVISION};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);
const P2: PlayerId = PlayerId::new(2);
const P3: PlayerId = PlayerId::new(3);
type Game = Engine<RegistryLookup>;

fn main_phase(table: Duel) -> Game {
    let mut e = table.at_revision(RULES_REVISION).start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    e
}

fn cast(e: &mut Game, spell: baylee_core::ids::CardIndex) {
    e.state.players[0].mana_pool.add(ManaColor::Black, 5);
    e.refresh_offer();
    cast_with_floating(e, P0, spell);
    if spell == index::TORMENT_OF_HAILFIRE {
        e.apply(P0, PlayerAction::ChooseNumber(1)).unwrap();
    }
    pass_until(e, |e| !matches!(e.pending(), Pending::Priority { .. }));
}

fn choose(e: &mut Game, p: PlayerId, cards: &[ObjectId]) {
    e.apply(
        p,
        PlayerAction::ChooseObjects {
            objects: cards.to_vec(),
        },
    )
    .unwrap();
}

#[test]
fn plaguecrafter_reasks_for_the_creature_returned_by_a_concession() {
    let mut e = main_phase(
        Duel::table(17, index::FOREST, 3)
            .hand(0, &[index::PLAGUECRAFTER])
            .battlefield(1, &[index::GRIZZLY_BEARS])
            .battlefield(2, &[index::HILL_GIANT]),
    );
    let bear = on_battlefield(&e, P1, index::GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&e, P2, index::HILL_GIANT).unwrap();
    crate::resolve::gain_control(&mut e.state, &[(bear, P2), (giant, P1)]);
    cast(&mut e, index::PLAGUECRAFTER);
    let source = on_battlefield(&e, P0, index::PLAGUECRAFTER).unwrap();
    choose(&mut e, P0, &[source]);
    assert!(
        matches!(e.pending(), Pending::ChooseCards { player: P1, options, .. } if options == &[giant])
    );
    e.apply(P2, PlayerAction::Concede).unwrap();
    assert!(
        matches!(e.pending(), Pending::ChooseCards { player: P1, options, min: 0, .. } if options.is_empty())
    );
    choose(&mut e, P1, &[]);
    assert!(
        matches!(e.pending(), Pending::ChooseCards { player: P1, options, min: 1, .. } if options == &[bear]),
        "{:?}",
        e.pending()
    );
    choose(&mut e, P1, &[bear]);
    assert!(
        e.state
            .zones
            .list(ZoneLocation::Graveyard(P1))
            .contains(&bear)
    );
}

#[test]
fn torment_orders_both_payments_when_the_last_player_declines() {
    let mut e = main_phase(
        Duel::table(17, index::FOREST, 4)
            .hand(0, &[index::TORMENT_OF_HAILFIRE, index::NETHER_SHADOW])
            .battlefield(2, &[index::GRIZZLY_BEARS])
            .hand(2, &[index::ISLAND])
            .hand(3, &[index::SWAMP]),
    );
    let bear = on_battlefield(&e, P2, index::GRIZZLY_BEARS).unwrap();
    let island = in_hand(&e, P2, index::ISLAND).unwrap();
    crate::resolve::gain_control(&mut e.state, &[(bear, P1)]);
    cast(&mut e, index::TORMENT_OF_HAILFIRE);
    e.apply(P1, PlayerAction::ChooseMode(0)).unwrap();
    choose(&mut e, P1, &[bear]);
    e.apply(P2, PlayerAction::ChooseMode(0)).unwrap();
    choose(&mut e, P2, &[island]);
    e.apply(P3, PlayerAction::ChooseMode(1)).unwrap();
    assert!(
        matches!(e.pending(), Pending::Arrange { player: P2, cards, .. } if cards.len()==2 && cards.contains(&bear) && cards.contains(&island)),
        "{:?}",
        e.pending()
    );
    e.apply(
        P2,
        PlayerAction::Arrange {
            piles: vec![vec![island, bear]],
        },
    )
    .unwrap();
    assert_eq!(
        e.state.zones.list(ZoneLocation::Graveyard(P2)),
        &[bear, island]
    );
    assert_eq!(e.state.players[3].life, 17);
}

#[test]
fn a_declining_player_chooses_a_sacrifice_before_the_next_discard_offer() {
    let mut e = main_phase(
        Duel::table(17, index::FOREST, 4)
            .hand(0, &[index::THE_LONG_REACH_OF_NIGHT])
            .hand(1, &[index::ISLAND])
            .hand(2, &[index::SWAMP])
            .battlefield(2, &[index::HILL_GIANT])
            .hand(3, &[index::FOREST]),
    );
    let giant = on_battlefield(&e, P2, index::HILL_GIANT).unwrap();
    let island = in_hand(&e, P1, index::ISLAND).unwrap();
    let forest = in_hand(&e, P3, index::FOREST).unwrap();
    cast(&mut e, index::THE_LONG_REACH_OF_NIGHT);
    choose(&mut e, P1, &[island]);
    choose(&mut e, P2, &[]);
    choose(&mut e, P2, &[giant]);
    assert_eq!(e.pending().asked(), Some(P3));
    let held = e.held_choices();
    assert_eq!(held.len(), 2);
    assert_eq!(held[0].object, None);
    assert_eq!(held[1].object, Some(giant));
    assert_eq!(e.state.object(island).unwrap().zone, Zone::Hand);
    assert_eq!(e.state.object(giant).unwrap().zone, Zone::Battlefield);
    choose(&mut e, P3, &[forest]);
    for id in [island, giant, forest] {
        assert_eq!(e.state.object(id).unwrap().zone, Zone::Graveyard);
    }
}

// Each question is open on seat 1, with seat 0 controlling the spell or
// trigger. In the duel either concession ends the game. With teams, seat 3
// is the controller's teammate, seat 2 the chooser's.
fn departures(mut play: impl FnMut(Duel, usize, bool, PlayerId)) {
    for (n, teams) in [(2, false), (3, false), (4, false), (4, true)] {
        for &leaver in &[P0, P1, P2, P3][..n] {
            let mut table = Duel::table(17, index::FOREST, n);
            if teams {
                table = table.team(0, 1).team(1, 2).team(2, 2).team(3, 1);
            }
            play(table, n, teams, leaver);
        }
    }
}

fn concede(e: &mut Game, leaver: PlayerId) -> bool {
    assert_eq!(e.pending().asked(), Some(P1));
    e.apply(leaver, PlayerAction::Concede).unwrap();
    assert!(e.state.has_left(leaver));
    let over = e.state.players.len() == 2;
    assert_eq!(matches!(e.pending(), Pending::GameOver(_)), over);
    over
}

#[test]
fn departures_during_a_mandatory_joint_choice() {
    departures(|table, n, _, leaver| {
        let mut table = table.hand(0, &[index::PLAGUECRAFTER]);
        for i in 1..n {
            table = table.battlefield(i, &[index::GRIZZLY_BEARS]);
        }
        let mut e = main_phase(table);
        cast(&mut e, index::PLAGUECRAFTER);
        let source = on_battlefield(&e, P0, index::PLAGUECRAFTER).unwrap();
        choose(&mut e, P0, &[source]);
        if concede(&mut e, leaver) {
            return;
        }
        for &player in &[P0, P1, P2, P3][1..n] {
            if player == leaver {
                continue;
            }
            let bear = on_battlefield(&e, player, index::GRIZZLY_BEARS).unwrap();
            choose(&mut e, player, &[bear]);
        }
        assert!(matches!(e.pending(), Pending::Priority { .. }));
        for p in &e.state.players {
            if p.id != leaver {
                assert_eq!(e.state.zones.list(ZoneLocation::Graveyard(p.id)).len(), 1);
            }
        }
    });
}

fn payment_departures(selected: bool) {
    departures(|table, n, teams, leaver| {
        let mut table = table.hand(0, &[index::TORMENT_OF_HAILFIRE]);
        for i in 1..n {
            table = table.hand(i, &[index::SWAMP]);
        }
        let mut e = main_phase(table);
        cast(&mut e, index::TORMENT_OF_HAILFIRE);
        assert!(matches!(e.pending(), Pending::ChooseCastMode { .. }));
        if selected {
            e.apply(P1, PlayerAction::ChooseMode(0)).unwrap();
            assert!(matches!(e.pending(), Pending::ChooseCards { .. }));
        }
        if concede(&mut e, leaver) {
            return;
        }
        for &player in &[P0, P1, P2, P3][1..n] {
            if player == leaver || (teams && player == P3) {
                continue;
            }
            if player != P1 || !selected {
                e.apply(player, PlayerAction::ChooseMode(0)).unwrap();
            }
            let swamp = in_hand(&e, player, index::SWAMP).unwrap();
            choose(&mut e, player, &[swamp]);
        }
        assert!(matches!(e.pending(), Pending::Priority { .. }));
        for p in &e.state.players {
            if p.id != leaver && p.id != P0 {
                assert_eq!(
                    in_hand(&e, p.id, index::SWAMP).is_some(),
                    teams && p.id == P3
                );
                assert_eq!(p.life, 20);
            }
        }
    });
}

#[test]
fn departures_during_a_joint_payment_method() {
    payment_departures(false);
}

#[test]
fn departures_during_a_joint_payment_card() {
    payment_departures(true);
}

#[test]
fn departures_while_owners_order_both_ends_of_their_libraries() {
    use baylee_core::ids::Defender;
    departures(|table, n, _, leaver| {
        let mut table = table
            .hand(0, &[index::AETHERSPOUTS])
            .battlefield(1, &[index::GRIZZLY_BEARS]);
        if n > 2 {
            table = table.battlefield(2, &[index::HILL_GIANT]);
        }
        let mut e = main_phase(table);
        let bear = on_battlefield(&e, P1, index::GRIZZLY_BEARS).unwrap();
        let giant = on_battlefield(&e, P2, index::HILL_GIANT);
        if let Some(id) = giant {
            crate::resolve::gain_control(&mut e.state, &[(id, P1)]);
        }
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseAttackers { player: P1, .. })
        });
        let attackers = std::iter::once(bear)
            .chain(giant)
            .map(|id| (id, Defender::Player(P0)))
            .collect();
        e.apply(P1, PlayerAction::DeclareAttackers { attackers })
            .unwrap();
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::Priority { player: P0, .. })
        });
        e.state.players[0].mana_pool.add(ManaColor::Blue, 5);
        e.refresh_offer();
        cast_with_floating(&mut e, P0, index::AETHERSPOUTS);
        pass_until(&mut e, |e| matches!(e.pending(), Pending::Arrange { .. }));
        if concede(&mut e, leaver) {
            return;
        }
        for (player, id) in [(P1, bear), (P2, giant.unwrap())] {
            if player != leaver {
                e.apply(
                    player,
                    PlayerAction::Arrange {
                        piles: vec![vec![], vec![id]],
                    },
                )
                .unwrap();
            }
        }
        assert!(matches!(e.pending(), Pending::Priority { .. }));
        for (player, id) in [(P1, bear), (P2, giant.unwrap())] {
            if player != leaver {
                assert_eq!(
                    e.state.zones.list(ZoneLocation::Library(player)).first(),
                    Some(&id)
                );
            }
        }
    });
}
