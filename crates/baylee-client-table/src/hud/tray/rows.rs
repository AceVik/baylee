//! The rows: every card in the ticked zones as a line, a big line or a
//! tile.

use super::notes::{note_of, spawn_note};
use super::tiles::spawn_grid;
#[allow(clippy::wildcard_imports)] // the tray's own vocabulary
use super::*;

/// The rows in the shape the view asks for: a line each, a big line each,
/// or tiles.
#[allow(clippy::too_many_arguments)] // the rows, the shape, and the stores
pub(super) fn spawn_rows(
    commands: &mut Commands,
    list: Entity,
    lang: Lang,
    rows: &[BrowseRow],
    mode: ViewMode,
    grid: GridCtx<'_>,
    faces: &FaceCtx<'_>,
    textures: &mut CardTextures,
    assets: &AssetServer,
    cards: &mut Option<&mut UiCards<'_>>,
) {
    match mode {
        ViewMode::Detailed | ViewMode::Large => {
            let mut last = None;
            let noted = rows.iter().any(|row| note_of(lang, row).is_some());
            for row in rows {
                if last != Some(run_of(row)) {
                    if let Some(head) = spawn_run_head(commands, lang, row, &grid) {
                        commands.entity(list).add_child(head);
                    }
                    last = Some(run_of(row));
                }
                let node = if mode == ViewMode::Large {
                    spawn_big_row(
                        commands,
                        lang,
                        row,
                        grid.view,
                        grid.statics,
                        textures,
                        assets,
                        grid.fonts,
                        faces,
                        cards,
                        reach_in(grid.lit, row.id),
                    )
                } else {
                    spawn_row(
                        commands,
                        lang,
                        row,
                        grid.view,
                        grid.statics,
                        textures,
                        assets,
                        grid.fonts,
                        faces,
                        cards,
                        reach_in(grid.lit, row.id),
                        type_beside(grid.measure),
                        noted,
                    )
                };
                commands.entity(list).add_child(node);
            }
        }
        ViewMode::Grid => spawn_grid(commands, list, lang, rows, grid, textures, assets, cards),
    }
}

/// One row of the list: a checkbox, a thumbnail, the name, the cost in pips
/// and the type line, and what else is to be said of the card where any row
/// here is `noted`. The type line stands `beside` the name, or under it where
/// the list is too narrow for both ([`type_beside`]).
#[allow(clippy::too_many_arguments)] // the row, the view, and the stores
fn spawn_row(
    commands: &mut Commands,
    lang: Lang,
    row: &BrowseRow,
    view: &PlayerView,
    statics: &GameStatic,
    textures: &mut CardTextures,
    assets: &AssetServer,
    fonts: &UiFonts,
    faces: &FaceCtx<'_>,
    cards: &mut Option<&mut UiCards<'_>>,
    reach: Option<crate::Reach>,
    beside: bool,
    noted: bool,
) -> Entity {
    let (high, pad, thumb) = super::list_row();
    let slot = row_slot(commands, row, high, pad);

    let mark = spawn_mark(commands, fonts, row, TRAY_BOX);
    commands.entity(slot).add_child(mark);

    let thumb = spawn_thumb(
        commands, lang, row, statics, textures, assets, fonts, cards, thumb,
    );
    light_thumb(commands, thumb, reach);
    commands.entity(slot).add_child(thumb);

    // ---- the name ----
    //
    // The one thing on the row that grows, with `flex_basis: 0` beside it:
    // grow alone divides only the slack left after every fixed column, which
    // on a narrow sheet is nothing at all.
    let name = dialog_text(
        commands,
        fonts,
        &row.name,
        TRAY_NAME_SIZE,
        palette::DIALOG_INK,
    );
    let grows = Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_width: px(0),
        ..default()
    };
    let words = if beside {
        clipped(commands, name, grows)
    } else {
        let line = Node {
            width: percent(100),
            ..default()
        };
        let name = clipped(commands, name, line);
        commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(3),
                    ..grows
                },
                Pickable::IGNORE,
            ))
            .add_child(name)
            .id()
    };
    commands.entity(slot).add_child(words);

    // ---- the cost, drawn and not spelled ----
    //
    // The face is what carries it: a `BrowseRow` has the projected mana
    // *value*, which is what the sort key reads, and a number is not a price.
    let pips = spawn_cost(commands, fonts, row, view, faces);
    commands.entity(slot).add_child(pips);

    // ---- the type line ----
    let built = facts_of(row, view, faces);
    let types = built
        .as_ref()
        .map_or_else(String::new, |f| f.type_line.clone());
    let type_line = dialog_text(
        commands,
        fonts,
        &types,
        super::letters(TRAY_TYPE_SIZE),
        palette::DIALOG_SOFT,
    );
    let (width, column) = if beside && noted {
        (px(TRAY_TYPE_W), slot)
    } else if beside {
        // Without notes their room is the type line's.
        (px(TRAY_TYPE_W + TRAY_GAP + TRAY_BADGE_W), slot)
    } else {
        (percent(100), words)
    };
    let type_line = clipped(
        commands,
        type_line,
        Node {
            width,
            flex_shrink: 0.0,
            ..default()
        },
    );
    commands.entity(column).add_child(type_line);

    if noted {
        let note = spawn_note(commands, fonts, note_of(lang, row));
        commands.entity(slot).add_child(note);
    }

    slot
}

