//! Drive creation, movement, party invitations and the optional two-sided trade.
use crate::{check_party, local::Guest, player::Player};
use anyhow::{Context, Result, ensure};
use baylee_world_protocol::{Command, Item, Notice, Trade};
use futures_util::future::try_join_all;
use tokio::try_join;

pub(super) async fn reload(players: &mut [Player], guest: &Guest<'_>) -> Result<()> {
    let (leader, others) = players.split_first_mut().context("missing leader")?;
    let id = leader.view.me.id;
    try_join_all(others.iter_mut().map(|p| p.sees(id, true))).await?;
    leader.close().await?;
    try_join_all(others.iter_mut().map(|p| p.sees(id, false))).await?;
    leader.reconnect(guest).await?;
    try_join_all(others.iter_mut().map(|p| p.sees(id, true))).await?;
    ensure!(
        !leader.view.battling && leader.view.party.is_empty(),
        "stale reservation or party on reconnect"
    );
    Ok(())
}

pub(super) async fn meet(
    players: &mut [Player],
    guest: &Guest<'_>,
    args: &crate::TownArgs,
    chat: bool,
) -> Result<()> {
    let avatars: Vec<_> = players
        .iter()
        .map(|p| (p.view.me.id, p.view.me.appearance))
        .collect();
    ensure!(
        avatars
            .iter()
            .enumerate()
            .all(|(i, (id, _))| avatars[..i].iter().all(|(other, _)| other != id)),
        "two guests share a character"
    );
    try_join_all(players.iter_mut().map(|p| {
        p.until("character appearances", |v| {
            avatars.iter().all(|&(id, appearance)| {
                v.actors
                    .iter()
                    .any(|a| a.id == id && a.appearance == appearance)
            })
        })
    }))
    .await?;
    try_join_all(players.iter_mut().map(|p| async move {
        p.talk(1).await?;
        p.accept(1).await?;
        p.reject(Command::Travel, Notice::TooFar).await
    }))
    .await?;

    let (leader, others) = players.split_first_mut().context("missing leader")?;
    let id = leader.view.me.id;
    let shop = leader
        .view
        .npcs
        .iter()
        .find(|npc| npc.id == 3)
        .context("missing merchant")?
        .at;
    try_join!(
        leader.equip(),
        try_join_all(
            others
                .iter_mut()
                .map(|p| p.until("remote movement to shop", |v| v
                    .actors
                    .iter()
                    .any(|actor| actor.id == id && actor.at == shop)))
        )
    )?;
    reload(players, guest).await?;
    println!(
        "Distinct characters met, accepted a quest and observed movement. Gear survived reconnect."
    );
    if args.market {
        crate::market::check(players, guest)
            .await
            .context("town market")?;
    }
    if args.guild {
        crate::guild::check(players, guest, chat)
            .await
            .context("town guild")?;
    }

    let (leader, others) = players.split_first_mut().context("missing leader")?;
    try_join_all(others.iter_mut().map(|p| p.approach(3))).await?;
    // Seat order is invitation acceptance order. Await each committed
    // membership so concurrent answers cannot reorder the expected team.
    for member in others {
        let peer = member.view.me.id;
        leader.command(Command::Invite(peer)).await?;
        member
            .until("invitation", |v| {
                v.invitation.as_ref().is_some_and(|m| m.id == id)
            })
            .await?;
        member
            .command(Command::Answer {
                leader: id,
                accept: true,
            })
            .await?;
        leader
            .until("new member", |v| v.party.iter().any(|m| m.id == peer))
            .await?;
    }
    check_party(players).await
}

pub(super) async fn exchange(players: &mut [Player]) -> Result<()> {
    let [seller, buyer, observers @ ..] = players else {
        anyhow::bail!("missing trade partners")
    };
    buyer
        .command(Command::Buy {
            npc: 3,
            item: Item::Boots,
        })
        .await?;
    buyer
        .until("boots purchase", |v| v.me.inventory == [Item::Boots])
        .await?;
    let barter = Command::Barter {
        with: buyer.view.me.id,
        give: Item::Band,
        receive: Item::Boots,
    };
    seller.reject(barter.clone(), Notice::Unavailable).await?;
    seller
        .command(Command::Equip {
            item: Item::Band,
            equipped: false,
        })
        .await?;
    seller
        .until("unequipped ring", |v| v.me.equipped.is_empty())
        .await?;
    seller.command(barter).await?;
    try_join!(
        seller.until("sent offer", |v| v.trade.is_some()),
        buyer.until("received offer", |v| v.trade.is_some())
    )?;
    let offer = seller.view.trade.context("missing seller terms")?;
    ensure!(
        offer.outgoing
            && offer.other == buyer.view.me.id
            && offer.give == Item::Band
            && offer.receive == Item::Boots
            && buyer.view.trade
                == Some(Trade {
                    id: offer.id,
                    other: seller.view.me.id,
                    outgoing: false,
                    give: Item::Boots,
                    receive: Item::Band
                }),
        "buyer and seller did not receive complementary terms"
    );

    let accept = Command::Respond {
        offer: offer.id,
        accept: true,
    };
    seller.reject(accept.clone(), Notice::Unavailable).await?;
    for observer in observers {
        observer.reject(accept.clone(), Notice::Unavailable).await?;
        ensure!(
            observer.view.trade.is_none(),
            "private trade disclosed to a third party"
        );
    }
    let balances = (seller.view.me.gold, buyer.view.me.gold);
    buyer.command(accept.clone()).await?;
    try_join!(seller.exchanged(Item::Boots), buyer.exchanged(Item::Band))?;
    buyer.reject(accept, Notice::Unavailable).await?;
    ensure!(
        balances == (seller.view.me.gold, buyer.view.me.gold),
        "exchange changed gold"
    );
    seller
        .command(Command::Equip {
            item: Item::Boots,
            equipped: true,
        })
        .await?;
    seller
        .until("equipped boots", |v| v.me.equipped == [Item::Boots])
        .await?;
    println!("Ring and boots exchanged once. Only the recipient could accept.");
    Ok(())
}
