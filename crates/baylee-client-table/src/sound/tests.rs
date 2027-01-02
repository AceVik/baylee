use super::*;
use baylee_client_core::interaction::Outcome;
use bevy::audio::{AudioSource, Decodable as _};

/// What [`watch`] saw on the frame that just ran.
///
/// "Did this frame mark the duel dirty" can only be asked from *inside*
/// the frame. `App::update` ends with `World::clear_trackers`, which moves
/// `last_change_tick` past every write the update made, so a `Ref<Duel>`
/// taken afterwards answers `false` whatever the systems did — the first
/// draft of the counter-test below asked from outside and passed with the
/// early return deleted.
#[derive(Resource, Default)]
struct Dirtied(bool);

/// Runs after [`play_the_cues`] and records whether it moved the tick.
fn watch(duel: Res<Duel>, mut dirtied: ResMut<Dirtied>) {
    dirtied.0 = duel.is_changed();
}

fn app() -> App {
    let mut app = App::new();
    app.init_resource::<Duel>()
        .init_resource::<Dirtied>()
        .add_systems(Update, (play_the_cues, watch).chain());
    app
}

/// The drain is wired, which is the thing worth saying about a sink:
/// "decided but never drained" is a queue that grows for the length of a
/// game.
#[test]
fn a_decided_cue_is_drained_by_the_frame_after_it() {
    let mut app = app();
    app.world_mut()
        .resource_mut::<Duel>()
        .cues
        .note_ending(Outcome::YouLost);
    assert_eq!(
        app.world().resource::<Duel>().cues.pending(),
        [Beat::once(Cue::GameLost)]
    );
    app.update();
    let duel = app.world().resource::<Duel>();
    assert!(duel.cues.pending().is_empty(), "the queue was drained");
    assert_eq!(
        duel.cues.last(),
        Some(Beat::once(Cue::GameLost)),
        "and remembered"
    );
}

/// The counter-test for the early return: a frame with nothing to say
/// must not report the duel as having changed, or every reader that
/// watches the resource rebuilds on every frame of a quiet game.
///
/// The second half is the counter-test's own counter-test. A watcher that
/// can never see dirt would pass the first assertion however wrong the
/// system was, so the cue goes in through `bypass_change_detection` —
/// leaving [`play_the_cues`] as the only thing that can have moved the
/// tick on the frame after it.
#[test]
fn a_silent_frame_does_not_touch_the_duel() {
    let mut app = app();
    // `init_resource` marked it; that is not a frame's doing.
    app.update();
    app.update();
    assert!(
        !app.world().resource::<Dirtied>().0,
        "a frame with no cues in it marked the whole duel dirty"
    );

    app.world_mut()
        .resource_mut::<Duel>()
        .bypass_change_detection()
        .cues
        .note_refusal();
    app.update();
    assert!(
        app.world().resource::<Dirtied>().0,
        "the watcher never sees dirt, so the assertion above proves nothing"
    );
}

/// A client with no device still decides, drains and remembers.
///
/// The headless case, and the reason both resources are `Option` in the
/// system's signature.
#[test]
fn a_client_with_no_device_still_drains() {
    let mut app = app();
    app.world_mut().resource_mut::<Duel>().cues.note_refusal();
    app.update();
    let duel = app.world().resource::<Duel>();
    assert!(duel.cues.pending().is_empty());
    assert_eq!(duel.cues.last(), Some(Beat::once(Cue::Refused)));
}

/// An app that voices and plays the cues under these device settings.
fn sink(settings: crate::settings::ClientSettings) -> App {
    let mut app = App::new();
    app.add_plugins(bevy::asset::AssetPlugin::default())
        .init_asset::<Recording>()
        .init_resource::<Duel>()
        .init_resource::<Prefs>()
        .insert_resource(settings)
        .add_systems(Startup, voice_the_cues)
        .add_systems(Update, play_the_cues);
    app.update();
    app
}

fn players(app: &mut App) -> usize {
    app.world_mut()
        .query::<&AudioPlayer<Recording>>()
        .iter(app.world())
        .count()
}

