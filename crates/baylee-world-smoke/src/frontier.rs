//! Visit the built-in outdoor regions through public commands. The party travels
//! on foot, with one cross-zone rally from the city to the mountain road.
use super::{Player, check_party, market};
use anyhow::{Context, Result, ensure};
use baylee_world_protocol::{Command, MarketCommand, Notice, NpcRole, Point, Zone, rpg::Progress};
use futures_util::future::try_join_all;

async fn cross(player: &mut Player, dest: Zone) -> Result<()> {
    let from = player.view.me.zone;
    let gate = player
        .view
        .exits
        .iter()
        .find(|gate| gate.to == dest)
        .copied()
        .with_context(|| format!("no road from {from:?} to {dest:?}"))?;
    player.walk(gate.at).await?;
    player.command(Command::Move(gate.edge)).await?;
    player
        .until("walking across a boundary", |s| {
            s.me.zone == dest && !s.paused
        })
        .await
        .with_context(|| format!("crossing from {from:?} to {dest:?}"))?;
    ensure!(
        player.view.routes.links(dest, from)
            && player.view.me.portal.is_none()
            && player
                .view
                .exits
                .iter()
                .any(|g| g.to == from && g.at == player.view.me.at),
        "incorrect landing in {dest:?}"
    );
    Ok(())
}

async fn services(player: &mut Player) -> Result<()> {
    ensure!(
        player.view.npcs.iter().all(|n| n.role != NpcRole::Enemy)
            && player.view.npcs.iter().any(|n| n.role == NpcRole::Merchant),
        "expected peaceful district with shops"
    );
    let hero = &player.view.me;
    let slot = hero.starter;
    let before = (hero.gold, hero.rpg.xp);
    player
        .command(Command::Progress {
            slot,
            change: Progress::Rest,
        })
        .await?;
    // A rejection is delivered before the response to this second request.
    market::market(player, MarketCommand::Browse).await?;
    let hero = &player.view.me;
    ensure!(
        hero.current_life() == hero.max_life() && (hero.gold, hero.rpg.xp) == before,
        "free rest changed the hero's rewards"
    );
    Ok(())
}

async fn recall(player: &mut Player) -> Result<()> {
    let (zone, at) = (player.view.me.zone, player.view.me.at);
    player.command(Command::TownPortal).await?;
    player
        .until("recall to Sonnenhain", |s| {
            s.me.zone == Zone::Town
                && !s.paused
                && s.me.portal.is_some_and(|p| p.origin == zone && p.at == at)
        })
        .await
}

async fn outbound(player: &mut Player) -> Result<()> {
    recall(player).await?;
    // Globally legal outdoor coordinates must be refused in a compact town.
    player
        .reject(Command::Move(Point { x: 450, z: 0 }), Notice::Unavailable)
        .await?;
    cross(player, Zone::Meadow).await?;
    player
        .reject(Command::Market(MarketCommand::Browse), Notice::TooFar)
        .await?;
    cross(player, Zone::Capital).await?;
    services(player).await?;
    cross(player, Zone::Harbor).await?;
    player.walk(Point { x: 0, z: -51 }).await?;
    services(player).await?;
    round_trip(player).await
}

async fn round_trip(player: &mut Player) -> Result<()> {
    let (zone, at) = (player.view.me.zone, player.view.me.at);
    recall(player).await?;
    player.command(Command::TownPortal).await?;
    player
        .until("exact portal return", |s| {
            s.me.zone == zone && s.me.at == at && s.me.portal.is_none() && !s.paused
        })
        .await
}

async fn to_pass(player: &mut Player) -> Result<()> {
    cross(player, Zone::Capital).await?;
    cross(player, Zone::Ridge).await?;
    player.walk(Point { x: 0, z: 170 }).await
}

// Trace every new road including the two-way shortcut across the ridge.
// The old maps have no such roads, so their original circuit is unchanged.
async fn highlands(player: &mut Player) -> Result<()> {
    for (dest, range) in [
        (Zone::Frost, (11, 15)),
        (Zone::Gorge, (16, 20)),
        (Zone::Bloom, (21, 25)),
        (Zone::Summit, (26, 30)),
    ] {
        player.walk(Point::default()).await?;
        cross(player, dest).await?;
        let routes = player.view.routes;
        ensure!(
            routes.levels(dest) == Some(range)
                && routes.radius(dest) == Point::LIMIT
                && !player.view.me.at.within(Point::COMPACT),
            "expected a long-distance landing and combat levels {range:?} in {dest:?}"
        );
        if dest == Zone::Bloom {
            player.walk(Point::default()).await?;
            cross(player, Zone::Ridge).await?;
            cross(player, Zone::Bloom).await?;
        }
    }
    round_trip(player).await?;
    player.walk(Point::default()).await?;
    cross(player, Zone::Capital).await?;
    cross(player, Zone::Ridge).await
}

async fn inbound(player: &mut Player) -> Result<()> {
    player.walk(Point { x: 0, z: 0 }).await?;
    cross(player, Zone::Fen).await?;
    player.walk(Point { x: 0, z: 0 }).await?;
    player.walk(Point { x: -100, z: 65 }).await?;
    cross(player, Zone::Forest).await?;
    player.approach(9).await
}

pub(super) async fn visit(players: &mut [Player]) -> Result<()> {
    try_join_all(players.iter_mut().map(outbound)).await?;
    check_party(players).await?;
    println!("Party reached Starhaven. Both districts offered rest and market access.");
    let (leader, others) = players.split_first_mut().context("missing leader")?;
    try_join_all(others.iter_mut().map(to_pass)).await?;
    let ally = &others.first().context("missing ally")?.view.me;
    leader.command(Command::Rally(ally.id)).await?;
    leader
        .until("rally from the docks", |s| {
            s.me.zone == Zone::Ridge && !s.paused
        })
        .await?;
    ensure!(
        leader.view.can_reach(ally.at) && leader.view.me.at != ally.at,
        "unsafe mountain landing"
    );
    check_party(players).await?;
    if players[0].view.routes.contains(Zone::Frost) {
        try_join_all(players.iter_mut().map(highlands)).await?;
        check_party(players).await?;
        println!("Party crossed the level 11–30 regions and returned via Starhaven.");
    }
    try_join_all(players.iter_mut().map(inbound)).await?;
    check_party(players).await?;
    println!("Party rallied at Embercrest and returned through Reedfen to Whisperwood.");
    Ok(())
}
