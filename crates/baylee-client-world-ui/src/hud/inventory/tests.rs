//! Exercise the player actions, receipt and journal against owner snapshots.
use baylee_client_table::settings::ClientSettings;
use baylee_world_client_core::{LogEntry, WorldClient};
use baylee_world_protocol::{Command as Intent, Event as UpdateEvent, Item, Notice, Prize, decks};
use bevy::prelude::*;

use super::gestures::Cell;
use crate::tests::{app, control, press, show, snapshot};

fn visible(game: &mut App, label: &str) -> bool {
    let world = game.world_mut();
    world
        .query::<&Text>()
        .iter(world)
        .any(|line| line.0 == label)
}

#[test]
fn drag_drop_and_secondary_click_send_only_valid_loadout_requests() {
    use bevy::{
        camera::{ManualTextureViewHandle, NormalizedRenderTarget},
        picking::{
            backend::HitData,
            events::{Pointer, PointerClick, PointerDragDrop},
            pointer::{Location, PointerButton, PointerId},
        },
    };
    let mut game = app();
    let mut view = snapshot();
    assert!(view.me.grant(Item::Boots));
    assert!(view.me.grant(Item::Beeswax));
    assert!(view.me.grant(Item::Beeswax));
    view.me.set_life(1, 0);
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "inventory", 0);
    let world = game.world_mut();
    let mut cells = world.query::<(Entity, &Cell)>();
    let mut cell = |f: fn(Cell) -> bool| cells.iter(world).find(|(_, cell)| f(**cell)).unwrap().0;
    let boots = cell(|c| c.item() == Some(Item::Boots));
    let wax = cell(|c| c.item() == Some(Item::Beeswax));
    let free = cell(|c| matches!(c, Cell::Bag { slot: 17, .. }));
    let figure = cell(|c| c == Cell::Portrait);
    let pointer = Pointer::new(
        PointerId::Mouse,
        Location {
            target: NormalizedRenderTarget::TextureView(ManualTextureViewHandle(1)),
            position: Vec2::new(10., 10.),
        },
    );
    let hit = HitData::new(Entity::PLACEHOLDER, 0., None, None);
    let drag = |dropped, entity| PointerDragDrop {
        entity,
        pointer: pointer.clone(),
        button: PointerButton::Primary,
        dropped,
        hit: hit.clone(),
    };
    world.trigger(drag(wax, figure));
    world.trigger(drag(boots, figure));
    world.trigger(drag(wax, free));
    world.trigger(PointerClick {
        entity: boots,
        pointer: pointer.clone(),
        button: PointerButton::Secondary,
        hit: hit.clone(),
        duration: default(),
        count: 1,
    });
    world.trigger(PointerClick {
        entity: wax,
        pointer: pointer.clone(),
        button: PointerButton::Secondary,
        hit: hit.clone(),
        duration: default(),
        count: 1,
    });
    game.update();
    let client = game.world().resource::<WorldClient>();
    let wear = Intent::Equip {
        item: Item::Boots,
        equipped: true,
    };
    assert_eq!(
        client.outbox,
        [
            wear.clone(),
            Intent::MoveItem {
                from: 1,
                to: 17,
                count: 2,
                item: Item::Beeswax
            },
            wear,
            Intent::Consume {
                slot: 1,
                item: Item::Beeswax,
            }
        ]
    );
    assert_eq!(client.view.as_ref().unwrap().me, view.me);
    assert!(view.me.set_worn(Item::Boots, true, None));
    show(&mut game, UpdateEvent::View(view));
    let boots = control(&mut game, "equipment", 2).unwrap();
    let world = game.world_mut();
    let free = cells
        .iter(world)
        .find(|(_, cell)| matches!(cell, Cell::Bag { slot: 17, .. }))
        .unwrap()
        .0;
    world.trigger(drag(boots, free));
    game.update();
    assert_eq!(
        game.world().resource::<WorldClient>().outbox.back(),
        Some(&Intent::UnequipTo {
            item: Item::Boots,
            slot: 17
        })
    );
}

#[test]
fn selected_supply_can_be_used_until_world_life_is_full() {
    let mut game = app();
    let mut view = snapshot();
    assert!(view.me.grant(Item::MoonPetal));
    view.me.set_life(1, 0);
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "inventory", 0);
    press(&mut game, "bag-item", 0);
    assert!(game.world().resource::<WorldClient>().outbox.is_empty());
    press(&mut game, "bag-consume", 0);
    assert_eq!(
        game.world().resource::<WorldClient>().outbox.back(),
        Some(&Intent::Consume {
            slot: 0,
            item: Item::MoonPetal,
        })
    );
    view.me.set_life(view.me.max_life(), 0);
    show(&mut game, UpdateEvent::View(view));
    assert!(control(&mut game, "bag-consume", 0).is_none());
}

