//! The open pack: every card at once, one of them chosen, and the button
//! that takes it.
use super::act::Action;
use super::bits::{Page, button, chair, column, disc, grow, icon, label, row};
use super::desk::Slot;
use super::page::{away, head, trouble};
use super::pool;
use super::prints::{Area, Beside, LastSlot, PackCard, Print, Sideways};
use crate::hud::glyph;
use crate::lobby::{LobbyState, decks::shortened, focusing, orders, parts, press::Press, preview};
use crate::shellkit::tokens;
use crate::shellkit::{
    Role, controls,
    controls::{Live, Weight},
    focus::Current,
    px_fixed,
};
use baylee_cards::draft::{DraftTable, DraftView};
use baylee_client_core::{
    deckbuilder::PoolCard,
    i18n::Phrase,
    lobby::draft::{
        grid::PackLayout,
        journey::{neighbour, passes_left},
    },
};
use baylee_core::ids::CardIndex;
use bevy::prelude::*;

/// The rounding of a printed card's corner, of its width.
pub(super) const CORNER: f32 = 0.0475;
/// How far the chosen card is lifted: with its ring no more than the air
/// round the area.
const LIFT: f32 = 6.;
/// The ring round the chosen card.
const RING: f32 = 3.;
/// Letters of a card's name on a button, and of a player's in a sentence.
pub(super) const NAME: usize = 36;
pub(super) const PLAYER: usize = 24;

/// A card's row in the pool the client reads names from.
pub(super) fn data(state: &LobbyState, card: CardIndex) -> Option<PoolCard> {
    state
        .lobby
        .builder()
        .card_by_index(card.get())
        .cloned()
        .or_else(|| {
            let def = baylee_cards::by_index(card)?;
            Some(PoolCard::from_registry(
                &baylee_cards::pool::row_without_partners(def),
            ))
        })
}

pub(super) fn title(state: &LobbyState, card: CardIndex) -> String {
    data(state, card).map_or_else(|| "?".to_owned(), |card| card.name)
}

pub(super) fn gap(page: Page) -> f32 {
    if page.phone() { 8. } else { 12. }
}

/// The rail's width beside the pack, where one stands there.
fn rail(page: Page) -> Option<f32> {
    if page.one_column() {
        None
    } else if page.state.draft.window.x >= 1600. {
        Some(360.)
    } else {
        Some(300.)
    }
}

/// How the cards of the pack stand. Before the page was laid out once the
/// window says about how much room there is.
pub(super) fn layout(page: Page, count: usize) -> PackLayout {
    let desk = &page.state.draft;
    let area = desk.area.unwrap_or_else(|| {
        let window = if desk.window.x > 0. {
            desk.window
        } else {
            Vec2::new(1280., 720.)
        };
        Vec2::new(
            window.x - rail(page).unwrap_or(0.) - 40.,
            window.y - if page.phone() { 128. } else { 180. },
        )
    });
    PackLayout::of(
        count,
        area.x.max(1.),
        area.y.max(1.),
        gap(page),
        page.phone(),
    )
}

