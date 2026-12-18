//! Exercise the built-in Sonnenhain campaign through the public guest,
//! world and game sockets of an explicitly selected local development stack.
//! Run with `cargo run -p baylee-world-smoke -- --port PORT`.
//! Add `--players 4 --trade --market --guild --chat` for the town and social checks.
//! Add `--dungeon` to cross the forest on foot and reach the Bellkeeper.
//! Add `--frontier` for Starhaven, the level 1–30 roads, waypoints and the mountain rally.
//! Add `--ambush` to verify optional participation in an automatic encounter.
//! Add `--duel` to play a practice match. A third guest checks the watch stream.
//! Creates guest characters in the selected database. Use disposable data.
//! No server process is started or stopped by this program.
mod ambush;
mod dungeon;
mod frontier;
mod guild;
mod local;
mod market;
mod player;
mod practice;
mod table;
mod town;

use anyhow::{Context, Result, ensure};
use baylee_world_protocol::{
    ChatChannel, Command, Notice, People, Point, Zone,
    rpg::{self, Progress, Talent, TalentEdit},
};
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
    /// Number of guests. The opposing team depends on available defenders.
    #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u8).range(2..=4))]
    players: u8,
    #[command(flatten)]
    town: TownArgs,
    /// Check chat delivery across the region boundary with social features enabled.
    #[arg(long)]
    chat: bool,
    /// Wait with guests in each region while the operator removes one of two workers.
    #[arg(long)]
    wait_for_failover: bool,
    /// Concede a solo ambush after every other party member declines.
    #[arg(long, conflicts_with = "exploration_only")]
    ambush: bool,
    #[command(flatten)]
    table: TableArgs,
}

#[derive(clap::Args)]
struct TownArgs {
    /// Trade gear with gold and send a separate gold gift before leaving town.
    #[arg(long)]
    trade: bool,
    /// Cancel an offer, buy from an offline seller and collect both payments.
    #[arg(long)]
    market: bool,
    /// Found a guild, invite a member and pass on the seal.
    #[arg(long)]
    guild: bool,
}

