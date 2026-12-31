//! The supervisor over programs that only pretend (`examples/fake-part.rs`),
//! a release signed with the tests' key and a server on loopback.

use super::*;
use crate::launch::{NEEDS_A_PROGRAM, run};
use crate::testkit::{Answer, Release, Server, key, pace};
use crate::wire::EXIT_NO_DATABASE;
use crate::wire::Trouble;
use baylee_package::{Names, release_tag};
use serde_json::json;
use std::os::unix::fs::OpenOptionsExt as _;

mod orders;

const OLD: &str = "0.5.4-beta.o1";
const NEW: &str = "0.6.0-beta.o1";
const LAST: &str = "0.6.1-beta.o1";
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
const THIRD: Kind = Kind {
    version: LAST,
    commit: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
    ..FIRST
};
const OLDER: Kind = Kind {
    version: "0.5.3",
    commit: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    fault: "",
    leads_back: true,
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
        self.publish_as(kind, &key())
    }

    fn publish_as(&self, kind: Kind, signer: &ed25519_dalek::SigningKey) -> PathBuf {
        let built = self.at(&format!("built-{}", kind.version));
        programs(&built, kind);
        Release::pack(kind.version, kind.commit, &built, signer).publish(&self.server);
        built
    }

    /// Puts something else where the signature of a published version is,
    /// made from its manifest.
    fn sign(&self, version: &str, signature: impl FnOnce(&[u8]) -> Answer) {
        let names = Names::of(version);
        let tag = release_tag(&format!("v{version}"));
        let mut answer = None;
        self.server
            .change(&format!("/download/{tag}/{}", names.manifest), |manifest| {
                answer = Some(signature(&manifest));
                Answer::Whole(manifest)
            });
        let path = format!("/download/{tag}/{}", names.signature);
        self.server.put(&path, answer.unwrap());
    }

    /// How often the signature of a version was asked for.
    fn looked_at(&self, version: &str) -> usize {
        let signature = Names::of(version).signature;
        let asked = self.server.asked();
        asked.iter().filter(|p| p.ends_with(&signature)).count()
    }

    /// Whether the page says this of `version`.
    fn says(&self, version: &str, what: &str) -> bool {
        let said = self.told().update.result;
        said.is_some_and(|said| said.contains(version) && said.contains(what))
    }

    /// What stands in the way of the newer release, as a page is told it.
    fn trouble(&self) -> Option<Trouble> {
        self.told().update.trouble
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
        let release = format!(
            "{} {}",
            self.server.base,
            baylee_package::public_text(&key().verifying_key())
        );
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
            // For the supervisor a release brings.
            ("BAYLEE_TEST_PACKAGES".into(), release.into()),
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
            pace: pace(),
        }
    }

    /// The same as a process of its own: what an operator starts, and how it
    /// ends.
    fn start(&self, beside: &Path) -> std::process::Child {
        let setup = self.setup(beside, &[]);
        std::process::Command::new(&setup.gateway)
            .env_clear()
            .envs(setup.env)
            .spawn()
            .unwrap()
    }

    /// The process number `name` wrote down, once it has.
    async fn pid(&self, name: &str) -> String {
        let file = self.at("home").join(name);
        self.until(name, |_| {
            std::fs::read_to_string(&file).is_ok_and(|id| !id.is_empty())
        })
        .await;
        std::fs::read_to_string(&file).unwrap()
    }

    /// How often a line of the log begins so.
    fn count(&self, begins: &str) -> usize {
        self.log().iter().filter(|l| l.starts_with(begins)).count()
    }

    /// How often the archive of a version was asked for.
    fn fetched(&self, version: &str) -> usize {
        let archive = format!("server/v{version}/baylee-server-{version}");
        let asked = self.server.asked();
        asked
            .iter()
            .filter(|p| p.contains(&archive) && p.ends_with(".tar.gz"))
            .count()
    }

    fn log(&self) -> Vec<String> {
        std::fs::read_to_string(self.at("home/log"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn told(&self) -> Told {
        // It may be just being written.
        for _ in 0..100 {
            let Ok(line) = std::fs::read_to_string(self.at("home/told")) else {
                break;
            };
            if let Some(told) = Told::read(&line) {
                return told;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        Told::default()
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
                "never: {what}\nlog: {:#?}\ntold: {:#?}\nrecord: {:?}\nsupervisors: {}",
                self.log(),
                self.told(),
                self.record(),
                std::fs::read_to_string(self.at("home/supervisors")).unwrap_or_default()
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

/// Publishes the first version and leaves only its gateway in `own`, as
/// somebody who builds it alone has it.
fn lone(world: &World) {
    let built = world.publish(FIRST);
    alone(world, &built);
}

fn alone(world: &World, built: &Path) {
    let own = world.at("own");
    std::fs::create_dir(&own).unwrap();
    std::fs::copy(built.join("baylee-gateway"), own.join("baylee-gateway")).unwrap();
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
        let Self { stop, task } = self;
        stop.send(()).unwrap();
        ended(task).await.unwrap()
    }

    /// How it ends by itself.
    async fn ends(self) -> Result<i32, String> {
        let Self { stop: _held, task } = self;
        ended(task).await
    }
}

async fn ended(task: tokio::task::JoinHandle<Result<i32, String>>) -> Result<i32, String> {
    tokio::time::timeout(Duration::from_secs(30), task)
        .await
        .expect("it ends")
        .unwrap()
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
            "BAYLEE_LOG_MARK",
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
    lone(&world);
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
    assert_eq!(going.ends().await, Ok(7));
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
    assert_eq!(world.fetched(OLD), 0, "its programs lay beside it");

    // Its server package alone is not a release yet.
    world.publish(SECOND);
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(world.fetched(NEW), 0);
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
    for fault in ["exits", "silent", "no supervisor", "deaf supervisor"] {
        let world = World::new();
        let own = world.publish(FIRST);
        world.publish(Kind { fault, ..SECOND });
        world.list(&[NEW]);
        let going = go(world.setup(&own, &[]));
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
        // The gateway of a release whose supervisor does nothing never ran.
        let tries = usize::from(!fault.ends_with("supervisor"));
        assert_eq!(world.count(&format!("gateway {NEW} starts")), tries);
        let record = world.record();
        assert_eq!(
            (record.current.as_deref(), record.bad),
            (Some(OLD), vec![NEW.to_owned()]),
            "{fault}"
        );
        let update = world.told().update;
        assert!(update.failed, "{fault}: a notice comes of it");
        let said = update.result.unwrap();
        assert!(
            said.contains("did not come up here") && said.contains("not tried again"),
            "{said}"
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

    // Neither a GitHub that does not answer nor something newer that nobody
    // known signed takes the question away.
    let asks = |w: &World| {
        let update = w.told().update;
        let asked = (update.available.as_deref(), update.stage, update.trouble);
        assert_eq!(asked, (Some(NEW), Stage::Asks, None));
    };
    let said = |what: &'static str| {
        move |w: &World| {
            w.told()
                .update
                .result
                .is_some_and(|said| said.contains(what))
        }
    };
    world.server.put("/releases", Answer::Missing);
    world
        .until("nobody answers", said("could not be asked"))
        .await;
    asks(&world);
    world.publish_as(THIRD, &ed25519_dalek::SigningKey::from_bytes(&[9; 32]));
    world.list(&[LAST, NEW]);
    world
        .until("the other is looked at", said("not signed by Baylee"))
        .await;
    asks(&world);
    world.list(&[NEW]);

    let state = world.at("state");
    let choice = |yes: &str| Choice {
        yes: Some(yes.into()),
        ..Choice::default()
    };
    choice("0.6.1").write(&state).unwrap();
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
                ..Choice::default()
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
    let refused = go(setup).ends().await.unwrap_err();
    assert!(refused.contains("BAYLEE_UPDATES"), "{refused}");
    assert!(world.log().is_empty());
}

/// A release that comes up and then dies goes back by itself, however little
/// is left to restart it from outside, and stays away.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_release_that_keeps_dying_gives_way_and_is_not_fetched_again() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish(SECOND);
    world.wish("dies", NEW);
    world.list(&[NEW]);
    let going = go(world.setup(&own, &[]));
    world
        .logged(&format!("gateway {OLD} starts, later schema true"))
        .await;
    assert_eq!(world.count(&format!("gateway {NEW} starts")), 3);
    assert_eq!(world.count(&format!("agent {NEW} starts")), 3);
    let record = world.record();
    assert_eq!((record.trial, record.current.as_deref()), (None, Some(OLD)));
    assert_eq!(record.bad, [NEW]);
    let says_so = |w: &World| {
        w.told()
            .update
            .result
            .is_some_and(|said| said.contains("3 times here") && said.contains("not tried again"))
    };
    world.until("the page says so", says_so).await;
    going.stop().await;

    // Nor does a start later try it, or fetch it.
    let going = go(world.setup(&own, &[]));
    world
        .until("the agent runs", |w| {
            w.told()
                .parts
                .first()
                .is_some_and(|r| r.state == State::Running)
        })
        .await;
    tokio::time::sleep(Duration::from_millis(800)).await;
    assert_eq!(world.count(&format!("gateway {NEW} starts")), 3);
    assert_eq!(world.fetched(NEW), 1);
    // A newer one is another matter.
    world.publish(THIRD);
    world.list(&[LAST, NEW]);
    world
        .until("the next one runs", |w| w.told().update.installed == LAST)
        .await;
    going.stop().await;
}

/// On trial, whoever starts the same thing once more by mistake is told so and
/// speaks against nobody.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_second_start_here_ends_and_counts_nothing() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish(SECOND);
    world.list(&[NEW]);
    let going = go(world.setup(&own, &[]));
    let up = |w: &World| w.record().trial.is_some_and(|trial| trial.up);
    world.until("the second is on trial", up).await;
    for _ in 0..3 {
        let refused = go(world.setup(&own, &[])).ends().await.unwrap_err();
        assert!(refused.contains("BAYLEE_STATE_DIR"), "{refused}");
    }
    assert_eq!(world.count("gateway"), 3, "{:?}", world.log());
    let trial = world.record().trial.unwrap();
    assert_eq!((trial.died.len(), trial.rising, trial.up), (0, 0, true));
    going.stop().await;
}

/// The machine's own end takes a release with it, while it comes up and later,
/// and that is no fault of the release. Only the third of them counts, as one
/// end (`record::tests` for one that takes the machine with it).
#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_machine_that_is_switched_off_speaks_against_no_release() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish(SECOND);
    world.list(&[NEW]);
    let supervisor = format!("supervisor-{NEW}.pid");
    for round in 0..6 {
        let comes_up = round % 2 == 0;
        if !comes_up {
            world.wish("not-yet", NEW);
        }
        let mut parent = world.start(&own);
        let ids = [world.pid(&supervisor).await, parent.id().to_string()];
        world
            .until("it is started", |w| {
                w.record()
                    .trial
                    .is_some_and(|trial| trial.up == comes_up && (comes_up || trial.rising > 0))
            })
            .await;
        world
            .until("its gateway is there", |w| {
                w.count(&format!("gateway {NEW} starts")) > 0
            })
            .await;
        signal("-STOP", &ids);
        signal("-KILL", &ids);
        parent.wait().unwrap();
        for file in [&supervisor, "log", "not-yet"] {
            let _ = std::fs::remove_file(world.at("home").join(file));
        }
        let mut record = world.record();
        let trial = record.trial.as_mut().unwrap();
        assert!(trial.boot.is_some(), "it says in which life it runs");
        trial.boot = Some("the one before".into());
        record.write(&world.at("state")).unwrap();
    }
    let going = go(world.setup(&own, &[]));
    let up = |w: &World| w.record().trial.is_some_and(|trial| trial.up);
    world.until("it runs again", up).await;
    let record = world.record();
    assert!(record.bad.is_empty(), "{record:?}");
    let trial = record.trial.unwrap();
    assert_eq!((trial.died.len(), trial.cut), (1, 0));
    going.stop().await;
}

/// Whoever judges a release sees that it is up without a word on the disk, and
/// the word follows once there is room.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_full_disk_neither_stops_nor_condemns_a_release() {
    use std::os::unix::fs::PermissionsExt as _;
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish(SECOND);
    world.list(&[NEW]);
    let going = go(world.setup(&own, &[]));
    let first = |w: &World| w.count(&format!("agent {OLD} starts")) == 1;
    world.until("the first runs", first).await;
    world.wish("not-yet", NEW);
    world
        .logged(&format!("gateway {NEW} starts, later schema false"))
        .await;
    let room = |mode| {
        let mode = std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(world.at("state"), mode).unwrap();
    };
    room(0o500);
    // Root writes all the same: these tests are for anybody else.
    assert!(tempfile::tempfile_in(world.at("state")).is_err());
    std::fs::remove_file(world.at("home/not-yet")).unwrap();
    // Longer than a release that says nothing is left alone.
    tokio::time::sleep(pace().healthy * 5 / 4 + Duration::from_secs(1)).await;
    assert!(!going.task.is_finished());
    assert_eq!(world.record().current, None, "there was no room for it");
    room(0o700);
    world
        .until("it is written down", |w| {
            w.record().current.as_deref() == Some(NEW)
        })
        .await;
    assert_eq!(world.count(&format!("gateway {NEW} starts")), 1);
    assert!(world.record().bad.is_empty());
    going.stop().await;
}

/// The program that started everything was killed and is started again at once,
/// as systemd does, while its gateway still stores its games.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nobody_starts_beside_a_gateway_that_still_stores_its_games() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.wish("stores", "");
    let mut parent = world.start(&own);
    let runs = |w: &World| w.count("agent") == 1;
    world.until("the agent runs", runs).await;
    parent.kill().unwrap();
    parent.wait().unwrap();
    let going = go(world.setup(&own, &[]));
    let begins = format!("gateway {OLD} starts");
    world
        .until("it is started again", |w| w.count(&begins) == 2)
        .await;
    let log = world.log();
    let stops = format!("gateway {OLD} stops");
    let stopped = log.iter().position(|line| *line == stops);
    let again = log.iter().rposition(|line| line.starts_with(&begins));
    assert!(stopped.is_some() && stopped < again, "{log:?}");
    going.stop().await;
}

/// A gateway that answers while its agent or its engines die one after the
/// other is no release that works.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_release_whose_parts_keep_ending_goes_back() {
    for (wish, starts, why) in [
        ("agent-dies", 9, "its agent ended"),
        ("engines-die", 3, "an engine ended"),
    ] {
        let world = World::new();
        let own = world.publish(FIRST);
        world.publish(SECOND);
        world.list(&[NEW]);
        world.wish(wish, NEW);
        let going = go(world.setup(&own, &[]));
        world
            .logged(&format!("gateway {OLD} starts, later schema true"))
            .await;
        assert_eq!(world.count(&format!("agent {NEW} starts")), starts);
        let record = world.record();
        assert_eq!(record.bad, [NEW]);
        let said = record.why_bad(NEW);
        assert!(
            said.contains("3 times here") && said.contains(why),
            "{said}"
        );

        // What is not on trial has nobody to go back to.
        world.wish(wish, OLD);
        let begun = world.count(&format!("agent {OLD} starts"));
        tokio::time::sleep(Duration::from_secs(2)).await;
        assert_eq!(world.count(&format!("gateway {OLD} starts")), 2);
        assert!(wish == "engines-die" || world.count(&format!("agent {OLD} starts")) > begun);
        going.stop().await;
    }
}

