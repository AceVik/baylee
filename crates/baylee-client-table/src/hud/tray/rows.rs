//! The rows: a card, or several equal ones, on a plate of its own.

use super::looks::{EDGE, Inks, PLATE_R, Stands, glow, plate_ground, plate_light, spawn_edge};
use super::notes::{note_of, spawn_note};
#[allow(clippy::wildcard_imports)] // the tray's own vocabulary
use super::*;
use baylee_client_core::browser::Line;
use baylee_client_core::card_face::{Stats, TextBlock};

/// One more, or one fewer, of the equal cards on a line.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct TrayStep {
    /// Any card of the line.
    pub object: ObjectId,
    /// Whether one is added.
    pub more: bool,
}

/// How a line stands towards the answer.
pub(super) fn stands(ctx: &GridCtx<'_>, line: &Line) -> Stands {
    if line.taken > 0 || line.row.standing.selected {
        Stands::Chosen
    } else if ctx.asked && !line.row.standing.selectable {
        Stands::Rest
    } else {
        Stands::Plain
    }
}

/// The lines as rows, small or `large`.
pub(super) fn spawn_rows(
    commands: &mut Commands,
    list: Entity,
    lines: &[Line],
    large: bool,
    ctx: &GridCtx<'_>,
    stores: &mut Stores<'_, '_, '_>,
) {
    for line in lines {
        let row = spawn_row(commands, line, large, ctx, stores);
        commands.entity(list).add_child(row);
    }
}

/// The measures of a row.
struct Cut {
    high: f32,
    pad: f32,
    thumb: f32,
    mark: f32,
    name: f32,
    kind: f32,
    /// Whether the first words of the card stand under its type.
    text: bool,
}

impl Cut {
    fn of(large: bool, measure: f32) -> Self {
        let phone = FINGER.get().phone;
        let (high, pad, thumb) = super::list_row();
        if large && !phone {
            return Self {
                high: TRAY_BIG_ROW_H,
                pad: TRAY_BIG_ROW_PAD,
                thumb: TRAY_BIG_THUMB_W,
                mark: TRAY_BIG_BOX,
                name: TRAY_NAME_SIZE + 1.5,
                kind: super::letters(TRAY_TYPE_SIZE + 0.5),
                text: true,
            };
        }
        Self {
            high,
            pad,
            thumb,
            mark: TRAY_BOX,
            name: if phone {
                TRAY_NAME_SIZE - 1.0
            } else {
                TRAY_NAME_SIZE
            },
            kind: super::letters(TRAY_TYPE_SIZE),
            text: !phone && measure >= 300.0,
        }
    }
}

/// One line of the list: the card's edge, a box to tick where it can be
/// taken, its picture, and beside that its name with the price, its type and
/// the first words it says. What else there is to be said stands at the right.
fn spawn_row(
    commands: &mut Commands,
    line: &Line,
    large: bool,
    ctx: &GridCtx<'_>,
    stores: &mut Stores<'_, '_, '_>,
) -> Entity {
    let cut = Cut::of(large, ctx.measure);
    let row = &line.row;
    let stand = stands(ctx, line);
    let slot = row_slot(commands, line, stand, &cut, ctx.asked);
    let edge = spawn_edge(commands, row.edge(), stand);
    commands.entity(slot).add_child(edge);
    if ctx.asked {
        let mark = spawn_mark(commands, ctx.fonts, row, cut.mark);
        commands.entity(slot).add_child(mark);
    }
    let thumb = spawn_picture(commands, ctx, row, cut.thumb, stand, stores);
    light_thumb(commands, thumb, reach_in(ctx.lit, row.id));
    commands.entity(slot).add_child(thumb);

    let face = facts_of(row, ctx.view, ctx.faces);
    let words = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                row_gap: px(if cut.text { 2.0 } else { 1.0 }),
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let Inks {
        loud, kind: ink, ..
    } = Inks::of(stand);
    let title = spawn_title(commands, ctx, line, face.as_ref(), (cut.name, loud));
    commands.entity(words).add_child(title);
    let kind = face
        .as_ref()
        .map_or_else(String::new, |face| face.type_line.clone());
    if let Some(kind) = marks::spawn_kind(commands, ctx, row, &kind, (cut.kind, ink)) {
        commands.entity(words).add_child(kind);
    }
    if cut.text
        && let Some(says) = face.as_ref().and_then(first_words)
    {
        let says = spawn_says(commands, ctx.fonts, &says, stand);
        commands.entity(words).add_child(says);
    }
    commands.entity(slot).add_child(words);
    if let Some(stats) = face.as_ref().and_then(stats_of) {
        let stats = dialog_label(commands, ctx.fonts, &stats, cut.name - 0.5, loud);
        commands.entity(slot).add_child(stats);
    }
    if let Some(note) = note_of(ctx, row) {
        let note = spawn_note(commands, ctx.fonts, note);
        commands.entity(slot).add_child(note);
    }
    if ctx.asked && ctx.several && line.copies.len() > 1 && row.standing.selectable {
        let step = spawn_stepper(commands, ctx.fonts, ctx.lang, line);
        commands.entity(slot).add_child(step);
    }
    if row.pile.is_some() && FINGER.get().side > 0.0 {
        let grip = spawn_grip(commands, ctx.fonts);
        commands.entity(slot).add_child(grip);
    }
    slot
}

