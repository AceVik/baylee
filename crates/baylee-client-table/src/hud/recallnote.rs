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
use super::{
    Hint, MenuAction, MenuButton, PromptAction, PromptButton, UiFonts, icon_tf, palette, tf_bold,
};
use crate::Duel;
use crate::ambience::Feel;
use crate::recall::{Said, TableNames};
use crate::settings::ClientSettings;
use crate::shellkit::InputClass;
use crate::triggersheet::Answered;
use crate::ui_button::UiButton;
use baylee_client_core::recall::words;
use baylee_client_core::triggerorder::TriggerKey;
use baylee_client_core::{Lang, i18n::Phrase};
use bevy::prelude::*;

/// Under the lost connection's banner and the one that says who decides
/// (`lostbanner`, `controlbanner`).
const TOP: f32 = 14.0 + 2.0 * (34.0 + 8.0);
/// Where neither of them stands.
const TOP_ALONE: f32 = 14.0;
const TEXT_PT: f32 = 14.0;

/// How long the note takes to come and to go.
const FADES: f32 = 0.2;
/// Its writing, its ground and its edge: the trigger sheet's own.
const GROUND: Color = palette::DOCK_GROUND;
const LINE: Color = Color::srgba(0.66, 0.71, 0.78, 0.24);
const SOFT: Color = Color::srgb(0.66, 0.71, 0.78);
/// The frame of a button that is said in words.
const EDGE: Color = Color::srgba(0.66, 0.71, 0.78, 0.6);
/// Under the pointer.
const LIT: Color = Color::srgba(0.60, 0.72, 0.84, 0.24);

/// The note's full-width row.
#[derive(Component)]
pub struct RecallNoteRoot;

/// How far the note is there, and whether it is on its way out.
#[derive(Component, Default)]
pub struct NoteFade {
    light: f32,
    leaving: bool,
}

/// A colour of the note at its full strength.
#[derive(Component, Clone, Copy)]
pub enum NoteShade {
    /// Of writing or a mark.
    Ink(Color),
    /// Of the ground and the edge.
    Plate(Color, Color),
}