/// The installed release knows the new key and the program the operator
/// started, which would have to start what is signed with it, does not.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_release_the_operator_s_program_cannot_check_is_left_alone() {
    let world = World::new();
    let other =
        baylee_package::signing_key("CQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQk=").unwrap();
    let (old, new) = (key().verifying_key(), other.verifying_key());
    let [first, second] = [old, new].map(|key| baylee_package::public_text(&key));
    let both = format!("{} {first} {second}", world.server.base);
    let own = world.publish(FIRST);
    world.publish(SECOND);
    world.list(&[NEW]);
    let going = go(world.setup(&own, &[("BAYLEE_TEST_PACKAGES", &both)]));
    let up = |w: &World| w.record().trial.is_some_and(|trial| trial.up);
    world.until("the second runs", up).await;
    world.publish_as(THIRD, &other);
    world.list(&[LAST, NEW]);
    let says_so = |w: &World| w.says(LAST, NEEDS_A_PROGRAM);
    world.until("the page says so", says_so).await;
    // Many a look later.
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert!(says_so(&world), "{:?}", world.told().update.result);
    assert_eq!(world.trouble(), Some(Trouble::Program));
    assert!(!world.told().update.failed, "nothing went wrong");
    assert_eq!(world.count("gateway"), 3, "nobody was stopped for it");
    assert_eq!(world.fetched(LAST), 0);
    assert_eq!(world.record().trial.unwrap().version, NEW);
    going.stop().await;

    // One that knew it installed it, and was then replaced by one that does
    // not: it leaves it too, and once.
    let mut setup = world.setup(&own, &[("BAYLEE_TEST_PACKAGES", &both)]);
    setup.source = Source::test_of(&world.server.base, vec![old, new]);
    let going = go(setup);
    let up = |w: &World| w.record().trial.is_some_and(|t| t.up && t.version == LAST);
    world.until("the third runs", up).await;
    going.stop().await;
    std::fs::remove_file(world.at("home/log")).unwrap();
    let going = go(world.setup(&own, &[("BAYLEE_TEST_PACKAGES", &both)]));
    world
        .until("the page says so again", |w| {
            w.told().update.installed == NEW && says_so(w)
        })
        .await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(world.count("gateway"), 1, "{:?}", world.log());
    let record = world.record();
    assert!(record.bad.is_empty(), "{record:?}");
    assert!(record.trial.is_none_or(|trial| trial.version == NEW));

    // Its release page gets the signature it lacked. The package is here, and
    // so are the lines beside it the operator's program could not use.
    assert!(world.packages().iter().any(|name| name.starts_with(LAST)));
    let fetched = world.fetched(LAST);
    world.sign(LAST, by(&[&other, &key()]));
    world.until("the third runs after all", up).await;
    assert_eq!(world.fetched(LAST), fetched);
    going.stop().await;
}

