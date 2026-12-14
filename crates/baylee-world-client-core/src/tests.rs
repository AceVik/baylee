use super::*;
use baylee_world_protocol::{
    Actor, Character, ChatChannel, Item, Member, Point, Position, Quest, Words, Zone,
};
use uuid::Uuid;

fn projection(zone: Zone) -> Box<Snapshot> {
    let id = Uuid::now_v7();
    let appearance = Appearance::default();
    let at = Point { x: 1, z: 2 };
    let me = Character {
        name: String::new(),
        decks: Default::default(),
        met: vec![],
        tale: vec![],
        id,
        revision: 1,
        appearance,
        starter: 0,
        zone,
        at,
        gold: 12,
        inventory: vec![],
        equipped: vec![],
        completed: vec![],
        active: None,
        won: false,
        earned: false,
        victories: 0,
    };
    Box::new(Snapshot {
        exits: vec![baylee_world_protocol::Exit {
            at: Point::default(),
            to: if zone == Zone::Town {
                Zone::Forest
            } else {
                Zone::Town
            },
            edge: Point { x: 0, z: -235 },
        }],
        scenery: vec![],
        obstacles: vec![],
        quest_zone: None,
        me,
        actors: vec![Actor {
            equipped: vec![],
            id,
            name: "Lina".into(),
            appearance,
            at,
            busy: false,
        }],
        npcs: vec![],
        exit: Point::default(),
        quest: None,
        party: vec![],
        invitation: None,
        proposal: None,
        trade: None,
        battling: false,
        paused: false,
    })
}

#[test]
fn travel_rejects_late_motion_and_does_not_close_an_open_table() {
    let mut c = WorldClient::default();
    let mut view = projection(Zone::Town);
    let id = view.me.id;
    c.apply(Event::View(view.clone()));
    c.apply(Event::Dialogue(1));
    view.me.zone = Zone::Forest;
    c.apply(Event::View(view));
    assert!(c.dialogue.is_none());
    let revision = c.revision;
    let at = Point { x: 8, z: 5 };
    let motion = |zone| Event::Motion {
        zone,
        actors: vec![Position { id, at }],
        npcs: vec![],
    };
    c.apply(motion(Zone::Town));
    assert_ne!(c.view.as_ref().unwrap().me.at, at);
    c.apply(motion(Zone::Forest));
    let now = c.view.as_ref().unwrap();
    assert_eq!(now.me.at, at);
    assert_eq!(now.actors[0].at, at);
    assert_eq!(c.revision, revision);
    c.phase = Phase::Duel;
    let refreshed = now.clone();
    c.apply(Event::View(refreshed));
    assert_eq!(c.phase, Phase::Duel);
}

#[test]
fn only_the_latest_movement_survives_before_and_after_a_conversation() {
    let mut client = WorldClient::default();
    let turn = Command::Steer(Point { x: 100, z: 0 });
    let stop = Command::Steer(Point::default());
    let click = Command::Move(Point { x: 0, z: 90 });
    for event in [
        click.clone(),
        turn.clone(),
        stop.clone(),
        Command::Talk(3),
        turn,
        click.clone(),
    ] {
        client.send(event);
    }
    assert_eq!(
        client.outbox,
        VecDeque::from([stop, Command::Talk(3), click])
    );
}

#[test]
fn repeated_moves_collapse_without_reordering_interactions() {
    let mut c = WorldClient::default();
    for x in 0..=200 {
        c.send(Command::Move(Point { x, z: 0 }));
    }
    c.send(Command::Talk(4));
    c.send(Command::Move(Point::default()));
    assert_eq!(
        c.outbox,
        VecDeque::from([
            Command::Move(Point { x: 200, z: 0 }),
            Command::Talk(4),
            Command::Move(Point::default())
        ])
    );
    for _ in 0..100 {
        c.send(Command::Talk(4));
    }
    assert_eq!(c.outbox.len(), 32);
    assert_eq!(c.notice, Some(Notice::Interrupted));
}

