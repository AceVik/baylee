//! The supervisor over programs that only pretend (`examples/fake-part.rs`),
//! a release signed with the tests' key and a server on loopback.

use super::*;
use crate::testkit::{Answer, Release, Server, key};
use serde_json::json;
use std::os::unix::fs::OpenOptionsExt as _;

const OLD: &str = "0.5.4-beta.o1";
const NEW: &str = "0.5.5-beta.o1";
const OLD_COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const NEW_COMMIT: &str = "89abcdef0123456789abcdef0123456789abcdef";

struct World {
    dir: tempfile::TempDir,
    server: Server,
}

/// How one version's programs behave.
#[derive(Clone, Copy)]
struct Kind {
    version: &'static str,
    commit: &'static str,
    fault: &'static str,
    /// Whether the version before can read this one's database.
    leads_back: bool,
}

const FIRST: Kind = Kind {
    version: OLD,
    commit: OLD_COMMIT,
    fault: "",
    leads_back: true,
};
const SECOND: Kind = Kind {
    version: NEW,
    commit: NEW_COMMIT,
    ..FIRST
};

/// The example, wherever this Cargo leaves it: beside the tests' directory, or
/// in a directory of its own (as `baylee-ops`' tests find theirs); the newest.
fn fake() -> PathBuf {
    let exe = std::env::current_exe().unwrap();
    let own = exe.parent().unwrap();
    let units = own.ancestors().nth(2).unwrap();
    let mut dirs = vec![own.parent().unwrap().join("examples")];
    dirs.extend(
        own.ancestors()
            .nth(4)
            .map(|profile| profile.join("examples")),
    );
    let units = std::fs::read_dir(units).into_iter().flatten().flatten();
    dirs.extend(units.map(|unit| unit.path().join("out")));
    dirs.iter()
        .flat_map(|dir| std::fs::read_dir(dir).into_iter().flatten().flatten())
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().replace('_', "-");
            name.strip_prefix("fake-part").is_some_and(|rest| {
                rest.is_empty()
                    || rest
                        .strip_prefix('-')
                        .is_some_and(|hash| hash.chars().all(|c| c.is_ascii_hexdigit()))
            })
        })
        .filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path())))
        .max()
        .unwrap_or_else(|| panic!("fake-part is not built; looked in {dirs:?}"))
        .1
}

/// Writes one version's four programs into `dir`.
fn programs(dir: &Path, kind: Kind) {
    std::fs::create_dir_all(dir).unwrap();
    let mut migrations = vec![json!({"name": "a"})];
    if kind.version != OLD {
        migrations.push(json!({"name": "b", "readable_by": kind.leads_back.then_some(OLD)}));
    }
    for program in crate::parts::PACKAGE_PROGRAMS {
        let own = json!({
            "program": program, "version": kind.version, "commit": kind.commit,
            "fault": kind.fault, "schema": {"migrations": migrations},
        });
        // A small file of its own that the example is the interpreter of.
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o755)
            .open(dir.join(program))
            .unwrap();
        let text = format!("#!{}\n{own}\n", fake().display());
        std::io::Write::write_all(&mut file, text.as_bytes()).unwrap();
    }
}

impl World {
    fn new() -> Self {
        let dir = tempfile::Builder::new()
            .prefix("b")
            .tempdir_in("/tmp")
            .unwrap();
        std::fs::create_dir(dir.path().join("home")).unwrap();
        let world = Self {
            dir,
            server: Server::start(),
        };
        world.list(&[]);
        world
    }

