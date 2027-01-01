use super::scenario;
use super::settlement::outcome;
use super::{Binding, Entrant, LobbyGame, Outcome, Uuid, ending};
use crate::blocks::Blocks;
use crate::lobby::SeatKind;
use crate::world::tests::rival;
use crate::world::{Hub, Relay, relay::Principal};
use crate::{auth, sessions};
use baylee_core::ids::PlayerId;
use baylee_core::preset::SeatController;
use baylee_engine::choice::Pending;
use baylee_engine::engine::NoLoopDetection;
use baylee_gamehost::Session;
use baylee_world_protocol::{EnemySetup, Opening, Reinforcement};

mod expedition;
mod opening;

fn opponents(count: usize, tier: u8) -> Vec<Reinforcement> {
    let names = ["Bellkeeper", "Owl", "Scout", "Seer"];
    (0..count)
        .map(|i| {
            let mut rival = rival();
            rival.name.en = names[i % names.len()].to_owned();
            Reinforcement {
                rival,
                tier,
                enemy: EnemySetup::default(),
            }
        })
        .collect()
}

fn table(
    players: &[Entrant],
    tier: u8,
    seed: u64,
    reconnect_secs: u32,
    blocks: &Blocks,
) -> Result<(baylee_core::preset::GamePreset, Vec<super::LobbySeat>), &'static str> {
    scenario::table(
        players,
        &opponents(players.len(), tier),
        seed,
        reconnect_secs,
        blocks,
    )
}

fn player(starter: u8) -> Entrant {
    Entrant {
        session: Uuid::now_v7(),
        starter,
        life: 5,
        opening: Opening::default(),
        expedition: None,
        earned: false,
        victories: 0,
        cards: vec![],
        deck: Vec::new(),
    }
}

fn private_table(party: u8) -> (LobbyGame, tokio::sync::oneshot::Receiver<()>) {
    let players: Vec<_> = (0..party).map(|i| player(i % 3)).collect();
    let (preset, mut seats) = table(&players, 0, 1, 60, &Blocks::default()).unwrap();
    for seat in seats.iter_mut().take(players.len()) {
        seat.account_id = Some(Uuid::now_v7().to_string());
        seat.seat_token_hash = Some(auth::token_hash(&auth::new_token()));
    }
    let mut game = LobbyGame::playing(Uuid::now_v7().to_string(), seats, preset, 0);
    let (binding, rx) = Binding::new(Uuid::now_v7(), party, vec![rival(); players.len()]);
    game.world = Some(binding);
    (game, rx)
}

#[test]
fn all_party_sizes_start_real_games_and_the_house_wins_when_every_player_concedes() {
    for n in 1_u8..=4 {
        let players: Vec<_> = (0..n)
            .map(|i| Entrant {
                life: 1 + i,
                earned: i != 0,
                ..player(i % 3)
            })
            .collect();
        let (preset, seats) = table(&players, 0, 9, 60, &Blocks::default()).unwrap();
        let mut session = Session::<NoLoopDetection>::with_detection(&preset)
            .expect("the standard engine accepts an encounter");
        assert_eq!(session.seat_count(), usize::from(n * 2));
        assert_eq!(seats.len(), session.seat_count());
        assert!(!preset.house_rules.takebacks);
        assert!(!preset.house_rules.time_extension_votes);
        for (i, seat) in seats.iter().enumerate() {
            let spec = &preset.seats[i];
            assert_eq!(seat.team, spec.team);
            assert_eq!(
                session.state().players[i].starting_life,
                spec.starting_life.unwrap()
            );
            if let Some(player) = players.get(i) {
                assert_eq!(seat.kind, SeatKind::Human);
                assert_eq!(spec.team, Some(0));
                assert_eq!(spec.controller, SeatController::Open);
                assert_eq!(spec.starting_life, Some(i32::from(player.life)));
                assert_eq!(spec.deck.len(), 60 + usize::from(player.earned));
            } else {
                assert_eq!(seat.kind, SeatKind::Ai);
                assert_eq!(spec.team, Some(1));
                assert!(matches!(spec.controller, SeatController::Ai(_)));
                assert_eq!(spec.starting_life, Some(5));
                assert_eq!(spec.deck.len(), 60);
            }
        }
        for i in 0..n {
            session
                .concede_for_absent(PlayerId::new(i))
                .expect("a human seat");
        }
        let Pending::GameOver(result) = session.pending() else {
            panic!("the entire human team left");
        };
        let winners: Vec<_> = session
            .winning_seats(*result)
            .iter()
            .map(|p| p.get())
            .collect();
        assert_eq!(
            outcome(i16::from(n), i16::from(n), &winners),
            Outcome::Defeat
        );
    }
}

