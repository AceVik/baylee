//! A call by keyboard. While there is a call, `Ctrl+Shift` (`Cmd+Shift` on a
//! Mac) with a letter answers it, ends it, and turns the microphone and the
//! camera off and on, wherever the keyboard is: in a text, in the lobby or in
//! a game. Without a call those keys do nothing here.
//!
//! One more letter lets the keyboard walk the call's buttons, as it walks the
//! chat's (`social::window::stops`). Only then, and while the call fills the
//! glass, is any other key the call's: a game is never kept from its own.
use super::{
    Away, Calls, Placed, Press, Sheet, Show, Size, Stage,
    ask::{Asks, Way},
    draw::{Face, Surface, face_of},
    sheet::{Choice, OfTheCall, Open},
};
use crate::{
    shellkit::{
        focus::{self, Activated, Remembered, Stop, TabOrder},
        keys::{command_held, mac},
    },
    social::ChatUi,
    ui_button::UiButton,
};
use bevy::{
    ecs::system::SystemParam,
    input::keyboard::{Key, KeyboardInput},
    input_focus::{FocusCause, InputFocus, InputFocusVisible},
    prelude::*,
    ui::InteractionDisabled,
};

/// What a letter does to a call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Act {
    Answer,
    /// Hang up, decline, or put the end of a call away.
    End,
    Microphone,
    Camera,
    /// Let the keyboard walk the call's buttons, or stop it.
    Walk,
}

const ACTS: [(Act, char, KeyCode); 5] = [
    (Act::Answer, 'A', KeyCode::KeyA),
    (Act::End, 'E', KeyCode::KeyE),
    (Act::Microphone, 'M', KeyCode::KeyM),
    (Act::Camera, 'K', KeyCode::KeyK),
    (Act::Walk, 'C', KeyCode::KeyC),
];

/// The chord as a tooltip writes it.
pub(super) fn chord(act: Act) -> String {
    let letter = ACTS
        .iter()
        .find(|(own, ..)| *own == act)
        .map_or(' ', |a| a.1);
    format!("{}+Shift+{letter}", if mac() { "Cmd" } else { "Ctrl" })
}

/// The act of a key: by the letter it writes, and where a layout writes none
/// of ours, by its place.
fn act_of(key: &Key, code: KeyCode) -> Option<Act> {
    let letter = match key {
        Key::Character(text) => text.chars().next().filter(char::is_ascii_alphabetic),
        _ => None,
    };
    ACTS.iter()
        .find(|(_, own, place)| match letter {
            Some(letter) => letter.eq_ignore_ascii_case(own),
            None => code == *place,
        })
        .map(|(act, ..)| *act)
}

/// What `act` asks of the call as it stands, if anything.
fn asked(act: Act, calls: &Calls) -> Option<Press> {
    let call = calls.call.as_ref()?;
    let talks = matches!(call.stage, Stage::Talking | Stage::Mending);
    match act {
        // Nobody is seen by mistake: the camera has a button and a key.
        Act::Answer if call.stage == Stage::Incoming => Some(Press::Take { film: false }),
        Act::End if call.stage == Stage::Incoming => Some(Press::Decline),
        Act::End if talks || matches!(call.stage, Stage::Outgoing { .. }) => Some(Press::HangUp),
        Act::Microphone if talks && !call.deaf => Some(Press::Mute(!call.own.muted)),
        Act::Camera if talks && !call.blind => Some(Press::Camera(!call.own.camera)),
        _ => None,
    }
}

const ORDER: TabOrder = TabOrder {
    name: "call",
    stops: &["sheet", "tool"],
    modal: true,
};

pub(super) fn install(app: &mut App) {
    focus::register(app, &[&ORDER]);
    app.add_message::<KeyboardInput>()
        .add_message::<Activated>()
        .init_resource::<InputFocus>()
        .init_resource::<InputFocusVisible>()
        .init_resource::<Remembered>();
}

/// Reads the chords, and the keys that are the call's while it has them.
pub(super) fn chords(
    codes: Option<Res<ButtonInput<KeyCode>>>,
    mut typed: MessageReader<KeyboardInput>,
    ui: Option<ResMut<ChatUi>>,
    mut asks: Asks,
    mut calls: ResMut<Calls>,
) {
    let Some(mut ui) = ui else { return };
    let full = calls
        .call
        .as_ref()
        .is_some_and(|call| face_of(call, calls.size, None) == Face::Full);
    if calls.call.is_none() && asks.placed.held.is_none() {
        typed.clear();
        asks.placed.bypass_change_detection().walking = false;
    }
    let held = codes.as_ref().is_some_and(|codes| {
        command_held(codes) && codes.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
    });
    for key in typed
        .read()
        .filter(|key| key.state.is_pressed() && !key.repeat)
    {
        if held {
            let act = act_of(&key.logical_key, key.key_code);
            if act == Some(Act::End) && over(&calls) {
                calls.call = None;
            } else if act == Some(Act::Walk) {
                let placed = asks.placed.bypass_change_detection();
                placed.walking = !placed.walking;
            } else if let Some(press) = act.and_then(|act| asked(act, &calls)) {
                asks.ask(press);
            }
            continue;
        }
        let placed = asks.placed.bypass_change_detection();
        if !(placed.walking || full) {
            continue;
        }
        match key.logical_key {
            Key::Escape => {
                if placed.sheet.take().is_some() {
                    placed.held = None;
                } else if placed.walking {
                    placed.walking = false;
                } else {
                    calls.size = Size::Window;
                }
                ui.swallow = true;
            }
            Key::Tab => placed.walking = true,
            _ => {}
        }
    }
    let holds = asks.placed.walking || full;
    if ui.calling != holds {
        ui.calling = holds;
    }
}