/// The lines of `signers` for a manifest, as the pipeline writes them.
fn by(signers: &[&ed25519_dalek::SigningKey]) -> impl Fn(&[u8]) -> Answer {
    move |manifest| {
        let lines = signers
            .iter()
            .map(|key| baylee_package::sign(key, manifest));
        Answer::Whole(lines.collect::<String>().into_bytes())
    }
}

/// A release caught half published, or whose files are damaged, is called that
/// and looked at again, whatever it was before; nobody is told to fetch
/// another program for it, and nobody has to start the gateway again.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_damaged_signature_is_looked_at_again_and_taken_once_it_is_mended() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish(SECOND);
    world.sign(NEW, |_| Answer::Missing);
    world.list(&[NEW]);
    let going = go(world.setup(&own, &[]));
    let line = |manifest: &[u8]| baylee_package::sign(&key(), manifest).into_bytes();
    let damaged = "damaged or not all there yet";
    world
        .until("nothing is there", |w| w.says(NEW, damaged))
        .await;
    for cut in [0, 60, 88, 100] {
        world.sign(NEW, |manifest| {
            Answer::Whole(line(manifest)[..cut].to_vec())
        });
        let before = world.looked_at(NEW);
        world
            .until("it is looked at again", |w| w.looked_at(NEW) > before + 1)
            .await;
        assert!(world.says(NEW, damaged), "{cut}: {:?}", world.told().update);
        assert_eq!(world.trouble(), Some(Trouble::Unsigned));
        assert!(!world.told().update.failed, "anybody can publish that");
    }
    world.sign(NEW, |_| Answer::Whole(line(b"another manifest")));
    let before = world.looked_at(NEW);
    world
        .until("it is looked at again", |w| w.looked_at(NEW) > before + 1)
        .await;
    assert!(world.says(NEW, damaged), "{:?}", world.told().update);
    assert_eq!((world.count("gateway"), world.fetched(NEW)), (1, 0));

    world.sign(NEW, by(&[&key()]));
    let up = |w: &World| w.record().trial.is_some_and(|t| t.up && t.version == NEW);
    world.until("the second runs", up).await;
    assert!(world.record().bad.is_empty());
    going.stop().await;
}