pub(super) fn draw(
    c: &mut Commands,
    root: Entity,
    panel: Entity,
    page: Page,
    table: &DraftTable,
    view: &DraftView,
) {
    let desk = &page.state.draft;
    let size = desk.size.max(view.pack.len());
    head(c, panel, page, |c, line| {
        place(c, line, page, table, view, size);
    });
    away(c, panel, page);

    let body = c
        .spawn((
            Node {
                width: percent(100),
                flex_grow: 1.,
                flex_basis: px_fixed(0.),
                min_height: px_fixed(0.),
                column_gap: px_fixed(page.air().0.max(8.)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(panel).add_child(body);
    let area = c
        .spawn((
            Area,
            Node {
                flex_grow: 1.,
                flex_basis: px_fixed(0.),
                min_width: px_fixed(0.),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(body).add_child(area);
    if view.pack.is_empty() {
        waiting(c, area, page, view);
    } else {
        cards(c, area, page, view);
    }
    if let Some(width) = rail(page) {
        let side = pool::panel(c, body, page, view, &orders::DRAFT);
        c.entity(side).insert(crate::lobby::carry::Target::Pick);
        c.entity(side).entry::<Node>().and_modify(move |mut n| {
            n.width = px_fixed(width);
            n.flex_shrink = 0.;
        });
    }
    foot(c, panel, page, table, view);
    if desk.pool_up() {
        pool::sheet(c, root, page, view);
    }
}

/// Where the draft stands and where this pack goes next.
fn place(
    c: &mut Commands,
    line: Entity,
    page: Page,
    table: &DraftTable,
    view: &DraftView,
    size: usize,
) {
    let kit = page.kit;
    let lang = page.lang();
    let (round, pick, size) = (
        view.round.to_string(),
        view.pick.to_string(),
        size.to_string(),
    );
    let left = passes_left(view.round);
    let arrow = if left {
        glyph::ARROW_LEFT
    } else {
        glyph::ARROW_RIGHT
    };
    if page.phone() {
        label(
            c,
            line,
            page,
            &Phrase::DraftPackShort.fill(lang, &[&round, &pick, &size]),
            kit.m.text,
            tokens::INK,
        );
        icon(c, line, page, arrow, kit.m.text, tokens::MUTED);
        return;
    }
    label(
        c,
        line,
        page,
        &format!(
            "{} · {}",
            Phrase::DraftPackOf.fill(lang, &[&round, &view.rounds.to_string()]),
            Phrase::DraftPickOf.fill(lang, &[&pick, &size])
        ),
        kit.m.text,
        tokens::INK,
    );
    if let Some(next) = neighbour(view) {
        icon(c, line, page, arrow, kit.m.text, tokens::MUTED);
        let name = shortened(&chair(&table.room, next), PLAYER);
        let phrase = if left {
            Phrase::DraftPassLeft
        } else {
            Phrase::DraftPassRight
        };
        label(
            c,
            line,
            page,
            &phrase.fill(lang, &[&name]),
            kit.m.small,
            tokens::MUTED,
        );
    }
}

/// The pack is with someone else.
fn waiting(c: &mut Commands, area: Entity, page: Page, view: &DraftView) {
    let picking = view.ready.iter().filter(|ready| !**ready).count();
    let text = column(c, area, 4.);
    c.entity(text)
        .entry::<Node>()
        .and_modify(|mut n| n.align_items = AlignItems::Center);
    label(
        c,
        text,
        page,
        page.say(Phrase::DraftNextPack),
        page.kit.m.head,
        tokens::INK,
    );
    if picking > 0 {
        label(
            c,
            text,
            page,
            &Phrase::DraftStillPicking.text_count(page.lang(), picking),
            page.kit.m.text,
            tokens::MUTED,
        );
    }
}

fn cards(c: &mut Commands, area: Entity, page: Page, view: &DraftView) {
    let desk = &page.state.draft;
    let layout = layout(page, view.pack.len());
    let gap = gap(page);
    let width = layout.width();
    let mut holder = Node {
        flex_shrink: 0.,
        column_gap: px_fixed(gap),
        row_gap: px_fixed(gap),
        ..default()
    };
    // Cards of one row. Each row is a node of its own: a holder exactly as wide
    // as its row broke it one card early wherever the canvas is drawn smaller,
    // since every width is rounded to whole pixels.
    let abreast = match layout {
        PackLayout::Grid { columns, .. } => columns,
        PackLayout::Row { .. } => view.pack.len().max(1),
    };
    let grid = if let PackLayout::Grid { .. } = layout {
        holder.flex_direction = FlexDirection::Column;
        holder.align_items = AlignItems::Center;
        c.spawn((holder, Pickable::IGNORE)).id()
    } else {
        holder.width = percent(100);
        holder.height = percent(100);
        holder.align_items = AlignItems::Center;
        holder.overflow = Overflow::scroll_x();
        // The first and the last card come to rest at the edge of the page.
        holder.padding = UiRect::horizontal(px_fixed(RING));
        c.spawn((
            holder,
            Sideways {
                step: width + gap,
                count: view.pack.len(),
            },
            ScrollPosition(Vec2::new(desk.along, 0.)),
        ))
        .id()
    };
    c.entity(grid).insert(super::keys::Shape(layout));
    c.entity(area).add_child(grid);
    let mut line = grid;
    for (index, &card) in view.pack.iter().enumerate() {
        if !layout.sideways() && index % abreast == 0 {
            line = c
                .spawn((
                    Node {
                        flex_shrink: 0.,
                        column_gap: px_fixed(gap),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            c.entity(grid).add_child(line);
        }
        let slot = Slot {
            round: view.round,
            pick: view.pick,
            index,
        };
        let face = offer(c, page, slot, card, Vec2::new(width, layout.height()));
        c.entity(line).add_child(face);
    }
}

/// One card of the pack: its text, and its print over it once it is there.
fn offer(c: &mut Commands, page: Page, slot: Slot, card: CardIndex, size: Vec2) -> Entity {
    let chosen = page.state.draft.card == Some(slot.index);
    let radius = BorderRadius::all(px_fixed(size.x * CORNER));
    let held = c
        .spawn((
            Role::Tile,
            PackCard { slot, card },
            Beside,
            Node {
                width: px_fixed(size.x),
                height: px_fixed(size.y),
                flex_shrink: 0.,
                border_radius: radius,
                top: px_fixed(if chosen { -LIFT } else { 0. }),
                ..default()
            },
            Press::Draft(Action::Choose(slot)),
            focusing::Primary(Press::Draft(Action::Take(slot))),
            focusing::OnSpace(Press::Draft(Action::Look(slot))),
            Current(chosen),
        ))
        .id();
    if chosen {
        ring(c, held, size);
    } else if page.state.draft.sending() {
        shade(c, held, radius);
    }
    orders::item(c, held, &orders::DRAFT, "pack", slot.index);
    face(c, held, page, card, size);
    held
}

/// Fills `held` with a card: its text, and its print over it once it is
/// there. Whoever points at it sees it large.
pub(super) fn face(c: &mut Commands, held: Entity, page: Page, card: CardIndex, size: Vec2) {
    let Some(data) = data(page.state, card) else {
        return;
    };
    let radius = BorderRadius::all(px_fixed(size.x * CORNER));
    let hover = preview::hover_of_card(&data);
    let text = cell(c, page.kit, &data, size);
    c.entity(held).add_child(text);
    if let Some(url) = hover.url.clone() {
        let print = c
            .spawn((
                Print(url),
                Node {
                    position_type: PositionType::Absolute,
                    left: px_fixed(0.),
                    top: px_fixed(0.),
                    width: percent(100),
                    height: percent(100),
                    border_radius: radius,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        super::prints::at_once(c, print);
        c.entity(held).add_child(print);
    }
    c.entity(held).insert(hover);
}

/// Lies over the cards that cannot be chosen while a pick is on its way.
#[derive(Component)]
pub(super) struct Shade;

fn shade(c: &mut Commands, held: Entity, radius: BorderRadius) {
    let shade = c
        .spawn((
            Shade,
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(0.),
                top: px_fixed(0.),
                width: percent(100),
                height: percent(100),
                border_radius: radius,
                ..default()
            },
            BackgroundColor(Color::BLACK.with_alpha(0.5)),
            ZIndex(1),
            Pickable::IGNORE,
        ))
        .id();
    c.entity(held).add_child(shade);
}

/// Stands round the chosen card. A node of its own: a stop's outline belongs
/// to the keyboard (`focus::give_a_ring`).
#[derive(Component)]
pub(super) struct Ring;

fn ring(c: &mut Commands, held: Entity, size: Vec2) {
    let ring = c
        .spawn((
            Ring,
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(-RING),
                top: px_fixed(-RING),
                width: px_fixed(size.x + 2. * RING),
                height: px_fixed(size.y + 2. * RING),
                border: UiRect::all(px_fixed(RING)),
                border_radius: BorderRadius::all(px_fixed(size.x * CORNER + RING)),
                ..default()
            },
            BorderColor::all(tokens::ACCENT),
            // Over the text and the print, which come after it.
            ZIndex(1),
            Pickable::IGNORE,
        ))
        .id();
    c.entity(held).add_child(ring);
}

/// A card as text, the size of its print: what is read until the print is
/// there, and where a player reads text rather than pictures.
pub(in crate::lobby) fn cell(
    c: &mut Commands,
    kit: controls::Kit,
    data: &PoolCard,
    size: Vec2,
) -> Entity {
    let text = (size.x * 0.085).clamp(11., kit.m.text);
    let small = (text * 0.88).max(10.);
    let cell = c
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px_fixed(4.),
                padding: UiRect::all(px_fixed((size.x * 0.06).max(6.))),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(px_fixed(size.x * CORNER)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tokens::PANEL),
            BorderColor::all(tokens::SELECTED),
            parts::identity_gradient(&data.identity),
            Pickable::IGNORE,
        ))
        .id();
    if let Some(cost) = crate::manaui::spawn_cost_or_text(c, kit.fonts, &data.mana_cost, text) {
        c.entity(cell).add_child(cost);
    }
    let title = parts::line(c, kit, &data.name, text, tokens::INK);
    let kind = parts::line(c, kit, &data.type_line, small, tokens::MUTED);
    c.entity(cell).add_children(&[title, kind]);
    grow(c, cell);
    if let Some(stats) = &data.stats {
        let stats = controls::label(c, kit, stats, text, tokens::INK);
        c.entity(cell).add_child(stats);
        c.entity(stats)
            .entry::<Node>()
            .and_modify(|mut n| n.align_self = AlignSelf::FlexEnd);
    }
    cell
}

/// Who has picked already, and the button that takes the chosen card.
fn foot(c: &mut Commands, panel: Entity, page: Page, table: &DraftTable, view: &DraftView) {
    let kit = page.kit;
    let desk = &page.state.draft;
    let line = row(c, panel, page, false);
    let high = px_fixed(kit.m.hit.max(tokens::HIT));
    c.entity(line)
        .entry::<Node>()
        .and_modify(move |mut n| n.min_height = high);
    if page.one_column() {
        let pool = button(
            c,
            line,
            page,
            &format!("{} · {}", page.say(Phrase::DraftPool), view.pool.len()),
            (Weight::Secondary, Live::Yes),
            Action::Pool(true),
            "pool-sheet",
        );
        c.entity(pool).insert((
            LastSlot,
            crate::lobby::carry::PoolCount,
            crate::lobby::carry::Target::Pick,
        ));
    }
    if !page.phone() {
        seats(c, line, page, table, view);
    }
    trouble(c, line, page);
    let chosen = desk
        .card
        .and_then(|at| view.pack.get(at))
        .map(|card| shortened(&title(page.state, *card), NAME));
    grow(c, line);
    // A button that cannot be pressed says why itself, and its hint would
    // say the same words again right over it.
    let live = if chosen.is_some() && !desk.line_down() && !desk.sending() {
        Live::Yes
    } else {
        Live::No("")
    };
    let said = if desk.line_down() {
        page.say(Phrase::DraftNoConnection).to_owned()
    } else if view.pack.is_empty() {
        return;
    } else if desk.sending() {
        page.say(Phrase::DraftSending).to_owned()
    } else if page.phone() {
        // One sentence has room: what went wrong comes before the hint.
        let quiet = !desk.moved && desk.error.is_empty();
        let hint = page.say(Phrase::DraftChoose);
        let name = match &chosen {
            Some(name) => Some((name.as_str(), tokens::INK)),
            None => quiet.then_some((hint, tokens::MUTED)),
        };
        if let Some((name, ink)) = name {
            label(c, line, page, name, kit.m.text, ink);
        }
        page.say(Phrase::DraftPick).to_owned()
    } else {
        chosen.map_or_else(
            || page.say(Phrase::DraftChoose).to_owned(),
            |name| Phrase::DraftPickCard.fill(page.lang(), &[&name]),
        )
    };
    let pick = controls::button(
        c,
        kit,
        &said,
        Weight::Primary,
        live,
        None,
        Press::Draft(Action::Confirm),
    );
    orders::stop(c, pick, &orders::DRAFT, "pick");
    c.entity(line).add_child(pick);
}

/// One round per chair in the order the packs go.
fn seats(c: &mut Commands, parent: Entity, page: Page, table: &DraftTable, view: &DraftView) {
    let strip = row(c, parent, page, false);
    c.entity(strip)
        .entry::<Node>()
        .and_modify(|mut n| n.column_gap = px_fixed(6.));
    for seat in 0..view.seats {
        let done = view.ready.get(seat) == Some(&true);
        let number = (seat + 1).to_string();
        let tick = glyph::CHECK.to_string();
        let face = disc(
            c,
            strip,
            page,
            20.,
            if done { &tick } else { &number },
            seat == view.seat,
            done,
        );
        c.entity(face)
            .remove::<Pickable>()
            .insert(crate::lobby::HoverHint(chair(&table.room, seat)));
    }
}
