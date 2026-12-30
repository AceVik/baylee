//! The door of the draft: which set, how many chairs, and the pods that are
//! open already.
use super::act::Action;
use super::bits::{Page, button, clipped, column, disc, grow, label, mark, row, words};
use super::desk::{CUBE_EACH, SetCode, TILES, Tab};
use crate::hud::{glyph, palette};
use crate::lobby::{
    Field, FieldLook, FieldTail, List, Masked, Scrollable, SharedPress, front, menus, orders,
    parts,
    play::discovery::{Protected, password_sheet},
    press::Press,
    text_field,
};
use crate::shellkit::tokens;
use crate::shellkit::{
    Role, controls,
    controls::{Live, Weight},
    focus::Current,
    px_fixed, states,
    surfaces::{self, SheetHeader, SheetWidth},
};
use baylee_cards::draft::{DraftRoom, DraftSet, PackKind, PackSlot, ProductKind, SlotKind};
use baylee_client_core::{i18n::Phrase, textbuf::TextBuffer};
use bevy::prelude::*;

/// The least width of what stands beside the list.
const SIDE: f32 = 340.;

/// The decades sets were sold in, newest first.
const DECADES: [u16; 4] = [2020, 2010, 2000, 1990];

fn head(c: &mut Commands, panel: Entity, page: Page) -> Entity {
    let head = row(c, panel, page, false);
    button(
        c,
        head,
        page,
        page.say(Phrase::DraftBack),
        (Weight::Ghost, Live::Yes),
        Action::Close,
        "back",
    );
    label(
        c,
        head,
        page,
        page.say(Phrase::DraftTitle),
        page.kit.m.head,
        tokens::INK,
    );
    head
}

