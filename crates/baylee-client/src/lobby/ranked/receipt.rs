//! Match-local notification of a confirmed settlement.
use super::{Format, Lang, LobbyState, Phrase, Track, api, format_name, rank_name, tokens};
use crate::lobby::advent::RefreshInventory;
use crate::lobby::ranked_profile::badge;
use api::QueueState;
use baylee_client_core::aiplayers::{Counted, Verdict};
use bevy::prelude::*;
use std::time::Instant;

mod summary;
pub(super) use summary::bind;
#[cfg(feature = "dev-control")]
pub(super) use summary::reserve;

pub(super) fn delta_ink(delta: i32) -> Color {
    match delta.cmp(&0) {
        std::cmp::Ordering::Greater => tokens::GAIN,
        std::cmp::Ordering::Less => tokens::DANGER,
        std::cmp::Ordering::Equal => tokens::MUTED,
    }
}

pub(in crate::lobby) fn movement(elo: i32, delta: i32, lang: Lang) -> String {
    format!(
        "{delta:+} · {}",
        Phrase::RankedElo.fill(lang, &[&elo.to_string()])
    )
}

#[derive(Default)]
pub(super) struct Presented {
    player: Option<api::Id>,
    lobby: Option<api::Id>,
}

/// Authoritative receipts are polled repeatedly. Only a game entered by this
/// client can produce an animation, once, even after revisiting the lobby.
pub(super) fn promotion(
    mut state: ResMut<LobbyState>,
    mut seen: Local<Presented>,
    mut summary: summary::Sheet,
    mut events: MessageWriter<crate::rank_art::Promotion>,
    mut refresh: MessageWriter<crate::lobby::ranked_profile::RefreshOwn>,
    mut collection: MessageWriter<RefreshInventory>,
) {
    let finished = summary.finished();
    if finished {
        if !summary.ready() {
            return;
        }
        let net = &state.ranked_net;
        let released = matches!(net.queue, QueueState::Idle)
            .then_some(net.played)
            .flatten();
        summary.without_receipt(released, Instant::now(), state.lobby.lang());
    }
    let QueueState::Finished {
        deck,
        match_id,
        before,
        after,
        format,
        ..
    } = &state.ranked_net.queue
    else {
        return;
    };
    if state.ranked_net.played != Some(*match_id) || seen.lobby == Some(*match_id) {
        return;
    }
    let lang = state.lobby.lang();
    if seen.player != Some(*match_id) {
        if finished && !summary.show(&state.ranked_net.queue, lang) {
            return;
        }
        seen.player = Some(*match_id);
        if let Some(player) = notice(*before, *after, Track::Player, *format, lang) {
            events.write(player);
        }
    }
    // A fast exit or late settlement still gets both notices in the lobby.
    // Refresh messages also have lobby-only consumers.
    if finished {
        return;
    }
    seen.lobby = Some(*match_id);
    refresh.write(crate::lobby::ranked_profile::RefreshOwn);
    if before != after || deck.before != deck.after {
        collection.write(RefreshInventory);
    }
    if let Some(deck) = notice(deck.before, deck.after, Track::Deck, *format, lang) {
        events.write(deck);
    }
    // The ladder is read again too, as its Reload does: the own summary
    // showed the game's new W/L and Elo while the own row of the ladder
    // beside it still showed the old ones (QA 07.12.2026).
    super::refresh(state.bypass_change_detection());
}

/// How a settled game went from this player's seat.
pub(super) fn verdict(outcome: api::Outcome, seat: u8) -> Verdict {
    match (outcome, seat) {
        (api::Outcome::FirstWins, 0) | (api::Outcome::SecondWins, 1) => Verdict::Won,
        (api::Outcome::Draw, _) => Verdict::Drawn,
        _ => Verdict::Lost,
    }
}

/// A game this client entered against an AI player counts, once, into the
/// signed-in account's record on this device ("Against AIs" on the own
/// profile), and a first win against that AI is marked on the result card.
pub(super) fn against_ai(
    mut state: ResMut<LobbyState>,
    mut settings: Option<ResMut<crate::settings::ClientSettings>>,
    mut seen: Local<Option<api::Id>>,
) {
    let QueueState::Finished {
        match_id,
        outcome,
        seat,
        opponent_ai: Some(badge),
        ..
    } = &state.ranked_net.queue
    else {
        return;
    };
    if state.ranked_net.played != Some(*match_id) || *seen == Some(*match_id) {
        return;
    }
    let (game, verdict, badge) = (*match_id, verdict(*outcome, *seat), badge.clone());
    *seen = Some(game);
    let Some(account) = state
        .central_handle()
        .and_then(|handle| handle.public_id)
        .map(|id| uuid::Uuid::from_bytes(id).to_string())
    else {
        return;
    };
    let Some(settings) = settings.as_mut() else {
        return;
    };
    let counted = settings
        .ranked_against_ai
        .of_mut(&account)
        .count(game, &badge, verdict);
    if counted == Counted::Again {
        return;
    }
    settings.save();
    if counted == Counted::FirstWin {
        let ui = &mut state.bypass_change_detection().ranked;
        ui.first_win = Some(game);
        ui.revision = ui.revision.wrapping_add(1);
    }
}

