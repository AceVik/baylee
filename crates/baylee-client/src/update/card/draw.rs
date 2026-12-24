//! Drawing a card on the shell's kit: its ground, title row, step
//! indicator, meter with its speed graph, folds, close mark and actions.

use super::super::{Fetch, Progress, Speeds, Step, UpdateButton, UpdateFold};
use super::look::{self, Action, CLOSE, Card, Fold, Look};
use super::transfer::DetailTransfer;
use super::{
    CardSize, ProgressFill, ProgressLine, ProgressPercent, ProgressStats, ROW_GAP, SparkBar,
    TOAST_BORDER, TOAST_GAP, ToastActions, ToastPlacement, ToastScroll, UpdateToast, bar_height,
    fill_width, meter, stats_text,
};
use crate::hud::{UiFonts, icon_tf, tf, tf_bold};
use crate::shellkit::controls::{self, Kit, Weight};
use crate::shellkit::role::Role;
use crate::shellkit::{px_fixed, tokens};
use baylee_client_core::i18n::{Lang, Phrase};
use bevy::color::Mix as _;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::{percent, px};

/// The accent edge on the card's left, as the lobby's toasts wear it.
const ACCENT_EDGE: f32 = 2.0;
/// The card's width at the default text step: wide enough for the full
/// German update title (`Update 0.1.0-beta.9b verfügbar`) to fit on one
/// line beside the close mark.
const CARD_WIDTH: f32 = 408.0;

/// The card's elevation over the painting: one soft shadow.
fn card_shadow() -> BoxShadow {
    BoxShadow(vec![ShadowStyle {
        color: Color::srgba(0.0, 0.0, 0.0, 0.45),
        x_offset: px_fixed(0.0),
        y_offset: px_fixed(6.0),
        spread_radius: px_fixed(0.0),
        blur_radius: px_fixed(18.0),
    }])
}

/// Figures that keep their width as they count: lining and tabular.
fn counting(fonts: &UiFonts, size: f32) -> TextFont {
    let mut font = tf(fonts, size);
    font.font_features = bevy::text::FontFeatures::builder()
        .enable(bevy::text::FontFeatureTag::LINING_FIGURES)
        .enable(bevy::text::FontFeatureTag::TABULAR_FIGURES)
        .build();
    font
}