#[derive(clap::Args)]
#[allow(clippy::struct_excessive_bools)] // Independent command-line switches.
struct TableArgs {
    /// Play a practice duel. A third guest watches the public table.
    #[arg(long)]
    duel: bool,
    /// Explore the Echo Vault and reach its boss before returning to the forest.
    #[arg(long)]
    dungeon: bool,
    /// Explore Starhaven and all outdoor regions, testing waypoints and the party rally.
    #[arg(long)]
    frontier: bool,
    /// End the run in the forest before the boss game.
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
    if args.table.frontier {
        // The leader's discovery must not unlock an ally's map.
        others[0]
            .reject(Command::Waypoint(Zone::Forest), Notice::Unavailable)
            .await?;
    }
    if args.town.market {
        leader
            .reject(
                Command::Market(baylee_world_protocol::MarketCommand::Browse),
                Notice::TooFar,
            )
            .await?;
    }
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
    let (traveller, rest) = others.split_first_mut().context("missing ally")?;
    traveller.command(Command::Rally(leader.view.me.id)).await?;
    traveller
        .until("rally from town", |v| v.me.zone == Zone::Forest)
        .await?;
    ensure!(
        traveller.view.can_reach(leader.view.me.at) && traveller.view.me.at != leader.view.me.at,
        "unsafe rally landing"
    );
    traveller
        .reject(Command::Rally(leader.view.me.id), Notice::RallyUnavailable)
        .await?;
    try_join_all(rest.iter_mut().map(|p| p.travel(Zone::Forest))).await?;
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

/// Check the progression commands after the saved battle result has been
/// verified independently on reconnect. A win unlocks the first talent.
async fn recover(player: &mut Player) -> Result<()> {
    let slot = player.view.me.starter;
    let rest = Command::Progress {
        slot,
        change: Progress::Rest,
    };
    if player.view.me.zone != Zone::Town {
        player.reject(rest.clone(), Notice::Unavailable).await?;
        player.command(Command::TownPortal).await?;
        player
            .until("town portal", |s| s.me.zone == Zone::Town && !s.paused)
            .await?;
    }
    let learn = Command::Progress {
        slot,
        change: Progress::Talent(TalentEdit::Learn(Talent::Hardy)),
    };
    if player.view.me.level() > 1 {
        let life = player.view.me.current_life();
        let cap = player.view.me.max_life();
        player.command(learn).await?;
        player
            .until("learned talent", |s| {
                s.me.rpg.talents.rank(Talent::Hardy) == 1
            })
            .await?;
        ensure!(
            player.view.me.current_life() == life && player.view.me.max_life() == cap + 1,
            "learning a talent unexpectedly healed the character or did not raise the cap"
        );
    } else {
        player.reject(learn, Notice::Unavailable).await?;
    }
    let before = (player.view.me.gold, player.view.me.rpg.xp);
    player.command(rest).await?;
    player
        .until("rest in town", |s| s.me.current_life() == s.me.max_life())
        .await?;
    ensure!(
        player.view.me.rpg.recovery == 0 && (player.view.me.gold, player.view.me.rpg.xp) == before,
        "rest changed the character's rewards"
    );
    Ok(())
}

async fn encounter(local: &Local, players: &mut [Player], concede: bool) -> Result<()> {
    let size = players.len();
    let boss = players[0]
        .view
        .npcs
        .iter()
        .find(|npc| npc.id == 9)
        .context("missing forest opponent")?
        .name
        .clone();
    ensure!(
        players.iter().all(|player| {
            let hero = &player.view.me;
            let xp = hero.encounter_xp(rpg::victory_xp(2), 10, false);
            player.view.enemy_rpg.contains(&(9, 10, xp, hero.risk(2)))
        }),
        "incorrect personal boss level, XP or risk preview"
    );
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
    players[1]
        .reject(
            Command::Ready {
                check: uuid::Uuid::now_v7(),
                accept: true,
            },
            Notice::Party,
        )
        .await?;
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
    ensure!(
        seats[0].rival.zone == Zone::Forest && seats[0].rival.name == boss,
        "seat does not belong to the challenged opponent"
    );
    try_join_all(
        players
            .iter_mut()
            .map(|p| p.until("reservation", |v| v.battling)),
    )
    .await?;
    players[1].reject(Command::Travel, Notice::Busy).await?;
    players[1]
        .reject(Command::Waypoint(Zone::Town), Notice::Busy)
        .await?;
    println!("Party received {size} distinct private grants for a shared table.");
    let entries: Vec<_> = players.iter().map(|p| p.view.me.current_life()).collect();
    let results = try_join_all(
        players
            .iter_mut()
            .zip(&seats)
            .map(|(player, seat)| player.duel(local, seat, &entries, concede)),
    )
    .await?;
    let outcome = results[0];
    ensure!(
        results.iter().all(|n| *n == outcome),
        "disagreement between seat and world results"
    );
    ensure!(
        !concede || outcome == Notice::Defeat,
        "expected defeat on concession"
    );
    println!("Every seat and world character agrees on {outcome:?}.");
    if outcome == Notice::Victory {
        try_join_all(players.iter_mut().map(claim)).await?;
        println!("All players returned to town and turned in the victory quest.");
    }
    Ok(())
}

// A disposable stack may serve several consecutive multiplayer exercises.
fn unique_name(base: &str) -> String {
    let mut name = base.to_owned();
    for byte in &uuid::Uuid::now_v7().as_bytes()[10..] {
        name.push(char::from(b'a' + byte % 26));
    }
    name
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
    let mut players = try_join_all(guests.iter().zip(profiles).map(
        |(guest, (name, starter, people))| async move {
            Player::enter(guest, &unique_name(name), starter, people).await
        },
    ))
    .await?;
    if args.table.duel {
        practice::check(&local, &mut players, &guests)
            .await
            .context("friendly challenge in town")?;
    }
    town::meet(&mut players, &guests[0], &args.town, args.chat)
        .await
        .context("meeting in town")?;
    explore(&local, &mut players, args)
        .await
        .context("crossing the gate")?;
    if args.table.frontier {
        frontier::visit(&mut players)
            .await
            .context("walking the Starhaven circuit")?;
    }
    if args.table.dungeon {
        dungeon::visit(&mut players)
            .await
            .context("exploring the Echo Vault")?;
    }
    if args.ambush {
        ambush::visit(&local, &mut players)
            .await
            .context("attracting the Moss runner")?;
    }
    if !args.table.exploration_only {
        encounter(&local, &mut players, args.table.concede)
            .await
            .context("forest encounter")?;
    }
    // Disconnecting the leader disbands the party, so verify persistence
    // after the last group activity, even on an exploration-only run.
    if args.table.frontier || !args.table.exploration_only {
        town::reload(&mut players, &guests[0])
            .await
            .context("reloading character progress and waypoints")?;
        println!("Character progress and discoveries matched the durable record on reconnect.");
    }
    if !args.table.exploration_only {
        recover(&mut players[0])
            .await
            .context("recovering in town")?;
    }
    try_join_all(players.iter_mut().map(Player::close)).await?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let seconds = if args.table.frontier { 540 } else { 300 };
    timeout(Duration::from_secs(seconds), Box::pin(run(&args)))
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
        assert!(!pair.town.market && !pair.town.guild && !pair.town.trade);
        let all = Args::try_parse_from([
            "smoke",
            "--port",
            "12345",
            "--players",
            "4",
            "--trade",
            "--market",
            "--guild",
            "--duel",
            "--frontier",
        ])
        .unwrap();
        assert!(all.town.market && all.town.guild && all.town.trade);
        assert!(all.table.duel && all.table.frontier);
        for n in ["1", "5"] {
            assert!(Args::try_parse_from(["smoke", "--port", "12345", "--players", n]).is_err());
        }
        assert!(Args::try_parse_from(["smoke"]).is_err());
        assert!(Args::try_parse_from(["smoke", "--port", "0"]).is_err());
        assert!(Args::try_parse_from(["smoke", "--port", "https://example.org"]).is_err());
        for scenario in ["--ambush", "--concede"] {
            assert!(
                Args::try_parse_from(["smoke", "--port", "12345", "--exploration-only", scenario])
                    .is_err()
            );
        }
    }
}
