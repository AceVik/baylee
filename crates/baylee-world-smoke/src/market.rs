//! Exercise the public market with two unrelated guests. Always target an
//! exact offer made by this run, even on a stack with other active players.
use crate::{local::Guest, player::Player};
use anyhow::{Context, Result, ensure};
use baylee_world_protocol::{Command, Event, Item, MarketCommand, MarketView, Notice, Prize};
use uuid::Uuid;

const PRICE: u16 = 3;

pub(super) async fn market(player: &mut Player, action: MarketCommand) -> Result<MarketView> {
    player.command(Command::Market(action)).await?;
    let view = player
        .wait("market response", |_, event| match event {
            Event::Market(book) => Some(book),
            _ => None,
        })
        .await?;
    ensure!(view.valid(), "invalid market response");
    Ok(view)
}

async fn list(player: &mut Player) -> Result<Uuid> {
    let slot = player
        .view
        .me
        .bag_slots()
        .iter()
        .position(|slot| slot.is_some_and(|s| s.item == Item::Band))
        .context("missing ring in bag")?;
    let offer = MarketCommand::ListGear {
        slot: u8::try_from(slot)?,
        item: Item::Band,
        price: PRICE,
    };
    let book = market(player, offer).await?;
    let mut own = book.listings.iter().filter(|row| row.mine);
    let row = own.next().context("missing own listing")?;
    ensure!(
        own.next().is_none() && row.price == PRICE && row.prize == Prize::Gear(Item::Band),
        "unexpected escrow"
    );
    player
        .until("ring in escrow", |v| v.me.inventory.is_empty())
        .await?;
    Ok(row.id)
}

async fn buy(player: &mut Player, id: Uuid) -> Result<()> {
    let gold = player
        .view
        .me
        .gold
        .checked_sub(u32::from(PRICE))
        .context("insufficient funds")?;
    let book = market(player, MarketCommand::Browse).await?;
    ensure!(
        book.listings.iter().any(|row| {
            row.id == id && !row.mine && row.price == PRICE && row.prize == Prize::Gear(Item::Band)
        }),
        "buyer could not identify the offer"
    );
    let book = market(player, MarketCommand::Buy(id)).await?;
    ensure!(
        book.proceeds == 0 && book.listings.iter().all(|row| row.id != id),
        "sold listing or proceeds leaked"
    );
    player
        .until("ring purchase and debit", |v| {
            v.me.can_give(Item::Band) && v.me.gold == gold
        })
        .await?;
    player
        .reject(Command::Market(MarketCommand::Buy(id)), Notice::Unavailable)
        .await
}

async fn collect(player: &mut Player) -> Result<()> {
    let gold = player.view.me.gold + u32::from(PRICE);
    let book = market(player, MarketCommand::Browse).await?;
    ensure!(
        book.proceeds == u32::from(PRICE) && book.listings.iter().all(|row| !row.mine),
        "seller balance mismatch"
    );
    let paid = market(player, MarketCommand::Collect).await?;
    ensure!(paid.proceeds == 0, "seller balance not consumed");
    player
        .until("collected proceeds", |v| v.me.gold == gold)
        .await
}

pub(super) async fn check(players: &mut [Player], guest: &Guest<'_>) -> Result<()> {
    let [seller, buyer, ..] = players else {
        anyhow::bail!("missing market players")
    };
    let initial = [seller.view.me.gold, buyer.view.me.gold];
    seller
        .command(Command::Equip {
            item: Item::Band,
            equipped: false,
        })
        .await?;
    seller
        .until("loose ring", |s| s.me.can_give(Item::Band))
        .await?;
    let first = list(seller).await?;
    let book = market(seller, MarketCommand::Cancel(first)).await?;
    ensure!(
        book.listings.iter().all(|row| row.id != first),
        "cancelled listing still visible"
    );
    seller
        .until("reclaimed ring", |s| s.me.can_give(Item::Band))
        .await?;
    let second = list(seller).await?;
    ensure!(second != first, "listing identity reused");

    let id = seller.view.me.id;
    seller.close().await?;
    buyer.sees(id, false).await?;
    buy(buyer, second).await?;
    seller.reconnect(guest).await?;
    buyer.sees(id, true).await?;
    collect(seller).await?;

    // Return the ring at the same price so the party exchange and table
    // see exactly the gear and balances they would have without this test.
    let returning = list(buyer).await?;
    buy(seller, returning).await?;
    collect(buyer).await?;
    seller
        .command(Command::Equip {
            item: Item::Band,
            equipped: true,
        })
        .await?;
    seller
        .until("ring equipped again", |s| s.me.equipped == [Item::Band])
        .await?;
    ensure!(
        seller.view.me.inventory == [Item::Band]
            && !seller.view.me.can_give(Item::Band)
            && buyer.view.me.inventory.is_empty()
            && [seller.view.me.gold, buyer.view.me.gold] == initial,
        "round trip changed the party's gear or gold"
    );
    println!("Market cancellation, offline buyout, stale purchase refusal and proceeds verified.");
    Ok(())
}
