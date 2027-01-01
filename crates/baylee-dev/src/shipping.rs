//! Release-relevant dependency checks, without building development features.
use crate::run::{self, Steps, cargo_with};
use std::time::Instant;

mod bigint;
pub(crate) mod grants;

/// The release-relevant feature check, without building development features.
pub fn run() -> i32 {
    let mut steps = Steps::default();
    check(&mut steps);
    steps.finish()
}

/// Checks shipped hooks, the scope of the licence and advisory exceptions and
/// that the Central grants copy is the pinned revision's.
pub fn check(steps: &mut Steps) {
    verification_hooks_unshipped(steps);
    verification_hooks_not_unified(steps);
    central_server_license_unshipped(steps);
    bigint::check(steps);
    grants::check(steps);
}

/// Central's server licence permits interoperability testing. Dev edges cover
/// the gateway tests; the local provisioning binary needs normal edges.
/// Excluding it as a root still catches a shipped crate that pulls it in.
fn central_server_license_unshipped(steps: &mut Steps) {
    let output = run::captured(&mut cargo_with([
        "tree",
        "--locked",
        "--workspace",
        "--exclude",
        "baylee-dev-provision",
        "--all-features",
        "--target",
        "all",
        "-e",
        "normal,build",
        "--prefix",
        "none",
        "--format",
        "{p}\t{l}",
    ]));
    let passed = match output {
        Some(out) if out.status.success() => {
            let graph = String::from_utf8_lossy(&out.stdout);
            if let Some(line) = graph
                .lines()
                .find(|line| line.contains("LicenseRef-Baylee-Central-Source-Available-"))
            {
                println!("STEP central-server-license FAILED: {line}");
                false
            } else {
                println!("STEP central-server-license ok");
                true
            }
        }
        out => {
            println!("STEP central-server-license FAILED to read cargo tree");
            if let Some(out) = out {
                println!("{}", run::tail(&run::text(&out), 8));
            }
            false
        }
    };
    steps.record(passed);
}

/// Lines of a feature graph that name a verification hook.
///
/// gamehost's `simulation` is the training harness around the engine's fork
/// (`Session::fork_for`, probes, a harness's clock), and is one. The fork
/// itself (`baylee-engine/fork`, through `baylee-gamehost/foresight`) is not:
/// the hosting builds search with it, within each level's bound and the
/// host's ([`foresight_mentions`]).
///
/// The desktop client forwards `dev-control` to the table, MCP, Adventure and the LAN
/// party, which it keeps on this computer.
/// The loopback harness, passive window input and the table's `test-support`
/// must stay out of shipped builds.
fn hook_mentions(graph: &[u8]) -> usize {
    String::from_utf8_lossy(graph)
        .lines()
        .filter(|l| {
            l.contains("feature \"mutate\"")
                || l.contains("feature \"fuzz\"")
                || l.contains("baylee-engine feature \"test-support\"")
                || l.contains("baylee-gamehost feature \"simulation\"")
                || l.contains("baylee-client feature \"dev-control\"")
                || l.contains("baylee-client-mcp feature \"dev-control\"")
                || l.contains("baylee-client-table feature \"dev-control\"")
                || l.contains("baylee-client-world feature \"dev-control\"")
                || l.contains("baylee-client-table feature \"test-support\"")
                || l.contains("baylee-party-client feature \"test-support\"")
                || l.contains("baylee-party-client feature \"dev-control\"")
                || l.contains("baylee-party-firewall feature \"test-support\"")
                || l.contains("baylee-companions feature \"test-source\"")
                || l.contains("baylee-account-worker feature \"trial\"")
                || l.contains("baylee-quick feature \"dev-software\"")
        })
        .count()
}

/// Lines of a feature graph that name the engine's fork, which the house's
/// search at a hosted table needs: the shipped graph must hold it, or the
/// hosting builds play every level without its foresight.
fn foresight_mentions(graph: &[u8]) -> usize {
    String::from_utf8_lossy(graph)
        .lines()
        .filter(|l| l.contains("baylee-engine feature \"fork\""))
        .count()
}

