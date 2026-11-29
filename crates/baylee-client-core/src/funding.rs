//! The donation goal as the client shows it: what a month costs, how much of
//! it the platforms report as covered, and the three places to give. The
//! same figures and words the Central website shows (its `data::Funding`),
//! read from Central's public `PublicFunding` answer.
//!
//! What binds every place this is shown (`docs/legal.md` §"Donations"): a
//! donation buys nothing, no donor is named, Wizards is never put beside a
//! request for money, and the words say that donations are not
//! tax-deductible. Only sums and counts reach this module, never a donation.

/// Central's public figures, re-exported so the client reads them on every
/// target: `baylee-account`, which also names these types, is not built for
/// wasm32.
pub use central_api::funding::{Funding, Monthly};

/// The monthly goal in euro cents: what the work costs a month (the owner's
/// breakdown of 18.11.2026, the website's `Funding::GOAL`).
pub const GOAL: u64 = 80_000;

/// One transparent monthly cost-coverage milestone (never a reward tier or
/// perk — `docs/legal.md` §"Donations").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Milestone {
    /// Servers and hosting (€100 / month).
    Servers,
    /// Servers, payment fees, media and development tools (€280 / month).
    Operations,
    /// Full monthly operating and development goal (€800 / month).
    Full,
}

impl Milestone {
    /// The three cost milestones, ascending.
    pub const ALL: [Self; 3] = [Self::Servers, Self::Operations, Self::Full];

    /// Monthly threshold in euro cents.
    #[must_use]
    pub const fn cents(self) -> u64 {
        match self {
            Self::Servers => 10_000,
            Self::Operations => 28_000,
            Self::Full => GOAL,
        }
    }

    /// Position along the monthly goal bar in `0.0..=1.0`.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn share(self) -> f32 {
        (self.cents().min(GOAL) as f32) / (GOAL as f32)
    }

    /// Whether `month` euro cents already cover this cost milestone.
    #[must_use]
    pub const fn reached(self, month: u64) -> bool {
        month >= self.cents()
    }

    /// Remaining euro cents needed to cover this milestone (`0` once reached).
    #[must_use]
    pub const fn remaining(self, month: u64) -> u64 {
        self.cents().saturating_sub(month)
    }
}

/// A place to give, in the order the website shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    /// GitHub Sponsors: monthly or once.
    GitHub,
    /// Liberapay: a weekly or monthly gift.
    Liberapay,
    /// Ko-fi: a coffee, once or monthly.
    Kofi,
}

impl Platform {
    /// The three, in the website's order.
    pub const ALL: [Self; 3] = [Self::GitHub, Self::Liberapay, Self::Kofi];

    /// Its name as the platform writes it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::GitHub => "GitHub Sponsors",
            Self::Liberapay => "Liberapay",
            Self::Kofi => "Ko-fi",
        }
    }

    /// Where it takes a gift (the repository's `.github/FUNDING.yml`).
    #[must_use]
    pub const fn address(self) -> &'static str {
        match self {
            Self::GitHub => "https://github.com/sponsors/AceVik",
            Self::Liberapay => "https://liberapay.com/AceVik",
            Self::Kofi => "https://ko-fi.com/acevik",
        }
    }

    /// What the platform reports a month, if Central has a figure from it.
    #[must_use]
    pub const fn monthly(self, funding: &Funding) -> Option<Monthly> {
        match self {
            Self::GitHub => funding.github,
            Self::Liberapay => funding.liberapay,
            Self::Kofi => funding.kofi,
        }
    }
}

/// What is covered a month, in euro cents, and by how many supporters,
/// over the platforms that report a figure; `None` when none does.
#[must_use]
pub fn covered(funding: &Funding) -> Option<(u64, u64)> {
    Platform::ALL
        .into_iter()
        .filter_map(|platform| platform.monthly(funding))
        .map(|monthly| (monthly.month, monthly.supporters))
        .reduce(|sum, part| (sum.0.saturating_add(part.0), sum.1.saturating_add(part.1)))
}

