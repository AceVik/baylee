//! Both directions of the private, consent-based equipment swap.
use baylee_world_protocol::{
    Command as Intent, Event as UpdateEvent, Item, Member, Snapshot, Trade, Zone,
};
use uuid::Uuid;

use super::{app, client, control, press, sent, show, snapshot};
use crate::input::Action;

fn two_players() -> Box<Snapshot> {
    let mut view = snapshot();
    view.party = vec![
        Member {
            id: view.me.id,
            name: "Sky".into(),
            zone: Zone::Town,
            ready: false,
            people: Default::default(),
            battling: false,
        },
        Member {
            id: view.actors[0].id,
            name: "Rae".into(),
            zone: Zone::Town,
            ready: false,
            people: Default::default(),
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
    for (index, receive) in (0u8..).zip([
        Item::Charm,
        Item::Mantle,
        Item::Pauldrons,
        Item::Crown,
        Item::Hood,
    ]) {
        let offer = control(&mut game, "barter", index).unwrap();
        assert_eq!(
            game.world().get::<Action>(offer),
            Some(&Action::Send(Intent::Barter {
                with: other,
                give: Item::Band,
                receive
            })),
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
        assert!(control(&mut game, "barter", index).is_some());
    }
    assert!(client(&game).outbox.is_empty());
    press(&mut game, "barter", 0);
    assert_eq!(
        sent(&mut game),
        Intent::Barter {
            with: other,
            give: Item::Band,
            receive: Item::Charm
        }
    );
    assert_eq!(client(&game).view.as_ref().unwrap().me, view.me);
    let id = Uuid::now_v7();
    view.trade = Some(Trade {
        id,
        other,
        give: Item::Band,
        receive: Item::Charm,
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
    assert!(client(&game).outbox.is_empty());
    press(&mut game, "barter", 0);
    assert_eq!(
        sent(&mut game),
        Intent::Barter {
            with: other,
            give: Item::Band,
            receive: Item::Charm,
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
            give,
            receive,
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
        give: Item::Band,
        receive: Item::Charm,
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
