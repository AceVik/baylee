//! The one list of everything the client remembers of the player's answers:
//! yes, no, a target and "pass" (`baylee_client_core::recall`), and the
//! order of simultaneous triggers (`triggerorder::memory`). Each line says
//! what is answered and for how long, and is changed or forgotten here
//! without answering the question that stands. What this deck's searches
//! found (`crate::searched`) is listed and forgotten here too; it answers
//! nothing.
//!
//! It opens from the game menu, from the note that says the memory has just
//! answered (`hud::recallnote`) and from the stack panel. A page is short:
//! the account may hold 64 answers and 128 pairs.
use super::parts::{self, Pressed, row, scroll};
use super::{Duel, Lang, Phrase, UiFonts, palette, tf};
use crate::ambience::Feel;
use crate::cardtext::{self, CardTexts};
use crate::choices::Page as Cut;
use crate::hud::Hint;
use crate::recall::{ListAt, TableNames};
use baylee_client_core::images::{ArtSize, ImageKey};
use baylee_client_core::recall::{self, Answer, Entry, Kept, Seen, Session, Span, words};
use baylee_client_core::triggerorder::rule::{Reach, Rule, Rules};
use baylee_client_core::triggerorder::{TriggerKey, memory::TriggerMemory};
use baylee_core::ids::CardIndex;
use bevy::prelude::*;

/// The page is one of the trigger sheet's family: its ground, its inks.
const SOFT: Color = Color::srgb(0.66, 0.71, 0.78);
const LINE: Color = Color::srgba(0.66, 0.71, 0.78, 0.24);
const PLATE: Color = Color::srgba(0.60, 0.72, 0.84, 0.10);
const LIT: Color = Color::srgba(0.60, 0.72, 0.84, 0.24);

/// Lines on one page.
const PER_PAGE: usize = 5;

/// One remembered thing.
#[derive(Clone, PartialEq, Debug)]
enum Line {
    /// An answer, with its words.
    Answer {
        entry: Entry,
        says: String,
        /// How long it can be kept.
        spans: Vec<Span>,
    },
    /// Of two triggers waiting together, which goes first.
    Pair(TriggerKey, TriggerKey),
    /// Triggers sorted without asking, and for how long.
    Sorted(Reach, Rule),
    /// What a card found for this deck.
    Found {
        by: CardIndex,
        /// The card's name.
        name: String,
        /// The cards it found, and how often.
        finds: String,
    },
}

/// What the page is drawn from.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct Page {
    lines: Vec<Line>,
    /// The page shown, and how many there are.
    cut: Cut,
    /// The player stopped the remembered answers for this turn.
    stopped: bool,
    /// Sort triggers as remembered without asking, where the account is
    /// known.
    accept: Option<bool>,
    /// "Forget all" waits for its second press.
    sure: bool,
    /// Card names may arrive after the page.
    catalog: u64,
}

/// How many things are remembered here, for the menu's row.
pub(super) fn count(duel: &Duel, prefs: Option<&crate::prefs::Prefs>) -> usize {
    let none = Kept::default();
    let kept = prefs.map_or(&none, |p| &p.all().recall);
    let turn = duel.view.as_ref().map_or(0, |view| view.turn);
    duel.recall.session.listed(kept, turn).len()
        + prefs.map_or(0, |p| p.all().trigger_order.len())
        + sorted(duel, prefs.map(|p| &p.all().trigger_order)).len()
        + duel.searches.searchers().len()
}

/// The rules for sorting triggers: this game's before the account's, as they
/// answer.
fn sorted(duel: &Duel, memory: Option<&TriggerMemory>) -> Vec<Line> {
    let game = crate::triggersheet::game(duel)
        .and_then(|game| duel.triggers.book()?.rules(&game).cloned())
        .unwrap_or_default();
    let line = |reach: Reach| move |rule: &Rule| Line::Sorted(reach, rule.clone());
    let mut lines: Vec<Line> = game.newest_first().map(line(Reach::Game)).collect();
    if let Some(memory) = memory {
        lines.extend(memory.rules.newest_first().map(line(Reach::Always)));
    }
    lines
}

