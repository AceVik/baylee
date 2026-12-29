//! The points of the joint test that need no Central.

use super::harness::{T1, T2, World, built, expected, saw, signal};
use baylee_companions::testkit::{Answer, Release};
use baylee_package::Names;
use std::time::Duration;

/// A first version published, its gateway started and serving, and an account.
async fn first(label: &str, mode: &str) -> World {
    let mut world = World::new(label).await;
    world.publish(&world.release(T1));
    world.list(&[T1]);
    world.choose(mode);
    world.start();
    world.up(T1, 300).await;
    world.sign_in().await;
    world
}

fn of(engines: &[String], version: &str) -> bool {
    engines.iter().any(|package| package.starts_with(version))
}

fn publish_second(world: &World) {
    world.publish(&world.release(T2));
    world.list(&[T1, T2]);
}

async fn installed(world: &World) {
    world
        .wait("installed second version", 420, || {
            world.line("release 0.5.5-t2 is installed")
        })
        .await;
    world.up(T2, 60).await;
}

#[tokio::test]
#[ignore = "run by `cargo dev joint`"]
async fn a_first_start_brings_the_package_and_plays() {
    expected(
        "a gateway told only its database fetches its package, starts agent and engines, and a table against the house is played",
    );
    let world = first("first", "install").await;
    let processes = world.processes();
    saw(&format!("processes: {processes:?}"));
    assert!(
        processes
            .iter()
            .any(|(_, program)| program.ends_with("baylee-agent")
                && program
                    .to_string_lossy()
                    .contains("/state/packages/0.5.5-t1-")),
        "the agent is the package's"
    );
    let mut table = world.a_table().await;
    table.answer(12).await;
    saw("a table against the house on the package's engine, 12 answers of our seat taken");
    world.leave().await;
}

#[tokio::test]
#[ignore = "run by `cargo dev joint`"]
async fn a_source_that_is_away_at_the_first_start_is_waited_for() {
    expected(
        "with no package to be had the gateway serves and says why; the package is fetched once it is there",
    );
    let mut world = World::new("away").await;
    world.start();
    let why = world
        .wait("reason", 60, || world.line("release 0.5.5-t1:"))
        .await;
    saw(&why);
    world
        .wait("a serving gateway", 60, || {
            std::net::TcpStream::connect(("127.0.0.1", world.port)).ok()
        })
        .await;
    assert!(world.serving().is_none(), "no agent can be there");
    world.publish(&world.release(T1));
    world.list(&[T1]);
    world.up(T1, 300).await;
    saw("the agent came once the package was there");
    world.leave().await;
}

#[tokio::test]
#[ignore = "run by `cargo dev joint`"]
async fn an_update_leaves_a_running_table_on_its_engine() {
    expected(
        "the casual table goes on on t1's engine with the question it had; a new one starts on t2",
    );
    let mut world = first("update", "tell").await;
    let mut table = world.a_table().await;
    table.answer(4).await;
    assert!(of(&world.engines(), T1), "{:?}", world.engines());
    publish_second(&world);
    world.choose("install");
    installed(&world).await;
    let (supervisor, gateway) = world.release_of(T2);
    let (supervisor, gateway) = (supervisor.expect("t2's supervisor"), gateway.expect("t2"));
    assert_eq!(World::parent(supervisor), world.pid());
    assert_eq!(World::parent(gateway), supervisor);
    let agent = world
        .processes()
        .into_iter()
        .find(|(_, program)| program.ends_with("baylee-agent"))
        .expect("an agent");
    assert_eq!(World::parent(agent.0), supervisor, "{}", agent.1.display());
    saw("ps: the operator's program, below it t2's supervisor, below that t2's gateway and agent");
    table.again(world.port).await;
    let engines = world.engines();
    saw(&format!("after the switch the engines are {engines:?}"));
    assert!(of(&engines, T1), "the kept table is played on t1's engine");
    table.answer(4).await;
    world.another_player().await;
    let mut new = world.a_table().await;
    let engines = world.engines();
    saw(&format!("with a new table they are {engines:?}"));
    assert!(of(&engines, T2) && of(&engines, T1), "one of each");
    new.answer(2).await;
    table.answer(2).await;
    saw("ten answers on the old table, two on the new one");
    world.leave().await;
}