/// A release no known key signed is out, and then its signature gets a line of
/// a known one. Anybody can publish the first, so the operator is not sent for
/// another program.
async fn signed_anew(look: Duration) -> (World, Going) {
    let other = ed25519_dalek::SigningKey::from_bytes(&[9; 32]);
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish_as(SECOND, &other);
    world.list(&[NEW]);
    let mut setup = world.setup(&own, &[]);
    setup.pace.look = look;
    let going = go(setup);
    world
        .until("the page says so", |w| w.says(NEW, "not signed by Baylee"))
        .await;
    let update = world.told().update;
    assert_eq!(update.trouble, Some(Trouble::Unsigned));
    assert!(!update.failed, "anybody can publish that");
    let said = update.result.unwrap();
    assert!(said.contains("there is nothing for you to do"), "{said}");
    assert!(!said.contains("from you"), "{said}");
    assert_eq!(world.fetched(NEW), 0);
    world.sign(NEW, by(&[&other, &key()]));
    (world, going)
}

async fn is_taken(world: World, going: Going) {
    let up = |w: &World| w.record().trial.is_some_and(|t| t.up && t.version == NEW);
    world.until("the second runs", up).await;
    assert_eq!(world.fetched(NEW), 1);
    world
        .until("nothing stands in its way", |w| {
            w.told().update.installed == NEW && w.trouble().is_none()
        })
        .await;
    going.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_release_of_an_unknown_key_is_taken_once_a_known_one_signs_it() {
    let (world, going) = signed_anew(pace().look).await;
    is_taken(world, going).await;
}

/// An administrator who moves the switch need not wait for the next look.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_moved_switch_looks_at_a_release_again_at_once() {
    let (world, going) = signed_anew(Duration::from_hours(1)).await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(world.looked_at(NEW), 1, "the next look is an hour away");
    let choice = Choice {
        mode: Some(Mode::Install),
        ..Choice::default()
    };
    choice.write(&world.at("state")).unwrap();
    is_taken(world, going).await;
}

