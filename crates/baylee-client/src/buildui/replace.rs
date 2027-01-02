//! The sheet that trades a card no game takes for one it does: the card on
//! the left, the closest playable ones beside it, and a search over them.
//!
//! One press takes a card for every copy, and the sheet goes on to the deck's
//! next missing card until none is left, so a deck is repaired in as many
//! presses as it has gaps. The toast behind it has the undo.

#[allow(clippy::wildcard_imports)] // the builder's own vocabulary
use super::*;
use crate::lobby::{FieldLook, FieldTail, HoverHint, List};
use crate::shellkit::surfaces::{self, SheetHeader, SheetWidth};
use baylee_client_core::deckbuilder::BuildField;
use baylee_client_core::deckbuilder::replace::{Offered, Replacing};
use baylee_client_core::textbuf::TextBuffer;

/// What the sheet shows, for drawing it only when that changes.
#[derive(Clone, PartialEq)]
pub(super) struct Key {
    slot: usize,
    revision: u64,
    pool: u64,
    search: TextBuffer,
    typing: bool,
    waiting: Vec<usize>,
    copies: u32,
    /// What was replaced last, while it can be taken back.
    undo: Option<String>,
}

pub(super) fn key(env: &Env) -> Option<Key> {
    let deck = env.deck();
    let open = deck.replacing()?;
    Some(Key {
        slot: open.slot(),
        revision: open.revision(),
        pool: deck.pool_revision(),
        search: deck.buffer(BuildField::ReplaceSearch).clone(),
        typing: typing(env),
        waiting: deck.waiting_slots(),
        copies: deck.copies_everywhere(open.slot()),
        undo: undoable(env).map(str::to_owned),
    })
}

/// What the last replacement in this visit says of itself.
fn undoable<'a>(env: &Env<'a>) -> Option<&'a str> {
    env.state
        .build
        .replaced
        .as_ref()
        .map(|(_, said)| said.as_str())
}

fn typing(env: &Env) -> bool {
    env.ui().nav == Nav::Field && env.deck().focus() == BuildField::ReplaceSearch
}

pub(super) fn sheet(commands: &mut Commands, at: Entity, env: &Env) {
    let env = &env.card_controls();
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let deck = env.deck();
    let Some((open, card)) = deck
        .replacing()
        .and_then(|open| Some((open, deck.card(open.slot())?)))
    else {
        return;
    };
    let title = Phrase::ReplaceTitle.fill(lang, &[&card.name]);
    let copies = deck.copies_everywhere(open.slot()) as usize;
    let hint = Phrase::ReplaceHint.fill_count(lang, copies, &[]);
    let header = SheetHeader::new(&title)
        .icon_colored(crate::hud::glyph::HOURGLASS, tokens::DANGER)
        .subtitle(&hint)
        .close(Press::Build(BuildPress::ReplaceClose));

    let missing = missing(commands, env, open.slot(), card);
    let search = crate::lobby::text_field(
        commands,
        kit.fonts,
        env.lobby_metrics(),
        "",
        &FieldLook {
            buffer: deck.buffer(BuildField::ReplaceSearch),
            focused: typing(env),
            mask: None,
            press: Press::Build(BuildPress::FocusBuild(BuildField::ReplaceSearch)),
            lead: Some(crate::hud::glyph::MAGNIFIER),
            hint: Some(Phrase::ReplaceSearchHint.text(lang)),
            tail: open.searching().then_some(FieldTail {
                glyph: mark::CLOSE,
                press: Press::Build(BuildPress::ReplaceClear),
                lit: false,
            }),
        },
    );
    let frame = offers(commands, env, open);
    let right = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                flex_direction: FlexDirection::Column,
                row_gap: m.px(10.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[search, frame])
        .id();
    let row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                column_gap: m.px(18.0),
                align_items: AlignItems::Stretch,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[missing, right])
        .id();
    let footer = undo(commands, env);
    let surface = surfaces::sheet_box_filled(
        commands,
        kit,
        SheetWidth::Large,
        header,
        &[row],
        &footer,
        (),
        640.0,
    );
    commands.entity(surface).insert((
        Press::Build(BuildPress::TransferNothing),
        BackgroundColor(tokens::OPAQUE),
    ));
    let shade = surfaces::sheet(commands, surface);
    commands
        .entity(shade)
        .insert(Press::Build(BuildPress::ReplaceClose));
    commands.entity(at).add_child(shade);
}

