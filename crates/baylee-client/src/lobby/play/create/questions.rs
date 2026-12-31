//! The questions of the page: what is played, with which decks, and what is
//! added. The rows come from `client_core::lobby::play::kinds`; nothing here
//! knows a type or a mode of its own but the pictures they are drawn with.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::hud::{glyph, icon_tf, tf_bold};
use client_core::lobby::play::kinds::{KINDS, KindRow, MODES, ModeRow};
use client_core::lobby::play::own::Asked;
use client_core::lobby::play::{Kind, against};

/// A question and what answers it, with air around it and no box.
pub(super) fn question(
    commands: &mut Commands,
    kit: Kit,
    head: &[Entity],
    answers: &[Entity],
) -> Entity {
    let head = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.),
                min_height: kit.m.px(24.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(head)
        .id();
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(6.),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(head)
        .add_children(answers)
        .id()
}

/// A question's words, with the assistant's mark when its last answer
/// answered it.
pub(super) fn asked(
    commands: &mut Commands,
    kit: Kit,
    question: Phrase,
    marked: bool,
) -> Vec<Entity> {
    let words = commands
        .spawn((
            Text::new(question.text(kit.lang())),
            tf_bold(kit.fonts, kit.m.text * 1.15),
            bevy::text::LineHeight::RelativeToFont(1.1),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    let mut head = vec![words];
    if marked {
        head.push(create_assist::mark(commands, kit, kit.lang()));
    }
    head
}

/// A line under an answer.
fn line(commands: &mut Commands, kit: Kit, text: &str, ink: Color) -> Entity {
    let words = controls::label(commands, kit, text, kit.m.small, ink);
    form::fit_label(commands, words, Justify::Left);
    commands.entity(words).entry::<Node>().and_modify(|mut n| {
        n.width = percent(100);
    });
    words
}

/// The face of a tile or a card: no frame while it is off, a gold edge while
/// it is on.
fn face(kit: Kit, on: bool, node: Node) -> impl Bundle {
    let edge = tokens::PRIMARY_EDGE;
    let rest = if on {
        edge
    } else {
        tokens::BORDER.with_alpha(0.16)
    };
    let ground = if on {
        tokens::SELECTED
    } else {
        tokens::CONTROL.with_alpha(0.62)
    };
    (
        Role::Segment,
        Node {
            border: UiRect::all(px_fixed(1.5)),
            border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL + 2.)),
            ..node
        },
        BackgroundColor(ground),
        BorderColor::all(rest),
        crate::ambience::Feel {
            lift: 0.0,
            ..crate::ambience::Feel::new(ground)
        },
        crate::ambience::FeelBorder {
            rest,
            hot: edge.with_alpha(0.9),
            press: edge,
        },
        crate::ambience::ClickPulse::secondary(kit.look()),
        Pickable::IGNORE,
    )
}

