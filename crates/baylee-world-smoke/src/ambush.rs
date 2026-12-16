//! The party enters sight together. No participant issues Challenge.
use super::{Player, check_party};
use anyhow::{Context, Result, ensure};
use baylee_world_protocol::{Command, Disposition, Point};
use futures_util::future::try_join_all;

const ROAD: Point = Point { x: 0, z: 25 };
const VERGE: Point = Point { x: -40, z: 25 };
const RUNNER: u16 = 19;

pub(super) async fn visit(players: &mut [Player]) -> Result<()> {
    try_join_all(players.iter_mut().map(|p| p.walk(ROAD))).await?;
    check_party(players).await?;
    for p in &*players {
        ensure!(
            p.view.proposal.is_none(),
            "neutral enemy started an encounter"
        );
        ensure!(
            p.view
                .npcs
                .iter()
                .any(|npc| npc.id == RUNNER && npc.disposition == Disposition::Aggressive),
            "missing aggressive patrol"
        );
    }
    // At its furthest authored waypoint the runner is still within four
    // metres of VERGE. Contact can stop the party before they reach it.
    try_join_all(players.iter_mut().map(|p| p.command(Command::Move(VERGE)))).await?;
    try_join_all(
        players
            .iter_mut()
            .map(|p| p.until("automatic encounter", |v| v.proposal.is_some())),
    )
    .await?;
    let check = players[0].view.proposal.context("missing ready check")?;
    ensure!(check.enemy == RUNNER, "wrong patrol");
    for p in &*players {
        let npc = p
            .view
            .npcs
            .iter()
            .find(|npc| npc.id == RUNNER)
            .context("runner disappeared before consent")?;
        ensure!(
            p.view.proposal == Some(check) && p.view.can_reach(npc.at),
            "party did not share the encounter"
        );
        ensure!(npc.at.x > -53, "runner never left its patrol");
    }
    players[1]
        .command(Command::Ready {
            check: check.id,
            accept: false,
        })
        .await?;
    try_join_all(
        players
            .iter_mut()
            .map(|p| p.until("declined ambush", |v| v.proposal.is_none() && !v.battling)),
    )
    .await?;
    try_join_all(players.iter_mut().map(|p| p.walk(ROAD))).await?;
    try_join_all(players.iter_mut().map(|p| p.approach(9))).await?;
    println!("The Moss runner pursued the party and triggered one shared ready check.");
    Ok(())
}