/// The searches of this deck, a line for each card that searched.
fn searches(duel: &Duel, texts: Option<&CardTexts>) -> Vec<Line> {
    let name = |card: CardIndex| {
        crate::searched::name(card, texts).unwrap_or_else(|| format!("#{}", card.get()))
    };
    duel.searches
        .searchers()
        .into_iter()
        .map(|by| Line::Found {
            by,
            name: name(by),
            finds: duel
                .searches
                .often(by)
                .into_iter()
                .map(|find| format!("{} {}×", name(find.card), find.times))
                .collect::<Vec<_>>()
                .join(" · "),
        })
        .collect()
}

impl Page {
    pub(super) fn read(
        duel: &Duel,
        prefs: Option<&crate::prefs::Prefs>,
        at: ListAt,
        lang: Lang,
        texts: Option<&CardTexts>,
    ) -> Self {
        let none = Kept::default();
        let kept = prefs.map_or(&none, |p| &p.all().recall);
        let turn = duel.view.as_ref().map_or(0, |view| view.turn);
        let session = &duel.recall.session;
        let answers = session.listed(kept, turn);
        let pairs = prefs.map(|p| &p.all().trigger_order);
        // During a search its own list is what the page was opened for.
        let mut searches = searches(duel, texts);
        let searching = duel.searching();
        searches
            .sort_by_key(|line| !matches!(line, Line::Found { by, .. } if Some(*by) == searching));
        let (first, last) = if searching.is_some() {
            (searches, Vec::new())
        } else {
            (Vec::new(), searches)
        };
        let sorted = sorted(duel, pairs);
        let total = answers.len()
            + sorted.len()
            + pairs.map_or(0, TriggerMemory::len)
            + first.len()
            + last.len();
        let cut = Cut::of(total, at.page, PER_PAGE);
        let names = TableNames { duel, lang, texts };
        let answers = answers.into_iter().map(|entry| Line::Answer {
            says: words::entry(entry, recall::asks_for_target(entry.subject), lang, &names),
            spans: spans(entry, session),
            entry: entry.clone(),
        });
        let lines = first
            .into_iter()
            .chain(answers)
            .chain(sorted)
            .chain(
                pairs
                    .into_iter()
                    .flat_map(TriggerMemory::pairs_newest_first)
                    .map(|(first, then)| Line::Pair(first, then)),
            )
            .chain(last)
            .skip(cut.start)
            .take(cut.end - cut.start)
            .collect();
        Self {
            lines,
            cut,
            stopped: duel.remembered_is_stopped(),
            accept: pairs
                .filter(|pairs| !pairs.is_empty())
                .map(|pairs| pairs.accept_known),
            sure: at.sure,
            catalog: texts.map_or(0, CardTexts::generation),
        }
    }
}

/// How long a line can be kept: an answer that names a seat or an object of
/// this game not longer than the game.
fn spans(entry: &Entry, session: &Session) -> Vec<Span> {
    let bound = matches!(entry.answer, Some(Answer::Aim(aim)) if !aim.lasts());
    Span::ALL
        .into_iter()
        .filter(|span| !(bound && span.lasts()))
        .filter(|span| *span != Span::Deck || session.deck.is_some())
        .collect()
}

/// Changes what is remembered, the account's part through its settings.
fn change(on: Pressed<'_>, edit: impl FnOnce(&mut Session, &mut Kept, u32) -> bool) {
    let Some(turn) = on.duel.view.as_ref().map(|view| view.turn) else {
        return;
    };
    let mut kept = on
        .prefs
        .as_ref()
        .map_or_default(|prefs| prefs.all().recall.clone());
    if edit(&mut on.duel.recall.session, &mut kept, turn)
        && let Some(prefs) = on.prefs
    {
        prefs.edit().recall = kept;
    }
}

