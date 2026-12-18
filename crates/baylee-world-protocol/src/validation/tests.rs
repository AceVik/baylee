use crate::{
    Actor, Appearance, Character, Event, Item, Member, Npc, NpcPosition, NpcRole, PARTY_LIMIT,
    People, Point, Position, Snapshot, Trade, TradeSide, Words, ZONE_LIMIT, Zone,
};
use uuid::Uuid;

#[test]
fn adult_age_is_optional_and_bounded_for_all_ancestries() {
    use crate::wire;
    let legacy = Appearance::default();
    assert_eq!(legacy.apparent_age(), 30);
    assert!(!serde_json::to_string(&legacy).unwrap().contains("\"age\""));
    for people in People::ALL {
        for age in 0..=u8::MAX {
            let appearance = Appearance {
                people,
                age,
                ..legacy
            };
            assert_eq!(appearance.valid(), age == 0 || (18..=80).contains(&age));
            if appearance.valid() {
                let bytes = wire::encode(&appearance).unwrap();
                assert_eq!(wire::decode::<Appearance>(&bytes).unwrap(), appearance);
            }
        }
    }
}

#[test]
fn facial_offsets_are_bounded_and_old_snapshots_remain_byte_stable() {
    use crate::{Appearance, wire};
    let mut look = Appearance::default();
    let original = serde_json::to_string(&look).unwrap();
    assert!(!original.contains("sculpt"));
    for (i, slider) in look.sculpt.iter_mut().enumerate() {
        *slider = if i % 2 == 0 { -50 } else { 50 };
    }
    assert!(look.valid());
    assert_eq!(
        wire::decode::<Appearance>(&wire::encode(&look).unwrap()).unwrap(),
        look
    );
    for i in 0..look.sculpt.len() {
        for invalid in [i8::MIN, -51, 51, i8::MAX] {
            let mut bad = look;
            bad.sculpt[i] = invalid;
            assert!(!bad.valid());
        }
    }
    look.sculpt.fill(0);
    assert_eq!(serde_json::to_string(&look).unwrap(), original);
}

#[test]
fn extended_looks_are_bounded_and_keep_old_encodings() {
    let mut look = Appearance::default();
    assert!(serde_json::to_value(look).unwrap().get("beard").is_none());
    look.style = Appearance::STYLES - 1;
    look.face = Appearance::FACES - 1;
    look.beard = Appearance::BEARDS - 1;
    assert!(look.valid());
    let bytes = serde_json::to_vec(&look).unwrap();
    assert_eq!(serde_json::from_slice::<Appearance>(&bytes).unwrap(), look);
    for bad in [
        Appearance {
            style: Appearance::STYLES,
            ..look
        },
        Appearance {
            face: Appearance::FACES,
            ..look
        },
        Appearance {
            beard: Appearance::BEARDS,
            ..look
        },
        Appearance {
            gender: crate::Gender::Feminine,
            ..look
        },
        Appearance {
            people: crate::People::Catfolk,
            ..look
        },
    ] {
        assert!(!bad.valid());
    }
}

#[test]
fn new_appearances_are_explicit_and_legacy_gender_keeps_its_receipt_encoding() {
    use crate::Gender;
    use serde_json::{from_value, to_value};
    let mut look = to_value(Appearance::default()).unwrap();
    assert_eq!(look["gender"], "Masculine");
    for gender in [Gender::Masculine, Gender::Feminine] {
        look["gender"] = to_value(gender).unwrap();
        let appearance = from_value::<Appearance>(look.clone()).unwrap();
        assert_eq!(appearance.gender, gender);
        assert_eq!(to_value(appearance).unwrap(), look);
    }
    look["gender"] = "Neutral".into();
    let legacy = from_value::<Appearance>(look.clone()).unwrap();
    assert_eq!(legacy.gender, Gender::Legacy);
    look.as_object_mut().unwrap().remove("gender");
    assert_eq!(from_value::<Appearance>(look.clone()).unwrap(), legacy);
    assert_eq!(to_value(legacy).unwrap(), look);
}

