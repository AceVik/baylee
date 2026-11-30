//! The signed-in player's deck record in the header hover card.

use super::zpx;
use crate::hud::{UiFonts, tf, tf_bold};
use crate::shellkit::tokens;
use baylee_client_core::cachefill::words::grouped;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::prefs::DeckPlayStats;
use bevy::prelude::*;

#[derive(Clone, PartialEq, Debug)]
pub(super) struct Summary {
    lang: Lang,
    games: u32,
    wins: u32,
    best_streak: u32,
}

impl Summary {
    pub(super) fn new(lang: Lang, prefs: Option<&crate::prefs::Prefs>) -> Self {
        let mut stats = Self {
            lang,
            games: 0,
            wins: 0,
            best_streak: 0,
        };
        if let Some(prefs) = prefs {
            for deck in prefs.all().deck_stats.values() {
                stats.games = stats.games.saturating_add(deck.games_played);
                stats.wins = stats.wins.saturating_add(deck.wins.min(deck.games_played));
                stats.best_streak = stats.best_streak.max(deck.best_streak);
            }
        }
        stats
    }

    pub(super) fn height(&self) -> f32 {
        super::z(if self.games > 0 { 132.0 } else { 72.0 })
    }

    pub(super) fn draw(&self, commands: &mut Commands, fonts: &UiFonts) -> Entity {
        let panel = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: zpx(7.0),
                    margin: UiRect::horizontal(zpx(super::PAD)),
                    padding: UiRect::vertical(zpx(11.0)),
                    border: UiRect::top(zpx(1.0)),
                    ..default()
                },
                BorderColor::all(tokens::BORDER),
            ))
            .id();
        let title = label(
            commands,
            fonts,
            Phrase::ShellDeckRecord.text(self.lang),
            true,
        );
        commands.entity(panel).add_child(title);
        let stats = DeckPlayStats {
            games_played: self.games,
            wins: self.wins,
            ..default()
        };
        if let Some(rate) = stats.win_rate_pct() {
            let metrics = commands
                .spawn(Node {
                    column_gap: zpx(6.0),
                    ..default()
                })
                .id();
            for (words, value) in [
                (Phrase::ShellProfileGames, grouped(self.lang, self.games)),
                (
                    Phrase::RankedStatWinRate,
                    Phrase::UpdatePercent.fill(self.lang, &[&rate.to_string()]),
                ),
                (
                    Phrase::ShellProfileStreak,
                    grouped(self.lang, self.best_streak),
                ),
            ] {
                let tile = commands
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            flex_basis: Val::Px(0.0),
                            flex_grow: 1.0,
                            min_width: Val::Px(0.0),
                            padding: UiRect::axes(zpx(7.0), zpx(6.0)),
                            border_radius: BorderRadius::all(zpx(tokens::RADIUS_CONTROL)),
                            ..default()
                        },
                        BackgroundColor(tokens::CONTROL),
                    ))
                    .id();
                let value = label(commands, fonts, value, true);
                let caption = label(commands, fonts, words.text(self.lang), false);
                commands.entity(tile).add_children(&[value, caption]);
                commands.entity(metrics).add_child(tile);
            }
            let track = commands
                .spawn((
                    Node {
                        height: zpx(5.0),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(tokens::TRACK_OFF),
                ))
                .id();
            #[allow(clippy::cast_precision_loss)] // The percentage is in 0..=100.
            let width = Val::Percent(rate as f32);
            let fill = commands
                .spawn((
                    Node {
                        width,
                        height: Val::Percent(100.0),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(tokens::GOLD),
                ))
                .id();
            commands.entity(track).add_child(fill);
            commands.entity(panel).add_children(&[metrics, track]);
        } else {
            let empty = label(
                commands,
                fonts,
                Phrase::ShellProfileNoGames.text(self.lang),
                false,
            );
            commands.entity(panel).add_child(empty);
        }
        let hint = label(
            commands,
            fonts,
            Phrase::ShellProfileActions.text(self.lang),
            false,
        );
        commands.entity(panel).add_child(hint);
        panel
    }
}

fn label(
    commands: &mut Commands,
    fonts: &UiFonts,
    text: impl Into<String>,
    strong: bool,
) -> Entity {
    let (font, ink) = if strong {
        (tf_bold(fonts, super::z(14.0)), tokens::INK)
    } else {
        (tf(fonts, super::z(11.0)), tokens::MUTED)
    };
    commands.spawn((Text::new(text), font, TextColor(ink))).id()
}
