//! The page's lists. A row is kept by what it is about: a new answer changes
//! what it says and where it stands, and nothing else of it is drawn again.

use super::super::orders::MANAGE;
use super::{Action, Page};
use crate::hud::{glyph, tf, tf_bold};
use crate::lobby::parts;
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::focus::Stop;
use crate::shellkit::{Frame, px_fixed, tokens};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::manage::{Barred, GameRow, PlayerRow, Stage, game_rows, player_rows, say};
use baylee_client_kit::elide::ElideText;
use bevy::prelude::*;
use std::collections::BTreeMap;

/// The most rows a list draws; the search finds the others.
const MOST: usize = 300;

/// The texts the page keeps up to date.
pub(super) type Texts<'w, 's> =
    Query<'w, 's, (&'static mut Text, Option<&'static mut ElideText>), Without<super::Field>>;

/// Lets `at` say `words`, touching nothing where it already does.
pub(super) fn say_in(texts: &mut Texts, at: Entity, words: String) {
    let Ok((mut text, elided)) = texts.get_mut(at) else {
        return;
    };
    match elided {
        Some(mut elided) if elided.full() != words => {
            *elided = ElideText::new(words.clone());
            text.0 = words;
        }
        None if text.0 != words => text.0 = words,
        _ => {}
    }
}

/// A row that stands.
struct Row {
    root: Entity,
    /// The texts that change, in the order the row says them.
    texts: Vec<Entity>,
    /// Where its buttons stand, what they were drawn from, and the buttons.
    acts: Option<(Entity, Acts, (Option<Entity>, Entity))>,
    /// The line that says why something cannot be done, there only for one
    /// that has a reason.
    why: Option<Entity>,
    /// Which row of the list its buttons are, for the keys.
    nth: Option<u8>,
}

/// What may be done at a table, and whether it is being asked for.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Acts {
    stage: Stage,
    watch: Option<Barred>,
    close: Option<Barred>,
    busy: bool,
}

impl Acts {
    /// Whether this row offers to follow unseen: a table that is not being
    /// played shows nothing. Where nobody follows a game at this gateway the
    /// foot says so once, and no row has the button.
    fn watched_here(self) -> bool {
        self.stage == Stage::Playing && self.watch != Some(Barred::SwitchedOff)
    }

    /// Why one of them cannot be done here, said once even where it bars both.
    fn why(self, lang: Lang) -> Option<&'static str> {
        let watch = self.watch.filter(|_| self.watched_here());
        watch
            .map(|why| say::barred(lang, why))
            .or_else(|| self.close.map(|why| say::unclosed(lang, self.stage, why)))
    }
}

/// Lets a line take its place, or none.
fn stands(commands: &mut Commands, line: Entity, there: bool) {
    let display = if there { Display::Flex } else { Display::None };
    commands
        .entity(line)
        .entry::<Node>()
        .and_modify(move |mut node| node.display = display);
}

/// The rows that stand.
#[derive(Default)]
pub(super) struct Kept {
    rows: BTreeMap<String, Row>,
    order: Vec<String>,
    /// The line there is instead of rows, or after them.
    note: Option<(Entity, String)>,
}

impl Kept {
    /// Whether nothing was drawn yet, not even that there is nothing.
    pub(super) fn empty(&self) -> bool {
        self.rows.is_empty() && self.note.is_none()
    }

    /// Takes away the rows of what is gone, and stands the others, with
    /// `note` after them, in the order of `ids`.
    fn arrange(
        &mut self,
        commands: &mut Commands,
        at: Entity,
        kit: Kit,
        ids: Vec<String>,
        note: Option<String>,
    ) {
        let gone: Vec<String> = self
            .rows
            .keys()
            .filter(|id| !ids.contains(id))
            .cloned()
            .collect();
        for id in gone {
            if let Some(row) = self.rows.remove(&id) {
                commands.entity(row.root).try_despawn();
            }
        }
        let same_note = self.note.as_ref().map(|(_, said)| said) == note.as_ref();
        if self.order == ids && same_note {
            return;
        }
        if !same_note {
            if let Some((old, _)) = self.note.take() {
                commands.entity(old).try_despawn();
            }
            self.note = note.map(|said| (quiet(commands, kit, &said), said));
        }
        let mut children: Vec<Entity> = ids
            .iter()
            .filter_map(|id| self.rows.get(id).map(|row| row.root))
            .collect();
        children.extend(self.note.as_ref().map(|(at, _)| *at));
        commands.entity(at).replace_children(&children);
        self.order = ids;
    }