/// The run a row stands in: the cards found often before are one of their
/// own, ahead of their pile's.
pub(super) const fn run_of(row: &BrowseRow) -> (bool, BrowseZone) {
    (row.often.is_some(), row.zone)
}

/// The line that starts one pile's run of tiles, or the one of the cards a
/// search found often before. `None` where there is nothing to tell apart.
///
/// The pile's name and then a rule to the right edge, which is the cheapest
/// thing that reads as a heading in a panel whose only other horizontal line
/// is the rule under a row. It is drawn only when more than one pile is
/// showing: with one tab ticked the tabs above have already said which, and a
/// heading repeating the tab would be chrome on every grid the panel draws.
pub(super) fn spawn_run_head(
    commands: &mut Commands,
    lang: Lang,
    row: &BrowseRow,
    ctx: &GridCtx<'_>,
) -> Option<Entity> {
    if !ctx.headed && ctx.often.is_none() {
        return None;
    }
    let says = match ctx.often {
        Some(often) if row.often.is_some() => often.to_owned(),
        _ => zone_label(
            lang,
            row.zone,
            ctx.view,
            ctx.statics,
            ctx.browser,
            ctx.interaction,
        ),
    };
    let head = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(super::air(super::TRAY_GAP)),
                padding: UiRect::new(
                    px(super::air(super::TRAY_SIDE)),
                    px(super::air(super::TRAY_SIDE)),
                    px(super::air(super::TRAY_TILE_GAP)),
                    px(0),
                ),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let words = dialog_label(commands, ctx.fonts, &says, 10.5, palette::DIALOG_SOFT);
    let rule = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                height: px(1),
                ..default()
            },
            BackgroundColor(palette::DIALOG_LINE),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(head).add_children(&[words, rule]);
    // The list is the player's: the way to forget it stands beside it.
    if row.often.is_some() {
        let forget = crate::hud::answer_sized(
            commands,
            ctx.fonts,
            &format!("{}…", Phrase::SeatKeyForget.text(lang)),
            crate::hud::ButtonWeight::Secondary,
            None,
            crate::hud::CORNER_BUTTON,
            super::letters(TRAY_TYPE_SIZE),
        );
        commands.entity(forget).insert(crate::hud::MenuButton {
            action: crate::hud::MenuAction::Remembered,
        });
        commands.entity(head).add_child(forget);
    }
    Some(head)
}

/// What is printed on the row's card: a hidden one by the card it is, and
/// any other by what the view shows of it.
fn facts_of(row: &BrowseRow, view: &PlayerView, faces: &FaceCtx<'_>) -> Option<CardFace> {
    if let Some(card) = row.secret.and_then(|secret| secret.card) {
        return crate::face::of_identity(card.index, card.face, faces.texts);
    }
    view.object(row.id).map(|o| faces.facts(o)).or_else(|| {
        baylee_client_core::decision::known_cards(view)
            .find(|h| h.id == row.id)
            .map(|h| crate::face::of_hand(h, faces.texts))
    })
}