fn over(calls: &Calls) -> bool {
    calls
        .call
        .as_ref()
        .is_some_and(|call| matches!(call.stage, Stage::Over(_)))
}

/// What the keyboard pressed on the surface.
#[derive(SystemParam)]
pub(super) struct Walked<'w, 's> {
    keyed: MessageReader<'w, 's, Activated>,
    presses: Query<'w, 's, &'static Press, With<Stop>>,
    shows: Query<'w, 's, &'static Show, With<Stop>>,
    aways: Query<'w, 's, (), (With<Away>, With<Stop>)>,
}

impl Walked<'_, '_> {
    pub(super) fn read(&mut self) -> (Vec<Press>, Vec<Show>, bool) {
        let (mut presses, mut shows, mut away) = (Vec::new(), Vec::new(), false);
        for at in self.keyed.read().filter(|a| a.by_key).map(|a| a.entity) {
            presses.extend(self.presses.get(at).ok().cloned());
            shows.extend(self.shows.get(at).ok().copied());
            away |= self.aways.contains(at);
        }
        (presses, shows, away)
    }
}

/// What the keyboard pressed in and for the sheet.
#[derive(SystemParam)]
pub(super) struct WalkedSheet<'w, 's> {
    keyed: MessageReader<'w, 's, Activated>,
    opens: Query<'w, 's, &'static Open, With<Stop>>,
    choices: Query<'w, 's, &'static Choice, With<Stop>>,
    ways: Query<'w, 's, &'static Way, With<Stop>>,
}

impl WalkedSheet<'_, '_> {
    pub(super) fn read(&mut self) -> (Vec<Open>, Vec<Choice>, Vec<Way>) {
        let (mut opens, mut choices, mut ways) = (Vec::new(), Vec::new(), Vec::new());
        for at in self.keyed.read().filter(|a| a.by_key).map(|a| a.entity) {
            opens.extend(self.opens.get(at).ok().copied());
            choices.extend(self.choices.get(at).ok().cloned());
            ways.extend(self.ways.get(at).ok().copied());
        }
        (opens, choices, ways)
    }
}

/// The call's buttons are stops while the keyboard walks them, in the order
/// they stand, and none before or after.
pub(super) fn wear(
    mut commands: Commands,
    placed: Res<Placed>,
    roots: Query<(Entity, Has<Surface>), OfTheCall>,
    kids: Query<&Children>,
    buttons: Query<Option<&Stop>, (With<UiButton>, Without<InteractionDisabled>)>,
) {
    for (root, surface) in &roots {
        let id = if surface { "tool" } else { "sheet" };
        let mut at = 0_u8;
        for kid in kids.iter_descendants_depth_first(root) {
            let Ok(worn) = buttons.get(kid) else { continue };
            let stop = Stop::item(ORDER.name, id, at);
            at = at.saturating_add(1);
            if placed.walking && worn != Some(&stop) {
                commands.entity(kid).insert(stop);
            } else if !placed.walking && worn.is_some() {
                commands.entity(kid).remove::<(Stop, Outline)>();
            }
        }
    }
}