/// WT4: the priority cue's own switch (D22). Off, the cue is decided and
/// reported and nothing plays; the cycle still moves.
#[test]
fn the_priority_cue_switched_off_is_decided_and_not_played() {
    let mut settings = crate::settings::ClientSettings::default();
    settings.audio.priority_cue = false;
    let mut app = sink(settings);
    app.world_mut()
        .resource_mut::<Duel>()
        .cues
        .note_question(true);
    app.update();
    let last = app.world().resource::<Duel>().cues.last().map(|b| b.cue);
    assert_eq!(last, Some(Cue::YourMove), "decided and reported");
    assert_eq!(players(&mut app), 0, "and nothing played");
    assert_eq!(app.world().resource::<Voices>().priority_cycle, 1);
    // Every other cue still plays under the switch.
    app.world_mut().resource_mut::<Duel>().cues.note_refusal();
    app.update();
    assert_eq!(players(&mut app), 1, "the switch is one cue wide");
}

/// WT4: the music's switch never gates the priority cue.
#[test]
fn the_priority_cue_plays_with_the_music_muted() {
    let mut settings = crate::settings::ClientSettings::default();
    settings.music.set_muted(true);
    let mut app = sink(settings);
    app.world_mut()
        .resource_mut::<Duel>()
        .cues
        .note_question(true);
    app.update();
    assert_eq!(
        players(&mut app),
        1,
        "muted music silenced the priority cue"
    );
}

/// The turn's click goes through the sink now, under this device's game
/// volume: at a game volume of zero it is silent, which the compass's
/// own player never was (DESIGN-v7 §4.1's bug).
#[test]
fn the_turn_click_obeys_the_devices_volume() {
    let mut settings = crate::settings::ClientSettings::default();
    settings.audio.set_channel(group(Cue::TurnPassed), 0.0);
    let mut app = sink(settings);
    let mut duel = app.world_mut().resource_mut::<Duel>();
    duel.cues.note_turn(baylee_core::ids::PlayerId::new(0), 1);
    duel.cues.note_turn(baylee_core::ids::PlayerId::new(1), 2);
    app.update();
    let last = app.world().resource::<Duel>().cues.last().map(|b| b.cue);
    assert_eq!(last, Some(Cue::TurnPassed));
    assert_eq!(players(&mut app), 0, "the click ignored the game volume");
    let mut app = sink(crate::settings::ClientSettings::default());
    let mut duel = app.world_mut().resource_mut::<Duel>();
    duel.cues.note_turn(baylee_core::ids::PlayerId::new(0), 1);
    duel.cues.note_turn(baylee_core::ids::PlayerId::new(1), 2);
    app.update();
    assert_eq!(players(&mut app), 1, "and at full volume it plays");
}

#[test]
fn silent_priority_and_refusals_never_load_or_duck() {
    let mut app = sink(ClientSettings::default());
    app.init_resource::<Duck>();
    app.world_mut().resource_mut::<Prefs>().edit().sound = Loudness::Off;
    let mut duel = app.world_mut().resource_mut::<Duel>();
    duel.cues.note_refusal();
    duel.cues.note_question(true);
    app.update();
    let voices = app.world().resource::<Voices>();
    assert_eq!(voices.priority_cycle, 1);
    assert!(voices.handles.is_empty());
    assert!((app.world_mut().resource_mut::<Duck>().advance(0.1) - 1.0).abs() < 1e-6);
    assert_eq!(players(&mut app), 0);
}

#[test]
fn muting_a_group_frees_room_for_the_others_and_never_ducks() {
    let mut settings = ClientSettings::default();
    settings.audio.set_channel(Channel::Battlefield, 0.0);
    let mut app = sink(settings);
    app.init_resource::<Duck>();
    let mut duel = app.world_mut().resource_mut::<Duel>();
    for cue in [Cue::CombatStrike, Cue::MyLifeLost, Cue::TurnPassed] {
        duel.cues.push(cue);
    }
    app.update();
    assert_eq!(players(&mut app), 1);
    assert!(
        app.world()
            .resource::<Voices>()
            .handles
            .contains_key(&Recording(Clip::Turn, Pan::default()))
    );
    assert!((app.world_mut().resource_mut::<Duck>().advance(0.10) - 1.0).abs() < 1e-6);
}

#[test]
fn lowering_music_is_optional_and_does_not_change_effect_levels() {
    for enabled in [false, true] {
        let mut settings = ClientSettings::default();
        settings.audio.lower_music = enabled;
        settings.audio.set_channel(Channel::Interface, 0.5);
        let mut app = sink(settings);
        app.init_resource::<Duck>();
        app.world_mut()
            .resource_mut::<Duel>()
            .cues
            .push(Cue::ClockLow);
        app.update();
        let mut playing = app.world_mut().query::<&PlaybackSettings>();
        let level = playing.single(app.world()).unwrap().volume.to_linear();
        assert!((level - 0.08).abs() < 1e-6);
        let music = app.world_mut().resource_mut::<Duck>().advance(0.10);
        let expected = if enabled { 0.75 } else { 1.0 };
        assert!((music - expected).abs() < 1e-6);
    }
}

