//! The assistant beside the list
//! ([`baylee_client_core::browser::helper`]).
//!
//! It stands where the statistics stand and never beside them. What it says
//! stays in it and on the cards it marks: a mark is a wand and a number, never
//! a tick, it moves no card up the list, and nothing here takes "the marked
//! ones".

use super::footer::spawn_control;
use super::spawn::Drawing;
#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use crate::hud::Scrolls;
use crate::shellkit::entry;
use crate::zonehelp::{Offered, ZoneHelp, held};
use baylee_client_core::assistant::zone::Table;
use baylee_client_core::assistant::{Tier, tier_phrase};
use baylee_client_core::browser::frame::{Beside, Frame};
use baylee_client_core::browser::helper::{Door, FILTERS, Kind, Situation};

/// What a press in the assistant does.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TrayHelp {
    /// Opens it, or shuts it.
    Toggle(Door),
    /// Another of the two things it does.
    Door(Door),
    /// Writes a ready question; a second press sends it.
    Ready(usize),
    /// Sends what is written.
    Send,
    /// Calls the ask off.
    Cancel,
    /// Puts back what stood in the search box.
    Undo,
    /// Takes the marks and the text away.
    Clear,
    /// Asks at this tier from now on.
    Tier(Tier),
    /// Goes to a marked card.
    Show {
        /// Which.
        card: ObjectId,
        /// The assistant lies over the list, and makes room for it.
        under: bool,
    },
}

/// The words of a ready question.
#[derive(Component, Clone, Debug)]
pub struct ReadyWords(pub String, pub Kind);

/// The line that counts the seconds of an ask.
#[derive(Component)]
pub(crate) struct WaitWords(Lang);

/// The bar that fills with them.
#[derive(Component)]
pub(crate) struct WaitBar;

impl TrayHelp {
    /// Does it.
    pub fn on(
        self,
        browser: &mut Browser,
        words: Option<&ReadyWords>,
        help: Option<&mut ZoneHelp>,
    ) {
        match self {
            Self::Toggle(door) => browser.toggle_helper(door),
            Self::Door(door) => {
                if browser.helper() != Some(door) {
                    browser.toggle_helper(door);
                }
            }
            Self::Ready(_) => {
                if let Some(ReadyWords(words, kind)) = words
                    && browser.take_ready(words, *kind)
                {
                    browser.send_to_helper();
                }
            }
            Self::Send => browser.send_to_helper(),
            Self::Cancel => browser.drop_ask(),
            Self::Undo => browser.undo_helper(),
            Self::Clear => browser.clear_marks(),
            Self::Tier(tier) => {
                if let Some(help) = help {
                    help.wishes.push(crate::zonehelp::Wish::Tier(tier));
                }
            }
            Self::Show { card, under } => {
                if under {
                    browser.close_helper();
                }
                browser.stand_on(baylee_client_core::browser::spot::Spot::Row(card));
            }
        }
    }
}

