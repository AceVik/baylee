use super::{approve, setup, speakers, village};
use crate::world::audio::{Line, OFFERS, Take};
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{Event, Quest, Words};
use bevy::{
    audio::{Decodable, Source},
    prelude::*,
};

fn quests() -> Vec<Quest> {
    let source: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../baylee-world-engine/content/sonnenhain.json"
    ))
    .unwrap();
    serde_json::from_value(source["quests"].clone()).unwrap()
}

#[test]
fn each_storyteller_reads_the_visible_localised_offer() {
    let mut view = village();
    let mut client = WorldClient::default();
    let campaign = quests();
    assert_eq!(campaign.len(), OFFERS.len());
    for (index, quest) in campaign.into_iter().enumerate() {
        let offer = &OFFERS[index];
        view.npcs[0].id = quest.from;
        view.npcs[0].voice = Some(offer.recording.cue.into());
        view.quest = Some(quest);
        for german in [true, false] {
            client.german = german;
            let line = Line::for_dialogue(&client, &view, &view.npcs[0]).expect("unvoiced offer");
            assert_eq!(
                line,
                Line {
                    take: Take::Offer(index),
                    german
                }
            );
            let source = line.source();
            let expected = if german {
                offer.recording.de
            } else {
                offer.recording.en
            };
            assert!(source.bytes.as_ref() == expected);
            let decoder = source.decoder();
            assert_eq!(decoder.channels().get(), 1);
            assert_eq!(decoder.sample_rate().get(), 32_000);
            let mut peak = 0_f32;
            let count = decoder.inspect(|s| peak = peak.max(s.abs())).count();
            assert!(
                (2 * 32_000..12 * 32_000).contains(&count),
                "{line:?} {count}"
            );
            assert!((0.1..0.9).contains(&peak), "{line:?} {peak}");
        }
        let mut other = view.npcs[0].clone();
        other.voice = Some("jan.boots".into());
        assert_eq!(Line::for_dialogue(&client, &view, &other), None);
        view.quest.as_mut().unwrap().description.en.push('!');
        assert_eq!(Line::for_dialogue(&client, &view, &view.npcs[0]), None);
    }
}

#[test]
fn a_personal_greeting_never_speaks_the_old_introduction() {
    let mut app = setup();
    app.init_resource::<Assets<AudioSource>>();
    let greeting = Words {
        de: "Da bist du ja!".into(),
        en: "There you are!".into(),
    };
    app.world_mut()
        .resource_mut::<WorldClient>()
        .apply(Event::Reunion {
            id: 21,
            greeting: greeting.clone(),
        });
    assert!(speakers(&mut app).is_empty());

    // A turn-in unlocks the very next offer while the conversation is open.
    let mut view = village();
    let mut campaign = quests().into_iter();
    let mut first = campaign.next().unwrap();
    let mut second = campaign.next().unwrap();
    first.to = 21;
    second.from = 21;
    view.me.active = Some(first.id);
    view.npcs[0].voice = Some("juna.bridge".into());
    view.quest = Some(first);
    app.world_mut()
        .resource_mut::<WorldClient>()
        .apply(Event::View(view.clone()));
    approve(&mut app);
    let initial = speakers(&mut app);
    assert_eq!(initial.len(), 1);
    view.me.active = None;
    view.me.completed.push(1);
    view.quest = Some(second);
    app.world_mut()
        .resource_mut::<WorldClient>()
        .apply(Event::View(view));
    let quest = speakers(&mut app);
    assert_eq!(quest.len(), 1);
    assert_ne!(initial, quest);
    app.world_mut()
        .resource_mut::<WorldClient>()
        .apply(Event::Greeting { id: 21, greeting });
    assert_eq!(speakers(&mut app), quest);
}
