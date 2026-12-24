//! Match public profiles to the requested full handle or published account ID.
use crate::rank_art::RankArt;
use baylee_account::ranked::{ProfileTarget, Rank, Track};
use baylee_client_core::i18n::Lang;

pub(crate) use crate::shellkit::avatar::valid_handle;

pub(super) fn target(key: &str) -> Option<ProfileTarget> {
    account_id(key)
        .map(ProfileTarget::Account)
        .or_else(|| valid_handle(key).then(|| ProfileTarget::Handle(key.to_owned())))
}

pub(super) use baylee_client_core::ranks::{account_id, account_key, next};
pub(crate) use baylee_client_core::ranks::Profile;
pub(super) use crate::lobby::ranked::{format_name, rank_name};

pub(crate) fn badge(rank: Rank, track: Track) -> Option<RankArt> {
    RankArt::badge(
        crate::lobby::ranked::league_name(rank.league, Lang::En),
        rank.division,
        track == Track::Deck,
        rank.champion_place.map(u32::from),
    )
}

pub(crate) fn frame(rank: Rank) -> Option<RankArt> {
    RankArt::frame(
        crate::lobby::ranked::league_name(rank.league, Lang::En),
        rank.division,
        rank.champion_place.map(u32::from),
    )
}

pub(crate) fn deck_frame(rank: Rank) -> Option<RankArt> {
    RankArt::deck_frame(
        crate::lobby::ranked::league_name(rank.league, Lang::En),
        rank.division,
        rank.champion_place.map(u32::from),
    )
}