/// What stands in it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Shown {
    text: String,
    /// What answered: the marks of the rules' reach, as the sheet draws them.
    marks: Vec<char>,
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
        marks: Vec::new(),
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
        let mut marks = Vec::new();
        for by in &note.by {
            let mark = match by {
                Answered::Rule(reach, _) => super::tray::triggers::foot::told(*reach).0,
                Answered::Taught => '\u{f02e}',
                Answered::Same => '\u{f1f6}',
            };
            if !marks.contains(&mark) {
                marks.push(mark);
            }
        }
        return Some(Shown {
            sorted: true,
            marks,
            ..shown(
                Phrase::TriggerRuleOrdered.fill(lang, &[&in_order(&note.order, lang, texts)]),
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

/// The names a note has room for.
const NAMES: usize = 3;

/// An order in names, the first to resolve first: each card once with its
/// copies, and how many more there were.
fn in_order(
    order: &[(Option<TriggerKey>, String)],
    lang: Lang,
    texts: Option<&crate::cardtext::CardTexts>,
) -> String {
    let mut runs: Vec<(&(Option<TriggerKey>, String), usize)> = Vec::new();
    for one in order {
        match runs.last_mut() {
            Some((last, copies)) if *last == one => *copies += 1,
            _ => runs.push((one, 1)),
        }
    }
    let names: Vec<String> = runs
        .iter()
        .take(NAMES)
        .map(|((key, name), copies)| {
            let name = key.map_or_else(|| name.clone(), |key| describe(key, lang, texts).0);
            if *copies > 1 {
                format!("{name} \u{d7}{copies}")
            } else {
                name
            }
        })
        .collect();
    let mut says = names.join(" \u{2192} ");
    if runs.len() > NAMES {
        use std::fmt::Write as _;
        let _ = write!(says, "  +{}", runs.len() - NAMES);
    }
    says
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
    mut roots: Query<(Entity, &mut NoteFade), With<RecallNoteRoot>>,
    mut last: Local<Option<Shown>>,
) {
    if !duel.is_changed() && !settings.is_changed() {
        return;
    }
    let lang = Lang::of(&settings.lang);
    let touch = input.as_deref().copied().unwrap_or_default() == InputClass::Touch;
    let next = read(&duel, lang, texts.as_deref(), touch);
    let standing = roots.iter().any(|(_, fade)| !fade.leaving);
    if *last == next && standing == next.is_some() {
        return;
    }
    last.clone_from(&next);
    let Some(shown) = next else {
        // It goes as it came (`fade_the_note`).
        for (_, mut fade) in &mut roots {
            fade.leaving = true;
        }
        return;
    };
    // New words in a note that stands take its place at once.
    let mut light = 0.0_f32;
    for (root, fade) in &roots {
        light = light.max(fade.light);
        commands.entity(root).try_despawn();
    }
    let height = if touch {
        crate::shellkit::tokens::HIT
    } else {
        super::CORNER_BUTTON
    };
    let mut buttons = Vec::with_capacity(2);
    if shown.sorted {
        let says = format!(
            "{}\n{}",
            Phrase::TriggerRuleAsk.text(lang),
            Phrase::TriggerRuleAskTip.text(lang)
        );
        // Said in words: it is what a player who is surprised looks for.
        let ask = worded(
            &mut commands,
            &fonts,
            Phrase::TriggerRuleAsk.text(lang),
            height,
            light,
        );
        commands.entity(ask).insert(Hint(says));
        commands.entity(ask).observe(
            |mut click: On<PointerClick>,
             mut duel: ResMut<Duel>,
             mut prefs: Option<ResMut<crate::prefs::Prefs>>| {
                click.propagate(false);
                crate::triggersheet::ask_again(&mut duel, prefs.as_deref_mut());
            },
        );
        buttons.push(ask);
    } else if let Some(phrase) = shown.button {
        let button = worded(&mut commands, &fonts, phrase.text(lang), height, light);
        commands.entity(button).insert((
            PromptButton {
                decision_id: None,
                action: PromptAction::StopRemembered,
            },
            super::Hint(Phrase::RecallStopHint.text(lang).to_owned()),
        ));
        buttons.push(button);
    }
    let title = if shown.sorted {
        Phrase::TriggerRuleList
    } else {
        Phrase::RecallTitle
    };
    let title = title.text(lang).to_owned();
    let list = icon(&mut commands, &fonts, '\u{f0ca}', title, height, light);
    commands.entity(list).insert(MenuButton {
        action: MenuAction::Remembered,
    });
    buttons.push(list);
    let words = commands
        .spawn((
            Text::new(shown.text.clone()),
            tf_bold(&fonts, TEXT_PT),
            TextColor(faint(palette::DOCK_INK, light)),
            NoteShade::Ink(palette::DOCK_INK),
            Pickable::IGNORE,
        ))
        .id();
    let marks: Vec<Entity> = shown
        .marks
        .iter()
        .map(|mark| glyph(&mut commands, &fonts, *mark, light))
        .collect();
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
            BackgroundColor(faint(GROUND, light)),
            BorderColor::all(faint(LINE, light)),
            NoteShade::Plate(GROUND, LINE),
            Pickable::IGNORE,
        ))
        .add_children(&marks)
        .add_child(words)
        .add_children(&buttons)
        .id();
    commands
        .spawn((
            RecallNoteRoot,
            NoteFade {
                light,
                leaving: false,
            },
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

/// A colour of the note while it is only `light` there.
fn faint(color: Color, light: f32) -> Color {
    color.with_alpha(color.alpha() * light)
}

/// The coloured parts of the note.
type Shades<'w, 's> = Query<
    'w,
    's,
    (
        &'static NoteShade,
        Option<&'static mut TextColor>,
        Option<&'static mut BackgroundColor>,
        Option<&'static mut BorderColor>,
    ),
>;

/// Lets the note come and go, and takes it away once it has gone.
pub fn fade_the_note(
    mut commands: Commands,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut roots: Query<(Entity, &mut NoteFade)>,
    children: Query<&Children>,
    mut shades: Shades,
) {
    let still = prefs.is_some_and(|prefs| prefs.all().reduce_motion);
    for (root, mut fade) in &mut roots {
        let to = if fade.leaving { 0.0 } else { 1.0 };
        if (fade.light - to).abs() <= f32::EPSILON {
            if fade.leaving {
                commands.entity(root).try_despawn();
            }
            continue;
        }
        let step = time.delta_secs() / FADES;
        fade.light = if still {
            to
        } else {
            (fade.light + if fade.leaving { -step } else { step }).clamp(0.0, 1.0)
        };
        let light = fade.light;
        for node in children.iter_descendants(root) {
            let Ok((shade, ink, ground, edge)) = shades.get_mut(node) else {
                continue;
            };
            match *shade {
                NoteShade::Ink(full) => {
                    if let Some(mut ink) = ink {
                        ink.0 = faint(full, light);
                    }
                }
                NoteShade::Plate(full, line) => {
                    if let Some(mut ground) = ground {
                        ground.0 = faint(full, light);
                    }
                    if let Some(mut edge) = edge {
                        *edge = BorderColor::all(faint(line, light));
                    }
                }
            }
        }
    }
}

fn glyph(commands: &mut Commands, fonts: &UiFonts, mark: char, light: f32) -> Entity {
    commands
        .spawn((
            Text::new(mark.to_string()),
            icon_tf(fonts, 13.0),
            TextColor(faint(SOFT, light)),
            NoteShade::Ink(SOFT),
            Pickable::IGNORE,
        ))
        .id()
}

/// A button that is its mark alone.
fn icon(
    commands: &mut Commands,
    fonts: &UiFonts,
    mark: char,
    says: String,
    side: f32,
    light: f32,
) -> Entity {
    let mark = glyph(commands, fonts, mark, light);
    commands
        .spawn((
            UiButton,
            Node {
                width: px(side),
                height: px(side),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: super::btn_radius(),
                ..default()
            },
            BackgroundColor(Color::NONE),
            Feel::tinting_to(Color::NONE, LIT),
            Hint(says),
        ))
        .add_child(mark)
        .id()
}

/// A button that says what it does. It comes and goes with the note.
fn worded(
    commands: &mut Commands,
    fonts: &UiFonts,
    label: &str,
    height: f32,
    light: f32,
) -> Entity {
    let words = commands
        .spawn((
            Text::new(label.to_owned()),
            tf_bold(fonts, 12.0),
            TextLayout::no_wrap(),
            TextColor(faint(palette::DOCK_INK, light)),
            NoteShade::Ink(palette::DOCK_INK),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .spawn((
            UiButton,
            Node {
                height: px(height),
                padding: UiRect::horizontal(px(9)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: super::btn_radius(),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(faint(EDGE, light)),
            NoteShade::Plate(Color::NONE, EDGE),
            Feel::tinting_to(Color::NONE, LIT),
        ))
        .add_child(words)
        .id()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recall::tests::{THEM, Table};
    use bevy::ecs::system::RunSystemOnce as _;

    fn note(table: &mut Table) -> Option<Shown> {
        read(&table.duel(), Lang::En, None, false)
    }

    /// The note names what was ordered, a run of copies once and no more
    /// than it has room for.
    #[test]
    fn an_order_is_told_by_its_names() {
        let of = |names: &str| {
            let order: Vec<_> = names.chars().map(|c| (None, c.to_string())).collect();
            in_order(&order, Lang::En, None)
        };
        assert_eq!(of("ab"), "a \u{2192} b");
        assert_eq!(of("aaba"), "a \u{d7}2 \u{2192} b \u{2192} a");
        assert_eq!(of("abcde"), "a \u{2192} b \u{2192} c  +2");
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

    /// The note comes and goes over a moment, all of it together, and with
    /// reduced motion at once; gone, nothing of it is left.
    #[test]
    fn the_note_fades_and_with_reduced_motion_does_not() {
        for still in [false, true] {
            let mut app = App::new();
            let mut prefs = crate::prefs::Prefs::default();
            prefs.edit().reduce_motion = still;
            app.insert_resource(prefs)
                .init_resource::<Time>()
                .add_systems(Update, fade_the_note);
            // The button that is said in words, with its frame.
            let button = app
                .world_mut()
                .run_system_once(|mut commands: Commands| {
                    worded(&mut commands, &UiFonts::default(), "a", 20.0, 0.0)
                })
                .unwrap();
            let words = app.world().get::<Children>(button).expect("its words")[0];
            let root = app
                .world_mut()
                .spawn(NoteFade::default())
                .add_child(button)
                .id();
            let step = |app: &mut App, seconds: f32| {
                app.world_mut()
                    .resource_mut::<Time>()
                    .advance_by(std::time::Duration::from_secs_f32(seconds));
                app.update();
            };
            let ink = |app: &App| {
                let world = app.world();
                let ink = world.get::<TextColor>(words).expect("words").0.alpha();
                let edge = world.get::<BorderColor>(button).expect("a frame").top;
                assert!((edge.alpha() - EDGE.alpha() * ink).abs() < 1e-3);
                ink
            };
            step(&mut app, FADES / 2.0);
            let half = ink(&app);
            assert!(if still {
                half >= 1.0
            } else {
                (0.4..0.6).contains(&half)
            });
            step(&mut app, FADES);
            assert!((ink(&app) - 1.0).abs() < 1e-3);
            app.world_mut()
                .get_mut::<NoteFade>(root)
                .expect("the note")
                .leaving = true;
            step(&mut app, FADES / 2.0);
            assert_eq!(ink(&app) <= 0.0, still);
            step(&mut app, FADES);
            step(&mut app, FADES);
            assert!(app.world().get_entity(root).is_err(), "it is gone");
        }
    }
}