#[test]
fn a_small_life_change_is_lighter_than_a_large_blow() {
    let sound = |life| {
        bank::duel(
            Beat {
                life,
                ..Beat::once(Cue::MyLifeLost)
            },
            0,
        )
    };
    let ping = sound(1);
    let blow = sound(9);
    assert!(ping.gain < blow.gain);
    assert!(ping.speed > blow.speed);
    assert_eq!(ping.clip, blow.clip);
}

#[test]
fn a_shared_clip_obeys_the_channel_of_the_action_that_requested_it() {
    let mut settings = ClientSettings::default();
    settings.audio.set_channel(Channel::Chat, 0.0);
    settings.audio.set_channel(Channel::Atmosphere, 0.0);
    let mut app = sink(settings);
    tower::install(&mut app);
    app.add_systems(Update, |mut effects: Effects| {
        effects.chat(&[ChatCue::FriendRequest]);
    });
    app.world_mut()
        .write_message(tower::TowerSound::RewardClaim);
    app.world_mut()
        .write_message(tower::TowerSound::RewardReveal);
    app.update();
    assert_eq!(players(&mut app), 1);
    let mut playing = app.world_mut().query::<&EffectPlayback>();
    let reward = playing.single(app.world()).unwrap();
    assert!(matches!(reward.group, Group::Mixed(Channel::Interface)));
    assert_eq!(reward.voice.clip, Clip::Invite);
}

#[test]
fn consecutive_priority_cues_share_one_recording_and_change_pitch() {
    let mut app = sink(ClientSettings::default());
    assert!(app.world().resource::<Voices>().handles.is_empty());
    for _ in 0..7 {
        app.world_mut()
            .resource_mut::<Duel>()
            .cues
            .push(Cue::YourMove);
        app.update();
    }
    assert_eq!(app.world().resource::<Voices>().handles.len(), 1);
    let mut playing = app.world_mut().query::<&PlaybackSettings>();
    let pitches: std::collections::BTreeSet<_> = playing
        .iter(app.world())
        .map(|s| s.speed.to_bits())
        .collect();
    assert_eq!(pitches.len(), 6);
}

#[test]
fn elimination_uses_one_voice_and_releases_the_verdict_with_the_sheet() {
    let mut app = sink(ClientSettings::default());
    let mut bursts = Bursts::default();
    bursts.sound.strike(25., 100.);
    bursts.sound.strike(75., 100.);
    bursts.result_time_for_test(-0.2);
    app.insert_resource(bursts);
    app.world_mut()
        .resource_mut::<Duel>()
        .cues
        .note_ending(Outcome::YouLost);
    app.update();
    assert_eq!(players(&mut app), 1);
    assert_eq!(
        app.world().resource::<Duel>().cues.last(),
        Some(Beat::once(Cue::GameLost))
    );
    assert!(
        app.world()
            .resource::<Voices>()
            .handles
            .contains_key(&Recording(Clip::ManaBurst, Pan::default()))
    );

    // A neighbouring frame can carry the last seat to go out.
    app.world_mut()
        .resource_mut::<Bursts>()
        .sound
        .strike(95., 100.);
    app.update();
    assert_eq!(players(&mut app), 1);
    app.world_mut()
        .resource_mut::<Bursts>()
        .result_time_for_test(0.1);
    app.update();
    app.update();
    assert_eq!(players(&mut app), 2);
    assert!(
        app.world()
            .resource::<Voices>()
            .handles
            .contains_key(&Recording(Clip::Lose, Pan::default()))
    );

    app.add_systems(Update, |mut effects: Effects| effects.homeward());
    app.update();
    assert_eq!(players(&mut app), 3);
    let voices: Vec<_> = app
        .world_mut()
        .query::<&EffectPlayback>()
        .iter(app.world())
        .collect();
    assert!(
        voices
            .iter()
            .all(|effect| effect.voice.speed.to_bits() == 1_f32.to_bits())
    );
    assert!(voices.iter().map(|effect| effect.voice.gain).sum::<f32>() <= 1.);
    // Both effects sit 8 dB below the original audition mix, even before
    // the account, device and channel levels are applied.
    for (clip, audition) in [(Clip::ManaBurst, 0.40), (Clip::Homeward, 0.14)] {
        let gain = voices
            .iter()
            .find(|effect| effect.voice.clip == clip)
            .expect("recorded effect")
            .voice
            .gain;
        assert!(gain > 0. && gain <= audition * 10_f32.powf(-8. / 20.));
    }
}