#[test]
fn drag_splits_into_free_slots_and_fills_an_existing_stack_only_to_its_limit() {
    let stack = |slot, count| Cell::Bag {
        slot,
        stack: Some(baylee_world_protocol::Stack {
            item: Item::Beeswax,
            count,
        }),
    };
    let source = stack(0, 7);
    let request = |count| {
        Some(Intent::MoveItem {
            from: 0,
            to: 18,
            count,
            item: Item::Beeswax,
        })
    };
    assert_eq!(
        source.drop_on(
            Cell::Bag {
                slot: 18,
                stack: None
            },
            true
        ),
        request(3)
    );
    assert_eq!(source.drop_on(stack(18, 98), false), request(1));
    assert_eq!(source.drop_on(stack(18, 99), false), None);
    assert_eq!(source.drop_on(source, false), None);
}

#[test]
fn merchant_sales_bind_a_stack_and_only_unreserved_cards_are_listed() {
    let mut game = app();
    let mut view = snapshot();
    for _ in 0..3 {
        assert!(view.me.grant(Item::Beeswax));
    }
    view.me.cards = vec![0; decks::CARDS.len()];
    view.me.cards[10] = 1;
    show(&mut game, UpdateEvent::View(view.clone()));
    show(&mut game, UpdateEvent::Dialogue(18));
    assert!(control(&mut game, "sell-card", 0).is_none());
    press(&mut game, "bag-item", 0);
    press(&mut game, "sell-all", 0);
    press(&mut game, "sell-less", 0);
    assert!(game.world().resource::<WorldClient>().outbox.is_empty());
    press(&mut game, "sell", 0);
    assert_eq!(
        game.world().resource::<WorldClient>().outbox.back(),
        Some(&Intent::Sell {
            npc: 18,
            slot: 0,
            count: 2,
            item: Item::Beeswax
        })
    );
    assert!(control(&mut game, "sell", 0).is_none());
    press(&mut game, "sell-card", 10);
    press(&mut game, "sell", 0);
    assert_eq!(
        game.world().resource::<WorldClient>().outbox.back(),
        Some(&Intent::SellCard { npc: 18, index: 10 })
    );
    assert_eq!(
        game.world()
            .resource::<WorldClient>()
            .view
            .as_ref()
            .unwrap()
            .me,
        view.me
    );
    press(&mut game, "bag-item", 0);
    assert!(view.me.move_item(0, 8, 3, Item::Beeswax));
    show(&mut game, UpdateEvent::View(view));
    assert!(control(&mut game, "sell", 0).is_none());
}

#[test]
fn sale_quantity_and_total_stay_inside_the_desktop_shop() {
    use crate::tests::layout::{bounds, layout, one_line};

    let size = UVec2::new(1280, 720);
    let mut game = layout(size);
    let mut view = snapshot();
    for _ in 0..3 {
        assert!(view.me.grant(Item::Beeswax));
    }
    show(&mut game, UpdateEvent::View(view));
    show(&mut game, UpdateEvent::Dialogue(18));
    press(&mut game, "bag-item", 0);
    press(&mut game, "sell-all", 0);
    game.update();
    game.update();
    one_line(&mut game, "Verkaufen  ·  3 Gold");
    let quantity = control(&mut game, "sell-more", 0).unwrap();
    let commit = control(&mut game, "sell", 0).unwrap();
    let quantity = bounds(game.world(), quantity);
    let commit = bounds(game.world(), commit);
    for rect in [quantity, commit] {
        assert!(rect.min.x >= 0. && rect.max.x <= size.as_vec2().x);
    }
    assert!(quantity.max.x <= commit.min.x || quantity.max.y <= commit.min.y);
    assert!(game.world().resource::<WorldClient>().outbox.is_empty());
}

#[test]
fn ground_item_and_card_details_follow_hover_and_clear_on_capture() {
    use baylee_world_client_core::GroundHover;
    let mut game = app();
    game.world_mut().resource_mut::<ClientSettings>().lang = "de".into();
    let world = game.world_mut();
    world
        .query::<&mut Window>()
        .single_mut(world)
        .unwrap()
        .set_cursor_position(Some(Vec2::new(600., 450.)));
    game.insert_resource(GroundHover(Some(Prize::Gear(Item::Band))));
    show(&mut game, UpdateEvent::View(snapshot()));
    assert!(visible(&mut game, "Tauring"));
    assert!(visible(&mut game, "Zum Aufheben klicken"));
    game.insert_resource(GroundHover(Some(Prize::Card(10))));
    game.update();
    assert!(!visible(&mut game, "Tauring"));
    assert!(visible(&mut game, decks::CARDS[10]));
    press(&mut game, "inventory", 0);
    assert!(!visible(&mut game, "Zum Aufheben klicken"));
}

