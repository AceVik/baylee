use super::*;

fn shows(game: &mut App, line: &str) -> bool {
    let world = game.world_mut();
    world
        .query::<&Text>()
        .iter(world)
        .any(|text| text.0 == line)
}

fn delivery() -> (App, Box<Snapshot>) {
    let mut game = app();
    let mut view = snapshot();
    view.me.at = view.npcs[0].at;
    view.me.active = Some(21);
    view.me.won = true;
    show(&mut game, UpdateEvent::View(view.clone()));
    show(&mut game, UpdateEvent::Dialogue(18));
    (game, view)
}

#[test]
fn inspecting_an_offer_is_local_and_scoped_to_the_conversation() {
    let (mut game, _) = delivery();
    press(&mut game, "quest-detail", 0);
    assert!(control(&mut game, "quests", 0).is_some());
    assert!(control(&mut game, "offers", 0).is_some());
    press(&mut game, "quest-detail", 0);
    assert!(control(&mut game, "quests", 0).is_none());
    press(&mut game, "quest-detail", 0);
    assert!(client(&game).outbox.is_empty());
    press(&mut game, "close", 0);
    assert_eq!(sent(&mut game), Intent::EndDialogue(18));
    show(&mut game, UpdateEvent::Dialogue(18));
    assert!(control(&mut game, "quest-detail", 0).is_some());
    assert!(control(&mut game, "quests", 0).is_none());
}

#[test]
fn committed_handover_shows_the_next_quest_without_another_talk_or_auto_accept() {
    let (mut game, mut view) = delivery();
    let original = client(&game).conversation;
    assert!(shows(&mut game, "Welcome"));
    assert!(!shows(&mut game, "Find the light"));
    assert!(control(&mut game, "quests", 0).is_none());
    press(&mut game, "quest-detail", 0);
    assert!(shows(&mut game, "Find the light"));
    assert!(client(&game).outbox.is_empty());
    press(&mut game, "quests", 0);
    assert_eq!(sent(&mut game), Intent::Complete(21));
    assert!(client(&game).outbox.is_empty());
    assert_eq!(client(&game).dialogue, Some(18));
    assert!(client(&game).follow_up.is_none());
    show(
        &mut game,
        UpdateEvent::Greeting {
            id: 18,
            greeting: words("Thank you!"),
        },
    );
    view.me.completed.push(21);
    view.me.active = None;
    view.me.won = false;
    let next = view.quest.as_mut().unwrap();
    next.id = 22;
    next.description = words("Return the journal to the ferryman.");
    show(&mut game, UpdateEvent::View(view.clone()));
    assert_eq!(client(&game).conversation, original + 1);
    assert_eq!(client(&game).follow_up, Some(22));
    assert!(shows(&mut game, "Return the journal to the ferryman."));
    assert!(shows(&mut game, "Thank you!"));
    assert!(!shows(&mut game, "Welcome"));
    assert!(client(&game).outbox.is_empty());
    show(&mut game, UpdateEvent::View(view));
    assert_eq!(client(&game).conversation, original + 1);
    press(&mut game, "quests", 0);
    assert_eq!(sent(&mut game), Intent::Accept(22));
    assert_eq!(sent(&mut game), Intent::EndDialogue(18));
}

#[test]
fn speech_refresh_does_not_restart_audio_change_speaker_or_reopen_a_closed_sheet() {
    let (mut game, view) = delivery();
    let original = client(&game).conversation;
    let update = |id| UpdateEvent::Greeting {
        id,
        greeting: words("Safe at last!"),
    };
    show(&mut game, update(19));
    assert!(client(&game).greeting.is_none());
    show(&mut game, update(18));
    assert!(shows(&mut game, "Safe at last!"));
    assert_eq!(client(&game).conversation, original);
    show(
        &mut game,
        UpdateEvent::Motion {
            zone: view.me.zone,
            actors: vec![Position {
                id: view.me.id,
                at: Point { x: 0, z: 100 },
            }],
            npcs: vec![],
        },
    );
    assert_eq!(sent(&mut game), Intent::EndDialogue(18));
    show(&mut game, update(18));
    assert!(client(&game).dialogue.is_none());
    assert!(client(&game).greeting.is_none());
    assert!(client(&game).outbox.is_empty());
}

#[test]
fn a_follow_up_at_another_speaker_only_supplies_directions() {
    let (mut game, mut view) = delivery();
    view.me.completed.push(21);
    view.me.active = None;
    let next = view.quest.as_mut().unwrap();
    next.id = 22;
    next.from = 7;
    next.to = 9;
    next.description = words("Cross the old bridge.");
    view.quest_zone = Some(Zone::Forest);
    show(&mut game, UpdateEvent::View(view));
    assert!(shows(&mut game, "Cross the old bridge."));
    assert!(control(&mut game, "quests", 0).is_none());
    assert!(client(&game).outbox.is_empty());
}
