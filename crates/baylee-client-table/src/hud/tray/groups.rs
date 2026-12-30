//! The list under its headings: what stands over a run of lines, and the
//! lines in the shape the player likes.

use super::rows::{spawn_rows, zone_label};
use super::tiles::spawn_tiles;
#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use baylee_client_core::browser::{Group, Heading};

/// Folds and unfolds the cards the question does not offer.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct TrayFold;

/// How high a heading stands, the air over it included.
pub(super) const HEAD_H: f32 = 30.0;

/// A heading's height here: a phone has less air.
pub(super) fn head_high() -> f32 {
    if FINGER.get().phone { 24.0 } else { HEAD_H }
}

/// Every group with its heading.
pub(super) fn spawn_groups(
    commands: &mut Commands,
    list: Entity,
    groups: &[Group],
    mode: ViewMode,
    ctx: &GridCtx<'_>,
    stores: &mut Stores<'_, '_, '_>,
) {
    for group in groups {
        if let Some(heading) = group.heading {
            let head = spawn_heading(commands, group, heading, ctx);
            commands.entity(list).add_child(head);
        }
        match mode {
            ViewMode::Detailed | ViewMode::Large => {
                let large = mode == ViewMode::Large;
                spawn_rows(commands, list, &group.lines, large, ctx, stores);
            }
            ViewMode::Grid => spawn_tiles(commands, list, &group.lines, ctx, stores),
        }
    }
}

/// What a heading says, its count behind it.
fn words_of(heading: Heading, cards: usize, ctx: &GridCtx<'_>) -> String {
    let lang = ctx.lang;
    let counted = |words: &str| Phrase::BrowseTabCount.fill(lang, &[words, &cards.to_string()]);
    match heading {
        Heading::Often => match ctx.often {
            Some(card) => Phrase::OftenSearchedWith.fill(lang, &[card]),
            None => counted(Phrase::BrowseOffered.text(lang)),
        },
        Heading::Offered => counted(Phrase::BrowseOffered.text(lang)),
        Heading::Others => counted(Phrase::BrowseOthers.text(lang)),
        Heading::Nothing => Phrase::BrowseNothingHere.text(lang).to_owned(),
        // The pile's own count is of all of it, whatever is filtered away.
        Heading::Pile(zone) => zone_label(
            lang,
            zone,
            ctx.view,
            ctx.statics,
            ctx.browser,
            ctx.interaction,
        ),
        Heading::Kind(kind) => counted(kind.label().text(lang)),
        Heading::Cost(cost) => {
            counted(&format!("{} {cost}", Phrase::FilterKeyManaValue.text(lang)))
        }
    }
}

/// A fixed heading over one of two scrolling lists.
pub(super) fn pile_heading(commands: &mut Commands, zone: BrowseZone, ctx: &GridCtx<'_>) -> Entity {
    let heading = Heading::Pile(zone);
    let group = Group {
        heading: Some(heading),
        cards: ctx.browser.tab_count(zone, ctx.view),
        folded: None,
        lines: vec![],
    };
    spawn_heading(commands, &group, heading, ctx)
}

/// A run's name, then a rule that runs out to the right.
fn spawn_heading(
    commands: &mut Commands,
    group: &Group,
    heading: Heading,
    ctx: &GridCtx<'_>,
) -> Entity {
    let head = commands
        .spawn((
            Node {
                height: px(head_high()),
                align_items: AlignItems::End,
                column_gap: px(super::air(super::TRAY_GAP)),
                padding: UiRect::new(
                    px(super::air(super::TRAY_SIDE)),
                    px(super::air(super::TRAY_SIDE)),
                    px(0),
                    px(5),
                ),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // A pile keeps its own mark and colour wherever it is named.
    let tint = match heading {
        Heading::Pile(zone) => {
            let mark = commands
                .spawn((
                    Text::new(super::bar::zone_mark(Some(zone)).to_string()),
                    icon_tf(ctx.fonts, 11.0),
                    TextColor(looks::accent(Some(zone))),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(head).add_child(mark);
            looks::accent(Some(zone))
        }
        Heading::Offered | Heading::Often => palette::CANDLE,
        _ => palette::DIALOG_SOFT,
    };
    let ink = if matches!(heading, Heading::Others) {
        palette::DIALOG_SOFT
    } else {
        palette::DIALOG_INK
    };
    let says = words_of(heading, group.cards, ctx);
    let words = dialog_label(commands, ctx.fonts, &says, TRAY_HEADING_SIZE, ink);
    commands.entity(head).add_child(words);
    let rule = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                height: px(1),
                margin: UiRect::bottom(px(6)),
                ..default()
            },
            looks::rule(tint),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(head).add_child(rule);
    if let Some(folded) = group.folded {
        let mark = if folded {
            glyph::CHEVRON_DOWN
        } else {
            glyph::CHEVRON_UP
        };
        let mark = commands
            .spawn((
                Text::new(mark.to_string()),
                icon_tf(ctx.fonts, 10.0),
                TextColor(palette::DIALOG_INK),
                Node {
                    margin: UiRect::bottom(px(3)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(head).add_child(mark).insert((
            TrayFold,
            UiButton,
            Pickable::default(),
            BackgroundColor(Color::NONE),
            Feel::tinting_to(Color::NONE, palette::DIALOG_LIT),
        ));
    }
    // The list is the player's: the way to forget it stands beside it.
    if heading == Heading::Often {
        let forget = crate::hud::answer_sized(
            commands,
            ctx.fonts,
            &format!("{}\u{2026}", Phrase::SeatKeyForget.text(ctx.lang)),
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
    head
}
