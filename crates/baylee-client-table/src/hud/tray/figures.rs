//! The statistics of what is listed, beside it
//! ([`baylee_client_core::browser::figures`]).
//!
//! Folded away until they are asked for. A block that has nothing to say is
//! left out, and under five cards one sentence is all there is.

use super::chips::TrayAct;
use super::spawn::Drawing;
#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use crate::hud::Scrolls;
use baylee_client_core::browser::figures::{COLUMNS, Figures, Shade};
use baylee_client_core::browser::frame::{Beside, Frame};
use baylee_client_core::deckbuilder::Group as Kind;
use baylee_client_core::manapip;

mod gauges;
mod odds;

/// Keyboard order in a reveal's type legend, where the largest count comes first.
#[derive(Component)]
pub(crate) struct TypeFilter(pub usize, pub Kind);

/// How tall the curve's highest column is.
const CURVE: f32 = 48.0;

/// Everything in the statistics is written in one of three ways.
struct Pen<'c, 'w, 's, 'a> {
    commands: &'c mut Commands<'w, 's>,
    d: Ink<'c>,
    drawing: Option<&'c Drawing<'a>>,
}

#[derive(Clone, Copy)]
struct Ink<'a> {
    fonts: &'a UiFonts,
    lang: Lang,
}

/// The same three charts, without a zone's graveyard or library questions.
pub(in crate::hud) fn charts(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    figures: &Figures,
    selected: Option<Kind>,
    phone: bool,
) -> Entity {
    let mut pen = Pen {
        commands,
        d: Ink { fonts, lang },
        drawing: None,
    };
    let root = pen.column(12.);
    let mut blocks = Vec::new();
    blocks.extend(kinds(&mut pen, figures, Some((selected, phone))));
    blocks.extend(curve(&mut pen, figures));
    blocks.extend(shades(&mut pen, figures));
    let sum = figures.costs.iter().map(|n| u64::from(*n)).sum::<u64>();
    blocks.push(pen.says(
        &format!("{}  ∑ {sum}", Phrase::SeenSum.text(lang)),
        palette::DIALOG_INK,
    ));
    pen.put(root, &blocks);
    root
}

impl Pen<'_, '_, '_, '_> {
    fn column(&mut self, gap: f32) -> Entity {
        self.commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(gap),
                    width: percent(100),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id()
    }

    fn line(&mut self, gap: f32) -> Entity {
        self.commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(gap),
                    row_gap: px(4),
                    flex_wrap: FlexWrap::Wrap,
                    width: percent(100),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id()
    }

