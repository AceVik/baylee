use super::*;
use baylee_world_protocol::{Character, Event, Npc, NpcRole, Snapshot, Words, Zone};
use bevy::audio::{Decodable, Source};

#[test]
fn only_installed_lines_decode_in_the_requested_language() {
    for (cue, german, expected) in [
        ("mira.welcome", true, Line::MiraDe),
        ("mira.welcome", false, Line::MiraEn),
        ("juna.bridge", true, Line::JunaDe),
        ("juna.bridge", false, Line::JunaEn),
    ] {
        assert_eq!(Line::for_cue(cue, german), Some(expected));
        let decoder = expected.source().decoder();
        assert_eq!(decoder.channels().get(), 1);
        assert_eq!(decoder.sample_rate().get(), 32_000);
        let mut peak = 0.0_f32;
        let count = decoder.inspect(|s| peak = peak.max(s.abs())).count();
        assert!((4 * 32_000..11 * 32_000).contains(&count));
        assert!((0.1..0.9).contains(&peak));
    }
    assert_eq!(Line::for_cue("../mira-de.wav", true), None);
    assert_eq!(Line::for_cue("https://example.invalid", false), None);
}

fn village() -> Box<Snapshot> {
    let words = Words {
        de: "Mira".into(),
        en: "Mira".into(),
    };
    Box::new(Snapshot {
        me: Character {
            id: uuid::Uuid::now_v7(),
            revision: 1,
            appearance: default(),
            starter: 0,
            zone: Zone::Town,
            at: default(),
            gold: 0,
            inventory: vec![],
            equipped: vec![],
            completed: vec![],
            active: None,
            won: false,
            earned: false,
            victories: 0,
        },
        actors: vec![],
        npcs: vec![Npc {
            id: 21,
            name: words.clone(),
            role: NpcRole::Guide,
            appearance: default(),
            at: default(),
            dialogue: words,
            voice: Some("mira.welcome".into()),
            offers: vec![],
        }],
        exit: default(),
        quest: None,
        party: vec![],
        invitation: None,
        proposal: None,
        trade: None,
        battling: false,
        paused: false,
    })
}

fn setup() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ClientSettings>()
        .init_resource::<WorldClient>()
        .add_message::<ToggleMusic>();
    install(&mut app);
    app.world_mut()
        .resource_mut::<WorldClient>()
        .apply(Event::View(village()));
    app
}

fn speakers(app: &mut App) -> Vec<Entity> {
    app.update();
    let w = app.world_mut();
    w.query_filtered::<Entity, With<Speaker>>()
        .iter(w)
        .collect()
}

fn approve(app: &mut App) {
    app.world_mut()
        .resource_mut::<WorldClient>()
        .apply(Event::Dialogue(21));
}

#[test]
fn only_a_new_approval_replays_and_leaving_the_world_cancels_the_speaker() {
    let mut app = setup();
    app.init_resource::<Assets<AudioSource>>();
    assert!(speakers(&mut app).is_empty());
    assert!(app.world().resource::<AdventureMix>().active);
    approve(&mut app);
    let first = speakers(&mut app);
    assert_eq!(first.len(), 1);
    app.world_mut()
        .resource_mut::<WorldClient>()
        .apply(Event::View(village()));
    assert_eq!(speakers(&mut app), first);
    // Simulate Bevy expiring the one-shot once its sink finishes.
    app.world_mut().despawn(first[0]);
    assert!(speakers(&mut app).is_empty());
    approve(&mut app);
    assert_eq!(speakers(&mut app).len(), 1);
    assert_eq!(app.world().resource::<Assets<AudioSource>>().len(), 1);
    app.world_mut().resource_mut::<WorldClient>().dialogue = None;
    assert!(speakers(&mut app).is_empty());
    approve(&mut app);
    assert_eq!(speakers(&mut app).len(), 1);
    app.world_mut().remove_resource::<WorldClient>();
    assert!(speakers(&mut app).is_empty());
    assert!(!app.world().resource::<AdventureMix>().active);
}

#[test]
fn background_mute_and_both_account_and_device_levels_apply_to_dialogue() {
    let mut app = setup();
    app.init_resource::<Assets<AudioSource>>()
        .init_resource::<Prefs>();
    let window = app
        .world_mut()
        .spawn((
            PrimaryWindow,
            Window {
                focused: false,
                ..default()
            },
        ))
        .id();
    app.world_mut().resource_mut::<Prefs>().edit().sound = Loudness::Half;
    {
        let mut settings = app.world_mut().resource_mut::<ClientSettings>();
        settings.audio.mute_in_background = true;
        settings.audio.set_channel(Channel::Interface, 0.5);
    }
    approve(&mut app);
    assert!(speakers(&mut app).is_empty());
    app.world_mut().get_mut::<Window>(window).unwrap().focused = true;
    approve(&mut app);
    let active = speakers(&mut app);
    assert_eq!(active.len(), 1);
    let settings = app.world().get::<PlaybackSettings>(active[0]).unwrap();
    assert!((settings.volume.to_linear() - 0.125).abs() < 1e-6);
}

#[test]
fn headless_or_muted_lines_stay_silent_and_do_not_duck_music() {
    let mut app = setup();
    approve(&mut app);
    assert!(speakers(&mut app).is_empty());
    app.init_resource::<Assets<AudioSource>>();
    app.world_mut().resource_mut::<ClientSettings>().audio.muted = true;
    approve(&mut app);
    assert!(speakers(&mut app).is_empty());
    assert!(app.world().resource::<Assets<AudioSource>>().is_empty());
    assert!(app.world().resource::<AdventureMix>().speech.abs() < f32::EPSILON);
    app.world_mut().resource_mut::<ClientSettings>().audio.muted = false;
    assert!(speakers(&mut app).is_empty());
    // Muting the score leaves the spoken text enabled.
    assert!(!crate::settings::store_is_open());
    app.world_mut().write_message(ToggleMusic);
    approve(&mut app);
    assert_eq!(speakers(&mut app).len(), 1);
    assert!(app.world().resource::<ClientSettings>().music.muted());
    app.world_mut().resource_mut::<WorldClient>().phase = Phase::Duel;
    assert!(speakers(&mut app).is_empty());
    assert!(!app.world().resource::<AdventureMix>().active);
}
