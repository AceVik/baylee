//! One trigger, or several that stand together: its place on the rail, the
//! card, and what it leads to.

#[allow(clippy::wildcard_imports)] // the sheet's own vocabulary
use super::*;
use crate::hud::{CardLens, LogLink};
use baylee_client_core::triggerorder::sheet;
use baylee_view::{OrderedTrigger, StackItem};

/// Room over and under a card row.
pub(super) const AIR: f32 = 3.0;

/// How much of a row the game never comes to is still seen.
const SPENT: f32 = 0.45;

/// Shown only while its row is pointed at, or where the keyboard is on it:
/// what every row could say, said once.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct TriggerHand {
    row: Entity,
    /// The keyboard is on the row.
    stays: bool,
}

/// Shows a row's hands while it is pointed at.
pub fn show_the_hands(
    rows: Query<&bevy::picking::hover::Hovered, With<TriggerRow>>,
    mut hands: Query<(&TriggerHand, &mut Visibility)>,
) {
    for (hand, mut shown) in &mut hands {
        let over = rows.get(hand.row).is_ok_and(|over| over.0);
        let want = if hand.stays || over {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *shown != want {
            *shown = want;
        }
    }
}

/// The trigger's card by the name the player reads.
pub(super) fn name_of(drawn: &Drawn<'_>, trigger: &OrderedTrigger) -> String {
    let text = sheet::card_of(trigger, drawn.grid.view)
        .and_then(|card| drawn.faces.texts.face(card.index, card.face));
    baylee_client_core::card_face::shown_name(&trigger.name, text.as_ref()).to_string()
}

/// The words of a row's trigger, in the player's language.
fn sentence(trigger: &OrderedTrigger, faces: &FaceCtx<'_>) -> Option<String> {
    let StackItem::Ability {
        text,
        rules,
        ability,
        token,
        ..
    } = trigger.item
    else {
        return None;
    };
    let blocks = crate::hud::stack::sentence::ability_sentence(text, rules, ability, token, faces)?;
    let words: Vec<&str> = blocks
        .iter()
        .map(baylee_client_core::card_face::TextBlock::text)
        .collect();
    Some(words.join(" "))
}

/// What the row's event was about, as far as this seat may read it.
fn about(drawn: &Drawn<'_>, trigger: &OrderedTrigger, state: Standing) -> String {
    let view = drawn.grid.view;
    let player = trigger
        .about_player
        .filter(|_| state.players)
        .and_then(|seat| {
            if seat == view.seat {
                return Some(Phrase::You.text(drawn.lang).to_owned());
            }
            drawn
                .grid
                .statics
                .seats
                .iter()
                .find(|identity| identity.player == seat)
                .map(|identity| identity.display_name.clone())
        });
    // Copies stand for several events: one object's name would be one of them.
    let object = trigger
        .about_name
        .as_ref()
        .filter(|_| state.objects && state.copies == 1);
    // In the player's language where the object can still be looked up.
    let object = object.map(|name| {
        trigger
            .about_object
            .and_then(|id| view.object(id))
            .map_or_else(
                || name.clone(),
                |object| crate::face::name_in(object, view, drawn.faces.texts, drawn.lang),
            )
    });
    match (object, player) {
        (Some(name), Some(player)) => format!("{name} \u{b7} {player}"),
        (Some(name), None) => name,
        (None, Some(player)) => player,
        (None, None) => String::new(),
    }
}

#[allow(clippy::too_many_arguments)] // the rows and the stores
pub(super) fn spawn_rows(
    commands: &mut Commands,
    list: Entity,
    drawn: &Drawn<'_>,
    runs: &[Vec<ObjectId>],
    outlook: &outlook::Outlook,
    look: Look,
    textures: &mut CardTextures,
    assets: &AssetServer,
    cards: &mut Option<&mut UiCards<'_>>,
) {
    let waiting = &drawn.grid.view.trigger_order;
    // "About you" on every row says nothing the question did not, and nor
    // does the one creature all of them are about.
    let differ = |same: fn(&OrderedTrigger, &OrderedTrigger) -> bool| {
        waiting.windows(2).any(|t| !same(&t[0], &t[1]))
    };
    let players = differ(|a, b| a.about_player == b.about_player);
    let objects = differ(|a, b| (a.about_object, &a.about_name) == (b.about_object, &b.about_name));
    for (place, run) in runs.iter().enumerate() {
        let handle = run.first();
        let row = drawn.rows.iter().find(|row| Some(&row.id) == handle);
        let trigger = waiting.iter().find(|t| Some(&t.handle) == handle);
        if let (Some(row), Some(trigger)) = (row, trigger) {
            let members = || drawn.rows.iter().filter(|r| run.contains(&r.id));
            let state = Standing {
                place,
                of: runs.len(),
                copies: run.len(),
                held: members().any(|r| r.standing.selected),
                carried: handle.is_some_and(|h| drawn.sheet.desk.carried.contains(h)),
                focused: members().any(|r| r.standing.focused),
                players,
                objects,
                fatal: outlook.ends_me(drawn, place),
                never: outlook.never(place),
            };
            let slot = spawn_row(commands, drawn, look, row, trigger, state);
            let picture =
                spawn_picture(commands, drawn, look, row, trigger, textures, assets, cards);
            let plate = spawn_plate(commands, drawn, look, trigger, state, (slot, picture));
            commands.entity(slot).add_child(plate);
            if outlook.speaks {
                let step = outlook::spawn_step(commands, drawn, look, outlook, place);
                commands.entity(slot).add_child(step);
            }
            if state.never {
                // What may still resolve is dimmed half as much.
                let left = if drawn.sheet.is_certain() {
                    SPENT
                } else {
                    f32::midpoint(SPENT, 1.0)
                };
                spawn_spent(commands, slot, look, left);
            }
            commands.entity(list).add_child(slot);
        }
    }
}

/// Dims the row and its place to what is `left` of them, and leaves what is
/// said beside it alone.
fn spawn_spent(commands: &mut Commands, slot: Entity, look: Look, left: f32) {
    let spent = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: look.px(SIDE + look.outlook + GAP),
                top: px(0),
                bottom: px(0),
                ..default()
            },
            BackgroundColor(palette::DOCK_GROUND.with_alpha(1.0 - left)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(slot).add_child(spent);
}

/// How a row stands among the others.
#[allow(clippy::struct_excessive_bools)] // each is a look of its own
#[derive(Clone, Copy)]
struct Standing {
    place: usize,
    of: usize,
    copies: usize,
    held: bool,
    /// In the player's hand, over the others.
    carried: bool,
    focused: bool,
    /// The rows are about different players, and about different objects.
    players: bool,
    objects: bool,
    /// The asking player is out once it has resolved.
    fatal: bool,
    /// The game is over before it resolves.
    never: bool,
}

/// The row itself, with its place on the rail.
#[allow(clippy::too_many_lines)] // one row, read left to right
fn spawn_row(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    row: &BrowseRow,
    trigger: &OrderedTrigger,
    state: Standing,
) -> Entity {
    // In the hand it hides what it passes over, its figures and its number
    // among them.
    let (ground, warm) = if state.carried {
        (CARRIED, CARRIED)
    } else {
        (Color::NONE, PLATE.with_alpha(0.04))
    };
    let slot = commands
        .spawn((
            TrayCard { object: row.id },
            TriggerRow {
                object: trigger.handle,
            },
            UiButton,
            Node {
                align_items: AlignItems::Center,
                column_gap: look.px(GAP),
                width: percent(100),
                min_height: look.px(if look.touch { look.key() } else { 0.0 }),
                padding: UiRect::axes(look.px(SIDE), look.px(AIR)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(ground),
            Feel::tinting_to(ground, warm),
            ZIndex(0),
        ))
        .observe(drag::pressed)
        .id();
    if state.of > 1 && !look.touch {
        commands
            .entity(slot)
            .insert(crate::shellkit::pointer::Grabbable {
                held: state.carried,
            });
    }
    let rail = commands
        .spawn((
            Node {
                width: look.px(look.rail()),
                align_self: AlignSelf::Stretch,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // The line between the places runs on from row to row.
    let middle = look.rail() / 2.0 - 1.0;
    let last = state.place + 1 == state.of;
    let track = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: look.px(middle),
                width: look.px(2),
                top: if state.place == 0 {
                    percent(50)
                } else {
                    look.px(-AIR)
                },
                bottom: look.px(if last { 4.0 } else { -AIR }),
                ..default()
            },
            BackgroundColor(palette::LOG_GLASS_EDGE),
            Pickable::IGNORE,
        ))
        .id();
    let side = if look.close { 24.0 } else { 28.0 };
    let size = if look.close { 12.5 } else { 14.0 };
    // Where the player falls the place is a skull: nothing below it counts.
    let falls = outlook::feared(drawn, RED);
    let number = if state.fatal {
        mark(commands, drawn.pen(look), '\u{f54c}', size, falls)
    } else {
        say(
            commands,
            drawn.pen(look),
            &(state.place + 1).to_string(),
            (size, Color::WHITE),
            true,
            false,
        )
    };
    let stop = commands
        .spawn((
            Node {
                width: look.px(side),
                height: look.px(side),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(look.px(if state.fatal { 1.5 } else { 1.0 })),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(palette::DOCK_GROUND.with_alpha(1.0)),
            BorderColor::all(if state.fatal { falls } else { SOFT }),
            Pickable::IGNORE,
        ))
        .add_child(number)
        .id();
    if state.fatal {
        let falls = if drawn.sheet.is_certain() {
            Phrase::TriggerForecastFalls
        } else {
            Phrase::TriggerForecastMayFall
        };
        let who = outlook::name_of(drawn, drawn.sheet.table().me);
        commands.entity(stop).insert((
            Hint(falls.fill(drawn.lang, &[&who])),
            Pickable {
                should_block_lower: false,
                is_hoverable: true,
            },
        ));
    }
    commands.entity(rail).add_children(&[track, stop]);
    if last {
        // The rail runs on to what resolves last, and ends in its arrow.
        let tip = mark(commands, drawn.pen(look), '\u{f0d7}', 13.0, SOFT);
        let tip = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    right: px(0),
                    bottom: look.px(-3),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_child(tip)
            .id();
        commands.entity(rail).add_child(tip);
    }
    commands.entity(slot).add_child(rail);
    slot
}

/// The card's picture, which is also the way to its preview.
#[allow(clippy::too_many_arguments)] // a picture and the stores
fn spawn_picture(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    row: &BrowseRow,
    trigger: &OrderedTrigger,
    textures: &mut CardTextures,
    assets: &AssetServer,
    cards: &mut Option<&mut UiCards<'_>>,
) -> Entity {
    let thumb = spawn_thumb(
        commands,
        drawn.lang,
        row,
        drawn.grid.statics,
        textures,
        assets,
        drawn.grid.fonts,
        cards,
        look.picture() * look.zoom,
    );
    // The picture is the link, and not the row: a preview opened from the
    // row would stand over the words the player is reading.
    if crate::itemart::identity::run_art(row.art).is_none()
        && let Some(card) = sheet::card_of(trigger, drawn.grid.view)
    {
        commands.entity(thumb).insert((
            Pickable::default(),
            LogLink {
                card: Some(card),
                token: None,
            },
            CardLens,
        ));
    }
    thumb
}

/// The card row: picture, words, marks, and the ways to move it.
fn spawn_plate(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    trigger: &OrderedTrigger,
    state: Standing,
    (slot, picture): (Entity, Entity),
) -> Entity {
    let pen = drawn.pen(look);
    // The accent rings the one row the keys act on, and nothing else here.
    let edge = if state.held || state.carried || state.focused {
        palette::CANDLE
    } else {
        EDGE
    };
    let plate = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: look.px(0),
                min_width: look.px(0),
                align_items: AlignItems::Center,
                column_gap: look.px(GAP),
                padding: UiRect::axes(look.px(GAP), look.px(if look.close { 4.0 } else { 8.0 })),
                border: UiRect::all(look.px(1.5)),
                border_radius: BorderRadius::all(look.px(PLATE_RADIUS)),
                ..default()
            },
            BackgroundColor(if state.held { KEY_LIT } else { PLATE }),
            BorderColor::all(edge),
            Pickable::IGNORE,
        ))
        .add_child(picture)
        .id();
    if state.carried {
        // It hides what it passes over.
        commands
            .entity(plate)
            .insert((BackgroundColor(LIFTED), lifted_shadow(look)));
    }
    if !look.touch && state.of > 1 {
        let grip = spawn_hold(commands, pen, look, slot, state.held || state.carried);
        commands.entity(plate).add_child(grip);
    }
    let body = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: look.px(0),
                min_width: look.px(0),
                row_gap: look.px(if look.close { 1.0 } else { 4.0 }),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let head = line(commands, look, 8.0, JustifyContent::FlexStart);
    let name = say(
        commands,
        pen,
        &name_of(drawn, trigger),
        (look.name(), palette::DOCK_INK),
        true,
        false,
    );
    commands.entity(head).add_child(name);
    if state.copies > 1 {
        let copies = say(
            commands,
            pen,
            &format!("\u{d7}{}", state.copies),
            (look.name(), Color::WHITE),
            true,
            false,
        );
        commands.entity(head).add_child(copies);
    }
    let about = about(drawn, trigger, state);
    if !about.is_empty() {
        let glyph = mark(commands, pen, '\u{f061}', 9.0, SOFT);
        let about = say(commands, pen, &about, (look.words(), SOFT), false, false);
        commands.entity(head).add_children(&[glyph, about]);
    }
    commands.entity(body).add_child(head);
    if let Some(words) = sentence(trigger, drawn.faces) {
        let words = spawn_words(commands, pen, &words, look.words(), look.dense);
        commands.entity(body).add_child(words);
    }
    commands.entity(plate).add_child(body);
    let marks = spawn_marks(commands, drawn, look, trigger);
    commands.entity(plate).add_child(marks);
    let hands = spawn_hands(commands, drawn, look, trigger, state, slot);
    commands.entity(plate).add_child(hands);
    plate
}

/// The dots at the row's edge that say it can be carried.
fn spawn_hold(
    commands: &mut Commands,
    pen: Pen<'_>,
    look: Look,
    row: Entity,
    stays: bool,
) -> Entity {
    let dots = mark(commands, pen, '\u{f58e}', 9.0, SOFT.with_alpha(0.7));
    commands
        .spawn((
            TriggerHand { row, stays },
            Node {
                position_type: PositionType::Absolute,
                left: look.px(0),
                width: look.px(GAP),
                top: px(0),
                bottom: px(0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .add_child(dots)
        .id()
}

/// The shadow of a row in the player's hand.
fn lifted_shadow(look: Look) -> BoxShadow {
    BoxShadow::new(
        Color::srgba(0.0, 0.0, 0.0, 0.45),
        px(0),
        look.px(6),
        px(0),
        look.px(18),
    )
}

/// The sentence, with what the trigger does standing out from when it does
/// it. A line with mana in it is drawn whole: its marks are nodes of their
/// own.
fn spawn_words(
    commands: &mut Commands,
    pen: Pen<'_>,
    words: &str,
    size: f32,
    dense: bool,
) -> Entity {
    if words.contains('{') {
        return crate::manaui::spawn_rich(
            commands,
            pen.fonts,
            words,
            size * pen.zoom,
            palette::DOCK_INK,
        );
    }
    let (when, does) = split(words);
    // Among many, what each does is what tells them apart; when it does it
    // is the one thing they have in common.
    if dense && !when.is_empty() {
        let does = format!("\u{2026} {}", does.trim_start());
        return say(commands, pen, &does, (size, palette::DOCK_INK), false, true);
    }
    let line = say(commands, pen, when, (size, SOFT), false, true);
    let does = commands
        .spawn((
            TextSpan::new(does.to_owned()),
            tf(pen.fonts, size * pen.zoom),
            TextColor(palette::DOCK_INK),
        ))
        .id();
    commands.entity(line).add_child(does);
    line
}

/// Cuts a trigger's sentence behind its condition: at the first comma that
/// opens no relative clause.
fn split(words: &str) -> (&str, &str) {
    const RELATIVE: [&str; 9] = [
        "die ", "der ", "das ", "den ", "dem ", "deren ", "dessen ", "que ", "qui ",
    ];
    let mut from = 0;
    while let Some(at) = words[from..].find([',', '\u{ff0c}', '\u{3001}']) {
        let comma = from + at;
        let after = comma + words[comma..].chars().next().map_or(1, char::len_utf8);
        let rest = words[after..].trim_start();
        // A sentence whose first comma stands in what it does has no
        // condition to set apart.
        if words[..comma].contains('.') {
            return ("", words);
        }
        if !RELATIVE.iter().any(|word| rest.starts_with(word)) && !rest.is_empty() {
            return words.split_at(after);
        }
        from = after;
    }
    ("", words)
}

/// The marks a row may carry, each with its tooltip.
fn spawn_marks(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    trigger: &OrderedTrigger,
) -> Entity {
    let marks = line(commands, look, 4.0, JustifyContent::FlexEnd);
    commands
        .entity(marks)
        .entry::<Node>()
        .and_modify(move |mut node| node.flex_shrink = 0.0);
    for (is, glyph, phrase) in [
        (
            drawn.sheet.is_remembered(trigger.handle),
            '\u{f02e}',
            Phrase::TriggerOrderMark,
        ),
        (
            sheet::is_optional(trigger, drawn.grid.view),
            '\u{f059}',
            Phrase::TriggerOrderOptional,
        ),
        (
            trigger.asks_targets,
            '\u{f140}',
            Phrase::TriggerOrderChooseTarget,
        ),
        (trigger.modal, '\u{f126}', Phrase::TriggerOrderChooseMode),
    ] {
        if !is {
            continue;
        }
        let glyph = mark(commands, drawn.pen(look), glyph, 11.0, SOFT);
        let chip = commands
            .spawn((
                Node {
                    width: look.px(22),
                    height: look.px(22),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(look.px(1)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BorderColor::all(SOFT.with_alpha(0.55)),
                Hint(phrase.text(drawn.lang).to_owned()),
                Pickable {
                    should_block_lower: false,
                    is_hoverable: true,
                },
            ))
            .add_child(glyph)
            .id();
        commands.entity(marks).add_child(chip);
    }
    marks
}

/// What moves the row: twins apart or together, and its arrows, or a grip
/// for a finger.
fn spawn_hands(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    trigger: &OrderedTrigger,
    state: Standing,
    slot: Entity,
) -> Entity {
    let pen = drawn.pen(look);
    let lang = drawn.lang;
    let hands = line(commands, look, 2.0, JustifyContent::FlexEnd);
    commands
        .entity(hands)
        .entry::<Node>()
        .and_modify(move |mut node| node.flex_shrink = 0.0);
    let twins = drawn
        .grid
        .view
        .trigger_order
        .iter()
        .filter(|t| t.twin == trigger.twin)
        .count();
    if twins > 1 {
        let apart = drawn.sheet.is_split(trigger.twin);
        let (glyph, phrase) = if apart {
            ('\u{f247}', Phrase::TriggerOrderJoin)
        } else {
            ('\u{f248}', Phrase::TriggerOrderSplit)
        };
        let split = key(
            commands,
            pen,
            look,
            glyph,
            TriggerPress::Split(trigger.twin),
            phrase.text(lang).to_owned(),
            &Tells::Ready,
        );
        commands.entity(hands).add_child(split);
    } else if look.twins {
        let room = commands
            .spawn((
                Node {
                    width: look.px(look.key()),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(hands).add_child(room);
    }
    if state.of < 2 {
        return hands;
    }
    if look.touch {
        let glyph = mark(commands, pen, '\u{f58e}', 15.0, SOFT);
        let grip = commands
            .spawn((
                drag::TriggerGrip,
                Node {
                    width: look.px(look.key()),
                    height: look.px(look.key()),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::default(),
            ))
            .add_child(glyph)
            .id();
        commands.entity(hands).add_child(grip);
        return hands;
    }
    let arrows = spawn_arrows(commands, drawn, look, trigger, state, slot);
    commands.entity(hands).add_child(arrows);
    hands
}

/// One place up and one place down.
fn spawn_arrows(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    trigger: &OrderedTrigger,
    state: Standing,
    slot: Entity,
) -> Entity {
    let pen = drawn.pen(look);
    let lang = drawn.lang;
    let arrows = commands
        .spawn((
            TriggerHand {
                row: slot,
                stays: state.focused || state.held,
            },
            Visibility::Hidden,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: look.px(1),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (later, live) in [(false, state.place > 0), (true, state.place + 1 < state.of)] {
        let phrase = if later {
            Phrase::TriggerOrderMoveDown
        } else {
            Phrase::TriggerOrderMoveUp
        };
        let arrow = key(
            commands,
            pen,
            look,
            if later { '\u{f078}' } else { '\u{f077}' },
            TriggerPress::Step {
                object: trigger.handle,
                later,
            },
            phrase.text(lang).to_owned(),
            if live { &Tells::Ready } else { &Tells::Dead },
        );
        commands
            .entity(arrow)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.width = look.px(28);
                node.height = look.px(22);
            });
        commands.entity(arrows).add_child(arrow);
    }
    arrows
}

#[cfg(test)]
mod tests {
    use super::split;

    #[test]
    fn a_sentence_is_cut_behind_its_condition() {
        for (words, does) in [
            (
                "Whenever another creature enters, you gain 1 life.",
                " you gain 1 life.",
            ),
            (
                "Immer wenn eine Kreatur, die du kontrollierst, stirbt, ziehe eine Karte.",
                " stirbt, ziehe eine Karte.",
            ),
            ("Draw a card, then discard a card.", " then discard a card."),
            (
                "Draw a card. Then, discard a card.",
                "Draw a card. Then, discard a card.",
            ),
            ("Scry 1.", "Scry 1."),
        ] {
            assert_eq!(split(words).1, does);
        }
    }
}