#[test]
fn muted_wave_never_loads_or_replays_and_a_solo_loss_pans_to_its_plate() {
    let mut settings = ClientSettings::default();
    settings.audio.muted = true;
    let mut app = sink(settings);
    let mut bursts = Bursts::default();
    bursts.sound.strike(45., 100.);
    bursts.result_time_for_test(-0.1);
    app.insert_resource(bursts);
    app.world_mut()
        .resource_mut::<Duel>()
        .cues
        .note_ending(Outcome::YouLost);
    app.update();
    app.world_mut().resource_mut::<ClientSettings>().audio.muted = false;
    app.world_mut()
        .resource_mut::<Bursts>()
        .result_time_for_test(0.1);
    app.update();
    assert_eq!(players(&mut app), 0);
    assert!(app.world().resource::<Voices>().handles.is_empty());

    app.insert_resource(Bursts::default());
    app.world_mut()
        .resource_mut::<Bursts>()
        .sound
        .strike(10., 100.);
    app.update();
    assert_eq!(players(&mut app), 1);
    assert!(
        app.world()
            .resource::<Voices>()
            .handles
            .contains_key(&Recording(Clip::ManaBurst, Pan::at(10., 100.)))
    );
}

#[test]
fn a_silent_battlefield_preserves_the_atmosphere_route_and_immediate_verdict() {
    let mut settings = ClientSettings::default();
    settings.audio.set_channel(Channel::Battlefield, 0.);
    let mut app = sink(settings);
    let mut bursts = Bursts::default();
    bursts.sound.strike(25., 100.);
    bursts.result_time_for_test(-0.2);
    app.insert_resource(bursts);
    app.world_mut()
        .resource_mut::<Duel>()
        .cues
        .note_ending(Outcome::YouLost);
    app.update();
    assert_eq!(players(&mut app), 1);
    let bank = &app.world().resource::<Voices>().handles;
    assert!(bank.contains_key(&Recording(Clip::Lose, Pan::default())));
    assert_eq!(bank.len(), 1);
}

#[test]
fn every_master_decodes_with_headroom_and_no_discontinuities() {
    for &clip in Clip::ALL {
        let bytes = clip.wav();
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..16], b"WAVEfmt ");
        assert_eq!(&bytes[22..24], &2u16.to_le_bytes());
        assert_eq!(&bytes[24..28], &44100u32.to_le_bytes());
        assert_eq!(&bytes[34..36], &16u16.to_le_bytes());
        assert_eq!(&bytes[36..40], b"data");
        let len = u32::from_le_bytes(bytes[40..44].try_into().unwrap()) as usize;
        assert_eq!(len + 44, bytes.len());
        let decoded = AudioSource {
            bytes: bytes.into(),
        }
        .decoder()
        .count();
        assert_eq!(decoded * 2, len, "{clip:?} truncated");
        assert!((4410..=176_400).contains(&decoded));
        let sample = |p: &[u8]| f32::from(i16::from_le_bytes([p[0], p[1]])) / 32768.;
        let mut peak = 0.0_f32;
        let mut mono = 0.0_f32;
        let mut side = 0.0_f32;
        for pair in bytes[44..].as_chunks::<4>().0 {
            let (left, right) = (sample(pair), sample(&pair[2..]));
            peak = peak.max(left.abs()).max(right.abs());
            mono = mono.max(f32::midpoint(left, right).abs());
            side = side.max((left - right).abs());
        }
        assert!((0.95..0.97).contains(&peak), "{clip:?}: {peak}");
        assert!(side > 0.0 && mono > 0.85 * peak, "{clip:?}");
        assert_eq!(&bytes[44..48], &[0; 4]);
        assert_eq!(&bytes[bytes.len() - 128..], &[0; 128]);
    }
}