/// No crate's *default* features may turn a hook on, the training crates'
/// included. `cargo build-servers` and `cargo build-client` select
/// `--workspace`, so every member's defaults unify into the shipped binaries,
/// even a member that never ships: the graph of
/// [`verification_hooks_unshipped`] leaves the training crates out and would
/// not see one of their defaults enable `simulation`. The whole workspace's
/// graph, inverted on the crates that own a hook, must name none. The control:
/// the trainer, development seal and filming client must each show their hook.
pub fn verification_hooks_not_unified(steps: &mut Steps) {
    let started = Instant::now();
    let inverted = |extra: &[&str]| {
        let mut args = vec!["tree", "--target", "all", "-e", "features,normal,build"];
        args.extend_from_slice(extra);
        run::captured(&mut cargo_with(args))
    };
    let unified = inverted(&[
        "--workspace",
        "-i",
        "baylee-engine",
        "-i",
        "baylee-cards",
        "-i",
        "baylee-client",
        "-i",
        "baylee-client-world",
        "-i",
        "baylee-quick",
    ]);
    let development = inverted(&[
        "-p",
        "baylee-train",
        "-p",
        "baylee-quick",
        "--features",
        "baylee-train/onnx,baylee-quick/dev-software",
        "-i",
        "baylee-engine",
        "-i",
        "baylee-quick",
    ]);
    let filming = inverted(&[
        "-p",
        "baylee-client",
        "--features",
        "dev-control",
        "-i",
        "baylee-client",
    ]);
    let secs = started.elapsed().as_secs();
    match (unified, development, filming) {
        (Some(unified), Some(dev), Some(client))
            if unified.status.success() && dev.status.success() && client.status.success() =>
        {
            let leaks = hook_mentions(&unified.stdout);
            let graph = String::from_utf8_lossy(&dev.stdout);
            let trainer = graph.contains("baylee-gamehost feature \"simulation\"");
            let software = graph.contains("baylee-quick feature \"dev-software\"");
            let harness = String::from_utf8_lossy(&client.stdout)
                .contains("baylee-client feature \"dev-control\"");
            if leaks == 0 && trainer && software && harness {
                println!(
                    "STEP verification-hooks-unified ok (0 in the --workspace graph, simulation, software seal and desktop harness in development, {secs}s)"
                );
                steps.record(true);
            } else {
                println!(
                    "STEP verification-hooks-unified FAILED - {leaks} hooks in the --workspace graph (must be 0), development controls simulation={trainer}, software={software}, harness={harness}"
                );
                steps.record(false);
            }
        }
        (unified, development, filming) => {
            println!("STEP verification-hooks-unified FAILED - cargo tree did not run");
            for out in [unified, development, filming]
                .into_iter()
                .flatten()
                .filter(|o| !o.status.success())
            {
                println!("{}", run::tail(&run::text(&out), 40));
            }
            steps.record(false);
        }
    }
}

