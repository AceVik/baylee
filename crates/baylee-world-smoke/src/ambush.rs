//! The party enters sight together. No participant issues Challenge.
use super::{Local, Player, check_party, table};
use anyhow::{Context, Result, ensure};
use baylee_world_protocol::{Command, Disposition, Event, Notice, Point, Zone, rpg::Progress};
use futures_util::future::try_join_all;

const ROAD: Point = Point { x: 0, z: 25 };
const VERGE: Point = Point { x: -40, z: 25 };
const RUNNER: u16 = 19;

async fn solo(local: &Local, host: &mut Player) -> Result<()> {
    let life = host.view.me.current_life();
    let seat = host.seat().await?;
    ensure!(
        seat.number == 0 && seat.reinforcements.is_empty(),
        "expected a solo ambush"
    );
    host.until("ambush reservation", |v| {
        v.battling
            && v.arenas
                .iter()
                .any(|a| a.enemy == Some(RUNNER) && a.players == [v.me.id])
    })
    .await?;
    let entries = [i32::from(life)];
    let (end, ()) = tokio::try_join!(
        table::play(local, &seat, table::Encounter::Wild(&entries), true),
        host.wait("solo defeat", |_, event| matches!(
            event,
            Event::Notice(Notice::Defeat)
        )
        .then_some(())),
    )?;
    ensure!(end.outcome == Notice::Defeat, "ambush settlement mismatch");
    host.until("solo settlement", |s| {
        !s.battling && s.me.current_life() < life
    })
    .await?;
    host.walk(ROAD).await?;
    host.command(Command::TownPortal).await?;
    host.until("ambush retreat", |s| s.me.zone == Zone::Town && !s.paused)
        .await?;
    host.command(Command::Progress {
        slot: host.view.me.starter,
        change: Progress::Rest,
    })
    .await?;
    host.until("ambush recovery", |s| {
        s.me.current_life() == s.me.max_life()
    })
    .await?;
    host.command(Command::TownPortal).await?;
    host.until("regroup at the road", |s| {
        s.me.zone == Zone::Forest && s.me.at == ROAD && !s.paused
    })
    .await
}

pub(super) async fn visit(local: &Local, players: &mut [Player]) -> Result<()> {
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
    // metres of VERGE. Only the hero who draws aggro stops on contact.
    try_join_all(players.iter_mut().map(|p| p.command(Command::Move(VERGE)))).await?;
    try_join_all(
        players
            .iter_mut()
            .map(|p| p.until("automatic encounter", |v| v.proposal.is_some())),
    )
    .await?;
    let check = players[0].view.proposal.context("missing ready check")?;
    ensure!(check.enemy == RUNNER, "wrong patrol");
    let host = players
        .iter()
        .position(|p| p.view.me.id == check.initiator)
        .context("missing ambush initiator")?;
    for p in &*players {
        let npc = p
            .view
            .npcs
            .iter()
            .find(|npc| npc.id == RUNNER)
            .context("runner disappeared before consent")?;
        ensure!(
            p.view
                .proposal
                .is_some_and(|prompt| prompt.id == check.id && prompt.initiator == check.initiator)
                && p.view
                    .party
                    .iter()
                    .all(|member| member.ready == (member.id == check.initiator)),
            "party did not share the encounter"
        );
        ensure!(npc.at.x > -53, "runner never left its patrol");
    }
    try_join_all(
        players
            .iter_mut()
            .enumerate()
            .filter(|(index, _)| *index != host)
            .map(|(_, p)| async move {
                p.command(Command::Ready {
                    check: check.id,
                    accept: false,
                })
                .await?;
                p.until("declined ambush", |v| v.proposal.is_none() && !v.battling)
                    .await?;
                p.walk(ROAD).await
            }),
    )
    .await?;
    solo(local, &mut players[host]).await?;
    check_party(players).await?;
    try_join_all(players.iter_mut().map(|p| p.approach(9))).await?;
    println!("The Moss runner caught one hero. Everyone else declined and stayed in the world.");
    Ok(())
}
