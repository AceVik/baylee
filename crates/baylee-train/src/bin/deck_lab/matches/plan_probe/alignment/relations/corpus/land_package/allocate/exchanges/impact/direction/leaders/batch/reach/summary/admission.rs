//! Establish the Commander denominator before computing any exchange.
//! The caller supplies verified learning registrations. No corpus access.
use super::super::super::super::super::super::super::{
    LEARNING_TOTALS, Package, partition, prepare, strip_basics,
};
use super::{BTreeMap, BTreeSet, Count, Kind, Result, Summary, ensure};
use crate::synergy::TrainingMain;

mod survey;

pub(in super::super::super) use tests::fixture;

type Roster = BTreeMap<String, (u64, u32, Kind)>;

fn commander(deck: &TrainingMain) -> Result<(u32, Kind)> {
    ensure!(deck.format == "commander");
    let (rest, places) = strip_basics(&deck.main)?;
    let kind = match prepare(&rest, places, &deck.format, &deck.leaders)? {
        Package::NoSlots if places == 0 => Kind::Abstained,
        Package::Forced(_) => Kind::Forced,
        Package::Choice(_) => Kind::Choice,
        other => anyhow::bail!("unexpected Commander exclusion {other:?}"),
    };
    Ok((places, kind))
}

pub(in super::super::super) fn preflight<'a>(
    learn: impl IntoIterator<Item = &'a TrainingMain>,
) -> Result<Roster> {
    let mut ids = BTreeSet::new();
    let mut groups = BTreeMap::<&str, Count>::new();
    let mut roster = Roster::new();
    let mut empty = Count::default();
    let mut forced = Count::default();
    let mut choices = Count::default();
    for deck in learn {
        let id = deck.deck_hash.as_str();
        ensure!(!id.is_empty() && !id.contains(char::is_whitespace) && ids.insert(id));
        let name = deck.format.as_str();
        ensure!(name != "all" && LEARNING_TOTALS.iter().any(|&(key, _)| key == name));
        let places = if name == "commander" {
            let (places, kind) = commander(deck)?;
            match kind {
                Kind::Abstained => empty.add(deck.family, places),
                Kind::Forced => forced.add(deck.family, places),
                Kind::Choice => choices.add(deck.family, places),
            }
            roster.insert(id.to_owned(), (deck.family, places, kind));
            places
        } else {
            strip_basics(&deck.main)?.1
        };
        for key in ["all", name] {
            groups.entry(key).or_default().add(deck.family, places);
        }
    }
    for (name, totals) in LEARNING_TOTALS {
        ensure!(groups.get(name).map(Count::totals) == Some(totals));
    }
    // Commander strata archived in exchanges-01. Family counts are
    // checked separately, including the overall learning population.
    ensure!(empty.totals() == (0, 19, 19));
    ensure!(forced.totals() == (1707, 51, 51));
    ensure!(choices.totals() == (3941, 155, 155));
    Ok(roster)
}

fn verify(roster: &Roster, summary: &Summary) -> Result<()> {
    summary.check()?;
    // Summary::check also requires identical registrations across rules.
    ensure!(&summary.even.registrations == roster);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::{MeasuredLeader, Reach, Rule};
    use super::*;
    use baylee_core::generated::index::{
        FIREBALL, KRENKO_MOB_BOSS, LIGHTNING_BOLT, MOUNTAIN, NIV_MIZZET_PARUN, WASTES,
    };

    pub(in super::super::super::super) fn fixture() -> Vec<TrainingMain> {
        let mut decks = Vec::new();
        for (format, n, slots, repeat) in [
            ("commander", 19, 0, false),
            ("commander", 51, 1707, false),
            ("commander", 155, 3941, false),
            ("constructed", 486, 9818, true),
            ("highlander", 46, 1111, false),
            ("starter_limited", 5, 62, true),
        ] {
            for i in 0..n {
                let id = decks.len();
                let places = slots / n + u32::from(i < slots % n);
                let mut main = BTreeMap::from([(LIGHTNING_BOLT, 1), (WASTES, 98 - places)]);
                if places > 0 {
                    main.insert(MOUNTAIN, places);
                }
                let leaders = match (format, n) {
                    ("commander", 51) => vec![KRENKO_MOB_BOSS],
                    ("commander", _) => vec![NIV_MIZZET_PARUN],
                    _ => vec![],
                };
                decks.push(TrainingMain {
                    format: format.into(),
                    family: id as u64 - u64::from(repeat && i == 1),
                    deck_hash: format!("synthetic-{id}"),
                    main,
                    leaders,
                });
            }
        }
        decks
    }

    #[test]
    fn all_rules_must_match_the_exact_roster_even_if_counts_agree() -> Result<()> {
        let mut roster = preflight(&fixture())?;
        assert_eq!(roster.len(), 225);
        let mut s = Summary::default();
        for (id, &(family, places, kind)) in &roster {
            let row = match kind {
                Kind::Forced => Reach::Forced,
                Kind::Abstained => Reach::Abstained,
                Kind::Choice => Reach::Choice(BTreeSet::from([MeasuredLeader])),
            };
            for rule in [Rule::Even, Rule::Pips, Rule::Frozen] {
                s.add(rule, id, family, places, &row)?;
            }
        }
        verify(&roster, &s)?;
        roster.get_mut("synthetic-0").unwrap().2 = Kind::Choice;
        assert!(verify(&roster, &s).is_err());
        roster.get_mut("synthetic-0").unwrap().2 = Kind::Abstained;
        roster.get_mut("synthetic-0").unwrap().0 = 800;
        assert!(verify(&roster, &s).is_err());
        let (_, _, kind) = roster.remove("synthetic-0").unwrap();
        roster.insert("foreign".into(), (0, 0, kind));
        assert!(verify(&roster, &s).is_err());
        Ok(())
    }

    #[test]
    fn reject_invalid_registrations_before_observing_exchanges() {
        let mut decks = fixture();
        assert!(commander(&decks[225]).is_err());
        let deck = &mut decks[70];
        deck.main.remove(&LIGHTNING_BOLT);
        deck.main.insert(FIREBALL, 1);
        assert!(commander(deck).is_err());
        let mut decks = fixture();
        decks[1].deck_hash = decks[0].deck_hash.clone();
        assert!(preflight(&decks).is_err());
        decks[1].deck_hash.clear();
        assert!(preflight(&decks).is_err());
        decks[0].format = "all".into();
        assert!(preflight(&decks).is_err());
        let mut decks = fixture();
        decks[1].family = decks[0].family;
        assert!(preflight(&decks).is_err());
    }
}