/// One of a row of answers as short as a word, in a tile's own look.
fn choice(commands: &mut Commands, kit: Kit, text: &str, on: bool, press: PlayPress) -> Entity {
    let height = if kit.m.touch() {
        40.
    } else {
        kit.m.scaled(32.)
    };
    let ink = if on { tokens::GOLD } else { tokens::INK };
    let words = controls::label(commands, kit, text, kit.m.small, ink);
    let chip = commands
        .spawn(face(
            kit,
            on,
            Node {
                min_height: px_fixed(height),
                padding: UiRect::horizontal(kit.m.px(12.)),
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .insert(Role::Chip)
        .add_child(words)
        .id();
    commands.entity(chip).entry::<Node>().and_modify(|mut n| {
        n.border_radius = BorderRadius::all(px_fixed(tokens::RADIUS_PILL));
    });
    controls::hit(commands, kit, chip, Press::Play(press))
}

/// A small mark out of the flow, in a face's upper right corner.
fn corner(commands: &mut Commands, kit: Kit, mark: char, ink: Color) -> Entity {
    commands
        .spawn((
            Text::new(mark.to_string()),
            icon_tf(kit.fonts, kit.m.small * 0.9),
            TextColor(ink),
            Node {
                position_type: PositionType::Absolute,
                top: kit.m.px(8.),
                right: kit.m.px(9.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// A name of `size` over a line about it, where there is one, both as wide as their column and no
/// wider.
fn named(
    commands: &mut Commands,
    kit: Kit,
    size: f32,
    (name, about): (&str, Option<&str>),
    ink: Color,
    justify: Justify,
) -> Entity {
    let name = commands
        .spawn((
            Text::new(name),
            tf_bold(kit.fonts, size),
            bevy::text::LineHeight::RelativeToFont(1.15),
            TextColor(ink),
            TextLayout::new(justify, bevy::text::LineBreak::WordBoundary),
            Node {
                width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let about = about.map(|about| explained(commands, kit, about, justify));
    commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(2.),
                flex_grow: 1.,
                flex_basis: px(0),
                min_width: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(name)
        .add_children(about.as_slice())
        .id()
}

/// What something is, small and as wide as its column.
fn explained(commands: &mut Commands, kit: Kit, about: &str, justify: Justify) -> Entity {
    commands
        .spawn((
            Text::new(about),
            crate::hud::tf(kit.fonts, kit.m.small),
            bevy::text::LineHeight::RelativeToFont(1.15),
            TextColor(tokens::MUTED),
            TextLayout::new(justify, bevy::text::LineBreak::WordBoundary),
            Node {
                width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// Whether the page offers it: a type some host opens, and packs where this
/// gateway opens such ones, which is never made of a room that is open.
fn offered(state: &LobbyState, row: &KindRow, editing: bool) -> bool {
    if editing && !row.kind.seats().any(|n| n >= minimum(state)) {
        return false;
    }
    #[cfg(any(test, feature = "dev-control"))]
    if state.play.every_kind {
        return true;
    }
    row.offered(&state.lobby.hosts())
        || row
            .packs
            .is_some_and(|packs| !editing && state.draft.opens(state, packs.product()))
}

/// The line under the tiles that says what a type is: the chosen one, or the
/// one the pointer or the keys rest on. `rest` is the chosen one's words.
#[derive(Component)]
pub(in crate::lobby) struct KindLine {
    rest: &'static str,
}

/// What the line says while this tile is the one looked at.
#[derive(Component)]
pub(in crate::lobby) struct KindWords(&'static str);

/// Whether the tiles stand in more than one row; then they are low, and the
/// line under them says what a type is.
fn in_two_rows(count: usize) -> bool {
    count > 4
}

/// As many columns as leave the rows equally long: 3 and 3 rather than 5 and
/// 1.
fn columns(count: usize) -> usize {
    if in_two_rows(count) {
        count.div_ceil(2).max(3)
    } else {
        count.max(4)
    }
}

/// Lets the line under the tiles follow the pointer and the keys.
pub(in crate::lobby) fn tell_the_kind(
    focus: Option<Res<bevy::input_focus::InputFocus>>,
    visible: Option<Res<bevy::input_focus::InputFocusVisible>>,
    tiles: Query<(Entity, &KindWords, &bevy::picking::hover::Hovered)>,
    mut lines: Query<(&KindLine, &mut Text)>,
) {
    let Ok((line, mut text)) = lines.single_mut() else {
        return;
    };
    let ringed = visible
        .is_some_and(|on| on.0)
        .then(|| focus.and_then(|focus| focus.get()))
        .flatten();
    let looked_at = tiles
        .iter()
        .find(|(_, _, hovered)| hovered.get())
        .or_else(|| tiles.iter().find(|(tile, ..)| Some(*tile) == ringed));
    let said = looked_at.map_or(line.rest, |(_, words, _)| words.0);
    if text.0 != said {
        said.clone_into(&mut text.0);
    }
}

/// What is played: a tile for every type, one of them lit, what the type is,
/// and how the seats are divided where it leaves a choice.
pub(super) fn kinds(
    commands: &mut Commands,
    kit: Kit,
    state: &LobbyState,
    draft: &TableDraft,
    editing: bool,
) -> Entity {
    let lang = kit.lang();
    let phone = on_a_phone(kit);
    // What opens packs leads to a page of its own. Where there is the width it
    // stands at the end of the question's line, as three links.
    let apart = !phone && !stacked(kit);
    let (packs, shown): (Vec<&KindRow>, Vec<&KindRow>) = KINDS
        .iter()
        .filter(|row| offered(state, row, editing))
        .partition(|row| apart && row.packs.is_some());
    let low = phone || in_two_rows(shown.len());
    let tiles = if phone {
        strip::strip(commands, kit, "kinds")
    } else {
        let columns = if stacked(kit) {
            2
        } else {
            columns(shown.len())
        };
        grid(commands, kit, columns, if low { 8. } else { 12. })
    };
    for (at, row) in shown.into_iter().enumerate() {
        let tile = kind_tile(commands, kit, row, draft.kind == row.kind, low);
        if phone {
            in_a_strip(commands, tile, kit.m.px(150.), draft.kind == row.kind);
        }
        orders::item(commands, tile, &orders::CREATE, "kinds", at);
        commands.entity(tiles).add_child(tile);
    }
    let mut head = asked(
        commands,
        kit,
        Phrase::AskKind,
        create_assist::marked(state, Filled::Template),
    );
    let mut answers = vec![tiles];
    if low {
        let rest = draft.kind.row().about.text(lang);
        let said = line(commands, kit, rest, tokens::MUTED);
        commands.entity(said).insert(KindLine { rest });
        answers.push(said);
    }
    answers.extend(own_settings(commands, kit, draft));
    if !packs.is_empty() {
        head.push(from_packs(commands, kit, &packs));
    }
    let divisions = draft.kind.divisions(draft.players);
    if divisions.len() > 1 {
        let row = chips(commands, kit);
        for (at, &teams) in divisions.iter().enumerate() {
            let said = against(lang, &draft.kind.sides(draft.players, teams));
            let on = draft.teams == teams;
            let chip = choice(commands, kit, &said, on, PlayPress::Divide(teams));
            orders::item(commands, chip, &orders::CREATE, "divisions", at);
            commands.entity(row).add_child(chip);
        }
        answers.push(row);
    }
    question(commands, kit, &head, &answers)
}

/// The types that open packs, as links at the end of the question's line.
fn from_packs(commands: &mut Commands, kit: Kit, packs: &[&KindRow]) -> Entity {
    let lang = kit.lang();
    let words = Phrase::FromBoosters.text(lang);
    let words = controls::label(commands, kit, words, kit.m.small, tokens::MUTED);
    let line = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(12.),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(words)
        .id();
    for (at, row) in packs.iter().enumerate() {
        let press = Press::Play(PlayPress::Kind(row.kind));
        let link = end_link(commands, kit, row.name.text(lang), press);
        controls::attach_tooltip(commands, link, kit, row.about.text(lang));
        orders::item(commands, link, &orders::CREATE, "packs", at);
        commands.entity(line).add_child(link);
    }
    at_the_end(commands, line);
    line
}

/// What a type alone asks for, under the tiles: each question with its answer,
/// and at the end of the line what the answers mean.
fn own_settings(commands: &mut Commands, kit: Kit, draft: &TableDraft) -> Option<Entity> {
    const STOPS: [&str; 3] = ["own", "own-2", "own-3"];
    if draft.asks().is_empty() {
        return None;
    }
    let lang = kit.lang();
    let line = commands
        .spawn((
            Node {
                width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(28.),
                row_gap: kit.m.px(6.),
                // A control is lower than what a pointer hits of it.
                margin: UiRect::vertical(px_fixed(if kit.m.touch() { 0. } else { -6. })),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (&own, stop) in draft.asks().iter().zip(STOPS) {
        let (less, more) = (
            Press::Play(PlayPress::Turn(own, false)),
            Press::Play(PlayPress::Turn(own, true)),
        );
        let answer = match draft.asked(lang, own) {
            Asked::Number(value, widest) => {
                controls::stepper_room(commands, kit, &value, widest, less, more)
            }
            Asked::Turned(value, widest) => {
                controls::turner(commands, kit, &value, &widest, less, more)
            }
            Asked::OneOf(all) => {
                let words: Vec<&str> = all.iter().map(|(name, _)| name.as_str()).collect();
                let now = all.iter().position(|(_, holds)| *holds);
                let now = now.unwrap_or(all.len());
                controls::segmented(commands, kit, &words, now, |at| {
                    Press::Play(PlayPress::Answer(own, at))
                })
            }
        };
        orders::items_of(commands, answer, &orders::CREATE, stop);
        let (before, after) = own.words(lang);
        let mut parts = vec![
            controls::label(commands, kit, &before, kit.m.small, tokens::INK),
            answer,
        ];
        if !after.is_empty() {
            let after = controls::label(commands, kit, &after, kit.m.small, tokens::INK);
            parts.push(after);
        }
        let pair = commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(10.),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_children(&parts)
            .id();
        commands.entity(line).add_child(pair);
    }
    if let Some(help) = draft.own_help(lang) {
        let help = explained(commands, kit, &help, Justify::Left);
        commands
            .entity(help)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.flex_grow = 1.;
                n.flex_basis = px(260);
            });
        commands.entity(line).add_child(help);
    }
    Some(line)
}

/// A link in a question's line. A finger gets its whole reach there. For a
/// mouse the link is as high as it looks, so the line keeps its height and
/// the answers below keep their reach.
fn end_link(commands: &mut Commands, kit: Kit, text: &str, press: Press) -> Entity {
    let link = crate::buildui::link(commands, kit, text, press);
    if !kit.m.touch() {
        commands
            .entity(link)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.min_height = Val::Auto;
                n.margin = UiRect::vertical(px_fixed(-2.));
            });
    }
    link
}

/// Lays `node` at the right end of a question's line.
fn at_the_end(commands: &mut Commands, node: Entity) {
    commands
        .entity(node)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.width = Val::Auto;
            n.margin.left = Val::Auto;
        });
}

fn grid(commands: &mut Commands, kit: Kit, columns: usize, gap: f32) -> Entity {
    let columns = u16::try_from(columns).unwrap_or(1);
    commands
        .spawn((
            Node {
                display: Display::Grid,
                width: percent(100),
                grid_template_columns: vec![RepeatedGridTrack::flex(columns, 1.)],
                column_gap: kit.m.px(gap),
                row_gap: kit.m.px(gap),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// Chips beside each other, and under each other where they run out of room.
fn chips(commands: &mut Commands, kit: Kit) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                column_gap: kit.m.px(6.),
                // A chip is lower than what a pointer hits of it.
                margin: UiRect::vertical(px_fixed(if kit.m.touch() { 0. } else { -6. })),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// A hit that is as wide as its cell.
fn fills(commands: &mut Commands, hit: Entity) {
    commands.entity(hit).entry::<Node>().and_modify(|mut node| {
        node.width = percent(100);
        node.min_width = px(0);
        node.align_items = AlignItems::Stretch;
    });
}

/// Gives an answer of a [`strip`] its width, and lets the row open at it
/// where it is the one lit.
fn in_a_strip(commands: &mut Commands, hit: Entity, width: Val, lit: bool) {
    let mut hit = commands.entity(hit);
    hit.entry::<Node>().and_modify(move |mut node| {
        node.width = width;
        node.min_width = width;
        node.flex_shrink = 0.;
    });
    if lit {
        hit.insert(strip::Lit);
    }
}

/// A type's tile: its table and its name, and where there is room for it
/// (`low` is off) what the type is.
fn kind_tile(commands: &mut Commands, kit: Kit, row: &KindRow, on: bool, low: bool) -> Entity {
    let lang = kit.lang();
    let (height, gap, rim, table) = if on_a_phone(kit) {
        // The longest of the names keeps to one line.
        let rim = UiRect::axes(kit.m.px(2.), kit.m.px(8.));
        (92., 5., rim, &seats::SMALL)
    } else if low {
        (
            67.,
            1.,
            UiRect::axes(kit.m.px(4.), kit.m.px(4.)),
            &seats::TINY,
        )
    } else {
        let rim = UiRect::new(kit.m.px(8.), kit.m.px(8.), kit.m.px(11.), kit.m.px(8.));
        (134., 7., rim, &seats::SMALL)
    };
    let tile = commands
        .spawn(face(
            kit,
            on,
            Node {
                width: percent(100),
                min_height: kit.m.px(height),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: kit.m.px(gap),
                padding: rim,
                ..default()
            },
        ))
        .id();
    let picture = seats::small(commands, kit, row.kind, table);
    let words = named(
        commands,
        kit,
        if low { kit.m.small } else { kit.m.text * 0.9 },
        (row.name.text(lang), (!low).then(|| row.about.text(lang))),
        if on { tokens::GOLD } else { tokens::INK },
        Justify::Center,
    );
    commands.entity(words).entry::<Node>().and_modify(|mut n| {
        n.width = percent(100);
        n.flex_basis = Val::Auto;
    });
    commands.entity(tile).add_children(&[picture, words]);
    // The draft's own page opens; every other tile stays here.
    let mark = if row.packs.is_some() {
        Some((glyph::ARROW_RIGHT, tokens::MUTED))
    } else {
        on.then_some((glyph::CHECK, tokens::GOLD))
    };
    if let Some((mark, ink)) = mark {
        let mark = corner(commands, kit, mark, ink);
        commands.entity(tile).add_child(mark);
    }
    let hit = controls::hit(commands, kit, tile, Press::Play(PlayPress::Kind(row.kind)));
    fills(commands, hit);
    if low {
        commands.entity(hit).insert((
            KindWords(row.about.text(lang)),
            bevy::picking::hover::Hovered::default(),
        ));
    }
    hit
}

/// With which decks: a chip for every common format, and one line that says
/// what such a deck is. Its life and its ban list are the details' to say.
pub(super) fn decks(
    commands: &mut Commands,
    kit: Kit,
    state: &LobbyState,
    draft: &TableDraft,
) -> Entity {
    let lang = kit.lang();
    let choices = draft.decks(&state.lobby.admittable_formats());
    let row = chips(commands, kit);
    for (at, (decks, on)) in choices.iter().enumerate() {
        let chip = choice(commands, kit, &decks.label(lang), *on, PlayPress::Decks(at));
        orders::item(commands, chip, &orders::CREATE, "decks", at);
        commands.entity(row).add_child(chip);
    }
    let mut lit = choices.iter().filter(|(_, on)| *on);
    let about = match (lit.next(), lit.next()) {
        (Some((decks, _)), None) => decks.about(lang),
        _ => "",
    };
    let said = line(commands, kit, about, tokens::MUTED);
    let mut head = asked(
        commands,
        kit,
        Phrase::AskDecks,
        create_assist::marked(state, Filled::Template),
    );
    if draft.kind != Kind::Giant {
        // Two-Headed Giant says itself what its decks are.
        let more = end_link(
            commands,
            kit,
            Phrase::DecksMore.text(lang),
            Press::Room(crate::lobby::room::RoomPress::OpenLists),
        );
        at_the_end(commands, more);
        orders::stop(commands, more, &orders::CREATE, "decks-more");
        head.push(more);
    }
    question(commands, kit, &head, &[row, said])
}

/// The five land colours in their font's shapes, `side` units each.
pub(super) fn lands(commands: &mut Commands, kit: Kit, side: f32) -> Entity {
    pips(commands, kit, &['W', 'U', 'B', 'R', 'G'], side)
}

fn pips(commands: &mut Commands, kit: Kit, letters: &[char], side: f32) -> Entity {
    let row = commands
        .spawn((
            Node {
                column_gap: kit.m.px(side * 0.2),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for &letter in letters {
        let pip = land(commands, kit, letter, side);
        commands.entity(row).add_child(pip);
    }
    row
}

fn land(commands: &mut Commands, kit: Kit, letter: char, side: f32) -> Entity {
    let (ground, ink) = surfaces::identity_colours(letter);
    let side = kit.m.scaled(side);
    let mark = crate::manaui::spawn_mark_on(commands, kit.fonts, letter, side, ink);
    commands
        .spawn((
            Node {
                width: px_fixed(side),
                height: px_fixed(side),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(ground),
            Pickable::IGNORE,
        ))
        .add_child(mark)
        .id()
}

/// A mode's picture, muted while the mode is off, `wide` units of it.
fn mode_picture(commands: &mut Commands, kit: Kit, mode: TableMode, on: bool, wide: f32) -> Entity {
    let rounded = BorderRadius {
        top_left: px_fixed(tokens::RADIUS_CONTROL).into(),
        bottom_left: px_fixed(tokens::RADIUS_CONTROL).into(),
        ..BorderRadius::ZERO
    };
    let picture = commands
        .spawn((
            Node {
                width: kit.m.px(wide),
                height: percent(100),
                min_height: kit.m.px(71.),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: kit.m.px(4.),
                border_radius: rounded,
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    match mode {
        TableMode::Planechase => {
            let tint = if on {
                Color::WHITE
            } else {
                Color::srgba(0.62, 0.62, 0.62, 0.62)
            };
            let part = if wide < 60. {
                seats::TREE
            } else {
                seats::GLADE
            };
            seats::picture(commands, picture, seats::PLANE, tint, Some(part));
            return picture;
        }
        TableMode::FiveLands => {
            let rows: (&[&[char]], f32) = if wide < 60. {
                (&[&['W', 'U'], &['B'], &['R', 'G']], 15.)
            } else {
                (&[&['W', 'U', 'B'], &['R', 'G']], 22.)
            };
            for letters in rows.0 {
                let row = pips(commands, kit, letters, rows.1);
                commands.entity(picture).add_child(row);
            }
            commands
                .entity(picture)
                .insert(BackgroundColor(marks::LANDS));
        }
        TableMode::SameDeck => {
            let copies = marks::copies(commands, kit, if wide < 60. { 34. } else { 46. });
            commands
                .entity(picture)
                .insert(BackgroundColor(marks::COPIES))
                .add_child(copies);
        }
    }
    if !on {
        let veil = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    border_radius: rounded,
                    ..default()
                },
                BackgroundColor(tokens::OPAQUE.with_alpha(0.52)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(picture).add_child(veil);
    }
    picture
}

/// What is added: a card with a switch for every mode the gateway plays.
/// `None` where it plays none, for a question without an answer is no
/// question.
pub(super) fn modes(
    commands: &mut Commands,
    kit: Kit,
    state: &LobbyState,
    draft: &TableDraft,
) -> Option<Entity> {
    let hosts = state.lobby.hosts();
    let offered: Vec<&ModeRow> = MODES.iter().filter(|row| hosts.adds(row.mode)).collect();
    if offered.is_empty() {
        return None;
    }
    let phone = on_a_phone(kit);
    // Three stand beside each other with a slim picture.
    let columns = if stacked(kit) {
        1
    } else {
        offered.len().clamp(2, 3)
    };
    let slim = columns > 2 && !phone;
    let cards = if phone {
        strip::strip(commands, kit, "modes")
    } else {
        grid(commands, kit, columns, if slim { 8. } else { 12. })
    };
    for (at, row) in offered.into_iter().enumerate() {
        let card = mode_card(commands, kit, row, draft, if slim { 44. } else { 88. });
        if phone {
            in_a_strip(commands, card, kit.m.px(316.), false);
        }
        orders::item(commands, card, &orders::CREATE, "modes", at);
        commands.entity(cards).add_child(card);
    }
    let head = asked(
        commands,
        kit,
        Phrase::AskModes,
        create_assist::marked(state, Filled::Template),
    );
    Some(question(commands, kit, &head, &[cards]))
}

/// A mode: its picture, `wide` units of it, its name with the switch beside
/// it, and under both what it does.
fn mode_card(
    commands: &mut Commands,
    kit: Kit,
    row: &ModeRow,
    draft: &TableDraft,
    wide: f32,
) -> Entity {
    let lang = kit.lang();
    let why = draft.refused(lang, row.mode);
    let on = draft.adds(row.mode);
    let card = commands
        .spawn(face(
            kit,
            on,
            Node {
                width: percent(100),
                min_height: kit.m.px(71.),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(10.),
                padding: UiRect::right(kit.m.px(8.)),
                ..default()
            },
        ))
        .id();
    let picture = mode_picture(commands, kit, row.mode, on, wide);
    let about = match (&why, on, row.playing) {
        (Some(why), ..) => why,
        (None, true, Some(playing)) => playing.text(lang),
        _ => row.about.text(lang),
    };
    let name = named(
        commands,
        kit,
        kit.m.text * 0.95,
        (row.name.text(lang), None),
        match (&why, on) {
            (Some(_), _) => tokens::MUTED,
            (None, true) => tokens::GOLD,
            (None, false) => tokens::INK,
        },
        Justify::Left,
    );
    let about = explained(commands, kit, about, Justify::Left);
    // The switch shows how the card stands; the card is what is pressed. The
    // room for a finger round it does not push the name's line apart. Where
    // the type refuses the mode there is nothing to switch.
    let switch = why.is_none().then(|| {
        let switch = controls::toggle(commands, kit, on, ());
        commands
            .entity(switch)
            .entry::<Node>()
            .and_modify(|mut n| n.margin = UiRect::vertical(px_fixed(-10.)));
        commands
            .entity(switch)
            .remove::<(Role, bevy::picking::hover::PickingInteraction)>()
            .insert(Pickable::IGNORE);
        switch
    });
    let head = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(name)
        .id();
    if let Some(switch) = switch {
        commands.entity(head).add_child(switch);
    }
    let words = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(2.),
                flex_grow: 1.,
                flex_basis: px(0),
                min_width: px(0),
                padding: UiRect::vertical(kit.m.px(4.)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[head, about])
        .id();
    commands.entity(card).add_children(&[picture, words]);
    let press = if why.is_none() {
        Press::Play(PlayPress::Mode(row.mode))
    } else {
        Press::Shared(SharedPress::PickerNothing)
    };
    let hit = controls::hit(commands, kit, card, press);
    fills(commands, hit);
    hit
}