    fn at(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    /// Packs a version and publishes its server package.
    fn publish(&self, kind: Kind) -> PathBuf {
        let built = self.at(&format!("built-{}", kind.version));
        programs(&built, kind);
        Release::pack(kind.version, kind.commit, &built, &key()).publish(&self.server);
        built
    }

    /// What GitHub lists as released.
    fn list(&self, versions: &[&str]) {
        let list: Vec<_> = versions
            .iter()
            .flat_map(|version| {
                ["", "server/"].map(|kind| {
                    json!({"tag_name": format!("{kind}v{version}"), "prerelease": true,
                           "html_url": "https://github.com/AceVik/baylee", "assets": []})
                })
            })
            .collect();
        let body = serde_json::to_vec(&list).unwrap();
        self.server.put("/releases", Answer::Whole(body));
    }

    fn setup(&self, beside: &Path, more: &[(&str, &str)]) -> Setup {
        let ms = Duration::from_millis;
        let mut env: Vec<(OsString, OsString)> = vec![
            ("PATH".into(), std::env::var_os("PATH").unwrap()),
            ("HOME".into(), self.at("home").into()),
            ("BAYLEE_STATE_DIR".into(), self.at("state").into()),
            (
                "DATABASE_URL".into(),
                "postgres://a-secret@nowhere/x".into(),
            ),
            ("BAYLEE_ADMIN_TOKEN".into(), "another-secret".into()),
            ("BAYLEE_AGENT_NAME".into(), "mine".into()),
        ];
        env.extend(more.iter().map(|(n, v)| ((*n).into(), (*v).into())));
        Setup {
            gateway: beside.join("baylee-gateway"),
            beside: beside.to_owned(),
            version: Version::parse(OLD).unwrap(),
            commit: OLD_COMMIT.into(),
            dirty: false,
            build: format!("{OLD} ({})", &OLD_COMMIT[..10]),
            env,
            source: Source::test(&self.server.base, key().verifying_key()),
            pace: Pace {
                tick: ms(20),
                look: ms(300),
                retry: ms(100),
                retry_most: ms(400),
                first_word: ms(5000),
                healthy: ms(4000),
                again: ms(50),
                again_most: ms(400),
                steady: ms(10_000),
                gateway_stops: ms(5000),
                part_stops: ms(5000),
            },
        }
    }

    fn log(&self) -> Vec<String> {
        std::fs::read_to_string(self.at("home/log"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn told(&self) -> Told {
        std::fs::read_to_string(self.at("home/told"))
            .ok()
            .and_then(|line| Told::read(&line))
            .unwrap_or_default()
    }

    fn wish(&self, name: &str, text: &str) {
        std::fs::write(self.at("home").join(name), text).unwrap();
    }

    fn record(&self) -> Record {
        Record::read(&self.at("state"))
    }

    async fn until(&self, what: &str, is: impl Fn(&Self) -> bool) {
        let end = Instant::now() + Duration::from_secs(30);
        while !is(self) {
            assert!(
                Instant::now() < end,
                "never: {what}\nlog: {:#?}\ntold: {:#?}\nrecord: {:?}",
                self.log(),
                self.told(),
                self.record()
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    async fn logged(&self, line: &str) {
        self.until(line, |world| world.log().iter().any(|l| l == line))
            .await;
    }

    fn packages(&self) -> Vec<String> {
        let mut names: Vec<_> = std::fs::read_dir(self.at("state/packages"))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .filter(|name| !name.starts_with('.'))
            .collect();
        names.sort();
        names
    }
}

struct Going {
    stop: tokio::sync::oneshot::Sender<()>,
    task: tokio::task::JoinHandle<Result<i32, String>>,
}

fn go(setup: Setup) -> Going {
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let task = tokio::spawn(run(setup, async {
        let _ = stopped.await;
    }));
    Going { stop, task }
}

impl Going {
    async fn stop(self) -> i32 {
        self.stop.send(()).unwrap();
        self.task.await.unwrap().unwrap()
    }
}

type Many = Result<(), Box<dyn std::error::Error>>;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn what_lies_beside_the_gateway_is_started_and_stopped_in_order() -> Many {
    let world = World::new();
    programs(&world.at("own"), FIRST);
    let going = go(world.setup(&world.at("own"), &[("BAYLEE_PACKAGES", "off")]));
    world
        .until("the agent runs", |w| {
            w.told()
                .parts
                .first()
                .is_some_and(|r| r.state == State::Running)
        })
        .await;
    assert_eq!(world.told().parts[0].source, "beside the gateway");
    let say = world.told().parts[0].say.clone().unwrap();
    assert_eq!(say, "BAYLEE_PACKAGES=off: no package is fetched");
    assert_eq!(world.told().release, None);
    assert_eq!(going.stop().await, 0);
    assert_eq!(
        world.log(),
        [
            format!("gateway {OLD} starts, later schema false"),
            format!("agent {OLD} starts with 2 engines"),
            format!("gateway {OLD} stops"),
            format!("agent {OLD} stops"),
        ]
    );
    assert!(world.server.asked().is_empty());

    // The agent has its own environment and nothing of the gateway's.
    let agent = std::fs::read_to_string(world.at("home/agent.env"))?;
    let mut names: Vec<_> = agent.lines().filter_map(|l| l.split('=').next()).collect();
    names.retain(|name| *name != "__CF_USER_TEXT_ENCODING");
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "BAYLEE_AGENT_NAME",
            "BAYLEE_AGENT_TOKEN",
            "BAYLEE_ENGINE_BIN",
            "BAYLEE_ENGINE_BINS",
            "BAYLEE_GATEWAY",
            "BAYLEE_SUPERVISED",
            "HOME",
            "PATH",
        ]
    );
    let gateway = std::fs::read_to_string(world.at("home/gateway.env"))?;
    let of = |env: &str| {
        env.lines()
            .find_map(|l| l.strip_prefix("BAYLEE_AGENT_TOKEN="))
            .map(str::to_owned)
    };
    assert_eq!(of(&agent), of(&gateway));
    assert_eq!(of(&agent).unwrap().len(), 64);
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lone_gateway_fetches_the_rest_and_a_killed_agent_comes_back() {
    let world = World::new();
    let built = world.publish(FIRST);
    // Only the gateway, as somebody who builds it alone has it.
    std::fs::create_dir(world.at("own")).unwrap();
    std::fs::copy(built.join("baylee-gateway"), world.at("own/baylee-gateway")).unwrap();
    let going = go(world.setup(&world.at("own"), &[]));
    world
        .logged(&format!("agent {OLD} starts with 2 engines"))
        .await;
    world
        .until("the release is named", |w| w.told().release.is_some())
        .await;
    let release = world.told().release.unwrap();
    assert_eq!(
        (release.version.as_str(), release.commit.as_str()),
        (OLD, OLD_COMMIT)
    );
    assert_eq!(release.engines.len(), 2);

    world.wish("agent-ends", "");
    world
        .until("a second agent", |w| {
            w.log().iter().filter(|l| l.starts_with("agent")).count() == 2
        })
        .await;
    // The gateway asks to be started again, and later ends by itself.
    world.wish("gateway-again", "");
    world
        .until("a second gateway", |w| {
            w.log().iter().filter(|l| l.starts_with("gateway")).count() == 2
        })
        .await;
    assert!(!going.task.is_finished());
    world.wish("gateway-ends", "");
    assert_eq!(going.task.await.unwrap(), Ok(7));
    assert_eq!(world.log().last().unwrap(), &format!("agent {OLD} stops"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_installed_package_goes_over_to_the_next_release_when_no_game_minds() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.wish("holds", "1 running games would end");
    let going = go(world.setup(&own, &[]));
    world
        .logged(&format!("agent {OLD} starts with 2 engines"))
        .await;
    world
        .until("it is a package's", |w| w.told().update.package)
        .await;
    let archive = |version: &str| format!("server/v{version}/baylee-server-{version}");
    let fetched = |w: &World, version: &str| {
        w.server
            .asked()
            .iter()
            .any(|p| p.contains(&archive(version)) && p.ends_with(".tar.gz"))
    };
    assert!(!fetched(&world, OLD), "its programs lay beside it");

    // Its server package alone is not a release yet.
    world.publish(SECOND);
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(!fetched(&world, NEW));
    world.list(&["0.5.3", OLD, NEW]);
    world
        .until("it stands ready", |w| w.told().update.stage == Stage::Ready)
        .await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(world.log().len(), 2, "a game holds it: {:?}", world.log());

    // A game was begun on the old engines and is kept.
    world.wish("revisions", OLD_COMMIT);
    std::fs::remove_file(world.at("home/holds")).unwrap();
    world
        .until("it is installed", |w| {
            w.record().current.as_deref() == Some(NEW)
        })
        .await;
    world
        .until("it is said", |w| w.told().update.installed == NEW)
        .await;
    assert_eq!(
        world.log()[2..],
        [
            format!("gateway {OLD} stops"),
            format!("agent {OLD} stops"),
            format!("gateway {NEW} starts, later schema false"),
            format!("agent {NEW} starts with 4 engines"),
        ]
    );
    let told = world.told();
    assert_eq!(told.release.unwrap().version, NEW);
    assert_eq!(
        (told.update.stage, told.update.available),
        (Stage::Idle, None)
    );
    going.stop().await;

    // The operator's own file is untouched, and the installed one is started
    // in its place; unless updates are off.
    let going = go(world.setup(&own, &[]));
    world
        .until("the new one again", |w| {
            w.log()
                .iter()
                .filter(|l| l.starts_with(&format!("gateway {NEW} starts")))
                .count()
                == 2
        })
        .await;
    going.stop().await;
    let going = go(world.setup(&own, &[("BAYLEE_UPDATES", "off")]));
    world
        .logged(&format!("gateway {OLD} starts, later schema true"))
        .await;
    going.stop().await;
    assert_eq!(world.packages().len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_release_that_does_not_come_up_gives_way_to_the_old_one_for_good() {
    for fault in ["exits", "silent"] {
        let world = World::new();
        let own = world.publish(FIRST);
        world.publish(Kind { fault, ..SECOND });
        world.list(&[NEW]);
        let going = go(world.setup(&own, &[]));
        world
            .logged(&format!("gateway {NEW} starts, later schema false"))
            .await;
        world
            .logged(&format!("gateway {OLD} starts, later schema true"))
            .await;
        world
            .until("the old one runs", |w| {
                w.told()
                    .parts
                    .first()
                    .is_some_and(|r| r.state == State::Running)
                    && w.told().update.installed == OLD
            })
            .await;
        tokio::time::sleep(Duration::from_millis(800)).await;
        let tries = world
            .log()
            .iter()
            .filter(|l| l.starts_with(&format!("gateway {NEW} starts")))
            .count();
        assert_eq!(tries, 1, "{fault}");
        let record = world.record();
        assert_eq!((record.current, record.bad), (None, vec![NEW.to_owned()]));
        assert!(
            world
                .told()
                .update
                .result
                .unwrap()
                .contains("not tried again")
        );
        going.stop().await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_release_without_a_way_back_waits_for_a_yes() {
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
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(world.log().iter().all(|l| !l.contains(NEW)));
    let state = world.at("state");
    let choice = |yes: &str| Choice {
        mode: None,
        yes: Some(yes.into()),
    };
    choice("0.5.6").write(&state).unwrap();
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(world.told().update.stage, Stage::Asks);
    choice(NEW).write(&state).unwrap();
    world
        .until("it runs", |w| w.told().update.installed == NEW)
        .await;
    going.stop().await;

    // The operator's older file, asked for by hand, is not told to put up
    // with a database it cannot read.
    let going = go(world.setup(&own, &[("BAYLEE_UPDATES", "off")]));
    world
        .until("the old one again", |w| {
            w.log()
                .iter()
                .filter(|l| l.starts_with(&format!("gateway {OLD} starts")))
                .count()
                == 2
        })
        .await;
    assert!(world.log().iter().all(|l| !l.contains("later schema true")));
    going.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn who_only_wants_to_hear_of_it_only_hears_of_it() {
    // An administrator's choice, and a gateway somebody built.
    for built in [false, true] {
        let world = World::new();
        let own = world.publish(FIRST);
        world.publish(SECOND);
        world.list(&[NEW]);
        let beside = if built {
            let kind = Kind {
                commit: "ffffffffffffffffffffffffffffffffffffffff",
                ..FIRST
            };
            programs(&world.at("own"), kind);
            world.at("own")
        } else {
            crate::state::open(Some(world.at("state"))).unwrap();
            let tell = Choice {
                mode: Some(Mode::Tell),
                yes: None,
            };
            tell.write(&world.at("state")).unwrap();
            own
        };
        let mut setup = world.setup(&beside, &[]);
        if built {
            setup.commit = "ffffffffffffffffffffffffffffffffffffffff".into();
            setup.build = format!("{OLD} (ffffffffff)");
        }
        let going = go(setup);
        world
            .logged(&format!("agent {OLD} starts with 2 engines"))
            .await;
        world
            .until("it is named", |w| {
                w.told().update.available.as_deref() == Some(NEW)
            })
            .await;
        tokio::time::sleep(Duration::from_millis(400)).await;
        let asked = world.server.asked();
        assert!(
            !asked.iter().any(|p| p.ends_with(".tar.gz")),
            "nothing is downloaded: {asked:?}"
        );
        assert_eq!(world.told().update.package, !built);
        assert_eq!(world.told().release.is_some(), !built);
        // Switched to installing, a package follows at once.
        if !built {
            Choice::default().write(&world.at("state")).unwrap();
            world
                .until("it runs", |w| w.told().update.installed == NEW)
                .await;
        }
        going.stop().await;
    }
}

/// `cargo build-servers` makes one of the two engines, and most tables need
/// the other: the operator reads which, instead of tables that find none.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_missing_engine_is_named() {
    let world = World::new();
    programs(&world.at("own"), FIRST);
    std::fs::remove_file(world.at("own/baylee-engine-server")).unwrap();
    let going = go(world.setup(&world.at("own"), &[("BAYLEE_PACKAGES", "off")]));
    world
        .logged(&format!("agent {OLD} starts with 1 engines"))
        .await;
    let say = world.told().parts[0].say.clone().unwrap();
    assert!(say.contains("--no-default-features"), "{say}");
    going.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_typo_in_a_setting_starts_nothing() {
    let world = World::new();
    programs(&world.at("own"), FIRST);
    let setup = world.setup(&world.at("own"), &[("BAYLEE_UPDATES", "yes")]);
    let refused = go(setup).task.await.unwrap().unwrap_err();
    assert!(refused.contains("BAYLEE_UPDATES"), "{refused}");
    assert!(world.log().is_empty());
}

/// Whether a process is there, by `kill -0`.
fn lives(id: &str) -> bool {
    std::process::Command::new("kill")
        .args(["-0", id])
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap()
        .success()
}

/// Killed without a chance to say anything, the supervisor leaves nobody.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_killed_supervisor_leaves_no_process_and_its_log_no_secret() {
    let world = World::new();
    programs(&world.at("own"), FIRST);
    let log = std::fs::File::create(world.at("output")).unwrap();
    let mut parent = std::process::Command::new(fake())
        .env_clear()
        .env("FAKE_SUPERVISOR", world.at("own"))
        .env("FAKE_VERSION", OLD)
        .env("FAKE_BUILD", format!("{OLD} ({})", &OLD_COMMIT[..10]))
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env("HOME", world.at("home"))
        .env("BAYLEE_STATE_DIR", world.at("state"))
        .env("BAYLEE_PACKAGES", "off")
        .env("DATABASE_URL", "postgres://a-secret@nowhere/x")
        .stdout(log.try_clone().unwrap())
        .stderr(log)
        .spawn()
        .unwrap();
    world
        .until("the agent runs", |w| {
            w.told()
                .parts
                .first()
                .is_some_and(|r| r.state == State::Running)
        })
        .await;
    let read = |name: &str| std::fs::read_to_string(world.at(name)).unwrap();
    let ids = [read("home/gateway.pid"), read("home/agent.pid")];
    assert!(ids.iter().all(|id| lives(id)));

    // What anybody on the machine may read: the command lines, and the log.
    let env = read("home/agent.env");
    let token = env
        .lines()
        .find_map(|l| l.strip_prefix("BAYLEE_AGENT_TOKEN="))
        .unwrap();
    let lines = std::process::Command::new("ps")
        .args(["-o", "args=", "-p", &ids.join(",")])
        .output()
        .unwrap();
    let shown = String::from_utf8(lines.stdout).unwrap() + &read("output");
    assert!(shown.contains("baylee-agent") && shown.contains("agent | hello"));
    assert!(
        !shown.contains(token) && !shown.contains("a-secret"),
        "{shown}"
    );

    parent.kill().unwrap();
    parent.wait().unwrap();
    world
        .until("both are gone", |_| ids.iter().all(|id| !lives(id)))
        .await;
}

/// A game begun while a package was the installed one keeps that package,
/// and one nobody names any more goes, without a trace in the next agent.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_package_goes_when_the_last_game_on_it_is_over() {
    const OLDER: Kind = Kind {
        version: "0.5.3",
        commit: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        fault: "",
        leads_back: true,
    };
    for played in [true, false] {
        let world = World::new();
        let own = world.publish(FIRST);
        world.publish(OLDER);
        let setup = world.setup(&own, &[]);
        let state = crate::state::open(Some(world.at("state"))).unwrap();
        let store = Store::open(&state, setup.source.keys().to_vec()).unwrap();
        let signed = setup.source.signed(&store, OLDER.version).unwrap();
        drop(setup.source.package(&store, &signed).unwrap());
        if played {
            world.wish("revisions", &format!("{}\n", OLDER.commit));
        }
        let going = go(setup);
        if played {
            world
                .logged(&format!("agent {OLD} starts with 4 engines"))
                .await;
            tokio::time::sleep(Duration::from_millis(600)).await;
            assert_eq!(world.packages().len(), 2);
        } else {
            // Before the agent is first started or after it, as it comes.
            world
                .until("it is swept", |w| {
                    w.packages().len() == 1 && w.log().iter().any(|l| l.starts_with("agent"))
                })
                .await;
            world.wish("agent-ends", "");
            world
                .logged(&format!("agent {OLD} starts with 2 engines"))
                .await;
        }
        going.stop().await;
    }
}