#[test]
fn shared_measurements_are_optional_bounded_and_persist_for_both_kinds_of_actor() {
    use serde_json::{from_value, to_value};
    let old = to_value(Appearance::default()).unwrap();
    assert!(old.get("height").is_none() && old.get("fullness").is_none());
    assert_eq!(
        from_value::<Appearance>(old).unwrap(),
        Appearance::default()
    );
    for (height, fullness) in [(-25, 50), (25, -50), (0, 0)] {
        let mut scene = snapshot();
        let look = Appearance {
            height,
            fullness,
            ..Appearance::default()
        };
        scene.npcs[0].appearance = look;
        scene.actors[0].appearance = look;
        scene.me.appearance = look;
        assert!(scene.valid());
        let saved = from_value::<Snapshot>(to_value(&scene).unwrap()).unwrap();
        assert_eq!(saved.npcs[0].appearance, look);
        assert_eq!(saved.actors[0].appearance, look);
        assert_eq!(saved.me.appearance, look);
    }
    for (height, fullness) in [(-26, 0), (26, 0), (0, -51), (0, 51), (i8::MIN, i8::MAX)] {
        let look = Appearance {
            height,
            fullness,
            ..Appearance::default()
        };
        let mut scene = snapshot();
        scene.npcs[0].appearance = look;
        assert!(!scene.valid());
        scene.npcs[0].appearance = Appearance::default();
        scene.actors[0].appearance = look;
        assert!(!scene.valid());
    }
}

#[test]
fn costumes_round_trip_on_residents_but_cannot_be_requested_by_a_player() {
    use crate::{Coat, Command, NpcSpecies};
    use serde_json::{from_value, json, to_value};
    let mut scene = snapshot();
    let resident = &mut scene.npcs[0];
    let mut old = to_value(&*resident).unwrap();
    assert!(old.get("costume").is_none());
    assert_eq!(from_value::<Npc>(old.clone()).unwrap(), *resident);
    for species in NpcSpecies::ALL {
        resident.costume.species = species;
        resident.costume.coat = Coat::Scale;
        let value = to_value(&*resident).unwrap();
        assert_eq!(value["costume"]["coat"], "Scale");
        assert!(value["costume"].get("legs").is_none());
        assert_eq!(from_value::<Npc>(value).unwrap(), *resident);
    }
    assert!(scene.valid());
    for invalid in [
        json!({"species":"Missing"}),
        json!({"coat":"Unknown"}),
        json!({"file":"x"}),
    ] {
        old["costume"] = invalid;
        assert!(from_value::<Npc>(old.clone()).is_err());
    }
    let mut create = to_value(Command::CreateNamed {
        name: "Runa".into(),
        appearance: Appearance::default(),
        starter: 0,
    })
    .unwrap();
    create["CreateNamed"]["appearance"]["people"] = json!("Goblin");
    assert!(from_value::<Command>(create.clone()).is_err());
    create["CreateNamed"]["appearance"]["people"] = json!("Human");
    create["CreateNamed"]["appearance"]["costume"] = json!({"species":"Angel"});
    assert!(from_value::<Command>(create).is_err());
}

#[test]
fn headings_are_stops_or_rounded_unit_vectors_only() {
    for (x, z) in [(0, 0), (100, 0), (71, -71), (-40, 92), (99, 0), (0, -101)] {
        assert!(Point { x, z }.valid_steering());
    }
    for (x, z) in [(1, 0), (98, 0), (100, 100), (i16::MIN, i16::MAX)] {
        assert!(!Point { x, z }.valid_steering());
    }
}

