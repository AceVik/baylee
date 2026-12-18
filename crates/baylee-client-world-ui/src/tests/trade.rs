//! Consent, preview and local editing for item and gold offers.
use baylee_world_protocol::{
    Command as Intent, Event as UpdateEvent, Item, Member, Snapshot, Trade, TradeSide, Zone,
};
use uuid::Uuid;

use super::{app, client, control, press, sent, show, snapshot};
use crate::{hud::trade::Edit, input::Action};
use bevy::{
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
};

fn key(game: &mut App, logical_key: Key) {
    game.world_mut().write_message(KeyboardInput {
        key_code: KeyCode::Digit1,
        logical_key,
        state: ButtonState::Pressed,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    game.update();
}

fn two_players() -> Box<Snapshot> {
    let mut view = snapshot();
    view.party = vec![
        Member {
            id: view.me.id,
            name: "Sky".into(),
            zone: Zone::Town,
            ready: false,
            people: baylee_world_protocol::People::default(),
            battling: false,
        },
        Member {
            id: view.actors[0].id,
            name: "Rae".into(),
            zone: Zone::Town,
            ready: false,
            people: baylee_world_protocol::People::default(),
            battling: false,
        },
    ];
    view.me.inventory = vec![Item::Band, Item::Boots];
    view.me.equipped = vec![Item::Boots];
    view
}

#[test]
fn own_inventory_alone_determines_possible_offers_and_no_exchange_is_optimistic() {
    let mut game = app();
    let mut view = two_players();
    let other = view.party[1].id;
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "party", 0);
    assert!(control(&mut game, "trade", 0).is_none());
    press(&mut game, "trade", 1);
    press(&mut game, "trade-item", 0);
    assert!(control(&mut game, "trade-select", 1).is_none());
    press(&mut game, "trade-select", 0);
    press(&mut game, "trade-item", 1);
    for (index, receive) in (0u8..).zip([
        Item::Charm,
        Item::Mantle,
        Item::Pauldrons,
        Item::Crown,
        Item::Hood,
    ]) {
        let offer = control(&mut game, "trade-select", index).unwrap();
        assert_eq!(
            game.world().get::<Action>(offer),
            Some(&Action::Trade(Edit::Select(receive))),
            "only unequipped gear may be offered"
        );
    }
    // Expanded shop stock includes more equipment and materials. Cards
    // are never bag goods, including when a player has spare copies.
    let gifts = Item::ALL
        .into_iter()
        .filter(|&item| view.me.barter(Item::Band, item).is_some());
    for (index, item) in (0u8..).zip(gifts) {
        assert!(item.card().is_none());
        assert!(control(&mut game, "trade-select", index).is_some());
    }
    press(&mut game, "trade-select", 0);
    press(&mut game, "trade-review", 0);
    assert!(client(&game).outbox.is_empty());
    press(&mut game, "barter", 0);
    assert_eq!(
        sent(&mut game),
        Intent::Barter {
            with: other,
            give: Item::Band.into(),
            receive: Item::Charm.into()
        }
    );
    assert_eq!(client(&game).view.as_ref().unwrap().me, view.me);
    let id = Uuid::now_v7();
    view.trade = Some(Trade {
        id,
        other,
        give: Item::Band.into(),
        receive: Item::Charm.into(),
        outgoing: true,
    });
    show(&mut game, UpdateEvent::View(view.clone()));
    assert!(
        control(&mut game, "confirm", 0).is_none(),
        "sender cannot accept"
    );
    press(&mut game, "reject", 0);
    assert_eq!(
        sent(&mut game),
        Intent::Respond {
            offer: id,
            accept: false
        }
    );
    view.trade = None;
    view.party[1].zone = Zone::Forest;
    view.actors.retain(|actor| actor.id != other);
    show(&mut game, UpdateEvent::View(view));
    assert!(control(&mut game, "trade", 1).is_none());
    assert!(control(&mut game, "reject", 0).is_none());
}

#[test]
fn a_visible_non_party_player_can_receive_a_direct_offer() {
    let mut game = app();
    let mut view = two_players();
    let other = view.actors[0].id;
    view.party.clear();
    view.actors[0].at = view.me.at;
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "party", 0);
    press(&mut game, "nearby-player", 0);
    press(&mut game, "trade", 0);
    press(&mut game, "trade-item", 0);
    press(&mut game, "trade-select", 0);
    press(&mut game, "trade-item", 1);
    press(&mut game, "trade-select", 0);
    press(&mut game, "trade-review", 0);
    assert!(client(&game).outbox.is_empty());
    press(&mut game, "barter", 0);
    assert_eq!(
        sent(&mut game),
        Intent::Barter {
            with: other,
            give: Item::Band.into(),
            receive: Item::Charm.into(),
        }
    );
    assert_eq!(client(&game).view.as_ref().unwrap().me, view.me);
}