/// Neither verification hook may reach a build that ships. `mutate` is
/// enabled by `baylee-engine`'s dev-dependencies alone, `fuzz` by nothing and
/// the engine's `test-support` by `baylee-card-testkit`'s `enabled`, which only
/// the card test crates' dev-dependencies turn on,
/// so the feature graph without dev edges names neither. The same holds for
/// `baylee-gamehost`'s `simulation`, the harness that drives a fork of a game
/// by hand and measures the house's searches: only the training crates, which
/// are not in the graph, may turn it on.
///
/// The engine's fork itself (`baylee-engine/fork`, `Engine::fork_for`) ships:
/// the engine server and the client's own table search with it, within each
/// level's bound and the host's (`docs/house-ai.md` §"Foresight at a host").
/// The shipped graph must name it, or the hosting builds play every level
/// without its foresight.
///
/// The engine's graph with dev edges must name `mutate`: the control that
/// proves the pattern matches what `cargo tree` prints, without which a
/// renamed feature would count zero leaks forever. `--target all`, so a dependency declared for one
/// platform cannot switch a hook on where this host never looks.
pub fn verification_hooks_unshipped(steps: &mut Steps) {
    let started = Instant::now();
    // The training crates never ship (and are not CI's, owner 30.10.2026).
    let shipped = run::captured(&mut cargo_with([
        "tree",
        "--workspace",
        "--exclude",
        "baylee-train",
        "--exclude",
        "baylee-train-ops",
        "--target",
        "all",
        "-e",
        "features,normal,build",
    ]));
    let engine = run::captured(&mut cargo_with([
        "tree",
        "-p",
        "baylee-engine",
        "--target",
        "all",
        "-e",
        "features",
    ]));
    let secs = started.elapsed().as_secs();
    match (shipped, engine) {
        (Some(shipped), Some(engine)) if shipped.status.success() && engine.status.success() => {
            let leaks = hook_mentions(&shipped.stdout);
            let fork = foresight_mentions(&shipped.stdout);
            let control = String::from_utf8_lossy(&engine.stdout)
                .lines()
                .filter(|l| l.contains("baylee-cards feature \"mutate\""))
                .count();
            if leaks == 0 && fork > 0 && control > 0 {
                println!(
                    "STEP verification-hooks-shipped ok (0 in the shipped graph, the fork {fork} times, {control} in the engine's dev graph, {secs}s)"
                );
                steps.record(true);
            } else {
                println!(
                    "STEP verification-hooks-shipped FAILED - {leaks} mentions of mutate/fuzz/gamehost simulation/test-support/client hooks in the graph"
                );
                println!(
                    "  without dev edges (must be 0), {fork} of the engine's fork there (must be >0), {control} of mutate in baylee-engine's dev graph (must be >0)"
                );
                steps.record(false);
            }
        }
        (shipped, engine) => {
            println!("STEP verification-hooks-shipped FAILED - cargo tree did not run");
            for out in [shipped, engine]
                .into_iter()
                .flatten()
                .filter(|o| !o.status.success())
            {
                println!("{}", run::tail(&run::text(&out), 40));
            }
            steps.record(false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{foresight_mentions, hook_mentions};

    #[test]
    #[ignore = "runs the all-target shipped-features graph checks"]
    fn staging_harness_stays_out_of_the_shipped_graph() {
        let mut steps = super::Steps::default();
        super::verification_hooks_unshipped(&mut steps);
        super::verification_hooks_not_unified(&mut steps);
        assert_eq!(steps.finish(), 0);
    }

    /// Every hook the shipped graph must not name is counted, the engine's
    /// `test-support` and gamehost's `simulation` included, and a feature of
    /// the same name elsewhere is not: `baylee-client-core` has its own
    /// `test-support`, which ships nothing open, and the engine's fork and
    /// gamehost's `foresight` ship.
    #[test]
    fn each_hook_is_counted_and_a_namesake_is_not() {
        let graph = b"\
baylee-cards feature \"mutate\"
baylee-engine feature \"fuzz\"
baylee-engine feature \"fork\"
baylee-engine feature \"test-support\"
baylee-client-core feature \"test-support\"
baylee-gamehost feature \"simulation\"
baylee-gamehost feature \"foresight\"
baylee-client feature \"dev-control\"
baylee-client-mcp feature \"dev-control\"
baylee-client-table feature \"dev-control\"
baylee-client-world feature \"dev-control\"
baylee-client-table feature \"test-support\"
baylee-client-table feature \"embedded-host\"
baylee-account-worker feature \"trial\"
baylee-quick feature \"dev-software\"
baylee-engine feature \"default\"
";
        assert_eq!(hook_mentions(graph), 11);
        assert_eq!(foresight_mentions(graph), 1);
        assert_eq!(hook_mentions(b"baylee-engine feature \"default\"\n"), 0);
        assert_eq!(
            foresight_mentions(b"baylee-engine feature \"default\"\n"),
            0
        );
    }
}
