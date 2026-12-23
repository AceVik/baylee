//! Collection navigation around the common reward surface.
use super::{
    Action, Body, Book, Kit, MODAL_KEY, ORDER, Phrase, Root, Scroller, SheetHeader, SheetSurface,
    Stop, Weight, api, label, surfaces,
};
use crate::shellkit::tokens::dusk as tokens;
use crate::{hud::glyph, reward};
use bevy::prelude::*;

pub(super) fn dialog(c: &mut Commands, kit: Kit) -> reward::Dialog {
    let header = SheetHeader::new(Phrase::AdventGallery.text(kit.lang()))
        .icon_colored('\u{f06b}', tokens::GOLD)
        .close((Action::Close, Stop::new(ORDER.name, "close")));
    let dialog = reward::dialog(
        c,
        kit,
        header,
        crate::social::window::G_PANEL + 86,
        Scroller,
    );
    c.entity(dialog.sheet).insert(SheetSurface);
    c.entity(dialog.body).insert(Body);
    c.entity(dialog.root).insert((
        Root,
        surfaces::ModalKey(MODAL_KEY),
        DespawnOnExit(crate::DuelPhase::Closed),
    ));
    dialog
}

pub(super) fn item_view(c: &mut Commands, parent: Entity, kit: Kit, book: &Book, id: api::Id) {
    if let Some(item) = book.inventory.iter().find(|r| r.id == id) {
        reward::show(c, parent, kit, item, Some(book));
        return;
    }
    // An expired or revoked item should not read as an endless download.
    let message = if book.inventory_loaded() || book.inventory_error().is_some() {
        Phrase::DeckAppearanceUnavailable
    } else {
        Phrase::AdventLoading
    };
    label(c, parent, kit, message.text(kit.lang()), tokens::MUTED);
}

pub(super) fn footer(c: &mut Commands, foot: Entity, kit: Kit, book: &Book, id: api::Id) {
    let item = book.inventory.iter().find(|r| r.id == id);
    let mut add = |icon, phrase, weight, press, key| {
        reward::action(
            c,
            foot,
            kit,
            icon,
            phrase,
            weight,
            (press, Stop::new(ORDER.name, key)),
        );
    };
    if item.is_some() {
        add(
            glyph::LIBRARY,
            Phrase::AdventApplyDeck,
            Weight::Gold,
            Action::Deck,
            "deck",
        );
    }
    add(
        '\u{f06b}',
        Phrase::AdventOpenCollection,
        Weight::Secondary,
        Action::Gallery,
        "gallery",
    );
    if let Some(api::collection::Source::Advent { year, door }) = item.map(|entry| entry.source)
        && (1..=24).contains(&door)
        && book.year() == year
        && book.released()
        && book
            .door(door)
            .is_some_and(|d| d.state == api::DoorState::Claimed)
    {
        add(
            '\u{f2ea}',
            Phrase::AdventPlayAgain,
            Weight::Secondary,
            Action::PlayDoor { door, replay: true },
            "play",
        );
    }
    if book.released() {
        add(
            glyph::CALENDAR,
            Phrase::AdventBackCalendar,
            Weight::Ghost,
            Action::Calendar,
            "calendar",
        );
    }
    if book.image_error(id).is_some()
        || book.inventory_error().is_some()
        || (item.is_none() && book.inventory_loaded())
    {
        add(
            glyph::REFRESH,
            Phrase::AdventRetry,
            Weight::Secondary,
            Action::Retry,
            "retry",
        );
    }
}