/// The card's price, drawn and not spelled.
///
/// The face is what carries it: a [`BrowseRow`] has the projected mana
/// *value*, which is what the sort key reads, and a number is not a price.
fn spawn_cost(
    commands: &mut Commands,
    fonts: &UiFonts,
    row: &BrowseRow,
    view: &PlayerView,
    faces: &FaceCtx<'_>,
) -> Entity {
    let pips = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(2),
                flex_shrink: 0.0,
                // A reserve rather than a fit, so the type lines beside them
                // start in one column down the whole list. A cost longer than
                // four pips takes the room it needs and pushes the name in,
                // which is the right way round: the name has the slack.
                min_width: px(TRAY_COST_W),
                justify_content: JustifyContent::FlexEnd,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let built = facts_of(row, view, faces);
    for symbol in built.iter().flat_map(|face| face.cost.iter()) {
        let pip = crate::manaui::spawn_pip(
            commands,
            fonts,
            baylee_client_core::manapip::pip(*symbol),
            TRAY_PIP,
        );
        commands.entity(pips).add_child(pip);
    }
    pips
}

/// One row of the **large** list: the box, a picture at the one size the art
/// actually has, and beside them the name, with what else is to be said of
/// the card under it.
///
/// It is the detailed row with the type line taken out and the picture
/// doubled, and the type line is the right thing to lose: it was the widest
/// fixed column on the row, and at 73 pixels the frame's colour and a
/// creature's silhouette are legible off the art itself. The name goes up one
/// size and the cost stays beside it, because a name and a price are what a
/// player is scanning for.
///
/// The box grows with the row rather than staying at 15: this is the view a
/// player picks when they are *choosing*, and a tick target that shrank
/// relative to everything around it would be the control going the wrong way.
#[allow(clippy::too_many_arguments)] // the row, the view, and the stores
fn spawn_big_row(
    commands: &mut Commands,
    lang: Lang,
    row: &BrowseRow,
    view: &PlayerView,
    statics: &GameStatic,
    textures: &mut CardTextures,
    assets: &AssetServer,
    fonts: &UiFonts,
    faces: &FaceCtx<'_>,
    cards: &mut Option<&mut UiCards<'_>>,
    reach: Option<crate::Reach>,
) -> Entity {
    let slot = row_slot(commands, row, TRAY_BIG_ROW_H, TRAY_BIG_ROW_PAD);

    let mark = spawn_mark(commands, fonts, row, TRAY_BIG_BOX);
    commands.entity(slot).add_child(mark);

    let thumb = spawn_thumb(
        commands,
        lang,
        row,
        statics,
        textures,
        assets,
        fonts,
        cards,
        TRAY_BIG_THUMB_W,
    );
    light_thumb(commands, thumb, reach);
    commands.entity(slot).add_child(thumb);

    // The two lines beside the picture. The column grows and its children are
    // the ones allowed to clip, so a long name shortens instead of pushing
    // the cost off the row.
    let words = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                row_gap: px(6),
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    let title = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(super::air(super::TRAY_GAP)),
                width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let name = dialog_text(
        commands,
        fonts,
        &row.name,
        TRAY_NAME_SIZE + 1.5,
        palette::DIALOG_INK,
    );
    let name = clipped(
        commands,
        name,
        Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_width: px(0),
            ..default()
        },
    );
    let pips = spawn_cost(commands, fonts, row, view, faces);
    commands.entity(title).add_children(&[name, pips]);

    commands.entity(words).add_child(title);
    if let Some(note) = note_of(lang, row) {
        let note = spawn_note(commands, fonts, Some(note));
        commands.entity(words).add_child(note);
    }
    commands.entity(slot).add_child(words);

    slot
}

