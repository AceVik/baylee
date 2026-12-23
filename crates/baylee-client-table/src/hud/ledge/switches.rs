//! The shelf's two switches while this seat is not being asked (owner,
//! 15.12.2026): "pass the turns" and "pass the stack".
//!
//! They stand where the answers stand, in the row under the sentence, and
//! only while there are no answers: the moment the seat is asked, the row
//! is the question's again. Both are standing orders of the account
//! (`prefs::AutoRules::skip_opponent_turns` and `pass_stack`), the same two
//! switches the settings list under *Automation*, so a press here and a
//! press there are one write. What they pass and what they never answer is
//! `automation::auto_answer`'s, and `docs/keyboard-map.md` §Automation says
//! why that is safe to leave on.
//!
//! A switch answers the **press**, not the click. The shelf is rebuilt on
//! every view (`LedgeRevision::seq`), and a seat whose switches are passing
//! for it is exactly the seat views are streaming in to: a click needs its
//! press and its release on one entity, and a rebuild between the two would
//! swallow the very press that turns the passing off.

#[allow(clippy::wildcard_imports)] // the ledge's shared vocabulary
use super::*;
use baylee_client_core::prefs::AutoRule;
use bevy::picking::events::PointerPress;
use bevy::picking::pointer::PointerButton;

/// The two switches, in the order the shelf draws them.
pub(in crate::hud) const SWITCHES: [AutoRule; 2] =
    [AutoRule::SkipOpponentTurns, AutoRule::PassStack];

/// A switch on the shelf, and which standing order it flips.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShelfSwitch(pub AutoRule);

/// The switch's own mark, from the shipped Font Awesome Free solid face.
fn mark(rule: AutoRule) -> char {
    match rule {
        // Font Awesome's forward-fast: the turns go by.
        AutoRule::SkipOpponentTurns => FORWARD_FAST,
        // Its layer-group: the stack, the forward-fast beside it.
        _ => glyph::LIBRARY,
    }
}

/// Font Awesome Free's `forward-fast`, in the shipped cmap.
const FORWARD_FAST: char = '\u{f050}';
/// Its `toggle-on` and `toggle-off`: the state, as a switch draws it.
const TOGGLE_ON: char = '\u{f205}';
const TOGGLE_OFF: char = '\u{f204}';
/// The marks' size, and the room each takes in the measured width.
const MARK_PT: f32 = 13.0;
const MARK_W: f32 = 16.0;
const STATE_W: f32 = 18.0;

/// The switches' entries in the row, where they stand: while this seat is
/// not being asked in a live game it plays. Not in a replay, not for a
/// spectator or a seat that is out, not over the client's own cast chooser
/// and not once the game is over.
pub(super) fn switches(duel: &Duel, lang: Lang, over: bool, waiting: bool) -> Vec<(Says, String)> {
    let live = !over
        && waiting
        && duel.view.is_some()
        && duel.replay.is_none()
        && !duel.watching
        && duel.cast_menu.is_none()
        && !duel.my_seat_eliminated();
    if !live {
        return Vec::new();
    }
    SWITCHES
        .iter()
        .map(|&rule| (Says::Switch(rule), label(rule).text(lang).to_string()))
        .collect()
}

/// How much wider a switch is than its label: its mark, its state and the
/// gaps between the three.
pub(super) const fn extra_width() -> f32 {
    MARK_W + CAP_GAP + STATE_W + CAP_GAP
}

/// What each switch is called on the shelf: shorter than its row in the
/// settings, which the hint names.
const fn label(rule: AutoRule) -> Phrase {
    match rule {
        AutoRule::SkipOpponentTurns => Phrase::AutoPassTurnsSwitch,
        _ => Phrase::AutoPassStackSwitch,
    }
}

/// What each switch says under the pointer.
const fn hint(rule: AutoRule) -> Phrase {
    match rule {
        AutoRule::SkipOpponentTurns => Phrase::AutoPassTurnsHint,
        _ => Phrase::AutoPassStackHint,
    }
}

/// One switch: its mark, its label and its state, the height of an answer
/// so the row neither grows nor shrinks when the answers come back.
pub(super) fn switch(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    controls: Controls,
    (rule, label): (AutoRule, &str),
    on: bool,
) -> Entity {
    let icon = mark_cell(commands, fonts, rule, lit(on));
    let button = frame(commands, fonts, controls, icon, (label, None), on);
    commands.entity(button).insert((
        ShelfSwitch(rule),
        crate::hud::Hint(hint(rule).text(lang).to_string()),
    ));
    button
}

