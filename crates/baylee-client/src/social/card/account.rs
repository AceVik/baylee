//! The owner's own deck totals never travel to a visitor.
use baylee_client_core::{
    i18n::{Lang, Phrase},
    prefs::DeckPlayStats,
};

pub(super) fn record(prefs: &crate::prefs::Prefs, lang: Lang) -> String {
    let mut total = DeckPlayStats::default();
    for deck in prefs.all().deck_stats.values() {
        total.games_played = total.games_played.saturating_add(deck.games_played);
        total.wins = total.wins.saturating_add(deck.wins.min(deck.games_played));
        total.best_streak = total.best_streak.max(deck.best_streak);
    }
    let Some(rate) = total.win_rate_pct() else {
        return Phrase::ShellProfileNoGames.text(lang).into();
    };
    format!(
        "{} {} · {} · {} {}",
        total.games_played,
        Phrase::ShellProfileGames.text(lang),
        Phrase::UpdatePercent.fill(lang, &[&rate.to_string()]),
        Phrase::ShellProfileStreak.text(lang),
        total.best_streak
    )
}
