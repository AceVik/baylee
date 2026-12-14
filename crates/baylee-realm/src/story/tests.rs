use super::*;
use crate::{progression, realm::Identity};
use baylee_world_protocol::{Appearance, Notice, Point, TALE_GOLD};
use serde_json::{Value, json};
use std::time::Duration;
use tokio::time::timeout;

fn player() -> Player {
    let mut c = progression::create(Appearance::default(), 0, Point::default()).unwrap();
    c.name = "PrivateHero".into();
    c.met = vec![1, 2, 7, 10, 20];
    Player {
        identity: Identity {
            owner: "a".repeat(64),
            name: "AccountName".into(),
        },
        c,
        busy: false,
        dirty: false,
        checkpoint: Instant::now(),
    }
}

fn draft(world: &World, c: &Character) -> Value {
    let steps: Vec<_> = Cast::new(world, c)
        .unwrap()
        .fallback(world)
        .iter()
        .enumerate()
        .map(|(i, q)| {
            json!({
                "to":q.to,"title":{"de":format!("Feder {i}"),"en":format!("Feather {i}")},
                "description":{"de":"Ein blauer Vogel singt.","en":"A blue bird sings."}
            })
        })
        .collect();
    json!({"steps":steps})
}

#[test]
fn epilogue_is_private_persistent_and_only_pays_once_after_the_campaign() {
    let world = World::builtin().unwrap();
    let mut p = player();
    let planner = Planner::new(None);
    assert!(!planner.restore(&world, &mut p.c));
    p.c.completed = world.quests().iter().map(|q| q.id).collect();
    assert!(planner.restore(&world, &mut p.c));
    let story = p.c.tale.clone();
    assert!(p.c.valid());
    assert!(p.projection().tale.is_empty());
    assert_eq!(story.len(), 3);
    assert!(story.windows(2).all(|pair| pair[0].to == pair[1].from));
    assert_eq!(story[0].from, world.quests().last().unwrap().to);
    let mut copy = p.c.clone();
    copy.tale.clear();
    finish_campaign(&world, &mut copy);
    assert_eq!(copy.tale, story);
    copy.tale.clear();
    copy.gold += 1;
    finish_campaign(&world, &mut copy);
    assert_ne!(copy.tale, story);
    p.c.completed.pop();
    assert!(available(&world, &p.c).is_empty());
    p.c.completed.push(world.quests().last().unwrap().id);
    let initial = p.c.gold;
    for (q, id) in story.iter().zip(TALE_IDS) {
        assert_eq!(progression::quest(&world, &p.c), Some(q));
        assert_eq!(q.id, id);
        assert!(!q.win && !q.card && q.enemy.is_none());
        let (_, target) = world.npc(q.to).unwrap();
        assert!(q.description.de.contains(&target.name.de));
        assert!(q.description.en.contains(&target.name.en));
        progression::accept(&mut p.c, q).unwrap();
        let bytes = serde_json::to_vec(&p.c).unwrap();
        assert!(bytes.len() < 16 * 1024);
        p.c = serde_json::from_slice(&bytes).unwrap();
        assert!(!planner.restore(&world, &mut p.c));
        assert_eq!(progression::quest(&world, &p.c), Some(q));
        progression::complete(&mut p.c, q).unwrap();
        assert_eq!(progression::complete(&mut p.c, q), Err(Notice::Objective));
        assert_eq!(progression::accept(&mut p.c, q), Err(Notice::Objective));
    }
    assert_eq!(
        p.c.gold,
        initial + TALE_GOLD.into_iter().map(u32::from).sum::<u32>()
    );
    assert!(progression::quest(&world, &p.c).is_none());
    assert_eq!(p.c.tale, story);
}

#[test]
fn a_changed_pack_rebinds_stale_roles_without_reopening_paid_steps() {
    let world = World::builtin().unwrap();
    let mut c = player().c;
    c.completed = world.quests().iter().map(|q| q.id).collect();
    finish_campaign(&world, &mut c);
    c.completed.push(TALE_IDS[0]);
    c.active = Some(TALE_IDS[1]);
    c.tale[1].to = 7;
    c.tale[2].from = 7;
    assert!(c.valid());
    assert!(available(&world, &c).is_empty());
    let planner = Planner::new(None);
    assert!(planner.restore(&world, &mut c));
    assert_eq!(progression::quest(&world, &c).unwrap().id, TALE_IDS[1]);
    assert!(c.completed.contains(&TALE_IDS[0]));
    c.completed.remove(0);
    assert!(planner.restore(&world, &mut c));
    assert_eq!(c.active, None);
    assert_eq!(progression::quest(&world, &c), world.quests().first());
    assert!(c.completed.contains(&TALE_IDS[0]));
}