/// A chip in the page's own colours.
fn chip(
    commands: &mut Commands,
    parent: Entity,
    fonts: &UiFonts,
    label: &str,
    on: bool,
    press: impl Fn(Pressed<'_>) + Send + Sync + 'static,
) -> Entity {
    let button = parts::chip(commands, parent, fonts, label, on, press);
    if !on {
        commands.entity(button).insert((
            BackgroundColor(PLATE),
            BorderColor::all(LINE),
            Feel::tinting_to(PLATE, LIT),
        ));
    }
    button
}

/// The same of a mark alone. It `warns` in red.
fn icon_chip(
    commands: &mut Commands,
    parent: Entity,
    fonts: &UiFonts,
    says: (char, String),
    warns: bool,
    press: impl Fn(Pressed<'_>) + Send + Sync + 'static,
) -> Entity {
    let button = parts::icon_chip(commands, parent, fonts, says, warns, press);
    commands.entity(button).insert((
        BackgroundColor(Color::NONE),
        BorderColor::all(if warns { palette::DANGER } else { Color::NONE }),
        Feel::tinting_to(Color::NONE, LIT),
    ));
    button
}

fn caption(commands: &mut Commands, parent: Entity, fonts: &UiFonts, text: &str) {
    words_in(commands, parent, fonts, text, 11.0, SOFT);
}

/// The menu's row that opens the list.
pub(super) fn entry(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    count: usize,
    finger: bool,
) -> Entity {
    let title = Phrase::RecallTitle.text(lang);
    let label = if count == 0 {
        title.to_owned()
    } else {
        format!("{title} · {count}")
    };
    let press = |on: parts::Pressed<'_>| on.duel.recall.list = Some(ListAt::default());
    if finger {
        return parts::row_button(commands, fonts, &label, press);
    }
    parts::loose_chip(commands, fonts, &label, false, press)
}

#[allow(clippy::too_many_lines)] // one page, from its head to its foot
pub(super) fn show(
    commands: &mut Commands,
    panel: Entity,
    fonts: &UiFonts,
    lang: Lang,
    page: &Page,
    texts: Option<&CardTexts>,
) {
    let top = row(commands, panel);
    chip(commands, top, fonts, Phrase::Back.text(lang), false, |on| {
        on.duel.recall.list = None;
    });
    if page.stopped || !page.lines.is_empty() {
        let stopped = page.stopped;
        let label = if stopped {
            Phrase::RecallResume
        } else {
            Phrase::RecallStop
        };
        let stop = chip(commands, top, fonts, label.text(lang), stopped, move |on| {
            on.duel.stop_remembered(!stopped);
        });
        commands
            .entity(stop)
            .insert(Hint(Phrase::RecallStopHint.text(lang).to_owned()));
    }
    if !page.lines.is_empty() {
        let sure = page.sure;
        let says = if sure {
            Phrase::RecallForgetSure
        } else {
            Phrase::RecallForgetAll
        };
        let says = says.text(lang);
        icon_chip(
            commands,
            top,
            fonts,
            ('\u{f1f8}', says.to_owned()),
            sure,
            move |on| {
                if sure {
                    forget_all(on);
                } else if let Some(list) = on.duel.recall.list.as_mut() {
                    list.sure = true;
                }
            },
        );
        if sure {
            words_in(commands, panel, fonts, says, 12.0, palette::DANGER);
        }
    }
    let title = Phrase::RecallTitle.text(lang);
    let heading = if page.cut.count > 1 {
        format!("{title} · {} / {}", page.cut.index + 1, page.cut.count)
    } else {
        title.to_owned()
    };
    words_in(commands, panel, fonts, &heading, 14.0, palette::DOCK_INK);
    if page.stopped {
        caption(commands, panel, fonts, Phrase::RecallPaused.text(lang));
    }
    if page.lines.is_empty() {
        caption(commands, panel, fonts, Phrase::RecallEmpty.text(lang));
    } else if page
        .lines
        .iter()
        .any(|line| !matches!(line, Line::Found { .. }))
    {
        caption(commands, panel, fonts, Phrase::RecallHow.text(lang));
    }
    if page.cut.count > 1 {
        let pages = row(commands, panel);
        let (at, of) = (page.cut.index, page.cut.count);
        for (name, to) in [
            (Phrase::HistoryPrevious, (at + of - 1) % of),
            (Phrase::RevealNext, (at + 1) % of),
        ] {
            chip(commands, pages, fonts, name.text(lang), false, move |on| {
                on.duel.recall.list = Some(ListAt {
                    page: to,
                    sure: false,
                });
            });
        }
    }
    let body = scroll(commands, panel);
    for line in &page.lines {
        match line {
            Line::Answer { entry, says, spans } => {
                answer_line(commands, body, fonts, lang, (entry, says, spans), texts);
            }
            Line::Pair(first, then) => {
                pair_line(commands, body, fonts, lang, (*first, *then), texts);
            }
            Line::Sorted(reach, rule) => {
                rule_line(commands, body, fonts, lang, (*reach, rule), texts);
            }
            Line::Found { by, name, finds } => {
                found_line(commands, body, fonts, lang, *by, (name, finds));
            }
        }
    }
    if let Some(accept) = page.accept {
        let sorts = chip(
            commands,
            body,
            fonts,
            Phrase::TriggerOrderAccept.text(lang),
            accept,
            move |on| {
                if let Some(prefs) = on.prefs {
                    prefs.edit().trigger_order.accept_known = !accept;
                }
            },
        );
        commands
            .entity(sorts)
            .insert(Hint(Phrase::TriggerOrderAcceptDetail.text(lang).to_owned()));
    }
}

/// Forgets every line of the list. What is kept for another deck is not in
/// it and stays.
fn forget_all(mut on: Pressed<'_>) {
    on.duel.recall.list = Some(ListAt::default());
    on.duel.forget_searches();
    if let Some(game) = crate::triggersheet::game(on.duel) {
        on.duel.triggers.change(|book| book.end(&game));
    }
    if let Some(prefs) = on.prefs.as_deref_mut()
        && !prefs.all().trigger_order.is_empty()
    {
        prefs.edit().trigger_order.forget();
    }
    change(on, |session, kept, turn| {
        let lines: Vec<Entry> = session.listed(kept, turn).into_iter().cloned().collect();
        let mut changed = false;
        for line in &lines {
            changed |= session.remove(kept, line);
        }
        changed
    });
}

fn answer_line(
    commands: &mut Commands,
    body: Entity,
    fonts: &UiFonts,
    lang: Lang,
    (entry, says, spans): (&Entry, &str, &[Span]),
    texts: Option<&CardTexts>,
) {
    named(commands, body, fonts, entry.subject, lang, texts);
    let mut marks = row(commands, body);
    // A yes and a no are changed in place; a target is named at a question.
    let plain = matches!(entry.answer, Some(Answer::Yes | Answer::No))
        && !recall::asks_for_target(entry.subject);
    if plain {
        for (label, answer) in [
            (Phrase::RecallYes, Answer::Yes),
            (Phrase::RecallNo, Answer::No),
        ] {
            let now = entry.answer == Some(answer);
            let next = Entry {
                answer: Some(answer),
                // Said without a question, so it knows no situation.
                seen: Seen::default(),
                ..entry.clone()
            };
            chip(commands, marks, fonts, label.text(lang), now, move |on| {
                if !now {
                    change(on, |session, kept, turn| {
                        session.learn(kept, turn, next.clone())
                    });
                }
            });
        }
        marks = row(commands, body);
    } else {
        words_in(commands, marks, fonts, says, 12.0, palette::DOCK_INK);
        marks = row(commands, body);
    }
    let next = {
        let at = spans.iter().position(|span| *span == entry.span);
        spans[at.map_or(0, |at| (at + 1) % spans.len())]
    };
    let line = entry.clone();
    let label = format!(
        "{}: {}",
        Phrase::RecallChip.text(lang),
        words::span(entry.span).text(lang)
    );
    chip(commands, marks, fonts, &label, false, move |on| {
        change(on, |session, kept, turn| {
            session.respan(kept, turn, &line, next)
        });
    });
    let line = entry.clone();
    chip(
        commands,
        marks,
        fonts,
        Phrase::SeatKeyForget.text(lang),
        false,
        move |on| change(on, |session, kept, _| session.remove(kept, &line)),
    );
}

/// Of two triggers waiting together, which goes first: a line like a rule's.
fn pair_line(
    commands: &mut Commands,
    body: Entity,
    fonts: &UiFonts,
    lang: Lang,
    (first, then): (TriggerKey, TriggerKey),
    texts: Option<&CardTexts>,
) {
    order_line(
        commands,
        body,
        fonts,
        lang,
        (Reach::Suggest, &[first, then]),
        texts,
    );
    let acts = row(commands, body);
    for (label, reverse) in [(Phrase::GuideReverse, true), (Phrase::SeatKeyForget, false)] {
        chip(commands, acts, fonts, label.text(lang), false, move |on| {
            let Some(prefs) = on.prefs else {
                return;
            };
            // The list may be a frame older than the memory.
            if prefs.all().trigger_order.knows(first, then) != Some(true) {
                return;
            }
            let mut settings = prefs.edit();
            if reverse {
                settings.trigger_order.reverse_pair(first, then);
            } else {
                settings.trigger_order.forget_pair(first, then);
            }
        });
    }
}

/// The width of a card's picture in a rule.
const PICTURE: f32 = 22.0;

/// The place of a card's picture in a rule's line, until [`hang_pictures`]
/// has filled it.
#[derive(Component)]
pub struct RulePicture(CardIndex);

/// Fills the pictures of the rules. The page is drawn by commands alone, and
/// has no store of images at hand.
pub fn hang_pictures(
    mut commands: Commands,
    duel: Res<Duel>,
    assets: Res<AssetServer>,
    mut textures: ResMut<crate::textures::CardTextures>,
    places: Query<(Entity, &RulePicture), Added<RulePicture>>,
) {
    if places.is_empty() {
        return;
    }
    let Some(statics) = duel.told_statics() else {
        return;
    };
    for (entity, picture) in &places {
        let key = ImageKey::card(picture.0, 0, ArtSize::Small);
        let image = textures.get(key, statics, &assets);
        commands.entity(entity).insert(ImageNode::new(image));
    }
}

/// An order in one line: the pictures of its cards with an arrow between
/// them, the first to resolve first. What has no card of its own is a plain
/// tile.
pub(in crate::hud) fn order_strip(
    commands: &mut Commands,
    fonts: &UiFonts,
    keys: &[TriggerKey],
    width: f32,
    ink: Color,
) -> Entity {
    let strip = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(5),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (place, key) in keys.iter().enumerate() {
        if place > 0 {
            let arrow = commands
                .spawn((
                    Text::new("\u{f054}"),
                    crate::hud::icon_tf(fonts, 9.0),
                    TextColor(ink),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(strip).add_child(arrow);
        }
        let picture = commands
            .spawn((
                Node {
                    width: px(width),
                    height: px(width * 88.0 / 63.0),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(px(2)),
                    ..default()
                },
                BackgroundColor(LIT),
                Pickable::IGNORE,
            ))
            .id();
        if let TriggerKey::Card(ability) = key {
            commands.entity(picture).insert(RulePicture(ability.card));
        }
        commands.entity(strip).add_child(picture);
    }
    strip
}

/// An order: how far it reaches, and under it its cards as they resolve, each
/// with its picture and its name. What each does is said where it is pointed
/// at.
fn order_line(
    commands: &mut Commands,
    body: Entity,
    fonts: &UiFonts,
    lang: Lang,
    (reach, keys): (Reach, &[TriggerKey]),
    texts: Option<&CardTexts>,
) {
    let (glyph, reaches, tip) = crate::hud::tray::triggers::foot::told(reach);
    let flat = |gap: f32| Node {
        align_items: AlignItems::Center,
        column_gap: px(gap),
        flex_shrink: 0.0,
        ..default()
    };
    let head = commands
        .spawn((
            Node {
                margin: UiRect::top(px(6)),
                ..flat(6.0)
            },
            Hint(tip.text(lang).to_owned()),
            Pickable::default(),
            ChildOf(body),
        ))
        .id();
    commands.spawn((
        Text::new(glyph.to_string()),
        crate::hud::icon_tf(fonts, 11.0),
        TextColor(SOFT),
        Pickable::IGNORE,
        ChildOf(head),
    ));
    words_in(commands, head, fonts, reaches.text(lang), 11.0, SOFT);
    for (place, key) in keys.iter().enumerate() {
        let (name, text) = describe(*key, lang, texts);
        let line = commands
            .spawn((
                Node {
                    width: percent(100),
                    ..flat(7.0)
                },
                Hint(format!("{name}\n{text}")),
                Pickable::default(),
                ChildOf(body),
            ))
            .id();
        let number = (place + 1).to_string();
        let number = words_in(commands, line, fonts, &number, 11.0, SOFT);
        commands
            .entity(number)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.width = px(12);
                node.flex_shrink = 0.0;
            });
        let picture = order_strip(commands, fonts, &[*key], PICTURE, SOFT);
        commands.entity(line).add_child(picture);
        let name = words_in(commands, line, fonts, &name, 12.0, palette::DOCK_INK);
        commands
            .entity(name)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.flex_grow = 1.0;
                node.flex_shrink = 1.0;
                node.flex_basis = px(0);
                node.min_width = px(0);
            });
    }
}

