//! A team card follows its library, never the owner's knowledge.
use super::star::{resolution, resolve_as};
use super::{
    Engine, GamePreset, Pending, PlayerAction, PlayerId, RegistryLookup, Side, table_preset,
};
use crate::engine::{DeckKnowledge, testkit::keep_mulligans};
use crate::event::Cause;
use crate::resolve::{self, Flow};
use crate::win::Victor;
use crate::zone::{ZoneLocation, ZonePosition};
use baylee_cards_dsl::{Amount, Effect, Filter, Find, PlayerRel};
use baylee_core::ids::{ObjectId, SeatSet};
use baylee_core::preset::{HiddenTeamsSettings, SpecialGameType};

type Game = Engine<RegistryLookup>;
const ME: PlayerId = PlayerId::new(0);

fn preset(seed: u64, sizes: &[u8], x: u16) -> GamePreset {
    let n = sizes.iter().copied().map(usize::from).sum::<usize>();
    let mut preset = table_preset(&vec![None; n], &[], seed);
    preset.house_rules.starting_player = None;
    preset.house_rules.rules_revision = baylee_core::preset::RULES_REVISION;
    preset.house_rules.game_type = Some(SpecialGameType::HiddenTeams(HiddenTeamsSettings {
        sizes: sizes.to_vec(),
        top_cards: x,
    }));
    preset
}

fn game(seed: u64, x: u16) -> Game {
    let mut game = Engine::new(&preset(seed, &[2, 2], x), RegistryLookup).unwrap();
    keep_mulligans(&mut game);
    game
}

fn top(game: &Game, seat: PlayerId) -> ObjectId {
    *game
        .state
        .zones
        .list(ZoneLocation::Library(seat))
        .last()
        .unwrap()
}

fn draw(game: &mut Game, seat: PlayerId) {
    assert_eq!(game.state.draw_cards(seat, 1).len(), 1);
}

#[test]
fn teams_are_drawn_randomly_on_their_own_stream_and_not_even_the_owner_knows() {
    let mut sides = SeatSet::new();
    for seed in 0..16 {
        let mut setup = preset(seed, &[1, 2, 1], 1);
        let mut hidden = Engine::new(&setup, RegistryLookup).unwrap();
        setup.house_rules.game_type = None;
        let mut ordinary = Engine::new(&setup, RegistryLookup).unwrap();
        keep_mulligans(&mut ordinary);
        keep_mulligans(&mut hidden);
        assert!(hidden.fork_for(ME, DeckKnowledge::Known, 1).is_err());
        assert_eq!(hidden.state.turn.active, ordinary.state.turn.active);
        for seat in (0..4).map(PlayerId::new) {
            assert_eq!(hidden.state.revealed_team(seat), None);
            assert_eq!(hidden.state.side_of(seat), Side::Solo(seat));
            assert_eq!(hidden.state.own_role(seat), None);
            for zone in [ZoneLocation::Hand(seat), ZoneLocation::Library(seat)] {
                assert_eq!(
                    hidden.state.zones.list(zone),
                    ordinary.state.zones.list(zone)
                );
            }
            draw(&mut hidden, seat);
            draw(&mut ordinary, seat);
            if hidden.state.revealed_team(seat) == Some(1) {
                sides.insert(seat);
            }
        }
        assert_eq!(hidden.state.rng.calls(), ordinary.state.rng.calls());
        for (team, size) in [(1, 1), (2, 2), (3, 1)] {
            assert_eq!(
                (0..4)
                    .map(PlayerId::new)
                    .filter(|&p| hidden.state.revealed_team(p) == Some(team))
                    .count(),
                size
            );
        }
    }
    assert!(sides.len() > 1);
}

#[test]
fn binding_waits_until_every_opening_hand_is_kept_then_only_the_drawing_seat_turns_up() {
    let mut game = Engine::new(&preset(16, &[2, 2], 1), RegistryLookup).unwrap();
    for seat in (0..4).map(PlayerId::new) {
        assert_eq!(game.state.revealed_team(seat), None);
        if seat.get() == 3 {
            draw(&mut game, ME);
        }
        assert_eq!(game.state.revealed_team(ME), None);
        game.apply(seat, PlayerAction::MulliganKeep).unwrap();
    }
    draw(&mut game, ME);
    assert!(game.state.revealed_team(ME).is_some());
    for seat in (1..4).map(PlayerId::new) {
        assert_eq!(game.state.revealed_team(seat), None);
        assert!(game.state.is_opponent(seat, ME) && game.state.is_opponent(ME, seat));
    }
}

#[test]
fn unrevealed_players_are_opponents_even_when_their_team_is_plain() {
    let mut game = game(17, 1);
    let last = PlayerId::new(3);
    for seat in (0..3).map(PlayerId::new) {
        draw(&mut game, seat);
        assert!(game.state.is_opponent(seat, last));
        assert!(game.state.is_opponent(last, seat));
    }
    assert_eq!(game.state.side_of(last), Side::Solo(last));
    draw(&mut game, last);
    let opponents = crate::eval::players(PlayerRel::EachOpponent, &game.state, last).unwrap();
    assert_eq!(opponents.len(), 2);
    for seat in (0..3).map(PlayerId::new) {
        assert_eq!(
            opponents.contains(&seat),
            game.state.side_of(seat) != game.state.side_of(last)
        );
    }
}