pub(super) fn notice(
    before: api::Rank,
    after: api::Rank,
    track: Track,
    format: Format,
    lang: Lang,
) -> Option<crate::rank_art::Promotion> {
    if before == after {
        return None;
    }
    let kind = match track {
        Track::Player => Phrase::ProfilePlayer,
        Track::Deck => Phrase::BuildPaneDeck,
    };
    Some(crate::rank_art::Promotion {
        before: badge(before, track)?,
        after: badge(after, track)?,
        label: format!("{} · {}", format_name(format, lang), kind.text(lang)),
        names: [rank_name(before, lang), rank_name(after, lang)],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_localized_titles_survive_player_and_deck_changes_in_either_direction() {
        let rank = |league, division| api::Rank {
            league,
            division: Some(division),
            champion_place: None,
        };
        let gold = rank(api::League::Gold, 1);
        for (track, label, other, title) in [
            (
                Track::Player,
                "Commander · Spieler",
                rank(api::League::Gold, 2),
                "Gold II",
            ),
            (
                Track::Deck,
                "Commander · Deck",
                rank(api::League::Platinum, 4),
                "Platin IV",
            ),
        ] {
            let forward = notice(gold, other, track, Format::Commander, Lang::De).unwrap();
            let reverse = notice(other, gold, track, Format::Commander, Lang::De).unwrap();
            assert_eq!(forward.label, label);
            assert_eq!(reverse.label, label);
            assert_eq!(forward.names, ["Gold I", title]);
            assert_eq!(reverse.names, [title, "Gold I"]);
            assert_eq!(forward.before, reverse.after);
            assert_eq!(forward.after, reverse.before);
        }
    }

    #[test]
    fn late_ratings_belong_to_one_result_and_the_deck_notice_waits_for_the_lobby() {
        use crate::{
            DuelPhase,
            hud::{UiFonts, Veil},
            rank_art::Promotion,
        };
        let id = uuid::Uuid::now_v7().into_bytes();
        let mut state = LobbyState::new();
        state.ranked_net.played = Some(id);
        let lang = state.lobby.lang();
        let mut app = App::new();
        app.insert_resource(state)
            .insert_resource(State::new(DuelPhase::Finished))
            .insert_resource(Veil { lit: 1.0 })
            .init_resource::<UiFonts>()
            .add_message::<Promotion>()
            .add_message::<crate::lobby::ranked_profile::RefreshOwn>()
            .add_message::<RefreshInventory>()
            .add_systems(Update, promotion);
        let slot = app.world_mut().spawn_empty().id();
        summary::reserve(
            &mut app.world_mut().commands(),
            slot,
            &UiFonts::default(),
            lang,
            id,
            0,
            Format::Standard,
        );
        app.world_mut().flush();
        let notices = |app: &mut App| {
            app.update();
            app.world_mut()
                .resource_mut::<Messages<Promotion>>()
                .drain()
                .map(|event| event.after)
                .collect::<Vec<_>>()
        };
        assert!(notices(&mut app).is_empty());
        let mut reply = super::against_ai_tests::finished(id, api::Outcome::Draw);
        let QueueState::Finished {
            before, deck, seat, ..
        } = &mut reply
        else {
            unreachable!()
        };
        before.division = Some(3);
        deck.before.division = Some(1);
        deck.delta = -3;
        *seat = 1;
        app.world_mut()
            .resource_mut::<LobbyState>()
            .ranked_net
            .queue = reply.clone();
        assert!(notices(&mut app).is_empty(), "other seat");
        let QueueState::Finished { after, seat, .. } = &mut reply else {
            unreachable!()
        };
        *seat = 0;
        let rank = *after;
        app.world_mut()
            .resource_mut::<LobbyState>()
            .ranked_net
            .queue = reply;
        assert_eq!(notices(&mut app), [badge(rank, Track::Player).unwrap()]);
        assert!(notices(&mut app).is_empty());
        for expected in [movement(1810, 12, lang), movement(1800, -3, lang)] {
            assert!(
                app.world_mut()
                    .query::<&Text>()
                    .iter(app.world())
                    .any(|t| t.0 == expected)
            );
        }
        app.insert_resource(State::new(DuelPhase::Closed));
        assert_eq!(notices(&mut app), [badge(rank, Track::Deck).unwrap()]);
        assert!(notices(&mut app).is_empty());
    }

    #[test]
    fn only_the_locally_played_finished_match_emits_each_promotion_once() {
        use crate::lobby::ranked_profile::RefreshOwn;
        use crate::rank_art::Promotion;
        let id = [4; 16];
        let rank = |league| api::Rank {
            league,
            division: None,
            champion_place: None,
        };
        let unranked = rank(api::League::Unranked);
        let paper = rank(api::League::Paper);
        let mut state = LobbyState::new();
        state.ranked_net.queue = api::QueueState::Finished {
            key: [2; 16],
            match_id: id,
            format: api::Format::Standard,
            outcome: api::Outcome::FirstWins,
            seat: 0,
            elo: 1410,
            delta: 10,
            before: unranked,
            after: paper,
            deck: api::DeckResult {
                before: unranked,
                after: paper,
                elo: 1395,
                delta: 8,
                placement_games: 10,
            },
            opponent_ai: None,
        };
        let mut app = App::new();
        app.insert_resource(state)
            .add_message::<Promotion>()
            .add_message::<RefreshOwn>()
            .add_message::<RefreshInventory>()
            .add_systems(Update, promotion);
        app.update();
        assert!(
            app.world()
                .resource::<Messages<RefreshInventory>>()
                .is_empty()
        );
        assert_eq!(
            app.world_mut()
                .resource_mut::<Messages<Promotion>>()
                .drain()
                .count(),
            0
        );
        assert!(
            !app.world().resource::<LobbyState>().ranked_net.board_busy,
            "a game this client did not play reads nothing again"
        );
        app.world_mut()
            .resource_mut::<LobbyState>()
            .ranked_net
            .played = Some(id);
        app.update();
        // QA 07.12.2026: the ladder is read again with the game's receipt,
        // or the own row stood at the old W/L and Elo beside the new
        // summary.
        assert!(
            app.world().resource::<LobbyState>().ranked_net.board_busy,
            "the ladder is asked again"
        );
        assert_eq!(
            app.world_mut()
                .resource_mut::<Messages<RefreshInventory>>()
                .drain()
                .count(),
            1
        );
        assert_eq!(
            app.world_mut()
                .resource_mut::<Messages<Promotion>>()
                .drain()
                .count(),
            2
        );
        app.update();
        assert!(
            app.world()
                .resource::<Messages<RefreshInventory>>()
                .is_empty()
        );
        assert_eq!(
            app.world_mut()
                .resource_mut::<Messages<Promotion>>()
                .drain()
                .count(),
            0
        );
    }
}

#[cfg(test)]
mod against_ai_tests {
    use super::*;
    use crate::lobby::central;
    use baylee_client_core::aiplayers::{AiBadge, AiKind, Tally};

    pub(super) fn finished(match_id: api::Id, outcome: api::Outcome) -> QueueState {
        let rank = api::Rank {
            league: api::League::Gold,
            division: Some(2),
            champion_place: None,
        };
        QueueState::Finished {
            key: [2; 16],
            match_id,
            format: api::Format::Standard,
            outcome,
            seat: 0,
            elo: 1810,
            delta: 12,
            before: rank,
            after: rank,
            deck: api::DeckResult {
                before: rank,
                after: rank,
                elo: 1800,
                delta: 10,
                placement_games: 10,
            },
            opponent_ai: Some(AiBadge {
                kind: AiKind::House,
                label: "Haus-KI · Expert".into(),
            }),
        }
    }

    /// A game this client entered against an AI counts once into the
    /// account's record here, and its first win is marked for the card; a
    /// game it did not enter counts nothing.
    #[test]
    fn a_game_against_an_ai_counts_once_and_marks_its_first_win() {
        let account = uuid::Uuid::now_v7();
        let mut state = LobbyState::new();
        central::enable(&mut state);
        let (mut handle, _jobs) = central::Handle::queued_for_test();
        handle.public_id = Some(*account.as_bytes());
        state.central.as_mut().unwrap().handle = Some(handle);
        let game = *uuid::Uuid::now_v7().as_bytes();
        state.ranked_net.queue = finished(game, api::Outcome::FirstWins);
        let mut app = App::new();
        app.insert_resource(state)
            .insert_resource(crate::settings::ClientSettings::default())
            .add_systems(Update, against_ai);
        app.update();
        let key = account.to_string();
        let counted = |app: &App| {
            app.world()
                .resource::<crate::settings::ClientSettings>()
                .ranked_against_ai
                .of(&key)
                .map(baylee_client_core::aiplayers::Record::by_kind)
        };
        assert_eq!(
            counted(&app),
            None,
            "a game not entered here counts nothing"
        );
        app.world_mut()
            .resource_mut::<LobbyState>()
            .ranked_net
            .played = Some(game);
        app.update();
        app.update();
        assert_eq!(
            counted(&app),
            Some(vec![(
                AiKind::House,
                Tally {
                    wins: 1,
                    losses: 0,
                    draws: 0
                }
            )]),
            "counted once however often the receipt is read"
        );
        assert_eq!(
            app.world().resource::<LobbyState>().ranked.first_win,
            Some(game)
        );
    }
}
