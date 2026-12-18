//! Check consent and both private world projections through the live relay.
use crate::{
    Local, Player,
    local::{Guest, Socket},
    table,
};
use anyhow::{Context, Result, anyhow, bail, ensure};
use baylee_protocol::v1::{Envelope, envelope::Msg};
use baylee_view::{GameStatic, ViewFrame};
use baylee_world_protocol::{Command, Event, Notice, Zone};
use futures_util::{StreamExt, future::try_join_all};
use prost::Message as _;
use std::time::Duration;
use tokio::{time::timeout, try_join};
use tokio_tungstenite::tungstenite::Message;
use uuid::Uuid;

async fn notice(player: &mut Player, expected: Notice) -> Result<()> {
    player
        .wait("practice notice", |_, event| {
            matches!(event, Event::Notice(n) if n == expected).then_some(())
        })
        .await
}

async fn offer(from: &mut Player, guest: &mut Player, accept: bool) -> Result<()> {
    let challenger = from.view.me.id;
    from.command(Command::ChallengePlayer(guest.view.me.id))
        .await?;
    notice(from, Notice::DuelSent).await?;
    let invite = guest
        .wait("practice offer", |_, event| match event {
            Event::DuelInvitation(Some(offer)) => Some(offer),
            _ => None,
        })
        .await?;
    ensure!(
        invite.challenger.id == challenger && invite.challenger.name == from.view.me.name,
        "wrong challenger"
    );
    let answer = |invitation| Command::AnswerDuel {
        challenger,
        invitation,
        accept,
    };
    guest
        .reject(answer(Uuid::now_v7()), Notice::Unavailable)
        .await?;
    guest.command(answer(invite.id)).await?;
    guest
        .wait("practice offer closed", |_, event| {
            matches!(event, Event::DuelInvitation(None)).then_some(())
        })
        .await?;
    if !accept {
        notice(from, Notice::DuelDeclined).await?;
        guest.reject(answer(invite.id), Notice::Unavailable).await?;
    }
    Ok(())
}

async fn settled(player: &mut Player, expected: Notice) -> Result<()> {
    let mut before = player.view.me.clone();
    notice(player, expected).await?;
    player
        .until("return from practice", |s| {
            !s.battling && s.me.revision > before.revision
        })
        .await?;
    before.revision += 1;
    ensure!(
        player.view.me == before,
        "practice altered character progress"
    );
    Ok(())
}

async fn opening(socket: &mut Socket, game: &str) -> Result<()> {
    let mut roster = false;
    let mut board = false;
    while let Some(frame) = socket.next().await {
        let bytes = match frame.map_err(|_| anyhow!("watch socket failed"))? {
            Message::Binary(bytes) => bytes,
            Message::Ping(_) | Message::Pong(_) => continue,
            Message::Close(_) => break,
            _ => bail!("expected a binary watch frame"),
        };
        match Envelope::decode(bytes)?.msg {
            Some(Msg::GameStatic(msg)) => {
                let info: GameStatic = baylee_core::wire::decode(&msg.statics)?;
                ensure!(
                    info.game_id == game && info.seats.len() == 2,
                    "wrong public table"
                );
                roster = true;
            }
            Some(Msg::StateDelta(delta)) => {
                let view = ViewFrame::whole(&delta.view_frame).context("missing public view")?;
                ensure!(
                    roster
                        && view.seats.len() == 2
                        && view.hand.is_empty()
                        && view.looking_at.is_empty()
                        && view.shared_hands.is_empty(),
                    "observer received an incomplete or private opening"
                );
                board = true;
            }
            Some(Msg::Spectators(count)) => ensure!(count.count > 0, "observer was not counted"),
            Some(Msg::Curtain(_)) if board => return Ok(()),
            _ => bail!("unexpected message on the public watch socket"),
        }
    }
    bail!("watch socket closed before the public opening")
}

