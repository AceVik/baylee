//! The question before something is done: what it does and to whom, what is to
//! be chosen or written for it, and the two answers.

use super::draw::{figures, metrics_of};
use super::{Action, Field, Page, blocks, stops};
use crate::hud::{UiFonts, glyph, tf};
use crate::lobby::LobbyState;
use crate::lobby::Press;
use crate::lobby::header::HeaderPress;
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::focus::{FieldWords, ShellField, Stop};
use crate::shellkit::surfaces::{self, SheetHeader, SheetWidth};
use crate::shellkit::{InputClass, ShellMetrics, px_fixed, tokens};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::manage::desk::Act;
use baylee_client_core::manage::desk::orders::{Asked, Intent, Pick, Said};
use baylee_client_core::manage::desk::own::Own;
use baylee_client_core::manage::desk::sheet;
use baylee_client_core::manage::desk::wanted::Trouble;
use baylee_client_core::manage::ordered::announced;
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;

/// More letters than this are written over several lines.
const ONE_LINE: usize = 80;

/// The question's root.
#[derive(Component)]
pub(super) struct Root;

/// Where its two answers stand, which follow what is typed.
#[derive(Component)]
pub(super) struct Answers;

/// How much of the room for the text is taken.
#[derive(Component)]
pub(super) struct Taken;

/// What the question was drawn from.
#[derive(Default)]
pub(super) struct Drawn {
    asked: Option<(Intent, Said, Lang, ShellMetrics)>,
    answers: Option<(bool, Option<Trouble>, bool)>,
    taken: usize,
}

#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn draw(
    mut commands: Commands,
    page: Res<Page>,
    state: Res<LobbyState>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    fonts: Res<UiFonts>,
    (windows, ui): (Query<&Window>, Option<Res<UiScale>>),
    input: Option<Res<InputClass>>,
    mut focus: Option<ResMut<InputFocus>>,
    mut drawn: Local<Drawn>,
    roots: Query<Entity, With<Root>>,
    answers: Query<Entity, With<Answers>>,
    fields: Query<(&ShellField, &Field)>,
    mut taken: Query<&mut Text, With<Taken>>,
) {
    let Some(asked) = page.desk.asked().filter(|_| page.is_open()) else {
        if drawn.asked.is_some() {
            for root in &roots {
                commands.entity(root).try_despawn();
            }
            *drawn = Drawn::default();
        }
        return;
    };
    let lang = state.lobby.lang();
    let (metrics, _) = metrics_of(
        windows.iter().next(),
        ui.as_deref(),
        settings.as_deref(),
        input.as_deref(),
    );
    let kit = Kit {
        fonts: &fonts,
        m: metrics,
        language: lang,
    };
    let said = asked.said(lang);
    let another = drawn
        .asked
        .as_ref()
        .is_none_or(|(intent, ..)| *intent != asked.intent);
    let typed = fields
        .iter()
        .find(|(_, field)| **field == Field::Reason && !another)
        .map_or_default(|(field, _)| field.value.clone());
    let key = (asked.intent.clone(), said, lang, metrics);
    let mut at = answers.iter().next();
    if drawn.asked.as_ref() != Some(&key) {
        for root in &roots {
            commands.entity(root).try_despawn();
        }
        let (field, slot) = ask(&mut commands, kit, asked, &key.1, &typed);
        if another && let (Some(focus), Some(field)) = (focus.as_deref_mut(), field) {
            focus.set(field, FocusCause::Navigated);
        }
        *drawn = Drawn {
            asked: Some(key),
            answers: None,
            taken: used(asked, &typed),
        };
        at = Some(slot);
    }
    let count = used(asked, &typed);
    if drawn.taken != count {
        for mut text in &mut taken {
            text.0 = counted(count, room(asked));
        }
        drawn.taken = count;
    }
    let ready = match &asked.intent {
        Intent::Own(_) => asked.deed(&typed, page.clock().now).is_some(),
        _ => asked.most() == 0 || !typed.trim().is_empty(),
    };
    let answers = (asked.sent, asked.trouble, ready);
    if drawn.answers.as_ref() != Some(&answers)
        && let Some(at) = at
        && let Some((_, said, ..)) = &drawn.asked
    {
        commands.entity(at).despawn_children();
        answer(&mut commands, at, kit, asked, said, ready);
        drawn.answers = Some(answers);
    }
}

/// The two signed lines are bounded in UTF-8 bytes. A moment before the
/// announcement is no part of it.
fn used(asked: &Asked, typed: &str) -> usize {
    match asked.intent {
        Intent::Own(Own::Tell { .. }) => typed.len(),
        Intent::Own(Own::Plan { .. }) => announced(typed).len(),
        _ => typed.chars().count(),
    }
}

fn room(asked: &Asked) -> usize {
    match asked.intent {
        Intent::Own(Own::Plan { .. }) => 240,
        _ => asked.most(),
    }
}

fn counted(count: usize, most: usize) -> String {
    format!("{count} / {most}")
}

