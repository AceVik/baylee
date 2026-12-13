//! Exercise the built-in Sonnenhain campaign through the public guest,
//! world and game sockets of an explicitly selected local development stack.
//! Run with `cargo run -p baylee-realm --example world_smoke -- --port PORT`.
//! Creates two guest characters in the selected database. Use disposable data.
//! No server process is started or stopped by this example.
mod local;
mod player;
mod table;

use anyhow::{Context, Result, ensure};
use baylee_world_protocol::{Command, Notice, People, Point, Zone};
use clap::Parser;
use local::{Guest, Local};
use player::Player;
use std::time::Duration;
use tokio::{
    time::{interval, timeout},
    try_join,
};

/// Check a disposable local Adventure stack with two fresh guests.
#[derive(Parser)]
struct Args {
    /// Gateway port on 127.0.0.1.
    #[arg(long, value_parser = clap::value_parser!(u16).range(1..))]
    port: u16,
    /// Wait with one guest per region while the operator removes one of two workers.
    #[arg(long)]
    wait_for_failover: bool,
    /// End the run in the forest without opening a game.
    #[arg(long, conflicts_with = "concede")]
    exploration_only: bool,
    /// Both guests concede after the first turn starts to check loss settlement.
    #[arg(long)]
    concede: bool,
}

async fn meet(first: &mut Player, second: &mut Player, guest: &Guest<'_>) -> Result<()> {
    let (a, b) = (first.view.me.id, second.view.me.id);
    ensure!(a != b, "guests share the same character");
    try_join!(first.sees(b, true), second.sees(a, true))?;
    for (me, peer) in [(&first.view, &second.view), (&second.view, &first.view)] {
        ensure!(
            me.actors
                .iter()
                .any(|v| v.id == peer.me.id && v.appearance == peer.me.appearance),
            "remote character appearance mismatch"
        );
    }
    try_join!(first.talk(1), second.talk(1))?;
    try_join!(first.accept(1), second.accept(1))?;
    second.reject(Command::Travel, Notice::TooFar).await?;
    let shop = second
        .view
        .npcs
        .iter()
        .find(|npc| npc.id == 3)
        .context("missing merchant")?
        .at;
    try_join!(
        first.equip(),
        second.until("remote movement to shop", |v| {
            v.actors
                .iter()
                .any(|actor| actor.id == a && actor.at == shop)
        })
    )?;
    first.close().await?;
    second.sees(a, false).await?;
    first.reconnect(guest).await?;
    second.sees(a, true).await?;
    println!(
        "Two distinct characters met, accepted a quest and observed movement. Gear survived reconnect."
    );

    second.approach(3).await?;
    first.command(Command::Invite(b)).await?;
    second
        .until("invitation", |v| {
            v.invitation.as_ref().is_some_and(|m| m.id == a)
        })
        .await?;
    second
        .command(Command::Answer {
            leader: a,
            accept: true,
        })
        .await?;
    check_party(first, second).await
}

async fn check_party(first: &mut Player, second: &mut Player) -> Result<()> {
    let ids = [first.view.me.id, second.view.me.id];
    let together = |v: &baylee_world_protocol::Snapshot| {
        v.party.iter().map(|m| m.id).eq(ids) && v.party.iter().all(|m| m.zone == v.me.zone)
    };
    try_join!(
        first.until("leader roster", together),
        second.until("follower roster", together)
    )?;
    Ok(())
}

async fn at_gate(player: &mut Player) -> Result<()> {
    player.approach(2).await?;
    player.talk(2).await?;
    player.complete(1).await?;
    player.accept(2).await
}

async fn await_failover(local: &Local, first: &mut Player, second: &mut Player) -> Result<()> {
    ensure!(
        local.online_workers()? == 2,
        "need two workers before failover"
    );
    println!("Waiting up to 90s for one worker to leave. Run cargo dev stack fail-worker now.");
    let mut poll = interval(Duration::from_millis(500));
    timeout(Duration::from_secs(90), async {
        loop {
            tokio::select! {
                _ = poll.tick() => if local.online_workers()? == 1 { return Ok::<_, anyhow::Error>(()); },
                result = first.event() => { result?; },
                result = second.event() => { result?; },
            }
        }
    })
    .await
    .context("worker did not fail over")??;
    println!("One remaining worker reports a healthy realm.");
    Ok(())
}