#[tokio::test]
#[ignore = "run by `cargo dev joint`"]
async fn a_table_begun_on_the_release_before_goes_on_under_the_new_gateway() {
    expected(
        "0.5.4 with its own agent, a casual table; then the new gateway alone, the old agent and engines left beside it: the table goes on on the old engine, a new one starts on the package's",
    );
    let mut world = World::new("from054").await;
    let agent = world.start_old();
    let old = std::fs::read_to_string(built("old").join("version")).expect("the old version");
    world.up(&old, 300).await;
    world.sign_in().await;
    let mut table = world.a_table().await;
    table.answer(4).await;
    world.stop_old(agent).await;
    world.publish(&world.release(T1));
    world.list(&[T1]);
    world.start();
    world.up(T1, 300).await;
    table.again(world.port).await;
    let beside = world.dir.join("bin/baylee-engine");
    let beside = beside.to_string_lossy().into_owned();
    let old_engine = world
        .processes()
        .iter()
        .any(|(_, program)| program.to_string_lossy().starts_with(&beside));
    assert!(
        old_engine,
        "the table is played on the old engine: {:?}",
        world.processes()
    );
    saw("the old table runs on the engine left beside the gateway");
    table.answer(4).await;
    world.another_player().await;
    let mut new = world.a_table().await;
    assert!(of(&world.engines(), T1), "{:?}", world.engines());
    new.answer(2).await;
    saw("eight answers on the old table, two on a new one on the package's engine");
    world.leave().await;
}

/// Turns the switch off and on again, which makes the gateway look at once.
async fn look_again(world: &World) -> usize {
    world.choose("off");
    tokio::time::sleep(Duration::from_secs(5)).await;
    let from = world.log().len();
    world.choose("install");
    from
}

async fn refused(world: &World, case: &str, says: &str) {
    let mut from = look_again(world).await;
    // A download gone on with that does not hold is fetched anew at the next
    // look, which is asked for rather than waited out.
    for _ in 0..200 {
        let log = world.log();
        if log[from..].contains("is fetched anew") {
            from = look_again(world).await;
        } else if log[from..].contains(says) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    let line = world
        .wait(&format!("{case}: a line with {says:?}"), 120, || {
            world.log()[from..]
                .lines()
                .find(|line| line.contains("updates: ") && line.contains(says))
                .map(str::to_owned)
        })
        .await;
    saw(&format!("{case}: {line}"));
    world.up(T1, 20).await;
    let packages = std::fs::read_dir(world.dir.join("state/packages")).expect("the store");
    for entry in packages.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        assert!(!name.starts_with(T2), "{case}: {name} was kept");
    }
}

fn put(world: &World, release: &Release, name: &str, answer: Answer) {
    world.server.put(&release.path(name), answer);
}

