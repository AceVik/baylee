//! A deck's power target belongs to its pilot in one format this season.
//! Only the published league enters the instructions, never an identity,
//! an opponent's rating, the deck's own ladder position or a match result.

use baylee_account::ranked::{Format, League, Standing, Track};

/// Central decides placement, inactivity and eligibility for the top 100.
/// A new format starts at placement strength even for an experienced pilot.
#[must_use]
pub fn for_format(rows: &[Standing], format: Format) -> League {
    rows.iter()
        .find(|row| row.track == Track::Player && row.format == format)
        .map_or(League::Unranked, |row| row.rank.league)
}

/// Instructions shared by the API deck builder and an operator reviewing a
/// proposal through MCP. No card name or other user text is interpolated.
#[must_use]
pub fn guidance(format: Format, league: League) -> String {
    let target = match league {
        League::Unranked => "Placement games. Start with a simple, forgiving fair deck.",
        League::Paper => "Teach one clear plan with simple cards and a slow combat finish.",
        League::Wood => "Use a simple curve and a visible combat plan with a few answers.",
        League::Iron => "Add basic synergy and straightforward interaction. Leave time to recover.",
        League::Bronze => {
            "Build a coherent casual theme with fair removal and a visible win condition."
        }
        League::Silver => {
            "Build a solid but fair casual deck. Win over several turns through combat or incremental value. Give opponents time to see the threat, answer it and rebuild."
        }
        League::Gold => {
            "Use focused synergy and a reliable curve, with fair answers and a contestable finish."
        }
        League::Platinum => {
            "Tune consistency and interaction. Require setup and clear opportunities to disrupt your finish."
        }
        League::Diamond => {
            "Build a strong original list with efficient interaction and resilient but answerable threats."
        }
        League::Master => {
            "Tune a competitive plan with efficient, interactive lines and resilient recovery."
        }
        League::Grandmaster => {
            "Optimize an expert strategy and its answers while keeping room for counterplay."
        }
        League::Champion => {
            "You may optimize an original tournament-strength list, including compact combinations."
        }
    };
    let limits = match league {
        League::Unranked
        | League::Paper
        | League::Wood
        | League::Iron
        | League::Bronze
        | League::Silver => {
            "No infinite or arbitrarily repeatable combos, deterministic kills, one-turn kills, extra-turn chains, hard locks or non-games. Remove even one-card enablers with your commander. Avoid premium fast mana, free protection, tutor packages and redundant routes to a combo."
        }
        League::Gold
        | League::Platinum
        | League::Diamond
        | League::Master
        | League::Grandmaster => {
            "Reserve infinite loops, deterministic combo kills, hard locks and Champion-level turbo starts for Champion."
        }
        League::Champion => "Respect every format rule and host restriction.",
    };
    format!(
        "DECK POWER — your own {format} player league is {league:?}. {target} {limits} \
         Build your own list from the available pool. Never copy a top list or netdeck. \
         Keep the deck's identity where possible. Review the entire deck, including the commander, \
         for unintended combos. When improving an overpowered deck, break its strongest loop first \
         and reduce its power even after losses. Replace problematic cards with fair thematic choices. \
         Within the swap budget, prioritize a better league fit over win rate. Explain the fit and \
         any unfinished cuts in your note. Play the resulting deck to win and never throw games.",
        format = format.as_str(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_account::ranked::{Rank, Record};

    fn row(format: Format, track: Track, league: League) -> Standing {
        Standing {
            format,
            track,
            career: Record::default(),
            placement_games: 10,
            deck: None,
            elo: 2000,
            games: 12,
            wins: 9,
            losses: 3,
            draws: 0,
            rank: Rank {
                league,
                division: Some(1),
                champion_place: None,
            },
        }
    }

    #[test]
    fn own_player_rank_only_and_separate_in_each_format() {
        let rows = [
            row(Format::Standard, Track::Deck, League::Champion),
            row(Format::Highlander, Track::Player, League::Gold),
            row(Format::Standard, Track::Player, League::Silver),
        ];
        assert_eq!(for_format(&rows, Format::Standard), League::Silver);
        assert_eq!(for_format(&rows, Format::Highlander), League::Gold);
        assert_eq!(for_format(&rows, Format::Commander), League::Unranked);
        assert_eq!(for_format(&[], Format::Standard), League::Unranked);
    }

    #[test]
    fn every_format_has_an_explicit_ceiling_and_can_still_improve() {
        for format in [Format::Standard, Format::Highlander, Format::Commander] {
            for rank in [League::Unranked, League::Silver, League::Bronze] {
                let brief = guidance(format, rank);
                assert!(brief.contains(format.as_str()));
                assert!(brief.contains(&format!("league is {rank:?}")));
                assert!(brief.contains("No infinite"));
                assert!(brief.contains("break its strongest loop first"));
                assert!(brief.contains("never throw games"));
                assert!(!brief.contains("may optimize"));
            }
            assert!(guidance(format, League::Champion).contains("may optimize"));
        }
    }
}