#[test]
fn counted_recordings_have_one_gesture_between_every_pair_of_stops() {
    let mut app = sink(ClientSettings::default());
    for cue in [Cue::CardDrawn, Cue::CreatureGrew, Cue::CreatureShrank] {
        let mut previous = 0;
        for count in cue.counts() {
            let beat = Beat::of(cue, count);
            let voice = bank::duel(beat, 0);
            let pcm = &voice.clip.wav()[44..];
            let end = voice
                .stop_ms
                .map_or(pcm.len(), |ms| ms as usize * 441 / 10 * 4);
            assert_eq!(voice.stop_ms.is_none(), count == cue.most());
            assert!(end > previous && end <= pcm.len());
            assert_eq!(&pcm[end - 176..end], &[0; 176], "{cue:?} {count}");
            let signal = pcm[previous..end]
                .as_chunks::<2>()
                .0
                .iter()
                .any(|&p| i16::from_le_bytes(p).unsigned_abs() > 9000);
            assert!(signal, "silent {cue:?} {count}");
            previous = end;
            app.world_mut()
                .resource_mut::<Duel>()
                .cues
                .push_many(cue, count);
            app.update();
        }
    }
    assert_eq!(players(&mut app), 17);
    assert_eq!(app.world().resource::<Voices>().handles.len(), 3);
    assert_eq!(bank::duel(Beat::of(Cue::CardDrawn, 255), 0).stop_ms, None);
}

#[test]
fn every_gameplay_cue_has_a_distinct_audible_voice() {
    let mut seen = Vec::new();
    for cue in Cue::ALL {
        let v = bank::duel(Beat::once(cue), 0);
        let key = (v.clip, v.speed.to_bits());
        assert!(!seen.contains(&key), "{cue:?}");
        assert!((0.10..=0.70).contains(&v.gain));
        seen.push(key);
    }
}

#[test]
fn verdicts_play_alone_and_a_busy_frame_stays_within_budget() {
    for ending in [Cue::GameWon, Cue::GameLost, Cue::GameDrawn] {
        let beats = [Cue::MyLifeLost, Cue::TheirLifeLost, ending].map(Beat::once);
        assert_eq!(
            audible(&beats, AudioMix::default(), 1.),
            [Beat::once(ending)]
        );
    }
    for pair in [
        [Cue::MyLifeLost, Cue::TheirLifeLost],
        [Cue::MyLifeLost, Cue::CardDrawn],
        [Cue::MyLifeLost, Cue::CreatureShrank],
        [Cue::CreatureGrew, Cue::CardDrawn],
        [Cue::CardDrawn, Cue::YourMove],
    ] {
        let beats = pair.map(Beat::once);
        assert_eq!(audible(&beats, AudioMix::default(), 1.), beats);
    }
    let busy = [
        Cue::CardDrawn,
        Cue::MyLifeLost,
        Cue::TheirLifeLost,
        Cue::CreatureShrank,
        Cue::YourMove,
    ]
    .map(Beat::once);
    let kept = audible(&busy, AudioMix::default(), 1.);
    assert!(kept.contains(&Beat::once(Cue::MyLifeLost)));
    assert!(kept.len() < busy.len());
    assert!(kept.iter().map(|b| bank::duel(*b, 0).gain).sum::<f32>() <= 1.0);
}

#[test]
fn chat_has_five_distinct_voices_and_catchup_plays_one() {
    let mut used = Vec::new();
    let cues = [
        ChatCue::Sent,
        ChatCue::Whisper,
        ChatCue::GroupLine,
        ChatCue::Mention,
        ChatCue::FriendRequest,
    ];
    for cue in cues {
        let v = bank::chat(&[cue]).unwrap();
        assert!(!used.contains(&v.clip));
        used.push(v.clip);
    }
    assert!(bank::chat(&[]).is_none());
    assert_eq!(bank::chat(&cues).unwrap().clip, Clip::Mention);
    assert!(
        bank::chat(&[ChatCue::Sent]).unwrap().gain
            < bank::chat(&[ChatCue::GroupLine]).unwrap().gain
    );
}

