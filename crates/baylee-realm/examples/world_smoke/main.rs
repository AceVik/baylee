//! Exercise the built-in Sonnenhain campaign through the public guest,
//! world and game sockets of an explicitly selected local development stack.
//! Run with `cargo run -p baylee-realm --example world_smoke -- --port PORT`.
//! Add `--players 4 --trade --chat` to exercise a full party, gear and chat.
//! Add `--dungeon` to cross the forest on foot and reach the Bellkeeper.
//! Creates guest characters in the selected database. Use disposable data.
//! No server process is started or stopped by this example.
mod dungeon;
mod local;
mod player;
mod table;
mod town;

use anyhow::{Context, Result, ensure};
use baylee_world_protocol::{ChatChannel, Command, Notice, People, Point, Zone};
use clap::Parser;
use futures_util::future::try_join_all;
use local::Local;
use player::Player;
use std::time::Duration;
use tokio::{
    time::{interval, timeout},
    try_join,
};

/// Check a disposable local Adventure stack with fresh guests.
#[derive(Parser)]
struct Args {
    /// Gateway port on 127.0.0.1.
    #[arg(long, value_parser = clap::value_parser!(u16).range(1..))]
    port: u16,
    /// Number of guest seats. The opposing team has the same size.
    #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u8).range(2..=4))]
    players: u8,
    /// Exchange gear between two members before leaving town.
    #[arg(long)]
    trade: bool,
    /// Check chat delivery across the region boundary with social features enabled.
    #[arg(long)]
    chat: bool,
    /// Wait with guests in each region while the operator removes one of two workers.
    #[arg(long)]
    wait_for_failover: bool,
    #[command(flatten)]
    table: TableArgs,
}

#[derive(clap::Args)]
struct TableArgs {
    /// Explore the Echo Vault and check the boss challenge before returning to the forest.
    #[arg(long)]
    dungeon: bool,
    /// End the run in the forest without opening a game.
    #[arg(long, conflicts_with = "concede")]
    exploration_only: bool,
    /// All guests concede after the first turn starts to check loss settlement.
    #[arg(long)]
    concede: bool,
}

async fn check_party(players: &mut [Player]) -> Result<()> {
    let ids: Vec<_> = players.iter().map(|p| p.view.me.id).collect();
    try_join_all(players.iter_mut().map(|p| {
        p.until("party regrouping", |v| {
            v.party.iter().map(|m| m.id).eq(ids.iter().copied())
                && v.party
                    .iter()
                    .all(|m| m.zone == v.me.zone && v.actors.iter().any(|a| a.id == m.id))
        })
    }))
    .await?;
    Ok(())
}

async fn at_gate(player: &mut Player) -> Result<()> {
    player.approach(2).await?;
    player.talk(2).await?;
    player.complete(1).await?;
    player.accept(2).await
}

async fn await_failover(local: &Local, players: &mut [Player]) -> Result<()> {
    ensure!(
        local.online_workers()? == 2,
        "need two workers before failover"
    );
    println!("Waiting up to 90s for one worker to leave. Run cargo dev stack fail-worker now.");
    let poll = async {
        let mut tick = interval(Duration::from_millis(500));
        loop {
            tick.tick().await;
            if local.online_workers()? == 1 {
                return Ok::<_, anyhow::Error>(());
            }
        }
    };
    // Drive pongs and consume the realm's recovery snapshots while waiting.
    tokio::select! {
        result = timeout(Duration::from_secs(90), poll) => result.context("worker did not fail over")??,
        result = try_join_all(players.iter_mut().map(Player::keep_alive)) => { result?; },
    }
    println!("One remaining worker reports a healthy realm.");
    Ok(())
}

async fn explore(local: &Local, players: &mut [Player], args: &Args) -> Result<()> {
    try_join_all(players.iter_mut().map(at_gate)).await?;
    let (leader, others) = players.split_first_mut().context("missing leader")?;
    leader.travel(Zone::Forest).await?;
    try_join_all(others.iter_mut().map(|p| p.sees(leader.view.me.id, false))).await?;
    ensure!(
        others
            .iter()
            .all(|p| !leader.view.actors.iter().any(|a| a.id == p.view.me.id)),
        "saw an avatar from another zone"
    );
    println!("Party earned the first quest reward. Both regions now occupied.");
    if args.chat {
        cross_zone_chat(leader, others).await?;
    }
    if args.wait_for_failover {
        await_failover(local, players).await?;
    }

    // New movement in both regions has to work with the current assignments.
    let (leader, others) = players.split_first_mut().context("missing leader")?;
    try_join!(
        leader.walk(Point { x: 0, z: 165 }),
        try_join_all(others.iter_mut().map(|p| p.walk(p.view.exit)))
    )?;
    try_join_all(others.iter_mut().map(|p| p.travel(Zone::Forest))).await?;
    check_party(players).await?;
    try_join_all(players.iter_mut().map(|p| p.approach(9))).await?;
    println!("Both regions accepted movement and the party regrouped at the forest boss.");
    Ok(())
}

