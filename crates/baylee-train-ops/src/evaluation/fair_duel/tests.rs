use super::*;

// Synthetic in-memory records only. No shuffles are reserved or played.
fn experiment(n: u64) -> (Plan, Vec<Game>) {
    let mut plan = Plan {
        registration: [9; 32],
        tables: vec![],
    };
    let mut games = Vec::new();
    for format in FORMATS {
        for i in 0..n {
            let seed = plan.tables.len() as u64;
            let table = Table {
                format,
                seed,
                house_seeds: [1000 + 2 * i, 1001 + 2 * i],
                starting_seat: u8::from(i % 2 == 1),
                decks: [[1; 32], [2; 32]],
            };
            plan.tables.push(table);
            for opponent in OPPONENTS {
                for network_seat in 0..2 {
                    games.push(Game {
                        registration: plan.registration,
                        table,
                        opponent,
                        network_seat,
                        observed_house_seed: table.house_seeds[1 - usize::from(network_seat)],
                        rules_revision: HouseRules::ranked().rules_revision,
                        confirmation: true,
                        fair_scouting: true,
                        foresight: true,
                        fallbacks: 0,
                        refusals: 0,
                        outcome: Outcome::Win,
                    });
                }
            }
        }
    }
    (plan, games)
}

#[test]
fn count_whole_tables_and_never_pool_opponents() -> Result<()> {
    let (plan, mut games) = experiment(100);
    let excluded = BTreeSet::new();
    games.reverse();
    let report = check(&plan, &excluded, &games)?;
    assert!(report.all_lower_bounds_at_least_sixty_percent);
    assert_eq!(report.scores.len(), 6);
    for score in report.scores.values() {
        assert_eq!(score.tables, 100);
        assert!((score.lower - (1.0 - (120_f64.ln() / 200.0).sqrt())).abs() < 1e-12);
    }
    for game in &mut games {
        if game.table.format == Format::Commander
            && game.opponent == Opponent::Sharp
            && game.network_seat == 1
        {
            game.outcome = Outcome::Draw;
        }
    }
    let report = check(&plan, &excluded, &games)?;
    let sharp = &report.scores[&(Format::Commander, Opponent::Sharp)];
    assert!((sharp.mean - 0.75).abs() < f64::EPSILON);
    assert!(sharp.lower < 0.60);
    assert!(report.scores[&(Format::Commander, Opponent::Expert)].lower > 0.60);
    assert!(!report.all_lower_bounds_at_least_sixty_percent);
    Ok(())
}

#[test]
fn split_wins_score_half_and_small_samples_cannot_confirm() -> Result<()> {
    let (plan, mut games) = experiment(1);
    let excluded = BTreeSet::new();
    assert!(!check(&plan, &excluded, &games)?.all_lower_bounds_at_least_sixty_percent);
    games[0].outcome = Outcome::Loss;
    let report = check(&plan, &excluded, &games)?;
    let sharp = &report.scores[&(Format::Standard, Opponent::Sharp)];
    assert!((sharp.mean - 0.5).abs() < f64::EPSILON && sharp.lower.abs() < f64::EPSILON);
    Ok(())
}

#[test]
fn incomplete_groups_and_reused_seeds_fail_closed() {
    let (mut plan, mut games) = experiment(2);
    let excluded = BTreeSet::new();
    assert!(check(&plan, &BTreeSet::from([plan.tables[2].seed]), &games).is_err());
    assert!(check(&plan, &excluded, &games[1..]).is_err());
    let mut duplicate = games.clone();
    duplicate[1] = duplicate[0];
    assert!(check(&plan, &excluded, &duplicate).is_err());
    let original = plan.tables[1];
    plan.tables[1] = plan.tables[0];
    assert!(check(&plan, &excluded, &games).is_err());
    plan.tables[1] = original;
    plan.tables.retain(|t| t.format != Format::Standard);
    games.retain(|g| g.table.format != Format::Standard);
    assert!(check(&plan, &excluded, &games).is_err());
}

#[test]
fn both_seats_and_opponents_must_follow_the_same_contract() {
    let (plan, mut games) = experiment(1);
    let invalid: &[fn(&mut Game)] = &[
        |g| g.registration[0] ^= 1,
        |g| g.table.seed += 100,
        |g| g.table.house_seeds[1] += 1,
        |g| g.observed_house_seed += 1,
        |g| g.table.format = Format::Commander,
        |g| g.table.decks.swap(0, 1),
        |g| g.table.starting_seat ^= 1,
        |g| g.network_seat = 2,
        |g| g.opponent = Opponent::Sharp,
        |g| g.rules_revision ^= 1,
        |g| g.confirmation = false,
        |g| g.foresight = false,
        |g| g.fair_scouting = false,
        |g| g.fallbacks = 1,
        |g| g.refusals = 1,
        |g| g.outcome = Outcome::Capped,
        |g| g.outcome = Outcome::Aborted,
    ];
    let original = games[3];
    for (i, change) in invalid.iter().enumerate() {
        games[3] = original;
        change(&mut games[3]);
        assert!(check(&plan, &BTreeSet::new(), &games).is_err(), "case {i}");
    }
}

#[test]
fn mirrored_house_uses_the_opposite_physical_seat_seed() {
    let (mut plan, mut games) = experiment(1);
    for i in 0..4 {
        let original = games[i].observed_house_seed;
        games[i].observed_house_seed =
            games[i].table.house_seeds[usize::from(games[i].network_seat)];
        assert!(check(&plan, &BTreeSet::new(), &games).is_err());
        games[i].observed_house_seed = original;
    }
    // Even internally consistent receipts cannot collapse both host seeds.
    plan.tables[0].house_seeds = [77; 2];
    for game in &mut games[..4] {
        game.table = plan.tables[0];
        game.observed_house_seed = 77;
    }
    assert!(check(&plan, &BTreeSet::new(), &games).is_err());
}
