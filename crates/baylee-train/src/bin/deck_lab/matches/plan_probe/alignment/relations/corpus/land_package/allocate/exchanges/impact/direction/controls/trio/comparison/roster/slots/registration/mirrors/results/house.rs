//! Fixed Highlander tables. This tests deterministic reuse,
//! without estimating strength or comparing playing performance.
use super::super::{
    DeckCard, Triples,
    tests::{SCOPE, fixture},
};
use super::{Conditions, Method, Outcome, Plan, Receipt, Result, Start, ensure, score};
use crate::matches::{Game, Pairing, Pilot, Totals};
use baylee_account::ranked::Format;
use baylee_cards::decks::LoadedDeck;
use std::fmt::Write;
use std::time::{Duration, Instant};

mod evaluation;
pub(in super::super) use evaluation::paired_report;

fn both(c: &Conditions, main: &[DeckCard], record_house: bool) -> Result<[Game; 2]> {
    let deck = |cards: &[DeckCard]| LoadedDeck {
        name: String::new(),
        main: cards.to_vec(),
        sideboard: Vec::new(),
        commanders: Vec::new(),
    };
    let opponent = deck(&c.opponent);
    let mut pilot = Pilot::House;
    let mut pairing = Pairing {
        pilot: &mut pilot,
        opponent: &opponent,
        table: c.table_seed,
        seed: c.shuffle_seed,
        format: Format::Highlander,
        record_house,
        #[cfg(feature = "onnx")]
        export: None,
    };
    let mut totals = Totals::default();
    let (games, paired) = pairing.both(&deck(main), &mut totals, &[], None)?;
    ensure!(totals.caps == 0 && totals.errors == 0 && paired.is_some());
    for (seat, game) in games.iter().enumerate() {
        game.outcome.check_trace()?;
        ensure!(game.plan_probe.is_none() && game.changed_names.is_empty());
        if record_house {
            game.house_history(u8::try_from(seat)?)?;
        }
    }
    Ok(games)
}

#[derive(Debug, PartialEq, Eq)]
struct Observation {
    outcome: &'static str,
    turn: u32,
    decisions: u64,
    half_points: i8,
}

fn observe(game: &Game) -> Result<Observation> {
    let (outcome, half_points) = match &game.outcome {
        Outcome::Win => ("win", 2),
        Outcome::Draw => ("draw", 1),
        Outcome::Loss => ("loss", 0),
        Outcome::AnswerCap | Outcome::Error(_) => anyhow::bail!("unclean house result"),
    };
    Ok(Observation {
        outcome,
        turn: game.turn,
        decisions: game.decisions,
        half_points,
    })
}

struct Checked {
    direct_games: usize,
    direct_decisions: u128,
    direct_time: Duration,
    shared: Vec<Observation>,
    shared_time: Duration,
}