    /// Counts the rows through, so that the arrows walk them from top to
    /// bottom. Rows past the last number share it.
    fn count(&mut self, commands: &mut Commands) {
        for (n, id) in self.order.iter().enumerate() {
            let n = u8::try_from(n).unwrap_or(u8::MAX);
            if let Some(row) = self.rows.get_mut(id)
                && row.nth != Some(n)
                && let Some((_, _, (follow, end))) = row.acts
            {
                row.nth = Some(n);
                if let Some(follow) = follow {
                    let stop = Stop::item(MANAGE.name, "follow", n);
                    commands.entity(follow).insert(stop);
                }
                let stop = Stop::item(MANAGE.name, "end", n);
                commands.entity(end).insert(stop);
            }
        }
    }
}

/// A quiet line in a list's place.
fn quiet(commands: &mut Commands, kit: Kit, said: &str) -> Entity {
    commands
        .spawn((
            Text::new(said),
            tf(kit.fonts, kit.m.text),
            TextColor(tokens::MUTED),
            Node {
                margin: UiRect::vertical(kit.m.px(16.0)),
                align_self: AlignSelf::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// What stands under a list: that there is nothing, that nothing was found,
/// or how many of all are drawn.
fn note(lang: Lang, page: &Page, drawn: usize, all: usize, none: Phrase) -> Option<String> {
    if all == 0 {
        let nothing = if page.find.trim().is_empty() {
            none
        } else {
            Phrase::ManageNotFound
        };
        return Some(nothing.text(lang).to_owned());
    }
    (drawn < all).then(|| {
        Phrase::ManageOfTotal.fill(
            lang,
            &[&lang.grouped(drawn as u64), &lang.grouped(all as u64)],
        )
    })
}

/// How many there are, of which `found` are looked for: with `more` that the
/// gateway holds and did not list, nobody can say how many of them match.
const fn whole_list(found: usize, listed: usize, more: usize) -> usize {
    if more > 0 { listed + more } else { found }
}

/// Whether a row stands in lines under each other. Only a narrow window needs
/// it: a phone lies on its side, where width is what there is.
pub(super) fn stacked(kit: Kit) -> bool {
    kit.m.frame == Frame::Compact
}

/// A row's box: a line under it, and the room it takes.
fn frame(commands: &mut Commands, kit: Kit) -> Entity {
    let stacked = stacked(kit);
    commands
        .spawn((
            Node {
                width: percent(100),
                min_height: kit.m.px(44.0),
                padding: UiRect::axes(kit.m.px(4.0), kit.m.px(6.0)),
                flex_direction: if stacked {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                align_items: if stacked {
                    AlignItems::FlexStart
                } else {
                    AlignItems::Center
                },
                column_gap: kit.m.px(12.0),
                row_gap: kit.m.px(4.0),
                border: UiRect::bottom(px_fixed(1.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BorderColor::all(tokens::BORDER.with_alpha(0.45)),
            Pickable::IGNORE,
        ))
        .id()
}

/// A line of its own in a row: it takes a second one where one is too short.
fn wrapped(commands: &mut Commands, font: TextFont, ink: Color, words: &str) -> Entity {
    commands
        .spawn((
            Text::new(words),
            TextLayout::new(Justify::Left, bevy::text::LineBreak::WordBoundary),
            font,
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id()
}

/// A text beside others, in a place of its own share: it ends in `…` there.
/// The place is never as wide as its words are long, or `ElideText` would
/// measure it by its own `…` and never find back. Answers the place and the
/// text.
fn elided(
    commands: &mut Commands,
    font: TextFont,
    ink: Color,
    words: &str,
    share: f32,
) -> (Entity, Entity) {
    let text = commands
        .spawn((
            Text::new(words),
            ElideText::new(words),
            TextLayout::new(Justify::Left, bevy::text::LineBreak::NoWrap),
            font,
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    let place = commands
        .spawn((
            Node {
                flex_grow: share,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(text)
        .id();
    (place, text)
}

/// A badge is never narrower than its word: the name beside it gives way.
fn keeps_its_width(commands: &mut Commands, badge: Entity) {
    commands
        .entity(badge)
        .entry::<Node>()
        .and_modify(|mut node| node.flex_shrink = 0.0);
}

/// Lets a place that stands in a line of its own be as wide as the row.
fn whole(commands: &mut Commands, kit: Kit, place: Entity) {
    if stacked(kit) {
        commands
            .entity(place)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.width = percent(100);
                node.flex_basis = Val::Auto;
            });
    }
}

/// "Players": who is here.
pub(super) fn players(
    commands: &mut Commands,
    at: Entity,
    kit: Kit,
    page: &Page,
    kept: &mut Kept,
    texts: &mut Texts,
) {
    let Some(live) = page.live.as_ref() else {
        return;
    };
    let lang = kit.lang();
    let all = player_rows(live, &page.find, page.player_sort);
    let drawn = &all[..all.len().min(MOST)];
    for player in drawn {
        let said = player_says(lang, player);
        if let Some(row) = kept.rows.get(&player.id) {
            for (text, words) in row.texts.iter().zip(said) {
                say_in(texts, *text, words);
            }
        } else {
            let row = player_row(commands, kit, player, &said);
            kept.rows.insert(player.id.clone(), row);
        }
    }
    let ids = drawn.iter().map(|player| player.id.clone()).collect();
    let here = live.players.len();
    let total = whole_list(all.len(), here, live.more_players);
    let note = note(lang, page, drawn.len(), total, Phrase::ManageNobody);
    kept.arrange(commands, at, kit, ids, note);
}

fn player_says(lang: Lang, player: &PlayerRow) -> [String; 3] {
    [
        if player.name.is_empty() {
            Phrase::ManageUnnamed.text(lang).to_owned()
        } else {
            player.name.clone()
        },
        say::place(lang, &player.place),
        player.here.map_or_else(String::new, |secs| {
            Phrase::ManageHere.fill(lang, &[&say::duration(lang, secs)])
        }),
    ]
}

fn player_row(commands: &mut Commands, kit: Kit, player: &PlayerRow, said: &[String; 3]) -> Row {
    let root = frame(commands, kit);
    let bold = tf_bold(kit.fonts, kit.m.text);
    let small = tf(kit.fonts, kit.m.small);
    let (name, name_text) = elided(commands, bold, tokens::INK, &said[0], 1.0);
    let who = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(name)
        .id();
    if player.guest {
        let guest = parts::badge(
            commands,
            kit,
            Phrase::ManageGuest.text(kit.lang()),
            tokens::MUTED,
        );
        keeps_its_width(commands, guest);
        commands.entity(who).add_child(guest);
    }
    let (place, place_text) = elided(commands, small.clone(), tokens::INK, &said[1], 1.0);
    let (here, here_text) = elided(commands, small, tokens::MUTED, &said[2], 0.6);
    for part in [who, place, here] {
        whole(commands, kit, part);
    }
    commands.entity(root).add_children(&[who, place, here]);
    Row {
        root,
        texts: vec![name_text, place_text, here_text],
        acts: None,
        why: None,
        nth: None,
    }
}

/// What a table's row is kept under. One that begins to be played gets a new
/// row, for it says other things and offers others.
fn row_of(game: &GameRow) -> String {
    match game.stage {
        Stage::Playing => game.id.clone(),
        Stage::Waiting | Stage::Drafting => format!("{} open", game.id),
    }
}

/// "Tables": which wait, which are drafts and which games run, what each uses,
/// and what may be done at it.
pub(super) fn games(
    commands: &mut Commands,
    at: Entity,
    kit: Kit,
    page: &Page,
    kept: &mut Kept,
    texts: &mut Texts,
) {
    let Some(live) = page.live.as_ref() else {
        return;
    };
    let lang = kit.lang();
    let all = game_rows(live, page.sample.as_ref(), &page.find, page.game_sort);
    let drawn = &all[..all.len().min(MOST)];
    for game in drawn {
        let id = row_of(game);
        let acts = Acts {
            stage: game.stage,
            watch: game.watch,
            close: game.close,
            busy: page.following.is_some(),
        };
        let said = game_says(lang, game, acts);
        if let Some(row) = kept.rows.get_mut(&id) {
            for (text, words) in row.texts.iter().zip(said) {
                say_in(texts, *text, words);
            }
            if let Some((place, was, both)) = row.acts.as_mut()
                && *was != acts
            {
                commands.entity(*place).despawn_children();
                *both = buttons(commands, *place, kit, game, acts);
                *was = acts;
                row.nth = None;
                if let Some(why) = row.why {
                    stands(commands, why, acts.why(lang).is_some());
                }
            }
        } else {
            let row = game_row(commands, kit, game, &said, acts);
            kept.rows.insert(id, row);
        }
    }
    let ids = drawn.iter().map(row_of).collect();
    let total = whole_list(all.len(), live.tables.len(), live.more_tables);
    let note = note(lang, page, drawn.len(), total, Phrase::ManageNoGames);
    kept.arrange(commands, at, kit, ids, note);
    kept.count(commands);
}

/// A table's name, who is there and since when, why it is left alone, and what
/// it uses where it is being played.
fn game_says(lang: Lang, game: &GameRow, acts: Acts) -> [String; 6] {
    let why = acts.why(lang).unwrap_or_default().to_owned();
    let measured = |value: Option<String>| value.unwrap_or_else(|| "—".to_owned());
    [
        game.name.clone(),
        say::about(lang, game),
        why,
        measured(game.cpu.map(|cpu| say::percent(lang, cpu))),
        measured(game.rss.map(|rss| say::bytes(lang, rss))),
        measured(game.answer_ms.map(|ms| say::millis(lang, ms))),
    ]
}

fn game_row(
    commands: &mut Commands,
    kit: Kit,
    game: &GameRow,
    said: &[String; 6],
    acts: Acts,
) -> Row {
    let lang = kit.lang();
    let root = frame(commands, kit);
    let small = tf(kit.fonts, kit.m.small);
    let bold = tf_bold(kit.fonts, kit.m.text);
    let (name, name_text) = elided(commands, bold, tokens::INK, &said[0], 1.0);
    let mut line = vec![name];
    let stage = say::stage(lang, game.stage).map(|words| (words, tokens::GAIN));
    for (words, ink) in stage
        .into_iter()
        .chain([(say::kind(lang, game.kind), tokens::ACCENT)])
    {
        let badge = parts::badge(commands, kit, words, ink);
        keeps_its_width(commands, badge);
        line.push(badge);
    }
    let first = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&line)
        .id();
    let about = wrapped(commands, small.clone(), tokens::MUTED, &said[1]);
    let why = wrapped(commands, small, tokens::MUTED, &said[2]);
    stands(commands, why, acts.why(lang).is_some());
    let who = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                row_gap: kit.m.px(2.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[first, about, why])
        .id();
    whole(commands, kit, who);
    let mut texts = vec![name_text, about, why];
    let measured = commands
        .spawn((
            Node {
                column_gap: kit.m.px(10.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (phrase, words) in [
        Phrase::ManageCpu,
        Phrase::ManageMemory,
        Phrase::ManageAnswer,
    ]
    .into_iter()
    .zip(&said[3..])
    // What does not run yet uses nothing that could be measured.
    .filter(|_| game.stage == Stage::Playing)
    {
        let (place, text) = measure(commands, kit, phrase, words);
        commands.entity(measured).add_child(place);
        texts.push(text);
    }
    let place = commands
        .spawn((
            Node {
                column_gap: kit.m.px(8.0),
                row_gap: kit.m.px(4.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexEnd,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let both = buttons(commands, place, kit, game, acts);
    commands.entity(root).add_children(&[who, measured, place]);
    Row {
        root,
        texts,
        acts: Some((place, acts, both)),
        why: Some(why),
        nth: None,
    }
}

/// A measurement over what it is, in a place as wide in every row: under the
/// buttons' side, or from the row's edge where a row is stacked.
fn measure(commands: &mut Commands, kit: Kit, phrase: Phrase, words: &str) -> (Entity, Entity) {
    let (justify, align_items) = if stacked(kit) {
        (Justify::Left, AlignItems::FlexStart)
    } else {
        (Justify::Right, AlignItems::FlexEnd)
    };
    let text = commands
        .spawn((
            Text::new(words),
            TextLayout::new(justify, bevy::text::LineBreak::NoWrap),
            tf(kit.fonts, kit.m.text),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    let what = commands
        .spawn((
            Text::new(phrase.text(kit.lang())),
            TextLayout::new(justify, bevy::text::LineBreak::NoWrap),
            tf(kit.fonts, kit.m.small * 0.9),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    let place = commands
        .spawn((
            Node {
                min_width: kit.m.px(78.0),
                flex_direction: FlexDirection::Column,
                align_items,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[text, what])
        .id();
    (place, text)
}

/// "Watch unseen" and "End game", or "Close table" where nothing is played yet;
/// each off with its reason where the gateway says it cannot be done.
fn buttons(
    commands: &mut Commands,
    at: Entity,
    kit: Kit,
    game: &GameRow,
    acts: Acts,
) -> (Option<Entity>, Entity) {
    let lang = kit.lang();
    let live = |why: Option<&'static str>| why.map_or(Live::Yes, Live::No);
    let follow = acts.watched_here().then(|| {
        controls::button_compact(
            commands,
            kit,
            Some(glyph::EYE),
            Phrase::ManageFollow.text(lang),
            Weight::Secondary,
            if acts.busy && acts.watch.is_none() {
                Live::No(Phrase::ManageReading.text(lang))
            } else {
                live(acts.watch.map(|why| say::barred(lang, why)))
            },
            (
                Action::Follow(game.id.clone()),
                Stop::new(MANAGE.name, "follow"),
            ),
        )
    });
    let end = controls::button_compact(
        commands,
        kit,
        Some(glyph::BAN),
        super::question::act_of(game.stage).text(lang),
        // Quiet in every row: the question after it has the red one.
        Weight::Secondary,
        live(acts.close.map(|why| say::unclosed(lang, acts.stage, why))),
        (Action::End(game.id.clone()), Stop::new(MANAGE.name, "end")),
    );
    let both: Vec<Entity> = follow.into_iter().chain([end]).collect();
    commands.entity(at).add_children(&both);
    (follow, end)
}

/// "Gateways": every gateway Central lists, with what it says of itself.
pub(super) fn gateways(commands: &mut Commands, at: Entity, kit: Kit, page: &Page) {
    let lang = kit.lang();
    let gateways = page.gateways.as_deref().unwrap_or_default();
    for gateway in gateways {
        let root = frame(commands, kit);
        let bold = tf_bold(kit.fonts, kit.m.text);
        let small = tf(kit.fonts, kit.m.small);
        let name = wrapped(commands, bold, tokens::INK, &gateway.name);
        let address = format!("{} · {}", gateway.origin, gateway.version);
        let address = wrapped(commands, small.clone(), tokens::MUTED, &address);
        let who = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    flex_basis: px_fixed(0.0),
                    min_width: px_fixed(0.0),
                    row_gap: kit.m.px(2.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_children(&[name, address])
            .id();
        whole(commands, kit, who);
        let counts = gateway
            .activity
            .as_ref()
            .map_or_else(String::new, |activity| {
                let count = |n: u32| lang.grouped(u64::from(n));
                format!(
                    "{} · {}",
                    Phrase::ManagePlayersCount.fill(lang, &[&count(activity.players)]),
                    Phrase::ManageGamesCount.fill(lang, &[&count(activity.games)]),
                )
            });
        let counts = controls::label(commands, kit, &counts, kit.m.small, tokens::INK);
        let (state, ink) = if gateway.online {
            (Phrase::ManageOnline, tokens::GAIN)
        } else {
            (Phrase::ManageOffline, tokens::MUTED)
        };
        let state = parts::badge(commands, kit, state.text(lang), ink);
        commands.entity(root).add_children(&[who, counts, state]);
        commands.entity(at).add_child(root);
    }
    if gateways.is_empty() {
        let none = quiet(commands, kit, Phrase::ManageNotFound.text(lang));
        commands.entity(at).add_child(none);
    }
}