async fn spectate(
    viewer: &mut Player,
    login: &Guest<'_>,
    seats: [Uuid; 2],
    expected: &str,
) -> Result<()> {
    viewer
        .until("public practice arena", |s| {
            !s.battling
                && s.arenas
                    .iter()
                    .any(|a| a.enemy.is_none() && a.players == seats)
        })
        .await?;
    viewer
        .reject(Command::Watch(viewer.view.me.id), Notice::WatchUnavailable)
        .await?;
    viewer.command(Command::Watch(seats[1])).await?;
    let game = viewer
        .wait("spectator authorization", |_, event| match event {
            Event::Watch { game } => Some(game),
            _ => None,
        })
        .await?;
    ensure!(game == expected, "spectator directed to a different match");
    // The engine sends the spectator a complete snapshot before either
    // player takes their seat. No spectator action is needed to start.
    let mut socket = login.watch(&game).await?;
    timeout(Duration::from_secs(25), opening(&mut socket, &game)).await??;
    socket
        .close(None)
        .await
        .map_err(|_| anyhow!("could not close watch socket"))?;
    Ok(())
}

async fn pair(
    local: &Local,
    a: &mut Player,
    b: &mut Player,
    mut witness: Option<(&mut Player, &Guest<'_>)>,
) -> Result<()> {
    offer(b, a, false).await?;
    offer(a, b, true).await?;
    let (left, right) = try_join!(a.seat(), b.seat())?;
    try_join!(
        a.until("challenger reserved", |s| s.battling),
        b.until("opponent reserved", |s| s.battling),
    )?;
    b.reject(Command::Travel, Notice::Busy).await?;
    ensure!(
        (left.number, right.number) == (0, 1)
            && left.game == right.game
            && left.token != right.token
            && left.rival.zone == Zone::Town
            && right.rival.zone == Zone::Town
            && left.rival.name.de == b.view.me.name
            && right.rival.name.de == a.view.me.name,
        "practice grants do not match the two players"
    );
    let seats = [a.view.me.id, b.view.me.id];
    if let Some((viewer, login)) = &mut witness {
        spectate(viewer, login, seats, &left.game).await?;
    }
    let encounter =
        table::Encounter::Practice([a.view.me.current_life(), b.view.me.current_life()]);
    let (a_end, b_end, (), ()) = try_join!(
        table::play(local, &left, encounter, true),
        table::play(local, &right, encounter, false),
        settled(a, Notice::DuelLost),
        settled(b, Notice::DuelWon),
    )?;
    ensure!(
        a_end.outcome == Notice::Defeat && b_end.outcome == a_end.outcome,
        "engine did not confirm the challenger's concession"
    );
    if let Some((viewer, _)) = witness {
        viewer
            .until("practice arena removed", |s| {
                s.arenas
                    .iter()
                    .all(|arena| !arena.players.contains(&seats[0]))
            })
            .await?;
        viewer
            .reject(Command::Watch(seats[0]), Notice::WatchUnavailable)
            .await?;
        println!("Third guest verified the public table and the end of spectator access.");
    }
    println!(
        "Practice duel declined, then accepted in reverse. Both characters returned unchanged."
    );
    Ok(())
}

pub(super) async fn check(
    local: &Local,
    players: &mut [Player],
    guests: &[Guest<'_>],
) -> Result<()> {
    let [a, b, others @ ..] = players else {
        bail!("practice requires two characters")
    };
    ensure!(guests.len() == others.len() + 2, "missing guest login");
    let (viewer, rest) = others.split_at_mut(others.len().min(1));
    let duel = Box::pin(pair(local, a, b, viewer.first_mut().zip(guests.get(2))));
    if rest.is_empty() {
        return duel.await;
    }
    tokio::select! {
        result = duel => result,
        result = try_join_all(rest.iter_mut().map(Player::keep_alive)) => {
            result?;
            bail!("unexpected spectator completion")
        }
    }
}
