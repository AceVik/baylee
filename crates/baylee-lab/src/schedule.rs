//! The schedule: which pilot and which deck sit in which seat of which
//! table of which deal.

use crate::job::Job;

/// One chair of one table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeatPlan {
    /// The chair's index.
    pub seat: usize,
    /// The pilot's name.
    pub pilot: String,
    /// The deck file path, as the job gave it.
    pub deck: String,
}

/// One table of a deal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TablePlan {
    /// The deal's index.
    pub deal: u32,
    /// The table's index within the deal; table 0 is the one every mirror
    /// is dealt from.
    pub table: usize,
    /// Every chair.
    pub seats: Vec<SeatPlan>,
}

/// The tables of deal `deal`. Seat `s` plays `decks[deal % len]` in every
/// table of the deal; without `mirror` there is one table, with it one per
/// seat, table `r` seating the pilot of seat `(s + r) % n` in seat `s`.
#[must_use]
pub fn deal(job: &Job, deal: u32) -> Vec<TablePlan> {
    let n = job.seats.len();
    let rounds = if job.mirror { n } else { 1 };
    (0..rounds)
        .map(|r| TablePlan {
            deal,
            table: r,
            seats: (0..n)
                .map(|s| {
                    let decks = &job.seats[s].decks;
                    SeatPlan {
                        seat: s,
                        pilot: job.seats[(s + r) % n].pilot.clone(),
                        deck: decks[deal as usize % decks.len()].clone(),
                    }
                })
                .collect(),
        })
        .collect()
}

/// Every deal's tables.
#[must_use]
pub fn all(job: &Job) -> Vec<Vec<TablePlan>> {
    (0..job.deals).map(|d| deal(job, d)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn job(seats: usize, mirror: bool) -> Job {
        let names = ["a", "b", "c"];
        let seat_list: Vec<String> = (0..seats)
            .map(|s| {
                let decks = if s == 0 {
                    r#"["d0.txt","d1.txt"]"#
                } else {
                    r#"["e.txt"]"#
                };
                format!(r#"{{"pilot":"{}","decks":{decks}}}"#, names[s])
            })
            .collect();
        let text = format!(
            r#"{{"gateway":"https://g","tag":"t","format":"standard","deals":3,"mirror":{mirror},
            "seats":[{}],"pilots":{{"a":{{"house":"x"}},"b":{{"house":"y"}},"c":{{"house":"z"}}}}}}"#,
            seat_list.join(",")
        );
        Job::parse(&text, PathBuf::from(".")).unwrap()
    }

    fn pilots(table: &TablePlan) -> Vec<&str> {
        table.seats.iter().map(|s| s.pilot.as_str()).collect()
    }

    #[test]
    fn without_mirror_a_deal_is_one_table() {
        let plan = all(&job(2, false));
        assert_eq!(plan.len(), 3);
        assert!(plan.iter().all(|d| d.len() == 1));
        assert_eq!(pilots(&plan[0][0]), ["a", "b"]);
        assert_eq!(plan[0][0].seats[0].deck, "d0.txt");
        assert_eq!(plan[1][0].seats[0].deck, "d1.txt");
        assert_eq!(plan[2][0].seats[0].deck, "d0.txt");
        assert_eq!(plan[2][0].seats[1].deck, "e.txt");
    }

    #[test]
    fn two_seats_mirror_swaps_the_pilots_and_keeps_the_decks() {
        let tables = deal(&job(2, true), 1);
        assert_eq!(tables.len(), 2);
        assert_eq!(pilots(&tables[0]), ["a", "b"]);
        assert_eq!(pilots(&tables[1]), ["b", "a"]);
        for t in &tables {
            assert_eq!(t.seats[0].deck, "d1.txt");
            assert_eq!(t.seats[1].deck, "e.txt");
        }
    }

    #[test]
    fn three_seats_mirror_rotates() {
        let tables = deal(&job(3, true), 0);
        assert_eq!(tables.len(), 3);
        assert_eq!(pilots(&tables[0]), ["a", "b", "c"]);
        assert_eq!(pilots(&tables[1]), ["b", "c", "a"]);
        assert_eq!(pilots(&tables[2]), ["c", "a", "b"]);
        assert!(tables.iter().all(|t| t.seats[0].deck == "d0.txt"));
        assert_eq!(tables[2].table, 2);
    }

    #[test]
    fn three_seats_without_mirror_is_one_table() {
        let tables = deal(&job(3, false), 2);
        assert_eq!(tables.len(), 1);
        assert_eq!(pilots(&tables[0]), ["a", "b", "c"]);
    }
}
