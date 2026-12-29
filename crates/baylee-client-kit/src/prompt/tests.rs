use baylee_client_core::padfamily::PadFamily;
use baylee_client_core::padmap::Side;

use super::*;
use crate::controls::{Live, Weight, button};
use crate::fonts::UiFonts;
use crate::metrics::ShellMetrics;
use crate::size::{TextSize, Viewport};

fn app(density: InputClass) -> App {
    let mut app = App::new();
    app.insert_resource(density)
        .insert_resource(Hands::Mouse)
        .init_resource::<PadChoice>()
        .init_resource::<LeadStop>()
        .add_systems(Update, show_prompts);
    app
}

/// Draws with a kit of this layout's sizes.
fn draw<T: Send + Sync + 'static>(app: &mut App, draws: impl FnOnce(&mut Commands, Kit) -> T) -> T {
    let fonts = UiFonts::default();
    let density = *app.world().resource::<InputClass>();
    let kit = Kit {
        fonts: &fonts,
        m: ShellMetrics::of(
            Viewport {
                input: density,
                ..Viewport::desktop(1280.0, 720.0)
            },
            TextSize::default(),
        ),
        language: baylee_client_core::Lang::En,
    };
    let mut queue = bevy::ecs::world::CommandQueue::default();
    let drawn = draws(&mut Commands::new(&mut queue, app.world()), kit);
    queue.apply(app.world_mut());
    drawn
}

/// What a hint shows: the key's cap, the controller's signs or neither.
fn seen(app: &mut App, hint: Entity) -> (bool, Option<String>) {
    app.update();
    let world = app.world();
    let shown = |entity: Entity| {
        world
            .get::<Node>(entity)
            .is_some_and(|node| node.display != Display::None)
    };
    let prompt = *world.get::<Prompt>(hint).expect("a hint");
    let (cap, sign) = (
        prompt.cap.is_some_and(shown),
        prompt.sign.filter(|sign| shown(*sign)),
    );
    assert_eq!(shown(hint), cap || sign.is_some(), "its air goes with it");
    (
        cap,
        sign.map(|sign| world.get::<Text>(sign).expect("a sign").0.clone()),
    )
}

/// The same hint for each hand, and nothing is drawn anew for it.
#[test]
fn a_hint_follows_the_hand_without_being_drawn_again() {
    use crate::glyph::pad::button as sign;
    let mut app = app(InputClass::Pointer);
    let hint = draw(&mut app, |commands, kit| {
        prompt(commands, kit, Some("Esc"), Some(Door::Back.into()))
    })
    .expect("a hint");
    assert_eq!(seen(&mut app, hint), (true, None), "a mouse: the key");
    for (family, place) in [
        (PadFamily::Letters, PadButton::East),
        (PadFamily::Shapes, PadButton::East),
        (PadFamily::LettersRight, PadButton::South),
        (PadFamily::Neutral, PadButton::East),
    ] {
        app.insert_resource(Hands::Pad(family));
        let expected = sign(place, family).to_string();
        assert_eq!(seen(&mut app, hint), (false, Some(expected)), "{family:?}");
    }
    app.insert_resource(PadChoice {
        family: None,
        side: Some(Side::Right),
    });
    let expected = sign(PadButton::South, PadFamily::Neutral).to_string();
    assert_eq!(seen(&mut app, hint), (false, Some(expected)), "swapped");
    app.insert_resource(Hands::Touch);
    assert_eq!(seen(&mut app, hint), (false, None), "a finger");
    app.insert_resource(Hands::Keys);
    assert_eq!(seen(&mut app, hint), (true, None));
}

/// A layout for fingers has no caps, and still names a controller's button.
#[test]
fn a_layout_for_fingers_names_a_controllers_button_and_no_key() {
    let mut app = app(InputClass::Touch);
    let (escape, other) = draw(&mut app, |commands, kit| {
        (
            controls::key_cap(commands, kit, "Esc"),
            controls::key_cap(commands, kit, "F6"),
        )
    });
    assert!(other.is_none(), "nothing could ever stand there");
    let escape = escape.expect("a hint");
    app.insert_resource(Hands::Keys);
    assert_eq!(seen(&mut app, escape), (false, None));
    app.insert_resource(Hands::Pad(PadFamily::Letters));
    assert!(seen(&mut app, escape).1.is_some());
}

/// A button is a screen's answer by its key or by the screen's word, and never
/// by its weight: a chip that is chosen is primary too.
#[test]
fn a_primary_button_alone_is_no_answer() {
    let mut app = app(InputClass::Pointer);
    let mut leads = |keys: Option<&'static str>, live: Live<'static>, marked: bool| {
        let button = draw(&mut app, move |commands, kit| {
            let weight = Weight::Primary;
            if marked {
                button(commands, kit, "Go", weight, live, keys, Lead)
            } else {
                button(commands, kit, "Go", weight, live, keys, ())
            }
        });
        app.update();
        app.world().get::<Lead>(button).is_some()
    };
    assert!(!leads(None, Live::Yes, false));
    assert!(leads(None, Live::Yes, true));
    for keys in ["Enter", "Ctrl+Enter", "Cmd+Enter"] {
        assert!(leads(Some(keys), Live::Yes, false), "{keys}");
        assert!(!leads(Some(keys), Live::No("not yet"), false), "{keys}");
    }
    for keys in ["Esc", "/", "Shift+Enter"] {
        assert!(!leads(Some(keys), Live::Yes, false), "{keys}");
    }
}

/// The send button's picture stands on the one control it presses.
#[test]
fn only_the_lead_control_wears_the_send_button() {
    let mut app = app(InputClass::Pointer);
    let mut primary = || {
        draw(&mut app, |commands, kit| {
            button(
                commands,
                kit,
                "Create",
                Weight::Primary,
                Live::Yes,
                None,
                Lead,
            )
        })
    };
    let (one, two) = (primary(), primary());
    app.update();
    let world = app.world_mut();
    let hints: Vec<(Entity, Entity)> = world
        .query::<(Entity, &Leads)>()
        .iter(world)
        .map(|(hint, leads)| (leads.0, hint))
        .collect();
    let hint = |of: Entity| hints.iter().find(|(c, _)| *c == of).expect("its hint").1;
    assert!(world.get::<Lead>(one).is_some());
    app.insert_resource(Hands::Pad(PadFamily::Letters));
    assert_eq!(seen(&mut app, hint(one)), (false, None), "none leads yet");
    app.insert_resource(LeadStop(Some(two)));
    assert!(seen(&mut app, hint(two)).1.is_some());
    assert_eq!(seen(&mut app, hint(one)), (false, None));
    app.insert_resource(Hands::Mouse);
    assert_eq!(seen(&mut app, hint(two)), (false, None), "it has no key");
}