pub(super) fn draw(c: &mut Commands, root: Entity, panel: Entity, page: Page) {
    let kit = page.kit;
    let desk = &page.state.draft;
    let head = head(c, panel, page);
    if desk.absent {
        let empty = states::empty(c, kit, glyph::LAYERS, page.say(Phrase::DraftNone), None);
        c.entity(panel).add_child(empty);
        return;
    }
    grow(c, head);
    button(
        c,
        head,
        page,
        page.say(Phrase::DraftRefresh),
        (Weight::Ghost, Live::Yes),
        Action::Refresh,
        "refresh",
    );
    if let Some(why) = desk.vanished {
        super::bits::notice(c, panel, page, page.say(why), palette::ACTIVE);
    }
    if !desk.error.is_empty() {
        super::bits::notice(c, panel, page, &desk.error, palette::DANGER);
    }

    let year = tools(c, panel, page);

    let body = c
        .spawn((
            Node {
                width: percent(100),
                flex_grow: 1.,
                flex_basis: px_fixed(0.),
                min_height: px_fixed(0.),
                column_gap: px_fixed(kit.m.body),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(panel).add_child(body);
    let main = pane(c, body, page, 2.);
    match desk.door.tab {
        Tab::Sets | Tab::Baylee => sets(c, main, page),
        Tab::Cube => cube(c, main, page),
        Tab::Pods => pods(c, main, page),
    }
    let of_a_set = matches!(desk.door.tab, Tab::Sets | Tab::Baylee);
    if page.one_column() {
        if desk.sheet_up() {
            sheet(c, root, page);
        }
    } else if of_a_set || !pods_apart(page) {
        let side = pane(c, body, page, 1.);
        c.entity(side)
            .entry::<Node>()
            .and_modify(|mut n| n.min_width = px_fixed(SIDE));
        if of_a_set {
            about(c, side, page);
            create(c, side, page);
        }
        if !pods_apart(page) {
            let caption = parts::caption(c, kit, &open_pods(page));
            c.entity(side).add_child(caption);
            pods(c, side, page);
        }
    }
    if page.state.menu == Some(menus::ShellMenu::DraftYear)
        && let Some(anchor) = year
    {
        years(c, root, page, anchor);
    }
    if let Some((id, name)) = &desk.door.asks {
        let ask = Protected {
            name,
            refused: desk
                .door
                .refused
                .as_ref()
                .filter(|(at, _)| at == id)
                .map(|(_, why)| why.as_str()),
            live: page.free(),
            join: Press::Draft(Action::Unlock),
            close: Press::Draft(Action::CloseQuestion),
            order: &orders::DRAFT_SHEET,
        };
        let metrics = front::faces::field_metrics(kit);
        password_sheet(c, root, page.state, metrics, kit, ask);
    }
}

/// Whether the open drafts have a part of their own: beside the list there is
/// no room for them under what the chosen set says.
fn pods_apart(page: Page) -> bool {
    page.one_column() || page.state.draft.window.y < 800.
}

/// `Open drafts · 2`.
fn open_pods(page: Page) -> String {
    let count = page.state.draft.data.rooms.len();
    format!("{} · {count}", page.say(Phrase::DraftOpen))
}

/// The parts of the door, and what narrows the list. The decade's button is
/// what its menu hangs from.
fn tools(c: &mut Commands, panel: Entity, page: Page) -> Option<Entity> {
    let mut tabs = vec![
        (Tab::Sets, page.say(Phrase::DraftSets)),
        (Tab::Baylee, page.say(Phrase::DraftBaylee)),
        (Tab::Cube, page.say(Phrase::DraftCube)),
    ];
    let open = open_pods(page);
    if pods_apart(page) {
        tabs.push((Tab::Pods, &open));
    }
    let tools = row(c, panel, page, true);
    let names: Vec<_> = tabs.iter().map(|(_, name)| *name).collect();
    let at = tabs
        .iter()
        .position(|(tab, _)| *tab == page.state.draft.door.tab)
        .unwrap_or(0);
    let bar = controls::segmented(c, page.kit, &names, at, |i| {
        (Press::Draft(Action::Tab(tabs[i].0)), Current(i == at))
    });
    orders::items_of(c, bar, &orders::DRAFT, "segments");
    c.entity(tools).add_child(bar);
    let listed = matches!(page.state.draft.door.tab, Tab::Sets | Tab::Baylee);
    listed.then(|| {
        search(c, tools, page);
        year(c, tools, page)
    })
}

fn years(c: &mut Commands, root: Entity, page: Page, anchor: Entity) {
    let mut items = vec![menus::item(
        page.say(Phrase::DraftYearAll),
        Press::Draft(Action::Decade(None)),
    )];
    let decades =
        DECADES.map(|decade| Phrase::DraftDecade.fill(page.lang(), &[&decade.to_string()]));
    for (decade, name) in DECADES.into_iter().zip(&decades) {
        items.push(menus::item(
            name,
            Press::Draft(Action::Decade(Some(decade))),
        ));
    }
    menus::draw(c, root, page.kit, anchor, items);
}

/// A column of the body that scrolls by itself.
fn pane(c: &mut Commands, parent: Entity, page: Page, share: f32) -> Entity {
    let pane = c
        .spawn((
            Node {
                flex_grow: share,
                flex_basis: px_fixed(0.),
                min_width: px_fixed(0.),
                min_height: px_fixed(0.),
                flex_direction: FlexDirection::Column,
                row_gap: px_fixed(page.kit.m.gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(parent).add_child(pane);
    pane
}

fn search(c: &mut Commands, parent: Entity, page: Page) {
    let kit = page.kit;
    let lobby = &page.state.lobby;
    let field = Field::DraftSearch;
    let hunt = c
        .spawn((
            Node {
                width: kit.m.px(320.),
                flex_shrink: 1.,
                min_width: px_fixed(140.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let typed = !lobby.field(field).is_empty();
    let boxed = crate::lobby::field::text_field_hinted(
        c,
        kit.fonts,
        front::faces::field_metrics(kit),
        "",
        &FieldLook {
            buffer: lobby.buffer(field),
            focused: lobby.focus() == field && lobby.typing_here(),
            mask: None,
            press: Press::Shared(SharedPress::Focus(field)),
            lead: Some(glyph::MAGNIFIER),
            hint: Some(page.say(Phrase::DraftSearch)),
            tail: typed.then_some(FieldTail {
                glyph: glyph::CLOSE,
                press: Press::Draft(Action::ClearSearch),
                lit: false,
            }),
        },
        None,
        Some(page.say(Phrase::DraftClearSearch)),
    );
    orders::field(c, boxed, &orders::DRAFT, "search");
    c.entity(hunt).add_child(boxed);
    c.entity(parent).add_child(hunt);
}

fn year(c: &mut Commands, parent: Entity, page: Page) -> Entity {
    let kit = page.kit;
    let chosen = page.state.draft.door.decade.map_or_else(
        || page.say(Phrase::DraftYearAll).to_owned(),
        |decade| Phrase::DraftDecade.fill(page.lang(), &[&decade.to_string()]),
    );
    let open = page.state.menu == Some(menus::ShellMenu::DraftYear);
    let button = parts::menu_button_open(
        c,
        kit,
        &Phrase::DraftYear.fill(page.lang(), &[&chosen]),
        Weight::Ghost,
        open,
        Press::Shared(SharedPress::OpenMenu(menus::ShellMenu::DraftYear)),
    );
    orders::stop(c, button, &orders::DRAFT, "year");
    c.entity(parent).add_child(button);
    button
}

/// The list of sets, or why there is none.
fn sets(c: &mut Commands, parent: Entity, page: Page) {
    let kit = page.kit;
    let desk = &page.state.draft;
    let baylee = desk.door.tab == Tab::Baylee;
    if desk.shelf.is_empty() {
        if desk.shelf_side.failed {
            let retry = controls::button(
                c,
                kit,
                page.say(Phrase::ShellRetry),
                Weight::Secondary,
                Live::Yes,
                None,
                Press::Draft(Action::Retry),
            );
            orders::stop(c, retry, &orders::DRAFT, "retry");
            let line = states::error_line(c, kit, page.say(Phrase::DraftSetsFailed), retry);
            c.entity(parent).add_child(line);
        } else {
            let waiting = states::skeleton(c, kit, 3);
            c.entity(parent).add_child(waiting);
        }
        return;
    }
    let found = desk.sets(page.state);
    let query = page.state.lobby.field(Field::DraftSearch).trim().to_owned();
    let narrowed = !query.is_empty() || desk.door.decade.is_some();
    if found.is_empty() && (narrowed || !baylee) {
        let (said, act, way) = if narrowed {
            let what = if query.is_empty() {
                desk.door.decade.map_or_else(String::new, |d| {
                    Phrase::DraftDecade.fill(page.lang(), &[&d.to_string()])
                })
            } else {
                query
            };
            (
                Phrase::DraftNoMatch.fill(page.lang(), &[&what]),
                Action::ClearSearch,
                Phrase::DraftClearSearch,
            )
        } else {
            (
                page.say(Phrase::DraftNoneComplete).to_owned(),
                Action::Tab(Tab::Baylee),
                Phrase::DraftBaylee,
            )
        };
        let way = controls::button(
            c,
            kit,
            page.say(way),
            Weight::Secondary,
            Live::Yes,
            None,
            Press::Draft(act),
        );
        orders::stop(c, way, &orders::DRAFT, "way-out");
        let empty = states::empty(c, kit, glyph::MAGNIFIER, &said, Some(way));
        c.entity(parent).add_child(empty);
        return;
    }
    let columns = columns(page);
    let list = c
        .spawn((
            Role::Scroll,
            Node {
                flex_grow: 1.,
                min_height: px_fixed(0.),
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::flex(columns, 1.),
                align_content: AlignContent::Start,
                column_gap: px_fixed(kit.m.gap),
                row_gap: px_fixed(kit.m.gap),
                // The ring round a tile stands outside it.
                padding: UiRect::all(px_fixed(4.)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            super::keys::Columns(columns),
            Scrollable(List::Draft),
            ScrollPosition(Vec2::new(0., page.scroll.get(List::Draft))),
        ))
        .id();
    crate::lobby::scrollbars::attach_stable(
        c,
        parent,
        list,
        crate::lobby::front::faces::field_metrics(kit),
    );
    let mut at = 0;
    if baylee && !narrowed {
        tile(c, list, page, at, None);
        at += 1;
    }
    for set in found.into_iter().take(TILES * (desk.door.more + 1)) {
        tile(c, list, page, at, Some(set));
        at += 1;
    }
}

/// The width of what stands beside the list, or of the sheet it is in.
pub(super) fn side(page: Page) -> f32 {
    if page.one_column() {
        return 400.;
    }
    let m = page.kit.m;
    ((page.state.draft.window.x - 2. * m.body - m.body) / 3.).max(SIDE)
}

/// Tiles beside each other in the list.
pub(super) fn columns(page: Page) -> u16 {
    if page.one_column() {
        1
    } else if page.state.draft.window.x >= 1600. {
        3
    } else {
        2
    }
}

fn kind(kind: PackKind) -> Phrase {
    match kind {
        PackKind::Play => Phrase::DraftPackPlay,
        PackKind::Draft => Phrase::DraftPackDraft,
        PackKind::Classic | PackKind::Other => Phrase::DraftPackOther,
    }
}

/// How a pack is called and how many cards are in it.
fn pack_line(page: Page, set: Option<&DraftSet>) -> String {
    let real = set.filter(|set| page.state.draft.shelf.real(set));
    let (size, name) = real.map_or((15, Phrase::DraftPackBaylee), |set| {
        (usize::from(set.size), kind(set.kind))
    });
    format!(
        "{} · {}",
        Phrase::DraftCards.text_count(page.lang(), size),
        page.say(name)
    )
}

fn tile(c: &mut Commands, parent: Entity, page: Page, at: usize, set: Option<&DraftSet>) {
    let kit = page.kit;
    let desk = &page.state.draft;
    let code = set.and_then(|set| SetCode::of(&set.code));
    let chosen = code.is_some_and(|code| desk.door.chaos.contains(&code))
        || desk.choice() == code && (set.is_some() || desk.door.tab == Tab::Baylee);
    let ground = if chosen {
        // Over the tile's own dark, or the pane would shine through it.
        parts::tinted(tokens::SELECTION.with_alpha(1.), tokens::SELECTION.alpha())
    } else {
        tokens::CONTROL
    };
    let action = code.map_or(Action::AllSets, Action::Set);
    let face = c
        .spawn((
            Role::Tile,
            Node {
                height: px_fixed(kit.m.scaled(if page.phone() { 56. } else { 72. })),
                min_width: px_fixed(0.),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                column_gap: px_fixed(10.),
                padding: UiRect::horizontal(px_fixed(12.)),
                border: UiRect::all(px_fixed(2.)),
                border_radius: BorderRadius::all(px_fixed(10.)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(if chosen { tokens::ACCENT } else { Color::NONE }),
            crate::ambience::Feel::rising_to(
                ground,
                if chosen { ground } else { tokens::SELECTED },
            ),
            Press::Draft(action),
            Current(chosen),
        ))
        .id();
    orders::item(c, face, &orders::DRAFT, "sets", at);
    c.entity(parent).add_child(face);
    let letters = set.map_or("∞", |set| set.code.as_str());
    let round = disc(c, face, page, 40., letters, false, false);
    letters_fit(c, page, round, letters);
    let text = column(c, face, 2.);
    c.entity(text).entry::<Node>().and_modify(|mut n| {
        n.flex_grow = 1.;
        n.flex_basis = px_fixed(0.);
        n.overflow = Overflow::clip();
    });
    let name = set.map_or_else(
        || page.say(Phrase::DraftAllSets).to_owned(),
        |set| set.name.clone(),
    );
    // The name has its line to itself: the longest ones fill it.
    let first = row(c, text, page, false);
    clipped(c, first, page, &name, kit.m.text, tokens::INK);
    let second = row(c, text, page, false);
    let pack = pack_line(page, set);
    let pack = set.map_or_else(|| pack.clone(), |set| format!("{} · {pack}", set.year()));
    clipped(c, second, page, &pack, kit.m.small, tokens::MUTED);
    let Some(set) = set else { return };
    let (said, ink) = if set.complete() {
        (page.say(Phrase::DraftComplete).to_owned(), palette::HEAL)
    } else {
        (
            Phrase::DraftMissing.text_count(page.lang(), usize::from(set.missing)),
            palette::ACTIVE,
        )
    };
    let standing = label(c, face, page, &said, kit.m.small, ink);
    c.entity(standing)
        .entry::<Node>()
        .and_modify(|mut n| n.flex_shrink = 0.);
}

/// Sets the code's letters so that five of them fit the round as three do.
fn letters_fit(c: &mut Commands, page: Page, round: Entity, letters: &str) {
    let size = match letters.chars().count() {
        0..=3 => 14.,
        4 => 12.,
        _ => 10.,
    };
    let font = crate::hud::tf_bold(page.kit.fonts, size);
    c.queue(move |world: &mut World| {
        let text = world
            .get::<Children>(round)
            .and_then(|children| children.first().copied());
        if let Some(text) = text
            && let Ok(mut entity) = world.get_entity_mut(text)
        {
            entity.insert((font, TextColor(tokens::INK)));
        }
    });
}

/// What the chosen set is and what its packs hold.
fn about(c: &mut Commands, parent: Entity, page: Page) {
    let kit = page.kit;
    let desk = &page.state.draft;
    let lang = page.lang();
    let set = desk.chosen_set();
    let card = column(c, parent, 6.);
    c.entity(card)
        .entry::<Node>()
        .and_modify(|mut n| n.flex_shrink = 0.);
    let Some(set) = set else {
        let baylee = desk.door.tab == Tab::Baylee;
        let title = if baylee {
            Phrase::DraftAllSets
        } else {
            Phrase::DraftChooseSet
        };
        words(c, card, page, page.say(title), kit.m.head, tokens::INK);
        if baylee {
            words(
                c,
                card,
                page,
                &format!(
                    "{} · {}",
                    pack_line(page, None),
                    Phrase::DraftPacksEach.text_count(lang, 3)
                ),
                kit.m.text,
                tokens::MUTED,
            );
        }
        return;
    };
    words(
        c,
        card,
        page,
        &format!("{} · {}", set.name, set.year()),
        kit.m.head,
        tokens::INK,
    );
    super::fan::draw(c, card, page, &set.faces);
    let real = desk.shelf.real(set);
    if real && !set.slots.is_empty() {
        words(c, card, page, &contents(page, set), kit.m.text, tokens::INK);
    } else {
        words(
            c,
            card,
            page,
            &pack_line(page, Some(set)),
            kit.m.text,
            tokens::INK,
        );
    }
    if desk.door.tab == Tab::Sets && (set.full_size() || desk.door.product.is_some()) {
        products(c, card, page, set);
    }
    let packs = if desk.door.product == Some(ProductKind::Sealed) {
        6
    } else if real {
        usize::from(set.packs)
    } else {
        3
    };
    words(
        c,
        card,
        page,
        &Phrase::DraftPacksEach.text_count(lang, packs),
        kit.m.text,
        tokens::MUTED,
    );
    if real && !set.replaced.is_empty() {
        words(
            c,
            card,
            page,
            &Phrase::DraftReplaced.fill(lang, &[&set.replaced.join(" · ")]),
            kit.m.small,
            tokens::MUTED,
        );
    }
    if !set.complete() {
        words(
            c,
            card,
            page,
            &Phrase::DraftNotBuilt.fill(lang, &[&set.missing.to_string(), &set.cards.to_string()]),
            kit.m.small,
            palette::ACTIVE,
        );
    }
}

/// One sentence of what a pack holds, from the recipe the gateway deals by.
fn contents(page: Page, set: &DraftSet) -> String {
    let lang = page.lang();
    let part = |slot: &PackSlot| {
        let phrase = match slot.kind {
            SlotKind::Common => Phrase::DraftSlotCommon,
            SlotKind::Uncommon => Phrase::DraftSlotUncommon,
            SlotKind::Rare => Phrase::DraftSlotRare,
            SlotKind::RareOrMythic => Phrase::DraftSlotRareOrMythic,
            SlotKind::Any => Phrase::DraftSlotAny,
            SlotKind::Special => Phrase::DraftSlotSpecial,
            SlotKind::Land => Phrase::DraftSlotLand,
            SlotKind::Other => Phrase::DraftSlotOther,
        };
        let range = if slot.min == slot.max {
            slot.max.to_string()
        } else {
            format!("{}–{}", slot.min, slot.max)
        };
        phrase.fill_count(lang, usize::from(slot.max), &[&range])
    };
    let comma = match lang {
        baylee_client_core::i18n::Lang::Ja
        | baylee_client_core::i18n::Lang::ZhHans
        | baylee_client_core::i18n::Lang::ZhHant => "、",
        _ => ", ",
    };
    let parts: Vec<_> = set.slots.iter().map(part).collect();
    Phrase::DraftHolds.fill(lang, &[&set.size.to_string(), &parts.join(comma)])
}

/// A regular draft and the other ways the gateway can deal these boosters.
fn products(c: &mut Commands, card: Entity, page: Page, set: &DraftSet) {
    let desk = &page.state.draft;
    let mut choices = vec![(None, page.say(Phrase::DraftRegular))];
    for (kind, label) in [
        (ProductKind::Sealed, Phrase::DraftSealed),
        (ProductKind::Chaos, Phrase::DraftChaos),
    ] {
        if set.full_size() && desk.shelf.offers(kind) {
            choices.push((Some(kind), page.say(label)));
        }
    }
    if choices.len() == 1 && desk.door.product.is_none() {
        return;
    }
    let labels: Vec<_> = choices.iter().map(|(_, label)| *label).collect();
    let at = choices
        .iter()
        .position(|(kind, _)| *kind == desk.door.product)
        .unwrap_or(choices.len());
    let bar = controls::segmented(c, page.kit, &labels, at, |i| {
        (
            Press::Draft(Action::Product(choices[i].0)),
            Current(i == at),
        )
    });
    orders::items_of(c, bar, table(page), "product");
    c.entity(card).add_child(bar);
    match desk.door.product {
        Some(ProductKind::Sealed) => {
            words(
                c,
                card,
                page,
                page.say(Phrase::DraftSealedHelp),
                page.kit.m.small,
                tokens::INK,
            );
        }
        Some(ProductKind::Chaos) => {
            words(
                c,
                card,
                page,
                page.say(Phrase::DraftChaosHelp),
                page.kit.m.small,
                tokens::INK,
            );
            let mix = &desk.door.chaos;
            let line = row(c, card, page, true);
            if let Some(code) = desk.choice().filter(|_| set.full_size())
                && (mix.len() < 3 || mix.contains(&code))
            {
                let sign = if mix.contains(&code) { "−" } else { "+" };
                let add = controls::button(
                    c,
                    page.kit,
                    &format!("{sign} {}", code.as_str()),
                    Weight::Secondary,
                    Live::Yes,
                    None,
                    Press::Draft(Action::Mix(code)),
                );
                orders::stop(c, add, table(page), "mix");
                c.entity(line).add_child(add);
            }
            let random = controls::button(
                c,
                page.kit,
                page.say(Phrase::DraftRandomSets),
                Weight::Ghost,
                Live::Yes,
                None,
                Press::Draft(Action::RandomSets),
            );
            orders::stop(c, random, table(page), "random");
            c.entity(line).add_child(random);
            if !mix.is_empty() {
                let labels = mix
                    .iter()
                    .map(SetCode::as_str)
                    .collect::<Vec<_>>()
                    .join(" + ");
                words(
                    c,
                    card,
                    page,
                    &format!("{labels} · {}/3", mix.len()),
                    page.kit.m.text,
                    palette::ACTIVE,
                );
            }
        }
        _ => {}
    }
}

/// How many chairs, and the page's one primary action.
fn create(c: &mut Commands, parent: Entity, page: Page) {
    let desk = &page.state.draft;
    let kit = page.kit;
    let line = row(c, parent, page, true);
    label(
        c,
        line,
        page,
        page.say(Phrase::DraftSeats),
        kit.m.text,
        tokens::MUTED,
    );
    let (counts, labels): (&[usize], &[&str]) = if desk.door.product == Some(ProductKind::Sealed) {
        (&[2, 3, 4, 5, 6, 7, 8], &["2", "3", "4", "5", "6", "7", "8"])
    } else {
        (&[2, 4, 6, 8], &["2", "4", "6", "8"])
    };
    let at = counts.iter().position(|n| *n == desk.seats()).unwrap_or(3);
    let chairs = controls::segmented(c, kit, labels, at, |i| {
        (Press::Draft(Action::Seats(counts[i])), Current(i == at))
    });
    // Keep every available seat count on one line.
    c.entity(chairs).entry::<Node>().and_modify(|mut n| {
        n.flex_shrink = 0.;
        // Rounding on a canvas drawn smaller took the last one down a line.
        n.flex_wrap = FlexWrap::NoWrap;
    });
    orders::items_of(c, chairs, table(page), "seats");
    c.entity(line).add_child(chairs);
    if desk.data.doors {
        // A phone on its side has the room beside the seats, not under them.
        let boxed = password(c, page);
        if page.phone() {
            let beside = c
                .spawn((
                    Node {
                        flex_grow: 1.,
                        flex_basis: px_fixed(0.),
                        min_width: kit.m.px(180.),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            c.entity(beside).add_child(boxed);
            c.entity(line).add_child(beside);
        } else {
            c.entity(parent).add_child(boxed);
        }
    }
    let short;
    let reason = if desk.door.tab == Tab::Cube {
        let need = desk.seats() * CUBE_EACH;
        match desk.cube_cards(page.state) {
            Some(cards) => {
                short = Phrase::DraftCubeSmall.text_count(page.lang(), need.saturating_sub(cards));
                short.as_str()
            }
            None => page.say(Phrase::DraftCubeHelp),
        }
    } else {
        page.say(Phrase::DraftChooseSet)
    };
    let live = if desk.product(page.state).is_some() {
        page.free()
    } else {
        Live::No(reason)
    };
    let go = controls::wide_button(
        c,
        kit,
        page.say(Phrase::DraftCreate),
        Weight::Primary,
        live,
        None,
        Press::Draft(Action::Create),
    );
    orders::stop(c, go, table(page), "create");
    c.entity(parent).add_child(go);
}

/// Who may join: everybody, or whoever knows the password.
fn password(c: &mut Commands, page: Page) -> Entity {
    let kit = page.kit;
    let lobby = &page.state.lobby;
    let field = Field::RoomPassword;
    // What is typed into the question in front is not this box's.
    let behind = page.state.draft.door.asks.is_some();
    let empty = TextBuffer::default();
    let boxed = text_field(
        c,
        kit.fonts,
        front::faces::field_metrics(kit),
        "",
        &FieldLook {
            buffer: if behind { &empty } else { lobby.buffer(field) },
            focused: !behind && lobby.focus() == field && lobby.typing_here(),
            mask: Some(Masked {
                field: Some(field),
                shown: lobby.showing(field),
            }),
            press: Press::Shared(SharedPress::Focus(field)),
            lead: Some(glyph::LOCK),
            hint: Some(page.say(Phrase::SheetNoPassword)),
            tail: None,
        },
    );
    orders::field(c, boxed, table(page), "password");
    boxed
}

/// The chosen set stands in a sheet where there is one column.
pub(super) fn table(page: Page) -> &'static crate::shellkit::focus::TabOrder {
    if page.state.draft.sheet_up() {
        &orders::DRAFT_SHEET
    } else {
        &orders::DRAFT
    }
}

fn sheet(c: &mut Commands, root: Entity, page: Page) {
    let kit = page.kit;
    let body = c
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px_fixed(kit.m.gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    about(c, body, page);
    create(c, body, page);
    let boxed = surfaces::sheet_box_headed(
        c,
        kit,
        SheetWidth::Small,
        SheetHeader::new(page.say(Phrase::DraftTitle)).close((
            Press::Draft(Action::CloseSheet),
            crate::shellkit::focus::Stop::new(orders::DRAFT_SHEET.name, "close"),
        )),
        &[body],
        &[],
        (),
    );
    let sheet = surfaces::sheet(c, boxed);
    c.entity(root).add_child(sheet);
}

/// A cube: a pasted list, or one of the player's own decks.
fn cube(c: &mut Commands, parent: Entity, page: Page) {
    let kit = page.kit;
    let desk = &page.state.draft;
    words(
        c,
        parent,
        page,
        page.say(Phrase::DraftCubeHelp),
        kit.m.text,
        tokens::MUTED,
    );
    let line = row(c, parent, page, true);
    button(
        c,
        line,
        page,
        page.say(Phrase::PasteFromClipboard),
        (
            if desk.door.cube.is_empty() {
                Weight::Secondary
            } else {
                Weight::Primary
            },
            Live::Yes,
        ),
        Action::Paste,
        "paste",
    );
    if let Some(cards) = desk.cube_cards(page.state) {
        let need = desk.seats() * CUBE_EACH;
        label(
            c,
            line,
            page,
            &Phrase::DraftCubeCount.fill(page.lang(), &[&cards.to_string(), &need.to_string()]),
            kit.m.text,
            if cards < need {
                palette::ACTIVE
            } else {
                tokens::INK
            },
        );
    }
    create(c, parent, page);
    let list = c
        .spawn((
            Role::Scroll,
            Node {
                flex_grow: 1.,
                min_height: px_fixed(0.),
                flex_direction: FlexDirection::Column,
                row_gap: px_fixed(6.),
                padding: UiRect::all(px_fixed(4.)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            Scrollable(List::Draft),
            ScrollPosition(Vec2::new(0., page.scroll.get(List::Draft))),
        ))
        .id();
    crate::lobby::scrollbars::attach_stable(
        c,
        parent,
        list,
        crate::lobby::front::faces::field_metrics(kit),
    );
    for (at, deck) in page.state.lobby.decks().iter().enumerate() {
        deck_row(c, list, page, (at, deck));
    }
}

fn deck_row(
    c: &mut Commands,
    list: Entity,
    page: Page,
    (at, deck): (usize, &baylee_client_core::lobby::DeckSummary),
) {
    let kit = page.kit;
    let on = page.state.draft.door.deck.as_deref() == Some(deck.id.as_str());
    let ground = if on {
        parts::tinted(tokens::SELECTION.with_alpha(1.), tokens::SELECTION.alpha())
    } else {
        tokens::CONTROL
    };
    let face = c
        .spawn((
            Role::Row,
            Node {
                height: px_fixed(kit.m.scaled(44.).max(44.)),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                column_gap: px_fixed(10.),
                padding: UiRect::horizontal(px_fixed(12.)),
                border: UiRect::all(px_fixed(2.)),
                border_radius: BorderRadius::all(px_fixed(10.)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(if on { tokens::ACCENT } else { Color::NONE }),
            crate::ambience::Feel::rising_to(ground, if on { ground } else { tokens::SELECTED }),
            Press::Draft(Action::Deck(at)),
            Current(on),
        ))
        .id();
    orders::item(c, face, &orders::DRAFT, "decks", at);
    c.entity(list).add_child(face);
    clipped(c, face, page, &deck.name, kit.m.text, tokens::INK);
    let cards = (deck.copies + deck.side_copies) as usize;
    label(
        c,
        face,
        page,
        &Phrase::DraftCards.text_count(page.lang(), cards),
        kit.m.small,
        tokens::MUTED,
    );
}

/// The pods that wait for players.
fn pods(c: &mut Commands, parent: Entity, page: Page) {
    let kit = page.kit;
    let desk = &page.state.draft;
    if desk.data.rooms.is_empty() {
        words(
            c,
            parent,
            page,
            page.say(Phrase::DraftNoPod),
            kit.m.text,
            tokens::MUTED,
        );
        return;
    }
    let list = c
        .spawn((
            Role::Scroll,
            Node {
                flex_grow: 1.,
                min_height: px_fixed(0.),
                flex_direction: FlexDirection::Column,
                row_gap: px_fixed(kit.m.gap),
                padding: UiRect::all(px_fixed(4.)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            baylee_client_kit::scroll::WheelScrolls,
        ))
        .id();
    c.entity(parent).add_child(list);
    for (index, room) in desk.data.rooms.iter().enumerate() {
        pod(c, list, page, index, room);
    }
}

fn pod(c: &mut Commands, parent: Entity, page: Page, index: usize, room: &DraftRoom) {
    let kit = page.kit;
    let desk = &page.state.draft;
    let card = column(c, parent, 4.);
    c.entity(card)
        .entry::<Node>()
        .and_modify(|mut n| n.flex_shrink = 0.);
    let line = row(c, card, page, false);
    let text = column(c, line, 2.);
    c.entity(text).entry::<Node>().and_modify(|mut n| {
        n.flex_grow = 1.;
        n.flex_basis = px_fixed(0.);
        n.overflow = Overflow::clip();
    });
    let first = row(c, text, page, false);
    if room.locked {
        mark(c, first, page, glyph::LOCK, kit.m.small);
    }
    clipped(c, first, page, &room.name, kit.m.text, tokens::INK);
    label(
        c,
        first,
        page,
        &format!("{}/{}", room.players.len(), room.seats),
        kit.m.text,
        tokens::MUTED,
    );
    let second = row(c, text, page, false);
    let players = room.players.join(", ");
    clipped(c, second, page, &players, kit.m.small, tokens::MUTED);
    let join = controls::button(
        c,
        kit,
        page.say(Phrase::DraftJoin),
        Weight::Secondary,
        page.free(),
        None,
        Press::Draft(Action::Join(index, desk.version)),
    );
    orders::item(c, join, &orders::DRAFT, "pods", index);
    c.entity(line).add_child(join);
    if desk.door.asks.is_none()
        && let Some((_, why)) = desk.door.refused.as_ref().filter(|(id, _)| *id == room.id)
    {
        words(c, card, page, why, kit.m.small, palette::DANGER);
    }
}