async fn explore(
    local: &Local,
    first: &mut Player,
    second: &mut Player,
    failover: bool,
) -> Result<()> {
    try_join!(at_gate(first), at_gate(second))?;
    first.travel(Zone::Forest).await?;
    second.sees(first.view.me.id, false).await?;
    ensure!(
        !first.view.actors.iter().any(|a| a.id == second.view.me.id),
        "saw an avatar from another zone"
    );
    println!("Party earned the first quest reward. One member in each region.");
    if failover {
        await_failover(local, first, second).await?;
    }
    // New movement in both regions has to work with the current assignments.
    let gate = second.view.exit;
    try_join!(first.walk(Point { x: 0, z: 165 }), second.walk(gate))?;
    second.travel(Zone::Forest).await?;
    check_party(first, second).await?;
    let (a, b) = (first.view.me.id, second.view.me.id);
    try_join!(first.sees(b, true), second.sees(a, true))?;
    try_join!(first.approach(9), second.approach(9))?;
    println!("Both regions accepted movement and the party regrouped at the forest boss.");
    Ok(())
}

async fn claim(player: &mut Player) -> Result<()> {
    player.travel(Zone::Town).await?;
    player.approach(1).await?;
    player.talk(1).await?;
    player.complete(2).await?;
    ensure!(player.view.me.earned, "missing quest card");
    player.reject(Command::Complete(2), Notice::Objective).await
}

async fn encounter(
    local: &Local,
    first: &mut Player,
    second: &mut Player,
    concede: bool,
) -> Result<()> {
    second.reject(Command::Challenge(9), Notice::Party).await?;
    first.command(Command::Challenge(9)).await?;
    second
        .until("ready check", |v| v.proposal == Some(9))
        .await?;
    ensure!(
        second.view.party.iter().map(|m| m.ready).eq([true, false]),
        "unexpected ready state"
    );
    second.command(Command::Ready(true)).await?;
    let (a, b) = try_join!(first.seat(), second.seat())?;
    ensure!(
        a.game == b.game && a.token != b.token && (a.number, b.number) == (0, 1),
        "private seats do not match the party"
    );
    try_join!(
        first.until("leader reservation", |v| v.battling),
        second.until("follower reservation", |v| v.battling),
    )?;
    second.reject(Command::Travel, Notice::Busy).await?;
    println!("Party received distinct private grants for a shared table.");
    let (one, two, leader, follower) = try_join!(
        Box::pin(table::play(local, &a, concede)),
        Box::pin(table::play(local, &b, concede)),
        first.settlement(),
        second.settlement(),
    )?;
    ensure!(
        [two, leader, follower] == [one; 3],
        "disagreement between seat and world results"
    );
    ensure!(
        !concede || one == Notice::Defeat,
        "expected defeat on concession"
    );
    println!("Both seats and both world characters agree on {one:?}.");
    if one == Notice::Victory {
        try_join!(claim(first), claim(second))?;
        println!("Both players returned to town and claimed exactly one card reward.");
    }
    Ok(())
}

async fn run(args: &Args) -> Result<()> {
    let local = Local::new(args.port);
    let workers = local.online_workers()?;
    ensure!(
        workers > 0 && (!args.wait_for_failover || workers == 2),
        "unexpected world readiness or worker count"
    );
    let one = local.guest("Aster")?;
    let two = local.guest("Briar")?;
    let (mut first, mut second) = try_join!(
        Player::enter(&one, 0, People::Human),
        Player::enter(&two, 1, People::Catfolk),
    )?;
    meet(&mut first, &mut second, &one)
        .await
        .context("meeting in town")?;
    explore(&local, &mut first, &mut second, args.wait_for_failover)
        .await
        .context("crossing the gate")?;
    if !args.exploration_only {
        encounter(&local, &mut first, &mut second, args.concede)
            .await
            .context("forest encounter")?;
        first.close().await?;
        second.sees(first.view.me.id, false).await?;
        first.reconnect(&one).await.context("reloading rewards")?;
        ensure!(
            !first.view.battling && first.view.party.is_empty(),
            "stale reservation or party on reconnect"
        );
        println!("Settled character matched the durable record on reconnect.");
    }
    try_join!(first.close(), second.close())?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    timeout(Duration::from_secs(300), Box::pin(run(&Args::parse())))
        .await
        .context("Adventure smoke test timed out")??;
    println!("Adventure smoke test passed.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn requires_a_port_and_consistent_scenario() {
        assert!(Args::try_parse_from(["smoke", "--port", "12345", "--wait-for-failover"]).is_ok());
        assert!(Args::try_parse_from(["smoke"]).is_err());
        assert!(Args::try_parse_from(["smoke", "--port", "0"]).is_err());
        assert!(Args::try_parse_from(["smoke", "--port", "https://example.org"]).is_err());
        assert!(
            Args::try_parse_from([
                "smoke",
                "--port",
                "12345",
                "--exploration-only",
                "--concede"
            ])
            .is_err()
        );
    }
}
