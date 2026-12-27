//! The note over the table while the memory answers for the player
//! (`crate::recall`): "Hagra Diabolist: Mia ×3", with the way to the list
//! and the way to stop it. What was remembered just now is said in the same
//! place, and so is that the remembered answers are stopped, for as long as
//! they are.
//!
//! Every automatic answer passes through here, so none goes unseen: the
//! answer itself stands on the shelf for a moment before it goes out
//! (`ledge::answers`), and here after it.

use super::ledge::menu::remembered::describe;
use super::{MenuAction, MenuButton, PromptAction, PromptButton, UiFonts, palette, tf_bold};
use crate::Duel;
use crate::recall::{Said, TableNames};
use crate::settings::ClientSettings;
use crate::shellkit::InputClass;
use baylee_client_core::recall::words;
use baylee_client_core::{Lang, i18n::Phrase};
use bevy::prelude::*;

/// Under the lost connection's banner and the one that says who decides
/// (`lostbanner`, `controlbanner`).
const TOP: f32 = 14.0 + 2.0 * (34.0 + 8.0);
/// Where neither of them stands.
const TOP_ALONE: f32 = 14.0;
const TEXT_PT: f32 = 14.0;

/// The note's full-width row.
#[derive(Component)]
pub struct RecallNoteRoot;

/// What stands in it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Shown {
    text: String,
    /// What the button beside it does: stop the memory or let it speak
    /// again. A note about something learned has none.
    button: Option<Phrase>,
    /// It speaks of triggers a rule has sorted: its button ends the rule.
    sorted: bool,
    below: bool,
    touch: bool,
}

/// What the note says now.
pub(super) fn read(
    duel: &Duel,
    lang: Lang,
    texts: Option<&crate::cardtext::CardTexts>,
    touch: bool,
) -> Option<Shown> {
    if duel.ending().is_some() || duel.watching || duel.replay.is_some() {
        return None;
    }
    let view = duel.view.as_ref()?;
    let below = duel.link_note.is_some()
        || baylee_client_core::perspective::ControlLine::of(view).is_some();
    let shown = |text, button| Shown {
        text,
        button,
        sorted: false,
        below,
        touch,
    };
    if duel.remembered_is_stopped() {
        return Some(shown(
            Phrase::RecallPaused.text(lang).to_owned(),
            Some(Phrase::RecallResume),
        ));
    }
    // Never two notes in one place: a rule that has sorted triggers is told
    // where nothing else is.
    let Some(note) = duel.recall.note.as_ref() else {
        let note = duel.triggers.note.as_ref()?;
        let count = note.triggers.to_string();
        return Some(Shown {
            sorted: true,
            ..shown(
                Phrase::TriggerRuleSorted.fill(lang, &[&count]),
                Some(Phrase::TriggerRuleAsk),
            )
        });
    };
    let names = TableNames { duel, lang, texts };
    let answer = words::given(note.given, note.targets, lang, &names);
    Some(match note.said {
        Said::Answered(times) => {
            let (name, _) = describe(note.subject, lang, texts);
            let mut text = Phrase::RecallAnswered.fill(lang, &[&name, &answer]);
            if times > 1 {
                text = format!("{text}  ×{times}");
            }
            shown(text, Some(Phrase::RecallStop))
        }
        Said::Learned(span) => shown(
            Phrase::RecallLearned.fill(lang, &[words::span(span).text(lang), &answer]),
            None,
        ),
    })
}

