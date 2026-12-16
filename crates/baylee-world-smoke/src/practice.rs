//! Check consent and both private world projections through the live relay.
use crate::{Local, Player, table};
use anyhow::{Result, bail, ensure};
use baylee_world_protocol::{Command, Event, Notice, Zone};
use futures_util::future::try_join_all;
use tokio::try_join;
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

async fn pair(local: &Local, a: &mut Player, b: &mut Player) -> Result<()> {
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
    println!(
        "Practice duel declined, then accepted in reverse. Both characters returned unchanged."
    );
    Ok(())
}

pub(super) async fn check(local: &Local, players: &mut [Player]) -> Result<()> {
    let [a, b, others @ ..] = players else {
        bail!("practice requires two characters")
    };
    if others.is_empty() {
        return pair(local, a, b).await;
    }
    tokio::select! {
        result = pair(local, a, b) => result,
        result = try_join_all(others.iter_mut().map(Player::keep_alive)) => {
            result?;
            bail!("unexpected spectator completion")
        }
    }
}