#[tokio::test]
#[ignore = "run by `cargo dev joint`"]
async fn a_bad_package_is_refused_and_the_old_version_goes_on() {
    expected(
        "half a download, a damaged, wrongly signed, misnamed or older package and a source that is away: t1 goes on and says why",
    );
    let world = first("refused", "install").await;
    let good = world.release(T2);
    let names = Names::of(T2);

    publish_second(&world);
    put(
        &world,
        &good,
        &names.archive,
        Answer::Half(good.archive.clone()),
    );
    refused(&world, "half a download", "0.5.5-t2: GitHub:").await;

    let mut bent = good.archive.clone();
    let middle = bent.len() / 2;
    bent[middle] ^= 1;
    put(&world, &good, &names.archive, Answer::Whole(bent));
    refused(&world, "damaged", "0.5.5-t2: the package was refused").await;

    // The first version's genuine files, offered under the second's names.
    let old = world.release(T1);
    let was = Names::of(T1);
    put(
        &world,
        &good,
        &names.manifest,
        Answer::Whole(old.manifest.clone()),
    );
    put(
        &world,
        &good,
        &names.signature,
        Answer::Whole(old.signature.clone()),
    );
    put(
        &world,
        &good,
        &names.archive,
        Answer::Whole(old.archive.clone()),
    );
    saw(&format!(
        "offering {}'s files as {}'s",
        was.manifest, names.manifest
    ));
    refused(
        &world,
        "an older package renamed",
        "0.5.5-t2: the package was refused",
    )
    .await;

    world.list(&[T1, "0.5.5-t0"]);
    refused(
        &world,
        "only an older release",
        "this is the newest release",
    )
    .await;

    world
        .server
        .put("/releases", Answer::Redirect("http://127.0.0.1:9/".into()));
    refused(&world, "source away", "could not be asked").await;

    // Last, since this gateway does not look at that version again.
    world.list(&[T1, T2]);
    let other = another_seed();
    world.publish(&World::pack(T2, &built(T2), &other));
    refused(&world, "wrongly signed", "knows no key it is signed with").await;
    world.publish(&good);
    let asked = world.server.asked().len();
    look_again(&world).await;
    tokio::time::sleep(Duration::from_secs(30)).await;
    let files: Vec<String> = world.server.asked()[asked..]
        .iter()
        .filter(|path| path.contains("0.5.5-t2"))
        .cloned()
        .collect();
    saw(&format!(
        "rightly signed again, asked to look anew: t2's files asked for: {files:?}"
    ));
    world.leave().await;
}