#[test]
fn comparison_popover_stays_inside_the_window_and_never_owns_the_pointer() {
    use super::details::Overlay;
    use crate::tests::layout::{bounds, layout};
    use baylee_world_client_core::GroundHover;

    let mut game = layout(UVec2::new(1280, 720));
    // This asks where the card rests. Its reveal (`shell::motion::previews`)
    // rises from 4 px lower over 0.11 s of real time, so with motion on,
    // the two quick frames of an optimised build caught it mid-rise and
    // past the window's edge (test-release, run 50215156067).
    game.insert_resource(baylee_client_kit::motion::ReduceMotion(true));
    let world = game.world_mut();
    world
        .query::<&mut Window>()
        .single_mut(world)
        .unwrap()
        .set_cursor_position(Some(Vec2::new(1279., 719.)));
    let mut view = snapshot();
    view.me.rpg.xp = baylee_world_protocol::rpg::xp_for(10);
    view.me.inventory = vec![Item::Mantle];
    view.me.equipped = vec![Item::Mantle];
    let life = view.me.current_life();
    let constitution =
        view.me.attributes()[baylee_world_protocol::rpg::Attribute::Constitution.index()];
    game.insert_resource(GroundHover(Some(Prize::Gear(Item::Pauldrons))));
    show(&mut game, UpdateEvent::View(view));
    game.update();
    game.update();
    let preview = format!("Leben nach dem Anlegen {life} / {}", life + 1);
    assert!(visible(&mut game, &preview));
    let stats = format!("Konstitution  {constitution} → {}", constitution + 2);
    assert!(visible(&mut game, &stats));
    let world = game.world_mut();
    let (overlay, picking) = world
        .query_filtered::<(Entity, &Pickable), With<Overlay>>()
        .single(world)
        .expect("comparison");
    let card = bounds(world, overlay);
    assert!(
        card.min.cmpge(Vec2::ZERO).all() && card.max.cmple(Vec2::new(1280., 720.)).all(),
        "{card:?}"
    );
    assert!(!picking.should_block_lower && !picking.is_hoverable);
    assert!(card.width() > 240. && card.height() > 120., "{card:?}");
    let mut title = world.query::<(Entity, &Text, &bevy::text::TextLayoutInfo)>();
    let (entity, _, layout) = title
        .iter(world)
        .find(|(_, text, _)| text.0 == "Nachtfederplatten")
        .expect("item title");
    assert!(!layout.glyphs.is_empty());
    let label = bounds(world, entity);
    assert!(
        card.contains(label.min) && card.contains(label.max),
        "{label:?} clipped by {card:?}"
    );
}

#[test]
fn inspecting_the_worn_ring_keeps_the_socket_and_footer_clear() {
    use super::details::{Overlay, hover};
    use crate::tests::layout::{bounds, layout};
    use bevy::picking::hover::Hovered;

    let mut game = layout(UVec2::new(1920, 1080));
    let mut view = snapshot();
    view.me.inventory = vec![Item::Band];
    view.me.equipped = vec![Item::Band];
    show(&mut game, UpdateEvent::View(view));
    press(&mut game, "inventory", 0);
    game.update();
    let ring = control(&mut game, "equipment", 0).unwrap();
    let socket = bounds(game.world(), ring);
    let world = game.world_mut();
    world
        .query::<&mut Window>()
        .single_mut(world)
        .unwrap()
        .set_cursor_position(Some(socket.center()));
    game.add_systems(
        Update,
        (move |mut commands: Commands| {
            commands.entity(ring).insert(Hovered(true));
        })
        .before(hover),
    );
    game.update();
    game.update();
    let world = game.world_mut();
    let tooltip = world
        .query_filtered::<Entity, With<Overlay>>()
        .single(world)
        .expect("ring details");
    let panel = bounds(world, tooltip);
    assert!(panel.min.x > socket.max.x, "{panel:?} obscures {socket:?}");
    let (help, _) = world
        .query::<(Entity, &Text)>()
        .iter(world)
        .find(|(_, text)| text.0.starts_with("Ziehe Gegenstände"))
        .expect("bag help");
    let footer = bounds(world, help);
    assert!(panel.max.y < footer.min.y, "{panel:?} obscures {footer:?}");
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
