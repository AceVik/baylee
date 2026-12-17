//! The rows of the import's review: a read deck's rows under the headings of
//! its lists, and the pool cards its search found.
//!
//! A row here is the builder's own row (`frame`, the print, the stepper, the
//! square buttons), so the review reads as the deck list it is about to
//! become. A row carries its card as a [`crate::lobby::HoverCard`]: the
//! preview beside the pointer is the builder's, not a second one.

#[allow(clippy::wildcard_imports)] // the builder module's shared vocabulary
use super::*;
use baylee_client_core::deckbuilder::transfer::{Flavor, ImportZone, ReviewRow};

/// The near spelling's mark: the wand.
const GUESS: char = '\u{f0d0}';

/// The room one square button takes at a row's end, so a row that has none
/// in a place keeps the others where every other row has them.
fn no_button(commands: &mut Commands, kit: Kit) -> Entity {
    let side = kit
        .m
        .control
        .min(kit.m.scaled(36.0))
        .max(kit.m.scaled(28.0));
    commands
        .spawn((
            Node {
                width: px_fixed(side.max(kit.m.hit)),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// The room a `− n +` takes, kept empty: a commander is one card and has no
/// count to change, and its cost stands where every other row's does.
fn no_stepper(commands: &mut Commands, kit: Kit) -> Entity {
    let group = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(2.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let less = no_button(commands, kit);
    let count = commands
        .spawn((
            Node {
                min_width: kit.m.px(24.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let more = no_button(commands, kit);
    commands.entity(group).add_children(&[less, count, more]);
    group
}

/// A square button with the sentence it explains itself with.
fn tipped(
    commands: &mut Commands,
    kit: Kit,
    mark: char,
    on: bool,
    press: BuildPress,
    tip: &str,
) -> Entity {
    icon_button(
        commands,
        kit,
        mark,
        on,
        (
            Press::Build(press),
            crate::lobby::HoverHint(tip.to_string()),
        ),
    )
}

/// A name over a smaller line, each cut and never wrapped.
fn titled(
    commands: &mut Commands,
    kit: Kit,
    name: (&str, Color, bool),
    under: Option<(&str, Color)>,
) -> Entity {
    let m = kit.m;
    let fill = || Node {
        width: Val::Percent(100.0),
        min_width: px_fixed(0.0),
        overflow: Overflow::clip_x(),
        ..default()
    };
    let column = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                min_width: m.px(92.0),
                flex_shrink: 1.0,
                flex_grow: 2.0,
                flex_basis: px_fixed(0.0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let first = cell(commands, kit, name.0, m.text, name.1, name.2);
    commands.entity(first).insert(fill());
    commands.entity(column).add_child(first);
    if let Some((text, ink)) = under {
        let second = cell(commands, kit, text, m.small * 0.85, ink, false);
        commands.entity(second).insert(fill());
        commands.entity(column).add_child(second);
    }
    column
}

/// A word in a colour, on one line: "placeholder", "partial".
fn flag(commands: &mut Commands, kit: Kit, text: &str, ink: Color) -> Entity {
    commands
        .spawn((
            Text::new(text),
            tf_bold(kit.fonts, kit.m.small * 0.9),
            TextColor(ink),
            TextLayout::no_wrap(),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// How many of a found card the list already holds, on the pool row's own
/// gold pill.
fn held_pill(commands: &mut Commands, kit: Kit, text: &str) -> Entity {
    let m = kit.m;
    let pill = commands
        .spawn((
            Node {
                min_height: px_fixed(m.scaled(22.0).max(m.small * 1.6)),
                padding: UiRect::axes(m.px(8.0), px_fixed(0.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(tokens::GOLD.with_alpha(0.22)),
            Pickable::IGNORE,
        ))
        .id();
    let words = commands
        .spawn((
            Text::new(text),
            tf_bold(kit.fonts, m.small * 0.9),
            TextColor(tokens::GOLD),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(pill).add_child(words);
    pill
}

/// A list's heading in the review: its mark, its name and the copies in it.
pub(crate) fn import_head(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    zone: ImportZone,
    copies: u64,
    top: f32,
    height: f32,
) -> Entity {
    let m = kit.m;
    let (mark, said, ink) = match zone {
        ImportZone::Commander => (
            crate::hud::glyph::CROWN,
            Phrase::ImportZoneCommander,
            tokens::GOLD,
        ),
        ImportZone::Main => (
            crate::hud::glyph::LIBRARY,
            Phrase::ImportZoneMain,
            tokens::MUTED,
        ),
        ImportZone::Side => (
            crate::hud::glyph::ZONES,
            Phrase::ImportZoneSide,
            tokens::MUTED,
        ),
        ImportZone::Maybe => (
            crate::hud::glyph::QUESTION_CIRCLE,
            Phrase::ImportZoneMaybe,
            tokens::MUTED,
        ),
    };
    let row = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px_fixed(top),
                left: px_fixed(0.0),
                width: Val::Percent(100.0),
                height: px_fixed(height),
                align_items: AlignItems::Center,
                column_gap: m.px(6.0),
                padding: UiRect::axes(m.px(6.0), px_fixed(0.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let icon = glyph(commands, kit, mark, m.small * 0.9, ink);
    let name = caption(commands, kit, &said.fill(lang, &[&copies.to_string()]));
    commands.entity(row).add_children(&[icon, name]);
    row
}

/// One row of the review: a card the pool knows, or a name it does not.
pub(crate) fn import_row(
    commands: &mut Commands,
    kit: Kit,
    state: &LobbyState,
    at: usize,
    top: f32,
    pitch: f32,
) -> Option<Entity> {
    let deck = state.lobby.builder();
    let review = deck.import_review()?;
    let row = review.rows().get(at)?;
    let height = pitch - kit.m.scaled(4.0);
    Some(match row.slot.filter(|slot| deck.card(*slot).is_some()) {
        Some(slot) => known(commands, kit, state, (at, row, slot), top, height),
        None => unknown(commands, kit, state, (at, row), top, height),
    })
}

/// What moves a row to the other list, where there is one: its mark, its
/// press and its sentence.
fn mover(at: usize, zone: ImportZone) -> Option<(char, BuildPress, Phrase)> {
    match zone {
        ImportZone::Main => Some((
            crate::hud::glyph::ZONES,
            BuildPress::ImportRowTo(at, ImportZone::Side),
            Phrase::ImportRowToSide,
        )),
        ImportZone::Side | ImportZone::Maybe => Some((
            crate::hud::glyph::LIBRARY,
            BuildPress::ImportRowTo(at, ImportZone::Main),
            Phrase::ImportRowToMain,
        )),
        ImportZone::Commander => None,
    }
}

/// A row whose card the pool knows: print, name (and the printing the file
/// chose), cost, `− n +`, the other list, the crown, `×`.
#[allow(clippy::too_many_lines)] // one row, read left to right
fn known(
    commands: &mut Commands,
    kit: Kit,
    state: &LobbyState,
    (at, row, slot): (usize, &ReviewRow, usize),
    top: f32,
    height: f32,
) -> Entity {
    let deck = state.lobby.builder();
    let lang = state.lobby.lang();
    let m = kit.m;
    // Checked by the caller.
    let Some(card) = deck.card(slot) else {
        return commands.spawn(Node::default()).id();
    };
    let chosen = row.card.row().print;
    let hover =
        crate::buildui::print_hover(deck, card, (!chosen.is_empty()).then_some(&chosen), lang);
    let mut node = frame(kit, top, height);
    node.column_gap = m.px(6.0);
    let entity = commands
        .spawn((
            Role::Row,
            node,
            BackgroundColor(ROW_GROUND),
            crate::ambience::Feel::tinting_to(ROW_GROUND, ROW_HOT),
            Pickable::default(),
            hover.clone(),
            Press::Build(BuildPress::ImportRead(slot, Some(at))),
        ))
        .id();
    let thumb = print(
        commands,
        &hover,
        (height - m.scaled(6.0)).max(m.scaled(20.0)),
    );
    crate::lobby::preview::editions::track(commands, entity, thumb, slot, &chosen);
    let dot = pool::rarity_dot(commands, kit, deck.card_rarity(slot), lang);
    let ink = if card.coverage.trustworthy() {
        tokens::INK
    } else {
        tokens::MUTED
    };
    let printing = print_mark(&chosen);
    let title = titled(
        commands,
        kit,
        (&card.name, ink, false),
        (!printing.is_empty()).then_some((printing.as_str(), tokens::ACCENT)),
    );
    let mut kids = vec![thumb, dot, title];
    let leads = row.card.zone == ImportZone::Commander;
    let can_lead = card.commander || deck.import_row_can_lead(at);
    if leads && !can_lead {
        // Named as commander by the file, and no card that may lead: the
        // import will say so and leave the mark off.
        let warn = glyph(commands, kit, mark::WARN, m.small, tokens::GOLD);
        commands.entity(warn).insert((
            crate::lobby::HoverHint(Phrase::ImportNotALeader.fill(lang, &[&card.name])),
            Pickable::default(),
        ));
        kids.push(warn);
    }
    if let Some((said, ink)) = coverage_mark(card.coverage) {
        kids.push(flag(commands, kit, said.text(lang), ink));
    }
    if let Some(cost) =
        crate::manaui::spawn_cost_or_text(commands, kit.fonts, &card.mana_cost, m.small * 1.15)
    {
        kids.push(cost);
    }
    kids.push(if leads {
        no_stepper(commands, kit)
    } else {
        quantity::stepper(
            commands,
            kit,
            &row.card.count.to_string(),
            Press::Build(BuildPress::ImportRowLess(at)),
            Press::Build(BuildPress::ImportRowMore(at)),
        )
    });
    kids.push(match mover(at, row.card.zone) {
        Some((mark, press, tip)) => tipped(commands, kit, mark, false, press, tip.text(lang)),
        None => no_button(commands, kit),
    });
    kids.push(if leads {
        tipped(
            commands,
            kit,
            crate::hud::glyph::CROWN,
            true,
            BuildPress::ImportRowLead(at),
            Phrase::ImportRowUnlead.text(lang),
        )
    } else if can_lead {
        tipped(
            commands,
            kit,
            crate::hud::glyph::CROWN,
            false,
            BuildPress::ImportRowLead(at),
            Phrase::ImportRowLead.text(lang),
        )
    } else {
        no_button(commands, kit)
    });
    kids.push(tipped(
        commands,
        kit,
        mark::CLOSE,
        false,
        BuildPress::ImportRowRemove(at),
        Phrase::ImportRowRemove.text(lang),
    ));
    commands.entity(entity).add_children(&kids);
    entity
}

/// A row whose name the pool does not know: the name as written, the near
/// spelling to take with one press, the search to answer it, `− n +`, the
/// other list, `×`.
#[allow(clippy::too_many_lines)] // one row, read left to right
fn unknown(
    commands: &mut Commands,
    kit: Kit,
    state: &LobbyState,
    (at, row): (usize, &ReviewRow),
    top: f32,
    height: f32,
) -> Entity {
    let deck = state.lobby.builder();
    let lang = state.lobby.lang();
    let m = kit.m;
    // Before the pool has arrived no name is known to be unknown: the row
    // waits, in the plain ground.
    let waiting = !deck.loaded();
    let (ground, hot, ink) = if waiting {
        (ROW_GROUND, ROW_HOT, tokens::MUTED)
    } else {
        (
            tokens::GOLD.with_alpha(0.07),
            tokens::GOLD.with_alpha(0.13),
            tokens::GOLD,
        )
    };
    let mut node = frame(kit, top, height);
    node.column_gap = m.px(6.0);
    let entity = commands
        .spawn((
            Role::Row,
            node,
            BackgroundColor(ground),
            crate::ambience::Feel::tinting_to(ground, hot),
            Pickable::default(),
        ))
        .id();
    // Where a known row has its print: the same room, so the names line up.
    let tall = (height - m.scaled(6.0)).max(m.scaled(20.0));
    let plate = commands
        .spawn((
            Node {
                width: px_fixed((tall * 5.0 / 7.0).round()),
                height: px_fixed(tall.round()),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(4.0)),
                ..default()
            },
            BackgroundColor(ink.with_alpha(0.10)),
            BorderColor::all(ink.with_alpha(0.45)),
            Pickable::IGNORE,
        ))
        .id();
    let sign = glyph(
        commands,
        kit,
        if waiting {
            crate::hud::glyph::HOURGLASS
        } else {
            mark::WARN
        },
        m.small,
        ink,
    );
    commands.entity(plate).add_child(sign);
    // The rarity dot's room, kept empty.
    let gap = commands
        .spawn((
            Node {
                width: m.px(8.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // A flavor name two cards print is no unknown name: it is too many
    // cards, and the row says so rather than "not in the pool".
    let under = if waiting {
        Phrase::ImportWaitingForPool
    } else if row.flavor == Flavor::Shared {
        Phrase::ImportSharedFlavorName
    } else {
        Phrase::ImportUnknownCard
    };
    let printing = print_mark(&row.card.row().print);
    let info = if printing.is_empty() {
        under.text(lang).to_owned()
    } else {
        format!("{printing}  ·  {}", under.text(lang))
    };
    let title = titled(
        commands,
        kit,
        (&row.card.name, ink, false),
        Some((&info, tokens::MUTED)),
    );
    let mut kids = vec![plate, gap, title];
    if let Some(card) = row.guess.and_then(|slot| deck.card(slot)) {
        kids.push(controls::button_with_icon(
            commands,
            kit,
            GUESS,
            &Phrase::ImportDidYouMean.fill(lang, &[&card.name]),
            Weight::Secondary,
            Live::Yes,
            None,
            (
                Press::Build(BuildPress::ImportRowGuess(at)),
                crate::lobby::HoverHint(Phrase::ImportTakeGuess.text(lang).to_string()),
            ),
        ));
    }
    kids.push(if row.card.zone == ImportZone::Commander {
        no_stepper(commands, kit)
    } else {
        quantity::stepper(
            commands,
            kit,
            &row.card.count.to_string(),
            Press::Build(BuildPress::ImportRowLess(at)),
            Press::Build(BuildPress::ImportRowMore(at)),
        )
    });
    kids.push(match mover(at, row.card.zone) {
        Some((mark, press, tip)) => tipped(commands, kit, mark, false, press, tip.text(lang)),
        None => no_button(commands, kit),
    });
    // In the crown's place: a name nobody knows leads nothing, and the
    // search is what answers it.
    kids.push(if waiting {
        no_button(commands, kit)
    } else {
        tipped(
            commands,
            kit,
            crate::hud::glyph::MAGNIFIER,
            deck.import_review()
                .is_some_and(|it| it.replacing() == Some(at)),
            BuildPress::ImportRowReplace(at),
            Phrase::ImportReplace.text(lang),
        )
    });
    kids.push(tipped(
        commands,
        kit,
        mark::CLOSE,
        false,
        BuildPress::ImportRowRemove(at),
        Phrase::ImportRowRemove.text(lang),
    ));
    commands.entity(entity).add_children(&kids);
    entity
}

/// A pool card the review's search found: print, name and type line, cost,
/// how many the list already holds, and what takes it. With a pointer,
/// the row takes the result. A finger reads it and the buttons take it.
#[allow(clippy::too_many_lines)] // one row, read left to right
pub(crate) fn import_found(
    commands: &mut Commands,
    kit: Kit,
    state: &LobbyState,
    slot_of_card: usize,
    top: f32,
    pitch: f32,
) -> Option<Entity> {
    let deck = state.lobby.builder();
    let lang = state.lobby.lang();
    let review = deck.import_review()?;
    let card = deck.card(slot_of_card)?;
    let m = kit.m;
    let height = pitch - m.scaled(4.0);
    let hover = crate::buildui::print_hover(deck, card, None, lang);
    let entity = commands
        .spawn((
            Role::Row,
            frame(kit, top, height),
            BackgroundColor(ROW_GROUND),
            crate::ambience::Feel::tinting_to(ROW_GROUND, ROW_HOT),
            Press::Build(if m.touch() {
                BuildPress::ImportRead(slot_of_card, None)
            } else {
                BuildPress::ImportPick(slot_of_card, false)
            }),
            hover.clone(),
        ))
        .id();
    let thumb = print(
        commands,
        &hover,
        (height - m.scaled(4.0)).min(m.scaled(67.0)),
    );
    let info = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                row_gap: m.px(2.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let dot = pool::rarity_dot(commands, kit, deck.card_rarity(slot_of_card), lang);
    let name = cell(commands, kit, &card.name, m.text, tokens::INK, true);
    let mut first = vec![dot, name];
    if let Some((said, ink)) = coverage_mark(card.coverage) {
        first.push(flag(commands, kit, said.text(lang), ink));
    }
    let first = line(commands, kit, &first);
    let second = cell(commands, kit, &subline(card), m.small, tokens::MUTED, false);
    commands.entity(info).add_children(&[first, second]);
    let mut kids = vec![thumb, info];
    if let Some(cost) =
        crate::manaui::spawn_cost_or_text(commands, kit.fonts, &card.mana_cost, m.small * 1.25)
    {
        kids.push(cost);
    }
    let held = deck.import_held(slot_of_card);
    if held > 0 {
        kids.push(held_pill(
            commands,
            kit,
            &Phrase::ImportInList.fill(lang, &[&held.to_string()]),
        ));
    }
    if review.replacing().is_some() {
        kids.push(controls::button_with_icon(
            commands,
            kit,
            mark::CHECK,
            Phrase::ImportTakeGuess.text(lang),
            Weight::Secondary,
            Live::Yes,
            None,
            Press::Build(BuildPress::ImportPick(slot_of_card, false)),
        ));
    } else {
        kids.push(tipped(
            commands,
            kit,
            crate::hud::glyph::PLUS,
            false,
            BuildPress::ImportPick(slot_of_card, false),
            Phrase::ImportAddMain.text(lang),
        ));
        kids.push(tipped(
            commands,
            kit,
            crate::hud::glyph::ZONES,
            false,
            BuildPress::ImportPick(slot_of_card, true),
            Phrase::ImportAddSide.text(lang),
        ));
    }
    commands.entity(entity).add_children(&kids);
    Some(entity)
}
