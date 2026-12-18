use super::*;
use crate::tests::{app, control, press, show, snapshot};
use baylee_world_protocol::{Event as UpdateEvent, Zone};
use bevy::prelude::{App, Entity, KeyCode};
use uuid::Uuid;

fn sent(game: &mut App) -> Option<MarketCommand> {
    let c = &mut game.world_mut().resource_mut::<WorldClient>();
    c.outbox.pop_front().map(|message| match message {
        Command::Market(action) => action,
        _ => panic!("unexpected command"),
    })
}

fn open(game: &mut App, market: MarketView) {
    press(game, "inventory", 0);
    press(game, "market", 0);
    assert_eq!(sent(game), Some(MarketCommand::Browse));
    show(game, UpdateEvent::Market(market));
}

fn listing(mine: bool) -> Listing {
    Listing {
        id: Uuid::now_v7(),
        price: 2,
        prize: Prize::Gear(Item::Band),
        mine,
    }
}

#[test]
fn both_districts_can_trade_and_leaving_town_discards_late_quotes() {
    for zone in [Zone::Capital, Zone::Harbor] {
        let mut game = app();
        let mut view = snapshot();
        view.me.zone = zone;
        show(&mut game, UpdateEvent::View(view.clone()));
        open(&mut game, MarketView::default());
        assert!(control(&mut game, "market-refresh", 0).is_some());
        assert!(game.world().resource::<WorldClient>().market.is_some());
        view.me.zone = Zone::Ridge;
        show(&mut game, UpdateEvent::View(view));
        show(&mut game, UpdateEvent::Market(MarketView::default()));
        assert!(game.world().resource::<WorldClient>().market.is_none());
        assert!(control(&mut game, "market-refresh", 0).is_none());
    }
}

#[test]
fn a_confirmation_is_bound_to_the_reviewed_price_and_consumed_once() {
    let mut view = snapshot();
    assert!(view.me.grant(Item::Boots));
    let mut client = WorldClient::default();
    client.apply(UpdateEvent::View(view));
    client.apply(UpdateEvent::Market(MarketView::default()));
    let mut draft = MarketDraft::default();
    draft.apply(&mut client, MarketAction::Tab(Tab::Sell));
    draft.apply(&mut client, MarketAction::Pick(Entry::Bag(0, Item::Boots)));
    let previous = draft.order.unwrap();
    draft.apply(&mut client, MarketAction::Adjust(1000));
    let current = draft.order.unwrap();
    draft.apply(&mut client, MarketAction::Confirm(previous));
    assert!(client.outbox.is_empty());
    draft.apply(&mut client, MarketAction::Confirm(current));
    draft.apply(&mut client, MarketAction::Confirm(current));
    assert_eq!(
        client.outbox,
        [Command::Market(MarketCommand::ListGear {
            slot: 0,
            item: Item::Boots,
            price: current.price,
        })]
    );
}

#[test]
fn sell_tab_stays_in_place_and_selected_while_the_market_loads() {
    use crate::tests::layout::{bounds, layout, one_line};
    use bevy::prelude::UVec2;
    let mut game = layout(UVec2::new(1920, 1080));
    let mut view = snapshot();
    view.me.gold = 7;
    assert!(view.me.grant(Item::Band));
    show(&mut game, UpdateEvent::View(view));
    press(&mut game, "inventory", 0);
    press(&mut game, "market", 0);
    assert_eq!(sent(&mut game), Some(MarketCommand::Browse));
    game.update();
    let sell = control(&mut game, "market-tab", 1).unwrap();
    let before = bounds(game.world(), sell);
    press(&mut game, "market-tab", 1);
    assert_eq!(sent(&mut game), None);
    show(&mut game, UpdateEvent::Market(MarketView::default()));
    press(&mut game, "market-row", 0);
    press(&mut game, "market-price", 5);
    game.update();
    let sell = control(&mut game, "market-tab", 1).unwrap();
    let after = bounds(game.world(), sell);
    assert!(
        (before.center().y - after.center().y).abs() <= 1.,
        "{before:?} {after:?}"
    );
    one_line(&mut game, "7 Gold");
    one_line(&mut game, "12 Gold");
}