#[test]
fn chat_and_rewards_share_the_bank_and_drain_bursts_without_replaying() {
    use super::tower::TowerSound;

    let mut app = sink(ClientSettings::default());
    tower::install(&mut app);
    tower::install(&mut app);
    app.add_systems(Update, |mut effects: Effects, mut sent: Local<bool>| {
        if !*sent {
            effects.chat(&[ChatCue::FriendRequest, ChatCue::GroupLine, ChatCue::Sent]);
            *sent = true;
        }
    });
    for event in [
        TowerSound::RewardClaim,
        TowerSound::RewardClaim,
        TowerSound::RewardReveal,
        TowerSound::ItemUse,
    ] {
        app.world_mut().write_message(event);
    }
    app.update();
    assert_eq!(players(&mut app), 3, "one notification and two reward cues");
    let bank = &app.world().resource::<Voices>().handles;
    assert_eq!(bank.len(), 2, "the friend and claim cues share a recording");
    assert!(bank.contains_key(&Recording(Clip::Invite, Pan::default())));
    assert!(bank.contains_key(&Recording(Clip::Reward, Pan::default())));
    app.update();
    assert_eq!(players(&mut app), 3, "no queued overflow");

    for channel in [
        Channel::Interface,
        Channel::Chat,
        Channel::Battlefield,
        Channel::Atmosphere,
    ] {
        app.world_mut()
            .resource_mut::<ClientSettings>()
            .audio
            .set_channel(channel, 0.0);
    }
    app.world_mut().write_message(TowerSound::Equip);
    app.add_systems(Update, |mut effects: Effects| {
        effects.chat(&[ChatCue::Sent]);
    });
    app.update();
    assert_eq!(players(&mut app), 3, "both paths honour the device mix");
    assert_eq!(app.world().resource::<Voices>().handles.len(), 2);
}

/// Every place on the lobby's table opens with a sound of its own but for the
/// Tower, whose page brings one, and all of them stay quieter than a duel.
#[test]
fn the_lobbys_things_have_sounds_of_their_own() {
    use baylee_client_core::lobby::home::{Place, Thing};
    let mut used = Vec::new();
    for thing in Thing::ALL {
        let Some(voice) = bank::thing(thing) else {
            assert_eq!(thing, Thing::Place(Place::Tower));
            continue;
        };
        assert!((0.05..=0.2).contains(&voice.gain), "{thing:?}");
        used.push((thing, voice.clip));
    }
    let of = |place| {
        used.iter()
            .find(|(t, _)| *t == Thing::Place(place))
            .map(|(_, c)| *c)
    };
    let places = [Place::Play, Place::Ranked, Place::Profile, Place::Tasks].map(of);
    for (i, clip) in places.iter().enumerate() {
        assert!(clip.is_some() && !places[..i].contains(clip), "{places:?}");
    }
}

/// A thing that opens is one sound, and so is one that refuses.
#[test]
fn a_thing_opens_or_refuses_once() {
    use baylee_client_core::lobby::home::{Place, Thing};
    let mut app = sink(ClientSettings::default());
    app.add_systems(Update, |mut effects: Effects| {
        effects.open(Thing::Place(Place::Play));
        effects.open(Thing::Place(Place::Tower));
        effects.refuse();
    });
    app.update();
    assert_eq!(players(&mut app), 2);
    let bank = &app.world().resource::<Voices>().handles;
    for clip in [Clip::Cards, Clip::Refused] {
        assert!(
            bank.contains_key(&Recording(clip, Pan::default())),
            "{clip:?}"
        );
    }
}

#[test]
fn a_call_rings_behind_other_windows_at_its_own_loudness_and_stops_at_once() {
    let ring = |change: fn(&mut ClientSettings)| {
        let mut settings = ClientSettings::default();
        change(&mut settings);
        CallSound::Ring.gain(settings.audio, Some(&settings))
    };
    let usual = ring(|_| {});
    assert!(usual > 0.);
    // Neither the background nor the groups of sounds touch it.
    assert!((ring(|s| s.audio.mute_in_background = true) - usual).abs() < 1e-6);
    assert!((ring(|s| s.audio.set_channel(Channel::Chat, 0.)) - usual).abs() < 1e-6);
    // Its own switch, its own slider and silence for everything do.
    assert!(ring(|s| s.calls.ring = false).abs() < 1e-6);
    assert!(ring(|s| s.calls.ring_volume = 30) < usual);
    assert!(ring(|s| s.audio.muted = true).abs() < 1e-6);
    // Without the ring one still hears that it rings on the other side.
    let mut quiet = ClientSettings::default();
    quiet.calls.ring = false;
    assert!(CallSound::RingBack.gain(quiet.audio, Some(&quiet)) > 0.);

    let mut app = sink(ClientSettings::default());
    app.add_systems(
        Update,
        (|mut effects: Effects| {
            effects.call(CallSound::Ring);
        })
        .run_if(bevy::ecs::schedule::common_conditions::run_once),
    );
    app.update();
    let world = app.world_mut();
    let (tone, CallTone(sound)) = world.query::<(Entity, &CallTone)>().single(world).unwrap();
    assert_eq!(*sound, CallSound::Ring);
    world.despawn(tone);
    assert_eq!(players(&mut app), 0);
}
