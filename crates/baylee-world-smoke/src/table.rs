//! Run one regular gateway seat per guest. The policy sees its own socket
//! only, exactly as a networked house seat would. No host or engine hooks.
use crate::local::{Local, Socket};
use anyhow::{Context, Result, anyhow, bail, ensure};
use baylee_ai::{AIProfile, HeuristicAgent, noted::answer_as_seated, policy_seed};
use baylee_cards_pool as _;
use baylee_core::wire;
use baylee_engine::{
    choice::{Pending, PlayerAction},
    engine::DecisionNote,
    win::Victor,
};
use baylee_protocol::v1::{self, Envelope, envelope::Msg};
use baylee_view::{GameStatic, PlayerView, ViewReader};
use baylee_world_protocol::{Notice, Rival};
use futures_util::{SinkExt, StreamExt};
use prost::Message as _;
use tokio_tungstenite::tungstenite::Message;

// The built-in forest boss (NPC 9) fields a tier-two team. Each guest
// brings the life recorded in their own reserved world snapshot.
const BOSS_LIFE: i32 = 13;

#[derive(Clone, Copy)]
pub(super) enum Encounter<'a> {
    Boss(&'a [u8]),
    Wild(&'a [i32]),
    Practice([u8; 2]),
}

fn opening_life(entries: &[u8]) -> Vec<i32> {
    let allies = entries.iter().copied().map(i32::from);
    allies.chain([BOSS_LIFE]).collect()
}

fn check_opening(view: &PlayerView, seat: &Seat, encounter: Encounter<'_>) -> Result<()> {
    let number = seat.number;
    ensure!(view.seat.get() == number, "seat received a foreign view");
    ensure!(
        view.seats
            .iter()
            .all(|s| s.commanders.len() == 1
                && s.hand_count.checked_add(s.library_count) == Some(39)),
        "expected one commander and 39 other cards per starter"
    );
    let life: Vec<_> = view.seats.iter().map(|s| s.life).collect();
    let (size, expected) = match encounter {
        Encounter::Boss(entries) => {
            let mut values = opening_life(entries);
            for rival in &seat.reinforcements {
                values.push(match rival.name.en.as_str() {
                    "Thorn keeper" | "Moss runner" => 8,
                    "Shadow scout" => 5,
                    _ => bail!("unexpected forest escort"),
                });
            }
            (entries.len(), values)
        }
        Encounter::Wild(entries) => {
            ensure!(
                life.starts_with(entries)
                    && life.len() == entries.len() + 1 + seat.reinforcements.len(),
                "wrong ambush roster"
            );
            return Ok(());
        }
        Encounter::Practice(entries) => (1, entries.map(i32::from).to_vec()),
    };
    ensure!(
        life == expected,
        "seat {number} got opening life {life:?}, expected {expected:?}"
    );
    let foes = expected.len() - size;
    println!("Seat {number} joined the {size}v{foes} table, opening life {life:?}");
    Ok(())
}

pub(super) struct Seat {
    pub reinforcements: Vec<Rival>,
    pub game: String,
    pub token: String,
    pub number: u8,
    pub rival: Rival,
}

pub(super) fn check_grants(seats: &[Seat]) -> Result<()> {
    let first = seats.first().context("missing private seats")?;
    for (i, seat) in seats.iter().enumerate() {
        ensure!(
            seat.game == first.game
                && seat.reinforcements == first.reinforcements
                && seat.rival == first.rival
                && usize::from(seat.number) == i
                && seats[..i].iter().all(|other| other.token != seat.token),
            "private seats do not match the party"
        );
    }
    Ok(())
}

async fn send(socket: &mut Socket, msg: Msg) -> Result<()> {
    socket
        .send(Message::Binary(
            Envelope { msg: Some(msg) }.encode_to_vec().into(),
        ))
        .await
        .map_err(|_| anyhow!("could not send a table message"))
}

fn result(winner: Option<Victor>) -> Result<Notice> {
    match winner {
        None => Ok(Notice::Draw),
        Some(Victor::Team(0)) => Ok(Notice::Victory),
        Some(Victor::Team(1)) => Ok(Notice::Defeat),
        _ => bail!("expected a result between two teams"),
    }
}

fn agent_for(seat: &Seat, statics: &[u8], encounter: Encounter<'_>) -> Result<HeuristicAgent> {
    let roster: GameStatic = wire::decode(statics)?;
    ensure!(
        roster.view_version == baylee_view::VIEW_VERSION,
        "incompatible projection"
    );
    ensure!(
        roster.game_id == seat.game && roster.your_seat.get() == seat.number,
        "wrong private seat"
    );
    let (size, house) = match encounter {
        Encounter::Boss(entries) => (entries.len(), true),
        Encounter::Wild(entries) => (entries.len(), true),
        Encounter::Practice(_) => (1, false),
    };
    ensure!(
        roster.seats.len() == size + 1 + seat.reinforcements.len()
            && roster
                .seats
                .iter()
                .enumerate()
                .all(|(i, identity)| identity.team == Some(u8::from(i >= size))
                    && identity.is_ai == (house && i >= size)),
        "unexpected human, house or team assignment"
    );
    ensure!(
        !house
            || roster
                .seats
                .iter()
                .skip(size)
                .zip(std::iter::once(&seat.rival).chain(&seat.reinforcements))
                .all(|(foe, rival)| foe.display_name == rival.name.en),
        "host did not label the opposing seats with the challenged NPC"
    );
    Ok(HeuristicAgent::new(AIProfile::SHARP)
        .with_teams(roster.seats.iter().map(|s| s.team).collect())
        .with_seed(policy_seed(&seat.game, seat.number)))
}

fn answer(
    player: &HeuristicAgent,
    views: &ViewReader,
    q: &v1::ChoiceRequest,
    pending: &Pending,
    concede: bool,
) -> Result<PlayerAction> {
    let view = views.view().context("missing seat projection")?;
    if concede && view.turn > 0 && !matches!(pending, Pending::Mulligan { .. }) {
        return Ok(PlayerAction::Concede);
    }
    let note = (!q.context.is_empty())
        .then(|| DecisionNote::from_wire(&q.context).context("a note that does not read"))
        .transpose()?;
    Ok(answer_as_seated(
        player,
        view.clone(),
        pending,
        note.as_ref(),
        None,
    ))
}

// The game record must not mislabel these automated seats as human decisions.
fn declaration(concede: bool) -> Msg {
    use v1::seat_mind::Kind;
    Msg::SeatMind(if concede {
        v1::SeatMind {
            kind: Kind::Scripted.into(),
            ..Default::default()
        }
    } else {
        v1::SeatMind {
            kind: Kind::House.into(),
            level: "sharp".to_owned(),
            ..Default::default()
        }
    })
}

pub(super) struct Terminal {
    pub outcome: Notice,
    pub life: i32,
    pub eliminated: bool,
}

fn terminal(reader: &ViewReader, number: u8, outcome: Notice) -> Result<Terminal> {
    let own = reader
        .view()
        .and_then(|v| v.seats.iter().find(|s| s.player.get() == number))
        .context("missing terminal seat")?;
    let eliminated = own.loss.is_some();
    Ok(Terminal {
        outcome,
        life: if eliminated { 0 } else { own.life },
        eliminated,
    })
}

/// Verify both halves of the grant and the public terminal outcome.
pub(super) async fn play(
    local: &Local,
    seat: &Seat,
    encounter: Encounter<'_>,
    concede: bool,
) -> Result<Terminal> {
    let mut socket = local.table(&seat.game, &seat.token).await?;
    let mut reader = ViewReader::default();
    let mut agent = None;
    let mut actions = 0_u64;
    let mut decision = None;
    let mut receipt = None;
    while let Some(frame) = socket.next().await {
        let data = match frame.map_err(|_| anyhow!("table connection lost"))? {
            Message::Binary(data) => data,
            Message::Close(_) => break,
            Message::Ping(_) | Message::Pong(_) => continue,
            _ => bail!("non-binary table frame"),
        };
        match Envelope::decode(data)?.msg {
            Some(Msg::HelloAck(_)) => bail!("incompatible table protocol"),
            Some(Msg::GameStatic(msg)) if agent.is_none() => {
                agent = Some(agent_for(seat, &msg.statics, encounter)?);
                send(&mut socket, declaration(concede)).await?;
                send(&mut socket, Msg::SeatReady(v1::SeatReady {})).await?;
            }
            Some(Msg::StateDelta(delta)) => {
                let opening = reader.view().is_none();
                if let Some(view) = reader.read(&delta.view_frame)?
                    && opening
                {
                    check_opening(view, seat, encounter)?;
                }
            }
            Some(Msg::ChoiceRequest(question)) => {
                let pending: Pending = wire::decode(&question.pending)?;
                if let Pending::GameOver(done) = pending {
                    ensure!(
                        actions > 0 && receipt.is_none(),
                        "unconfirmed player action"
                    );
                    println!("Seat {} saw the end after {actions} actions", seat.number);
                    return terminal(&reader, seat.number, result(done.winner)?);
                }
                // During simultaneous decisions the other guest can change
                // the view while this seat still owes the same answer.
                if decision.is_some() && decision == question.decision_id {
                    continue;
                }
                let player = agent.as_ref().context("missing roster")?;
                let input = answer(player, &reader, &question, &pending, concede)?;
                actions += 1;
                ensure!(actions <= 4096, "action budget exhausted");
                let action = wire::encode(&input);
                decision = question.decision_id;
                let msg = if let Some(decision_id) = decision {
                    ensure!(receipt.is_none(), "next question preceded its receipt");
                    receipt = Some(actions);
                    Msg::GuardedAction(v1::GuardedAction {
                        decision_id,
                        request_id: actions,
                        action,
                    })
                } else {
                    Msg::PlayerAction(v1::PlayerActionMsg {
                        action,
                        ..Default::default()
                    })
                };
                send(&mut socket, msg).await?;
            }
            Some(Msg::ActionReceipt(r)) => {
                ensure!(
                    receipt.take() == Some(r.request_id)
                        && r.status() == v1::ActionStatus::Accepted,
                    "engine refused action {} ({:?})",
                    r.request_id,
                    r.status()
                );
            }
            Some(Msg::Error(e)) => bail!("table error code {}", e.code),
            Some(Msg::GameClosed(_)) => bail!("technical closure"),
            _ => {}
        }
    }
    bail!("seat {} closed before the result", seat.number)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_forest_boss_faces_the_reserved_life_of_each_guest() {
        assert_eq!(opening_life(&[5, 6]), [5, 6, 13]);
        assert_eq!(opening_life(&[3, 6, 5, 4]), [3, 6, 5, 4, 13]);
    }

    #[test]
    fn grants_are_private_and_ordered_for_one_game() {
        let mut seats: Vec<_> = (0..4)
            .map(|number| Seat {
                reinforcements: vec![],
                number,
                game: "same".to_owned(),
                token: format!("mock-{number}"),
                rival: Rival {
                    zone: baylee_world_protocol::Zone::Forest,
                    name: baylee_world_protocol::Words {
                        de: "Wächter".into(),
                        en: "Keeper".into(),
                    },
                },
            })
            .collect();
        assert!(check_grants(&seats).is_ok());
        seats[3].rival.zone = baylee_world_protocol::Zone::Dungeon;
        assert!(check_grants(&seats).is_err());
        seats[3].rival.zone = baylee_world_protocol::Zone::Forest;
        seats[3].token = seats[1].token.clone();
        assert!(check_grants(&seats).is_err());
        seats.pop();
        seats[2].number = 1;
        assert!(check_grants(&seats).is_err());
        seats.pop();
        seats[1].game = "different".to_owned();
        assert!(check_grants(&seats).is_err());
    }

    #[test]
    fn only_a_team_or_a_draw_settles_this_encounter() {
        assert_eq!(result(Some(Victor::Team(0))).unwrap(), Notice::Victory);
        assert_eq!(result(Some(Victor::Team(1))).unwrap(), Notice::Defeat);
        assert_eq!(result(None).unwrap(), Notice::Draw);
        assert!(result(Some(Victor::Team(2))).is_err());
        assert!(result(Some(Victor::Player(baylee_core::ids::PlayerId::new(0)))).is_err());
    }
}