/// A rule: its cards, and what can be done with it in words. Only a rule of
/// two is turned round here; more are sorted where they are seen.
fn rule_line(
    commands: &mut Commands,
    body: Entity,
    fonts: &UiFonts,
    lang: Lang,
    (reach, rule): (Reach, &Rule),
    texts: Option<&CardTexts>,
) {
    order_line(commands, body, fonts, lang, (reach, rule.keys()), texts);
    let acts = row(commands, body);
    for (label, act) in [
        (Phrase::GuideReverse, RuleAct::Turn),
        (Phrase::TriggerRuleAsk, RuleAct::End),
        (Phrase::SeatKeyForget, RuleAct::Forget),
    ] {
        if act == RuleAct::Turn && rule.keys().len() != 2 {
            continue;
        }
        let rule = rule.clone();
        let button = chip(commands, acts, fonts, label.text(lang), false, move |on| {
            change_rule(on, reach, &rule, act);
        });
        if act == RuleAct::End {
            commands
                .entity(button)
                .insert(Hint(Phrase::TriggerRuleAskTip.text(lang).to_owned()));
        }
    }
}

/// What is done to a rule.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RuleAct {
    /// Its order the other way round.
    Turn,
    /// Gone, with its order left as a suggestion.
    End,
    /// Gone.
    Forget,
}

