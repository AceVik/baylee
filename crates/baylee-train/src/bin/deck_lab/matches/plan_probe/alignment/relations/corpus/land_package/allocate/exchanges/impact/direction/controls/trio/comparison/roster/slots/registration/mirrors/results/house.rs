//! One fixed synthetic Highlander table. This tests deterministic reuse,
//! without estimating strength or comparing playing performance.
use super::super::{
    DeckCard,
    tests::{SCOPE, fixture},
};
use super::{Conditions, Method, Outcome, Plan, Receipt, Result, ensure, score};
use crate::matches::{Game, Pairing, Pilot, Totals};
use baylee_account::ranked::Format;
use baylee_cards::decks::LoadedDeck;
use std::fmt::Write;

fn both(c: &Conditions, main: &[DeckCard]) -> Result<[Game; 2]> {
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
        #[cfg(feature = "onnx")]
        export: None,
    };
    let mut totals = Totals::default();
    let (games, paired) = pairing.both(&deck(main), &mut totals, &[], None)?;
    ensure!(totals.caps == 0 && totals.errors == 0 && paired.is_some());
    for game in &games {
        game.outcome.check_trace()?;
        ensure!(game.plan_probe.is_none() && game.changed_names.is_empty());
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

    // The direct path never looks up an input by its shared start ID.
    let mut direct = Vec::new();
    for (&identity, row) in &rows {
        for (role, main) in [&row.baseline, &row.gain, &row.control]
            .into_iter()
            .enumerate()
        {
            for (seat, game) in both(&conditions, main)?.iter().enumerate() {
                direct.push((identity, role, seat, observe(game)?));
            }
        }
    }

    let mut receipts = Vec::new();
    let mut shared = Vec::new();
    let (pairs, remainder) = plan.starts.as_chunks::<2>();
    ensure!(remainder.is_empty());
    for seats in pairs {
        ensure!(seats[0].seat == 0 && seats[1].seat == 1 && seats[0].main == seats[1].main);
        for (seat, game) in both(seats[0].conditions, seats[0].main)?
            .into_iter()
            .enumerate()
        {
            shared.push(observe(&game)?);
            receipts.push(Receipt {
                scope: SCOPE,
                id: receipts.len(),
                start: seats[seat],
                outcome: game.outcome,
            });
        }
    }
    ensure!(direct.len() == 12 && shared.len() == 6);
    let scored = score(&plan, SCOPE, &conditions, &rows, &receipts)?;
    for &(identity, role, seat, ref expected) in &direct {
        let id = plan.links[&identity][role][seat];
        let trio = scored.trio(identity)?;
        ensure!(
            &shared[id] == expected,
            "house mismatch at {identity:?} role {role} seat {seat}"
        );
        ensure!([trio.baseline, trio.gain, trio.control][role][seat] == expected.half_points);
    }
    let mut output = format!(
        "\nsynthetic_highlander_house_mirrors table={} shuffle={} rules={} key={key:?} direct={} shared={} matched={} caps=0 errors=0\n",
        SCOPE.table,
        conditions.shuffle_seed,
        conditions.rules.rules_revision,
        direct.len(),
        shared.len(),
        direct.len()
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
