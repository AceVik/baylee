//! What an open proposal would make of each chair, for whoever draws the
//! chairs: the page they stand on, or the card's own small picture.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::roomplan::Kind;

/// A chair that would be another.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(dead_code)] // the card's picture only asks which; a page says the rest
pub(in crate::lobby) struct Then {
    /// Which, from 0, as the room counts them now; a new one comes after the
    /// last.
    pub(in crate::lobby) seat: u8,
    /// Whether it stays at all.
    pub(in crate::lobby) stands: Stands,
    /// Who would have it, in the reader's language ("Open" for nobody);
    /// none where that stays.
    pub(in crate::lobby) name: Option<String>,
    /// Their team, 0 for none, and what it is called; none where that stays.
    pub(in crate::lobby) team: Option<(u8, String)>,
}

/// Whether a chair is there before and after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::lobby) enum Stands {
    Stays,
    New,
    Gone,
}

/// The chairs the open proposal would change, in order: with the lines left
/// out that the host left out, and held to the room as it is now. Empty
/// without a proposal, so also once it is refused or its presses begin.
pub(in crate::lobby) fn preview(state: &LobbyState, lang: Lang) -> Vec<Then> {
    let Some(proposal) = state.room_steps.proposal() else {
        return Vec::new();
    };
    let (now, then) = (proposal.base(), proposal.after());
    let count = now.chairs.len().max(then.chairs.len());
    (0..u8::try_from(count).unwrap_or(u8::MAX))
        .filter_map(|seat| {
            let stands = match (now.chair(seat), then.chair(seat)) {
                (Some(a), Some(b)) => {
                    let nobody = a.kind == Kind::Nobody && b.kind == Kind::Nobody;
                    let other = !nobody && (a.who != b.who || a.kind != b.kind);
                    let level = a.level != b.level;
                    let name = (other || level).then(|| words::occupant(lang, then, seat));
                    let team =
                        (a.team != b.team).then(|| (b.team, words::team(lang, then, b.team)));
                    return (name.is_some() || team.is_some()).then_some(Then {
                        seat,
                        stands: Stands::Stays,
                        name,
                        team,
                    });
                }
                (None, Some(_)) => Stands::New,
                (Some(_), None) => Stands::Gone,
                (None, None) => return None,
            };
            let new = then.chair(seat);
            Some(Then {
                seat,
                stands,
                name: new.map(|_| words::occupant(lang, then, seat)),
                team: new.map(|chair| (chair.team, words::team(lang, then, chair.team))),
            })
        })
        .collect()
}