#[test]
fn mill_and_exile_from_the_library_reveal_the_bound_team() {
    for mill in [false, true] {
        let mut game = game(5, 1);
        let card = top(&game, ME);
        if mill {
            resolve_as(
                &mut game,
                ME,
                vec![Effect::Mill {
                    amount: Amount::Fixed(1),
                    target: PlayerRel::You,
                }],
            );
        } else {
            game.state
                .move_object(
                    card,
                    ZoneLocation::Exile(ME),
                    ZonePosition::Top,
                    Cause::Effect,
                )
                .unwrap();
        }
        assert!(game.state.revealed_team(ME).is_some());
    }
}

#[test]
fn a_search_never_reveals_whatever_the_destination_and_an_empty_window_binds_the_next_top() {
    for finds in [
        &[Find::GRAVEYARD][..],
        &[Find::EXILE],
        &[Find::HAND],
        &[Find::BATTLEFIELD],
        &[Find::TOP_OF_LIBRARY],
    ] {
        let mut game = game(8, 1);
        let card = top(&game, ME);
        let mut res = resolution(
            ME,
            vec![Effect::SearchLibrary {
                filter: &Filter::Any,
                finds,
                optional: false,
            }],
        );
        assert!(matches!(
            resolve::run(&mut game.state, &mut res),
            Flow::Wait(Pending::ChooseCards { .. })
        ));
        assert!(matches!(
            resolve::resume(&mut game.state, &mut res, &[card]),
            Flow::Complete
        ));
        assert_eq!(game.state.revealed_team(ME), None);
        draw(&mut game, ME);
        assert!(game.state.revealed_team(ME).is_some());
    }
}

#[test]
fn a_shuffle_binds_among_only_the_places_still_in_the_library() {
    for seed in 0..16 {
        let mut game = game(seed, 2);
        let card = top(&game, ME);
        let mut res = resolution(
            ME,
            vec![Effect::SearchLibrary {
                filter: &Filter::Any,
                finds: &[Find::EXILE],
                optional: false,
            }],
        );
        assert!(matches!(
            resolve::run(&mut game.state, &mut res),
            Flow::Wait(_)
        ));
        assert!(matches!(
            resolve::resume(&mut game.state, &mut res, &[card]),
            Flow::Complete
        ));
        assert_eq!(game.state.revealed_team(ME), None);
        game.state.shuffle_library_below(ME, 1);
        draw(&mut game, ME);
        assert!(game.state.revealed_team(ME).is_some());
    }
}

#[test]
fn a_shuffle_of_the_top_cards_never_resets_the_draw_limit() {
    let mut firsts = SeatSet::new();
    for seed in 0..32 {
        let mut game = game(seed, 5);
        for n in 0..5 {
            game.state.shuffle_library(ME);
            draw(&mut game, ME);
            if game.state.revealed_team(ME).is_some() {
                firsts.insert(PlayerId::new(n));
                break;
            }
        }
        assert!(game.state.revealed_team(ME).is_some());
    }
    assert!(firsts.len() >= 3);
}

#[test]
fn a_replaced_draw_does_not_spend_a_place() {
    let mut setup = preset(5, &[2, 2], 1);
    let mut rule = setup.seats[0].deck[0];
    rule.card = baylee_core::generated::index::PURSUIT_OF_KNOWLEDGE;
    setup.seats[0].starting_battlefield.push(rule);
    let mut game = Engine::new(&setup, RegistryLookup).unwrap();
    keep_mulligans(&mut game);
    let card = top(&game, ME);
    assert!(game.state.draw_cards(ME, 1).is_empty());
    let (_, replacement) = game.state.next_draw_offer().unwrap();
    assert!(
        game.state
            .draw_offer_answered(replacement, true, false)
            .is_none()
    );
    assert_eq!(top(&game, ME), card);
    assert_eq!(game.state.revealed_team(ME), None);
    game.state.draw_cards(ME, 1);
    let (_, replacement) = game.state.next_draw_offer().unwrap();
    game.state.draw_offer_answered(replacement, false, false);
    assert!(game.state.revealed_team(ME).is_some());
}

#[test]
fn two_players_drawing_together_reveal_independently() {
    let mut game = Engine::new(&preset(19, &[1, 1], 1), RegistryLookup).unwrap();
    keep_mulligans(&mut game);
    resolve_as(
        &mut game,
        ME,
        vec![Effect::DrawCardsFor {
            amount: Amount::Fixed(1),
            who: PlayerRel::EachPlayer,
        }],
    );
    assert!(game.state.revealed_team(ME).is_some());
    assert!(game.state.revealed_team(PlayerId::new(1)).is_some());
}

#[test]
fn leaving_keeps_the_team_hidden_but_the_absent_player_wins_when_only_that_team_remains() {
    for seed in 0..12 {
        let mut known = game(seed, 1);
        for seat in (0..4).map(PlayerId::new) {
            draw(&mut known, seat);
        }
        let mates = |p| known.state.side_of(p) == known.state.side_of(ME);
        let winners: SeatSet = (0..4).map(PlayerId::new).filter(|&p| mates(p)).collect();
        let mut hidden = game(seed, 1);
        for seat in (0..4).map(PlayerId::new).filter(|&p| p == ME || !mates(p)) {
            assert!(hidden.state.game_end.is_none());
            assert_eq!(hidden.state.revealed_team(ME), None);
            hidden.apply(seat, PlayerAction::Concede).unwrap();
        }
        assert_eq!(
            hidden.game_result().unwrap().winner,
            Some(Victor::Seats(winners))
        );
        for seat in (0..4).map(PlayerId::new) {
            assert_eq!(
                hidden.state.revealed_team(seat),
                known.state.revealed_team(seat)
            );
        }
    }
}