/// What anybody could have put beside the gateway is not started, not even to
/// ask what it is: the signed package runs in its place, and the page says
/// why.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn programs_others_can_change_are_not_started() {
    use std::os::unix::fs::PermissionsExt as _;
    let world = World::new();
    world.publish(FIRST);
    let own = world.at("own");
    let changed = Kind {
        fault: "speaks",
        ..FIRST
    };
    programs(&own, changed);
    let open = |path: &Path, mode| {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    let set = || assemble(&world.setup(&own, &[]), None);
    let asked = || {
        let log = std::fs::read_to_string(own.join("asked")).unwrap_or_default();
        log.lines().count()
    };
    assert!(set().whole());
    assert_eq!(asked(), 3, "each says what it is");

    open(&own, 0o777);
    let none = set();
    assert!(!none.whole() && none.engines.is_empty(), "{none:?}");
    let note = none.note.unwrap();
    assert!(
        note.contains("may be written by others (chmod go-w)"),
        "{note}"
    );
    assert_eq!(asked(), 3, "none of them ran");
    open(&own, 0o755);
    open(&own.join("baylee-engine-server"), 0o757);
    assert_eq!(set().engines.len(), 1);
    assert_eq!(asked(), 5, "the agent and the other engine");
    open(&own.join("baylee-engine-server"), 0o755);
    std::fs::rename(own.join("baylee-agent"), own.join("agent")).unwrap();
    std::os::unix::fs::symlink(own.join("agent"), own.join("baylee-agent")).unwrap();
    let none = set();
    assert!(none.agent.is_none());
    assert!(none.note.unwrap().contains("baylee-agent is a link"));

    open(&own, 0o777);
    let going = go(world.setup(&own, &[]));
    world
        .logged(&format!("agent {OLD} starts with 2 engines"))
        .await;
    let row = world.told().parts[0].clone();
    assert_eq!(row.source, format!("release {OLD}"));
    assert!(row.say.unwrap().contains("are not started"));
    going.stop().await;
}

/// The games kept from before the start wait for the first download, so what
/// is on its way does not count as missing; what is not published does.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn what_is_being_fetched_is_not_missing() {
    let state = |world: &World| world.told().parts.first().map(|row| row.state);
    let world = World::new();
    lone(&world);
    let archive = |answer: fn(Vec<u8>) -> Answer| {
        let names = baylee_package::Names::of(OLD);
        let tag = baylee_package::release_tag(&format!("v{OLD}"));
        let path = format!("/download/{tag}/{}", names.archive);
        world.server.change(&path, answer);
    };
    archive(Answer::Half);
    let going = go(world.setup(&world.at("own"), &[]));
    world
        .until("three tries", |world| {
            world.fetched(OLD) >= 3 && {
                let row = world.told().parts.first().cloned().unwrap_or_default();
                row.say.is_some_and(|say| say.contains("GitHub: "))
            }
        })
        .await;
    assert_eq!(state(&world), Some(State::Starting));
    archive(Answer::Whole);
    world
        .until("it runs", |world| state(world) == Some(State::Running))
        .await;
    going.stop().await;

    let world = World::new();
    programs(&world.at("built"), FIRST);
    alone(&world, &world.at("built"));
    let going = go(world.setup(&world.at("own"), &[]));
    world
        .until("it is missing", |world| {
            state(world) == Some(State::Missing)
        })
        .await;
    going.stop().await;
}

