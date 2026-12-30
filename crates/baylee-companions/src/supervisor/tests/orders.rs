//! What an administrator orders, over the same pretending programs.

use super::*;
use crate::order::{ANSWER, ORDER, Order, Refused, Restarts, What};
use crate::wire::Turn;
use std::os::unix::fs::DirBuilderExt as _;

const HELD_UP: &str = "1 running games would end";

fn v(text: &str) -> Version {
    Version::parse(text).unwrap()
}

fn back(to: &str) -> What {
    What::Back { version: v(to) }
}

fn install(version: &str) -> What {
    What::Install {
        version: v(version),
    }
}

fn hold(version: &str) -> What {
    What::Hold {
        version: v(version),
    }
}

const AGENT_ANEW: What = What::Restart {
    part: Restarts::Agent,
};
const GATEWAY_ANEW: What = What::Restart {
    part: Restarts::Gateway,
};

impl World {
    /// The directory the gateway shares with the supervisor of now.
    fn run(&self) -> Option<PathBuf> {
        let dirs = std::fs::read_dir(self.at("state")).ok()?;
        dirs.flatten()
            .map(|entry| entry.path())
            .find(|dir| dir.join(Says::FILE).is_file())
    }

    /// Orders it as the gateway does: why not, or nothing where it is done or
    /// waits.
    async fn order(&self, what: What) -> Option<Refused> {
        static ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let id = ID
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            .to_string();
        self.until("a gateway", |w| w.run().is_some()).await;
        let run = self.run().unwrap();
        Order {
            id: id.clone(),
            what,
        }
        .put(&run)
        .unwrap();
        let answer = || crate::order::Answer::to(&id, &run);
        self.until("an answer", |_| answer().is_some()).await;
        answer().unwrap().refused
    }

    fn game(&self, runs: bool) {
        if runs {
            self.wish("holds", HELD_UP);
        } else {
            std::fs::remove_file(self.at("home/holds")).unwrap();
        }
    }

    /// Until `version` runs with its agent and may be left again.
    async fn runs(&self, version: &str) {
        self.until(&format!("{version} runs"), |w| {
            let told = w.told();
            told.update.installed == version
                && told
                    .parts
                    .first()
                    .is_some_and(|row| row.state == State::Running)
                && w.record().trial.is_none_or(|trial| trial.up)
        })
        .await;
    }

    /// `lines` in the log, one behind the other and with nothing between but
    /// what the parts say.
    fn in_order(&self, lines: &[String]) -> bool {
        let mut log = self.log();
        log.retain(|line| !line.contains(" says: "));
        log.windows(lines.len()).any(|some| some == lines)
    }
}

/// Every release published and listed up to `last`, on a machine that began
/// with the first one's package.
async fn grown(kinds: &[Kind]) -> (World, Going, PathBuf) {
    let world = World::new();
    let own = world.publish(FIRST);
    let going = go(world.setup(&own, &[]));
    world.runs(OLD).await;
    for kind in kinds {
        world.publish(*kind);
        world.list(&[kind.version]);
        world.runs(kind.version).await;
    }
    (world, going, own)
}