fn change_rule(on: Pressed<'_>, reach: Reach, rule: &Rule, act: RuleAct) {
    let edit = |rules: &mut Rules| match act {
        RuleAct::Turn => rules.reverse(rule),
        RuleAct::End | RuleAct::Forget => rules.lift(rule),
    };
    if reach == Reach::Game
        && let Some(game) = crate::triggersheet::game(on.duel)
    {
        on.duel.triggers.change(|book| book.change(&game, edit));
    }
    if let Some(prefs) = on.prefs
        && (reach == Reach::Always || act == RuleAct::End)
    {
        let mut settings = prefs.edit();
        if reach == Reach::Always {
            edit(&mut settings.trigger_order.rules);
        }
        if act == RuleAct::End {
            settings.trigger_order.teach_order(rule.keys());
        }
    }
}

/// What a card found for this deck, forgotten alone or with every other
/// search of the deck.
fn found_line(
    commands: &mut Commands,
    body: Entity,
    fonts: &UiFonts,
    lang: Lang,
    by: CardIndex,
    (name, finds): (&str, &str),
) {
    let title = Phrase::OftenSearchedWith.fill(lang, &[name]);
    words_in(commands, body, fonts, &title, 13.0, palette::DOCK_INK);
    words_in(commands, body, fonts, finds, 12.0, palette::DOCK_INK);
    let marks = row(commands, body);
    let forget = Phrase::SeatKeyForget.text(lang);
    chip(commands, marks, fonts, forget, false, move |on| {
        on.duel.forget_searches_of(by);
    });
    let marks = row(commands, body);
    let all = Phrase::ForgetDeckSearches.text(lang);
    chip(commands, marks, fonts, all, false, |on| {
        on.duel.forget_searches();
    });
}