fn paired_starts<'a>(plan: &'a Plan<'a>) -> Result<&'a [[Start<'a>; 2]]> {
    let (pairs, remainder) = plan.starts.as_chunks::<2>();
    ensure!(remainder.is_empty());
    for seats in pairs {
        ensure!(seats[0].seat == 0 && seats[1].seat == 1 && seats[0].main == seats[1].main);
    }
    Ok(pairs)
}

fn check(plan: &Plan<'_>, conditions: &Conditions, rows: &Triples) -> Result<Checked> {
    plan.check(plan.scope, conditions, rows)?;
    ensure!(plan.scope.table == 2 && conditions.shuffle_seed == 517);
    ensure!(rows.len() == 2 && (6..=10).contains(&plan.starts.len()));
    let pairs = paired_starts(plan)?;

    // The direct path never looks up an input by its shared start ID.
    let mut direct = Vec::new();
    let started = Instant::now();
    for (&identity, row) in rows {
        for (role, main) in [&row.baseline, &row.gain, &row.control]
            .into_iter()
            .enumerate()
        {
            for (seat, game) in both(conditions, main, false)?.iter().enumerate() {
                direct.push((identity, role, seat, observe(game)?));
            }
        }
    }
    let direct_time = started.elapsed();
    ensure!(direct.len() == 12);
    // Reconcile repeated starts only after all independent observations.
    // Stop before any further pair if the two paths diverge.
    let mut expected = vec![None; plan.starts.len()];
    for &(identity, role, seat, ref observed) in &direct {
        let id = plan.links[&identity][role][seat];
        if let Some(previous) = expected[id].replace(observed) {
            ensure!(previous == observed, "inconsistent direct observations");
        }
    }

    let mut receipts = Vec::new();
    let mut shared = Vec::new();
    let started = Instant::now();
    for seats in pairs {
        for (seat, game) in both(seats[0].conditions, seats[0].main, false)?
            .into_iter()
            .enumerate()
        {
            let observation = observe(&game)?;
            ensure!(
                expected[shared.len()] == Some(&observation),
                "house mismatch at seat {seat}"
            );
            shared.push(observation);
            receipts.push(Receipt {
                scope: plan.scope,
                id: receipts.len(),
                start: seats[seat],
                outcome: game.outcome,
            });
        }
    }
    let shared_time = started.elapsed();
    ensure!(shared.len() == plan.starts.len());
    let scored = score(plan, plan.scope, conditions, rows, &receipts)?;
    for &(identity, role, seat, ref expected) in &direct {
        let trio = scored.trio(identity)?;
        ensure!([trio.baseline, trio.gain, trio.control][role][seat] == expected.half_points);
    }
    Ok(Checked {
        direct_games: direct.len(),
        direct_decisions: direct.iter().map(|r| u128::from(r.3.decisions)).sum(),
        direct_time,
        shared,
        shared_time,
    })
}

// On the second table run the unique starts first. All direct games
// come from the original role decks, independently of the link map.
pub(in super::super) fn recorded_check(
    plan: &Plan<'_>,
    conditions: &Conditions,
    rows: &Triples,
) -> Result<()> {
    plan.check(plan.scope, conditions, rows)?;
    ensure!(plan.scope.table == 3 && conditions.shuffle_seed == 518);
    ensure!(rows.len() == 2 && rows.keys().all(|(m, _)| *m == Method::Even));
    ensure!(plan.starts.len() == 8);
    let pairs = paired_starts(plan)?;
    let mut receipts = Vec::new();
    let mut shared = Vec::new();
    let started = Instant::now();
    for seats in pairs {
        for (seat, game) in both(conditions, seats[0].main, true)?
            .into_iter()
            .enumerate()
        {
            let observed = observe(&game)?;
            let history = game
                .history
                .ok_or_else(|| anyhow::anyhow!("missing house history"))?;
            shared.push((observed, history));
            receipts.push(Receipt {
                scope: plan.scope,
                id: receipts.len(),
                start: seats[seat],
                outcome: game.outcome,
            });
        }
    }
    let shared_time = started.elapsed();
    let scored = score(plan, plan.scope, conditions, rows, &receipts)?;
    let mut matched = 0usize;
    let mut direct_decisions = 0u128;
    let started = Instant::now();
    for (&identity, row) in rows {
        let trio = scored.trio(identity)?;
        let points = [trio.baseline, trio.gain, trio.control];
        for (role, main) in [&row.baseline, &row.gain, &row.control]
            .into_iter()
            .enumerate()
        {
            for (seat, game) in both(conditions, main, true)?.iter().enumerate() {
                let id = plan.links[&identity][role][seat];
                let (expected, history) = &shared[id];
                game.house_history(u8::try_from(seat)?)?.check(history)?;
                let observed = observe(game)?;
                ensure!(&observed == expected, "different house observation");
                ensure!(
                    observed.half_points == points[role][seat],
                    "different house score"
                );
                direct_decisions += u128::from(observed.decisions);
                matched += 1;
            }
        }
    }
    let direct_time = started.elapsed();
    ensure!(matched == 12 && shared.len() == 8);
    let shared_decisions: u128 = shared.iter().map(|(o, _)| u128::from(o.decisions)).sum();
    println!(
        "\nlearning_highlander_recorded_mirrors rules={} shared={} direct={matched} saved={} matched={matched} caps=0 errors=0 shared_decisions={shared_decisions} direct_decisions={direct_decisions} shared_us={} direct_us={}",
        conditions.rules.rules_revision,
        shared.len(),
        matched - shared.len(),
        shared_time.as_micros(),
        direct_time.as_micros(),
    );
    Ok(())
}

pub(in super::super) fn learning_check(
    plan: &Plan<'_>,
    conditions: &Conditions,
    rows: &Triples,
) -> Result<()> {
    ensure!(rows.keys().all(|(m, _)| *m == Method::Even));
    let run = check(plan, conditions, rows)?;
    let shared = run.shared.len();
    let decisions: u128 = run.shared.iter().map(|o| u128::from(o.decisions)).sum();
    println!(
        "\nlearning_highlander_house_mirrors rules={} direct={} shared={shared} saved={} matched={} caps=0 errors=0 direct_decisions={} shared_decisions={decisions} direct_us={} shared_us={}",
        conditions.rules.rules_revision,
        run.direct_games,
        run.direct_games - shared,
        run.direct_games,
        run.direct_decisions,
        run.direct_time.as_micros(),
        run.shared_time.as_micros(),
    );
    Ok(())
}

#[test]
#[ignore = "one fixed synthetic Highlander table, 12 direct games and 6 shared games"]
fn synthetic_highlander_house_mirrors() -> Result<()> {
    let (conditions, mut rows) = fixture(5)?;
    ensure!(SCOPE.table == 2 && conditions.shuffle_seed == 517);
    let key = rows
        .keys()
        .find_map(|&(m, k)| (m == Method::Even).then_some(k))
        .ok_or_else(|| anyhow::anyhow!("missing Even fixture"))?;
    rows.retain(|&(_, k), _| k == key);
    let plan = Plan::build(SCOPE, &conditions, &rows)?;
    let even = (Method::Even, key);
    let frozen = (Method::Frozen, key);
    ensure!(plan.links.len() == 2 && plan.starts.len() == 6);
    ensure!(plan.links[&even] == plan.links[&frozen]);
    let run = check(&plan, &conditions, &rows)?;
    let shared = run.shared;
    let mut output = format!(
        "\nsynthetic_highlander_house_mirrors table={} shuffle={} rules={} key={key:?} direct={} shared={} matched={} caps=0 errors=0\n",
        SCOPE.table,
        conditions.shuffle_seed,
        conditions.rules.rules_revision,
        run.direct_games,
        shared.len(),
        run.direct_games
    );
    output.push_str("role\tseat\toutcome\tturn\tdecisions\thalf_points\n");
    for (role, ids) in ["baseline", "gain", "control"]
        .into_iter()
        .zip(plan.links[&even])
    {
        for (seat, id) in ids.into_iter().enumerate() {
            let o = &shared[id];
            writeln!(
                output,
                "{role}\t{seat}\t{}\t{}\t{}\t{}",
                o.outcome, o.turn, o.decisions, o.half_points
            )?;
        }
    }
    print!("{output}");
    Ok(())
}
