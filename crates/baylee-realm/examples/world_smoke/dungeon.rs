//! A party can cross on foot, talk to inhabitants on the far side of the
//! maze and initiate a challenge without starting a second table.
use super::{Player, check_party};
use anyhow::{Context, Result, ensure};
use baylee_world_protocol::{Command, Notice, Zone};
use futures_util::future::try_join_all;

async fn descend(player: &mut Player) -> Result<()> {
    let edge = player
        .view
        .exits
        .iter()
        .find(|g| g.to == Zone::Dungeon)
        .context("no northern trail")?
        .edge;
    player.command(Command::Move(edge)).await?;
    player
        .until("walking into the Echo Vault", |s| {
            s.me.zone == Zone::Dungeon && !s.paused
        })
        .await?;
    ensure!(
        player.view.valid()
            && player.view.me.at == player.view.exit
            && player.view.quest_zone == Some(Zone::Forest),
        "incorrect landing or quest state"
    );
    ensure!(
        [21, 22, 23, 24]
            .iter()
            .all(|id| player.view.npcs.iter().any(|n| n.id == *id)),
        "missing patrol or boss"
    );
    for guide in [20, 25, 26] {
        player.approach(guide).await?;
        player.talk(guide).await?;
    }
    player.approach(24).await
}

async fn return_to_forest(player: &mut Player) -> Result<()> {
    player.travel(Zone::Forest).await?;
    ensure!(
        player
            .view
            .exits
            .iter()
            .any(|gate| gate.to == Zone::Dungeon && gate.at == player.view.me.at),
        "returned at wrong end of Whisperwood"
    );
    player.approach(9).await
}

pub(super) async fn visit(players: &mut [Player]) -> Result<()> {
    try_join_all(players.iter_mut().map(descend)).await?;
    check_party(players).await?;
    players[0].reject(Command::Travel, Notice::TooFar).await?;
    players[0].command(Command::Challenge(24)).await?;
    try_join_all(players.iter_mut().map(|p| {
        p.until("Bellkeeper proposal", |s| {
            s.proposal.is_some_and(|check| check.enemy == 24)
        })
    }))
    .await?;
    let check = players[1].view.proposal.context("missing proposal")?.id;
    players[1]
        .command(Command::Ready {
            check,
            accept: false,
        })
        .await?;
    try_join_all(players.iter_mut().map(|p| {
        p.until("cancelled challenge", |s| {
            s.proposal.is_none() && !s.battling
        })
    }))
    .await?;
    try_join_all(players.iter_mut().map(return_to_forest)).await?;
    check_party(players).await?;
    println!(
        "Party crossed into the Echo Vault, reached the Bellkeeper and returned to the northern trail."
    );
    Ok(())
}