#[test]
fn validate_tradable_copies_even_when_a_starter_is_selected() {
    use baylee_world_protocol::decks;
    let mut hero = player(0);
    let can_launch =
        |p: &Entrant| table(std::slice::from_ref(p), 0, 9, 60, &Blocks::default()).is_ok();
    hero.cards = vec![1];
    assert!(!can_launch(&hero));
    hero.cards = vec![0; decks::CARDS.len()];
    let index = decks::CARDS
        .iter()
        .position(|&n| n == "Heroic Intervention")
        .unwrap();
    hero.deck = decks::starter(0, false).unwrap().to_vec();
    hero.deck[index] += 1;
    assert!(!can_launch(&hero));
    hero.cards[index] = 2;
    assert!(can_launch(&hero));
    hero.deck[index] += 1;
    assert!(!can_launch(&hero));
}

#[test]
fn geared_starter_plays_a_whole_encounter_and_replays_its_record() {
    let hero = Entrant {
        earned: true,
        life: 7,
        opening: Opening {
            scry: 2,
            companion: true,
            free_mulligan: true,
            ..Opening::default()
        },
        ..player(1)
    };
    let (preset, _) = table(&[hero], 0, 7, 60, &Blocks::default()).unwrap();
    let mut session = Session::<NoLoopDetection>::recorded_with_detection(&preset, "test").unwrap();
    let traveller = PlayerId::new(0);
    session.pump();
    for _ in 0..2_000 {
        if let Pending::GameOver(result) = session.pending() {
            let winners: Vec<_> = session
                .winning_seats(*result)
                .iter()
                .map(|p| p.get())
                .collect();
            assert_ne!(outcome(1, 1, &winners), Outcome::Aborted);
            assert!(session.state().turn.number > 0);
            assert!(
                baylee_gamehost::record::replay_exact_with_detection::<NoLoopDetection>(
                    &session.take_record()
                )
                .unwrap()
                .ended
            );
            return;
        }
        let action = session
            .house_action(traveller)
            .expect("a legal answer for the traveller");
        session.act(traveller, action).unwrap();
    }
    panic!("the starter encounter never finished");
}

#[test]
fn earned_copy_is_starter_specific_and_limited() {
    for (starter, name, count) in [
        (0, "Thrun, the Last Troll", 3),
        (1, "Serra Angel", 4),
        (2, "Vendilion Clique", 4),
    ] {
        let earned = Entrant {
            earned: true,
            ..player(starter)
        };
        let (preset, _) = table(&[earned], 0, 1, 60, &Blocks::default()).unwrap();
        let card = baylee_cards::decks::by_name(name).unwrap();
        assert_eq!(
            preset.seats[0]
                .deck
                .iter()
                .filter(|c| c.card == card)
                .count(),
            count
        );
    }
}

#[test]
fn custom_deck_uses_only_owned_copies_and_never_changes_the_house() {
    use baylee_world_protocol::decks::{CARDS, starter};
    let mut hero = player(0);
    hero.deck = starter(1, false).unwrap().to_vec();
    hero.life = 19;
    let loran = "Loran of the Third Path";
    let key = CARDS.iter().position(|&n| n == loran).unwrap();
    hero.deck[key] += 1;
    let launch =
        |player: &Entrant| table(std::slice::from_ref(player), 0, 1, 60, &Blocks::default());
    assert!(launch(&hero).is_err());
    hero.victories = 2;
    let (preset, _) = launch(&hero).unwrap();
    let (regular, _) = launch(&player(0)).unwrap();
    assert_eq!(preset.seats[0].starting_life, Some(19));
    // Print references are offsets in this particular table's print list.
    // Compare the actual cards and printings in draw-list order.
    assert_eq!(preset.seats[1].deck.len(), regular.seats[1].deck.len());
    for (a, b) in preset.seats[1].deck.iter().zip(&regular.seats[1].deck) {
        assert_eq!((a.card, a.choices), (b.card, b.choices));
        assert_eq!(
            preset.prints[usize::from(a.print.get())],
            regular.prints[usize::from(b.print.get())]
        );
    }
    let index = baylee_cards::decks::by_name(loran).unwrap();
    assert_eq!(
        preset.seats[0]
            .deck
            .iter()
            .filter(|copy| copy.card == index)
            .count(),
        4
    );
    assert_eq!(preset.seats[0].deck.len(), 61);
    assert!(Session::<NoLoopDetection>::with_detection(&preset).is_some());
    let blocks = Blocks::default();
    blocks.set(vec![crate::blocks::Block {
        index: index.get(),
        name: loran.into(),
        reason: "testing".into(),
        until: None,
    }]);
    assert!(table(std::slice::from_ref(&hero), 0, 1, 60, &blocks).is_err());
    hero.deck.pop();
    assert!(launch(&hero).is_err());
}

