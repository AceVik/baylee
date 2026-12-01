use super::{
    Action, Book, Screen, api,
    draw::{ORDER, action_row, label, pages, tile_action},
};
use crate::shellkit::{
    controls::{self, Kit, Live, Weight},
    focus::Stop,
    px_fixed, surfaces, tokens,
};
use api::puzzle::{Goal, Keyword, Move, Phase, Side, Spell, Target};
use baylee_client_core::{Lang, Phrase};
use bevy::prelude::*;

pub(super) fn act(book: &mut Book, action: Action) {
    let Screen::Door(door) = book.screen else {
        return;
    };
    let year = book.year();
    let concerns_door = |r: &api::Request| match r {
        api::Request::Puzzle { door: d, .. }
        | api::Request::Claim { door: d, .. }
        | api::Request::Hint { door: d, .. }
        | api::Request::Submit { door: d, .. } => *d == door,
        _ => false,
    };
    if book
        .pending
        .as_ref()
        .is_some_and(|p| concerns_door(&p.request))
        || book.work.iter().any(concerns_door)
    {
        return;
    }
    if matches!(action, Action::Claim)
        && book
            .door(door)
            .is_some_and(|d| matches!(d.state, api::DoorState::Solved | api::DoorState::Claimed))
    {
        book.push(api::Request::Claim { year, door });
        return;
    }
    let Some(p) = book.puzzle.as_mut().filter(|p| p.door == door) else {
        return;
    };
    match action {
        Action::Choose(m)
            if p.submitted.is_none()
                && p.puzzle
                    .choices(&p.line)
                    .is_ok_and(|choices| choices.contains(&m)) =>
        {
            p.line.0.push(m);
            book.inventory_page = 0;
        }
        Action::Reset => {
            p.line.0.clear();
            p.submitted = None;
            book.inventory_page = 0;
        }
        Action::Hint(number)
            if matches!(number, 1 | 2) && p.hints[usize::from(number - 1)].is_none() =>
        {
            book.push(api::Request::Hint { year, door, number });
        }
        Action::Submit
            if p.submitted.is_none()
                && p.puzzle
                    .position(&p.line)
                    .is_ok_and(|pos| pos.result.is_some()) =>
        {
            let line = p.line.clone();
            book.push(api::Request::Submit { year, door, line });
        }
        _ => {}
    }
}
fn spell(s: Spell) -> (Phrase, Phrase) {
    match s {
        Spell::Might => (Phrase::AdventMight, Phrase::AdventMightRule),
        Spell::Spark => (Phrase::AdventSpark, Phrase::AdventSparkRule),
        Spell::Bolt => (Phrase::AdventBolt, Phrase::AdventBoltRule),
        Spell::Frost => (Phrase::AdventFrost, Phrase::AdventFrostRule),
        Spell::Wings => (Phrase::AdventWings, Phrase::AdventWingsRule),
        Spell::Edge => (Phrase::AdventEdge, Phrase::AdventEdgeRule),
        Spell::Rally => (Phrase::AdventRally, Phrase::AdventRallyRule),
        Spell::Mend => (Phrase::AdventMend, Phrase::AdventMendRule),
    }
}
fn word(k: Keyword) -> Phrase {
    match k {
        Keyword::Flying => Phrase::AdventFlying,
        Keyword::Reach => Phrase::AdventReach,
        Keyword::FirstStrike => Phrase::AdventFirstStrike,
        Keyword::Deathtouch => Phrase::AdventDeathtouch,
        Keyword::Trample => Phrase::AdventTrample,
        Keyword::Lifelink => Phrase::AdventLifelink,
        Keyword::Vigilance => Phrase::AdventVigilance,
    }
}
fn side(s: Side) -> Phrase {
    if s == Side::You {
        Phrase::AdventYou
    } else {
        Phrase::AdventOpponent
    }
}
fn slot(n: u8) -> char {
    char::from(b'A' + n.min(2))
}
fn selected(mask: u8) -> String {
    (0..3)
        .filter(|&i| (mask & (1 << i)) != 0)
        .map(|i| slot(i).to_string())
        .collect::<Vec<_>>()
        .join(" + ")
}
fn pairs(assignments: [Option<u8>; 3]) -> String {
    assignments
        .iter()
        .enumerate()
        .filter_map(|(i, a)| Some(format!("{} → {}", slot(i as u8), slot((*a)?))))
        .collect::<Vec<_>>()
        .join(" · ")
}
fn move_name(m: Move, lang: Lang) -> String {
    match m {
        Move::Pass => Phrase::AdventPass.text(lang).to_owned(),
        Move::Cast { spell: s, target } => {
            let name = spell(s).0.text(lang);
            match target {
                None => name.to_owned(),
                Some(Target::Player(s)) => format!("{name} → {}", side(s).text(lang)),
                Some(Target::Unit { side: s, slot: i }) => {
                    format!("{name} → {} {}", side(s).text(lang), slot(i))
                }
            }
        }
        Move::Attack { attackers: 0 } => Phrase::AdventNoAttack.text(lang).to_owned(),
        Move::Attack { attackers } => Phrase::AdventAttackWith.fill(lang, &[&selected(attackers)]),
        Move::Block { assignments } if assignments == [None; 3] => {
            Phrase::AdventNoBlocks.text(lang).to_owned()
        }
        Move::Block { assignments } => pairs(assignments),
    }
}
fn plan(phase: Phase, lang: Lang) -> String {
    match phase {
        Phase::Cast => Phrase::AdventCast.text(lang).to_owned(),
        Phase::Attack {
            guards: [None, None, None],
        } => Phrase::AdventUnguarded.text(lang).to_owned(),
        Phase::Attack { guards } => Phrase::AdventGuards.fill(lang, &[&pairs(guards)]),
        Phase::Block { attackers } => Phrase::AdventAttackers.fill(lang, &[&selected(attackers)]),
    }
}

