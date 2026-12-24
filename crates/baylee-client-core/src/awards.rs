//! What a player has earned, in words.
//!
//! Central puts the awards in order ([`central_api::awards`]); the website
//! and this client draw them as they come. Names and sentences are the
//! website's (`baylee-central`, `locales/<lang>/badges.ftl`), so one award
//! reads the same in both.

pub use central_api::awards::{Awards, Group, Medal, MedalKind, PlayerAwards};

use crate::challenges::api::Tier;
use crate::i18n::{Lang, Phrase};

/// What a section of the awards is called.
#[must_use]
pub const fn group_name(group: Group) -> Phrase {
    match group {
        Group::Ranked => Phrase::AwardGroupRanked,
        Group::Challenges => Phrase::AwardGroupChallenges,
        Group::Tower => Phrase::AwardGroupTower,
        Group::Advent => Phrase::AwardGroupAdvent,
        Group::Community => Phrase::AwardGroupCommunity,
    }
}

/// What a medal is called.
#[must_use]
pub const fn name(kind: MedalKind) -> Phrase {
    match kind {
        MedalKind::Daily => Phrase::ChallengeBadgeDaily,
        MedalKind::Weekly => Phrase::ChallengeBadgeWeekly,
        MedalKind::Tactician => Phrase::ChallengeBadgeTactician,
        MedalKind::FirstTry => Phrase::ChallengeBadgeFirst,
        MedalKind::Regular => Phrase::ChallengeBadgeRegular,
        MedalKind::EchoesVictories => Phrase::EchoesBadgeVictories,
        MedalKind::EchoesAscents => Phrase::EchoesBadgeAscents,
        MedalKind::EchoesUnbroken => Phrase::EchoesBadgeUnbroken,
        MedalKind::TowerPathfinder => Phrase::TowerPathfinder,
        MedalKind::TowerSummit => Phrase::TowerSummit,
        MedalKind::TowerUnbroken => Phrase::TowerUnbroken,
        MedalKind::Advent => Phrase::AwardAdvent,
        MedalKind::BugHunter => Phrase::AwardBugHunter,
        MedalKind::Recruiter => Phrase::AwardRecruiter,
    }
}

/// A tier's metal.
#[must_use]
pub const fn metal(tier: Tier) -> Phrase {
    match tier {
        Tier::Bronze => Phrase::ChallengeBronze,
        Tier::Silver => Phrase::ChallengeSilver,
        Tier::Gold => Phrase::ChallengeGold,
        Tier::Platinum => Phrase::ChallengePlatinum,
        Tier::Obsidian => Phrase::ChallengeObsidian,
    }
}

/// The metal after this one: what the next step earns.
#[must_use]
pub const fn after(tier: Option<Tier>) -> Option<Tier> {
    match tier {
        None => Some(Tier::Bronze),
        Some(Tier::Bronze) => Some(Tier::Silver),
        Some(Tier::Silver) => Some(Tier::Gold),
        Some(Tier::Gold) => Some(Tier::Platinum),
        Some(Tier::Platinum) => Some(Tier::Obsidian),
        Some(Tier::Obsidian) => None,
    }
}

/// How one earns it, with the count so far.
#[must_use]
pub fn how(medal: &Medal, lang: Lang) -> String {
    let phrase = match medal.kind {
        MedalKind::Daily => Phrase::AwardHowDaily,
        MedalKind::Weekly => Phrase::AwardHowWeekly,
        MedalKind::Tactician => Phrase::AwardHowTactician,
        MedalKind::FirstTry => Phrase::AwardHowFirst,
        MedalKind::Regular => Phrase::AwardHowRegular,
        MedalKind::EchoesVictories => Phrase::AwardHowEchoVictories,
        MedalKind::EchoesAscents => Phrase::AwardHowEchoAscents,
        MedalKind::EchoesUnbroken => Phrase::AwardHowEchoFlawless,
        MedalKind::TowerPathfinder => Phrase::AwardHowPathfinder,
        MedalKind::TowerSummit => Phrase::AwardHowSummit,
        MedalKind::TowerUnbroken => Phrase::AwardHowUnbroken,
        MedalKind::Recruiter => Phrase::AwardHowRecruiter,
        MedalKind::Advent => return Phrase::AwardHowAdvent.text(lang).to_owned(),
        MedalKind::BugHunter => {
            return counted(Phrase::AwardHowBugHunter, medal.count, lang);
        }
    };
    phrase.fill(lang, &[&lang.grouped(medal.count)])
}

fn counted(phrase: Phrase, count: u64, lang: Lang) -> String {
    let n = usize::try_from(count).unwrap_or(usize::MAX);
    phrase.fill_count(lang, n, &[&lang.grouped(count)])
}

/// The count under a medal: "24 / 75" on the way, the count alone at the end
/// of it, and the reports of a bug hunter in words.
#[must_use]
pub fn progress(medal: &Medal, lang: Lang) -> String {
    if medal.kind == MedalKind::BugHunter {
        return counted(Phrase::AwardReports, medal.count, lang);
    }
    let count = lang.grouped(medal.count);
    medal.next.map_or(count.clone(), |next| {
        format!("{count} / {}", lang.grouped(next))
    })
}

