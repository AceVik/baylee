//! The rail: every pile at the table that can be looked through, down the
//! left side of the dialog, seat by seat and this seat's first.
//!
//! A press on a pile shows it alone; the box at its end adds it to what is
//! shown. What nobody may look through is a number beside the seat's name:
//! its library and its hand (CR 401.3, 402.3).

use super::footer::spawn_tab_fact;
#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use crate::hud::tray::bar::zone_mark;
use baylee_client_core::browser::frame::Rail;

/// A pile on the rail: a press shows it alone. `None` shows every pile.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct TrayPile {
    /// The pile.
    pub zone: Option<BrowseZone>,
}

/// The rail's own scrolling list.
#[derive(Component)]
pub struct TrayRail;

/// A pile's row, and a seat's name over its own.
const ROW: f32 = 26.0;
const NAME: f32 = 26.0;
/// A pile's row on the narrow rail: a mark over a number.
const MARK: f32 = 38.0;

/// One row, before it is drawn.
struct Pile {
    zone: Option<BrowseZone>,
    name: String,
    count: Option<usize>,
    /// The list shows it.
    shown: bool,
    /// The question offers nothing from it.
    rests: bool,
}

impl Drawing<'_> {
    fn pile(&self, zone: BrowseZone) -> Pile {
        let browser = self.browser;
        Pile {
            zone: Some(zone),
            name: zone
                .label_in(self.view, self.interaction)
                .text(self.lang)
                .to_owned(),
            count: Some(browser.tab_count(zone, self.view)),
            shown: browser.peek().map_or_else(
                || browser.is_ticked(zone) || browser.locked() == Some(zone),
                |peek| peek == zone,
            ),
            rests: self.answering().is_some()
                && !browser.offers_from(zone, self.view, self.interaction),
        }
    }
}

/// The most the rail asks of a dialog that is no higher than it needs: more
/// piles than this are scrolled.
const MOST: f32 = 420.0;

/// How high the rail stands with every pile in sight.
pub(super) fn rail_high(browser: &Browser, view: &PlayerView, kind: Rail) -> f32 {
    let narrow = kind == Rail::Marks;
    let zones = browser.zones(view);
    let all = usize::from(browser.locked().is_none() && zones.len() > 1);
    #[expect(clippy::cast_precision_loss)] // a table's piles and seats
    let (piles, seats) = ((zones.len() + all) as f32, view.seats.len() as f32);
    let (pile, seat) = if narrow {
        (MARK, 22.0)
    } else {
        (ROW, NAME + 6.0)
    };
    (piles * tall(pile) + seats * seat + 2.0 * air(8.0)).min(MOST)
}

pub(super) fn spawn_rail(commands: &mut Commands, d: &Drawing<'_>, kind: Rail) -> Entity {
    let list = commands
        .spawn((
            TrayRail,
            Node {
                width: px(kind.width()),
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.0,
                min_height: px(0),
                padding: UiRect::vertical(px(air(8.0))),
                border: UiRect::right(px(1)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            BorderColor::all(palette::DIALOG_LINE),
            crate::hud::scroll::Scrolls,
            ScrollPosition(Vec2::new(0.0, d.look.scroll.1)),
        ))
        .id();
    let mut rows = Vec::new();
    let zones = d.browser.zones(d.view);
    // While a question pins its pile, "all" would be a way to nothing.
    if d.browser.locked().is_none() && zones.len() > 1 {
        let all = Pile {
            zone: None,
            name: Phrase::BrowseAll.text(d.lang).to_owned(),
            count: None,
            shown: d.browser.shows_every_zone(),
            rests: false,
        };
        rows.push(spawn_pile(commands, d, &all, kind));
    }
    for zone in zones.iter().copied().filter(|zone| zone.seat().is_none()) {
        rows.push(spawn_pile(commands, d, &d.pile(zone), kind));
    }
    let seats = &d.view.seats;
    let own = seats.iter().position(|seat| seat.player == d.view.seat);
    let (before, from_own) = seats.split_at(own.unwrap_or(0));
    for seat in from_own.iter().chain(before) {
        rows.push(spawn_seat(commands, d, seat, kind));
        for zone in zones
            .iter()
            .copied()
            .filter(|zone| zone.seat() == Some(seat.player))
        {
            rows.push(spawn_pile(commands, d, &d.pile(zone), kind));
        }
    }
    commands.entity(list).add_children(&rows);
    list
}

/// A seat's name, and how many cards lie in its library and its hand.
fn spawn_seat(
    commands: &mut Commands,
    d: &Drawing<'_>,
    seat: &baylee_view::SeatView,
    kind: Rail,
) -> Entity {
    let who = if seat.player == d.view.seat {
        Phrase::You.text(d.lang).to_owned()
    } else {
        seat_name(d.lang, Some(d.statics), seat.player)
    };
    let narrow = kind == Rail::Marks;
    let head = commands
        .spawn((
            Node {
                width: percent(100),
                height: px(if narrow { 20.0 } else { NAME }),
                align_items: AlignItems::Center,
                column_gap: px(4),
                padding: if narrow {
                    UiRect::horizontal(px(4))
                } else {
                    UiRect::new(px(12), px(10), px(4), px(0))
                },
                margin: UiRect::top(px(if narrow { 2.0 } else { 6.0 })),
                border: UiRect::top(px(1)),
                flex_shrink: 0.0,
                overflow: Overflow::clip(),
                ..default()
            },
            BorderColor::all(palette::DIALOG_LINE),
            Pickable::IGNORE,
        ))
        .id();
    let name = elided(
        commands,
        tf_bold(d.fonts, if narrow { 9.5 } else { 11.0 }),
        &who,
        palette::DIALOG_SOFT,
    );
    commands
        .entity(name)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.flex_grow = 1.0;
            node.flex_basis = px(0);
        });
    commands.entity(head).add_child(name);
    if !narrow {
        let numbers = [
            (glyph::LIBRARY, seat.library_count),
            (glyph::HAND, seat.hand_count),
        ]
        .map(|(icon, count)| spawn_tab_fact(commands, d.fonts, icon, count));
        commands.entity(head).add_children(&numbers);
    }
    head
}