/// An agent that ended is not started from what somebody or a bad disk made of
/// its package since: the signed one is fetched anew.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn what_is_started_again_is_checked_again() {
    let world = World::new();
    lone(&world);
    let going = go(world.setup(&world.at("own"), &[]));
    let starts = format!("agent {OLD} starts with 2 engines");
    world.logged(&starts).await;
    let package = world.at("state/packages").join(&world.packages()[0]);
    let agent = package.join("baylee-agent");
    let text = std::fs::read_to_string(&agent).unwrap();
    let changed = text.replace(OLD, "9.9.9");
    assert_ne!(text, changed);
    std::fs::write(&agent, changed).unwrap();
    world.wish("agent-ends", "");
    world
        .until("another agent", |world| world.count(&starts) == 2)
        .await;
    assert_eq!(world.count("agent 9.9.9"), 0);
    assert_eq!(world.fetched(OLD), 2);
    assert_eq!(std::fs::read_to_string(&agent).unwrap(), text);
    going.stop().await;
}

/// What an administrator chose may have been against it, so nothing is
/// installed while it cannot be read; the next choice is.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_choice_that_cannot_be_read_installs_nothing_until_the_next_one() {
    let world = World::new();
    world.publish(FIRST);
    world.publish(SECOND);
    world.list(&[OLD, NEW]);
    programs(&world.at("own"), FIRST);
    crate::state::open(Some(world.at("state"))).unwrap();
    let file = world.at("state").join(Choice::FILE);
    std::fs::write(&file, "{\"mode\":\"whenever\"}").unwrap();
    let going = go(world.setup(&world.at("own"), &[]));
    world
        .until("it is named", |world| {
            world.told().update.available.as_deref() == Some(NEW)
        })
        .await;
    let update = world.told().update;
    assert_eq!(update.mode, Mode::Tell);
    assert!(update.remedy.unwrap().ends_with("choose again"));
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(world.fetched(NEW), 0);
    let choice = Choice {
        mode: Some(Mode::Install),
        ..Choice::default()
    };
    choice.write(&world.at("state")).unwrap();
    world
        .logged(&format!("gateway {NEW} starts, later schema false"))
        .await;
    assert_eq!(world.told().update.remedy, None);
    going.stop().await;
}

/// A release that is here and waits for a game stays here over a restart,
/// also where GitHub cannot be asked then.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_release_that_waits_is_not_fetched_again_after_a_restart() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish(SECOND);
    world.wish("holds", "1 running games would end");
    world.list(&[NEW]);
    let going = go(world.setup(&own, &[]));
    world
        .until("it waits", |w| w.told().update.stage == Stage::Ready)
        .await;
    going.stop().await;
    world.server.put("/releases", Answer::Whole(b"[".to_vec()));
    std::fs::remove_file(world.at("home/told")).unwrap();
    let going = go(world.setup(&own, &[]));
    world
        .until("nobody answers", |w| {
            w.told()
                .update
                .result
                .is_some_and(|said| said.contains("could not be asked"))
        })
        .await;
    // Long enough for the packages nobody needs to have gone.
    tokio::time::sleep(Duration::from_millis(500)).await;
    world.list(&[NEW]);
    std::fs::remove_file(world.at("home/holds")).unwrap();
    world
        .until("it runs", |w| w.told().update.installed == NEW)
        .await;
    assert_eq!(world.fetched(NEW), 1);
    going.stop().await;
}

/// Games that a restart would end hold a release up for a time only: first
/// none of that kind is opened any more, then it is installed all the same,
/// and the tables could be told before.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn games_hold_a_release_up_for_a_time_only() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish(SECOND);
    world.list(&[NEW]);
    world.wish("holds", "1 running games would end");
    let mut setup = world.setup(&own, &[]);
    setup.pace.closes = Duration::from_millis(700);
    setup.pace.waits_most = Duration::from_secs(3);
    let going = go(setup);
    world
        .until("it waits", |w| w.told().update.stage == Stage::Ready)
        .await;
    let began = Instant::now();
    let update = world.told().update;
    assert!(!update.closed, "tables are opened as ever at first");
    let ends_at = update.ends_at.expect("the end is known from the start");
    assert!((1..=3).contains(&(ends_at - unix_now())), "{ends_at}");
    world
        .until("no more tables", |w| w.told().update.closed)
        .await;
    assert_eq!(world.told().update.installed, OLD);
    assert_eq!(world.told().update.ends_at, Some(ends_at));
    world
        .until("it runs", |w| w.told().update.installed == NEW)
        .await;
    assert!(began.elapsed() > Duration::from_secs(2), "it did wait");
    let update = world.told().update;
    assert_eq!((update.closed, update.ends_at), (false, None));
    assert_eq!(world.record().waits, None);
    going.stop().await;
}