fn another_seed() -> String {
    use base64::Engine as _;
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).expect("OS randomness");
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// The second version's package with a gateway that answers `schema` as the
/// first does and ends the moment it is to serve.
fn broken(world: &World) -> Release {
    let programs = world.dir.join("broken");
    std::fs::create_dir_all(&programs).expect("a folder");
    for name in [
        "baylee-agent",
        "baylee-engine-server",
        "baylee-engine-standard-loops",
    ] {
        std::fs::copy(built(T2).join(name), programs.join(name)).expect("a program");
    }
    let stand_in = world.dir.join("bin/fake-part");
    std::fs::copy(built(T2).join("fake-part"), &stand_in).expect("the stand-in");
    let schema = std::process::Command::new(built(T1).join("baylee-gateway"))
        .arg("schema")
        .output()
        .expect("the gateway says its schema");
    let schema: serde_json::Value = serde_json::from_slice(&schema.stdout).expect("json");
    let own = serde_json::json!({"program": "baylee-gateway", "version": T2,
        "commit": std::fs::read_to_string(built(T2).join("commit")).expect("a commit"),
        "schema": schema, "fault": "no supervisor"});
    std::fs::write(
        programs.join("baylee-gateway"),
        format!("#!{}\n{own}\n", stand_in.display()),
    )
    .expect("the script");
    std::fs::set_permissions(
        programs.join("baylee-gateway"),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("executable");
    World::pack(T2, &programs, world.seed())
}

#[tokio::test]
#[ignore = "run by `cargo dev joint`"]
async fn a_version_that_does_not_come_up_is_taken_back_and_not_tried_again() {
    expected("t2's gateway ends at once: back to t1, the table goes on, and t2 is not tried again");
    let world = first("broken", "tell").await;
    let mut table = world.a_table().await;
    table.answer(3).await;
    world.publish(&broken(&world));
    world.list(&[T1, T2]);
    world.choose("install");
    let line = world
        .wait("the way back", 420, || world.line("did not come up here"))
        .await;
    saw(&line);
    world.up(T1, 120).await;
    table.again(world.port).await;
    table.answer(2).await;
    let record = std::fs::read_to_string(world.dir.join("state/install.json")).expect("a record");
    saw(&format!("install.json: {record}"));
    assert!(record.contains(T2), "t2 is marked bad");
    let asked = archives(&world, T2);
    look_again(&world).await;
    tokio::time::sleep(Duration::from_secs(30)).await;
    assert_eq!(archives(&world, T2), asked, "not fetched again");
    saw("asked to look again: the bad release is not fetched and not installed");
    assert_eq!(world.log().matches("takes the place of").count(), 1);
    world.leave().await;
}

#[tokio::test]
#[ignore = "run by `cargo dev joint`"]
async fn the_switch_off_asks_nobody_and_tell_installs_nothing() {
    expected(
        "off: the release page is never asked; tell: the version is named, nothing downloaded; BAYLEE_UPDATES=off wins over the page's install",
    );
    let mut world = World::new("switch").await;
    publish_second(&world);
    world.publish(&world.release(T1));
    world.choose("off");
    world.start();
    world.up(T1, 300).await;
    let looked = |world: &World| {
        world
            .server
            .asked()
            .iter()
            .filter(|p| p.starts_with("/releases"))
            .count()
    };
    let fetched = |world: &World| {
        world
            .server
            .asked()
            .iter()
            .filter(|p| p.contains(T2))
            .count()
    };
    tokio::time::sleep(Duration::from_secs(20)).await;
    assert_eq!((looked(&world), fetched(&world)), (0, 0));
    saw("off: no request for the release page or for t2 in 20 s");
    world.choose("tell");
    let line = world
        .wait("the notice", 60, || world.line("only tells"))
        .await;
    saw(&line);
    tokio::time::sleep(Duration::from_secs(10)).await;
    assert_eq!(fetched(&world), 0);
    world.up(T1, 5).await;
    world.stop().await;

    world.start_with(&[("BAYLEE_UPDATES", "off")]);
    world.choose("install");
    world.up(T1, 120).await;
    let before = looked(&world);
    tokio::time::sleep(Duration::from_secs(20)).await;
    assert_eq!((looked(&world), fetched(&world)), (before, 0));
    saw("BAYLEE_UPDATES=off with the page at install: nothing asked in 20 s");
    world.leave().await;
}

/// SIGKILL of the supervisor at `step` of the switch, then a new start.
async fn killed_at(step: &str) {
    expected(&format!(
        "killed at \"{step}\": every process ends, the next start arrives at t2 and the table is where it was"
    ));
    let mut world = first(&format!("kill-{step}"), "tell").await;
    let mut table = world.a_table().await;
    table.answer(3).await;
    publish_second(&world);
    world.choose("install");
    let marker = match step {
        "fetching" => Some("0.5.5-t2 is being fetched"),
        "checked" => Some("release 0.5.5-t2 is here and checked"),
        "switching" => Some("takes the place of"),
        "installed" => Some("release 0.5.5-t2 is installed"),
        _ => None,
    };
    let second = world.dir.join("state/packages/0.5.5-t2-");
    let second = second.to_string_lossy().into_owned();
    let until = std::time::Instant::now() + Duration::from_secs(420);
    loop {
        let there = match marker {
            Some(marker) => world.log().contains(marker),
            // The new gateway runs and is not yet written down as current.
            None => world.processes().iter().any(|(_, program)| {
                program.to_string_lossy().starts_with(&second)
                    && program.ends_with("baylee-gateway")
            }),
        };
        if there {
            break;
        }
        assert!(std::time::Instant::now() < until, "{step} never came");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    world.kill();
    let record = std::fs::read_to_string(world.dir.join("state/install.json")).unwrap_or_default();
    saw(&format!("killed; install.json then: {}", record.trim()));
    world.all_gone().await;
    saw("every process of the gateway ended by itself");
    world.start();
    world.up(T2, 420).await;
    table.again(world.port).await;
    table.answer(2).await;
    saw("t2 serves and the table goes on");
    world.leave().await;
}

#[tokio::test]
#[ignore = "run by `cargo dev joint`"]
async fn killed_while_the_package_is_fetched() {
    killed_at("fetching").await;
}

#[tokio::test]
#[ignore = "run by `cargo dev joint`"]
async fn killed_once_the_package_is_checked() {
    killed_at("checked").await;
}

#[tokio::test]
#[ignore = "run by `cargo dev joint`"]
async fn killed_while_the_parts_stop() {
    killed_at("switching").await;
}

#[tokio::test]
#[ignore = "run by `cargo dev joint`"]
async fn killed_while_the_new_gateway_comes_up() {
    killed_at("starting").await;
}

#[tokio::test]
#[ignore = "run by `cargo dev joint`"]
async fn killed_once_the_version_is_installed() {
    killed_at("installed").await;
}

#[tokio::test]
#[ignore = "run by `cargo dev joint`"]
async fn as_root_in_a_container_it_installs_and_a_full_disk_is_said() {
    expected(
        "as root with no room for a package: said, and the gateway serves; with room: the package, then the update, as for anybody",
    );
    let mut world = World::new("root").await;
    world.publish(&world.release(T1));
    world.list(&[T1]);
    world.start_in_container(
        "small",
        &[
            "--tmpfs",
            &format!("{}:size=64m,mode=0700", world.dir.join("small").display()),
        ],
    );
    let line = world
        .wait("the full disk", 120, || world.line("MB are free"))
        .await;
    saw(&line);
    world
        .wait("a serving gateway", 60, || {
            std::net::TcpStream::connect(("127.0.0.1", world.port)).ok()
        })
        .await;
    world.stop_container();

    world.start_in_container("rootstate", &[]);
    world.up(T1, 300).await;
    saw("as root the package is fetched and the agent runs");
    assert!(world.line("runs as root").is_some(), "it warns");
    // A new start looks at once; the folder is root's, so the page's choice
    // is not written from here.
    publish_second(&world);
    world.restart_container();
    installed(&world).await;
    saw("as root the update is installed");
    world.stop_container();
    world.hand_back();
    world.leave().await;
}

/// t2 installed and serving under a table begun on t1.
async fn on_trial(label: &str) -> World {
    let world = first(label, "tell").await;
    publish_second(&world);
    world.choose("install");
    installed(&world).await;
    world
}

#[tokio::test]
#[ignore = "run by `cargo dev joint`"]
async fn a_release_that_dies_three_times_goes_back_and_the_page_says_so() {
    expected(
        "t2's gateway killed three times while on trial: back to t1 by itself, t2 marked bad, the updates row says so",
    );
    let world = on_trial("dies").await;
    let mut table = world.a_table().await;
    table.answer(3).await;
    let mut last = 0;
    for time in 1..=3 {
        let id = world
            .wait("a t2 gateway to kill", 120, || {
                world.release_of(T2).1.filter(|id| *id != last)
            })
            .await;
        // Until its supervisor has written that it came up, a few seconds
        // after it answers: a death before that is a start that failed.
        world
            .wait("t2 written down as up", 120, || {
                std::fs::read_to_string(world.dir.join("state/install.json"))
                    .ok()
                    .filter(|record| record.contains("\"up\":true"))
            })
            .await;
        signal("-KILL", id);
        last = id;
        saw(&format!("death {time} of t2's gateway"));
    }
    world.up(T1, 300).await;
    let record = std::fs::read_to_string(world.dir.join("state/install.json")).expect("a record");
    saw(&format!("install.json: {record}"));
    assert!(record.contains("3 times"));
    // The page's row is a Central administrator's; an unlinked gateway says
    // it in its log.
    let line = world
        .wait("the gateway saying why", 120, || {
            world
                .log()
                .lines()
                .find(|line| line.contains("updates: ") && line.contains("not tried again"))
                .map(str::to_owned)
        })
        .await;
    saw(&line);
    table.again(world.port).await;
    table.answer(2).await;
    world.leave().await;
}

#[tokio::test]
#[ignore = "run by `cargo dev joint`"]
async fn a_release_cut_off_twice_while_it_comes_up_is_given_up() {
    expected(
        "the power lost twice while t2 comes up: the third start is t1, t2 is bad and the updates row says so",
    );
    let mut world = first("cutoff", "tell").await;
    publish_second(&world);
    world.choose("install");
    for time in 1..=2 {
        let until = std::time::Instant::now() + Duration::from_secs(420);
        while world.release_of(T2).0.is_none() {
            assert!(std::time::Instant::now() < until, "t2 was never started");
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        world.power_off().await;
        let record =
            std::fs::read_to_string(world.dir.join("state/install.json")).expect("a record");
        saw(&format!("cut off {time}; install.json: {}", record.trim()));
        world.start();
    }
    world.up(T1, 420).await;
    let record = std::fs::read_to_string(world.dir.join("state/install.json")).expect("a record");
    saw(&format!("install.json: {record}"));
    assert!(record.contains("2 times in a row"));
    // The page's row is a Central administrator's; an unlinked gateway says
    // it in its log.
    let line = world
        .wait("the gateway saying why", 120, || {
            world
                .log()
                .lines()
                .find(|line| line.contains("updates: ") && line.contains("not tried again"))
                .map(str::to_owned)
        })
        .await;
    saw(&line);
    world.leave().await;
}

/// The archive of `version` has been asked for this often.
fn archives(world: &World, version: &str) -> usize {
    let archive = Names::of(version).archive;
    world
        .server
        .asked()
        .iter()
        .filter(|path| path.ends_with(&archive))
        .count()
}

#[tokio::test]
#[ignore = "run by `cargo dev joint`"]
async fn a_half_and_a_finished_download_are_taken_up_again() {
    expected(
        "half a download then a restart: asked from where it broke off; a finished one then a restart: not asked again",
    );
    let mut world = first("resume", "tell").await;
    let good = world.release(T2);
    publish_second(&world);
    let archive = Names::of(T2).archive;
    put(&world, &good, &archive, Answer::Half(good.archive.clone()));
    world.choose("install");
    let line = world
        .wait("the broken download", 120, || {
            world.line("0.5.5-t2: GitHub:")
        })
        .await;
    saw(&line);
    world.stop().await;
    world.publish(&good);
    let asked = archives(&world, T2);
    // Told only: it fetches nothing until the choice says install again.
    world.choose("tell");
    world.start();
    world.up(T1, 300).await;
    world.choose("install");
    world
        .wait("the whole package", 300, || {
            world.line("release 0.5.5-t2 is here and checked")
        })
        .await;
    let from = world.server.from();
    saw(&format!(
        "the server was asked from these offsets: {from:?}"
    ));
    assert!(
        archives(&world, T2) > asked && from.contains(&(good.archive.len() / 2)),
        "taken up at half"
    );
    let finished = archives(&world, T2);
    world.power_off().await;
    world.start();
    world.up(T2, 420).await;
    assert_eq!(archives(&world, T2), finished, "not fetched again");
    saw("the finished package was not asked for again");
    world.leave().await;
}

#[tokio::test]
#[ignore = "run by `cargo dev joint`"]
async fn a_game_that_holds_an_update_up_is_given_two_hours_and_a_day() {
    expected(
        "with a language model's table running, the release waits; after `closes` (30 s here) no new such table opens (`updating`), a casual one does; after `waits_most` (150 s here) it is installed whatever is played",
    );
    let mut world = World::new("waits").await;
    world.publish(&world.release(T1));
    world.list(&[T1]);
    world.choose("tell");
    let pace = [("BAYLEE_TEST_PACE", "closes=30,waits_most=150,said_before=5")];
    world.start_with(&pace);
    world.up(T1, 300).await;
    world.sign_in().await;
    let (status, answer, bridge) = world.a_bridged_table().await;
    assert_eq!(status, 200, "{answer}");
    publish_second(&world);
    world.choose("install");
    world
        .wait("the checked release", 420, || {
            world.line("release 0.5.5-t2 is here and checked")
        })
        .await;
    let ready = std::time::Instant::now();
    tokio::time::sleep(Duration::from_secs(40)).await;
    assert_eq!(world.serving().as_deref(), Some(T1), "it waits");
    let (status, answer, _) = world.a_bridged_table().await;
    saw(&format!("a new model's table 40 s in: {status} {answer}"));
    assert!(status != 200 && answer.contains("installs an update soon"));
    world.another_player().await;
    let mut casual = world.a_table().await;
    casual.answer(2).await;
    saw("a casual table still opens and plays");
    installed(&world).await;
    let waited = ready.elapsed().as_secs();
    saw(&format!(
        "installed {waited} s after the release was ready, with the model's table running"
    ));
    assert!((100..=240).contains(&waited));
    casual.again(world.port).await;
    casual.answer(2).await;
    drop(bridge);
    world.leave().await;
}