/// A line of the card's text.
fn line(commands: &mut Commands, kit: Kit, text: String, ink: Color) -> Entity {
    commands
        .spawn((
            Text::new(text),
            TextLayout::new(Justify::Left, LineBreak::WordOrCharacter),
            Node {
                min_width: px_fixed(0.0),
                flex_shrink: 0.0,
                ..default()
            },
            tf(kit.fonts, kit.m.small),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id()
}

/// The title row: the mark in the accent and the title, which names the
/// version. Room is left on its right for the close mark.
fn title_row(commands: &mut Commands, kit: Kit, look: &Look, pad: f32) -> Entity {
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                min_width: px_fixed(0.0),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                padding: UiRect::right(px(if look.close {
                    (kit.m.hit - pad).max(0.0)
                } else {
                    0.0
                })),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let glyph = commands
        .spawn((
            Text::new(look.mark.to_string()),
            icon_tf(kit.fonts, kit.m.text * 0.86),
            TextColor(look.accent),
            Pickable::IGNORE,
        ))
        .id();
    let mark = commands
        .spawn((
            Node {
                width: kit.m.px(28.0),
                height: kit.m.px(28.0),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(look.accent.with_alpha(0.13)),
            Pickable::IGNORE,
        ))
        .add_child(glyph)
        .id();
    let title = commands
        .spawn((
            Text::new(look.title.clone()),
            TextLayout::new(Justify::Left, LineBreak::WordOrCharacter),
            // The rest of the row, whatever the text measures: a wrapping
            // text's own basis in a row is its narrowest, one character.
            Node {
                min_width: px_fixed(0.0),
                flex_basis: px_fixed(0.0),
                flex_grow: 1.0,
                flex_shrink: 1.0,
                ..default()
            },
            tf_bold(kit.fonts, kit.m.text),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(row).add_children(&[mark, title]);
    row
}

/// The stage with its share, the slim bar, and the line under it.
#[allow(clippy::too_many_lines)] // one meter widget: stage row, bar, caption
fn meter_part(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    stage: Fetch,
    progress: Option<&Progress>,
) -> Entity {
    let (fill, share, under) = meter(stage, progress, lang);
    let part = commands
        .spawn((
            Node {
                width: percent(100),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(5.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let head = commands
        .spawn((
            Node {
                width: percent(100),
                justify_content: JustifyContent::SpaceBetween,
                // Reserve the larger percentage line before the first
                // reading. The stage text alone is six pixels shorter.
                min_height: px((kit.m.text * 1.7).ceil()),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let said = match stage {
        Fetch::Downloading => Phrase::UpdateDownloading,
        Fetch::Paused => Phrase::UpdatePaused,
        Fetch::Verifying => Phrase::UpdateVerifying,
        Fetch::Unpacking => Phrase::UpdateUnpacking,
    };
    let stage_words = line(commands, kit, said.text(lang).to_owned(), tokens::INK);
    // The row's rest, as the title's: a wrapping text's own basis in a row
    // is one character wide.
    commands
        .entity(stage_words)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.flex_basis = px_fixed(0.0);
            node.flex_grow = 1.0;
            node.flex_shrink = 1.0;
        });
    let share = commands
        .spawn((
            ProgressPercent,
            Node {
                min_width: px(kit.m.text * 3.6),
                flex_shrink: 0.0,
                ..default()
            },
            Text::new(share),
            counting(kit.fonts, kit.m.text),
            TextColor(if stage == Fetch::Paused {
                tokens::GOLD
            } else {
                tokens::READY
            }),
            TextLayout::new(Justify::Right, LineBreak::NoWrap),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(head).add_children(&[stage_words, share]);
    let track = commands
        .spawn((
            Node {
                width: percent(100),
                height: kit.m.px(6.0),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(tokens::TRACK_OFF),
            Pickable::IGNORE,
        ))
        .id();
    let filled = commands
        .spawn((
            ProgressFill,
            Node {
                width: fill_width(fill),
                height: percent(100),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(if stage == Fetch::Paused {
                tokens::GOLD
            } else {
                tokens::READY
            }),
            BoxShadow(vec![ShadowStyle {
                color: if stage == Fetch::Paused {
                    tokens::GOLD
                } else {
                    tokens::READY
                }
                .with_alpha(0.45),
                x_offset: px_fixed(0.0),
                y_offset: px_fixed(0.0),
                spread_radius: px_fixed(0.0),
                blur_radius: px_fixed(6.0),
            }]),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(track).add_child(filled);
    let under = commands
        .spawn((
            ProgressLine,
            Text::new(under),
            TextLayout::new(Justify::Left, LineBreak::WordOrCharacter),
            Node {
                min_width: px_fixed(0.0),
                ..default()
            },
            counting(kit.fonts, kit.m.small),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(part).add_children(&[head, track, under]);
    part
}

/// How tall the speed graph stands.
const GRAPH_HEIGHT: f32 = 22.0;
/// The air between the samples, which share the remaining width.
const BAR_GAP: f32 = 1.0;

/// The speed's graph, its bars growing from the floor, and the statistics
/// beside it: what is redrawn in place as readings arrive
/// (`show_progress`).
#[allow(clippy::too_many_lines)] // two columns with a rolling graph and a live readout
fn graph_row(
    commands: &mut Commands,
    kit: Kit,
    speeds: &Speeds,
    stats: &str,
    retrying: bool,
) -> Entity {
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                min_width: px_fixed(0.0),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(10.0),
                // Reserve the graph and three caption lines from the first
                // reading. The bottom-anchored title must not bounce as
                // rates, streams, retries and resumed bytes appear.
                min_height: px((kit.m.small * 4.65).ceil() + kit.m.scaled(12.0)),
                padding: UiRect::axes(kit.m.px(10.), kit.m.px(6.)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(tokens::ACCENT.with_alpha(0.075)),
            Pickable::IGNORE,
        ))
        .id();
    let chart = commands
        .spawn((
            Node {
                width: percent(34),
                min_width: px_fixed(0.0),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let caption = line(
        commands,
        kit,
        Phrase::UpdateTransferSpeed.text(kit.language).to_owned(),
        tokens::INK,
    );
    let graph = commands
        .spawn((
            Node {
                height: kit.m.px(GRAPH_HEIGHT),
                width: percent(100),
                flex_shrink: 0.0,
                align_items: AlignItems::FlexEnd,
                column_gap: kit.m.px(BAR_GAP),
                padding: UiRect::horizontal(kit.m.px(2.0)),
                border_radius: BorderRadius::all(px_fixed(3.0)),
                ..default()
            },
            BackgroundColor(Color::BLACK.with_alpha(0.32)),
            Pickable::IGNORE,
        ))
        .id();
    let bars: Vec<Entity> = speeds
        .bars()
        .into_iter()
        .enumerate()
        .map(|(at, share)| {
            commands
                .spawn((
                    SparkBar(at),
                    Node {
                        flex_basis: px_fixed(0.0),
                        flex_grow: 1.0,
                        height: bar_height(share),
                        border_radius: BorderRadius::top(px_fixed(1.0)),
                        ..default()
                    },
                    BackgroundColor(tokens::ACCENT.with_alpha(if at + 1 == Speeds::LEN {
                        1.0
                    } else {
                        0.72
                    })),
                    Pickable::IGNORE,
                ))
                .id()
        })
        .collect();
    commands.entity(graph).add_children(&bars);
    commands.entity(chart).add_children(&[caption, graph]);
    let words = commands
        .spawn((
            ProgressStats,
            Text::new(stats),
            TextLayout::new(Justify::Left, LineBreak::WordOrCharacter),
            Node {
                min_width: px_fixed(0.0),
                flex_basis: px_fixed(0.0),
                flex_grow: 1.0,
                flex_shrink: 1.0,
                ..default()
            },
            counting(kit.fonts, kit.m.small * 0.92),
            TextColor(if retrying {
                tokens::GOLD
            } else {
                tokens::INK.with_alpha(0.86)
            }),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(row).add_children(&[chart, words]);
    row
}

/// Four equal stations. Keeping all four names on screen keeps the
/// positions stable as verification and unpacking begin.
fn step_row(commands: &mut Commands, kit: Kit, lang: Lang, at: Step, accent: Color) -> Entity {
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                min_width: px_fixed(0.0),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for step in Step::ALL {
        let current = step == at && at != Step::Ready;
        let done = look::step_mark(step, at).is_some();
        let tint = if done || current {
            accent
        } else {
            tokens::MUTED
        };
        let station = commands
            .spawn((
                Node {
                    min_width: px_fixed(0.0),
                    flex_basis: px_fixed(0.0),
                    flex_grow: 1.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: kit.m.px(3.0),
                    padding: UiRect::vertical(kit.m.px(5.0)),
                    border: UiRect::bottom(px_fixed(2.0)),
                    border_radius: BorderRadius::top(px_fixed(5.0)),
                    ..default()
                },
                BackgroundColor(if current {
                    accent.with_alpha(0.11)
                } else {
                    Color::NONE
                }),
                BorderColor::all(if done || current {
                    accent.with_alpha(if current { 1.0 } else { 0.55 })
                } else {
                    tokens::TRACK_OFF
                }),
                Pickable::IGNORE,
            ))
            .id();
        if let Some(mark) = look::step_mark(step, at) {
            let glyph = commands
                .spawn((
                    Text::new(mark.to_string()),
                    icon_tf(kit.fonts, kit.m.small * 0.7),
                    TextColor(tint),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(station).add_child(glyph);
        }
        let label = commands
            .spawn((
                Node {
                    min_width: px_fixed(0.),
                    // A wrapping text's intrinsic width in a row is a
                    // single character. Give it the station's full width
                    // after the optional check mark.
                    flex_basis: px_fixed(0.),
                    flex_grow: 1.0,
                    flex_shrink: 1.0,
                    ..default()
                },
                Text::new(look::step_label(step, lang)),
                tf_bold(kit.fonts, kit.m.small * 0.92),
                // On its lit ground the accent is too faint for a word.
                TextColor(if current { tokens::INK } else { tint }),
                TextLayout::new(Justify::Center, LineBreak::WordOrCharacter),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(station).add_child(label);
        commands.entity(row).add_child(station);
    }
    row
}

/// A fold keeps its hit area (including keyboard focus) while toggling.
#[derive(Component)]
struct FoldView {
    glyph: Entity,
    chevron: Entity,
    panel: Option<Entity>,
}

#[derive(Component)]
struct CopyLabel;

#[derive(SystemParam)]
pub(in crate::update) struct Parts<'w, 's> {
    pub(super) toasts: Query<'w, 's, Entity, With<UpdateToast>>,
    pub(super) body:
        Query<'w, 's, &'static ScrollPosition, (With<ToastScroll>, Without<ToastActions>)>,
    headers: Query<'w, 's, (&'static ChildOf, &'static UpdateFold, &'static mut FoldView)>,
    copy: Query<'w, 's, Entity, With<CopyLabel>>,
}

impl Parts<'_, '_> {
    /// Keep the scroll view, footer, speed graph and unrelated panel alive.
    /// Collapsed release notes have no text nodes, even for long releases.
    pub(super) fn refresh(
        &mut self,
        commands: &mut Commands,
        kit: Kit,
        card: &Card,
        previous: super::Folds,
        copied: bool,
    ) {
        if card.copied != copied
            && let Ok(label) = self.copy.single()
        {
            let caption = if card.copied {
                Phrase::UpdateCopied
            } else {
                Phrase::UpdateCopyDetails
            };
            commands
                .entity(label)
                .insert(Text::new(caption.text(kit.language)));
        }
        if card.folds == previous {
            return;
        }
        for (parent, which, mut view) in &mut self.headers {
            let open = match which {
                UpdateFold::Details => card.folds.details,
                UpdateFold::Notes => card.folds.notes,
            };
            if view.panel.is_some() == open {
                continue;
            }
            commands
                .entity(view.chevron)
                .insert(Text::new(look::chevron(open).to_string()));
            commands.entity(view.glyph).insert(TextColor(if open {
                tokens::ACCENT
            } else {
                tokens::MUTED
            }));
            if let Some(panel) = view.panel.take() {
                commands.entity(panel).despawn();
            } else {
                let panel = fold_body(commands, kit, *which, card);
                commands
                    .entity(parent.parent())
                    .insert(super::RevealSection)
                    .add_child(panel);
                view.panel = Some(panel);
            }
        }
    }
}

/// A fold's header and optional panel form a single scrollable block.
fn fold_header(commands: &mut Commands, kit: Kit, fold: &Fold, card: &Card) -> Entity {
    let face = commands
        .spawn((
            Node {
                width: percent(100),
                min_height: px_fixed(kit.m.hit.min(kit.m.control)),
                padding: UiRect::axes(kit.m.px(8.0), px_fixed(0.0)),
                column_gap: kit.m.px(8.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(tokens::ACCENT.with_alpha(0.06)),
            crate::ambience::Feel::tinting_to(tokens::ACCENT.with_alpha(0.06), tokens::HOVER),
            Pickable::IGNORE,
        ))
        .id();
    let words = commands
        .spawn((
            Text::new(fold.label.clone()),
            tf_bold(kit.fonts, kit.m.small),
            TextColor(tokens::INK),
            TextLayout::new(Justify::Left, LineBreak::WordOrCharacter),
            Pickable::IGNORE,
        ))
        .id();
    let chevron = commands
        .spawn((
            Text::new(look::chevron(fold.open).to_string()),
            icon_tf(kit.fonts, kit.m.small * 0.8),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    let glyph = commands
        .spawn((
            Text::new(
                match fold.which {
                    UpdateFold::Details => look::INFO,
                    UpdateFold::Notes => crate::hud::glyph::LOG,
                }
                .to_string(),
            ),
            icon_tf(kit.fonts, kit.m.small * 0.88),
            TextColor(if fold.open {
                tokens::ACCENT
            } else {
                tokens::MUTED
            }),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(words).insert(Node {
        flex_grow: 1.,
        min_width: px_fixed(0.),
        flex_basis: px_fixed(0.),
        ..default()
    });
    commands.entity(face).add_children(&[glyph, words, chevron]);
    let hit = commands
        .spawn((
            Role::Hit,
            fold.which,
            bevy::picking::hover::PickingInteraction::default(),
            Pickable::default(),
            Node {
                width: percent(100),
                min_width: px_fixed(0.0),
                flex_shrink: 0.0,
                ..default()
            },
        ))
        .id();
    commands.entity(hit).add_child(face);
    let group = commands
        .spawn((
            Node {
                width: percent(100),
                min_width: px_fixed(0.0),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(3.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(group).add_child(hit);
    let panel = fold.open.then(|| {
        let panel = fold_body(commands, kit, fold.which, card);
        commands.entity(group).add_child(panel);
        panel
    });
    commands.entity(hit).insert(FoldView {
        glyph,
        chevron,
        panel,
    });
    group
}

/// A folded-out part's lines, in a panel of their own so the release notes
/// read as a block.
fn fold_body(commands: &mut Commands, kit: Kit, which: UpdateFold, card: &Card) -> Entity {
    let panel = commands
        .spawn((
            Node {
                width: percent(100),
                min_width: px_fixed(0.0),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(5.0),
                padding: UiRect::axes(kit.m.px(10.0), kit.m.px(8.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(Color::BLACK.with_alpha(0.20)),
            Pickable::IGNORE,
        ))
        .id();
    if which == UpdateFold::Notes {
        let notes = card
            .offered
            .and_then(|o| o.notes.as_deref())
            .unwrap_or_default();
        let mut separated = false;
        for text in super::words::notes_lines(notes) {
            if text.is_empty() {
                separated = true;
                continue;
            }
            let heading = !text.starts_with(['•', ' ']) && text.chars().count() < 48;
            let item = line(commands, kit, text, tokens::INK);
            if separated {
                commands
                    .entity(item)
                    .entry::<Node>()
                    .and_modify(move |mut node| {
                        node.margin.top = kit.m.px(5.);
                    });
                separated = false;
            }
            if heading {
                commands
                    .entity(item)
                    .insert((tf_bold(kit.fonts, kit.m.small), TextColor(tokens::ACCENT)));
            }
            commands.entity(panel).add_child(item);
        }
    } else {
        for (glyph, text) in look::details(card, kit.language) {
            let detail = detail_row(commands, kit, glyph, text);
            commands.entity(panel).add_child(detail);
        }
        let facts = line(commands, kit, String::new(), tokens::MUTED);
        commands
            .entity(facts)
            .insert((DetailTransfer, counting(kit.fonts, kit.m.small)));
        commands
            .entity(facts)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.border = UiRect::top(px_fixed(1.));
                node.padding = UiRect::top(kit.m.px(5.));
                // Timing, speed, streams and retries share up to three lines
                // at desktop width. A new sample must not move the header.
                node.min_height = px((kit.m.small * 4.8).ceil() + kit.m.scaled(5.));
            });
        commands
            .entity(facts)
            .insert(BorderColor::all(tokens::TRACK_OFF));
        commands.entity(panel).add_child(facts);
    }
    panel
}

/// Keep the translated sentence intact. No splitting on punctuation or
/// guessing where the value goes in another language.
fn detail_row(commands: &mut Commands, kit: Kit, glyph: char, text: String) -> Entity {
    let verified = glyph == look::SHIELD;
    let mark = commands
        .spawn((
            Node {
                width: kit.m.px(18.),
                flex_shrink: 0.,
                ..default()
            },
            Text::new(glyph.to_string()),
            icon_tf(kit.fonts, kit.m.small * 0.84),
            TextLayout::new(Justify::Center, LineBreak::NoWrap),
            TextColor(if verified {
                tokens::ACCENT
            } else {
                tokens::MUTED
            }),
            Pickable::IGNORE,
        ))
        .id();
    let words = line(
        commands,
        kit,
        text,
        if verified {
            tokens::ACCENT
        } else {
            tokens::INK
        },
    );
    commands
        .entity(words)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.flex_basis = px_fixed(0.);
            node.flex_grow = 1.;
            node.flex_shrink = 1.;
        });
    let mut row = commands.spawn((
        Node {
            width: percent(100),
            flex_shrink: 0.,
            align_items: AlignItems::Center,
            column_gap: kit.m.px(7.),
            padding: UiRect::vertical(kit.m.px(if verified { 4. } else { 0. })),
            border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
            ..default()
        },
        Pickable::IGNORE,
    ));
    if verified {
        row.insert(BackgroundColor(tokens::ACCENT.with_alpha(0.09)));
    }
    row.add_children(&[mark, words]).id()
}

/// The close mark at the card's top right: a hit area as large as the
/// kit's, laid over the padding, so it hides the card without taking a row.
fn close_mark(commands: &mut Commands, kit: Kit) -> Entity {
    let face = commands
        .spawn((
            Node {
                width: kit.m.px(24.0),
                height: kit.m.px(24.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            crate::ambience::Feel::rising_to(Color::NONE, tokens::HOVER),
            Pickable::IGNORE,
        ))
        .id();
    let glyph = commands
        .spawn((
            Text::new(CLOSE.to_string()),
            icon_tf(kit.fonts, kit.m.small * 0.9),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(face).add_child(glyph);
    let hit = commands
        .spawn((
            Role::Hit,
            UpdateButton::Hide,
            bevy::picking::hover::PickingInteraction::default(),
            Pickable::default(),
            Node {
                position_type: PositionType::Absolute,
                top: px_fixed(0.0),
                right: px_fixed(0.0),
                width: px(kit.m.hit),
                height: px(kit.m.hit),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .id();
    commands.entity(hit).add_child(face);
    hit
}

/// One full-width control or half a pair. Unlike a toolbar button the
/// caption may wrap on a phone or with a larger text step. The kit owns
/// its focus target, motion, sheen and pressed treatment.
fn action_button(commands: &mut Commands, kit: Kit, action: Action) -> Entity {
    use crate::hud::glyph;
    let glyph = match action.does {
        UpdateButton::RestartNow | UpdateButton::TryAgain => glyph::REFRESH,
        UpdateButton::Later => glyph::CLOCK,
        UpdateButton::Defer => glyph::BELL,
        UpdateButton::Pause => look::PAUSE,
        UpdateButton::Resume => glyph::PLAY,
        UpdateButton::Cancel => look::CLOSE,
        UpdateButton::CopyDetails => glyph::COPY,
        UpdateButton::Open(_) => '\u{f0ac}',
        UpdateButton::Move(_) | UpdateButton::KeepOld => look::FOLDER,
        UpdateButton::TrashOld => '\u{f2ed}',
        _ => look::INFO,
    };
    let wide = matches!(
        action.does,
        UpdateButton::Defer | UpdateButton::Open(_) | UpdateButton::Move(_)
    );
    let (ground, rim, tint) = match action.weight {
        Weight::Primary => (tokens::PRIMARY, tokens::PRIMARY_EDGE, tokens::INK),
        Weight::Ghost => (Color::NONE, tokens::TRACK_OFF, tokens::MUTED),
        _ => (tokens::CONTROL, tokens::BORDER, tokens::ACCENT),
    };
    let face = commands
        .spawn((
            Role::Button,
            Node {
                flex_grow: 1.0,
                min_width: px_fixed(0.0),
                min_height: px_fixed(kit.m.control),
                padding: UiRect::axes(kit.m.px(9.0), kit.m.px(4.0)),
                column_gap: kit.m.px(6.0),
                align_items: AlignItems::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(rim),
        ))
        .id();
    if action.weight != Weight::Ghost {
        commands
            .entity(face)
            .insert(crate::shellkit::surfaces::elevation_control());
    }
    controls::attach_live_feel(commands, kit.look(), face, ground, action.weight);
    let icon = commands
        .spawn((
            Text::new(glyph.to_string()),
            icon_tf(kit.fonts, kit.m.small * 0.88),
            TextColor(tint),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    let words = commands
        .spawn((
            Node {
                min_width: px_fixed(0.),
                flex_grow: 1.,
                flex_basis: px_fixed(0.),
                ..default()
            },
            Text::new(action.label),
            tf_bold(kit.fonts, kit.m.small),
            TextColor(tokens::INK),
            TextLayout::new(Justify::Center, LineBreak::WordOrCharacter),
            Pickable::IGNORE,
        ))
        .id();
    if matches!(action.does, UpdateButton::CopyDetails) {
        commands.entity(words).insert(CopyLabel);
    }
    commands.entity(face).add_children(&[icon, words]);
    let hit = controls::hit(commands, kit, face, action.does);
    commands
        .entity(hit)
        .entry::<Node>()
        .and_modify(move |mut node| {
            // The flex line wraps both choices to whole rows before either
            // caption gets cramped. Keep the primary on the left otherwise.
            node.flex_basis = if wide { percent(100) } else { kit.m.px(154.0) };
            node.flex_grow = 1.;
            node.min_width = px_fixed(0.0);
            node.max_width = percent(100);
        });
    hit
}

/// The card's actions in a row that wraps; the release notes button spans
/// the full width of the card.
fn action_row(commands: &mut Commands, kit: Kit, actions: Vec<Action>) -> Entity {
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                min_width: px_fixed(0.0),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                row_gap: kit.m.px(6.0),
                flex_wrap: FlexWrap::Wrap,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for action in actions {
        let button = action_button(commands, kit, action);
        commands.entity(row).add_child(button);
    }
    row
}

/// An overflowing text column gets a draggable thumb in the existing
/// padding. Showing it takes no width away from the words, so a wrap at the
/// height threshold cannot make the bar appear and disappear in a loop.
fn reading_band(commands: &mut Commands, kit: Kit, body: Entity, close: bool) -> Entity {
    use baylee_client_kit::scrollbars::{OnlyWhenNeeded, StableGutter, slim_track, slim_width};
    let thumb = slim_track(commands, body, false);
    let width = slim_width(false);
    commands.entity(thumb).insert((
        OnlyWhenNeeded,
        StableGutter,
        Visibility::Hidden,
        Node {
            position_type: PositionType::Absolute,
            top: px(if close { kit.m.hit } else { 0. }),
            bottom: px_fixed(0.),
            right: px_fixed(-width - 2.),
            width: px_fixed(width),
            border_radius: BorderRadius::all(px_fixed(width * 0.5)),
            ..default()
        },
    ));
    commands
        .spawn((
            Node {
                width: percent(100),
                min_height: px_fixed(0.),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[body, thumb])
        .id()
}

/// Each row has its full natural height (`flex_shrink: 0`). Wrapped text
/// in a horizontal flex group can report its one-character-wide intrinsic
/// height as overflow even after the label fits on one line. Only the
/// actual row bounds should contribute to the scroll range.
fn scroll_row(commands: &mut Commands, parent: Entity, row: Entity) {
    commands.entity(row).entry::<Node>().and_modify(|mut node| {
        node.overflow = Overflow::clip_y();
    });
    commands.entity(parent).add_child(row);
}

#[allow(clippy::too_many_lines)] // one card assembled top to bottom
pub(super) fn spawn_card(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    card: &Card,
    offset: ScrollPosition,
) -> Entity {
    let look = Look::of(card, lang);
    let width = kit.m.scaled(CARD_WIDTH);
    let pad = kit.m.pad.min(kit.m.scaled(14.0));
    // Opaque, as the kit's sheets are: a card of words never lets the
    // painting through (the shell design, §2.2). The accent only tints
    // its top, and both stops are opaque, so the tint cannot thin it.
    let base = tokens::OPAQUE;
    let tinted = base.mix(&look.accent, 0.14);
    let edge = look.accent.with_alpha(0.35);
    let toast = commands
        .spawn((
            UpdateToast,
            ToastPlacement(false),
            CardSize { width, pad },
            Role::Toast,
            Node {
                position_type: PositionType::Absolute,
                right: px_fixed(TOAST_GAP),
                bottom: px_fixed(TOAST_GAP),
                width: px(width),
                min_width: px_fixed(0.0),
                min_height: px_fixed(0.0),
                overflow: Overflow::clip(),
                flex_direction: FlexDirection::Column,
                row_gap: px_fixed(ROW_GAP),
                padding: UiRect::all(px(pad)),
                border: UiRect::new(
                    px_fixed(ACCENT_EDGE),
                    px_fixed(TOAST_BORDER),
                    px_fixed(TOAST_BORDER),
                    px_fixed(TOAST_BORDER),
                ),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                ..default()
            },
            BackgroundColor(base),
            BackgroundGradient::from(LinearGradient::to_bottom(vec![tinted.into(), base.into()])),
            BorderColor {
                top: edge,
                right: edge,
                bottom: edge,
                left: look.accent.with_alpha(0.9),
            },
            card_shadow(),
            GlobalZIndex(tokens::z::TOAST),
        ))
        .id();
    let body = commands
        .spawn((
            ToastScroll,
            offset,
            Node {
                width: percent(100),
                min_width: px_fixed(0.0),
                min_height: px_fixed(0.0),
                flex_direction: FlexDirection::Column,
                row_gap: px_fixed(ROW_GAP),
                overflow: Overflow::scroll_y(),
                ..default()
            },
        ))
        .id();
    let band = reading_band(commands, kit, body, look.close);
    commands.entity(toast).add_child(band);
    let title = title_row(commands, kit, &look, pad);
    scroll_row(commands, body, title);
    if let Some(at) = look.step {
        let steps = step_row(commands, kit, lang, at, look.accent);
        scroll_row(commands, body, steps);
    }
    if let Some(stage) = look.fetch {
        let part = meter_part(commands, kit, lang, stage, card.progress);
        scroll_row(commands, body, part);
    }
    if look.graph {
        let stats = stats_text(card.progress, card.retry, lang);
        let graph = graph_row(commands, kit, card.speeds, &stats, card.retry.is_some());
        scroll_row(commands, body, graph);
    }
    for text in &look.lines {
        let said = line(commands, kit, text.clone(), tokens::MUTED);
        scroll_row(commands, body, said);
    }
    for fold in &look.folds {
        let header = fold_header(commands, kit, fold, card);
        scroll_row(commands, body, header);
    }
    let close = look.close;
    if !look.actions.is_empty() {
        let actions = commands
            .spawn((
                ToastActions,
                ToastScroll,
                ScrollPosition::default(),
                Node {
                    width: percent(100),
                    min_width: px_fixed(0.0),
                    min_height: px_fixed(0.0),
                    flex_shrink: 0.0,
                    flex_direction: FlexDirection::Column,
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
            ))
            .id();
        let row = action_row(commands, kit, look.actions);
        scroll_row(commands, actions, row);
        commands.entity(toast).add_child(actions);
    }
    if close {
        let mark = close_mark(commands, kit);
        commands.entity(toast).add_child(mark);
    }
    toast
}