/// A pile's glyph in its own colour, dimmer where the pile rests.
fn spawn_mark(commands: &mut Commands, d: &Drawing<'_>, pile: &Pile, narrow: bool) -> Entity {
    let tint = super::looks::accent(pile.zone);
    let mark = commands
        .spawn((
            Text::new(zone_mark(pile.zone).to_string()),
            icon_tf(d.fonts, if narrow { 13.0 } else { 11.0 }),
            TextColor(if pile.shown {
                tint
            } else {
                tint.with_alpha(if pile.rests { 0.45 } else { 0.8 })
            }),
            Pickable::IGNORE,
        ))
        .id();
    // Every mark in one column, however wide its glyph.
    commands
        .spawn((
            Node {
                min_width: px(14),
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(mark)
        .id()
}

fn spawn_pile(commands: &mut Commands, d: &Drawing<'_>, pile: &Pile, kind: Rail) -> Entity {
    let narrow = kind == Rail::Marks;
    // The box merges piles into one list, which a pinned question has not.
    let boxed = !narrow && d.browser.locked().is_none();
    let ink = if pile.rests && !pile.shown {
        palette::DIALOG_SOFT
    } else {
        palette::DIALOG_INK
    };
    // The pile's own colour marks it, as in the head.
    let tint = super::looks::accent(pile.zone);
    let ground = if pile.shown {
        tint.with_alpha(0.16)
    } else {
        Color::NONE
    };
    let row = commands
        .spawn((
            TrayPile { zone: pile.zone },
            UiButton,
            Node {
                width: percent(100),
                height: px(tall(if narrow { MARK } else { ROW })),
                flex_direction: if narrow {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                align_items: AlignItems::Center,
                justify_content: if narrow {
                    JustifyContent::Center
                } else {
                    JustifyContent::FlexStart
                },
                column_gap: px(8),
                row_gap: px(1),
                padding: if narrow {
                    UiRect::ZERO
                } else if boxed {
                    UiRect::left(px(10))
                } else {
                    UiRect::new(px(10), px(12), px(0), px(0))
                },
                border: UiRect::left(px(3)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(if pile.shown { tint } else { Color::NONE }),
            Feel::tinting_to(
                ground,
                if pile.shown {
                    tint.with_alpha(0.26)
                } else {
                    palette::DIALOG_LIT
                },
            ),
        ))
        .id();
    let mark = spawn_mark(commands, d, pile, narrow);
    commands.entity(row).add_child(mark);
    if narrow {
        commands
            .entity(row)
            .insert(crate::hud::Hint(pile.name.clone()));
    } else {
        let name = elided(commands, tf(d.fonts, 12.0), &pile.name, ink);
        commands
            .entity(name)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.flex_grow = 1.0;
                node.flex_basis = px(0);
            });
        commands.entity(row).add_child(name);
    }
    if let Some(count) = pile.count {
        let figure = dialog_label(
            commands,
            d.fonts,
            &count.to_string(),
            if narrow { letters(10.0) } else { 11.5 },
            ink,
        );
        commands.entity(row).add_child(figure);
    }
    if boxed {
        let shown = pile.shown && !d.browser.shows_every_zone();
        let slot = spawn_box(commands, d.fonts, pile.zone, shown);
        commands.entity(row).add_child(slot);
    }
    row
}

/// The box at the end of a pile's row, or the room it would take.
fn spawn_box(
    commands: &mut Commands,
    fonts: &UiFonts,
    zone: Option<BrowseZone>,
    ticked: bool,
) -> Entity {
    let slot = commands
        .spawn(Node {
            width: px(30),
            margin: UiRect::left(px(-6)),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_shrink: 0.0,
            ..default()
        })
        .id();
    if zone.is_none() {
        commands.entity(slot).insert(Pickable::IGNORE);
        return slot;
    }
    commands.entity(slot).insert((
        TrayTab { zone },
        UiButton,
        BackgroundColor(Color::NONE),
        Feel::rising_to(Color::NONE, palette::DIALOG_LIT),
    ));
    let mark = super::footer::spawn_tab_box(commands, fonts, ticked);
    commands.entity(slot).add_child(mark);
    slot
}