fn snapshot() -> Snapshot {
    let id = Uuid::now_v7();
    let me = Character {
        name: String::new(),
        rpg: crate::rpg::Rpg::default(),
        decks: Default::default(),
        archived_decks: Default::default(),
        met: vec![],
        tale: vec![],
        id,
        revision: 1,
        appearance: Appearance::default(),
        starter: 1,
        zone: Zone::Town,
        at: Point::default(),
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
    };
    Snapshot {
        routes: crate::RegionMap::new([(Zone::Town, Zone::Forest), (Zone::Forest, Zone::Town)]),
        exits: vec![crate::Exit {
            at: Point::default(),
            to: Zone::Forest,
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
            name: "Rin".into(),
            appearance: Appearance::default(),
            at: Point::default(),
            busy: false,
        }],
        npcs: vec![Npc {
            id: 1,
            name: Words {
                en: "Scout".into(),
                de: "Späher".into(),
            },
            role: NpcRole::Guide,
            disposition: crate::Disposition::Neutral,
            appearance: Appearance::default(),
            costume: crate::NpcCostume::default(),
            equipped: vec![],
            at: Point::default(),
            dialogue: Words {
                en: "Hello!".into(),
                de: "Hallo!".into(),
            },
            voice: Some("scout.hello".into()),
            offers: vec![],
        }],
        exit: Point::default(),
        quest: None,
        party: vec![],
        arenas: vec![],
        invitation: None,
        proposal: None,
        trade: None,
        battling: false,
        paused: false,
    }
}

#[test]
fn progression_is_private_and_never_grants_unearned_stats() {
    use crate::rpg::{Attribute, MAX_XP, Progress, Talent, TalentEdit, xp_for};
    let mut view = snapshot();
    assert!(view.valid());
    let old = serde_json::to_value(&view.me).unwrap();
    assert!(old.get("rpg").is_none());
    let mut bad = view.clone();
    bad.me.rpg.xp = MAX_XP + 1;
    assert!(!bad.valid());
    for (life, carry) in [
        (None, 1),
        (Some(0), 0),
        (Some(1), 10),
        (Some(6), 0),
        (Some(5), 1),
    ] {
        let mut bad = view.clone();
        bad.me.rpg.life = life;
        bad.me.rpg.recovery = carry;
        assert!(!bad.valid());
    }
    let c = &mut view.me;
    let add = Progress::Allocate(Attribute::Vitality);
    assert!(!add.apply(c));
    assert_eq!(serde_json::to_value(&*c).unwrap(), old);
    c.rpg.xp = xp_for(5);
    c.set_life(2, 4);
    assert!(add.apply(c));
    assert!(!add.apply(c));
    assert!(Progress::Talent(TalentEdit::Learn(Talent::Hardy)).apply(c));
    assert_eq!((c.current_life(), c.rpg.recovery), (2, 4));
    assert!(view.valid());
    let bytes = crate::wire::encode(&view).unwrap();
    let restored = crate::wire::decode::<Snapshot>(&bytes).unwrap();
    assert_eq!(restored.me.rpg, view.me.rpg);
    assert!(
        serde_json::to_value(&view.actors[0])
            .unwrap()
            .get("rpg")
            .is_none()
    );
}

#[test]
fn seals_only_link_busy_heroes_to_unique_visible_combatants() {
    let mut view = snapshot();
    view.npcs[0].role = NpcRole::Enemy;
    view.arenas.push(crate::Arena {
        players: vec![view.me.id],
        enemy: Some(1),
        reinforcements: vec![],
    });
    assert!(!view.valid());
    view.actors[0].busy = true;
    view.battling = true;
    assert!(view.valid());
    view.arenas[0].reinforcements.push(1);
    assert!(!view.valid());
    view.arenas[0].reinforcements[0] = 42;
    assert!(!view.valid());
    view.arenas[0].reinforcements.clear();
    view.arenas[0].players.push(view.me.id);
    assert!(!view.valid());
    view.arenas[0].players.clear();
    assert!(!view.valid());
}