/// What a zone tab reads. A pile belonging to a seat says whose it is,
/// because at a table of four "Graveyard" alone names nothing — and every tab
/// says how many cards are in it, which is the one thing the deleted pile
/// chips carried that nothing else on the sheet does.
///
/// The count goes in brackets rather than after a separator because the
/// dialog's typography already means something by a bracket: [`dialog_text`]
/// hands a bracketed run to [`palette::DIALOG_SOFT`], so "Graveyard (12)" is
/// drawn as a name with a grey aside beside it and reads as one.
pub(super) fn zone_label(
    lang: Lang,
    zone: BrowseZone,
    view: &PlayerView,
    statics: &GameStatic,
    browser: &Browser,
    interaction: Option<&baylee_client_core::Interaction>,
) -> String {
    let name = zone.label_in(view, interaction).text(lang).to_string();
    let named = match zone.seat() {
        None => name,
        Some(seat) if seat == view.seat => name,
        Some(seat) => {
            let who = seat_name(lang, Some(statics), seat);
            Phrase::BrowseZoneOf.fill(lang, &[&name, &who])
        }
    };
    let count = browser.tab_count(zone, view, interaction);
    Phrase::BrowseTabCount.fill(lang, &[&named, &count.to_string()])
}

/// The row itself: the thing a click lands on, before anything is written in
/// it.
///
/// Both lists build one of these, which is what keeps them one list in two
/// sizes rather than two lists — the picking, the chosen wash, the focus rail
/// and the hover behaviour are stated once here and neither view may differ
/// about them.
///
/// Candle, and a wash of it rather than a fill: a chosen row is still a row
/// being read. The tick and the ink carry the claim.
///
/// The hot end is stated both ways round, because `Feel`'s own hover keeps a
/// colour's alpha (see [`Feel::hot`]): an unchosen row rests at nothing and
/// would be lifted to a brighter nothing, and a chosen one rests at a tenth
/// and would be lifted to a paler tenth. A hundred rows that did not answer
/// the pointer is the whole list not answering it.
pub(super) fn row_slot(commands: &mut Commands, row: &BrowseRow, height: f32, pad: f32) -> Entity {
    let (fill, hot) = if row.standing.selected {
        (palette::CANDLE_WASH, palette::CANDLE_WASH_LIT)
    } else {
        (Color::NONE, palette::DIALOG_LIT)
    };
    commands
        .spawn((
            TrayCard { object: row.id },
            UiButton,
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(super::air(super::TRAY_GAP)),
                width: percent(100),
                // Explicit rather than whatever the thumbnail happens to make
                // it: the sheet's whole height is counted in rows, so a row
                // whose height was an accident of its tallest child would put
                // that arithmetic one text metric away from being wrong.
                height: px(height),
                padding: UiRect::axes(px(super::air(super::TRAY_SIDE)), px(pad)),
                // Every row carries the focus rail's width, and only the
                // focused one carries its colour: a border that appeared
                // would shift that row's whole content sideways, and a list
                // whose rows step in and out as the focus passes is worse to
                // read than no focus at all.
                border: UiRect {
                    left: px(TRAY_FOCUS),
                    bottom: px(1),
                    ..default()
                },
                flex_shrink: 0.0,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(fill),
            BorderColor {
                left: if row.standing.focused {
                    palette::CANDLE_EDGE
                } else {
                    Color::NONE
                },
                bottom: palette::DIALOG_LINE,
                ..BorderColor::all(Color::NONE)
            },
            // Lit, never lifted. A row is a *line of writing* — a tick, a
            // picture, a name, the pips, a type line — and `Feel::lift`'s own
            // doc names that as the case that must stay at zero: growing a
            // row grows the sentence on it. A hundred of them under a moving
            // pointer is a list that reflows while it is being read, which is
            // half of what the owner reported as the dialog flickering.
            Feel::tinting_to(fill, hot),
        ))
        .id()
}