/// Puts the cursor on the first button when the walk begins, into a sheet that
/// opens, and back where it was when a surface is drawn anew under it.
pub(super) fn land(
    placed: Res<Placed>,
    stops: Query<(Entity, &Stop), With<UiButton>>,
    mut focus: ResMut<InputFocus>,
    mut visible: ResMut<InputFocusVisible>,
    mut remembered: ResMut<Remembered>,
    // Whether the walk has begun, and what hung from the call then.
    mut landed: Local<(bool, Option<Sheet>)>,
) {
    if !placed.walking {
        landed.0 = false;
        return;
    }
    let own = |stop: &Stop| stop.table == ORDER.name;
    let moved = *landed != (true, placed.sheet);
    if !moved
        && focus
            .get()
            .is_some_and(|at| stops.get(at).is_ok_and(|s| own(s.1)))
    {
        return;
    }
    let first = |id: &str| {
        stops
            .iter()
            .filter(|(_, stop)| own(stop) && stop.id == id)
            .min_by_key(|(_, stop)| stop.item)
    };
    let was = || stops.iter().find(|(_, stop)| Some(**stop) == remembered.0);
    let to = if moved && placed.sheet.is_some() {
        first("sheet")
    } else if moved {
        first("tool")
    } else {
        was().or_else(|| first("tool"))
    };
    if let Some((entity, stop)) = to {
        focus.set(entity, FocusCause::Navigated);
        visible.0 = true;
        remembered.0 = Some(*stop);
        *landed = (true, placed.sheet);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chord_is_the_letter_on_the_key_and_else_its_place() {
        let key = |text: &str| Key::Character(text.into());
        // A French keyboard writes an `m` where others have a `;`.
        assert_eq!(act_of(&key("m"), KeyCode::Semicolon), Some(Act::Microphone));
        assert_eq!(act_of(&key("M"), KeyCode::KeyM), Some(Act::Microphone));
        assert_eq!(act_of(&key(","), KeyCode::KeyM), Some(Act::Microphone));
        assert_eq!(act_of(&key("q"), KeyCode::KeyA), None);
        // A Russian one writes none of them.
        assert_eq!(act_of(&key("ь"), KeyCode::KeyM), Some(Act::Microphone));
        assert_eq!(act_of(&Key::Escape, KeyCode::Escape), None);
    }

    /// A client with a call in `stage`, and no window.
    fn app(stage: Option<Stage>) -> App {
        let mut app = App::new();
        app.add_message::<Press>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ChatUi>()
            .init_resource::<Placed>()
            .insert_resource(Calls {
                call: stage.map(super::super::tests::call),
                ..default()
            })
            .insert_resource({
                // Who has read about the network address is not asked again.
                let mut settings = crate::settings::ClientSettings::default();
                settings.calls.direct = true;
                settings
            });
        install(&mut app);
        app.add_systems(Update, chords);
        app
    }

    fn hit(app: &mut App, chord: bool, code: KeyCode, key: &str) -> Vec<Press> {
        let world = app.world_mut();
        let mut codes = world.resource_mut::<ButtonInput<KeyCode>>();
        codes.release_all();
        if chord {
            codes.press(if mac() {
                KeyCode::SuperLeft
            } else {
                KeyCode::ControlLeft
            });
            codes.press(KeyCode::ShiftLeft);
        }
        world.write_message(KeyboardInput {
            key_code: code,
            logical_key: if code == KeyCode::Escape {
                Key::Escape
            } else {
                Key::Character(key.into())
            },
            state: bevy::input::ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
        let mut asked = app.world_mut().resource_mut::<Messages<Press>>();
        asked.drain().collect()
    }

    #[test]
    fn the_chords_reach_a_call_and_nothing_else_does() {
        let mut talking = app(Some(Stage::Talking));
        let m = (KeyCode::KeyM, "M");
        assert_eq!(hit(&mut talking, true, m.0, m.1), [Press::Mute(true)]);
        assert_eq!(hit(&mut talking, false, m.0, "m"), [], "a letter of a text");
        assert!(!talking.world().resource::<ChatUi>().calling, "the game's");
        assert_eq!(hit(&mut talking, true, KeyCode::KeyE, "E"), [Press::HangUp]);
        assert_eq!(hit(&mut talking, true, KeyCode::KeyA, "A"), []);
        let mut rings = app(Some(Stage::Incoming));
        assert_eq!(
            hit(&mut rings, true, KeyCode::KeyA, "A"),
            [Press::Take { film: false }]
        );
        assert_eq!(hit(&mut rings, true, KeyCode::KeyE, "E"), [Press::Decline]);
        assert_eq!(hit(&mut rings, true, m.0, m.1), [], "nobody is there yet");
        // Nobody is seen because somebody rang with a picture.
        let mut calls = rings.world_mut().resource_mut::<Calls>();
        calls.call.as_mut().unwrap().film = true;
        assert_eq!(
            hit(&mut rings, true, KeyCode::KeyA, "A"),
            [Press::Take { film: false }]
        );
        let mut none = app(None);
        for code in [KeyCode::KeyA, KeyCode::KeyE, KeyCode::KeyC] {
            assert_eq!(hit(&mut none, true, code, "x"), []);
        }
    }

    #[test]
    fn walking_takes_the_keys_and_escape_gives_them_back() {
        let mut app = app(Some(Stage::Talking));
        let calling = |app: &App| app.world().resource::<ChatUi>().calling;
        hit(&mut app, true, KeyCode::KeyC, "C");
        assert!(calling(&app));
        app.world_mut().resource_mut::<Placed>().sheet = Some(Sheet::Devices);
        hit(&mut app, false, KeyCode::Escape, "");
        assert!(calling(&app), "the sheet first");
        assert_eq!(app.world().resource::<Placed>().sheet, None);
        hit(&mut app, false, KeyCode::Escape, "");
        assert!(!calling(&app));
    }
}