/// The button that opens it, beside the statistics'. None where it could do
/// nothing: an order has no search box, and questions may not be offered.
pub(super) fn spawn_help_button(commands: &mut Commands, d: &Drawing<'_>) -> Option<Entity> {
    let ordering = d
        .answering()
        .is_some_and(baylee_client_core::Interaction::is_ordering);
    let door = crate::zonehelp::door(d.help, !ordering)?;
    let open = d.browser.helper().is_some();
    // Drawn off where nothing is offered; its words say why.
    let off = match door {
        Door::Filter => d.help.off,
        Door::Cards => None,
    };
    let words = off.unwrap_or(Phrase::AssistName).text(d.lang);
    let (ink, rim) = match (off, open) {
        (Some(_), _) => (palette::DIALOG_LINE, palette::DIALOG_LINE),
        (None, true) => (palette::CANDLE, palette::CANDLE),
        (None, false) => (palette::DIALOG_SOFT, palette::DIALOG_LINE),
    };
    let ground = if open {
        palette::DIALOG_LIT
    } else {
        palette::DIALOG
    };
    let button = commands
        .spawn((
            crate::hud::Hint(words.to_string()),
            Node {
                width: px(tall(TRAY_CTRL_H)),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(rim),
            children![(
                Text::new(glyph::ASSIST.to_string()),
                icon_tf(d.fonts, 11.0),
                TextColor(ink),
                Pickable::IGNORE,
            )],
        ))
        .id();
    if off.is_none() {
        commands.entity(button).insert((
            TrayHelp::Toggle(d.browser.helper().unwrap_or(door)),
            UiButton,
            Feel::new(ground),
        ));
    }
    Some(button)
}

struct Pen<'c, 'w, 's, 'a> {
    commands: &'c mut Commands<'w, 's>,
    d: &'c Drawing<'a>,
}

impl Pen<'_, '_, '_, '_> {
    fn boxed(&mut self, node: Node) -> Entity {
        self.commands.spawn((node, Pickable::IGNORE)).id()
    }

    fn line(&mut self, gap: f32) -> Entity {
        self.boxed(Node {
            align_items: AlignItems::Center,
            column_gap: px(gap),
            row_gap: px(6),
            flex_wrap: FlexWrap::Wrap,
            width: percent(100),
            flex_shrink: 0.0,
            ..default()
        })
    }

    /// A sentence, on as many lines as it takes.
    fn says(&mut self, words: &str, size: f32, ink: Color) -> Entity {
        self.commands
            .spawn((
                Text::new(words.to_owned()),
                tf(self.d.fonts, super::letters(size)),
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

    fn put(&mut self, parent: Entity, children: &[Entity]) {
        self.commands.entity(parent).add_children(children);
    }

    /// A button with words on as many lines as they take.
    fn plate(&mut self, act: TrayHelp, words: &str, on: bool) -> Entity {
        let ground = if on {
            palette::CANDLE_WASH
        } else {
            palette::DIALOG_LIT
        };
        let ink = if on {
            palette::CANDLE
        } else {
            palette::DIALOG_INK
        };
        let words = self.says(words, 12.5, ink);
        let plate = self
            .commands
            .spawn((
                act,
                UiButton,
                Node {
                    width: percent(100),
                    min_height: px(30.0f32.max(FINGER.get().side)),
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(10), px(6)),
                    border: UiRect::all(px(1)),
                    border_radius: btn_radius(),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(ground),
                BorderColor::all(if on {
                    palette::CANDLE
                } else {
                    palette::DIALOG_LINE
                }),
                Feel::tinting_to(ground, palette::CANDLE_WASH_LIT),
            ))
            .id();
        self.put(plate, &[words]);
        plate
    }

    /// A button as wide as its words; one that would do nothing is none.
    fn button(&mut self, act: TrayHelp, words: Phrase, lit: bool) -> Entity {
        let ink = if lit {
            palette::DIALOG_INK
        } else {
            palette::DIALOG_LINE
        };
        let words = dialog_label(
            self.commands,
            self.d.fonts,
            words.text(self.d.lang),
            super::letters(12.5),
            ink,
        );
        let button = self
            .commands
            .spawn((
                Node {
                    height: px(30.0f32.max(FINGER.get().side)),
                    align_items: AlignItems::Center,
                    align_self: AlignSelf::FlexStart,
                    padding: UiRect::horizontal(px(14)),
                    border: UiRect::all(px(1)),
                    border_radius: btn_radius(),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(palette::DIALOG_LIT),
                BorderColor::all(palette::DIALOG_LINE),
            ))
            .add_child(words)
            .id();
        if lit {
            self.commands
                .entity(button)
                .insert((act, UiButton, Feel::new(palette::DIALOG_LIT)));
        }
        button
    }

    /// Buttons of which one is on, side by side.
    fn choice(&mut self, all: &[(TrayHelp, Phrase, bool)]) -> Entity {
        let row = self.boxed(Node {
            width: percent(100),
            height: px(28.0f32.max(FINGER.get().side)),
            column_gap: px(4),
            flex_shrink: 0.0,
            ..default()
        });
        for (act, words, on) in all {
            let words = words.text(self.d.lang);
            let button = spawn_control(self.commands, self.d.fonts, *act, "", 4.0);
            let ink = if *on {
                palette::CANDLE
            } else {
                palette::DIALOG_SOFT
            };
            let words = dialog_label(
                self.commands,
                self.d.fonts,
                words,
                super::letters(11.5),
                ink,
            );
            self.commands
                .entity(button)
                .add_child(words)
                .entry::<Node>()
                .and_modify(|mut node| {
                    node.flex_grow = 1.0;
                    node.flex_basis = px(0);
                    node.justify_content = JustifyContent::Center;
                    node.overflow = Overflow::clip();
                });
            if *on {
                self.commands
                    .entity(button)
                    .insert(BorderColor::all(palette::CANDLE));
            }
            self.put(row, &[button]);
        }
        row
    }
}

/// The assistant, in a column of its own or over the list.
pub(super) fn spawn_helper(commands: &mut Commands, d: &Drawing<'_>, door: Door) -> Entity {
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
                row_gap: px(air(12.0)),
                padding: UiRect::axes(px(air(16.0)), px(air(12.0))),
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
    let mut pen = Pen { commands, d };
    let mut parts = vec![title(&mut pen, door)];
    if d.help.cards
        && !d
            .answering()
            .is_some_and(baylee_client_core::Interaction::is_ordering)
    {
        parts.push(pen.choice(&[
            (
                TrayHelp::Door(Door::Cards),
                Phrase::ZoneHelpCards,
                door == Door::Cards,
            ),
            (
                TrayHelp::Door(Door::Filter),
                Phrase::ZoneHelpFilter,
                door == Door::Filter,
            ),
        ]));
    }
    // What came last is read first; the next question stands under it.
    parts.extend(match door {
        Door::Filter => filtered(&mut pen),
        Door::Cards => answer(&mut pen),
    });
    if d.browser.helper_waits().is_some() {
        parts.extend(waiting(&mut pen));
    } else {
        parts.extend(match door {
            Door::Filter => ready_filters(&mut pen),
            Door::Cards => ready_questions(&mut pen),
        });
        parts.extend(writing(&mut pen, door));
    }
    pen.put(aside, &parts);
    aside
}

fn title(pen: &mut Pen<'_, '_, '_, '_>, door: Door) -> Entity {
    let line = pen.line(8.0);
    let mark = pen
        .commands
        .spawn((
            Text::new(glyph::ASSIST.to_string()),
            icon_tf(pen.d.fonts, 14.0),
            TextColor(palette::CANDLE),
            Pickable::IGNORE,
        ))
        .id();
    let name = dialog_label(
        pen.commands,
        pen.d.fonts,
        Phrase::AssistName.text(pen.d.lang),
        super::letters(14.0),
        palette::DIALOG_INK,
    );
    let close = head_button(pen.commands, pen.d.fonts, glyph::CLOSE);
    pen.commands
        .entity(close)
        .insert(TrayHelp::Toggle(door))
        .entry::<Node>()
        .and_modify(|mut node| node.margin = UiRect::left(Val::Auto));
    pen.put(line, &[mark, name, close]);
    line
}

fn ready_filters(pen: &mut Pen<'_, '_, '_, '_>) -> Vec<Entity> {
    FILTERS
        .iter()
        .enumerate()
        .map(|(at, words)| ready(pen, at, words.text(pen.d.lang), Kind::Explain))
        .collect()
}

fn ready(pen: &mut Pen<'_, '_, '_, '_>, at: usize, words: &str, kind: Kind) -> Entity {
    let stands = pen.d.browser.helper_field().text() == words;
    let plate = pen.plate(TrayHelp::Ready(at), words, stands);
    pen.commands
        .entity(plate)
        .insert(ReadyWords(words.to_owned(), kind));
    plate
}

fn ready_questions(pen: &mut Pen<'_, '_, '_, '_>) -> Vec<Entity> {
    let d = pen.d;
    let asked = d.answering();
    let table = Table {
        view: d.view,
        statics: d.statics,
        asked,
        rows: &[],
        focus: &[],
    };
    let situation = Situation {
        question: table.question(),
        advice: d.advice,
        card: d.browser.pointed_out(),
        two: d
            .interaction
            .is_some_and(|asked| asked.selected().count() == 2),
    };
    let all = situation.ready();
    all.iter()
        .enumerate()
        .filter_map(|(at, one)| {
            let words = match one.card {
                Some(card) => one.words.fill(d.lang, &[&name_of(d, card)?]),
                None => one.words.text(d.lang).to_owned(),
            };
            Some(ready(pen, at, &words, one.kind))
        })
        .collect()
}

/// What a card is called on this client.
fn name_of(d: &Drawing<'_>, card: ObjectId) -> Option<String> {
    if let Some(object) = d.view.object(card) {
        return Some(crate::face::name_in(object, d.view, d.faces.texts, d.lang));
    }
    let held = d.view.hand.iter().find(|it| it.id == card)?;
    let text = d.faces.texts.face(held.card.index, held.card.face);
    Some(baylee_client_core::card_face::shown_name(&held.name, text.as_ref()).to_string())
}

/// The field, the button that sends it, how it is asked and what goes along.
fn writing(pen: &mut Pen<'_, '_, '_, '_>, door: Door) -> Vec<Entity> {
    let d = pen.d;
    let lang = d.lang;
    let text = d.browser.helper_field().text();
    let focused = d.browser.writes_to_helper();
    let field = entry::view::<crate::Duel>(
        pen.commands,
        tf(d.fonts, super::letters(13.0)),
        entry::Said {
            text,
            hint: match door {
                Door::Filter => Phrase::AssistSearchHint,
                Door::Cards => Phrase::ZoneHelpHint,
            }
            .text(lang),
            ink: palette::DIALOG_INK,
            muted: palette::DIALOG_SOFT,
        },
        true,
        Node {
            width: percent(100),
            height: px(68),
            flex_shrink: 0.0,
            padding: UiRect::axes(px(9), px(7)),
            border: UiRect::all(px(1)),
            border_radius: btn_radius(),
            ..default()
        },
    );
    pen.commands.entity(field).insert((
        crate::shellkit::pointer::Writable,
        BackgroundColor(palette::DIALOG),
        BorderColor::all(if focused {
            palette::CANDLE
        } else {
            palette::DIALOG_LINE
        }),
    ));
    let words = match door {
        Door::Filter => Phrase::AssistCreateFilter,
        Door::Cards => Phrase::ZoneHelpCards,
    };
    let ready = !text.trim().is_empty() && d.help_held.is_none();
    let send = pen.button(TrayHelp::Send, words, ready);
    let row = pen.line(10.0);
    pen.put(row, &[send]);
    if door == Door::Filter && !d.browser.filter().trim().is_empty() {
        let refines = dialog_text(
            pen.commands,
            d.fonts,
            Phrase::AssistRefines.text(lang),
            super::letters(11.5),
            palette::DIALOG_SOFT,
        );
        pen.put(row, &[refines]);
    }
    let mut out = vec![field, row];
    if let Some(trouble) = d.browser.helper_trouble().or(d.help_held) {
        out.push(pen.says(trouble.text(lang), 12.5, palette::CANDLE));
    }
    if d.help.tiers.len() > 1 {
        let tiers: Vec<_> = d
            .help
            .tiers
            .iter()
            .map(|tier| {
                (
                    TrayHelp::Tier(*tier),
                    tier_phrase(*tier),
                    d.help.tier == Some(*tier),
                )
            })
            .collect();
        out.push(pen.choice(&tiers));
    }
    out.push(small_print(pen, door));
    out
}

/// Who answers, what goes there, and what is not to be had here.
fn small_print(pen: &mut Pen<'_, '_, '_, '_>, door: Door) -> Entity {
    let d = pen.d;
    let mut lines = vec![d.help.via.clone()];
    if door == Door::Cards {
        let sends = match d.browser.helper_kind(d.advice) {
            Kind::Explain => Phrase::ZoneHelpSendsCards,
            Kind::Advise => Phrase::ZoneHelpSendsBoard,
        };
        lines.push(sends.text(d.lang).to_owned());
        if !d.advice {
            lines.push(Phrase::ZoneHelpNoAdvice.text(d.lang).to_owned());
        }
    }
    lines.extend(d.help.privacy.clone());
    let column = pen.boxed(Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(4),
        width: percent(100),
        flex_shrink: 0.0,
        ..default()
    });
    for line in lines.iter().filter(|line| !line.is_empty()) {
        let line = pen.says(line, 11.0, palette::DIALOG_SOFT);
        pen.put(column, &[line]);
    }
    column
}

/// While an ask is out: what was asked, the seconds, and the way back.
fn waiting(pen: &mut Pen<'_, '_, '_, '_>) -> Vec<Entity> {
    let d = pen.d;
    let asked = pen.says(d.browser.helper_field().text(), 13.0, palette::DIALOG_INK);
    let bar = pen
        .commands
        .spawn((
            Node {
                width: percent(100),
                height: px(2),
                flex_shrink: 0.0,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(palette::DIALOG_LINE),
            Pickable::IGNORE,
            children![(
                WaitBar,
                Node {
                    width: percent(0),
                    height: percent(100),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(palette::CANDLE),
                Pickable::IGNORE,
            )],
        ))
        .id();
    let seconds = pen.says("", 12.0, palette::DIALOG_SOFT);
    pen.commands.entity(seconds).insert(WaitWords(d.lang));
    let cancel = pen.button(TrayHelp::Cancel, Phrase::AssistCancel, true);
    let mut out = vec![asked, bar, seconds];
    if d.look.clock.is_some() && d.answering().is_some() {
        out.push(pen.says(
            Phrase::ZoneHelpClock.text(d.lang),
            12.0,
            palette::DIALOG_SOFT,
        ));
    }
    out.push(cancel);
    out
}

/// What came of the words: the filter is in the box, and this says so.
fn filtered(pen: &mut Pen<'_, '_, '_, '_>) -> Vec<Entity> {
    let d = pen.d;
    let Some(note) = d.browser.helper_filter() else {
        return Vec::new();
    };
    let note = note.unwrap_or_else(|| Phrase::AssistFilterSet.text(d.lang));
    let note = pen.says(note, 13.0, palette::DIALOG_INK);
    let undo = pen.button(TrayHelp::Undo, Phrase::AssistUndo, true);
    vec![note, undo]
}

/// The marked cards with what is said of each, the text beside them, and
/// where it is from.
fn answer(pen: &mut Pen<'_, '_, '_, '_>) -> Vec<Entity> {
    let d = pen.d;
    let Some((said, unseen)) = d.browser.helper_answer() else {
        return Vec::new();
    };
    let under = d.frame().beside == Beside::Over;
    let mut out = Vec::new();
    for (at, (cards, why)) in said.marks.iter().enumerate() {
        let Some((card, name)) = cards
            .iter()
            .find_map(|card| Some((*card, name_of(d, *card)?)))
        else {
            continue;
        };
        let row = pen
            .commands
            .spawn((
                TrayHelp::Show { card, under },
                UiButton,
                Node {
                    width: percent(100),
                    column_gap: px(8),
                    padding: UiRect::axes(px(8), px(6)),
                    border: UiRect::all(px(1)),
                    border_radius: btn_radius(),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(palette::DIALOG_LIT),
                BorderColor::all(palette::DIALOG_LINE),
                Feel::new(palette::DIALOG_LIT),
            ))
            .id();
        let mark = spawn_mark(pen.commands, d.fonts, at + 1, None);
        let words = pen.boxed(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(2),
            flex_grow: 1.0,
            flex_basis: px(0),
            min_width: px(0),
            ..default()
        });
        let name = dialog_label(
            pen.commands,
            d.fonts,
            &name,
            super::letters(13.0),
            palette::DIALOG_INK,
        );
        let why = pen.says(why, 12.5, palette::LEDGE_SOFT);
        pen.put(words, &[name, why]);
        pen.put(row, &[mark, words]);
        out.push(row);
    }
    for line in &said.lines {
        out.push(pen.says(line, 13.0, palette::DIALOG_INK));
    }
    if unseen > 0 {
        let all = d
            .browser
            .rows(d.view, d.interaction, Names::projected())
            .len();
        let seen = all.saturating_sub(unseen);
        let words = Phrase::ZoneHelpSaw.fill(d.lang, &[&seen.to_string(), &all.to_string()]);
        out.push(pen.says(&words, 11.5, palette::DIALOG_SOFT));
    }
    out.push(pen.says(
        Phrase::ZoneHelpErrs.text(d.lang),
        11.5,
        palette::DIALOG_SOFT,
    ));
    let clear = pen.button(TrayHelp::Clear, Phrase::ZoneHelpClear, true);
    out.push(clear);
    out
}

/// The mark the assistant set on this card, with its sentence on hover.
pub(super) fn mark_of(
    commands: &mut Commands,
    ctx: &GridCtx<'_>,
    card: ObjectId,
) -> Option<Entity> {
    let (number, why) = ctx.browser.helper_mark(card)?;
    let why = Phrase::ZoneHelpMark.fill(ctx.lang, &[why]);
    Some(spawn_mark(commands, ctx.fonts, number, Some(why)))
}

/// A wand with the mark's number, in the quiet ink: the candle's is for what
/// the player chose.
pub(super) fn spawn_mark(
    commands: &mut Commands,
    fonts: &UiFonts,
    number: usize,
    why: Option<String>,
) -> Entity {
    let mark = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(3),
                height: px(18),
                padding: UiRect::horizontal(px(5)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::MAX,
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(palette::DIALOG),
            BorderColor::all(palette::DIALOG_SOFT),
        ))
        .id();
    if let Some(why) = why {
        commands.entity(mark).insert(crate::hud::Hint(why));
    } else {
        commands.entity(mark).insert(Pickable::IGNORE);
    }
    let wand = commands
        .spawn((
            Text::new(glyph::ASSIST.to_string()),
            icon_tf(fonts, 9.0),
            TextColor(palette::LEDGE_SOFT),
            Pickable::IGNORE,
        ))
        .id();
    let number = dialog_label(
        commands,
        fonts,
        &number.to_string(),
        super::letters(11.0),
        palette::DIALOG_INK,
    );
    commands.entity(mark).add_children(&[wand, number]);
    mark
}

/// Writes the seconds of an ask in place: the dialog is not drawn anew for a
/// second gone by.
pub(crate) fn count_the_wait(
    help: Option<Res<ZoneHelp>>,
    mut words: Query<(&mut Text, &WaitWords)>,
    mut bars: Query<&mut Node, With<WaitBar>>,
) {
    let Some(help) = help else {
        return;
    };
    let (secs, limit) = help.progress.unwrap_or_default();
    for (mut text, WaitWords(lang)) in &mut words {
        let now = if limit == 0 {
            String::new()
        } else {
            Phrase::AssistProgress.fill(*lang, &[&secs.to_string(), &limit.to_string()])
        };
        if text.0 != now {
            text.0 = now;
        }
    }
    for mut bar in &mut bars {
        let part = percent(100.0 * f32::from(secs) / f32::from(limit.max(1)));
        if bar.width != part {
            bar.width = part;
        }
    }
}

/// What the dialog is told of the assistant.
pub(super) fn told(duel: &crate::Duel, offered: &Offered) -> (bool, Option<Phrase>) {
    (crate::zonehelp::advice(duel), held(duel, offered))
}
