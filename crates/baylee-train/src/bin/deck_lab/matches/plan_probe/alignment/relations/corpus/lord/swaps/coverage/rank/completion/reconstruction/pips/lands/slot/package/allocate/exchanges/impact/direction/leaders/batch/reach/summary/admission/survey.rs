//! Descriptive counts on the verified Commander learning cohort only.
use super::super::super::{Observation, Observation::*, Rule, reach};
use super::{
    Count, Result, Roster, Summary, TrainingMain, ensure, partition, preflight, strip_basics,
    verify,
};
use std::fmt::Write;

const OBSERVATIONS: [Observation; 15] = [
    StaticLeader,
    StaticReserveChange,
    MeasuredLeader,
    MeasuredReserveChange,
    DrawChange,
    AnyLeaderChange,
    UnconfirmedLeader,
    UnconfirmedStaticLeader,
    OutsideLeader,
    ZeroValueLeader,
    MainGainLeaderLoss,
    LeaderGainMainLoss,
    BetweenLeaders,
    WithinLeader,
    WithinMainCard,
];

fn render(roster: &Roster, s: &Summary) -> Result<String> {
    verify(roster, s)?;
    let mut output = String::from(
        "commander tuples=(open_slots_in_lists,lists,distinct_families) denominator=choice overlap=allowed\n",
    );
    for (name, method) in [("even", &s.even), ("pips", &s.pips), ("frozen", &s.frozen)] {
        writeln!(
            output,
            "commander {name} all={:?} empty={:?} forced={:?} choice={:?}",
            method.all.totals(),
            method.abstained.totals(),
            method.forced.totals(),
            method.choices.totals()
        )?;
        ensure!(method.observations.keys().all(|o| OBSERVATIONS.contains(o)));
        for o in OBSERVATIONS {
            let totals = method.observations.get(&o).map_or_default(Count::totals);
            writeln!(output, "commander {name} {o:?}={totals:?}")?;
        }
    }
    Ok(output)
}

fn record(s: &mut Summary, deck: &TrainingMain) -> Result<()> {
    ensure!(deck.format == "commander");
    let (rest, places) = strip_basics(&deck.main)?;
    for rule in [Rule::Even, Rule::Pips, Rule::Frozen] {
        let row = reach(&rest, places, &deck.leaders, rule)?;
        s.add(rule, &deck.deck_hash, deck.family, places, &row)?;
    }
    Ok(())
}

#[test]
#[ignore = "one Commander reach survey on the pinned learning lists"]
fn learning_commander_reach() -> Result<()> {
    let learn = partition::pinned()?.learn;
    let roster = preflight(learn.iter().map(|(deck, _)| deck))?;
    let mut summary = Summary::default();
    for (deck, _) in &learn {
        if deck.format == "commander" {
            record(&mut summary, deck)?;
        }
    }
    print!("{}", render(&roster, &summary)?);
    Ok(())
}

#[test]
fn verify_all_rules_before_reporting_including_zero_observations() -> Result<()> {
    use super::super::Reach;
    use super::{BTreeSet, Kind, tests::fixture};

    let decks = fixture();
    let mut roster = preflight(&decks)?;
    let mut s = Summary::default();
    assert!(record(&mut s, &decks[225]).is_err());
    // Exercise the full path once for each class. Populate the remaining
    // synthetic rows directly to keep the arithmetic test small.
    for i in [0, 19, 70] {
        record(&mut s, &decks[i])?;
    }
    assert!(render(&roster, &s).is_err());
    for (id, &(family, places, kind)) in &roster {
        if s.even.registrations.contains_key(id) {
            continue;
        }
        let row = match kind {
            Kind::Abstained => Reach::Abstained,
            Kind::Forced => Reach::Forced,
            Kind::Choice => Reach::Choice(BTreeSet::from([MeasuredLeader])),
        };
        for rule in [Rule::Even, Rule::Pips, Rule::Frozen] {
            s.add(rule, id, family, places, &row)?;
        }
    }
    let output = render(&roster, &s)?;
    assert_eq!(output.lines().count(), 1 + 3 * (1 + 15));
    assert_eq!(BTreeSet::from(OBSERVATIONS).len(), 15);
    for rule in ["even", "pips", "frozen"] {
        assert!(output.contains(&format!(
            "commander {rule} all=(5648, 225, 225) empty=(0, 19, 19) forced=(1707, 51, 51) choice=(3941, 155, 155)\n"
        )));
        assert!(output.contains(&format!(
            "commander {rule} MeasuredLeader=(3915, 154, 154)\n"
        )));
        assert!(output.contains(&format!("commander {rule} BetweenLeaders=(0, 0, 0)\n")));
    }
    // Niv needs three Islands. With Bolt as the only colored spell,
    // Pips starts with none and a single exchange cannot supply three.
    assert!(output.contains("commander even StaticLeader=(26, 1, 1)\n"));
    assert!(output.contains("commander pips UnconfirmedStaticLeader=(26, 1, 1)\n"));
    assert!(output.contains("commander pips StaticLeader=(0, 0, 0)\n"));
    roster.get_mut("synthetic-70").unwrap().0 = 900;
    assert!(render(&roster, &s).is_err());
    Ok(())
}