#[test]
fn watch_handoff_only_accepts_a_canonical_game_id() {
    let id = Uuid::now_v7();
    assert!(
        Event::Watch {
            game: id.to_string()
        }
        .valid()
    );
    assert!(
        !Event::Watch {
            game: id.simple().to_string()
        }
        .valid()
    );
    assert!(
        !Event::Watch {
            game: Uuid::nil().to_string()
        }
        .valid()
    );
}

#[test]
fn challenge_overrides_are_bounded_and_only_for_visible_enemies() {
    let mut view = snapshot();
    view.enemy_rpg.push((1, 10, 150, 3));
    assert!(!view.valid());
    view.npcs[0].role = NpcRole::Enemy;
    let setup = crate::EnemySetup {
        life: Some(15),
        opening: Some(crate::BossOpening::Fortune),
    };
    view.enemy_setup.push((1, setup));
    assert!(view.valid());
    view.enemy_setup[0].1.life = Some(31);
    assert!(!view.valid());
    view.enemy_setup[0] = (2, setup);
    assert!(!view.valid());
    view.enemy_setup.clear();
    view.enemy_rpg[0].1 = 0;
    assert!(!view.valid());
    view.enemy_rpg[0].1 = 51;
    assert!(!view.valid());
    view.enemy_rpg[0].1 = 10;
    view.enemy_rpg[0].3 = 0;
    assert!(!view.valid());
}

#[test]
fn async_greetings_are_short_bilingual_and_bound_to_a_speaker() {
    let update = |id, line: &str| Event::Greeting {
        id,
        greeting: Words {
            de: line.into(),
            en: "Welcome back!".into(),
        },
    };
    assert!(update(3, "Willkommen zurück!").valid());
    assert!(!update(0, "Hallo!").valid());
    for invalid in ["", "Hallo\n", "Hallo\u{202e}", &"a".repeat(181)] {
        assert!(!update(3, invalid).valid());
    }
}

#[test]
fn npc_costumes_preserve_legacy_records_and_require_distinct_slots() {
    let mut view = snapshot();
    let old = serde_json::to_value(&view.npcs[0]).unwrap();
    assert!(old.get("equipped").is_none());
    assert_eq!(serde_json::from_value::<Npc>(old).unwrap(), view.npcs[0]);
    view.npcs[0].equipped = vec![Item::Crown, Item::Pauldrons];
    assert!(view.valid());
    let data = serde_json::to_vec(&view.npcs[0]).unwrap();
    assert_eq!(serde_json::from_slice::<Npc>(&data).unwrap(), view.npcs[0]);
    for duplicate in [Item::Hood, Item::Mantle, Item::Pauldrons] {
        view.npcs[0].equipped.push(duplicate);
        assert!(!view.valid());
        view.npcs[0].equipped.pop();
    }
}

#[test]
fn local_extents_guard_snapshots_motion_and_return_points() {
    let mut view = snapshot();
    let outside = Point { x: -340, z: 445 };
    let motion = |zone| Event::Motion {
        zone,
        actors: vec![],
        npcs: vec![NpcPosition { id: 1, at: outside }],
    };
    assert!(!motion(Zone::Capital).valid());
    assert!(motion(Zone::Summit).valid());
    view.me.zone = Zone::Forest;
    view.exits[0].to = Zone::Town;
    assert!(view.valid());
    view.npcs[0].at = outside;
    assert!(!view.valid(), "older forest maps use the compact extent");
    view.routes = crate::RegionMap::new([
        (Zone::Forest, Zone::Town),
        (Zone::Town, Zone::Forest),
        (Zone::Town, Zone::Frost),
        (Zone::Frost, Zone::Town),
    ]);
    assert!(view.valid());
    view.exits[0].edge.x = -481;
    assert!(!view.valid());
    let mut inn = snapshot();
    inn.me.portal = Some(crate::ReturnPortal {
        origin: Zone::Forest,
        at: outside,
        town: Point::default(),
    });
    assert!(!inn.valid());
    inn.routes = crate::RegionMap::new([
        (Zone::Forest, Zone::Town),
        (Zone::Town, Zone::Forest),
        (Zone::Forest, Zone::Frost),
        (Zone::Frost, Zone::Forest),
    ]);
    assert!(inn.valid());
    inn.me.portal.as_mut().unwrap().town = outside;
    assert!(!inn.valid());
}

