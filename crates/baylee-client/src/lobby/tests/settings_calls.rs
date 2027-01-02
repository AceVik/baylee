//! The settings' page about calls: its devices, its level and its switches.
use super::settings::settings_at;
use super::*;
use crate::lobby::menus::ShellMenu;
use crate::settings::ClientSettings;
use crate::settingsui::calls::CallsPress;
use crate::social::call::state::{Device, Devices, Kind, Press as Ask};
use baylee_client_core::calls::{CallSettings, Callers};
use baylee_client_core::settings_map::Section;

const fn on(what: CallsPress) -> Press {
    Press::Settings(SettingsPress::Call(what))
}

fn page() -> App {
    let mut app = settings_at(Section::Calls);
    app.add_message::<Ask>();
    let device = |id: &str, name: &str| Device {
        id: id.into(),
        name: name.into(),
    };
    app.insert_resource(Devices {
        microphones: vec![device("m1", "Built in"), device("m2", "On the desk")],
        ..default()
    });
    app.update();
    app.update();
    app
}

fn kept(app: &App) -> CallSettings {
    app.world().resource::<ClientSettings>().calls.clone()
}

fn asked(app: &mut App) -> Vec<Ask> {
    let mut asked = app.world_mut().resource_mut::<Messages<Ask>>();
    asked.drain().collect()
}

#[test]
fn a_microphone_is_chosen_from_its_list_and_kept_when_it_is_gone() {
    let mut app = page();
    let menu = Press::Shared(SharedPress::OpenMenu(ShellMenu::CallDevice(
        Kind::Microphone,
    )));
    press(&mut app, menu);
    let said = labels(&mut app);
    for name in ["System default", "Built in", "On the desk"] {
        assert!(said.iter().any(|l| l == name), "{name}: {said:?}");
    }
    press(&mut app, on(CallsPress::Pick(Kind::Microphone, 2)));
    assert_eq!(kept(&app).microphone.as_deref(), Some("m2"));
    // Pulled out, it stays the choice, and the page says that it is not there.
    app.world_mut()
        .resource_mut::<Devices>()
        .microphones
        .clear();
    app.update();
    app.update();
    assert_eq!(kept(&app).microphone.as_deref(), Some("m2"));
    let said = labels(&mut app);
    assert!(
        said.iter().any(|l| l.starts_with("Not connected")),
        "{said:?}"
    );
    press(&mut app, menu);
    press(&mut app, on(CallsPress::Pick(Kind::Microphone, 0)));
    assert_eq!(kept(&app).microphone, None);
}

#[test]
fn the_microphone_is_open_only_while_its_level_is_looked_at() {
    let mut app = page();
    assert_eq!(asked(&mut app), []);
    press(&mut app, on(CallsPress::Listen));
    app.update();
    assert_eq!(asked(&mut app), [Ask::Listen(true)]);
    press(&mut app, on(CallsPress::Listen));
    app.update();
    assert_eq!(asked(&mut app), [Ask::Listen(false)]);
    press(&mut app, on(CallsPress::Listen));
    app.update();
    asked(&mut app);
    // Another page closes it, and says so once.
    press(
        &mut app,
        Press::Settings(SettingsPress::Section(Section::Audio)),
    );
    app.update();
    assert_eq!(asked(&mut app), [Ask::Listen(false)]);
    app.update();
    assert_eq!(asked(&mut app), []);
}

#[test]
fn the_switches_of_a_call_are_pressed_saved_and_reset() {
    let mut app = page();
    for what in [
        CallsPress::QuietNoise,
        CallsPress::Headphones,
        CallsPress::Ring,
        CallsPress::Callers(Callers::Nobody),
        CallsPress::Relayed,
    ] {
        press(&mut app, on(what));
    }
    let now = kept(&app);
    assert!(!now.quiet_noise && now.headphones && !now.ring);
    let account = |app: &App| {
        let chat = &app.world().resource::<crate::prefs::Prefs>().all().chat;
        (chat.callers, chat.calls_relayed)
    };
    assert_eq!(account(&app), (Callers::Nobody, true));
    press(
        &mut app,
        Press::Settings(SettingsPress::ResetSection(Section::Calls)),
    );
    press(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
    assert_eq!(kept(&app), CallSettings::default());
    assert_eq!(account(&app), (Callers::Friends, false));
}