/// What a finger takes a row of an order along by at once: anywhere else on
/// it, it rests first or scrolls.
fn spawn_grip(commands: &mut Commands, fonts: &UiFonts) -> Entity {
    let glyph = commands
        .spawn((
            Text::new(glyph::GRIP.to_string()),
            icon_tf(fonts, 13.0),
            TextColor(palette::DIALOG_SOFT),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .spawn((
            super::drag::CardGrip,
            Node {
                width: px(tall(24.0)),
                align_self: AlignSelf::Stretch,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::default(),
        ))
        .add_child(glyph)
        .id()
}

/// The name, its price beside it and how many of it there are.
fn spawn_title(
    commands: &mut Commands,
    ctx: &GridCtx<'_>,
    line: &Line,
    face: Option<&CardFace>,
    (size, ink): (f32, Color),
) -> Entity {
    let title = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(8),
                width: percent(100),
                min_width: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if line.row.marks.fresh {
        let new = marks::spawn_new(commands, ctx.lang);
        commands.entity(title).add_child(new);
    }
    let name = elided(commands, tf_bold(ctx.fonts, size), &line.row.name, ink);
    commands.entity(title).add_child(name);
    if line.copies.len() > 1 {
        let many = format!("\u{d7}{}", line.copies.len());
        let many = dialog_label(commands, ctx.fonts, &many, size - 1.0, palette::LEDGE_SOFT);
        commands.entity(title).add_child(many);
    }
    if let Some(face) = face.filter(|face| !face.cost.is_empty()) {
        let cost = spawn_cost(commands, ctx.fonts, face, size + 1.5);
        commands.entity(title).add_child(cost);
    }
    if let Some(mark) = helper::mark_of(commands, ctx, line.row.id) {
        commands.entity(title).add_child(mark);
    }
    title
}

/// The card's price, drawn and not spelled.
pub(super) fn spawn_cost(
    commands: &mut Commands,
    fonts: &UiFonts,
    face: &CardFace,
    pip: f32,
) -> Entity {
    let pips = commands
        .spawn((
            Node {
                column_gap: px(1.5),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for symbol in &face.cost {
        let pip = crate::manaui::spawn_pip(
            commands,
            fonts,
            baylee_client_core::manapip::pip(*symbol),
            pip,
        );
        commands.entity(pips).add_child(pip);
    }
    pips
}

/// The first thing the card says, on one line.
fn first_words(face: &CardFace) -> Option<String> {
    let says = face
        .body
        .iter()
        .find(|block| matches!(block, TextBlock::Rules(_)))?
        .text();
    let line = says.lines().find(|line| !line.trim().is_empty())?;
    Some(line.trim().to_owned())
}

/// The first words of the card, quietly, running out at the right.
fn spawn_says(commands: &mut Commands, fonts: &UiFonts, says: &str, stand: Stands) -> Entity {
    let ink = Inks::of(stand).says;
    let line = crate::manaui::spawn_rich(commands, fonts, says, TRAY_SAYS_SIZE, ink);
    commands
        .entity(line)
        .insert(TextLayout::linebreak(bevy::text::LineBreak::NoWrap));
    let clip = clipped(
        commands,
        line,
        Node {
            width: percent(100),
            ..default()
        },
    );
    let out = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(0),
                top: px(0),
                bottom: px(0),
                width: px(40),
                ..default()
            },
            looks::runs_out(stand),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(clip).add_child(out);
    clip
}

/// A creature's numbers, or a planeswalker's.
pub(super) fn stats_of(face: &CardFace) -> Option<String> {
    Some(match face.stats? {
        Stats::PowerToughness {
            power, toughness, ..
        } => format!("{power}/{toughness}"),
        Stats::Loyalty(loyalty) => loyalty.to_string(),
    })
}

/// One fewer, how many of how many, one more.
pub(super) fn spawn_stepper(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    line: &Line,
) -> Entity {
    let (taken, all) = (line.taken, line.copies.len());
    let step = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(4),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let button = |commands: &mut Commands, mark: char, more: bool, lit: bool| {
        let side = tall(24.0);
        let hint = if more {
            Phrase::BrowseOneMore
        } else {
            Phrase::BrowseOneFewer
        };
        let ink = if lit {
            palette::DIALOG_INK
        } else {
            palette::DIALOG_LINE
        };
        let button = commands
            .spawn((
                Node {
                    width: px(side),
                    height: px(side),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(palette::DIALOG),
                BorderColor::all(palette::DIALOG_LINE),
                children![(
                    Text::new(mark.to_string()),
                    icon_tf(fonts, 9.0),
                    TextColor(ink),
                    Pickable::IGNORE,
                )],
            ))
            .id();
        if lit {
            commands.entity(button).insert((
                TrayStep {
                    object: line.row.id,
                    more,
                },
                UiButton,
                crate::hud::Hint(hint.text(lang).to_owned()),
                Feel::rising_to(palette::DIALOG, palette::DIALOG_LIT),
            ));
        }
        button
    };
    let fewer = button(commands, glyph::MINUS, false, taken > 0);
    let said = dialog_label(
        commands,
        fonts,
        &format!("{taken}/{all}"),
        TRAY_TYPE_SIZE,
        palette::DIALOG_INK,
    );
    let more = button(commands, glyph::PLUS, true, taken < all);
    commands.entity(step).add_children(&[fewer, said, more]);
    step
}

/// What is printed on the row's card: a hidden one by the card it is, and
/// any other by what the view shows of it.
pub(super) fn facts_of(
    row: &BrowseRow,
    view: &PlayerView,
    faces: &FaceCtx<'_>,
) -> Option<CardFace> {
    if let Some(card) = row.secret.and_then(|secret| secret.card) {
        return crate::face::of_identity(card.index, card.face, faces.texts);
    }
    view.object(row.id).map(|o| faces.facts(o)).or_else(|| {
        baylee_client_core::decision::known_cards(view)
            .find(|h| h.id == row.id)
            .map(|h| crate::face::of_hand(h, faces.texts))
    })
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
        Some(seat) if seat == view.seat && browser.sides().is_none() => name,
        Some(seat) => {
            let who = seat_name(lang, Some(statics), seat);
            Phrase::BrowseZoneOf.fill(lang, &[&name, &who])
        }
    };
    let count = browser.tab_count(zone, view);
    Phrase::BrowseTabCount.fill(lang, &[&named, &count.to_string()])
}

/// The plate a line stands on: the thing a press lands on, before anything is
/// written on it.
///
/// Its ground is lit from the left in the card's own colour. A chosen one
/// glows; one the keyboard stands on has the candle's rim. Every plate keeps
/// the room for its rim, so that nothing moves as it passes.
///
/// Lit under the pointer and never lifted: growing a line of writing grows
/// the sentence on it. The hot end is stated both ways round, because
/// `Feel`'s own hover keeps a colour's alpha (see [`Feel::hot`]).
fn row_slot(
    commands: &mut Commands,
    line: &Line,
    stand: Stands,
    cut: &Cut,
    ticked: bool,
) -> Entity {
    let row = &line.row;
    let (high, pad) = (cut.high, cut.pad);
    let air = if FINGER.get().phone { 1.0 } else { 2.0 };
    let (fill, hot) = plate_ground(stand);
    let gap = super::air(super::TRAY_GAP);
    let tick = if ticked { cut.mark + gap } else { 0.0 };
    let words = EDGE + super::air(8.0) + tick + cut.thumb + gap;
    let rim = if row.standing.focused {
        palette::CANDLE
    } else if stand == Stands::Chosen {
        palette::CANDLE_EDGE
    } else {
        palette::DIALOG_LINE.with_alpha(if stand == Stands::Rest { 0.4 } else { 1.0 })
    };
    let slot = commands
        .spawn((
            TrayCard { object: row.id },
            UiButton,
            Node {
                align_items: AlignItems::Center,
                column_gap: px(gap),
                height: px(high - 2.0 * air),
                margin: UiRect::axes(px(super::air(TRAY_PLATE_SIDE)), px(air)),
                padding: UiRect::new(
                    px(EDGE + super::air(8.0)),
                    px(super::air(12.0)),
                    px((pad - air - 1.0).max(0.0)),
                    px((pad - air - 1.0).max(0.0)),
                ),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(PLATE_R)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(fill),
            plate_light(row.edge(), stand, words),
            BorderColor::all(rim),
            Feel::tinting_to(fill, hot),
        ))
        .id();
    if stand == Stands::Chosen {
        commands.entity(slot).insert(glow(9.0));
    }
    grabbable(commands, slot, row);
    slot
}

/// A card of an order says under the pointer that it can be taken along.
pub(super) fn grabbable(commands: &mut Commands, card: Entity, row: &BrowseRow) {
    if row.pile.is_some() {
        let held = row.standing.selected;
        commands
            .entity(card)
            .insert(crate::shellkit::pointer::Grabbable { held });
    }
}

/// A card's picture on a row or a tile, darker where the question does not
/// take it.
pub(super) fn spawn_picture(
    commands: &mut Commands,
    ctx: &GridCtx<'_>,
    row: &BrowseRow,
    width: f32,
    stand: Stands,
    stores: &mut Stores<'_, '_, '_>,
) -> Entity {
    let small = width <= TRAY_TILE_MAX;
    let normal = || BrowseRow {
        art: row.art.map(|art| ImageKey {
            size: ArtSize::Normal,
            ..art
        }),
        ..row.clone()
    };
    let large = !small
        && row.art.is_some_and(|key| {
            !stores.textures.has_failed(ImageKey {
                size: ArtSize::Normal,
                ..key
            })
        });
    let missing = row.art.is_none_or(|key| stores.textures.has_failed(key));
    let draw = |commands: &mut Commands, row: &BrowseRow, stores: &mut Stores<'_, '_, '_>| {
        spawn_thumb(
            commands,
            ctx.lang,
            row,
            ctx.statics,
            stores.textures,
            ctx.assets,
            ctx.fonts,
            stores.cards,
            width,
        )
    };
    let picture = if missing && large {
        draw(commands, &normal(), stores)
    } else if missing
        && (ctx.browser.compares() || ctx.browser.gathers())
        && ctx.browser.can_read(ctx.view, row.id)
        && let Some(face) = facts_of(row, ctx.view, ctx.faces)
    {
        // A token or an unavailable print still has a face. Use the same
        // one as the preview, and only for a card the seat can read.
        spawn_card_art(
            commands,
            ctx.lang,
            stores.textures.card_back(),
            Some(&face),
            width,
            width * TRAY_THUMB_H / TRAY_THUMB_W,
            crate::face::Detail::Compact,
            ctx.fonts,
            CardLook::flat(palette::DIALOG, finish_of(ctx.statics, row.art)),
            stores.cards.as_deref_mut(),
            &ctx.faces.widths,
        )
    } else {
        draw(commands, row, stores)
    };
    commands.entity(picture).insert(super::drag::TrayPicture);
    if large && !missing {
        // The large picture over the small one, which is there at once.
        let large = draw(commands, &normal(), stores);
        commands
            .entity(large)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.position_type = PositionType::Absolute;
                node.left = px(0);
                node.top = px(0);
            });
        commands.entity(picture).add_child(large);
    }
    if stand == Stands::Rest {
        let shade = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    right: px(0),
                    top: px(0),
                    bottom: px(0),
                    border_radius: card_radius(width),
                    ..default()
                },
                BackgroundColor(palette::DIALOG.with_alpha(0.58)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(picture).add_child(shade);
    }
    picture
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
