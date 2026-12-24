//! "End this game?" or "Close this table?": what it does, why the players are
//! told it ends, and the two answers.

use super::super::orders::MANAGE_END;
use super::{Action, Ending, Field, Page, draw::metrics_of};
use crate::hud::{UiFonts, glyph, tf};
use crate::lobby::LobbyState;
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::focus::{ShellField, Stop};
use crate::shellkit::surfaces::{self, SheetHeader, SheetWidth};
use crate::shellkit::{InputClass, ShellMetrics, px_fixed, tokens};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::manage::{Kind, Stage};
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;

/// What the button is called that ends a game, or closes a table that is not
/// being played.
pub(super) const fn act_of(stage: Stage) -> Phrase {
    match stage {
        Stage::Playing => Phrase::ManageEnd,
        Stage::Waiting | Stage::Drafting => Phrase::ManageCloseTable,
    }
}

/// The question's root.
#[derive(Component)]
pub(super) struct Root;

/// Where its two answers stand, which follow what is typed.
#[derive(Component)]
pub(super) struct Answers;

/// What the question was drawn from.
#[derive(Default)]
pub(super) struct Drawn {
    asked: Option<(String, Lang, ShellMetrics)>,
    answers: Option<(Ending, bool)>,
}

#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn draw(
    mut commands: Commands,
    page: Res<Page>,
    state: Res<LobbyState>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    fonts: Res<UiFonts>,
    windows: Query<&Window>,
    input: Option<Res<InputClass>>,
    mut focus: Option<ResMut<InputFocus>>,
    mut drawn: Local<Drawn>,
    roots: Query<Entity, With<Root>>,
    answers: Query<Entity, With<Answers>>,
    fields: Query<(&ShellField, &Field)>,
) {
    let Some(ending) = page.ending.as_ref().filter(|_| page.is_open()) else {
        if drawn.asked.is_some() {
            for root in &roots {
                commands.entity(root).try_despawn();
            }
            *drawn = Drawn::default();
        }
        return;
    };
    let lang = state.lobby.lang();
    let metrics = metrics_of(windows.iter().next(), settings.as_deref(), input.as_deref());
    let kit = Kit {
        fonts: &fonts,
        m: metrics,
        language: lang,
    };
    let typed = fields
        .iter()
        .find(|(_, field)| **field == Field::Reason)
        .map_or_default(|(field, _)| field.value.clone());
    let asked = (ending.game.clone(), lang, metrics);
    let mut at = answers.iter().next();
    if drawn.asked.as_ref() != Some(&asked) {
        for root in &roots {
            commands.entity(root).try_despawn();
        }
        let (field, slot) = ask(&mut commands, kit, ending, &typed);
        if let Some(focus) = focus.as_deref_mut() {
            focus.set(field, FocusCause::Navigated);
        }
        *drawn = Drawn {
            asked: Some(asked),
            answers: None,
        };
        at = Some(slot);
    }
    let key = (ending.clone(), !typed.trim().is_empty());
    if drawn.answers.as_ref() != Some(&key)
        && let Some(at) = at
    {
        commands.entity(at).despawn_children();
        answer(&mut commands, at, kit, &key.0, key.1);
        drawn.answers = Some(key);
    }
}

fn ask(commands: &mut Commands, kit: Kit, ending: &Ending, typed: &str) -> (Entity, Entity) {
    let lang = kit.lang();
    let (title, does) = match (ending.stage, ending.kind) {
        (Stage::Playing, _) => (Phrase::ManageEndTitle, Phrase::ManageEndBody),
        (_, Kind::Draft) => (Phrase::ManageCloseTitle, Phrase::ManageCloseDraft),
        _ => (Phrase::ManageCloseTitle, Phrase::ManageCloseBody),
    };
    let mut body = vec![surfaces::prose(commands, kit, does.text(lang), false)];
    if ending.kind == Kind::Ranked {
        body.push(surfaces::prose(
            commands,
            kit,
            Phrase::ManageEndRanked.text(lang),
            true,
        ));
    }
    let hint = Phrase::ManageEndReason.text(lang);
    let field = controls::field(
        commands,
        kit,
        glyph::QUOTE,
        typed,
        hint,
        (
            Field::Reason,
            ShellField::new(typed, hint),
            Stop::new(MANAGE_END.name, "reason"),
        ),
    );
    body.push(field);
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
    let title = title.fill(lang, &[&ending.name]);
    let header = SheetHeader::new(&title).close((Action::Cancel, ()));
    let surface = surfaces::sheet_box_headed(
        commands,
        kit,
        SheetWidth::Small,
        header,
        &body,
        &[slot],
        Action::Nothing,
    );
    let root = surfaces::scrim(commands, kit, tokens::z::SHEET + 2, Action::Cancel, surface);
    commands.entity(root).insert(Root);
    (field, slot)
}

fn answer(commands: &mut Commands, at: Entity, kit: Kit, ending: &Ending, ready: bool) {
    let lang = kit.lang();
    let said = match ending.trouble {
        Some(trouble) => (trouble.phrase().text(lang), tokens::DANGER),
        None => ("", tokens::MUTED),
    };
    let line = commands
        .spawn((
            Text::new(said.0),
            tf(kit.fonts, kit.m.small),
            TextColor(said.1),
            Node {
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let cancel = controls::button(
        commands,
        kit,
        Phrase::ChallengeCancel.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        (Action::Cancel, Stop::new(MANAGE_END.name, "cancel")),
    );
    let live = if ending.sent {
        Live::No(act_of(ending.stage).text(lang))
    } else if ready {
        Live::Yes
    } else {
        Live::No(Phrase::ManageEndReason.text(lang))
    };
    let end = controls::button(
        commands,
        kit,
        act_of(ending.stage).text(lang),
        Weight::Danger,
        live,
        None,
        (Action::Confirm, Stop::new(MANAGE_END.name, "end")),
    );
    commands.entity(at).add_children(&[line, cancel, end]);
}
