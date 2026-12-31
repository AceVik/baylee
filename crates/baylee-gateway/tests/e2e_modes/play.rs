use super::room::Game;
use crate::common;
use baylee_core::{ids::PlayerId, preset::FormatId, wire};
use baylee_engine::{
    choice::{Pending, PlayerAction},
    win::GameResult,
};
use baylee_protocol::v1::{self, Envelope, envelope::Msg};
use baylee_seat::{GameContext, HouseMind, TableMemory, memory::Heard};
use baylee_view::PlayerView;
use futures_util::StreamExt;
use std::time::Duration;

pub(super) async fn dial(port: u16, game: &Game) -> common::Socket {
    for _ in 0..common::WAIT_TRIES {
        let url = baylee_protocol::with_game_types(&common::seat_url(port, &game.id, &game.token));
        if let Ok((mut socket, _)) =
            tokio_tungstenite::connect_async_with_config(url, None, true).await
        {
            common::send(
                &mut socket,
                &Envelope {
                    msg: Some(Msg::SeatReady(v1::SeatReady {})),
                },
            )
            .await;
            return socket;
        }
        tokio::time::sleep(common::WAIT_STEP).await;
    }
    panic!("seat did not open for {}", game.id)
}

pub(super) fn answer(action: &PlayerAction) -> Envelope {
    Envelope {
        msg: Some(Msg::PlayerAction(v1::PlayerActionMsg {
            game_id: String::new(),
            seat_token: String::new(),
            action: wire::encode(action),
        })),
    }
}

pub(super) fn context(memory: &TableMemory) -> GameContext {
    let statics = memory.statics().unwrap();
    let view = memory.view().unwrap();
    let commander = view.seats.iter().any(|s| !s.commanders.is_empty());
    GameContext {
        game_id: statics.game_id.clone(),
        seat: statics.your_seat,
        seats: u8::try_from(statics.seats.len()).unwrap(),
        teams: statics.seats.iter().map(|s| s.team).collect(),
        format: if commander {
            FormatId::Commander
        } else {
            FormatId::Freeform
        },
        sides_in_play: view.table.is_some(),
        same_deck: memory.shared_deck().is_some(),
        deck: memory.shared_deck().cloned().unwrap_or_default(),
        decision_secs: statics.decision_secs,
    }
}

pub(super) async fn next(ws: &mut common::Socket, memory: &mut TableMemory) -> Heard {
    loop {
        let frame = tokio::time::timeout(Duration::from_secs(15), ws.next())
            .await
            .expect("seat stalled")
            .expect("seat closed")
            .unwrap();
        if !frame.is_binary() {
            continue;
        }
        let heard = memory.hear(&frame.into_data());
        match heard {
            Heard::Refused(why)
            | Heard::Lost(why)
            | Heard::Unreadable(why)
            | Heard::Incompatible(why) => panic!("seat: {why}"),
            _ => return heard,
        }
    }
}

pub(super) struct Played {
    pub frames: Vec<(u64, Vec<u8>)>,
    pub result: GameResult,
    pub shared: bool,
}

// Keep exactly the fields under test. Saving the log and battlefield
// again with every priority pass costs gigabytes at a large table.
pub(super) fn private_fields(view: &PlayerView) -> Vec<u8> {
    wire::encode(&(
        view.seat,
        view.table,
        view.my_role,
        &view.hand,
        &view.controlled_hands,
        &view.shared_hands,
        &view.looking_at,
        &view.library_tops,
    ))
}

pub(super) async fn finish(mut ws: common::Socket, case: super::cases::Case) -> Played {
    let mut memory = TableMemory::default();
    let mut frames = Vec::new();
    let mind = HouseMind::default();
    let mut chair = None;
    loop {
        match next(&mut ws, &mut memory).await {
            Heard::View => {
                if let Some(view) = memory.view() {
                    assert_eq!(view.seat, PlayerId::new(0));
                    frames.push((view.seq, private_fields(view)));
                }
            }
            Heard::Question { pending, note, .. } => {
                if let Pending::GameOver(result) = *pending {
                    assert_eq!(memory.gaps(), 0);
                    return Played {
                        frames,
                        result,
                        shared: memory.shared_deck().is_some(),
                    };
                }
                let context = chair.get_or_insert_with(|| {
                    let mut data = context(&memory);
                    if !case.kind.limited() && !data.same_deck {
                        data.deck = baylee_seat::deck::list_of(&super::room::host_list(case));
                    }
                    data
                });
                let action =
                    mind.answer_noted(context, memory.view().unwrap(), &pending, note.as_deref());
                common::send(&mut ws, &answer(&action)).await;
            }
            _ => {}
        }
    }
}