#[test]
fn keyboard_entry_paginates_and_cannot_buy_with_insufficient_gold() {
    use bevy::input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    };
    let mut game = app();
    show(&mut game, UpdateEvent::View(snapshot()));
    game.world_mut().write_message(KeyboardInput {
        key_code: KeyCode::KeyH,
        logical_key: Key::Character("h".into()),
        state: ButtonState::Pressed,
        text: Some("h".into()),
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    game.update();
    assert_eq!(sent(&mut game), Some(MarketCommand::Browse));
    let mut listings: Vec<_> = (0..=PAGE_SIZE).map(|_| listing(false)).collect();
    listings[PAGE_SIZE].price = MARKET_MAX_PRICE;
    show(
        &mut game,
        UpdateEvent::Market(MarketView {
            listings,
            proceeds: 0,
        }),
    );
    press(&mut game, "market-next", 0);
    press(&mut game, "market-row", 0);
    assert!(control(&mut game, "market-confirm", 0).is_none());
    press(&mut game, "market-cancel", 0);
    press(&mut game, "market-back", 0);
    assert!(control(&mut game, "market-next", 0).is_some());
    assert_eq!(sent(&mut game), None);
}

#[test]
fn reclaim_needs_free_space_and_selling_stops_at_five_offers() {
    let mut view = snapshot();
    for _ in 0..baylee_world_protocol::BAG_SIZE {
        assert!(view.me.grant(Item::Boots));
    }
    let market = MarketView {
        listings: (0..MARKET_OWN_LIMIT).map(|_| listing(true)).collect(),
        proceeds: 0,
    };
    let reclaim = Order {
        entry: Entry::Offer(market.listings[0]),
        price: 2,
    };
    assert!(!reclaim.room(&view.me));
    assert_eq!(reclaim.command(&view.me, &market), None);
    let list = Order {
        entry: Entry::Bag(0, Item::Boots),
        price: 9,
    };
    assert_eq!(list.command(&view.me, &market), None);
}
#[test]
fn buy_requires_the_same_offer_on_confirmation_and_never_uses_local_gold() {
    let mut game = app();
    let view = snapshot();
    show(&mut game, UpdateEvent::View(view.clone()));
    let offer = listing(false);
    let mut market = MarketView {
        listings: vec![offer],
        proceeds: 0,
    };
    open(&mut game, market.clone());
    press(&mut game, "market-row", 0);
    assert_eq!(sent(&mut game), None);
    let replacement = listing(false);
    market.listings[0] = replacement;
    show(&mut game, UpdateEvent::Market(market));
    assert!(control(&mut game, "market-confirm", 0).is_none());
    press(&mut game, "market-cancel", 0);
    press(&mut game, "market-row", 0);
    press(&mut game, "market-confirm", 0);
    assert_eq!(sent(&mut game), Some(MarketCommand::Buy(replacement.id)));
    assert!(control(&mut game, "market-confirm", 0).is_none());
    assert_eq!(
        game.world()
            .resource::<WorldClient>()
            .view
            .as_ref()
            .unwrap()
            .me,
        view.me
    );
}

#[test]
fn selling_selects_one_exact_bag_slot_or_spare_card_then_waits_for_the_realm() {
    let mut game = app();
    let mut view = snapshot();
    assert!(view.me.grant(Item::Boots));
    assert!(view.me.grant_card(1));
    show(&mut game, UpdateEvent::View(view));
    open(&mut game, MarketView::default());
    press(&mut game, "market-tab", 1);
    press(&mut game, "market-row", 0);
    press(&mut game, "market-price", 0);
    press(&mut game, "market-price", 5);
    assert_eq!(sent(&mut game), None);
    press(&mut game, "market-confirm", 0);
    assert_eq!(
        sent(&mut game),
        Some(MarketCommand::ListGear {
            slot: 0,
            item: Item::Boots,
            price: 11
        })
    );
    show(&mut game, UpdateEvent::Market(MarketView::default()));
    press(&mut game, "market-tab", 1);
    press(&mut game, "market-row", 1);
    press(&mut game, "market-confirm", 0);
    assert_eq!(
        sent(&mut game),
        Some(MarketCommand::ListCard {
            index: 1,
            price: decks::sale_price(1)
        })
    );
}

#[test]
fn reclaim_and_collect_use_the_private_view_and_leave_it_behind_on_travel() {
    let mut game = app();
    let mut view = snapshot();
    show(&mut game, UpdateEvent::View(view.clone()));
    let mine = listing(true);
    let market = MarketView {
        listings: vec![mine],
        proceeds: 50,
    };
    open(&mut game, market.clone());
    press(&mut game, "market-tab", 2);
    press(&mut game, "market-row", 0);
    press(&mut game, "market-confirm", 0);
    assert_eq!(sent(&mut game), Some(MarketCommand::Cancel(mine.id)));
    show(&mut game, UpdateEvent::Market(market.clone()));
    press(&mut game, "market-collect", 0);
    assert_eq!(sent(&mut game), Some(MarketCommand::Collect));
    view.me.zone = Zone::Forest;
    show(&mut game, UpdateEvent::View(view));
    show(&mut game, UpdateEvent::Market(market));
    assert!(game.world().resource::<WorldClient>().market.is_none());
    assert!(control(&mut game, "market-refresh", 0).is_none());
    assert_eq!(sent(&mut game), None);
}