/// Neither a restart nor a yet newer release begins the wait anew, and one
/// that is over by then leaves the tables their word all the same.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_restart_does_not_begin_the_wait_anew() {
    const HOUR: u64 = 3600;
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish(SECOND);
    world.publish(THIRD);
    world.list(&[NEW]);
    world.wish("holds", "1 running games would end");
    let setup = || {
        let mut setup = world.setup(&own, &[]);
        setup.pace.closes = Duration::from_secs(2 * HOUR);
        setup.pace.waits_most = Duration::from_secs(24 * HOUR);
        setup
    };
    let waits = async |version: &str| {
        world
            .until("it waits", |w| {
                let update = w.told().update;
                update.stage == Stage::Ready && update.available.as_deref() == Some(version)
            })
            .await;
        let update = world.told().update;
        let left = update.ends_at.expect("an end").saturating_sub(unix_now());
        (update.closed, left)
    };
    let began = |ago: u64| {
        let mut record = world.record();
        record.waits = Some(unix_now() - ago);
        record.write(&world.at("state")).unwrap();
        std::fs::remove_file(world.at("home/told")).unwrap();
    };
    let going = go(setup());
    let (closed, left) = waits(NEW).await;
    assert!(!closed && left > 23 * HOUR, "{closed} {left}");
    going.stop().await;

    began(3 * HOUR);
    world.list(&[NEW, LAST]);
    let going = go(setup());
    let (closed, left) = waits(LAST).await;
    assert!(closed && (20 * HOUR..=21 * HOUR).contains(&left), "{left}");
    going.stop().await;

    began(48 * HOUR);
    let mut last = setup();
    last.pace.said_before = Duration::from_secs(3);
    let going = go(last);
    let (closed, left) = waits(LAST).await;
    assert!(closed && left > 0, "{closed} {left}");
    world
        .until("it runs", |w| w.told().update.installed == LAST)
        .await;
    going.stop().await;
}

/// What the gateway said of its games before it knew that a release waits is
/// no answer: it did not count then what it counts from then on.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_an_answer_to_the_question_lets_a_release_in() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish(SECOND);
    world.list(&[NEW]);
    world.wish("does-not-know", "");
    let going = go(world.setup(&own, &[]));
    world
        .until("it waits", |w| w.told().update.stage == Stage::Ready)
        .await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(world.told().update.installed, OLD);
    std::fs::remove_file(world.at("home/does-not-know")).unwrap();
    world
        .until("it runs", |w| w.told().update.installed == NEW)
        .await;
    going.stop().await;
}

/// Killed with everything around it while a new release came up, twice: the
/// third start does not try it any more.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_release_that_was_cut_off_twice_while_it_came_up_is_given_up() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish(Kind {
        fault: "silent",
        ..SECOND
    });
    world.list(&[NEW]);
    let supervisor = format!("supervisor-{NEW}.pid");
    for _ in 0..2 {
        let mut parent = world.start(&own);
        let ids = [world.pid(&supervisor).await, parent.id().to_string()];
        world
            .logged(&format!("gateway {NEW} starts, later schema false"))
            .await;
        // Together: neither may see the other go.
        signal("-STOP", &ids);
        signal("-KILL", &ids);
        parent.wait().unwrap();
        for file in [&supervisor, "log"] {
            std::fs::remove_file(world.at("home").join(file)).unwrap();
        }
    }
    let going = go(world.setup(&own, &[]));
    world
        .logged(&format!("gateway {OLD} starts, later schema true"))
        .await;
    assert_eq!(world.count(&format!("gateway {NEW} starts")), 0);
    let record = world.record();
    assert_eq!(record.bad, [NEW]);
    assert!(record.why_bad(NEW).contains("2 times in a row"));
    // Before anybody looks for a release, and after.
    world
        .until("the page is told", |w| w.told().update.failed)
        .await;
    going.stop().await;
}

/// The supervisor of a release on trial is judged like its gateway, and the
/// program the operator started stays the one process it was.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_release_brings_its_own_supervisor_which_installs_the_next() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish(SECOND);
    world.list(&[NEW]);
    let mut parent = world.start(&own);
    let is_up = |version: &'static str| {
        move |w: &World| {
            w.told().update.installed == version
                && w.told()
                    .parts
                    .first()
                    .is_some_and(|row| row.state == State::Running)
        }
    };
    world.until("the second runs", is_up(NEW)).await;
    let supervisor = format!("supervisor-{NEW}.pid");
    let first = world.pid(&supervisor).await;
    std::fs::remove_file(world.at("home").join(&supervisor)).unwrap();
    signal("-KILL", std::slice::from_ref(&first));
    let second = world.pid(&supervisor).await;
    assert_ne!(first, second, "it is started again");
    world
        .until("it is counted", |w| {
            w.record()
                .trial
                .is_some_and(|t| (t.died.len(), t.up) == (1, true))
        })
        .await;

    // Installed by the second's supervisor, and the third's runs then.
    world.publish(THIRD);
    world.list(&[LAST, NEW]);
    world.until("the third runs", is_up(LAST)).await;
    world
        .until("the second's supervisor is gone", |_| !lives(&second))
        .await;
    assert!(parent.try_wait().unwrap().is_none(), "the same process");
    let record = world.record();
    assert_eq!(record.current.as_deref(), Some(LAST));
    assert_eq!(record.previous.as_deref(), Some(NEW));

    // Told to stop as a service is, everybody stops, and it is no death.
    let third = world.pid(&format!("supervisor-{LAST}.pid")).await;
    signal("-TERM", &[parent.id().to_string()]);
    assert_eq!(parent.wait().unwrap().code(), Some(0));
    assert!(!lives(&third));
    assert_eq!(world.log().last().unwrap(), &format!("agent {LAST} stops"));
    let trial = world.record().trial.unwrap();
    assert_eq!((trial.died.len(), trial.rising, trial.up), (0, 0, false));

    // A start goes to it at once, without the one between.
    std::fs::remove_file(world.at("home/log")).unwrap();
    let going = go(world.setup(&own, &[]));
    world
        .logged(&format!("gateway {LAST} starts, later schema false"))
        .await;
    assert_eq!(world.count("gateway"), 1);
    going.stop().await;
}