/// Wait for the first message in each recipient's queue. The second send
/// follows confirmation of the first, so a leaked local message would be
/// visible before the expected party message without a timing assumption.
async fn cross_zone_chat(leader: &mut Player, others: &mut [Player]) -> Result<()> {
    let id = leader.view.me.id;
    for (channel, line) in [
        (ChatChannel::Zone, "Who else is in Whisperwood?"),
        (ChatChannel::Party, "We meet at the gate."),
    ] {
        leader
            .command(Command::Chat {
                channel,
                text: line.into(),
            })
            .await?;
        leader.expect_chat(id, channel, line).await?;
        if channel == ChatChannel::Party {
            try_join_all(others.iter_mut().map(|p| p.expect_chat(id, channel, line))).await?;
        }
    }
    println!("Only the party message crossed the gate.");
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

async fn encounter(local: &Local, players: &mut [Player], concede: bool) -> Result<()> {
    let size = players.len();
    players[1]
        .reject(Command::Challenge(9), Notice::Party)
        .await?;
    players[0].command(Command::Challenge(9)).await?;
    try_join_all(players.iter_mut().map(|p| {
        p.until("ready check", |v| {
            v.proposal.is_some_and(|check| check.enemy == 9)
        })
    }))
    .await?;
    ensure!(
        players.iter().all(|p| p
            .view
            .party
            .iter()
            .map(|m| m.ready)
            .eq((0..size).map(|i| i == 0))),
        "unexpected ready state"
    );
    let check = players[0].view.proposal.context("missing ready check")?.id;
    ensure!(
        players
            .iter()
            .all(|p| p.view.proposal.is_some_and(|c| c.id == check)),
        "ready check mismatch"
    );
    try_join_all(players[1..].iter_mut().map(|p| {
        p.command(Command::Ready {
            check,
            accept: true,
        })
    }))
    .await?;
    let seats = try_join_all(players.iter_mut().map(Player::seat)).await?;
    table::check_grants(&seats)?;
    try_join_all(
        players
            .iter_mut()
            .map(|p| p.until("reservation", |v| v.battling)),
    )
    .await?;
    players[1].reject(Command::Travel, Notice::Busy).await?;
    println!("Party received {size} distinct private grants for a shared table.");
    let (results, settlements) = try_join!(
        try_join_all(seats.iter().map(|s| table::play(local, s, size, concede))),
        try_join_all(players.iter_mut().map(Player::settlement)),
    )?;
    let outcome = results[0];
    ensure!(
        results.iter().chain(&settlements).all(|n| *n == outcome),
        "disagreement between seat and world results"
    );
    ensure!(
        !concede || outcome == Notice::Defeat,
        "expected defeat on concession"
    );
    println!("Every seat and world character agrees on {outcome:?}.");
    if outcome == Notice::Victory {
        try_join_all(players.iter_mut().map(claim)).await?;
        println!("All players returned to town and claimed exactly one card reward each.");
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
    let profiles = [
        ("Aster", 0, People::Human),
        ("Briar", 1, People::Catfolk),
        ("Cedar", 2, People::Elf),
        ("Dahlia", 0, People::Dwarf),
    ];
    let guests: Vec<_> = profiles
        .iter()
        .take(usize::from(args.players))
        .map(|(name, _, _)| local.guest(name))
        .collect::<Result<_>>()?;
    let mut players = try_join_all(
        guests
            .iter()
            .zip(profiles)
            .map(|(guest, (_, starter, people))| Player::enter(guest, starter, people)),
    )
    .await?;
    town::meet(&mut players, &guests[0])
        .await
        .context("meeting in town")?;
    if args.trade {
        town::exchange(&mut players)
            .await
            .context("gear exchange")?;
    }
    explore(&local, &mut players, args)
        .await
        .context("crossing the gate")?;
    if args.table.dungeon {
        dungeon::visit(&mut players)
            .await
            .context("exploring the Echo Vault")?;
    }
    if !args.table.exploration_only {
        encounter(&local, &mut players, args.table.concede)
            .await
            .context("forest encounter")?;
        town::reload(&mut players, &guests[0])
            .await
            .context("reloading rewards")?;
        println!("Settled character matched the durable record on reconnect.");
    }
    try_join_all(players.iter_mut().map(Player::close)).await?;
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
        let pair =
            Args::try_parse_from(["smoke", "--port", "12345", "--wait-for-failover"]).unwrap();
        assert_eq!(pair.players, 2);
        assert!(
            Args::try_parse_from(["smoke", "--port", "12345", "--players", "4", "--trade"]).is_ok()
        );
        for n in ["1", "5"] {
            assert!(Args::try_parse_from(["smoke", "--port", "12345", "--players", n]).is_err());
        }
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