/// Back to the operator's own program once no game minds. The one that ran is
/// held: neither a look nor a restart brings it back, and that is no failure.
/// Whoever wants it again says so.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_goes_back_and_the_newer_release_waits_for_a_word() {
    let (world, going, own) = grown(&[SECOND]).await;
    assert_eq!(world.told().update.back.as_deref(), Some(OLD));
    assert_eq!(world.order(back("0.5.3")).await, Some(Refused::Unknown));

    world.game(true);
    assert_eq!(world.order(back(OLD)).await, None);
    world
        .until("it waits for the game", |w| {
            w.told().update.turn
                == Some(Turn::Back {
                    version: OLD.into(),
                })
        })
        .await;
    let update = world.told().update;
    assert_eq!(update.stage, Stage::Ready, "as the gateway counts for one");
    assert!(update.ends_at.is_some(), "no game holds it for ever");
    for other in [back(OLD), AGENT_ANEW] {
        assert_eq!(world.order(other).await, Some(Refused::Busy));
    }
    // Another thought.
    assert_eq!(world.order(hold(OLD)).await, None);
    world
        .until("nothing waits", |w| {
            let update = w.told().update;
            (update.turn, update.stage, update.ends_at) == (None, Stage::Idle, None)
        })
        .await;
    assert_eq!(world.record().waits, None);

    assert_eq!(world.order(back(OLD)).await, None);
    world.game(false);
    world.runs(OLD).await;
    assert!(
        world.in_order(&[
            format!("gateway {NEW} stops"),
            format!("agent {NEW} stops"),
            format!("gateway {OLD} starts, later schema true"),
        ]),
        "{:?}",
        world.log()
    );
    let record = world.record();
    assert_eq!(record.current.as_deref(), Some(OLD));
    assert_eq!((record.trial, record.previous), (None, None));
    world
        .until("it is looked for again", |w| {
            w.says(NEW, "is held back by an administrator")
        })
        .await;
    let update = world.told().update;
    assert!(!update.failed, "that is nobody's fault: {update:?}");
    let held = update.held.expect("the page says it");
    assert_eq!(held.version, NEW);
    assert!(unix_now() - held.since < 60);
    assert_eq!(update.back, None);

    going.stop().await;
    let going = go(world.setup(&own, &[]));
    world.runs(OLD).await;
    tokio::time::sleep(Duration::from_millis(700)).await;
    assert_eq!(world.count(&format!("gateway {NEW} starts")), 1);
    assert!(world.told().update.held.is_some(), "still");

    assert_eq!(world.order(install(NEW)).await, None);
    world.runs(NEW).await;
    let record = world.record();
    assert_eq!((record.held.len(), record.bad.len()), (0, 0));
    assert_eq!(record.wish, None);
    assert_eq!(record.turns.len(), 3, "counted over both releases");
    going.stop().await;
}

/// A newer release than the one that is held is installed as ever.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn what_is_held_back_holds_up_no_newer_one() {
    let (world, going, _own) = grown(&[SECOND]).await;
    assert_eq!(world.order(back(OLD)).await, None);
    world.runs(OLD).await;
    world.publish(THIRD);
    world.list(&[NEW, LAST]);
    world.runs(LAST).await;
    let record = world.record();
    assert_eq!(record.held.len(), 0, "it is overtaken");
    assert_eq!(record.trial.unwrap().before, OLD);
    assert_eq!(world.told().update.held, None);
    going.stop().await;
}

