use super::*;
use baylee_world_protocol::{
    Actor, Character, ChatChannel, DuelInvitation, Item, Member, Npc, NpcRole, People, Point,
    Position, Quest, Words, Zone,
};
use uuid::Uuid;

#[test]
fn private_actions_and_friends_belong_to_one_character() {
    let mut c = WorldClient::default();
    let first = projection(Zone::Town);
    let id = Uuid::now_v7();
    let update = Event::Friends {
        me: first.me.id,
        entries: vec![baylee_world_protocol::Friend {
            id,
            name: "Rin".into(),
            online: true,
        }],
    };
    c.apply(Event::View(first));
    c.apply(update.clone());
    assert_eq!(c.friends[0].id, id);
    c.social = Some(id);
    c.following = Some(id);
    c.whisper = Some((id, "Rin".into()));
    c.apply(Event::View(projection(Zone::Town)));
    c.apply(update);
    assert!(c.friends.is_empty());
    assert!(c.social.is_none() && c.following.is_none() && c.whisper.is_none());
}

fn guide(at: Point) -> Npc {
    let words = Words {
        de: "Hallo".into(),
        en: "Hello".into(),
    };
    Npc {
        id: 8,
        name: words.clone(),
        dialogue: words,
        at,
        voice: None,
        role: NpcRole::Guide,
        disposition: default(),
        appearance: default(),
        costume: default(),
        equipped: vec![],
        offers: vec![],
    }
}

#[test]
fn owner_switch_drops_queued_commands_and_never_releases_the_previous_speaker() {
    let mut client = WorldClient::default();
    let mut view = projection(Zone::Town);
    let npc = guide(view.me.at);
    let words = npc.dialogue.clone();
    view.npcs.push(npc);
    client.apply(Event::View(view.clone()));
    client.apply(Event::Reunion {
        id: 8,
        greeting: words.clone(),
    });
    assert_eq!(client.dialogue, Some(8));
    client.send(Command::UseDeck(2));
    client.apply(Event::View(view));
    assert_eq!(client.outbox.len(), 1);
    client.apply(Event::View(projection(Zone::Town)));
    assert!(client.outbox.is_empty());
    assert!(client.dialogue.is_none() && client.greeting.is_none());
    let revision = client.revision;
    client.apply(Event::Dialogue(8));
    client.apply(Event::Greeting {
        id: 8,
        greeting: words,
    });
    assert_eq!(client.revision, revision);
    assert!(client.dialogue.is_none() && client.greeting.is_none());
    client.send(Command::Talk(8));
    client.apply(Event::Create);
    assert!(client.outbox.is_empty());
}

#[test]
fn a_duel_invitation_requires_a_visible_opponent_in_the_current_region() {
    let mut client = WorldClient::default();
    let mut view = projection(Zone::Town);
    let other = Uuid::now_v7();
    let invite = |id, zone| {
        Event::DuelInvitation(Some(DuelInvitation {
            id: Uuid::now_v7(),
            challenger: Member {
                id,
                zone,
                name: "Rin".into(),
                people: People::Human,
                ready: false,
                battling: false,
            },
        }))
    };
    client.apply(Event::View(view.clone()));
    client.apply(invite(view.me.id, Zone::Town));
    client.apply(invite(other, Zone::Town));
    assert!(client.duel_invitation.is_none());
    view.actors.push(Actor {
        id: other,
        name: "Rin".into(),
        ..view.actors[0].clone()
    });
    client.apply(Event::View(view));
    client.apply(invite(other, Zone::Forest));
    assert!(client.duel_invitation.is_none());
    client.apply(invite(other, Zone::Town));
    assert_eq!(client.duel_invitation.unwrap().challenger.id, other);
}

fn projection(zone: Zone) -> Box<Snapshot> {
    let id = Uuid::now_v7();
    let appearance = Appearance::default();
    let at = Point { x: 1, z: 2 };
    let me = Character {
        name: String::new(),
        rpg: baylee_world_protocol::rpg::Rpg::default(),
        decks: Default::default(),
        archived_decks: Default::default(),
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
        cards: vec![],
        bag: vec![],
        drops: vec![],
        portal: None,
    };
    Box::new(Snapshot {
        routes: baylee_world_protocol::RegionMap::new([
            (Zone::Town, Zone::Forest),
            (Zone::Forest, Zone::Town),
        ]),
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
        enemy_setup: vec![],
        enemy_rpg: vec![],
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
        arenas: vec![],
        invitation: None,
        proposal: None,
        trade: None,
        battling: false,
        paused: false,
    })
}

