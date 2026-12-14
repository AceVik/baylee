use super::*;
use baylee_world_protocol::{Appearance, Point};
use serde_json::json;

fn hero() -> Character {
    let mut hero = progression::create(Appearance::default(), 0, Point::default()).unwrap();
    hero.name = "PrivateHero".into();
    hero
}

/// One operator-initiated probe using only an authored speaker and a synthetic hero.
#[tokio::test]
#[ignore = "one paid DeepSeek request, requires explicit operator opt-in"]
async fn live_deepseek_greeting() {
    assert_eq!(
        std::env::var("BAYLEE_TEST_LIVE_DIALOGUE").as_deref(),
        Ok("1")
    );
    let world = World::builtin().unwrap();
    let facts = Context::new(&world, &hero(), 1, Meeting::First, 0).unwrap();
    let model = Model::configured("deepseek:deepseek-v4-pro".into()).unwrap();
    let words = write(model, facts)
        .await
        .expect("no valid bilingual greeting");
    assert!(!words.de.is_empty() && !words.en.is_empty());
}

#[test]
fn dialogue_and_epilogues_share_one_allowance_and_clicks_cannot_recharge_it() {
    let mut writer = Writer::configure("deepseek:deepseek-v4-pro".into(), Some("3"), |_| {
        Ok(Model::local("fixture".into()).unwrap())
    })
    .unwrap();
    let now = Instant::now();
    let mut speaker = Visit::default();
    assert!(speaker.reserve(&mut writer, Meeting::First, now).is_some());
    speaker.close();
    assert!(speaker.reserve(&mut writer, Meeting::Return, now).is_none());
    assert_eq!(writer.remaining, Some(2));
    assert!(writer.reserve().is_some());
    assert!(
        speaker
            .reserve(&mut writer, Meeting::Handover, now)
            .is_some()
    );
    assert!(
        speaker
            .reserve(&mut writer, Meeting::Return, now + COOLDOWN)
            .is_none()
    );
    assert_eq!(writer.remaining, Some(0));
}

#[test]
fn context_shares_only_the_speakers_own_authored_history() {
    let world = World::builtin().unwrap();
    let mut hero = hero();
    let first = &world.quests()[0];
    hero.completed.push(first.id);
    let facts = Context::new(&world, &hero, first.to, Meeting::Handover, 1).unwrap();
    let payload = serde_json::to_value(facts).unwrap();
    assert_eq!(payload["remembered"]["de"], first.title.de);
    assert_eq!(payload["moment"], "ThankfulWithOffer");
    assert!(payload["personality"]["en"].is_string());
    assert!(payload["history"]["de"].is_string());
    let encoded = payload.to_string();
    assert!(!encoded.contains(&hero.name));
    assert!(!encoded.contains(&hero.id.to_string()));
    assert!(payload.get("inventory").is_none());
    assert!(payload.get("gold").is_none());
    let unrelated = Context::new(&world, &hero, 3, Meeting::Return, 0).unwrap();
    assert!(serde_json::to_value(unrelated).unwrap()["remembered"].is_null());
    hero.completed = world.quests().iter().map(|q| q.id).collect();
    crate::story::finish_campaign(&world, &mut hero);
    let start = hero.tale[0].from;
    hero.tale[0].title.de = "PrivateEpilogue".to_owned();
    let personal = Context::new(&world, &hero, start, Meeting::Return, 0).unwrap();
    assert!(
        !serde_json::to_string(&personal)
            .unwrap()
            .contains("PrivateEpilogue")
    );
}

#[test]
fn only_bounded_bilingual_plain_speech_is_accepted() {
    let original = json!({"de":"Endlich bist du da, Abenteurer!", "en":"You made it, adventurer!"});
    assert!(approve(&original.to_string()).is_some());
    for bad in [
        "",
        "hi\n",
        "[laughs] Ja!",
        "Hallo\u{202e}",
        "example.com",
        "<b>Danke</b>",
        &"a".repeat(116),
    ] {
        let mut reply = original.clone();
        reply["de"] = json!(bad);
        assert!(approve(&reply.to_string()).is_none());
    }
    let mut forged = original;
    forged["gold"] = json!(999);
    assert!(approve(&forged.to_string()).is_none());
    assert!(approve(r#"{"de":"Hallo"}"#).is_none());
}

#[test]
fn repeated_visits_vary_without_a_model_and_a_handover_advances_once() {
    let world = World::builtin().unwrap();
    let mut hero = hero();
    let first = &world.quests()[0];
    let mut writer = Writer::default();
    let mut planner = Planner::new(&mut writer);
    let session = Uuid::now_v7();
    let now = Instant::now();
    let mut last = None;
    for _ in 0..6 {
        let Event::Reunion { greeting, .. } =
            planner.greet(&world, &hero, session, first.from, Meeting::Return, now)
        else {
            panic!("missing line")
        };
        assert_ne!(last.as_ref(), Some(&greeting));
        last = Some(greeting);
        planner.end_dialogue(session, first.from);
    }
    progression::accept(&mut hero, first).unwrap();
    planner.greet(&world, &hero, session, first.to, Meeting::First, now);
    progression::complete(&mut hero, first).unwrap();
    let reply = planner.greet(&world, &hero, session, first.to, Meeting::Handover, now);
    assert!(matches!(reply, Event::Greeting { id, .. } if id == first.to));
    assert_eq!(progression::quest(&world, &hero).unwrap().from, first.to);
    assert!(hero.active.is_none());
    assert!(progression::complete(&mut hero, first).is_err());
    planner.end_dialogue(session, first.from);
    assert!(planner.talking(session, first.to));
    planner.end_dialogue(session, first.to);
    assert!(!planner.talking(session, first.to));
    planner.forget_session(session);
    assert!(planner.lines.visits.is_empty());
}

#[tokio::test]
async fn closed_conversations_cannot_receive_a_late_reply_or_starve_the_shared_pool() {
    let world = World::builtin().unwrap();
    let mut hero = hero();
    let first = &world.quests()[0];
    let session = Uuid::now_v7();
    let mut writer = Writer::default();
    let mut planner = Planner::new(&mut writer);
    let ticket = || Ticket {
        session,
        hero: hero.id,
        speaker: first.from,
        quest: Some(first.id),
        accepted: None,
        won: false,
    };
    let stale = ticket();
    assert!(stale.current(&world, &hero));
    let pending = ticket();
    let handle = planner.lines.tasks.spawn(async move {
        (
            pending,
            Some(Words {
                de: "Hallo".into(),
                en: "Hello".into(),
            }),
        )
    });
    planner.lines.visits.insert(
        session,
        Visit {
            speaker: Some(first.from),
            active: Some(handle),
            ..Default::default()
        },
    );
    planner.tasks.spawn(std::future::pending());
    assert!(planner.full());
    while !planner.lines.visits[&session]
        .active
        .as_ref()
        .unwrap()
        .is_finished()
    {
        tokio::task::yield_now().await;
    }
    planner.end_dialogue(session, first.from);
    assert!(planner.lines.poll().is_none());
    assert!(!planner.full());
    progression::accept(&mut hero, first).unwrap();
    assert!(!stale.current(&world, &hero));
}