/// The switch beside a question's answers (`crate::recall`): remember what
/// is answered here. The same drawing as the other two, so what is on looks
/// on; the press is an answer button's, because it stands in a question of
/// this seat's own.
pub(super) fn remember(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    controls: Controls,
    (label, cap): (&str, Option<&str>),
    on: bool,
) -> Entity {
    let icon = cell(commands, MARK_W);
    let mark = icon_glyph(commands, fonts, glyph::BOOKMARK, MARK_PT, lit(on));
    commands.entity(icon).add_child(mark);
    let button = frame(commands, fonts, controls, icon, (label, cap), on);
    commands.entity(button).insert((
        PromptButton {
            action: PromptAction::Remember,
            decision_id: None,
        },
        crate::ui_button::UiButton,
        crate::hud::Hint(Phrase::RecallChipHint.text(lang).to_string()),
    ));
    button
}

/// The ink of a switch's marks.
const fn lit(on: bool) -> Color {
    if on {
        palette::CANDLE
    } else {
        palette::LEDGE_SOFT
    }
}

/// A switch's body: its mark, its label with the key it answers to, and its
/// state.
fn frame(
    commands: &mut Commands,
    fonts: &UiFonts,
    controls: Controls,
    icon: Entity,
    (label, cap): (&str, Option<&str>),
    on: bool,
) -> Entity {
    // On: the shelf's dark key with a candle edge and candle marks, "this
    // is live". Off: a ghost, a hairline and the quiet ink of the row.
    let (fill, edge, ink) = if on {
        (palette::DOCK_GROUND, palette::CANDLE, palette::DOCK_INK)
    } else {
        (Color::NONE, palette::DIALOG_LINE, palette::LEDGE_SOFT)
    };
    let height = if controls.gestures {
        controls.hit
    } else {
        BUTTON_H
    };
    let size = controls.size(LABEL_PT);
    let button = commands
        .spawn((
            Node {
                height: px(height),
                flex_shrink: 1.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(CAP_GAP),
                padding: UiRect::axes(px(BUTTON_PAD_X), px(BUTTON_PAD_Y)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(if controls.gestures { 7 } else { 4 })),
                ..default()
            },
            BackgroundColor(fill),
            BorderColor::all(edge),
            if on {
                Feel::new(palette::DOCK_GROUND)
            } else {
                Feel::rising_to(Color::NONE, palette::DIALOG_LIT)
            },
        ))
        .id();
    let words = commands
        .spawn((
            Text::new(label),
            tf_bold(fonts, size),
            TextLayout::no_wrap(),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    let state = cell(commands, STATE_W);
    let toggle = icon_glyph(
        commands,
        fonts,
        if on { TOGGLE_ON } else { TOGGLE_OFF },
        MARK_PT + 2.0,
        lit(on),
    );
    commands.entity(state).add_child(toggle);
    if let Some(legend) = cap {
        let (fill, edge, ink) = Weight::Secondary.cap_colours();
        let key = keycap(commands, fonts, legend, fill, ink, edge, CAP_PT);
        commands.entity(button).add_child(key);
    }
    commands.entity(button).add_children(&[icon, words, state]);
    button
}

/// A fixed-width box a mark stands centred in, so a lit and an unlit
/// switch are the same width.
fn cell(commands: &mut Commands, width: f32) -> Entity {
    commands
        .spawn((
            Node {
                width: px(width),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// One glyph of the icon face.
fn icon_glyph(commands: &mut Commands, fonts: &UiFonts, mark: char, pt: f32, ink: Color) -> Entity {
    commands
        .spawn((
            Text::new(mark.to_string()),
            table_icon_tf(fonts, mark, pt),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id()
}

/// The switch's own mark in its cell: the stack's carries a small
/// forward-fast on its corner, the turns' is the forward-fast alone.
fn mark_cell(commands: &mut Commands, fonts: &UiFonts, rule: AutoRule, ink: Color) -> Entity {
    let icon = cell(commands, MARK_W);
    let main = icon_glyph(commands, fonts, mark(rule), MARK_PT, ink);
    commands.entity(icon).add_child(main);
    if rule == AutoRule::PassStack {
        let arrow = icon_glyph(commands, fonts, FORWARD_FAST, 7.0, ink);
        commands.entity(arrow).insert(Node {
            position_type: PositionType::Absolute,
            right: px(-3),
            bottom: px(-2),
            ..default()
        });
        commands.entity(icon).add_child(arrow);
    }
    icon
}

/// Flips a switch on its press (the module's doc says why not its click),
/// a primary press only. A sheet or a menu standing over the shelf takes
/// the press itself, so nothing else has to be asked here.
pub fn press_switches(
    mut presses: MessageReader<PointerPress>,
    switches: Query<&ShelfSwitch>,
    parents: Query<&ChildOf>,
    mut prefs: ResMut<crate::prefs::Prefs>,
) {
    for press in presses.read() {
        if press.button != PointerButton::Primary {
            continue;
        }
        if let Some(&ShelfSwitch(rule)) =
            crate::input::find_in_lineage(press.entity, &switches, &parents)
        {
            rule.toggle(&mut prefs.edit().auto);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::{Interaction, test_support::ViewBuilder};
    use baylee_core::ids::PlayerId;
    use baylee_engine::choice::{LegalActions, Pending};

    /// A five-seat table, priority with `player`.
    fn table(player: u8) -> Duel {
        let view = ViewBuilder::new(5).build();
        let me = view.seat;
        Duel {
            interaction: Some(Interaction::new(
                Pending::Priority {
                    player: PlayerId::new(player),
                    legal: Box::new(LegalActions::default()),
                },
                me,
            )),
            view: Some(view),
            ..Duel::default()
        }
    }

    #[test]
    fn the_switches_stand_only_while_nobody_asks_this_seat() {
        let theirs = table(1);
        let says: Vec<Says> = switches(&theirs, Lang::En, false, true)
            .into_iter()
            .map(|(says, _)| says)
            .collect();
        assert_eq!(says, SWITCHES.map(Says::Switch));
        for lang in [Lang::En, Lang::De] {
            let labels: Vec<String> = switches(&theirs, lang, false, true)
                .into_iter()
                .map(|(_, label)| label)
                .collect();
            assert_eq!(
                labels,
                [
                    Phrase::AutoPassTurnsSwitch.text(lang).to_string(),
                    Phrase::AutoPassStackSwitch.text(lang).to_string()
                ]
            );
        }
        // Asked, the row is the question's; over, a spectator's, a replay's
        // and an empty table's, there is nothing to pass.
        assert!(switches(&table(0), Lang::En, false, false).is_empty());
        assert!(switches(&theirs, Lang::En, true, true).is_empty());
        let watching = Duel {
            watching: true,
            ..table(1)
        };
        assert!(switches(&watching, Lang::En, false, true).is_empty());
        assert!(switches(&Duel::default(), Lang::En, false, true).is_empty());
    }

    /// A press flips the account's own standing order, the one the
    /// settings draw; a secondary press does nothing.
    #[test]
    fn a_press_flips_the_switch_the_settings_draw() {
        use bevy::picking::backend::HitData;
        use bevy::picking::pointer::{Location, PointerId};
        let mut app = App::new();
        app.add_message::<PointerPress>()
            .init_resource::<crate::prefs::Prefs>()
            .add_systems(Update, press_switches);
        let switch = app.world_mut().spawn(ShelfSwitch(AutoRule::PassStack)).id();
        let label = app.world_mut().spawn(ChildOf(switch)).id();
        let press = |app: &mut App, button| {
            app.world_mut().write_message(crate::test_pointer::aim(
                PointerId::Mouse,
                Location {
                    target: bevy::camera::NormalizedRenderTarget::TextureView(
                        bevy::camera::ManualTextureViewHandle(1),
                    ),
                    position: Vec2::new(10., 10.),
                },
                crate::test_pointer::Press {
                    button,
                    hit: HitData::new(label, 0., None, None),
                    count: 1,
                },
                label,
            ));
            app.update();
            app.world()
                .resource::<crate::prefs::Prefs>()
                .auto()
                .pass_stack
        };
        assert!(press(&mut app, PointerButton::Primary));
        assert!(
            press(&mut app, PointerButton::Secondary),
            "a secondary press changes nothing"
        );
        assert!(!press(&mut app, PointerButton::Primary));
        assert!(
            !app.world()
                .resource::<crate::prefs::Prefs>()
                .auto()
                .skip_opponent_turns
        );
    }

    /// The switches stand in the answers' place at the answers' height:
    /// the shelf neither grows nor moves when the question comes, and the
    /// row redraws when a switch is flipped from anywhere.
    #[test]
    fn the_switches_take_the_answers_place_without_moving_the_shelf() {
        use crate::shellkit::header::testing::{bounds, layout_app};
        let (mut app, fonts) = layout_app();
        app.insert_resource(table(1))
            .insert_resource(fonts)
            .insert_resource(UiScale(1.))
            .init_resource::<LedgeRevision>()
            .init_resource::<LedgeLayout>()
            .init_resource::<crate::settings::ClientSettings>()
            .init_resource::<crate::prefs::Prefs>()
            .init_resource::<crate::cardtext::CardTexts>()
            .add_systems(Update, sync_ledge);
        app.world_mut().spawn(Window {
            resolution: bevy::window::WindowResolution::new(1440, 900)
                .with_scale_factor_override(1.),
            ..default()
        });
        let mut commands = app.world_mut().commands();
        let frame = commands
            .spawn(Node {
                width: px(1440.),
                height: px(900.),
                ..default()
            })
            .id();
        let shelf = spawn_ledge(&mut commands, None);
        commands.entity(frame).add_child(shelf);
        app.world_mut().flush();
        for _ in 0..3 {
            app.update();
        }
        let world = app.world_mut();
        let shelf_then = bounds(world, shelf);
        let mut switches = world.query::<(Entity, &ShelfSwitch)>();
        let standing: Vec<(Entity, AutoRule)> =
            switches.iter(world).map(|(e, s)| (e, s.0)).collect();
        assert_eq!(standing.len(), 2);
        let heights: Vec<f32> = standing
            .iter()
            .map(|(e, _)| bounds(world, *e).height())
            .collect();
        for (entity, _) in &standing {
            assert!(bounds(world, *entity).max.y <= shelf_then.max.y);
        }
        // Flipped from the settings: the row redraws, lit.
        app.world_mut()
            .resource_mut::<crate::prefs::Prefs>()
            .edit()
            .auto
            .pass_stack = true;
        app.update();
        let world = app.world_mut();
        let lit: Vec<bool> = world
            .query::<(&ShelfSwitch, &BorderColor)>()
            .iter(world)
            .map(|(s, border)| (s.0 == AutoRule::PassStack, border.top == palette::CANDLE))
            .map(|(stack, candle)| stack == candle)
            .collect();
        assert_eq!(lit, [true, true], "only the stack switch is lit");
        // Asked: the answers stand where the switches stood.
        *app.world_mut().resource_mut::<Duel>() = table(0);
        app.update();
        app.update();
        let world = app.world_mut();
        assert_eq!(world.query::<&ShelfSwitch>().iter(world).count(), 0);
        let answer = world
            .query::<(Entity, &PromptButton)>()
            .iter(world)
            .next()
            .map(|(e, _)| e)
            .expect("the pass");
        assert!((bounds(world, answer).height() - heights[0]).abs() < 0.5);
        assert_eq!(bounds(world, shelf), shelf_then);
    }
}

#[cfg(test)]
mod fit {
    use super::*;

    /// The longest row the switches stand in, a running hold's way out and
    /// both switches, fits beside the hand's tools and the burger on a
    /// 1280 window in every language, the sentence given up first as for
    /// any question (`ledge::arrange`).
    #[test]
    fn the_switches_fit_a_1280_shelf_in_every_language() {
        let prefs = crate::prefs::Prefs::default();
        for lang in Lang::ALL {
            let mut answers = vec![(
                Says::Command(super::super::MenuAction::ReleaseHold),
                Phrase::HoldRelease.text(lang).to_string(),
            )];
            answers.extend(
                SWITCHES.map(|rule| (Says::Switch(rule), label(rule).text(lang).to_string())),
            );
            let caps = keys_for(&prefs, &answers, false, true);
            let bare = mid_width(None, Clock::None, &answers, &caps);
            let room = 1280.0
                - tools_reserved(1280)
                - RIGHT_RESERVED
                - 2.0 * baylee_client_core::ledge::COLUMN_GAP;
            assert!(bare <= room, "{lang:?}: {bare} > {room}");
        }
    }
}