/// What is offered, in a frame that scrolls.
fn offers(commands: &mut Commands, env: &Env, open: &Replacing) -> Entity {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let (frame, inside) = super::transfer::list_frame(commands, kit);
    if open.offers().is_empty() {
        let none = crate::shellkit::states::empty(
            commands,
            kit,
            crate::hud::glyph::MAGNIFIER,
            Phrase::ReplaceNone.text(lang),
            None,
        );
        commands.entity(inside).add_child(none);
    } else {
        let list = crate::lobby::scroller(
            commands,
            env.lobby_metrics(),
            List::Replace,
            env.scrolled.get(List::Replace),
        );
        crate::lobby::scrollbars::attach_stable(commands, inside, list, env.lobby_metrics());
        let tiles: Vec<Entity> = open
            .offers()
            .iter()
            .enumerate()
            .filter_map(|(nth, offer)| tile(commands, env, nth, offer))
            .collect();
        let grid = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::SpaceEvenly,
                    column_gap: m.px(8.0),
                    row_gap: m.px(10.0),
                    padding: UiRect::vertical(m.px(4.0)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_children(&tiles)
            .id();
        commands.entity(list).add_child(grid);
    }
    frame
}

/// The toast with the undo lies under this sheet, so the sheet has its own.
fn undo(commands: &mut Commands, env: &Env) -> Vec<Entity> {
    let kit = env.kit;
    let Some(said) = undoable(env) else {
        return Vec::new();
    };
    let said = cell(commands, kit, said, kit.m.small, tokens::MUTED, true);
    let undo = controls::button_compact_squared(
        commands,
        kit,
        Some('\u{f0e2}'),
        Phrase::ShellUndo.text(env.lang()),
        Weight::Secondary,
        Live::Yes,
        Press::Build(BuildPress::ReplaceUndo),
    );
    commands.entity(undo).insert(sheet_stop("undo"));
    vec![said, undo]
}

/// The card being replaced, large, and under it the deck's other missing
/// cards, a press on one of which goes on with that one.
fn missing(commands: &mut Commands, env: &Env, slot: usize, card: &PoolCard) -> Entity {
    let kit = env.kit;
    let m = kit.m;
    let deck = env.deck();
    let lang = env.lang();
    let wide = if m.touch() { 124.0 } else { 196.0 };
    let hover = print_hover(deck, card, None, lang);
    let picture = crate::lobby::thumbnails::spawn_sized(
        commands,
        &hover,
        m.px(wide),
        m.px(wide * 7.0 / 5.0),
        px_fixed(8.0),
    );
    commands.entity(picture).insert(hover);
    let mut kids = vec![picture];
    let others: Vec<usize> = deck
        .waiting_slots()
        .into_iter()
        .filter(|other| *other != slot)
        .collect();
    if !others.is_empty() {
        kids.push(caption(commands, kit, Phrase::ReplaceMore.text(lang)));
        let small = (wide - 3.0 * 6.0) / 4.0;
        // Two rows at most: the strip says that there is more, and each card
        // replaced brings the next one up.
        let strip: Vec<Entity> = others
            .iter()
            .take(if m.touch() { 4 } else { 8 })
            .enumerate()
            .filter_map(|(nth, &other)| {
                let card = deck.card(other)?;
                let hover = print_hover(deck, card, None, lang);
                let thumb = crate::lobby::thumbnails::spawn_sized(
                    commands,
                    &hover,
                    m.px(small),
                    m.px(small * 7.0 / 5.0),
                    px_fixed(3.0),
                );
                commands.entity(thumb).insert((
                    hover,
                    HoverHint(card.name.clone()),
                    Press::Build(BuildPress::Replace(other)),
                    Stop::item(
                        BUILDER_SHEET,
                        "waiting",
                        u8::try_from(nth).unwrap_or(u8::MAX),
                    ),
                    Pickable::default(),
                ));
                Some(thumb)
            })
            .collect();
        let row = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: m.px(6.0),
                    row_gap: m.px(6.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_children(&strip)
            .id();
        kids.push(row);
    }
    commands
        .spawn((
            Node {
                width: m.px(wide),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                row_gap: m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&kids)
        .id()
}

/// One card to take: its picture, its name, and why it is here.
fn tile(commands: &mut Commands, env: &Env, nth: usize, offer: &Offered) -> Option<Entity> {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let deck = env.deck();
    let card = deck.card(offer.slot)?;
    let wide = if m.touch() { 92.0 } else { 128.0 };
    let hover = print_hover(deck, card, None, lang);
    let picture = crate::lobby::thumbnails::spawn_sized(
        commands,
        &hover,
        m.px(wide),
        m.px(wide * 7.0 / 5.0),
        px_fixed(6.0),
    );
    commands.entity(picture).insert(Pickable::IGNORE);
    let name = elided(commands, kit, &card.name, true, tokens::INK);
    let why = if offer.why.is_empty() {
        Phrase::ReplaceNotHere.text(lang).to_owned()
    } else {
        let said: Vec<&str> = offer
            .why
            .iter()
            .take(2)
            .map(|why| why.phrase().text(lang))
            .collect();
        said.join(" \u{b7} ")
    };
    let why = elided(commands, kit, &why, false, tokens::MUTED);
    Some(
        commands
            .spawn((
                Role::Row,
                Node {
                    width: m.px(wide + 12.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: m.px(2.0),
                    padding: UiRect::all(m.px(6.0)),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                crate::ambience::Feel::tinting_to(Color::NONE, tokens::SELECTED),
                Press::Build(BuildPress::ReplaceTake(offer.slot)),
                Stop::item(BUILDER_SHEET, "offer", u8::try_from(nth).unwrap_or(u8::MAX)),
                hover,
                Pickable::default(),
            ))
            .add_children(&[picture, name, why])
            .id(),
    )
}

/// One line as wide as its tile, cut with an ellipsis where it is longer.
fn elided(commands: &mut Commands, kit: Kit, text: &str, bold: bool, ink: Color) -> Entity {
    let size = kit.m.small * 0.92;
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                min_width: px_fixed(0.0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(text),
            if bold {
                tf_bold(kit.fonts, size)
            } else {
                tf(kit.fonts, size)
            },
            TextColor(ink),
            TextLayout::no_wrap(),
            ElideText::new(text.to_owned()),
            Pickable::IGNORE,
        ))
        .id()
}