#[test]
fn a_recipient_outside_the_senders_party_can_only_accept_the_exact_live_offer_when_eligible() {
    let mut game = app();
    let mut view = two_players();
    let other = view.party[1].id;
    view.party.clear();
    for (give, receive) in [
        (Item::Boots, Item::Charm), // equipped
        (Item::Band, Item::Boots),  // already owned
        (Item::Charm, Item::Band),  // unowned
    ] {
        let id = Uuid::now_v7();
        view.trade = Some(Trade {
            id,
            other,
            give: give.into(),
            receive: receive.into(),
            outgoing: false,
        });
        show(&mut game, UpdateEvent::View(view.clone()));
        press(&mut game, "confirm", 0);
        assert!(client(&game).outbox.is_empty());
        press(&mut game, "reject", 0);
        assert_eq!(
            sent(&mut game),
            Intent::Respond {
                offer: id,
                accept: false
            }
        );
    }
    let id = Uuid::now_v7();
    view.trade = Some(Trade {
        id,
        other,
        give: Item::Band.into(),
        receive: Item::Charm.into(),
        outgoing: false,
    });
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "confirm", 0);
    assert_eq!(
        sent(&mut game),
        Intent::Respond {
            offer: id,
            accept: true
        }
    );
    assert_eq!(client(&game).view.as_ref().unwrap().me, view.me);
    view.trade = None;
    view.me.inventory = vec![Item::Boots, Item::Charm];
    show(&mut game, UpdateEvent::View(view));
    assert!(control(&mut game, "confirm", 0).is_none());
}

#[test]
fn a_gold_only_gift_needs_no_items_and_preserves_the_purse_until_confirmation() {
    let mut game = app();
    let mut view = two_players();
    view.me.inventory.clear();
    view.me.equipped.clear();
    let with = view.party[1].id;
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "party", 0);
    press(&mut game, "trade", 1);
    assert!(control(&mut game, "trade-review", 0).is_none());
    assert!(control(&mut game, "trade-item", 0).is_none());
    press(&mut game, "trade-gold", 0);
    for digit in ["1", "3"] {
        key(&mut game, Key::Character(digit.into()));
    }
    assert!(control(&mut game, "trade-done", 0).is_none());
    key(&mut game, Key::Enter);
    key(&mut game, Key::Backspace);
    press(&mut game, "trade-done", 0);
    assert!(control(&mut game, "trade-gold", 1).is_none());
    press(&mut game, "trade-gold", 0);
    press(&mut game, "trade-all", 0);
    press(&mut game, "trade-step", 1);
    key(&mut game, Key::Enter);
    press(&mut game, "trade-gold", 0);
    press(&mut game, "trade-clear", 0);
    key(&mut game, Key::Escape);
    press(&mut game, "trade-review", 0);
    assert!(client(&game).outbox.is_empty());
    press(&mut game, "barter", 0);
    assert_eq!(
        sent(&mut game),
        Intent::Barter {
            with,
            give: TradeSide::gold(view.me.gold - 1),
            receive: TradeSide::default(),
        }
    );
    assert_eq!(client(&game).view.as_ref().unwrap().me, view.me);
}

#[test]
fn an_item_can_be_sold_for_an_exact_amount_without_inspecting_the_other_purse() {
    let mut game = app();
    let view = two_players();
    let with = view.party[1].id;
    show(&mut game, UpdateEvent::View(view));
    press(&mut game, "party", 0);
    press(&mut game, "trade", 1);
    press(&mut game, "trade-gold", 1);
    for digit in ["1", "0", "7"] {
        key(&mut game, Key::Character(digit.into()));
    }
    key(&mut game, Key::Enter);
    assert!(control(&mut game, "trade-review", 0).is_none());
    press(&mut game, "trade-item", 0);
    press(&mut game, "trade-select", 0);
    press(&mut game, "trade-review", 0);
    press(&mut game, "barter", 0);
    assert_eq!(
        sent(&mut game),
        Intent::Barter {
            with,
            give: Item::Band.into(),
            receive: TradeSide::gold(107),
        }
    );
}

#[test]
fn incoming_gold_terms_check_the_current_balance_and_allow_an_empty_payment() {
    let mut game = app();
    let mut view = two_players();
    let id = Uuid::now_v7();
    view.trade = Some(Trade {
        id,
        other: view.party[1].id,
        outgoing: false,
        give: TradeSide::gold(view.me.gold + 1),
        receive: Item::Charm.into(),
    });
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "confirm", 0);
    assert!(client(&game).outbox.is_empty());
    let gift = Uuid::now_v7();
    view.trade = Some(Trade {
        id: gift,
        other: view.party[1].id,
        outgoing: false,
        give: TradeSide::default(),
        receive: TradeSide::gold(22),
    });
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "confirm", 0);
    assert_eq!(
        sent(&mut game),
        Intent::Respond {
            offer: gift,
            accept: true
        }
    );
    assert_eq!(client(&game).view.as_ref().unwrap().me, view.me);
}
