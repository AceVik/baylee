//! The command zone is one zone drawn as one place per commander, and a
//! seat that has none is drawn no place at all.
//!
//! Three claims, and the middle one is the only one a reader might not
//! expect: nothing *reflows*. A pile stands where its own kind stands, so
//! a seat with a single commander shows one slot and bare table where the
//! second would be, rather than sliding the graveyard over to close the
//! gap. Commanders are fixed before the first turn (CR 903.3), so a
//! seat's set of slots is the same on the last turn as on the first.

use super::*;

fn slots(view: &PlayerView) -> Vec<PileKind> {
    zone_piles(view, PlayerId::new(0))
        .into_iter()
        .map(|p| p.kind)
        .collect()
}

#[test]
fn a_seat_with_no_commander_is_drawn_no_command_zone() {
    let view = ViewBuilder::new(2).build();
    assert_eq!(
        slots(&view),
        vec![PileKind::Library, PileKind::Graveyard, PileKind::Exile],
        "a deck with no commander has no zone to draw"
    );
}

#[test]
fn one_commander_is_one_slot_and_two_are_two() {
    let first = printed(1, 0, "Sidar Kondo", 11);
    let second = printed(2, 0, "Tana", 12);
    let one = ViewBuilder::new(2)
        .with_commanders(0, &[&first])
        .with_command(0, vec![first.clone()])
        .build();
    assert_eq!(
        slots(&one),
        vec![
            PileKind::Library,
            PileKind::Graveyard,
            PileKind::Exile,
            PileKind::Command
        ]
    );

    let two = ViewBuilder::new(2)
        .with_commanders(0, &[&first, &second])
        .with_command(0, vec![first.clone(), second.clone()])
        .build();
    assert_eq!(
        slots(&two),
        vec![
            PileKind::Library,
            PileKind::Graveyard,
            PileKind::Exile,
            PileKind::Command,
            PileKind::Command2
        ]
    );
}

/// Each partner lies on its own slot, and the second one is matched
/// by handle rather than by position: an `ObjectId` survives the
/// moves that make a card a new object (CR 400.7), so a partner that
/// dies, goes home and comes back down lands on the slot it left.
#[test]
fn each_partner_lies_on_its_own_slot() {
    let first = printed(1, 0, "Sidar Kondo", 11);
    let second = printed(2, 0, "Tana", 12);
    // Listed second-first, which is what a command zone looks like
    // after the first one has been cast and has come back.
    let view = ViewBuilder::new(2)
        .with_commanders(0, &[&first, &second])
        .with_command(0, vec![second.clone(), first.clone()])
        .build();
    let piles = zone_piles(&view, PlayerId::new(0));
    let at = |kind| {
        piles
            .iter()
            .find(|p| p.kind == kind)
            .expect("the slot is drawn")
            .clone()
    };
    assert_eq!(at(PileKind::Command).top, Some(first.id));
    assert_eq!(at(PileKind::Command).count, 1);
    assert_eq!(at(PileKind::Command2).top, Some(second.id));
    assert_eq!(at(PileKind::Command2).count, 1);
}

/// A commander that is on the battlefield leaves its slot empty, and
/// the slot is still there: the zone exists whether or not a card is
/// in it, the commander can return to it (CR 903.9), and the
/// uncovered mark is exactly the signal "your commander is out".
#[test]
fn a_commander_on_the_battlefield_leaves_its_slot_standing_and_empty() {
    let first = printed(1, 0, "Sidar Kondo", 11);
    let view = ViewBuilder::new(2).with_commanders(0, &[&first]).build();
    let piles = zone_piles(&view, PlayerId::new(0));
    let command = piles
        .iter()
        .find(|p| p.kind == PileKind::Command)
        .expect("the slot is still drawn");
    assert_eq!(command.count, 0);
    assert_eq!(command.top, None);
}

/// A commander's slot says what it costs more to cast from there: `{2}`
/// for each time it has been cast from the command zone (CR 903.8, as the
/// view counts them), each partner's its own, and also while the commander
/// is on the battlefield and its slot empty. A slot only an emblem made
/// says nothing, and neither does any other pile.
#[test]
fn a_command_slot_says_its_commanders_tax() {
    let first = printed(1, 0, "Sidar Kondo", 11);
    let second = printed(2, 0, "Tana", 12);
    // The first is out, cast twice; the second at home and never cast.
    let mut view = ViewBuilder::new(2)
        .with_commanders(0, &[&first, &second])
        .with_command(0, vec![second.clone()])
        .build();
    view.seats[0].commanders[0].casts = 2;
    let piles = zone_piles(&view, PlayerId::new(0));
    let tax = |kind| {
        piles
            .iter()
            .find(|p| p.kind == kind)
            .expect("the pile is drawn")
            .tax
    };
    assert_eq!(tax(PileKind::Command), Some(4), "cast twice, and out");
    assert_eq!(tax(PileKind::Command2), Some(0), "each partner's own");
    assert_eq!(tax(PileKind::Library), None);
    assert_eq!(tax(PileKind::Exile), None);

    let mut dungeon = token(3, 0, "Lost Mine of Phandelver", 0, 0);
    dungeon.types = TypeSet::DUNGEON;
    let bare = ViewBuilder::new(2).with_command(0, vec![dungeon]).build();
    let slot = zone_piles(&bare, PlayerId::new(0))
        .into_iter()
        .find(|p| p.kind == PileKind::Command)
        .expect("a dungeon's slot is drawn");
    assert_eq!(slot.tax, None, "no commander, no tax");
}