#[test]
fn each_grant_matches_one_live_player_and_only_its_hash_enters_the_lobby() {
    let (hub, _) = Hub::new(None);
    let (relay, _upstream) = Relay::new();
    *hub.active.lock() = Some(relay.clone());
    relay
        .ready
        .store(true, std::sync::atomic::Ordering::Release);
    let sessions = sessions::Book::default();
    let limiter = auth::RateLimiter::new(std::time::Duration::from_secs(60), 10);
    let peer = |byte: u8| {
        let live = sessions
            .open_local(vec![byte; 32], &Uuid::now_v7().to_string(), sessions::now())
            .unwrap();
        relay
            .attach(Principal::Player {
                live,
                name: "same name".to_owned(),
                tag: format!("{byte:04x}"),
                guest: false,
            })
            .unwrap()
    };
    let peers = [peer(1), peer(2)];
    let roster = peers.each_ref().map(|(peer, _, _)| Entrant {
        session: peer.id,
        ..player(0)
    });
    let (_, mut seats) = table(&roster, 0, 1, 60, &Blocks::default()).unwrap();
    let game_id = Uuid::now_v7().to_string();
    let foes = super::Foe::House(opponents(2, 0));
    let tickets = super::bind(
        &hub, &sessions, &limiter, &game_id, &mut seats, &roster, &foes,
    )
    .unwrap();
    assert_eq!(tickets.len(), 2);
    for (i, (peer, _inbox, _cancelled)) in peers.iter().enumerate() {
        let (recipient, event) = &tickets[i];
        let super::Event::Seat {
            game,
            token,
            seat,
            rival: shown,
            reinforcements,
        } = event
        else {
            panic!("missing grant")
        };
        assert_eq!(shown, &rival());
        assert_eq!(reinforcements.len(), 1);
        assert_eq!(reinforcements[0].name.en, "Owl");
        assert_eq!(recipient, &peer.id);
        assert_eq!(game, &game_id);
        assert_eq!(usize::from(*seat), i);
        let live = peer.live.as_ref().unwrap();
        assert_eq!(seats[i].account_id.as_deref(), Some(live.account()));
        assert_eq!(seats[i].central_session.as_deref(), Some(live.key()));
        let hash = auth::token_hash(token);
        assert!(
            seats[i]
                .seat_token_hash
                .as_ref()
                .is_some_and(|got| got == &hash)
        );
        assert!(
            seats[1 - i]
                .seat_token_hash
                .as_ref()
                .is_some_and(|got| got != &hash)
        );
    }
    let duplicate = [roster[0].clone(), roster[0].clone()];
    assert!(
        super::bind(
            &hub, &sessions, &limiter, &game_id, &mut seats, &duplicate, &foes
        )
        .is_err()
    );
    sessions.end(&[2; 32], sessions::Ended::SignedOut);
    assert!(
        super::bind(
            &hub, &sessions, &limiter, &game_id, &mut seats, &roster, &foes
        )
        .is_err()
    );
}

#[test]
fn every_party_size_names_only_the_opposing_chairs() {
    for party in 1..=4 {
        let (binding, _) = Binding::new(
            Uuid::now_v7(),
            party,
            opponents(3, 0).into_iter().map(|foe| foe.rival).collect(),
        );
        let humans = usize::from(party);
        assert!((0..humans).all(|seat| binding.opponent(seat).is_none()));
        for (i, expected) in ["Bellkeeper", "Owl", "Scout"].iter().enumerate() {
            let label = binding.opponent(humans + i).unwrap();
            assert_eq!(&label, expected);
        }
        assert_eq!(binding.opponent(humans + 3), None);
    }
}

#[test]
fn each_starter_faces_a_different_house_deck_at_each_tier() {
    for starter in 0..3 {
        let mut opponents = std::collections::BTreeSet::new();
        for (tier, life, profile) in [(0, 5, "novice"), (1, 8, "sharp"), (2, 13, "expert")] {
            let (preset, seats) =
                table(&[player(starter)], tier, 1, 60, &Blocks::default()).unwrap();
            assert_eq!(preset.seats[1].starting_life, Some(life));
            assert_eq!(seats[1].ai.as_deref(), Some(profile));
            let house = baylee_world_protocol::decks::enemy_starter(tier, starter).unwrap();
            assert_eq!(
                seats[1].deck_name,
                baylee_world_protocol::decks::STARTERS[usize::from(house)].0
            );
            assert_eq!(
                preset.seats[1].controller,
                SeatController::Ai(baylee_core::preset::AIProfile::named(profile).unwrap())
            );
            assert!(opponents.insert(seats[1].deck_name.clone()));
        }
    }
}

