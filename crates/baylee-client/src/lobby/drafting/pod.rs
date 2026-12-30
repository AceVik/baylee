//! The waiting pod: who sits where, and who starts it.
use super::act::Action;
use super::bits::{Page, chair, clipped, column, disc, label, notice, row};
use super::desk::Ask;
use super::pack::NAME;
use super::page::notices;
use crate::hud::glyph;
use crate::lobby::{decks::shortened, orders};
use crate::shellkit::tokens;
use crate::shellkit::{
    controls::{self, Live, Weight},
    px_fixed,
};
use baylee_cards::draft::{DraftTable, ProductKind};
use baylee_client_core::{i18n::Phrase, social::ChatPhrase};
use bevy::prelude::*;

pub(super) fn draw(c: &mut Commands, panel: Entity, page: Page, table: &DraftTable) {
    let kit = page.kit;
    let head = row(c, panel, page, false);
    super::bits::button(
        c,
        head,
        page,
        page.say(Phrase::DraftLeave),
        (Weight::Ghost, Live::Yes),
        Action::Ask(Ask::Leave),
        "leave",
    );
    if table.room.locked {
        super::bits::mark(c, head, page, glyph::LOCK, kit.m.text);
    }
    let name = shortened(&table.room.name, NAME);
    label(c, head, page, &name, kit.m.head, tokens::INK);
    if let Some(packs) = packs(page, table) {
        label(c, head, page, &packs, kit.m.small, tokens::MUTED);
    }
    super::bits::grow(c, head);
    if table.host {
        super::bits::button(
            c,
            head,
            page,
            page.say(Phrase::DraftStart),
            (Weight::Primary, page.free()),
            Action::Start,
            "start",
        );
    }
    notices(c, panel, page);

    // Four chairs beside each other, whatever the pod's size: two rows of a
    // full pod mirror each other.
    let wide = if page.phone() || !page.one_column() {
        4
    } else {
        2
    };
    let air = kit.m.gap;
    let seats = column(c, panel, air);
    c.entity(seats).entry::<Node>().and_modify(move |mut n| {
        n.width = percent(100);
        n.max_width = px_fixed(960.);
        n.align_self = AlignSelf::Center;
        n.margin = UiRect::vertical(px_fixed(air));
    });
    let all: Vec<usize> = (0..table.room.seats).collect();
    for line in all.chunks(wide) {
        let line_row = row(c, seats, page, false);
        for &seat in line {
            chip(c, line_row, page, table, seat);
        }
    }
    let foot = column(c, panel, 4.);
    c.entity(foot).entry::<Node>().and_modify(|mut n| {
        n.align_items = AlignItems::Center;
        n.width = percent(100);
    });
    if table.room.players.len() < table.room.seats {
        notice(
            c,
            foot,
            page,
            page.say(Phrase::DraftHouseFills),
            tokens::MUTED,
        );
    }
    if !table.host {
        notice(c, foot, page, page.say(Phrase::DraftWaiting), tokens::INK);
    }
    // Opens the list of friends, where each has "Invite to my table".
    if page.state.draft_takes_friends().is_some() {
        let ask = controls::button_with_icon(
            c,
            kit,
            glyph::USER_PLUS,
            ChatPhrase::InviteFriendButton.text(page.lang()),
            Weight::Secondary,
            Live::Yes,
            None,
            (crate::social::drawer::DrawerPress::Toggle, InvitesFriends),
        );
        orders::stop(c, ask, &orders::DRAFT, "friends");
        c.entity(foot).add_child(ask);
    }
}

/// The button that opens the list of friends.
#[derive(Component)]
pub(super) struct InvitesFriends;

/// A gateway without chat has no list of friends to open, and a guest has
/// nobody on it.
pub(super) fn friends_need_the_chat(
    host: Option<Res<crate::social::SocialHost>>,
    buttons: Query<Entity, With<InvitesFriends>>,
    mut commands: Commands,
) {
    if host.is_some_and(|host| host.machine().is_some_and(|chat| !chat.me().guest)) {
        return;
    }
    for button in &buttons {
        commands.entity(button).despawn();
    }
}

/// What the pod opens: the set, and how many packs of how many cards.
fn packs(page: Page, table: &DraftTable) -> Option<String> {
    let product = table.room.product.as_ref()?;
    let shelf = &page.state.draft.shelf;
    let set = product
        .set
        .as_deref()
        .and_then(|code| shelf.get(code))
        .filter(|_| {
            matches!(
                product.kind,
                ProductKind::Booster | ProductKind::Edition | ProductKind::Sealed
            )
        });
    let (packs, size) = match (set, product.kind) {
        (Some(set), ProductKind::Sealed) => (6, set.size),
        (Some(set), _) => (set.packs, set.size),
        (None, ProductKind::Edition) => (6, 8),
        (None, ProductKind::Baylee | ProductKind::Cube) => (3, 15),
        (None, _) => return product.name.clone(),
    };
    let packs =
        Phrase::DraftPacksOf.fill_count(page.lang(), usize::from(size), &[&packs.to_string()]);
    Some(
        match product.name.as_ref().filter(|n| **n != table.room.name) {
            Some(name) => format!("{name} · {packs}"),
            None => packs,
        },
    )
}

fn chip(c: &mut Commands, parent: Entity, page: Page, table: &DraftTable, seat: usize) {
    let kit = page.kit;
    let taken = seat < table.room.players.len();
    let own = page.state.draft.own_chair(page.state) == Some(seat);
    let face = c
        .spawn((
            Node {
                flex_grow: 1.,
                flex_basis: px_fixed(0.),
                min_width: px_fixed(0.),
                height: px_fixed(kit.m.scaled(44.)),
                align_items: AlignItems::Center,
                column_gap: px_fixed(8.),
                padding: UiRect::horizontal(px_fixed(10.)),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(px_fixed(10.)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tokens::CONTROL),
            BorderColor::all(if own { tokens::ACCENT } else { Color::NONE }),
            Pickable::IGNORE,
        ))
        .id();
    c.entity(parent).add_child(face);
    disc(c, face, page, 24., &(seat + 1).to_string(), own, false);
    if taken {
        clipped(
            c,
            face,
            page,
            &chair(&table.room, seat),
            kit.m.text,
            tokens::INK,
        );
        if seat == 0 {
            label(
                c,
                face,
                page,
                page.say(Phrase::DraftHost),
                kit.m.small,
                tokens::MUTED,
            );
        }
    } else {
        label(
            c,
            face,
            page,
            page.say(Phrase::DraftChairOpen),
            kit.m.text,
            tokens::MUTED,
        );
    }
}