fn ask(
    commands: &mut Commands,
    kit: Kit,
    asked: &Asked,
    said: &Said,
    typed: &str,
) -> (Option<Entity>, Entity) {
    let mut body: Vec<Entity> = said
        .body
        .iter()
        .map(|text| surfaces::prose(commands, kit, text, false))
        .collect();
    for (n, pick) in said.picks.iter().enumerate() {
        let drawn = one_of(commands, kit, n, pick);
        body.push(drawn);
    }
    let mut field = None;
    if let Some(wanted) = &said.typed {
        let head = commands
            .spawn((
                Node {
                    width: percent(100),
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: kit.m.px(10.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|head| {
                head.spawn((
                    Text::new(&wanted.label),
                    tf(kit.fonts, kit.m.small),
                    TextColor(kit.look().muted),
                    // One line, as the sheet's body would otherwise be
                    // measured with it at its narrowest, and scroll.
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
                head.spawn((
                    Taken,
                    Text::new(counted(used(asked, typed), room(asked))),
                    figures(tf(kit.fonts, kit.m.small)),
                    TextColor(kit.look().muted),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            })
            .id();
        let drawn = reason(commands, kit, typed, asked.hidden());
        if wanted.most > ONE_LINE {
            over_lines(commands, kit, drawn);
        }
        body.push(head);
        body.push(drawn);
        field = Some(drawn);
    }
    let slot = commands
        .spawn((
            Answers,
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexEnd,
                column_gap: kit.m.px(10.0),
                row_gap: kit.m.px(6.0),
                flex_wrap: FlexWrap::Wrap,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let header = SheetHeader::new(&said.title).close((Action::Do(Act::Cancel), ()));
    let width = if asked.long() || said.picks.len() > 1 {
        SheetWidth::Medium
    } else {
        SheetWidth::Small
    };
    let surface = surfaces::sheet_box_headed(
        commands,
        kit,
        width,
        header,
        &body,
        &[slot],
        Action::Nothing,
    );
    let root = surfaces::scrim(
        commands,
        kit,
        tokens::z::SHEET + 2,
        Action::Do(Act::Cancel),
        surface,
    );
    commands.entity(root).insert(Root);
    (field, slot)
}

fn reason(commands: &mut Commands, kit: Kit, typed: &str, hidden: bool) -> Entity {
    let field = controls::field(
        commands,
        kit,
        glyph::QUOTE,
        if hidden { "" } else { typed },
        "",
        (
            Field::Reason,
            ShellField::new(typed, ""),
            Stop::new(stops::QUESTION.name, "text"),
        ),
    );
    if hidden {
        commands
            .entity(field)
            .insert(crate::shellkit::focus::Concealed);
    }
    field
}

/// Lets a field have as many lines as its text needs.
fn over_lines(commands: &mut Commands, kit: Kit, field: Entity) {
    let height = kit.m.scaled(84.0);
    commands.queue(move |world: &mut World| {
        if let Some(mut node) = world.get_mut::<Node>(field) {
            node.min_height = px_fixed(height);
            node.align_items = AlignItems::FlexStart;
            node.padding.top = px_fixed(9.0);
            node.padding.bottom = px_fixed(9.0);
        }
        let parts: Vec<Entity> = world
            .get::<Children>(field)
            .map_or_default(|children| children.iter().collect());
        for part in parts {
            if world.get::<FieldWords>(part).is_some()
                && let Some(mut layout) = world.get_mut::<TextLayout>(part)
            {
                layout.linebreak = LineBreak::WordOrCharacter;
            }
        }
    });
}

/// One of the things to be chosen, under its name.
fn one_of(commands: &mut Commands, kit: Kit, n: usize, pick: &Pick) -> Entity {
    let options: Vec<(String, Act, bool)> = pick
        .options
        .iter()
        .enumerate()
        .map(|(option, text)| {
            let act = Act::Choose { pick: n, option };
            (text.clone(), act, option == pick.chosen)
        })
        .collect();
    let room = kit.m.scaled(360.0);
    let does = |option: usize| {
        (
            Action::Do(options[option].1.clone()),
            Stop::nth(
                stops::QUESTION.name,
                stops::pick(n),
                u16::try_from(option).unwrap_or(0),
            ),
            crate::shellkit::focus::Current(options[option].2),
        )
    };
    let choice = blocks::choice_with(commands, kit, room, &options, does);
    let name = controls::label(commands, kit, &pick.label, kit.m.small, kit.look().muted);
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: kit.m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[name, choice])
        .id()
}

fn answer(commands: &mut Commands, at: Entity, kit: Kit, asked: &Asked, said: &Said, ready: bool) {
    let lang = kit.lang();
    let trouble = asked
        .trouble
        .map_or("", |trouble| trouble.phrase().text(lang));
    let line = commands
        .spawn((
            Text::new(trouble),
            tf(kit.fonts, kit.m.small),
            TextColor(tokens::DANGER),
            Node {
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(at).add_child(line);
    if asked.trouble == Some(Trouble::Password) {
        // Central wants to see the password, which is asked for when one
        // signs in.
        let out = controls::button(
            commands,
            kit,
            Phrase::ShellSignOut.text(lang),
            Weight::Secondary,
            Live::Yes,
            None,
            (
                Press::Header(HeaderPress::SignOut),
                Stop::new(stops::QUESTION.name, "sign-in"),
            ),
        );
        commands.entity(at).add_child(out);
    }
    let cancel = controls::button(
        commands,
        kit,
        Phrase::ChallengeCancel.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        (
            Action::Do(Act::Cancel),
            Stop::new(stops::QUESTION.name, "cancel"),
        ),
    );
    let live = if asked.sent {
        Live::No(&said.go)
    } else if ready {
        Live::Yes
    } else {
        Live::No(said.typed.as_ref().map_or("", |typed| &typed.label))
    };
    let go = controls::button(
        commands,
        kit,
        &said.go,
        match said.weight {
            sheet::Weight::Danger => Weight::Danger,
            other => blocks::weight(other),
        },
        live,
        None,
        (Action::Do(Act::Go), Stop::new(stops::QUESTION.name, "go")),
    );
    commands.entity(at).add_children(&[cancel, go]);
}