#[test]
fn operator_blocks_apply_to_both_teams() {
    let blocks = Blocks::default();
    blocks.set(vec![crate::blocks::Block {
        index: baylee_cards::decks::by_name("Serra Angel").unwrap().get(),
        name: "Serra Angel".into(),
        reason: "testing".into(),
        until: None,
    }]);
    assert!(table(&[player(0)], 0, 1, 60, &blocks).is_ok());
    assert!(table(&[player(1)], 0, 1, 60, &blocks).is_err());
    assert!(table(&[player(0)], 1, 1, 60, &blocks).is_err());
}

#[test]
fn invalid_loadouts_and_sizes_never_reach_an_engine() {
    let bad = |players: &[Entrant]| table(players, 0, 1, 60, &Blocks::default()).is_err();
    assert!(table(&[player(0)], 3, 1, 60, &Blocks::default()).is_err());
    assert!(bad(&[]));
    assert!(bad(&vec![player(0); 5]));
    assert!(bad(&[player(3)]));
    assert!(bad(&[Entrant {
        life: baylee_world_protocol::rpg::MAX_LIFE + 1,
        ..player(0)
    }]));
}

#[test]
fn only_exact_teams_win_and_oversized_seats_cannot_disappear_in_conversion() {
    assert_eq!(outcome(1, 4, &[0]), Outcome::Victory);
    assert_eq!(outcome(4, 1, &[0, 1, 2, 3]), Outcome::Victory);
    assert_eq!(outcome(4, 4, &[4, 5, 6, 7]), Outcome::Defeat);
    assert_eq!(outcome(1, 3, &[1, 2, 3]), Outcome::Defeat);
    assert_eq!(outcome(3, 1, &[3]), Outcome::Defeat);
    assert_eq!(outcome(1, 3, &[1, 2]), Outcome::Aborted);
    assert_eq!(outcome::<u32>(2, 1, &[]), Outcome::Draw);
    for winners in [&[0][..], &[0, 0], &[0, 2], &[0, 1, 256], &[1, 0], &[-1, 0]] {
        assert_eq!(outcome(2, 2, winners), Outcome::Aborted);
    }
    assert_eq!(outcome(0, 1, &[0]), Outcome::Aborted);
    assert_eq!(outcome(1, 0, &[0]), Outcome::Aborted);
    assert_eq!(outcome(1, 5, &[0]), Outcome::Aborted);
    assert_eq!(outcome(5, 1, &[0, 1, 2, 3, 4]), Outcome::Aborted);
}

#[test]
fn settlement_waits_for_both_writer_and_table_in_either_order() {
    for writer_first in [true, false] {
        let (mut game, mut rx) = private_table(1);
        assert!(!game.public_in_lobby());
        assert!(!crate::social::follow::open(&game));
        assert_eq!(
            ending(&mut game, &[0], &[3, 0], &[false, true], true),
            Some(true)
        );
        if writer_first {
            game.record_finalizing = false;
            game.notify_world_if_finished();
        } else {
            game.finish(1);
        }
        assert_eq!(
            rx.try_recv(),
            Err(tokio::sync::oneshot::error::TryRecvError::Empty)
        );
        if writer_first {
            game.finish(1);
        } else {
            game.record_finalizing = false;
            game.notify_world_if_finished();
        }
        assert_eq!(rx.try_recv(), Ok(()));
    }
}

#[test]
fn a_house_only_finish_cannot_earn_a_prize_but_a_surviving_teammate_can() {
    for (absent, valid) in [(&[0_u32][..], true), (&[0, 1], false)] {
        let (mut game, _rx) = private_table(2);
        let account = game.seats[0].account_id.clone().unwrap();
        assert_eq!(game.resumable_seat(&account), Some(0));
        assert!(game.end_participation(absent));
        assert_eq!(game.resumable_seat(&account), None);
        assert_eq!(
            ending(
                &mut game,
                &[0, 1],
                &[0, 9, 0, 0],
                &[true, false, true, true],
                true
            ),
            Some(valid),
        );
    }
}

#[test]
fn late_incomplete_and_malformed_engine_evidence_is_never_a_win() {
    for (late, complete, winners) in [
        (true, true, &[0_u32][..]),
        (false, false, &[0]),
        (false, true, &[0, 256]),
    ] {
        let (mut game, _rx) = private_table(1);
        if late {
            game.finish(1);
        }
        assert_eq!(
            ending(&mut game, winners, &[2, 0], &[false, true], complete),
            Some(false)
        );
    }
}

#[test]
fn settlement_requires_life_and_elimination_for_exactly_both_teams() {
    for len in 0..=9 {
        let (mut game, _rx) = private_table(2);
        assert_eq!(
            ending(
                &mut game,
                &[0, 1],
                &vec![1; len],
                &[true, false, true, true],
                true
            ),
            Some(len == 4),
        );
        assert_eq!(
            ending(&mut game, &[0, 1], &[0, 1, 0, 0], &vec![true; len], true),
            Some(len == 4),
        );
    }
}