/// The share of the goal `month` euro cents cover, in whole percent: never
/// above 100, and never 0 for a month that has anything.
#[must_use]
pub const fn percent(month: u64) -> u64 {
    let percent = month.saturating_mul(100) / GOAL;
    if percent > 100 {
        100
    } else if percent == 0 && month > 0 {
        1
    } else {
        percent
    }
}

/// The share of the goal `month` covers, as a bar draws it (0..=1).
#[must_use]
#[allow(clippy::cast_precision_loss)] // euro cents far below 2^24 per month
pub fn share(month: u64) -> f32 {
    (month.min(GOAL) as f32) / (GOAL as f32)
}

/// Whole euros, rounded to the nearest, as `lang` writes an amount.
#[must_use]
pub fn euros(cents: u64, lang: crate::i18n::Lang) -> String {
    let whole = cents.saturating_add(50) / 100;
    let mut digits = whole.to_string();
    let mark = if lang == crate::i18n::Lang::De {
        '.'
    } else {
        ','
    };
    let mut at = digits.len();
    while at > 3 {
        at -= 3;
        digits.insert(at, mark);
    }
    match lang {
        crate::i18n::Lang::De => format!("{digits}\u{a0}€"),
        crate::i18n::Lang::En => format!("€{digits}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;

    fn monthly(month: u64, supporters: u64) -> Monthly {
        Monthly { month, supporters }
    }

    #[test]
    fn the_covered_month_adds_what_the_platforms_report_and_nothing_else() {
        assert_eq!(covered(&Funding::default()), None);
        let funding = Funding {
            github: None,
            liberapay: Some(monthly(10_010, 3)),
            kofi: Some(monthly(0, 0)),
            once: None,
        };
        assert_eq!(covered(&funding), Some((10_010, 3)));
    }

    #[test]
    fn the_share_of_the_goal_is_whole_and_never_hides_a_first_gift() {
        assert_eq!(percent(0), 0);
        assert_eq!(percent(1), 1);
        assert_eq!(percent(40_000), 50);
        assert_eq!(percent(GOAL * 2), 100);
        assert!((share(40_000) - 0.5).abs() < f32::EPSILON);
        assert!((share(GOAL * 3) - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn amounts_read_as_each_language_writes_euros() {
        assert_eq!(euros(80_000, Lang::De), "800\u{a0}€");
        assert_eq!(euros(80_000, Lang::En), "€800");
        assert_eq!(euros(12_345_649, Lang::De), "123.456\u{a0}€");
        assert_eq!(euros(149, Lang::En), "€1");
        assert_eq!(euros(150, Lang::En), "€2");
    }

    #[test]
    fn the_places_to_give_are_the_repositorys_own() {
        let funding = include_str!("../../../.github/FUNDING.yml");
        for (platform, handle) in [
            (Platform::GitHub, "AceVik"),
            (Platform::Liberapay, "AceVik"),
            (Platform::Kofi, "acevik"),
        ] {
            assert!(platform.address().ends_with(handle));
            assert!(funding.contains(handle), "{funding}");
        }
    }

    #[test]
    fn cost_milestones_are_ordered_and_report_remaining_euros() {
        assert_eq!(Milestone::ALL.len(), 3);
        assert!(Milestone::Servers.cents() < Milestone::Operations.cents());
        assert!(Milestone::Operations.cents() < Milestone::Full.cents());
        assert_eq!(Milestone::Full.cents(), GOAL);

        assert!(!Milestone::Servers.reached(9_999));
        assert!(Milestone::Servers.reached(10_000));
        assert_eq!(Milestone::Servers.remaining(4_000), 6_000);
        assert_eq!(Milestone::Servers.remaining(15_000), 0);

        assert!((Milestone::Servers.share() - 0.125).abs() < 1e-6);
        assert!((Milestone::Operations.share() - 0.35).abs() < 1e-6);
        assert!((Milestone::Full.share() - 1.0).abs() < 1e-6);
    }
}