    /// A sentence, on as many lines as it takes.
    fn says(&mut self, words: &str, ink: Color) -> Entity {
        self.commands
            .spawn((
                Text::new(words.to_owned()),
                tf(self.d.fonts, super::letters(12.5)),
                TextColor(ink),
                Node {
                    width: percent(100),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id()
    }

    /// A small heading.
    fn heading(&mut self, words: &str) -> Entity {
        dialog_label(
            self.commands,
            self.d.fonts,
            words,
            super::letters(11.5),
            palette::CANDLE,
        )
    }

    /// A bar filled to `part`, with a tick where `goal` lies.
    fn bar(&mut self, (part, tint): (f32, Color), goal: Option<f32>, high: f32) -> Entity {
        let bar = self
            .commands
            .spawn((
                Node {
                    height: px(high),
                    flex_grow: 1.0,
                    min_width: px(0),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(palette::DIALOG),
                BoxShadow::new(Color::BLACK.with_alpha(0.35), px(0), px(0), px(0), px(2)),
                Pickable::IGNORE,
            ))
            .id();
        if part > 0.0 {
            let fill = self
                .commands
                .spawn((
                    Node {
                        width: percent(100.0 * part.min(1.0)),
                        min_width: px(high),
                        height: percent(100),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    looks::filled(tint),
                    Pickable::IGNORE,
                ))
                .id();
            self.commands.entity(bar).add_child(fill);
        }
        if let Some(goal) = goal.filter(|goal| *goal < 1.0) {
            let tick = self
                .commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(100.0 * goal),
                        top: px(-3),
                        bottom: px(-3),
                        width: px(2),
                        ..default()
                    },
                    BackgroundColor(palette::DIALOG_INK),
                    Pickable::IGNORE,
                ))
                .id();
            self.commands.entity(bar).add_child(tick);
        }
        bar
    }

    fn put(&mut self, parent: Entity, children: &[Entity]) {
        self.commands.entity(parent).add_children(children);
    }
}

/// The tint a kind is drawn in wherever kinds stand side by side: six soft
/// inks and none of them a colour of mana.
const fn tint_of(kind: Kind) -> Color {
    match kind {
        Kind::Creature => Color::srgb(0.878, 0.604, 0.227),
        Kind::Instant => Color::srgb(0.780, 0.420, 0.290),
        Kind::Sorcery => Color::srgb(0.600, 0.380, 0.420),
        Kind::Artifact => Color::srgb(0.560, 0.600, 0.640),
        Kind::Enchantment => Color::srgb(0.820, 0.740, 0.560),
        Kind::Land => Color::srgb(0.480, 0.530, 0.330),
        Kind::Planeswalker | Kind::Battle | Kind::Other => Color::srgb(0.470, 0.400, 0.540),
    }
}

/// The statistics, in a column of their own or over the list.
pub(super) fn spawn_figures(commands: &mut Commands, d: &Drawing<'_>, names: Names<'_>) -> Entity {
    let frame = d.frame();
    let beside = frame.beside == Beside::Next;
    let aside = commands
        .spawn((
            Node {
                position_type: if beside {
                    PositionType::Relative
                } else {
                    PositionType::Absolute
                },
                right: px(0),
                top: px(0),
                bottom: px(0),
                width: px(if beside { Frame::ASIDE } else { frame.list }),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                row_gap: px(14),
                padding: UiRect::axes(px(16), px(12)),
                border: UiRect::left(px(1)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            BackgroundColor(palette::DIALOG),
            BorderColor::all(palette::DIALOG_LINE),
            looks::aside_light(),
            Scrolls,
        ))
        .id();
    let figures = d.browser.counted(d.view, d.interaction, names);
    let mut pen = Pen {
        commands,
        d: Ink {
            fonts: d.fonts,
            lang: d.lang,
        },
        drawing: Some(d),
    };
    let head = spawn_title(&mut pen, &figures);
    pen.put(aside, &[head]);
    let mut blocks = Vec::new();
    if figures.is_few() {
        blocks.extend(sentence(&mut pen, &figures));
    } else {
        blocks.extend(kinds(&mut pen, &figures, None));
        blocks.extend(curve(&mut pen, &figures));
        blocks.extend(shades(&mut pen, &figures));
        blocks.extend(creatures(&mut pen, &figures));
    }
    blocks.extend(gauges::spawn_gauges(&mut pen));
    blocks.extend(odds::library(&mut pen));
    pen.put(aside, &blocks);
    aside
}

/// How many cards there are, large, and the way out.
fn spawn_title(pen: &mut Pen<'_, '_, '_, '_>, figures: &Figures) -> Entity {
    let line = pen.line(8.0);
    let number = dialog_label(
        pen.commands,
        pen.d.fonts,
        &figures.cards.to_string(),
        22.0,
        palette::DIALOG_INK,
    );
    let name = dialog_label(
        pen.commands,
        pen.d.fonts,
        Phrase::BuildTabStats.text(pen.d.lang),
        super::letters(12.5),
        palette::DIALOG_SOFT,
    );
    let close = head_button(pen.commands, pen.d.fonts, glyph::CLOSE);
    pen.commands
        .entity(close)
        .insert(TrayAct::Figures)
        .entry::<Node>()
        .and_modify(|mut node| node.margin = UiRect::left(Val::Auto));
    pen.put(line, &[number, name, close]);
    line
}

/// "Creatures 2 · Sorceries 1", and what they cost.
fn sentence(pen: &mut Pen<'_, '_, '_, '_>, figures: &Figures) -> Vec<Entity> {
    let lang = pen.d.lang;
    let kinds: Vec<String> = figures
        .kinds
        .iter()
        .map(|(kind, cards)| format!("{} {cards}", kind.label().text(lang)))
        .collect();
    let mut out = Vec::new();
    if !kinds.is_empty() {
        out.push(pen.says(&kinds.join(" \u{b7} "), palette::DIALOG_INK));
    }
    if !figures.costs.is_empty() {
        let costs: Vec<String> = figures.costs.iter().map(u32::to_string).collect();
        let costs = Phrase::FiguresCosts.fill(lang, &[&costs.join(", ")]);
        out.push(pen.says(&costs, palette::LEDGE_SOFT));
    }
    out
}

fn filter_chip(
    commands: &mut Commands,
    index: usize,
    kind: Kind,
    lit: bool,
    phone: bool,
) -> Entity {
    use baylee_client_core::reveals::Action;
    let chip = super::chips::chip(commands, lit);
    commands
        .entity(chip)
        .insert((
            TypeFilter(index, kind),
            MenuButton {
                action: MenuAction::Reveal(Action::Kind(kind)),
            },
        ))
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.padding = UiRect::horizontal(px(6));
            n.column_gap = px(3);
            if phone {
                n.height = px(crate::shellkit::phone::CONTROL);
            }
        });
    chip
}

/// One bar parted by kind, and what each part is.
fn kinds(
    pen: &mut Pen<'_, '_, '_, '_>,
    figures: &Figures,
    filters: Option<(Option<Kind>, bool)>,
) -> Option<Entity> {
    if figures.kinds.is_empty() {
        return None;
    }
    let block = pen.column(8.0);
    let bar = pen
        .commands
        .spawn((
            Node {
                height: px(10),
                width: percent(100),
                column_gap: px(2),
                border_radius: BorderRadius::MAX,
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let legend = pen.line(if filters.is_some() { 4. } else { 8. });
    for (index, (kind, cards)) in figures.kinds.iter().enumerate() {
        let part = pen
            .commands
            .spawn((
                Node {
                    flex_grow: *cards as f32,
                    flex_basis: px(0),
                    min_width: px(3),
                    height: percent(100),
                    ..default()
                },
                looks::filled(tint_of(*kind)),
                Pickable::IGNORE,
            ))
            .id();
        pen.put(bar, &[part]);
        let lit = filters.is_some_and(|(selected, _)| selected == Some(*kind));
        let entry = if let Some((_, phone)) = filters {
            filter_chip(pen.commands, index, *kind, lit, phone)
        } else {
            pen.commands
                .spawn((
                    Node {
                        align_items: AlignItems::Center,
                        column_gap: px(5),
                        width: percent(48),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id()
        };
        let swatch = pen
            .commands
            .spawn((
                Node {
                    width: px(8),
                    height: px(8),
                    border_radius: BorderRadius::all(px(2)),
                    ..default()
                },
                BackgroundColor(tint_of(*kind)),
                Pickable::IGNORE,
            ))
            .id();
        let size = super::letters(12.0);
        let fonts = pen.d.fonts;
        let name = kind.label().text(pen.d.lang);
        let ink = if lit {
            palette::CANDLE
        } else {
            palette::LEDGE_SOFT
        };
        let name = dialog_label(pen.commands, fonts, name, size, ink);
        let count = dialog_label(
            pen.commands,
            fonts,
            &cards.to_string(),
            size,
            palette::DIALOG_INK,
        );
        pen.put(entry, &[swatch, name, count]);
        pen.put(legend, &[entry]);
    }
    pen.put(block, &[bar, legend]);
    Some(block)
}

/// The mana values as columns, 7 and more in the last.
fn curve(pen: &mut Pen<'_, '_, '_, '_>, figures: &Figures) -> Option<Entity> {
    let curve = figures.curve?;
    let most = curve.iter().copied().max().filter(|most| *most > 0)?;
    let block = pen.column(8.0);
    let heading = pen.heading(Phrase::BuildManaCurve.text(pen.d.lang));
    let columns = pen
        .commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::FlexEnd,
                column_gap: px(6),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (cost, cards) in curve.into_iter().enumerate() {
        let column = pen
            .commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(3),
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let fonts = pen.d.fonts;
        if cards > 0 {
            let count = cards.to_string();
            let count = dialog_label(pen.commands, fonts, &count, 11.0, palette::DIALOG_INK);
            pen.put(column, &[count]);
        }
        let bar = pen
            .commands
            .spawn((
                Node {
                    width: percent(100),
                    height: px((CURVE * cards as f32 / most as f32).max(2.0)),
                    border_radius: BorderRadius::top(px(3)),
                    ..default()
                },
                if cards > 0 {
                    looks::column_light(palette::CANDLE)
                } else {
                    looks::column_light(palette::DIALOG_LINE)
                },
                Pickable::IGNORE,
            ))
            .id();
        let name = if cost + 1 == COLUMNS {
            format!("{cost}+")
        } else {
            cost.to_string()
        };
        let name = dialog_label(pen.commands, fonts, &name, 11.0, palette::DIALOG_SOFT);
        pen.put(column, &[bar, name]);
        pen.put(columns, &[column]);
    }
    pen.put(block, &[heading, columns]);
    Some(block)
}

/// How many cards of each colour, behind its pip.
fn shades(pen: &mut Pen<'_, '_, '_, '_>, figures: &Figures) -> Option<Entity> {
    // One colour alone is said by every edge in the list.
    if figures.shades.len() < 2 {
        return None;
    }
    let line = pen
        .commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (shade, cards) in &figures.shades {
        let entry = pen
            .commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(5),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let size = super::letters(15.0);
        let mark = match shade {
            Shade::One(colour) => {
                let pip = manapip::of_color(*colour);
                crate::manaui::spawn_pip(pen.commands, pen.d.fonts, pip, size)
            }
            Shade::Colourless => {
                let pip = manapip::pip(baylee_core::mana::ManaSymbol::Colorless);
                crate::manaui::spawn_pip(pen.commands, pen.d.fonts, pip, size)
            }
            Shade::Many => pen
                .commands
                .spawn((
                    Node {
                        width: px(size),
                        height: px(size),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    looks::gold_disc(),
                    Pickable::IGNORE,
                ))
                .id(),
        };
        let count = dialog_label(
            pen.commands,
            pen.d.fonts,
            &cards.to_string(),
            super::letters(12.5),
            palette::DIALOG_INK,
        );
        pen.put(entry, &[mark, count]);
        pen.put(line, &[entry]);
    }
    Some(line)
}

/// How strong the creatures are together and which is the largest.
fn creatures(pen: &mut Pen<'_, '_, '_, '_>, figures: &Figures) -> Option<Entity> {
    let creatures = figures.creatures?;
    let d = pen.drawing?;
    let object = d.view.object(creatures.largest)?;
    let name = crate::face::name_in(object, d.view, d.faces.texts, d.lang);
    let (power, toughness) = creatures.size;
    let words = Phrase::FiguresCreatures.fill_count(
        d.lang,
        creatures.count,
        &[
            &creatures.count.to_string(),
            &creatures.power.to_string(),
            &format!("{power}/{toughness}"),
            &name,
        ],
    );
    let block = pen.column(2.0);
    let words = pen.says(&words, palette::DIALOG_INK);
    let printed = dialog_label(
        pen.commands,
        d.fonts,
        Phrase::FiguresPrinted.text(d.lang),
        11.0,
        palette::DIALOG_SOFT,
    );
    pen.put(block, &[words, printed]);
    Some(block)
}
