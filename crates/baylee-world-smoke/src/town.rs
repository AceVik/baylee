//! Drive creation, movement, friends, party invitations and the optional trade.
use crate::{check_party, local::Guest, player::Player};
use anyhow::{Context, Result, ensure};
use baylee_world_protocol::{Command, Event, Friend, Item, Notice, Trade};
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

async fn directory(owner: &mut Player, expected: &[Friend]) -> Result<()> {
    let (recipient, entries) = owner
        .wait("private friends list", |_, event| match event {
            Event::Friends { me, entries } => Some((me, entries)),
            _ => None,
        })
        .await?;
    ensure!(
        recipient == owner.view.me.id && entries == expected,
        "incorrect friends list, presence or recipient"
    );
    Ok(())
}

async fn friends(players: &mut [Player], guest: &Guest<'_>) -> Result<()> {
    let [owner, peer, ..] = players else {
        anyhow::bail!("missing friend")
    };
    let player = peer.view.me.id;
    let expected = [Friend {
        id: player,
        name: peer.view.me.name.clone(),
        online: true,
    }];
    let add = Command::Friend { player, add: true };
    owner.command(add.clone()).await?;
    directory(owner, &expected).await?;
    owner.reject(add, Notice::Unavailable).await?;

    // The target did not subscribe in return. An unsolicited event would
    // precede the refusal on the same connection.
    peer.command(Command::Friend {
        player: owner.view.me.id,
        add: false,
    })
    .await?;
    let private = peer
        .wait("one-way friendship", |_, event| match event {
            Event::Friends { .. } => Some(false),
            Event::Notice(Notice::Unavailable) => Some(true),
            _ => None,
        })
        .await?;
    ensure!(
        private,
        "private friend list leaked or changed the recipient's list"
    );

    reload(players, guest).await?;
    let owner = &mut players[0];
    directory(owner, &expected).await?;
    let remove = Command::Friend { player, add: false };
    owner.command(remove.clone()).await?;
    directory(owner, &[]).await?;
    owner.reject(remove, Notice::Unavailable).await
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
    leader
        .reject(Command::Follow(id), Notice::Unavailable)
        .await?;
    others[0].command(Command::Follow(id)).await?;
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
    others[0]
        .until("server-driven follow", |v| v.can_reach(shop))
        .await?;
    others[0]
        .command(Command::Steer(Default::default()))
        .await?;
    friends(players, guest)
        .await
        .context("friends and reconnect")?;
    println!(
        "Gear and a private friend survived reconnect. Only the owner could remove the bookmark."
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

    try_join_all(players.iter_mut().skip(1).map(|p| p.approach(3))).await?;
    if args.trade {
        exchange(players).await.context("direct gear exchange")?;
    }

    let [leader, partner, rest @ ..] = players else {
        anyhow::bail!("missing party members")
    };
    invite(leader, partner, None).await?;
    match rest {
        [] => {}
        // A solo request to the second player reaches the first.
        [solo] => invite(solo, leader, Some(partner)).await?,
        // Both existing pairs must retain their seat order after the merge.
        [other, member] => {
            invite(other, member, None).await?;
            invite(leader, other, Some(member)).await?;
        }
        _ => anyhow::bail!("invalid party size"),
    }
    check_party(players).await
}

async fn invite(
    sender: &mut Player,
    recipient: &mut Player,
    member: Option<&mut Player>,
) -> Result<()> {
    let leader = sender.view.me.id;
    let peer = recipient.view.me.id;
    let target = member.as_ref().map_or(peer, |p| p.view.me.id);
    sender.command(Command::Invite(target)).await?;
    recipient
        .until("invitation to the deciding leader", |v| {
            v.invitation
                .as_ref()
                .is_some_and(|offer| offer.leader.id == leader)
        })
        .await?;
    let offer = recipient
        .view
        .invitation
        .as_ref()
        .context("missing party offer")?;
    ensure!(
        usize::from(offer.size) == sender.view.party.len().max(1),
        "wrong number of incoming party members"
    );
    let answer = Command::Answer {
        leader,
        invitation: offer.id,
        accept: true,
    };
    if let Some(target) = member {
        target.reject(answer.clone(), Notice::Party).await?;
        ensure!(
            target.view.invitation.is_none(),
            "nonleader received a party offer"
        );
    }
    recipient.command(answer.clone()).await?;
    try_join!(
        sender.until("accepted invitation", |v| v
            .party
            .iter()
            .any(|m| m.id == peer)),
        recipient.until("confirmed membership", |v| {
            v.invitation.is_none() && v.party.iter().any(|m| m.id == leader)
        }),
    )?;
    recipient.reject(answer, Notice::Party).await
}

async fn exchange(players: &mut [Player]) -> Result<()> {
    let [seller, buyer, observers @ ..] = players else {
        anyhow::bail!("missing trade partners")
    };
    ensure!(
        seller.view.party.is_empty() && buyer.view.party.is_empty(),
        "direct trade must work before either player joins a party"
    );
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