/// The release one goes back to passes what an update passes: it is still
/// published, by somebody known, and what lies here is what was signed. Where
/// it had not stood its trial it goes on with that.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_way_back_is_checked_as_an_update_is() {
    let (world, going, _own) = grown(&[SECOND, THIRD]).await;
    assert_eq!(world.told().update.back.as_deref(), Some(NEW));
    assert_eq!(world.order(back(OLD)).await, Some(Refused::Unknown));
    let manifest = format!(
        "/download/{}/{}",
        release_tag(&format!("v{NEW}")),
        Names::of(NEW).manifest
    );
    let mut whole = Vec::new();
    world.server.change(&manifest, |bytes| {
        whole.clone_from(&bytes);
        Answer::Missing
    });
    assert_eq!(world.order(back(NEW)).await, Some(Refused::Withdrawn));
    world.server.put(&manifest, Answer::Half(whole.clone()));
    assert_eq!(world.order(back(NEW)).await, Some(Refused::Unreachable));
    world.server.put(&manifest, Answer::Whole(whole));
    let foreign = ed25519_dalek::SigningKey::from_bytes(&[9; 32]);
    world.sign(NEW, by(&[&foreign]));
    assert_eq!(world.order(back(NEW)).await, Some(Refused::Gone));
    world.sign(NEW, by(&[&key()]));

    let package = world
        .packages()
        .into_iter()
        .find(|name| name.starts_with(NEW))
        .unwrap();
    let engine = world.at(&format!("state/packages/{package}/baylee-engine-server"));
    let signed = std::fs::read(&engine).unwrap();
    std::fs::write(&engine, [&signed[..], b" "].concat()).unwrap();
    assert_eq!(world.order(back(NEW)).await, Some(Refused::Gone));
    std::fs::write(&engine, &signed).unwrap();
    assert_eq!(world.count(&format!("gateway {NEW} starts")), 1);

    let under = world.record().trial.unwrap().under.unwrap();
    assert_eq!(world.order(back(NEW)).await, None);
    world.runs(NEW).await;
    let record = world.record();
    assert_eq!(record.current.as_deref(), Some(NEW));
    let trial = record.trial.unwrap();
    assert_eq!(trial.version, NEW, "it had not shown enough yet");
    assert_eq!((trial.died, trial.before), (under.died, under.before));
    assert_eq!(world.told().update.back.as_deref(), Some(OLD));
    going.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_database_that_changed_for_good_bars_the_way_back() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish(Kind {
        leads_back: false,
        ..SECOND
    });
    world.list(&[NEW]);
    let going = go(world.setup(&own, &[]));
    world
        .until("it asks", |w| w.told().update.stage == Stage::Asks)
        .await;
    assert_eq!(world.told().update.back, None);
    let choice = Choice {
        yes: Some(NEW.into()),
        ..Choice::default()
    };
    choice.write(&world.at("state")).unwrap();
    world.runs(NEW).await;
    assert_eq!(world.told().update.back, None);
    assert_eq!(world.order(back(OLD)).await, Some(Refused::Barred));
    going.stop().await;
}

/// A way back waits no longer for games than a release does.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn games_hold_a_way_back_up_for_a_time_only() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish(SECOND);
    world.list(&[NEW]);
    let going = go(world.setup(&own, &[("BAYLEE_TEST_WAITS_MS", "2500")]));
    world.runs(NEW).await;
    world.game(true);
    let began = Instant::now();
    assert_eq!(world.order(back(OLD)).await, None);
    world
        .until("it waits", |w| w.told().update.turn.is_some())
        .await;
    world.runs(OLD).await;
    assert!(began.elapsed() > Duration::from_secs(2), "it did wait");
    assert_eq!(world.record().waits, None);
    going.stop().await;
}

/// The one that waits is held back and let go again.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_release_that_waits_is_held_back_and_released() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish(SECOND);
    world.list(&[NEW]);
    world.game(true);
    let going = go(world.setup(&own, &[]));
    let ready = |w: &World| w.told().update.stage == Stage::Ready;
    world.until("it waits", ready).await;
    assert_eq!(world.order(GATEWAY_ANEW).await, Some(Refused::Busy));
    assert_eq!(
        world.order(back(OLD)).await,
        Some(Refused::Unknown),
        "the operator started the one that runs"
    );
    assert_eq!(world.order(hold(LAST)).await, Some(Refused::Unknown));
    assert_eq!(world.order(hold(NEW)).await, None);
    world
        .until("it is held", |w| {
            let update = w.told().update;
            update.stage == Stage::Idle && update.held.is_some_and(|held| held.version == NEW)
        })
        .await;
    world.game(false);
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(world.told().update.installed, OLD);
    assert_eq!(world.count("gateway"), 1);
    assert_eq!(world.order(install(NEW)).await, None);
    world.runs(NEW).await;
    assert_eq!(world.fetched(NEW), 1, "it was here all the time");
    going.stop().await;
}

/// Where nothing is installed by itself, an order installs the one it names
/// and none after it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_order_installs_one_release_where_they_are_only_told() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish(SECOND);
    world.list(&[NEW]);
    let going = go(world.setup(&own, &[]).tells(&world));
    world
        .until("it is told", |w| {
            w.told().update.available.as_deref() == Some(NEW) && w.told().update.package
        })
        .await;
    assert_eq!(world.fetched(NEW), 0);
    assert_eq!(world.order(install(LAST)).await, Some(Refused::Unknown));
    assert_eq!(world.order(install(NEW)).await, None);
    world.runs(NEW).await;
    world.publish(THIRD);
    world.list(&[LAST]);
    world
        .until("the next is told", |w| {
            w.told().update.available.as_deref() == Some(LAST)
        })
        .await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(world.fetched(LAST), 0);
    going.stop().await;
}