/// An operator's own newer file is what runs, whatever was installed before.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nothing_older_takes_the_place_of_what_was_started() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish(SECOND);
    world.list(&[NEW]);
    let going = go(world.setup(&own, &[]));
    world
        .until("the second is up", |w| {
            w.record().trial.is_some_and(|t| t.up)
        })
        .await;
    going.stop().await;
    std::fs::remove_file(world.at("home/log")).unwrap();

    let last = world.publish(THIRD);
    let mut setup = world.setup(&last, &[]);
    setup.version = Version::parse(LAST).unwrap();
    setup.commit = THIRD.commit.into();
    setup.build = format!("{LAST} ({})", &THIRD.commit[..10]);
    let going = go(setup);
    world
        .until("its agent runs", |w| {
            w.count(&format!("agent {LAST} starts")) == 1
        })
        .await;
    going.stop().await;
    assert_eq!(world.count(&format!("gateway {NEW}")), 0);
    assert_eq!(world.record().trial, None);
}

/// Once it has shown enough, a release is as good as any: what ends it is the
/// operator's to see. Before that, a database that is not there is.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_trial_ends_with_a_game_and_some_time() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish(SECOND);
    world.list(&[NEW]);
    for _ in 0..4 {
        let going = go(world.setup(&own, &[]));
        world
            .until("the second is up", |w| {
                w.record().trial.is_some_and(|t| t.up)
            })
            .await;
        world.wish("no-database", "");
        assert_eq!(going.ends().await, Ok(EXIT_NO_DATABASE));
    }
    let trial = world.record().trial.unwrap();
    assert_eq!((trial.died.len(), trial.rising, trial.up), (0, 0, false));

    let going = go(world.setup(&own, &[]));
    world
        .until("the second is up", |w| {
            w.record().trial.is_some_and(|t| t.up)
        })
        .await;
    tokio::time::sleep(Duration::from_millis(2500)).await;
    assert!(world.record().trial.is_some(), "nobody played");
    world.wish("revisions", NEW_COMMIT);
    world
        .until("it has shown enough", |w| w.record().trial.is_none())
        .await;
    assert_eq!(world.record().current.as_deref(), Some(NEW));
    world.wish("gateway-ends", "");
    assert_eq!(going.ends().await, Ok(7));
}

fn signal(name: &str, ids: &[String]) {
    std::process::Command::new("kill")
        .arg(name)
        .args(ids)
        .status()
        .unwrap();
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
    let mut parent = std::process::Command::new(world.at("own/baylee-gateway"))
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env("HOME", world.at("home"))
        .env("BAYLEE_STATE_DIR", world.at("state"))
        .env("BAYLEE_PACKAGES", "off")
        .env("DATABASE_URL", "postgres://a-secret@nowhere/x")
        .stdout(log)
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

    // The gateway hears what its agent says.
    world
        .until("the line is there", |w| {
            std::fs::read_to_string(w.at("home/heard")).is_ok_and(|heard| heard.contains("goes on"))
        })
        .await;
    assert_eq!(
        read("home/heard"),
        "agent: hello from the agent\nagent: the agent goes on\n",
        "and nothing its log did not write"
    );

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
    let shown =
        String::from_utf8(lines.stdout).unwrap() + &read("output") + &read("home/supervisors");
    assert!(shown.contains("baylee-agent") && shown.contains("agent | hello"));
    assert!(shown.contains("agent | and words") && shown.contains("agent | printed"));
    let mark = env.lines().find_map(|l| l.strip_prefix("BAYLEE_LOG_MARK="));
    assert!(!shown.contains(mark.unwrap()), "{shown}");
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

/// A package that is in use for a moment only, as by a program that is just
/// being started, does not stay for ten minutes more.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_package_in_use_at_the_sweep_goes_soon_after() {
    let world = World::new();
    let own = world.publish(FIRST);
    world.publish(OLDER);
    let setup = world.setup(&own, &[]);
    let state = crate::state::open(Some(world.at("state"))).unwrap();
    let store = Store::open(&state, setup.source.keys().to_vec()).unwrap();
    let signed = setup.source.signed(&store, OLDER.version).unwrap();
    let used = setup.source.package(&store, &signed).unwrap();
    let going = go(setup);
    world
        .logged(&format!("agent {OLD} starts with 4 engines"))
        .await;
    // Many a word of its gateway later, which it is swept after.
    tokio::time::sleep(Duration::from_millis(600)).await;
    assert_eq!(world.packages().len(), 2);
    drop(used);
    world
        .until("it is swept", |w| w.packages().len() == 1)
        .await;
    going.stop().await;
}

/// A game begun while a package was the installed one keeps that package,
/// and one nobody names any more goes, without a trace in the next agent.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_package_goes_when_the_last_game_on_it_is_over() {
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
