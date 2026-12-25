//! Ranked play's leagues and ranks, and what a public profile says.
//!
//! The types are Central's (`central_api::ranked`); here are their words and
//! the few questions both the lobby and a profile ask of them.

pub use central_api::ranked as api;

use crate::i18n::{Lang, Phrase};
use api::{Award, Format, Id, League, Rank, Response, Season, Standing, Track};

/// A league's name.
#[must_use]
pub fn league_name(league: League, lang: Lang) -> &'static str {
    match league {
        League::Unranked => Phrase::RankedUnranked,
        League::Paper => Phrase::RankedPaper,
        League::Wood => Phrase::RankedWood,
        League::Iron => Phrase::RankedIron,
        League::Bronze => Phrase::RankedBronze,
        League::Silver => Phrase::RankedSilver,
        League::Gold => Phrase::RankedGold,
        League::Platinum => Phrase::RankedPlatinum,
        League::Diamond => Phrase::RankedDiamond,
        League::Master => Phrase::RankedMaster,
        League::Grandmaster => Phrase::RankedGrandmaster,
        League::Champion => Phrase::RankedChampion,
    }
    .text(lang)
}
/// What a ranked format is called.
#[must_use]
pub fn format_name(format: Format, lang: Lang) -> &'static str {
    match format {
        Format::Standard => Phrase::PlayFormatStandard,
        Format::Highlander => Phrase::PlayFormatHighlander,
        Format::Commander => Phrase::FormatCommander,
    }
    .text(lang)
}
/// A division as it is written behind its league.
#[must_use]
pub fn numeral(division: u8) -> &'static str {
    match division {
        1 => "I",
        2 => "II",
        3 => "III",
        4 => "IV",
        _ => "",
    }
}

/// A rank in words: its league, its division, a champion's place.
#[must_use]
pub fn rank_name(rank: Rank, lang: Lang) -> String {
    let league = league_name(rank.league, lang);
    if let Some(place) = rank.champion_place {
        format!("{league} #{place}")
    } else if let Some(division) = rank.division {
        format!("{league} {}", numeral(division))
    } else {
        league.to_string()
    }
}

/// UUID keys and full handles occupy disjoint parts of the profile cache.
#[must_use]
pub fn account_key(id: Id) -> String {
    format!("@{}", uuid::Uuid::from_bytes(id))
}

/// The account such a key names; none for a handle.
#[must_use]
pub fn account_id(key: &str) -> Option<Id> {
    Some(
        uuid::Uuid::parse_str(key.strip_prefix('@')?)
            .ok()?
            .into_bytes(),
    )
}

/// A player's public page on the ladder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    /// Whose it is.
    pub account: Id,
    /// The season it was read in.
    pub season: Season,
    /// Every ladder the account stands on.
    pub formats: Vec<Standing>,
    /// What earlier seasons left it.
    pub awards: Vec<Award>,
    /// The badge Central gives an AI player's profile; none for a person.
    pub ai: Option<api::ai::AiBadge>,
}

impl Profile {
    /// Takes a reply as this player's profile, and refuses one about
    /// somebody else.
    #[must_use]
    pub fn accept(wanted: &str, response: Response) -> Option<Self> {
        let Response::Profile {
            season,
            account,
            name,
            tag,
            formats,
            awards,
            ai,
        } = response
        else {
            return None;
        };
        // The profile projects one player and one best deck per format.
        // 256 also covers every distinct league/division, podium, track and format.
        let matches = match account_id(wanted) {
            Some(id) => id == account,
            None => wanted.rsplit_once('#').zip(name.zip(tag)).is_some_and(
                |((wanted_name, wanted_tag), (name, tag))| {
                    wanted_name == name
                        && wanted_tag.eq_ignore_ascii_case(&central_api::profile::tag_text(tag))
                },
            ),
        };
        if !matches || formats.len() > 6 || awards.len() > 256 || season.name.len() > 256 {
            return None;
        }
        Some(Self {
            account,
            season,
            formats,
            awards,
            ai,
        })
    }

    /// The best rank held.
    #[must_use]
    pub fn best(&self) -> Option<Rank> {
        self.best_standing().map(|s| s.rank)
    }

    /// Only a ranked match selects a ladder for the player. A casual deck's
    /// format can change without changing the rank worn by its owner.
    #[must_use]
    pub fn player_standing(&self, ranked_format: Option<Format>) -> Option<&Standing> {
        if let Some(format) = ranked_format {
            return self
                .formats
                .iter()
                .find(|s| s.track == Track::Player && s.format == format);
        }
        self.best_standing().or_else(|| {
            // A published 0/10 is still useful at the table, but an untouched
            // ladder must never displace a confirmed result in the waiting room.
            self.formats
                .iter()
                .find(|s| s.track == Track::Player && s.rank.league == League::Unranked)
        })
    }

    /// The best of the player's own ladders this season, placed ones first.
    #[must_use]
    pub fn best_standing(&self) -> Option<&Standing> {
        self.formats
            .iter()
            .filter(|s| {
                s.track == Track::Player
                    && (s.career.games > 0 || s.games > 0 || s.placement_games > 0)
            })
            .max_by_key(|s| {
                (
                    s.rank.league,
                    std::cmp::Reverse(s.rank.division.unwrap_or(u8::MAX)),
                    std::cmp::Reverse(s.rank.champion_place.unwrap_or(u8::MAX)),
                    s.placement_games,
                    s.elo,
                )
            })
    }
}

/// The next display title; promotion eligibility itself always comes from Central.
#[must_use]
pub fn next(rank: Rank) -> Option<Rank> {
    if let Some(division) = rank.division.filter(|v| *v > 1) {
        return Some(Rank {
            division: Some(division - 1),
            ..rank
        });
    }
    let (league, division) = match rank.league {
        League::Unranked => (League::Paper, None),
        League::Paper => (League::Wood, Some(3)),
        League::Wood => (League::Iron, Some(3)),
        League::Iron => (League::Bronze, Some(3)),
        League::Bronze => (League::Silver, Some(3)),
        League::Silver => (League::Gold, Some(4)),
        League::Gold => (League::Platinum, Some(4)),
        League::Platinum => (League::Diamond, Some(4)),
        League::Diamond => (League::Master, None),
        League::Master => (League::Grandmaster, None),
        League::Grandmaster => (League::Champion, None),
        League::Champion => {
            return rank.champion_place.filter(|v| *v > 1).map(|p| Rank {
                champion_place: Some(p - 1),
                ..rank
            });
        }
    };
    Some(Rank {
        league,
        division,
        champion_place: None,
    })
}