impl Setup {
    /// With updates only told, as an administrator chose.
    fn tells(self, world: &World) -> Self {
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(world.at("state"))
            .unwrap();
        let choice = Choice {
            mode: Some(Mode::Tell),
            ..Choice::default()
        };
        choice.write(&world.at("state")).unwrap();
        self
    }
}

/// The gateway alone, and the agent within a gateway that has stored its games.
/// Neither ends a game, and neither is a fault of the release on trial.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_part_is_started_anew_when_no_game_minds() {
    let (world, going, _own) = grown(&[SECOND]).await;
    world.game(true);
    assert_eq!(world.order(GATEWAY_ANEW).await, None);
    world
        .until("it waits", |w| {
            w.told().update.turn
                == Some(Turn::Restart {
                    part: Restarts::Gateway,
                })
        })
        .await;
    assert_eq!(world.told().update.ends_at, None, "it never ends a game");
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(world.count(&format!("gateway {NEW} stops")), 0);
    world.game(false);
    let starts = format!("gateway {NEW} starts, later schema false");
    world
        .until("a new gateway", |w| w.count(&starts) == 2)
        .await;
    world.runs(NEW).await;
    assert!(world.in_order(&[format!("gateway {NEW} stops"), starts.clone()]));
    assert_eq!(world.count(&format!("agent {NEW} stops")), 0);
    // The new gateway writes its line before its supervisor has told of it.
    world
        .until("the turn is over", |w| {
            let update = w.told().update;
            (update.turn, update.stage) == (None, Stage::Idle)
        })
        .await;

    assert_eq!(world.order(AGENT_ANEW).await, None);
    world
        .until("a new agent", |w| {
            w.count(&format!("agent {NEW} starts")) == 2
        })
        .await;
    world.runs(NEW).await;
    assert!(world.in_order(&[
        format!("gateway {NEW} stops"),
        format!("agent {NEW} stops"),
        starts.clone(),
    ]));
    let trial = world.record().trial.unwrap();
    assert_eq!((trial.died.len(), trial.fault), (0, None));

    // Two of six are used up. Each has to be over before the next is taken.
    for times in 4..=7 {
        assert_eq!(world.order(GATEWAY_ANEW).await, None);
        world
            .until("it did", |w| {
                w.count(&starts) == times && w.told().update.turn.is_none()
            })
            .await;
        world.runs(NEW).await;
    }
    assert_eq!(world.order(GATEWAY_ANEW).await, Some(Refused::Often));
    assert_eq!(world.order(back(OLD)).await, Some(Refused::Often));
    going.stop().await;
}

/// A restart waits for its moment for a while, and ends no game for it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_restart_nobody_makes_room_for_does_not_come() {
    let world = World::new();
    let own = world.publish(FIRST);
    let mut setup = world.setup(&own, &[]);
    setup.pace.restart_waits = Duration::from_millis(400);
    setup.pace.look = Duration::from_hours(1);
    let going = go(setup);
    world.runs(OLD).await;
    world.game(true);
    assert_eq!(world.order(AGENT_ANEW).await, None);
    world
        .until("it is said", |w| {
            w.told()
                .update
                .result
                .is_some_and(|said| said.contains("the agent was not started anew"))
        })
        .await;
    world.game(false);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(world.count("gateway"), 1, "{:?}", world.log());
    assert_eq!(world.told().update.stage, Stage::Idle);
    going.stop().await;
}