#[test]
fn owner_ids_locations_and_every_portrait_are_checked_before_drawing() {
    let mut view = snapshot();
    assert!(view.valid());
    view.me.id = Uuid::now_v7();
    assert!(!view.valid());
    view.me.id = view.actors[0].id;
    view.actors[0].appearance.hair = 6;
    assert!(!view.valid());
    view.actors[0].appearance.hair = 5;
    view.npcs[0].voice = Some("../../not-a-recording".into());
    assert!(!view.valid());
    view.npcs[0].voice = None;
    view.npcs[0].dialogue.en = "x".repeat(513);
    assert!(!view.valid());
    view.npcs[0].dialogue.en = "Welcome".into();
    view.exit.z = 241;
    assert!(!view.valid());
    view.exit.z = 240;
    assert!(!view.valid(), "primary gate must match the first crossing");
    view.exits[0].at = view.exit;
    assert!(view.valid());
    view.actors.push(view.actors[0].clone());
    assert!(!view.valid());
}

#[test]
fn avatar_labels_and_party_portraits_share_the_player_restrictions() {
    let mut view = snapshot();
    let mut member = Member {
        id: view.me.id,
        name: "Rin".into(),
        zone: view.me.zone,
        ready: false,
        people: People::Human,
        battling: false,
    };
    assert!(member.valid());
    let mut bytes = member.id.into_bytes();
    bytes[8] = 0;
    member.id = Uuid::from_bytes(bytes);
    assert!(!member.valid());
    member.id = view.me.id;
    member.people = People::Stoneborn;
    assert!(!member.valid());
    member.people = People::Human;
    for label in ["Rin\u{202e}", "Rin\u{2028}Jin", "Rin\u{200b}"] {
        member.name = label.into();
        view.actors[0].name = label.into();
        assert!(!member.valid());
        assert!(!view.valid());
    }
}

#[test]
fn private_offer_requires_a_different_available_actor_in_the_same_region() {
    let mut view = snapshot();
    let other = Uuid::now_v7();
    let trade = Trade {
        id: Uuid::now_v7(),
        other,
        give: Item::Band.into(),
        receive: Item::Charm.into(),
        outgoing: false,
    };
    view.trade = Some(trade);
    assert!(!view.valid());
    view.party.push(Member {
        id: other,
        name: "Kai".into(),
        zone: Zone::Forest,
        ready: false,
        people: People::default(),
        battling: false,
    });
    assert!(!view.valid(), "a remote party member cannot trade");
    view.party.clear();
    view.actors.push(Actor {
        id: other,
        name: "Kai".into(),
        ..view.actors[0].clone()
    });
    assert!(view.valid());
    view.trade = Some(Trade {
        other: view.me.id,
        ..trade
    });
    assert!(!view.valid());
    view.trade = Some(trade);
    view.actors[1].busy = true;
    assert!(!view.valid());
    view.actors[1].busy = false;
    view.trade = Some(Trade {
        give: Item::HeroicIntervention.into(),
        ..trade
    });
    assert!(!view.valid());
    let gift = Trade {
        give: TradeSide::default(),
        receive: TradeSide::gold(3),
        ..trade
    };
    view.trade = Some(gift);
    assert!(view.valid());
    view.trade = Some(Trade {
        outgoing: true,
        ..gift
    });
    assert!(!view.valid(), "a sender cannot ask for a gift");
    view.trade = Some(Trade {
        give: TradeSide::gold(1),
        ..gift
    });
    assert!(!view.valid(), "gold must move in one direction");
    view.trade = Some(Trade {
        give: Item::Band.into(),
        ..gift
    });
    assert!(view.valid(), "a buyer can offer gold for gear");
}