/// How far the way to the next step is gone, 0 to 1; none where there is no
/// way: a bug hunter's, and one never begun.
#[must_use]
#[allow(clippy::cast_precision_loss)] // a line of a few pixels
pub fn share(medal: &Medal) -> Option<f32> {
    if medal.kind == MedalKind::BugHunter || !medal.earned() && medal.count == 0 {
        return None;
    }
    Some(medal.next.map_or(1.0, |next| {
        (medal.count as f32 / next.max(1) as f32).clamp(0.0, 1.0)
    }))
}

/// What comes next: "Platinum at 75.", or that nothing does.
#[must_use]
pub fn step(medal: &Medal, lang: Lang) -> Option<String> {
    if medal.kind == MedalKind::BugHunter {
        return None;
    }
    Some(match (medal.next, after(medal.tier)) {
        (Some(next), Some(tier)) => {
            Phrase::AwardNextStep.fill(lang, &[metal(tier).text(lang), &lang.grouped(next)])
        }
        _ => Phrase::AwardTop.text(lang).to_owned(),
    })
}

/// The medals closest to their next step, at most `most`, in Central's order.
#[must_use]
pub fn nearest(medals: &[Medal], most: usize) -> Vec<Medal> {
    let mut near: Vec<(u64, usize)> = medals
        .iter()
        .enumerate()
        .filter_map(|(at, medal)| Some((medal.next?.saturating_sub(medal.count), at)))
        .collect();
    near.sort_unstable();
    near.truncate(most);
    near.sort_unstable_by_key(|(_, at)| *at);
    near.into_iter().map(|(_, at)| medals[at]).collect()
}

/// The best medals held, at most `most`: the highest metal first, and among
/// equals Central's order. The one without a metal comes after those with.
#[must_use]
pub fn best(medals: &[Medal], most: usize) -> Vec<Medal> {
    let mut held: Vec<Medal> = medals.iter().filter(|m| m.earned()).copied().collect();
    held.sort_by_key(|medal| std::cmp::Reverse(medal.tier));
    held.truncate(most);
    held
}

#[cfg(test)]
mod tests {
    use super::*;

    fn medal(kind: MedalKind, count: u64, tier: Option<Tier>, next: Option<u64>) -> Medal {
        Medal {
            kind,
            count,
            tier,
            next,
        }
    }

    #[test]
    fn a_medal_says_its_count_its_step_and_how_it_is_earned() {
        let first = medal(MedalKind::FirstTry, 24, Some(Tier::Gold), Some(75));
        assert_eq!(progress(&first, Lang::En), "24 / 75");
        assert_eq!(step(&first, Lang::En).as_deref(), Some("Platinum at 75."));
        assert_eq!(step(&first, Lang::De).as_deref(), Some("Platin bei 75."));
        assert!(how(&first, Lang::En).ends_with(": 24."));
        assert_eq!(share(&first), Some(24.0 / 75.0));
        let done = medal(MedalKind::Advent, 10, Some(Tier::Obsidian), None);
        assert_eq!(progress(&done, Lang::En), "10");
        assert_eq!(step(&done, Lang::En).as_deref(), Some("Highest tier."));
        assert_eq!(share(&done), Some(1.0));
    }

    #[test]
    fn a_bug_hunter_has_reports_and_no_metal_line_or_step() {
        let one = medal(MedalKind::BugHunter, 1, None, None);
        assert_eq!(progress(&one, Lang::En), "1 report");
        assert_eq!(how(&one, Lang::En), "1 bug report submitted");
        assert_eq!((share(&one), step(&one, Lang::En)), (None, None));
        let many = medal(MedalKind::BugHunter, 12, None, None);
        assert_eq!(progress(&many, Lang::De), "12 Berichte");
    }

    #[test]
    fn what_is_locked_has_no_line_and_names_bronze_as_its_step() {
        let locked = medal(MedalKind::TowerUnbroken, 0, None, Some(1));
        assert_eq!(share(&locked), None);
        assert_eq!(progress(&locked, Lang::En), "0 / 1");
        assert_eq!(step(&locked, Lang::En).as_deref(), Some("Bronze at 1."));
    }

    #[test]
    fn next_up_are_the_closest_and_stand_in_centrals_order() {
        let medals = [
            medal(MedalKind::Daily, 37, Some(Tier::Gold), Some(100)),
            medal(MedalKind::Weekly, 7, Some(Tier::Silver), Some(12)),
            medal(MedalKind::Regular, 9, Some(Tier::Silver), Some(12)),
            medal(MedalKind::EchoesVictories, 8, Some(Tier::Bronze), Some(10)),
            medal(MedalKind::Advent, 10, Some(Tier::Obsidian), None),
            medal(MedalKind::BugHunter, 3, None, None),
        ];
        let near: Vec<_> = nearest(&medals, 3).iter().map(|m| m.kind).collect();
        assert_eq!(
            near,
            [
                MedalKind::Weekly,
                MedalKind::Regular,
                MedalKind::EchoesVictories
            ]
        );
        let top: Vec<_> = best(&medals, 3).iter().map(|m| m.kind).collect();
        assert_eq!(
            top,
            [MedalKind::Advent, MedalKind::Daily, MedalKind::Weekly]
        );
        assert!(nearest(&[], 3).is_empty() && best(&[], 3).is_empty());
    }
}