/// A release that goes in starts everything anew, so nobody waits for a part.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_release_that_gets_ready_takes_a_restart_s_place() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.game(true);
    let going = go(world.setup(&own, &[]));
    world.runs(OLD).await;
    assert_eq!(world.order(GATEWAY_ANEW).await, None);
    world.publish(SECOND);
    world.list(&[NEW]);
    world
        .until("the release waits", |w| {
            let update = w.told().update;
            update.turn.is_none() && update.stage == Stage::Ready && update.ends_at.is_some()
        })
        .await;
    world.game(false);
    world.runs(NEW).await;
    assert_eq!(world.count(&format!("gateway {OLD} starts")), 1);
    going.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_look_is_ordered_six_times_an_hour() {
    let world = World::new();
    let own = world.publish(FIRST);
    let mut setup = world.setup(&own, &[]);
    setup.pace.look = Duration::from_hours(1);
    let going = go(setup);
    world.runs(OLD).await;
    let looks = |w: &World| {
        w.server
            .asked()
            .iter()
            .filter(|p| *p == "/releases")
            .count()
    };
    world
        .until("the first look", |w| w.says("newest", "release"))
        .await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    let before = looks(&world);
    world.publish(SECOND);
    world.list(&[NEW]);
    assert_eq!(world.order(What::Look).await, None);
    world.runs(NEW).await;
    assert!(looks(&world) > before);
    for _ in 0..6 {
        assert_eq!(world.order(What::Look).await, None);
    }
    assert_eq!(world.order(What::Look).await, Some(Refused::Often));
    going.stop().await;
}

/// The operator's setting stands, a program somebody built is not replaced,
/// and nobody here makes backups.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn what_cannot_be_done_is_refused_and_says_why() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish(SECOND);
    world.list(&[NEW]);
    let told = async |world: &World| {
        world
            .until("it is told", |w| {
                w.told().update.available.as_deref() == Some(NEW)
            })
            .await;
    };
    let going = go(world.setup(&own, &[("BAYLEE_UPDATES", "tell")]));
    told(&world).await;
    for order in [install(NEW), hold(NEW), back(OLD)] {
        assert_eq!(world.order(order).await, Some(Refused::Operator));
    }
    assert_eq!(world.order(What::Backup).await, Some(Refused::Unknown));
    going.stop().await;

    let going = go(world.setup(&own, &[("BAYLEE_PACKAGES", "off")]));
    world
        .until("a new start", |w| w.count("gateway") == 3)
        .await;
    // Its directory is not in the state directory: it has none.
    going.stop().await;

    // Built here.
    let gateway = own.join("baylee-gateway");
    let text = std::fs::read(&gateway).unwrap();
    std::fs::write(&gateway, [&text[..], b" "].concat()).unwrap();
    std::fs::remove_file(world.at("home/told")).unwrap();
    let mut setup = world.setup(&own, &[]);
    setup.dirty = true;
    let going = go(setup);
    told(&world).await;
    assert_eq!(world.order(install(NEW)).await, Some(Refused::Built));
    let choice = Choice {
        mode: Some(Mode::Off),
        ..Choice::default()
    };
    choice.write(&world.at("state")).unwrap();
    world
        .until("it is off", |w| w.told().update.mode == Mode::Off)
        .await;
    for order in [What::Look, install(NEW)] {
        assert_eq!(world.order(order).await, Some(Refused::Off));
    }
    going.stop().await;
}

/// Whatever else lies where orders are put is gone, has no answer and sets
/// nothing off; the next order is heard.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn what_is_no_order_is_dropped() {
    let world = World::new();
    let own = world.publish(FIRST);
    let going = go(world.setup(&own, &[]));
    world.runs(OLD).await;
    let run = world.run().unwrap();
    for text in [
        "{",
        r#"{"id":"1","what":{"restart":{"part":"everything"}}}"#,
        r#"{"id":"1","what":{"back":{"version":"0.5.3"}},"force":true}"#,
    ] {
        std::fs::write(run.join(ORDER), text).unwrap();
        world
            .until("it is gone", |_| !run.join(ORDER).exists())
            .await;
    }
    assert!(!run.join(ANSWER).exists());
    assert_eq!(world.count("gateway"), 1);
    assert_eq!(world.order(GATEWAY_ANEW).await, None);
    world.until("it did", |w| w.count("gateway") == 3).await;
    going.stop().await;
}