/// An ability: its card's name, and its own sentence under it.
fn named(
    commands: &mut Commands,
    body: Entity,
    fonts: &UiFonts,
    key: TriggerKey,
    lang: Lang,
    texts: Option<&CardTexts>,
) {
    let (name, text) = describe(key, lang, texts);
    words_in(commands, body, fonts, &name, 13.0, palette::DOCK_INK);
    if text.is_empty() {
        return;
    }
    let font = tf(fonts, 11.5);
    let label = commands
        .spawn((
            Text::default(),
            font.clone(),
            TextColor(SOFT),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(body),
        ))
        .id();
    crate::manaui::spawn_inline_spans(commands, fonts, label, &text, &font, SOFT);
}

fn words_in(
    commands: &mut Commands,
    parent: Entity,
    fonts: &UiFonts,
    text: &str,
    size: f32,
    ink: Color,
) -> Entity {
    let label = commands
        .spawn((
            Text::new(text),
            tf(fonts, size),
            TextColor(ink),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(label);
    label
}

/// The name of the card or token an ability is on, and the ability's own
/// sentence, empty where the client cannot tell which one it is; the name
/// then counts it.
pub(in crate::hud) fn describe(
    key: TriggerKey,
    lang: Lang,
    texts: Option<&CardTexts>,
) -> (String, String) {
    let (name, index, words) = match key {
        TriggerKey::Card(ability) => {
            let card = ability.card;
            let def = baylee_cards::by_index(card);
            // A saved key has no face. A sentence is safe only when the
            // printing maps that trigger to exactly one possible face.
            let mut lines = def
                .into_iter()
                .flat_map(|def| 0..def.faces.len())
                .filter_map(|face| {
                    let line = baylee_cards::lines::ability_line(card, face, ability.index)?;
                    Some(baylee_view::StackText {
                        face: u8::try_from(face).ok()?,
                        line: line.line,
                        of: line.of,
                    })
                });
            let line = lines.next().filter(|_| lines.next().is_none());
            let face = line.as_ref().map_or(0, |row| row.face);
            let name = texts
                .and_then(|catalog| catalog.face(card, face))
                .map(|entry| entry.name)
                .or_else(|| Some(def?.faces.get(usize::from(face))?.name.to_owned()));
            let text = line.and_then(|row| cardtext::sentence(texts, card, row));
            (name, ability.index, text)
        }
        TriggerKey::Token { token, index } => {
            let name = crate::itemart::identity::run_token(token)
                .map(|goods| crate::towerui::words::name(goods, lang))
                .or_else(|| crate::tokenart::name(token).map(str::to_owned));
            (name, index, cardtext::token_sentence_in(token, index, lang))
        }
    };
    let words = words.map_or_else(String::new, |blocks| cardtext::join_rules(&blocks));
    let title = match name {
        Some(name) if words.is_empty() => format!("{name} · #{}", u64::from(index) + 1),
        Some(name) => name,
        None => key.to_string(),
    };
    (title, words)
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::test_support::ViewBuilder;
    use baylee_core::ids::AbilityRef;

    fn key(name: &str) -> TriggerKey {
        TriggerKey::Card(AbilityRef::new(
            baylee_cards::decks::by_name(name).unwrap(),
            0,
        ))
    }

    /// The answers of this game first, the account's after them, the pairs
    /// last, five to a page; one of them forgotten, the page stays in range.
    #[test]
    fn the_list_holds_answers_and_pairs_a_page_at_a_time() {
        let mut duel = Duel {
            view: Some(ViewBuilder::new(2).build()),
            ..Duel::default()
        };
        let mut prefs = crate::prefs::Prefs::default();
        let names = ["Elvish Visionary", "Soul Warden", "Hagra Diabolist"];
        let mut kept = Kept::default();
        let turn = duel.view.as_ref().unwrap().turn;
        for (name, span) in names
            .into_iter()
            .zip([Span::Always, Span::Game, Span::Turn])
        {
            let entry = Entry {
                answer: Some(Answer::No),
                ..Entry::empty(key(name), span)
            };
            duel.recall.session.learn(&mut kept, turn, entry);
        }
        prefs.edit().recall = kept;
        for (first, then) in [(0, 1), (1, 2), (0, 2)] {
            prefs.edit().trigger_order.learn(
                &[Some(key(names[then])), Some(key(names[first]))],
                &[Some(key(names[first])), Some(key(names[then]))],
            );
        }
        assert_eq!(count(&duel, Some(&prefs)), 6);
        let read = |duel: &Duel, page| {
            Page::read(
                duel,
                Some(&prefs),
                ListAt { page, sure: false },
                Lang::En,
                None,
            )
        };
        let first = read(&duel, 0);
        let subjects: Vec<_> = first
            .lines
            .iter()
            .filter_map(|line| match line {
                Line::Answer { entry, .. } => Some(entry.subject),
                Line::Pair(..) | Line::Sorted(..) | Line::Found { .. } => None,
            })
            .collect();
        assert_eq!(subjects, [key(names[2]), key(names[1]), key(names[0])]);
        assert_eq!((first.lines.len(), first.cut.count), (5, 2));
        assert_eq!(read(&duel, 9).cut.index, 1, "an asked page past the end");
        let Line::Answer { says, .. } = &first.lines[0] else {
            panic!("an answer first");
        };
        assert_eq!(says, "No target", "Hagra Diabolist asks for one");
    }

    /// A search's finds are a line of their own, after the answers; both
    /// are counted, and "forget all" takes them too.
    #[test]
    fn what_a_card_found_is_listed_after_the_answers() {
        use baylee_client_core::searched::Memory;
        use baylee_core::generated::index;
        let mut memory = Memory::default();
        let found = [index::ISLAND, index::PLAINS, index::ISLAND];
        memory.count("deck", index::FLOODED_STRAND, &found);
        memory.count("another deck", index::DEMONIC_TUTOR, &found);
        let mut duel = Duel {
            view: Some(ViewBuilder::new(2).build()),
            searches: crate::searched::Searches::of("deck".into(), memory),
            ..Duel::default()
        };
        let entry = Entry {
            answer: Some(Answer::No),
            ..Entry::empty(key("Soul Warden"), Span::Game)
        };
        duel.recall.session.learn(&mut Kept::default(), 1, entry);
        assert_eq!(count(&duel, None), 2);
        let page = Page::read(&duel, None, ListAt::default(), Lang::En, None);
        assert!(matches!(page.lines[0], Line::Answer { .. }));
        assert_eq!(
            page.lines[1],
            Line::Found {
                by: index::FLOODED_STRAND,
                name: "Flooded Strand".into(),
                finds: "Island 2× · Plains 1×".into(),
            }
        );
        duel.forget_searches();
        assert_eq!(count(&duel, None), 1);
    }

    #[test]
    fn an_ability_is_named_by_its_card_and_an_unknown_token_by_its_number() {
        assert!(
            describe(key("Elvish Visionary"), Lang::En, None)
                .0
                .starts_with("Elvish Visionary")
        );
        let unknown = TriggerKey::Token {
            token: u16::MAX,
            index: u32::MAX,
        };
        assert_eq!(describe(unknown, Lang::En, None).1, "");
    }
}