#[test]
fn the_model_cannot_add_rewards_change_roles_or_send_markup() {
    let world = World::builtin().unwrap();
    let p = player();
    let cast = Cast::new(&world, &p.c).unwrap();
    let script = draft(&world, &p.c);
    let approve = |value| {
        serde_json::from_value::<Draft>(value)
            .ok()
            .and_then(|d| cast.approve(&world, d))
    };
    assert!(approve(script.clone()).is_some());
    let mut forged = script.clone();
    forged["steps"][0]["gold"] = json!(1000);
    assert!(approve(forged).is_none());
    for id in [0, 7, world.quests().last().unwrap().to, u16::MAX] {
        let mut bad = script.clone();
        bad["steps"][0]["to"] = json!(id);
        assert!(approve(bad).is_none());
    }
    for text in [
        "<b>text</b>",
        "\nnew",
        "untrusted\u{202e}",
        "",
        &"X".repeat(217),
    ] {
        let mut bad = script.clone();
        bad["steps"][0]["description"]["en"] = json!(text);
        assert!(approve(bad).is_none());
    }
    let mut extra = script.clone();
    extra["steps"]
        .as_array_mut()
        .unwrap()
        .push(script["steps"][0].clone());
    assert!(approve(extra).is_none());
    for model in [
        "",
        "http://localhost",
        "remote:Cloud",
        "a:b:c",
        "a/../b",
        "x@server",
    ] {
        assert!(Model::local(model.into()).is_none());
    }
    assert!(Model::local("example-model:1.5b".into()).is_some());
}

#[tokio::test]
#[ignore = "requires an operator-selected model on local loopback"]
async fn live_local_model() {
    let world = World::builtin().unwrap();
    let c = player().c;
    let cast = Cast::new(&world, &c).unwrap();
    let model = Model::local(std::env::var("BAYLEE_REALM_STORY_MODEL").unwrap()).unwrap();
    let response = local::plan(model, cast.facts(&world, &c))
        .await
        .expect("no complete structured response");
    let steps = cast
        .approve(&world, response)
        .expect("story rejected by server rules");
    assert!(playable(&world, &steps));
    println!("Validated three handovers in German and English.");
}

#[tokio::test]
async fn a_local_response_is_bound_to_the_latest_character_and_contains_no_identity() {
    let world = World::builtin().unwrap();
    let model = Model::local("fixture".to_string()).unwrap();
    let mut p = player();
    let session = Uuid::now_v7();
    let mut queue = Planner::new(Some(model));
    let payload = draft(&world, &p.c);
    queue.submit(&world, session, &p, |_, _| async move {
        serde_json::from_value(payload).ok()
    });
    let facts = serde_json::to_value(Cast::new(&world, &p.c).unwrap().facts(&world, &p.c)).unwrap();
    let body = facts.to_string();
    for private in [
        &p.identity.name,
        &p.identity.owner,
        &p.c.name,
        &session.to_string(),
        &p.c.id.to_string(),
    ] {
        assert!(!body.contains(private));
    }
    assert!(
        facts["speakers"]
            .as_array()
            .unwrap()
            .iter()
            .any(|npc| npc["met"] == true && npc["history"]["en"].is_string())
    );
    let (ticket, answer) = timeout(Duration::from_secs(3), async {
        loop {
            if let Some(done) = queue.poll() {
                break done;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    assert_eq!(ticket.session, session);
    p.c.revision += 1;
    p.c.gold += 15;
    let next = ticket.apply(&world, &p, answer).unwrap();
    assert_eq!(next.tale[0].title.en, "Feather 0");
    assert_eq!(next.gold, p.c.gold);
    assert_eq!(next.revision, p.c.revision);
    assert!(p.c.tale.is_empty());
    assert!(available(&world, &next).is_empty());
}

#[tokio::test]
async fn an_unavailable_model_never_blocks_or_overwrites_a_reservation() {
    let world = World::builtin().unwrap();
    let model = Model::local("fixture".to_owned()).unwrap();
    let silent = |_, _| std::future::pending::<Option<Draft>>();
    let mut p = player();
    let session = Uuid::now_v7();
    let mut off = Planner::new(None);
    off.submit(&world, session, &p, silent);
    assert!(off.tasks.is_empty());
    let mut queue = Planner::new(Some(model));
    queue.submit(&world, session, &p, silent);
    queue.submit(&world, session, &p, silent);
    assert_eq!(queue.tasks.len(), 1);
    for _ in 0..5 {
        queue.submit(&world, Uuid::now_v7(), &player(), silent);
    }
    assert_eq!(queue.tasks.len(), CAPACITY);
    queue.tasks.shutdown().await;
    assert!(queue.tasks.is_empty());
    drop(queue);
    let character = p.c.id;
    let ticket = || Ticket {
        session,
        character,
        cast: Cast::new(&world, &player().c).unwrap(),
    };
    p.busy = true;
    assert!(ticket().apply(&world, &p, None).is_none());
    assert!(ticket().apply(&world, &player(), None).is_none());
    p.busy = false;
    let next = ticket().apply(&world, &p, None).unwrap();
    assert_eq!(next.tale.len(), 3);
    p.c = next;
    assert!(ticket().apply(&world, &p, None).is_none());
}