/// Stands the note, and draws it again only when it says something else.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // one small panel and what it reads
pub fn show_recall_note(
    mut commands: Commands,
    duel: Res<Duel>,
    settings: Res<ClientSettings>,
    texts: Option<Res<crate::cardtext::CardTexts>>,
    input: Option<Res<InputClass>>,
    fonts: Res<UiFonts>,
    roots: Query<Entity, With<RecallNoteRoot>>,
    mut last: Local<Option<Shown>>,
) {
    if !duel.is_changed() && !settings.is_changed() {
        return;
    }
    let lang = Lang::of(&settings.lang);
    let touch = input.as_deref().copied().unwrap_or_default() == InputClass::Touch;
    let next = read(&duel, lang, texts.as_deref(), touch);
    if *last == next && roots.is_empty() == next.is_none() {
        return;
    }
    for root in &roots {
        commands.entity(root).try_despawn();
    }
    last.clone_from(&next);
    let Some(shown) = next else {
        return;
    };
    let height = if touch {
        crate::shellkit::tokens::HIT
    } else {
        super::CORNER_BUTTON
    };
    let mut buttons = Vec::with_capacity(2);
    if shown.sorted {
        let ask = small(
            &mut commands,
            &fonts,
            Phrase::TriggerRuleAsk.text(lang),
            height,
        );
        commands
            .entity(ask)
            .insert(super::Hint(Phrase::TriggerRuleAskTip.text(lang).to_owned()))
            .observe(
                |mut click: On<PointerClick>,
                 mut duel: ResMut<Duel>,
                 mut prefs: Option<ResMut<crate::prefs::Prefs>>| {
                    click.propagate(false);
                    crate::triggersheet::ask_again(&mut duel, prefs.as_deref_mut());
                },
            );
        buttons.push(ask);
    } else if let Some(phrase) = shown.button {
        let button = small(&mut commands, &fonts, phrase.text(lang), height);
        commands.entity(button).insert((
            PromptButton {
                decision_id: None,
                action: PromptAction::StopRemembered,
            },
            super::Hint(Phrase::RecallStopHint.text(lang).to_owned()),
        ));
        buttons.push(button);
    }
    let list = small(
        &mut commands,
        &fonts,
        Phrase::RecallTitle.text(lang),
        height,
    );
    commands.entity(list).insert(MenuButton {
        action: MenuAction::Remembered,
    });
    buttons.push(list);
    let words = commands
        .spawn((
            Text::new(shown.text.clone()),
            tf_bold(&fonts, TEXT_PT),
            TextColor(palette::INK),
            Pickable::IGNORE,
        ))
        .id();
    let pill = commands
        .spawn((
            Node {
                padding: UiRect::axes(px(12), px(5)),
                column_gap: px(8),
                align_items: AlignItems::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(8)),
                max_width: percent(80),
                ..default()
            },
            BackgroundColor(palette::PANEL),
            BorderColor::all(palette::DIALOG_LINE),
            palette::elevation_pill(),
            Pickable::IGNORE,
        ))
        .add_child(words)
        .add_children(&buttons)
        .id();
    commands
        .spawn((
            RecallNoteRoot,
            crate::table::DuelStage,
            Node {
                position_type: PositionType::Absolute,
                top: px(if shown.below { TOP } else { TOP_ALONE }),
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(pill);
}

fn small(commands: &mut Commands, fonts: &UiFonts, label: &str, height: f32) -> Entity {
    super::answer_sized(
        commands,
        fonts,
        label,
        super::ButtonWeight::Secondary,
        None,
        height,
        12.0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recall::tests::{THEM, Table};

    fn note(table: &mut Table) -> Option<Shown> {
        read(&table.duel(), Lang::En, None, false)
    }

    /// Learned, answered, answered again, stopped: each is said, the last
    /// two with the button that changes it.
    #[test]
    fn every_automatic_answer_is_told_and_counted() {
        let mut table = Table::new();
        table.ask();
        assert_eq!(note(&mut table), None);
        table.remember(2);
        table.click(THEM);
        table.wait(0.1);
        table.wait(0.0);
        let learned = note(&mut table).expect("a note");
        assert!(
            learned.text.starts_with("Remembered · This game"),
            "{learned:?}"
        );
        assert_eq!(learned.button, None);

        for (times, end) in [(1, ""), (2, "×2"), (3, "×3")] {
            table.receive();
            assert_eq!(table.wait(2.0).len(), 1, "answer {times}");
            let told = note(&mut table).expect("a note");
            assert!(told.text.starts_with("Hagra Diabolist: "), "{told:?}");
            assert!(told.text.ends_with(end), "{told:?}");
            assert_eq!(told.button, Some(Phrase::RecallStop));
        }

        table.duel().stop_remembered(true);
        let stopped = note(&mut table).expect("a note");
        assert_eq!(stopped.button, Some(Phrase::RecallResume));
    }
}