#[test]
fn ground_rewards_enter_the_log_on_pickup_and_only_once() {
    use baylee_world_protocol::{GroundDrop, Prize};
    let mut c = WorldClient::default();
    let mut view = projection(Zone::Forest);
    assert!(view.me.grant(Item::Beeswax));
    for prize in [Prize::Gear(Item::Beeswax), Prize::Card(1)] {
        view.me.drops.push(GroundDrop {
            id: Uuid::now_v7(),
            zone: view.me.zone,
            at: view.me.at,
            prize,
        });
    }
    c.apply(Event::View(view.clone()));
    c.apply(Event::Notice(Notice::PickedUp));
    assert_eq!(c.log.len(), 1);
    assert!(view.me.grant(Item::Beeswax));
    view.me.drops.remove(0);
    c.apply(Event::View(view.clone()));
    assert!(view.me.grant_card(1));
    view.me.drops.clear();
    c.apply(Event::View(view.clone()));
    c.apply(Event::View(view));
    assert_eq!(
        c.log,
        VecDeque::from([
            LogEntry::Entered(Zone::Forest),
            LogEntry::Loot(Item::Beeswax),
            LogEntry::FoundCard("Treetop Village")
        ])
    );
}

#[test]
fn selling_partial_stacks_and_the_last_spare_card_records_each_sale_once() {
    let mut c = WorldClient::default();
    let mut view = projection(Zone::Town);
    for _ in 0..3 {
        assert!(view.me.grant(Item::Beeswax));
    }
    assert!(view.me.grant_card(1));
    c.apply(Event::View(view.clone()));
    assert!(view.me.withdraw(0, Item::Beeswax, 2));
    view.me.gold += 2;
    c.apply(Event::Notice(Notice::Sold));
    c.apply(Event::View(view.clone()));
    assert!(view.me.sell_card(1));
    view.me.gold += 2;
    c.apply(Event::Notice(Notice::Sold));
    c.apply(Event::View(view.clone()));
    c.apply(Event::View(view));
    assert_eq!(
        c.log,
        VecDeque::from([
            LogEntry::Entered(Zone::Town),
            LogEntry::SoldItem(Item::Beeswax, 2),
            LogEntry::Gold(2),
            LogEntry::SoldCard("Treetop Village"),
            LogEntry::Gold(2)
        ])
    );
}

#[test]
fn converting_legacy_slots_and_splitting_a_stack_do_not_create_spurious_sales() {
    let mut client = WorldClient::default();
    let mut view = projection(Zone::Town);
    view.me.inventory = vec![Item::Band, Item::Beeswax];
    view.me.equipped.push(Item::Band);
    client.apply(Event::View(view.clone()));
    view.me.bag = view.me.bag_slots();
    view.me.gold += 2;
    client.apply(Event::View(view.clone()));
    assert!(view.me.grant(Item::Beeswax));
    client.apply(Event::View(view.clone()));
    assert!(view.me.move_item(0, 3, 1, Item::Beeswax));
    view.me.gold += 3;
    client.apply(Event::View(view));
    assert_eq!(
        client.log,
        VecDeque::from([
            LogEntry::Entered(Zone::Town),
            LogEntry::Gold(2),
            LogEntry::Gold(3),
        ])
    );
}

#[test]
fn legacy_outdoor_motion_is_atomic_even_when_only_one_npc_is_out_of_range() {
    let mut c = WorldClient::default();
    let mut view = projection(Zone::Forest);
    view.npcs.push(guide(view.me.at));
    let id = view.me.id;
    let at = view.me.at;
    let npc = view.npcs[0].id;
    let moved = Point { x: 67, z: 59 };
    let outside = Point { x: 480, z: -45 };
    let motion = || Event::Motion {
        zone: Zone::Forest,
        actors: vec![Position { id, at: moved }],
        npcs: vec![baylee_world_protocol::NpcPosition {
            id: npc,
            at: outside,
        }],
    };
    assert!(motion().valid());
    c.apply(Event::View(view.clone()));
    c.apply(motion());
    assert_eq!(c.view.as_ref().unwrap().me.at, at);
    let mut expanded = view;
    expanded.routes = baylee_world_protocol::RegionMap::starter();
    c.apply(Event::View(expanded));
    c.apply(motion());
    let active = c.view.unwrap();
    assert_eq!(active.me.at, moved);
    assert_eq!(active.npcs[0].at, outside);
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
        people: People::default(),
        battling: false,
    };
    view.invitation = Some(baylee_world_protocol::PartyInvitation {
        id: Uuid::now_v7(),
        leader: member.clone(),
        size: 1,
    });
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
    c.apply(line(ChatChannel::Whisper(Uuid::now_v7()), id, &name));
    assert!(c.chat.is_empty());
    view.invitation = None;
    view.party = vec![
        member,
        Member {
            id: view.me.id,
            name: "Lina".into(),
            zone: view.me.zone,
            ready: false,
            people: People::default(),
            battling: false,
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