/// Rules emblems live in the command zone (CR 114), but are rendered on
/// their own dedicated strip above the player's battlefield rather than
/// stacked inside the command-zone pile.
#[test]
fn emblems_stay_out_of_the_command_pile_and_appear_in_emblems_of() {
    let first = printed(1, 0, "Sidar Kondo", 11);
    let second = printed(2, 0, "Tana", 12);
    let mut emblem = token(3, 0, "Venser, the Sojourner", 0, 0);
    emblem.types = TypeSet::EMPTY;
    emblem.power = None;
    emblem.toughness = None;

    let bare = ViewBuilder::new(2)
        .with_command(0, vec![emblem.clone()])
        .build();
    assert!(
        !slots(&bare).contains(&PileKind::Command),
        "a seat with only an emblem has no command-zone card pile"
    );
    assert_eq!(emblems_of(&bare, PlayerId::new(0)).len(), 1);
    assert_eq!(emblems_of(&bare, PlayerId::new(0))[0].id, emblem.id);

    let view = ViewBuilder::new(2)
        .with_commanders(0, &[&first, &second])
        .with_command(0, vec![first.clone(), emblem.clone(), second.clone()])
        .build();
    let piles = zone_piles(&view, PlayerId::new(0));
    let count = |kind| {
        piles
            .iter()
            .find(|p| p.kind == kind)
            .expect("the slot is drawn")
            .count
    };
    assert_eq!(
        count(PileKind::Command),
        1,
        "only the commander stays in the command pile; the emblem moves above the battlefield"
    );
    assert_eq!(count(PileKind::Command2), 1);
    assert_eq!(emblems_of(&view, PlayerId::new(0)).len(), 1);
}

#[test]
fn commanders_remain_single_cards_when_hovered() {
    let first = printed(1, 0, "Sidar Kondo", 11);
    let second = printed(2, 0, "Tana", 12);
    let view = ViewBuilder::new(2)
        .with_commanders(0, &[&first, &second])
        .with_command(0, vec![first.clone(), second.clone()])
        .build();
    for pile in zone_piles(&view, PlayerId::new(0)) {
        if matches!(pile.kind, PileKind::Command | PileKind::Command2) {
            assert!(pile.fan.is_empty() && pile.rest.is_none());
            assert!(pile.top.is_some());
        }
    }
}

#[test]
fn a_dungeon_in_a_non_commander_game_shows_the_command_slot() {
    let mut dungeon = token(9, 0, "Lost Mine of Phandelver — Cave Entrance", 0, 0);
    dungeon.types = TypeSet::DUNGEON;
    let view = ViewBuilder::new(2)
        .with_command(0, vec![dungeon.clone()])
        .build();
    let piles = zone_piles(&view, PlayerId::new(0));
    let command = piles
        .iter()
        .find(|p| p.kind == PileKind::Command)
        .expect("command slot is shown when a dungeon is in the command zone");
    assert_eq!(command.count, 1);
    assert_eq!(command.top, Some(dungeon.id));
    assert_eq!(
        command.name.as_deref(),
        Some("Lost Mine of Phandelver — Cave Entrance")
    );
}

#[test]
fn a_visible_native_command_object_keeps_its_portrait_identity() {
    let mut potion = token(90, 0, "Mana Draught", 0, 0);
    potion.token = Some(8);
    let expected = Some(ImageKey::token(8, ArtSize::Small));
    let view = ViewBuilder::new(2)
        .with_command(0, vec![potion.clone()])
        .build();
    let piles = zone_piles(&view, PlayerId::new(0));
    let command = piles.iter().find(|p| p.kind == PileKind::Command).unwrap();
    assert_eq!(command.art, expected);
    assert_eq!(fanned(&potion).art, expected);

    potion.status = ObjectStatus::FACE_DOWN;
    assert!(
        zone_art(&potion).is_none(),
        "a hidden token identity is not illustrated"
    );
    potion.status = ObjectStatus::default();
    potion.token = None;
    assert!(
        zone_art(&potion).is_none(),
        "a name cannot invent an identity"
    );
    let card = printed(91, 0, "Ordinary card", 0);
    assert_eq!(
        zone_art(&card),
        card.card.map(|c| ImageKey::of(c, ArtSize::Small))
    );
}