fn wrapped_icon_line(
    cmd: &mut Commands,
    kit: Kit,
    glyph: char,
    text: &str,
    size: f32,
    icon_color: Color,
    text_color: Color,
) -> Entity {
    let row = cmd
        .spawn((
            Node {
                width: percent(100),
                column_gap: kit.m.px(6.),
                align_items: AlignItems::FlexStart,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let mark = cmd
        .spawn((
            Text::new(glyph.to_string()),
            crate::hud::icon_tf(kit.fonts, size * 0.85),
            TextColor(icon_color),
            Node {
                flex_shrink: 0.0,
                margin: UiRect::top(kit.m.px(2.)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let words = cmd
        .spawn((
            Text::new(text),
            crate::hud::tf(kit.fonts, surfaces::whole_pixels(size)),
            TextColor(text_color),
            Node {
                flex_grow: 1.0,
                flex_shrink: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                ..default()
            },
            bevy::ui::LayoutConfig {
                use_rounding: false,
            },
            Pickable::IGNORE,
        ))
        .id();
    cmd.entity(row).add_children(&[mark, words]);
    row
}

fn prose_line(cmd: &mut Commands, parent: Entity, kit: Kit, text: &str, size: f32, color: Color) {
    let e = cmd
        .spawn((
            Text::new(text),
            crate::hud::tf(kit.fonts, surfaces::whole_pixels(size)),
            TextColor(color),
            Node {
                width: percent(100),
                ..default()
            },
            bevy::ui::LayoutConfig {
                use_rounding: false,
            },
            Pickable::IGNORE,
        ))
        .id();
    cmd.entity(parent).add_child(e);
}

fn door_badge(cmd: &mut Commands, kit: Kit, door: u8) -> Entity {
    let badge = crate::lobby::parts::badge_with(
        cmd,
        kit,
        crate::lobby::parts::STAR,
        &Phrase::AdventDoor.fill(kit.lang(), &[&door.to_string()]),
        tokens::GOLD,
    );
    cmd.entity(badge).entry::<Node>().and_modify(|mut n| {
        n.align_self = AlignSelf::FlexStart;
    });
    badge
}

fn back_to_calendar(cmd: &mut Commands, kit: Kit) -> Entity {
    controls::button_compact(
        cmd,
        kit,
        Some(crate::hud::glyph::ARROW_LEFT),
        Phrase::AdventDoors.text(kit.lang()),
        Weight::Ghost,
        Live::Yes,
        (Action::Calendar, Stop::item(ORDER.name, "calendar", 1)),
    )
}

fn solved_card(cmd: &mut Commands, parent: Entity, kit: Kit, b: &Book, door: u8) {
    let lang = kit.lang();
    let card = cmd
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: kit.m.px(10.),
                padding: UiRect::all(kit.m.px(14.)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.38)),
            BorderColor::all(tokens::GOLD.with_alpha(0.42)),
            Pickable::IGNORE,
        ))
        .id();
    cmd.entity(parent).add_child(card);
    let head_row = cmd
        .spawn((
            Node {
                width: percent(100),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                column_gap: kit.m.px(8.),
                row_gap: kit.m.px(4.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let badge = door_badge(cmd, kit, door);
    cmd.entity(head_row).add_child(badge);
    if b.released() {
        let back = back_to_calendar(cmd, kit);
        cmd.entity(head_row).add_child(back);
    }
    cmd.entity(card).add_child(head_row);
    if b.puzzle
        .as_ref()
        .is_some_and(|p| p.door == door && p.submitted == Some(true))
        || b.door(door)
            .is_some_and(|d| d.state == api::DoorState::Solved)
    {
        label(cmd, card, kit, Phrase::AdventWon.text(lang), tokens::INK);
    }
    let actions = action_row(cmd, card, kit);
    tile_action(
        cmd,
        actions,
        kit,
        Phrase::AdventReveal.text(lang),
        Action::Claim,
        "claim",
        0,
    );
}

fn puzzle_header(
    cmd: &mut Commands,
    parent: Entity,
    kit: Kit,
    b: &Book,
    door: u8,
    goal_kind: Goal,
) {
    let lang = kit.lang();
    // Put the gold door badge, goal statement, and quick Back-to-Calendar button on one compact row.
    let top = cmd
        .spawn((
            Node {
                width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(10.),
                row_gap: kit.m.px(6.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let badge = door_badge(cmd, kit, door);
    let goal = cmd
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: kit.m.px(200.),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let goal_icon = cmd
        .spawn((
            Text::new(crate::hud::glyph::BULLSEYE.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.text * 0.90),
            TextColor(tokens::GOLD),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let goal_text = cmd
        .spawn((
            Text::new(
                match goal_kind {
                    Goal::Survive => Phrase::AdventSurvive,
                    Goal::Defeat => Phrase::AdventDefeat,
                }
                .text(lang),
            ),
            crate::hud::tf_bold(kit.fonts, surfaces::whole_pixels(kit.m.text)),
            TextColor(tokens::INK),
            Node {
                flex_grow: 1.0,
                flex_shrink: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                ..default()
            },
            bevy::ui::LayoutConfig {
                use_rounding: false,
            },
            Pickable::IGNORE,
        ))
        .id();
    cmd.entity(goal).add_children(&[goal_icon, goal_text]);
    cmd.entity(top).add_children(&[badge, goal]);
    if b.released() {
        let back = back_to_calendar(cmd, kit);
        cmd.entity(top).add_child(back);
    }
    cmd.entity(parent).add_child(top);
}

pub(super) fn draw(cmd: &mut Commands, parent: Entity, kit: Kit, b: &Book, door: u8) {
    let lang = kit.lang();
    match b.door(door).map(|d| d.state) {
        Some(api::DoorState::Solved | api::DoorState::Claimed) => {
            solved_card(cmd, parent, kit, b, door);
            return;
        }
        Some(api::DoorState::Open) => {}
        _ => {
            let badge = door_badge(cmd, kit, door);
            cmd.entity(parent).add_child(badge);
            label(
                cmd,
                parent,
                kit,
                Phrase::AdventLocked.text(lang),
                tokens::MUTED,
            );
            return;
        }
    }
    let Some(challenge) = b.puzzle.as_ref().filter(|p| p.door == door) else {
        let head_row = cmd
            .spawn((
                Node {
                    width: percent(100),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(8.),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let badge = door_badge(cmd, kit, door);
        cmd.entity(head_row).add_child(badge);
        if b.released() {
            let back = back_to_calendar(cmd, kit);
            cmd.entity(head_row).add_child(back);
        }
        cmd.entity(parent).add_child(head_row);
        label(
            cmd,
            parent,
            kit,
            Phrase::AdventLoading.text(lang),
            tokens::MUTED,
        );
        return;
    };
    let Ok(pos) = challenge.puzzle.position(&challenge.line) else {
        return;
    };
    puzzle_header(cmd, parent, kit, b, door, challenge.puzzle.goal);
    battlefield(cmd, parent, kit, &pos.board);
    timeline(cmd, parent, kit, &challenge.puzzle, pos.step);
    decisions(cmd, parent, kit, challenge, &pos, b.inventory_page);
    utilities(cmd, parent, kit, challenge);
}

fn battlefield(cmd: &mut Commands, parent: Entity, kit: Kit, board: &api::puzzle::Board) {
    let lang = kit.lang();
    let row = cmd
        .spawn((
            Node {
                width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                column_gap: kit.m.px(10.),
                row_gap: kit.m.px(8.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    cmd.entity(parent).add_child(row);
    for (s, side_id) in [Side::You, Side::Opponent].into_iter().enumerate() {
        let col = surfaces::panel(cmd, kit, Val::Auto);
        cmd.entity(col)
            .entry::<Node>()
            .and_modify(move |mut panel| {
                panel.flex_grow = 1.;
                panel.flex_basis = px_fixed(0.0);
                panel.min_width = kit.m.px(210.);
                panel.row_gap = kit.m.px(5.);
                panel.padding = UiRect::axes(kit.m.px(12.), kit.m.px(9.));
            });
        cmd.entity(row).add_child(col);
        let head = Phrase::AdventLife.fill(
            lang,
            &[side(side_id).text(lang), &board.life[s].to_string()],
        );
        // Each side's life behind a heart, as the table's plates say it.
        let life = crate::lobby::parts::marked_line(
            cmd,
            kit,
            crate::hud::glyph::HEART,
            &head,
            kit.m.text,
            if side_id == Side::You {
                tokens::ACCENT
            } else {
                tokens::DANGER
            },
        );
        cmd.entity(col).add_child(life);
        for (i, piece) in board.units[s].iter().enumerate().filter(|(_, c)| c.alive) {
            let mut words = vec![format!(
                "{}  {}/{}",
                slot(i as u8),
                piece.power,
                piece.toughness
            )];
            words.extend(
                piece
                    .keywords
                    .iter()
                    .map(|&k| word(k).text(lang).to_owned()),
            );
            if piece.tapped {
                words.push(Phrase::AdventTapped.text(lang).to_owned());
            }
            if piece.damage > 0 {
                words.push(Phrase::AdventDamage.fill(lang, &[&piece.damage.to_string()]));
            }
            let unit = wrapped_icon_line(
                cmd,
                kit,
                crate::hud::glyph::SHIELD,
                &words.join(" · "),
                kit.m.small,
                tokens::INK,
                tokens::INK,
            );
            cmd.entity(col).add_child(unit);
        }
    }
    hand_spells(cmd, parent, kit, &board.hand);
}

fn hand_spells(cmd: &mut Commands, parent: Entity, kit: Kit, hand: &[Spell]) {
    if hand.is_empty() {
        return;
    }
    let lang = kit.lang();
    let hand_box = cmd
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(4.),
                padding: UiRect::axes(kit.m.px(12.), kit.m.px(8.)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.30)),
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .id();
    cmd.entity(parent).add_child(hand_box);
    let mut seen = Vec::new();
    for &s in hand {
        if seen.contains(&s) {
            continue;
        }
        seen.push(s);
        let (name, rule) = spell(s);
        prose_line(
            cmd,
            hand_box,
            kit,
            &format!(
                "{} ×{} · {} {} · {}",
                name.text(lang),
                hand.iter().filter(|&&v| v == s).count(),
                s.cost(),
                Phrase::AdventMana.text(lang),
                rule.text(lang)
            ),
            kit.m.small,
            tokens::MUTED,
        );
    }
}

fn timeline(
    cmd: &mut Commands,
    parent: Entity,
    kit: Kit,
    puzzle: &api::puzzle::Puzzle,
    step: usize,
) {
    let lang = kit.lang();
    let step_info = puzzle
        .steps
        .iter()
        .skip(step)
        .enumerate()
        .map(|(offset, s)| {
            let mut words = vec![format!("{}. {}", step + offset + 1, plan(s.phase, lang))];
            if let Some(turn) = s.new_turn {
                words.push(format!(
                    "{} · {} {}",
                    side(turn.active).text(lang),
                    turn.mana,
                    Phrase::AdventMana.text(lang)
                ));
            }
            if let Some(card) = s.draw {
                words.push(Phrase::AdventDraw.fill(lang, &[spell(card).0.text(lang)]));
            }
            words.join(" · ")
        })
        .collect::<Vec<_>>();
    if step_info.is_empty() {
        return;
    }
    let strip = cmd
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(3.),
                padding: UiRect::axes(kit.m.px(12.), kit.m.px(7.)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(tokens::PANEL.with_alpha(0.55)),
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .id();
    cmd.entity(parent).add_child(strip);
    for (idx, line) in step_info.iter().enumerate() {
        let color = if idx == 0 { tokens::INK } else { tokens::MUTED };
        prose_line(cmd, strip, kit, line, kit.m.small, color);
    }
}

fn decisions(
    cmd: &mut Commands,
    parent: Entity,
    kit: Kit,
    challenge: &super::Challenge,
    pos: &api::puzzle::Position,
    current_page: usize,
) {
    let lang = kit.lang();
    if pos.result.is_some() {
        if challenge.submitted == Some(false) {
            let notice = cmd
                .spawn((
                    Node {
                        width: percent(100),
                        padding: UiRect::axes(kit.m.px(12.), kit.m.px(8.)),
                        border: UiRect::all(px_fixed(1.0)),
                        border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                        ..default()
                    },
                    BackgroundColor(tokens::DANGER.with_alpha(0.14)),
                    BorderColor::all(tokens::DANGER.with_alpha(0.45)),
                    Pickable::IGNORE,
                ))
                .id();
            cmd.entity(parent).add_child(notice);
            label(cmd, notice, kit, Phrase::AdventLost.text(lang), tokens::INK);
        } else {
            let actions = action_row(cmd, parent, kit);
            tile_action(
                cmd,
                actions,
                kit,
                Phrase::AdventSubmit.text(lang),
                Action::Submit,
                "submit",
                0,
            );
        }
    } else if let Ok(choices) = challenge.puzzle.choices(&challenge.line) {
        let prompt = cmd
            .spawn((
                Text::new(Phrase::AdventChoose.fill(lang, &[&pos.board.mana.to_string()])),
                crate::hud::tf_bold(kit.fonts, surfaces::whole_pixels(kit.m.text)),
                TextColor(tokens::GOLD),
                Node {
                    max_width: percent(100),
                    ..default()
                },
                bevy::ui::LayoutConfig {
                    use_rounding: false,
                },
                Pickable::IGNORE,
            ))
            .id();
        cmd.entity(parent).add_child(prompt);
        let page = current_page.min(choices.len().saturating_sub(1) / 8);
        let choices_row = cmd
            .spawn((
                Node {
                    width: percent(100),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: kit.m.px(6.),
                    row_gap: kit.m.px(6.),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        cmd.entity(parent).add_child(choices_row);
        for (i, &m) in choices.iter().skip(8 * page).take(8).enumerate() {
            tile_action(
                cmd,
                choices_row,
                kit,
                &move_name(m, lang),
                Action::Choose(m),
                "move",
                i as u8,
            );
        }
        pages(cmd, parent, kit, page, choices.len().div_ceil(8));
    }
}

fn utilities(cmd: &mut Commands, parent: Entity, kit: Kit, challenge: &super::Challenge) {
    let lang = kit.lang();
    let has_buttons = challenge.hints.iter().any(Option::is_none) || !challenge.line.0.is_empty();
    if has_buttons {
        let utility = cmd
            .spawn((
                Node {
                    width: percent(100),
                    flex_wrap: FlexWrap::Wrap,
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(8.),
                    row_gap: kit.m.px(6.),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        cmd.entity(parent).add_child(utility);
        for n in 1..=2 {
            if challenge.hints[usize::from(n - 1)].is_none() {
                tile_action(
                    cmd,
                    utility,
                    kit,
                    &Phrase::AdventHint.fill(lang, &[&n.to_string()]),
                    Action::Hint(n),
                    "hint",
                    n,
                );
            }
        }
        if !challenge.line.0.is_empty() {
            tile_action(
                cmd,
                utility,
                kit,
                Phrase::AdventReset.text(lang),
                Action::Reset,
                "reset",
                0,
            );
        }
    }
    let revealed: Vec<&str> = challenge
        .hints
        .iter()
        .flatten()
        .map(|t| {
            if lang == Lang::De {
                t.de.as_str()
            } else {
                t.en.as_str()
            }
        })
        .collect();
    if !revealed.is_empty() {
        let box_node = cmd
            .spawn((
                Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Column,
                    row_gap: kit.m.px(5.),
                    padding: UiRect::axes(kit.m.px(12.), kit.m.px(8.)),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                    ..default()
                },
                BackgroundColor(tokens::GOLD.with_alpha(0.08)),
                BorderColor::all(tokens::GOLD.with_alpha(0.35)),
                Pickable::IGNORE,
            ))
            .id();
        cmd.entity(parent).add_child(box_node);
        for text in revealed {
            let hint = wrapped_icon_line(
                cmd,
                kit,
                '\u{f0eb}',
                text,
                kit.m.small,
                tokens::GOLD,
                tokens::GOLD,
            );
            cmd.entity(box_node).add_child(hint);
        }
    }
}