#[test]
fn log_counts_only_confirmed_changes_and_survives_the_table() {
    let mut c = WorldClient::default();
    let mut view = projection(Zone::Town);
    let title = Words {
        de: "Auf der Jagd".into(),
        en: "On the hunt".into(),
    };
    view.quest = Some(Quest {
        enemy: None,
        id: 2,
        from: 1,
        to: 2,
        win: true,
        card: true,
        gold: 3,
        title: title.clone(),
        description: title.clone(),
    });
    c.apply(Event::View(view.clone()));
    c.send(Command::Accept(2));
    c.apply(Event::View(view.clone()));
    assert_eq!(c.log_received, 1);
    view.me.active = Some(2);
    c.apply(Event::View(view.clone()));
    c.apply(Event::Notice(Notice::Purchased));
    view.me.gold -= 4;
    view.me.inventory.push(Item::Band);
    c.apply(Event::View(view.clone()));
    view.me.equipped.push(Item::Band);
    c.apply(Event::View(view.clone()));
    c.phase = Phase::Duel;
    view.me.won = true;
    view.me.gold += 6;
    c.apply(Event::Notice(Notice::Victory));
    c.apply(Event::View(view.clone()));
    assert_eq!(c.phase, Phase::Duel);
    c.phase = Phase::Exploring;
    view.me.active = None;
    view.me.won = false;
    view.me.completed.push(2);
    view.me.gold += 3;
    view.me.earned = true;
    view.quest = None;
    c.apply(Event::Notice(Notice::Completed));
    c.apply(Event::View(view.clone()));
    c.apply(Event::View(view));
    assert_eq!(
        c.log,
        VecDeque::from([
            LogEntry::Entered(Zone::Town),
            LogEntry::QuestAccepted(title.clone()),
            LogEntry::Purchased {
                item: Item::Band,
                gold: 4
            },
            LogEntry::Equipped(Item::Band),
            LogEntry::Notice(Notice::Victory),
            LogEntry::QuestObjective(title.clone()),
            LogEntry::Gold(6),
            LogEntry::QuestCompleted(title),
            LogEntry::Gold(3),
            LogEntry::Card,
        ])
    );
}

#[test]
fn chat_is_scoped_bounded_and_separate_from_confirmed_activity() {
    let mut c = WorldClient::default();
    let mut view = projection(Zone::Town);
    let id = Uuid::now_v7();
    let name = "Elo".to_string();
    let member = Member {
        id,
        name: name.clone(),
        zone: Zone::Forest,
        ready: false,
    };
    view.invitation = Some(member.clone());
    c.apply(Event::View(view.clone()));
    let line = |channel, author, name: &str| {
        Event::Chat(ChatMessage {
            channel,
            author,
            name: name.into(),
            tag: "000f".into(),
            text: "hello".into(),
        })
    };
    c.apply(line(ChatChannel::Party, id, &name));
    c.apply(line(ChatChannel::Zone, Uuid::now_v7(), &name));
    assert!(c.chat.is_empty());
    view.invitation = None;
    view.party = vec![
        member,
        Member {
            id: view.me.id,
            name: "Lina".into(),
            zone: view.me.zone,
            ready: false,
        },
    ];
    c.apply(Event::View(view.clone()));
    assert_eq!(c.log.back(), Some(&LogEntry::Joined(name.clone())));
    let revision = c.revision;
    c.apply(line(ChatChannel::Zone, id, &name));
    c.apply(line(ChatChannel::Zone, view.me.id, "AccountOne"));
    c.apply(line(ChatChannel::Party, id, "AccountTwo"));
    assert_eq!(c.chat_received, 2);
    assert_eq!(c.revision, revision);
    view.me.zone = Zone::Forest;
    c.apply(Event::View(view.clone()));
    assert_eq!(c.chat.len(), 1);
    assert_eq!(c.chat[0].channel, ChatChannel::Party);
    view.party.clear();
    c.apply(Event::View(view.clone()));
    assert!(c.chat.is_empty());
    assert_eq!(c.log.back(), Some(&LogEntry::PartyEnded));
    for _ in 0..110 {
        c.apply(line(ChatChannel::Zone, view.me.id, "Lina"));
        c.apply(Event::Notice(Notice::TooFar));
    }
    assert_eq!(c.chat_received, 112);
    assert_eq!((c.chat.len(), c.log.len()), (100, 100));
    c.retain_chat(|m| m.tag != "000f");
    assert!(c.chat.is_empty());
    c.apply(Event::View(projection(Zone::Forest)));
    assert_eq!(c.log.len(), 1);
}
