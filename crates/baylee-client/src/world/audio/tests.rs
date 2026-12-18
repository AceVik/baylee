use super::*;
use baylee_world_protocol::{Actor, Character, Event, Exit, Npc, NpcRole, Snapshot, Words, Zone};
use bevy::audio::{Decodable, Source};

mod offers;
mod scenery;

#[test]
fn only_installed_lines_decode_in_the_requested_language() {
    let mut keys = std::collections::BTreeSet::new();
    for pair in RECORDINGS {
        assert!(keys.insert(pair.cue), "duplicate cue {}", pair.cue);
        assert!(
            pair.de != pair.en,
            "identical translations for {}",
            pair.cue
        );
        for (german, bytes) in [(true, pair.de), (false, pair.en)] {
            let line = Line::for_cue(pair.cue, german).expect("registered cue");
            let source = line.source();
            assert!(
                source.bytes.as_ref() == bytes,
                "wrong language for {line:?}"
            );
            let decoder = source.decoder();
            assert_eq!(decoder.channels().get(), 1);
            assert_eq!(decoder.sample_rate().get(), 32_000);
            let mut peak = 0.0_f32;
            let count = decoder.inspect(|s| peak = peak.max(s.abs())).count();
            assert!(
                (2 * 32_000..12 * 32_000).contains(&count),
                "{line:?} {count}"
            );
            assert!((0.1..0.9).contains(&peak), "{line:?} {peak}");
        }
    }
    assert_eq!(Line::for_cue("../mira-de.wav", true), None);
    assert_eq!(Line::for_cue("https://example.invalid", false), None);
}

#[test]
fn default_world_voice_keys_are_installed() {
    // The shipped content is a test fixture only. In game the world supplies
    // the cue at run time, and custom realms can always omit it.
    let content: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../baylee-world-engine/content/sonnenhain.json"
    ))
    .unwrap();
    let mut used = std::collections::BTreeSet::new();
    let mut cast = std::collections::BTreeMap::new();
    for zone in ["town", "forest", "dungeon"] {
        for npc in content[zone]["npcs"].as_array().unwrap() {
            // Text-only inhabitants already live in the western regions.
            // Every installed line must still have exactly one owner and
            // every quest speaker must still match its recorded offer.
            if npc["voice"].is_null() {
                continue;
            }
            let cue = npc["voice"].as_str().expect("voice cues are strings");
            cast.insert(npc["id"].as_u64().unwrap(), cue);
            assert!(Line::for_cue(cue, true).is_some(), "{zone} cue {cue}");
            assert!(
                used.insert(cue),
                "{zone} reuses a different NPC’s cue {cue}"
            );
        }
    }
    assert_eq!(used.len(), RECORDINGS.len(), "unreferenced dialogue");
    for quest in content["quests"].as_array().unwrap() {
        let speaker = quest["from"].as_u64().unwrap();
        let id = quest["id"].as_u64().unwrap();
        let offer = OFFERS.iter().find(|line| u64::from(line.id) == id).unwrap();
        assert_eq!(
            offer.recording.cue, cast[&speaker],
            "wrong storyteller for {id}"
        );
        assert!(offer.recording.de != offer.recording.en);
    }
}

fn village() -> Box<Snapshot> {
    let id = uuid::Uuid::now_v7();
    let words = Words {
        de: "Mira".into(),
        en: "Mira".into(),
    };
    Box::new(Snapshot {
        routes: baylee_world_protocol::RegionMap::new([
            (Zone::Town, Zone::Forest),
            (Zone::Forest, Zone::Town),
        ]),
        me: Character {
            id,
            name: "Arin".into(),
            rpg: baylee_world_protocol::rpg::Rpg::default(),
            decks: default(),
            archived_decks: default(),
            met: vec![21],
            tale: vec![],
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
            cards: vec![],
            bag: vec![],
            drops: vec![],
            portal: None,
        },
        actors: vec![Actor {
            id,
            name: "Arin".into(),
            equipped: vec![],
            appearance: default(),
            at: default(),
            busy: false,
        }],
        npcs: vec![Npc {
            id: 21,
            name: words.clone(),
            role: NpcRole::Guide,
            disposition: default(),
            appearance: default(),
            costume: default(),
            equipped: vec![],
            at: default(),
            dialogue: words,
            voice: Some("mira.welcome".into()),
            offers: vec![],
        }],
        exit: default(),
        exits: vec![Exit {
            at: default(),
            edge: default(),
            to: Zone::Forest,
        }],
        scenery: vec![],
        obstacles: vec![],
        enemy_setup: vec![],
        enemy_rpg: vec![],
        quest_zone: None,
        quest: None,
        party: vec![],
        arenas: vec![],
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
fn introductions_play_once_per_hero_and_leaving_the_world_cancels_the_speaker() {
    let mut app = setup();
    app.init_resource::<Assets<AudioSource>>();
    assert!(speakers(&mut app).is_empty());
    assert_eq!(
        app.world().resource::<AdventureMix>().place,
        Some(Place::Adventure)
    );
    approve(&mut app);
    let first = speakers(&mut app);
    assert_eq!(first.len(), 1);
    let refreshed = app.world().resource::<WorldClient>().view.clone().unwrap();
    app.world_mut()
        .resource_mut::<WorldClient>()
        .apply(Event::View(refreshed));
    assert_eq!(speakers(&mut app), first);
    // Simulate Bevy expiring the one-shot once its sink finishes.
    app.world_mut().despawn(first[0]);
    assert!(speakers(&mut app).is_empty());
    approve(&mut app);
    assert!(speakers(&mut app).is_empty());
    app.world_mut().resource_mut::<WorldClient>().dialogue = None;
    assert!(speakers(&mut app).is_empty());
    app.world_mut()
        .resource_mut::<WorldClient>()
        .apply(Event::View(village()));
    approve(&mut app);
    assert_eq!(speakers(&mut app).len(), 1);
    app.world_mut().remove_resource::<WorldClient>();
    assert!(speakers(&mut app).is_empty());
    assert_eq!(app.world().resource::<AdventureMix>().place, None);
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
        settings.audio.set_channel(Channel::Interface, 0.);
        settings.audio.set_effects(0.);
        settings.adventure.dialogue = 50;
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
    assert_eq!(app.world().resource::<AdventureMix>().place, None);
}