/// The box a row is ticked in, or the number saying where it stands in an
/// ordering.
///
/// A number rather than a tick for an ordering, because "third" is not a
/// brighter kind of "chosen" — and it stands in the box's own place, so a
/// list of ordered cards reads down the same gutter a list of ticked ones
/// does. A row the question will not take leaves it empty rather than drawing
/// a box that cannot be ticked.
///
/// Four states decided before the node is spawned rather than patched into it
/// afterwards: a radius is a field of `Node` and not a component of its own,
/// so "insert a rounder corner" would mean writing the whole `Node` back over
/// itself.
///
/// `size` is the one thing the three views differ about, and the glyph inside
/// is scaled from it rather than given: a mark that kept a nine-point tick
/// while its box grew to twenty would be a tick rattling around in a box.
pub(super) fn spawn_mark(
    commands: &mut Commands,
    fonts: &UiFonts,
    row: &BrowseRow,
    size: f32,
) -> Entity {
    let (fill, edge, radius, glyph_in) = if row.place.is_some() {
        (
            palette::CANDLE,
            palette::CANDLE,
            size / 2.0,
            row.place.map(|place| place.to_string()),
        )
    } else if row.standing.selected {
        (
            palette::CANDLE,
            palette::CANDLE,
            3.0,
            Some(glyph::CHECK.to_string()),
        )
    } else if row.standing.selectable {
        (Color::NONE, palette::DIALOG_SOFT, 3.0, None)
    } else {
        (Color::NONE, Color::NONE, 3.0, None)
    };
    let mark = commands
        .spawn((
            Node {
                width: px(size),
                height: px(size),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(radius)),
                ..default()
            },
            BackgroundColor(fill),
            BorderColor::all(edge),
            Pickable::IGNORE,
        ))
        .id();
    if let Some(inside) = glyph_in {
        // The ordering's number is set in the text face and the tick in the
        // icon one, because a tick is a glyph the text face does not have.
        // Checked again on the change from Inter: Alegreya Sans has no
        // U+2713 either.
        let face = if row.place.is_some() {
            tf(fonts, size * 9.5 / TRAY_BOX)
        } else {
            icon_tf(fonts, size * 9.0 / TRAY_BOX)
        };
        let ink = commands
            .spawn((
                Text::new(inside),
                face,
                TextColor(palette::DIALOG),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(mark).add_child(ink);
    }
    mark
}

/// The card's picture, at whatever size the view draws it.
///
/// `built` is deliberately not passed to it: a built face draws the name, the
/// cost and the type line onto the card, and at forty pixels wide all three
/// would be a grey smear. A list says those three things beside it, in
/// letters a person can read; a grid says them in the hover preview.
///
/// Every view asks for the same [`ImageKey`] — the one the row already
/// carries — so making the picture bigger costs no texture at all. See
/// [`TRAY_BIG_THUMB_W`] for what bounds the size.
///
/// [`ImageKey`]: baylee_client_core::images::ImageKey
#[allow(clippy::too_many_arguments)] // a row, the stores, and one number
pub(super) fn spawn_thumb(
    commands: &mut Commands,
    lang: Lang,
    row: &BrowseRow,
    statics: &GameStatic,
    textures: &mut CardTextures,
    assets: &AssetServer,
    fonts: &UiFonts,
    cards: &mut Option<&mut UiCards<'_>>,
    width: f32,
) -> Entity {
    if let Some(goods) = crate::itemart::identity::run_art(row.art) {
        return crate::towerui::inspectable(commands, goods, fonts, lang, width);
    }
    let height = width * 88.0 / 63.0;
    let thumb = if let Some(key) = row.art {
        let image = textures.get(key, statics, assets);
        spawn_card_art(
            commands,
            lang,
            image,
            None,
            width,
            height,
            crate::face::Detail::Compact,
            fonts,
            // No keyword sheath: nothing in the browser is on a battlefield,
            // and a card in a graveyard wearing an indestructible border
            // would be claiming something the rules do not say.
            CardLook::art(key, finish_of(statics, Some(key))),
            cards.as_deref_mut(),
            // No face is drawn here, so nothing is fitted.
            &crate::face::Widths::of(None),
        )
    } else {
        // A token in a graveyard, or a card this seat may not identify.
        commands
            .spawn((
                Node {
                    width: px(width),
                    height: px(height),
                    flex_shrink: 0.0,
                    border_radius: card_radius(width),
                    ..default()
                },
                BackgroundColor(palette::DIALOG_LIT),
            ))
            .id()
    };
    commands.entity(thumb).insert(Pickable::IGNORE);
    thumb
}
