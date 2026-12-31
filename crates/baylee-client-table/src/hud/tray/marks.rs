//! The quiet words behind a card's type: when it came to its pile and from
//! where, what holds it there, and whether it can be played from there.
//!
//! Only what the client was told. A card whose move no line of the log tells
//! says nothing about it, and why a card moved is not told at all.

#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use baylee_client_core::browser::group::exiled_with;
use baylee_client_core::gamelog::Came;
use baylee_view::LogZone;
use std::collections::BTreeMap;

/// When each card came, read from the log once for a whole list.
pub(super) type Arrivals = BTreeMap<ObjectId, Came>;

/// For a list whose cards lie in no pile.
pub(super) static NO_ARRIVALS: Arrivals = BTreeMap::new();

/// Where the cards of a pile are for the log.
const fn log_zone(zone: BrowseZone) -> Option<LogZone> {
    match zone {
        BrowseZone::Graveyard(_) => Some(LogZone::Graveyard),
        BrowseZone::Exile(_) => Some(LogZone::Exile),
        BrowseZone::Command(_) => Some(LogZone::Command),
        _ => None,
    }
}

/// "Turn 4 · from the battlefield".
fn came_words(ctx: &GridCtx<'_>, row: &BrowseRow) -> Option<String> {
    let came = ctx.came.get(&row.id)?;
    if Some(came.to) != log_zone(row.zone) {
        return None;
    }
    let yours = row.zone.seat() == Some(ctx.view.seat);
    let from = match came.from {
        LogZone::Battlefield => Phrase::LogFromBattlefield,
        LogZone::Hand if yours => Phrase::LogFromHandYou,
        LogZone::Hand => Phrase::LogFromOwnHand,
        LogZone::Library if yours => Phrase::LogFromLibraryYou,
        LogZone::Library => Phrase::LogFromOwnLibrary,
        LogZone::Graveyard if yours => Phrase::LogFromGraveyardYou,
        LogZone::Graveyard => Phrase::LogFromOwnGraveyard,
        LogZone::Exile => Phrase::LogFromExile,
        LogZone::Command => Phrase::LogFromCommand,
        LogZone::Stack => Phrase::LogFromStack,
    };
    Some(Phrase::RowCame.fill(ctx.lang, &[&came.turn.to_string(), from.text(ctx.lang)]))
}

/// Lighter than the edge so the words still read on a chosen row's gold.
pub(super) const PLAYABLE: Color = Color::srgb(1.0, 0.794, 0.411);

/// What is said behind the type of the card, the most useful first.
fn marks_of(ctx: &GridCtx<'_>, row: &BrowseRow, ink: Color) -> Vec<(String, Color)> {
    let mut marks = Vec::new();
    if row.marks.castable {
        marks.push((Phrase::RowPlayable.text(ctx.lang).to_string(), PLAYABLE));
    }
    let host = exiled_with(ctx.view, row.id).and_then(|host| ctx.view.object(host));
    if let Some(host) = host {
        let name = crate::face::name_in(host, ctx.view, ctx.faces.texts, ctx.lang);
        marks.push((Phrase::RowExiledWith.fill(ctx.lang, &[&name]), ink));
    }
    marks.extend(came_words(ctx, row).map(|words| (words, ink)));
    marks
}

/// The type line of a row with its marks behind it. The type keeps its width
/// as long as there is any, and the marks run out first.
pub(super) fn spawn_kind(
    commands: &mut Commands,
    ctx: &GridCtx<'_>,
    row: &BrowseRow,
    kind: &str,
    (size, ink): (f32, Color),
) -> Option<Entity> {
    let marks = marks_of(ctx, row, ink);
    if kind.is_empty() && marks.is_empty() {
        return None;
    }
    let line = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(7),
                width: percent(100),
                min_width: px(0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if !kind.is_empty() {
        let kind = elided(commands, tf(ctx.fonts, size), kind, ink);
        commands.entity(line).add_child(kind);
    }
    for (words, ink) in marks {
        let dot = commands
            .spawn((
                Node {
                    width: px(3),
                    height: px(3),
                    flex_shrink: 0.0,
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(ink.with_alpha(0.8)),
                Pickable::IGNORE,
            ))
            .id();
        let mark = elided(
            commands,
            tf(ctx.fonts, super::letters(TRAY_BADGE_SIZE)),
            &words,
            ink,
        );
        commands
            .entity(mark)
            .entry::<Node>()
            .and_modify(|mut node| node.flex_shrink = 3.0);
        commands.entity(line).add_children(&[dot, mark]);
    }
    Some(line)
}

/// The light before the name of a card that is new in its pile.
pub(super) fn spawn_new(commands: &mut Commands, lang: Lang) -> Entity {
    commands
        .spawn((
            Node {
                width: px(6),
                height: px(6),
                flex_shrink: 0.0,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(palette::CANDLE),
            looks::glow(5.0),
            crate::hud::Hint(
                baylee_client_core::i18n::sentence_case(Phrase::FlagNew.text(lang)).into_owned(),
            ),
        ))
        .id()
}
