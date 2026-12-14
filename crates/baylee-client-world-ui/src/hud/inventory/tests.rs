//! Exercise the player actions, receipt and journal against owner snapshots.
use baylee_client_table::settings::ClientSettings;
use baylee_world_client_core::{LogEntry, WorldClient};
use baylee_world_protocol::{Command as Intent, Event as UpdateEvent, Item, Notice};
use bevy::prelude::*;

use crate::tests::{app, control, press, show, snapshot};

fn visible(game: &mut App, label: &str) -> bool {
    let world = game.world_mut();
    world
        .query::<&Text>()
        .iter(world)
        .any(|line| line.0 == label)
}

#[test]
fn replacing_a_slot_is_one_request_and_both_items_remain_owned() {
    let mut game = app();
    let mut view = snapshot();
    view.me.inventory = vec![Item::Mantle, Item::Pauldrons];
    view.me.equipped = vec![Item::Mantle];
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "inventory", 0);
    assert!(game.world().resource::<WorldClient>().bag_open);
    assert!(control(&mut game, "equipment", 5).is_none());
    press(&mut game, "equipment", 4);
    let mut client = game.world_mut().resource_mut::<WorldClient>();
    assert_eq!(
        client.outbox.pop_front(),
        Some(Intent::Equip {
            item: Item::Pauldrons,
            equipped: true,
        })
    );
    assert!(client.outbox.is_empty());
    assert_eq!(client.view.as_ref().unwrap().me, view.me);
    view.me.equipped = vec![Item::Pauldrons];
    show(&mut game, UpdateEvent::View(view.clone()));
    let client = game.world().resource::<WorldClient>();
    assert_eq!(
        client.log.back(),
        Some(&LogEntry::Equipped(Item::Pauldrons))
    );
    assert_eq!(
        client.log.iter().nth_back(1),
        Some(&LogEntry::Unequipped(Item::Mantle))
    );
    assert_eq!(
        client.view.as_ref().unwrap().me.inventory,
        view.me.inventory
    );
    press(&mut game, "equipment", 4);
    assert_eq!(
        game.world().resource::<WorldClient>().outbox.front(),
        Some(&Intent::Equip {
            item: Item::Pauldrons,
            equipped: false,
        })
    );
    press(&mut game, "close", 0);
    assert!(!game.world().resource::<WorldClient>().bag_open);
}

#[test]
fn a_drop_appears_once_and_is_never_repeated_on_a_later_victory() {
    let mut game = app();
    game.world_mut().resource_mut::<ClientSettings>().lang = "de".into();
    let mut view = snapshot();
    show(&mut game, UpdateEvent::View(view.clone()));
    show(&mut game, UpdateEvent::Notice(Notice::Victory));
    assert!(!visible(&mut game, "Morgenkrone erbeutet"));
    view.me.victories += 1;
    view.me.inventory.push(Item::Crown);
    view.me.gold += 25;
    show(&mut game, UpdateEvent::View(view.clone()));
    show(&mut game, UpdateEvent::View(view.clone()));
    assert!(visible(&mut game, "Morgenkrone erbeutet"));
    show(&mut game, UpdateEvent::Notice(Notice::Victory));
    view.me.victories += 1;
    view.me.gold += 25;
    show(&mut game, UpdateEvent::View(view));
    assert!(!visible(&mut game, "Morgenkrone erbeutet"));
    let client = game.world().resource::<WorldClient>();
    assert_eq!(
        client
            .log
            .iter()
            .filter(|entry| matches!(entry, LogEntry::Loot(Item::Crown)))
            .count(),
        1,
    );
}