#[test]
fn gold_preview_checks_funds_overflow_and_bag_capacity_without_mutation() {
    let mut hero = snapshot().me;
    hero.gold = u32::MAX;
    let nothing = TradeSide::default();
    let purse = TradeSide::gold(u32::MAX);
    let coin = TradeSide::gold(1);
    assert!(hero.barter(nothing, nothing).is_none());
    assert!(hero.barter(coin, coin).is_none());
    assert!(hero.barter(nothing, coin).is_none());
    assert!(hero.barter(Item::Band, Item::Band).is_none());
    assert!(hero.barter(coin, Item::HeroicIntervention).is_none());
    let paid = hero.barter(purse, nothing).unwrap();
    assert_eq!(paid.gold, 0);
    assert_eq!(paid.bag, hero.bag);
    assert!(paid.barter(coin, nothing).is_none());
    assert_eq!(paid.barter(nothing, purse), Some(hero.clone()));

    hero.inventory = vec![Item::Band];
    hero.equipped.clear();
    hero.bag = vec![
        Some(crate::Stack {
            item: Item::Band,
            count: 1
        });
        crate::POUCH_SIZE
    ];
    assert!(hero.barter(coin, Item::Boots).is_none());
    assert_eq!(hero.gold, u32::MAX);
    let mixed = TradeSide {
        item: Some(Item::Band),
        gold: 1,
    };
    let swapped = hero.barter(mixed, Item::Boots).unwrap();
    assert_eq!(swapped.gold, u32::MAX - 1);
    assert!(swapped.can_give(Item::Boots));
    assert!(swapped.can_give(Item::Band));
}

#[test]
fn oversized_groups_and_motion_updates_or_duplicate_ids_fail_as_a_whole() {
    let mut view = snapshot();
    for _ in 0..PARTY_LIMIT {
        view.party.push(Member {
            id: Uuid::now_v7(),
            name: "Kai".into(),
            zone: Zone::Forest,
            ready: false,
            people: People::default(),
            battling: false,
        });
    }
    assert!(view.valid());
    view.party.push(view.party[0].clone());
    assert!(!view.valid());
    let delta = |actors| Event::Motion {
        zone: Zone::Town,
        actors,
        npcs: vec![],
    };
    let mut positions = (0..ZONE_LIMIT)
        .map(|_| Position {
            id: Uuid::now_v7(),
            at: Point::default(),
        })
        .collect::<Vec<_>>();
    assert!(delta(positions.clone()).valid());
    positions.push(Position {
        id: Uuid::now_v7(),
        at: Point::default(),
    });
    assert!(!delta(positions.clone()).valid());
    assert!(!delta(vec![positions[0], positions[0]]).valid());
}

#[test]
fn motion_accepts_unsorted_unique_keys_up_to_both_limits() {
    let mut actors = (0..ZONE_LIMIT)
        .map(|_| Position {
            id: Uuid::now_v7(),
            at: Point::default(),
        })
        .collect::<Vec<_>>();
    actors.reverse();
    let mut npcs = (1..=crate::NPC_LIMIT)
        .rev()
        .map(|id| NpcPosition {
            id: id as u16,
            at: Point::default(),
        })
        .collect::<Vec<_>>();
    let check = |actors, npcs| {
        let frame = crate::wire::encode(&Event::Motion {
            zone: Zone::Town,
            actors,
            npcs,
        })
        .unwrap();
        crate::wire::decode::<Event>(&frame).unwrap().valid()
    };
    assert!(check(actors.clone(), npcs.clone()));
    let last = actors.len() - 1;
    actors[last].id = actors[0].id;
    assert!(!check(actors, vec![]));
    let last = npcs.len() - 1;
    npcs[last].id = npcs[0].id;
    assert!(!check(vec![], npcs.clone()));
    npcs[last].id = 0;
    assert!(!check(vec![], npcs));
}
