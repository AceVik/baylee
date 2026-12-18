//! Spectators at the table (`docs/protocol.md` §"Spectators"): a line at
//! the top saying how many watch, and to a spectator that it is watching;
//! and the spectator's way out.

use super::{DetachedHud, UiFonts, tf};
use crate::{Duel, DuelCommand};
use baylee_client_core::Lang;
use baylee_client_core::i18n::Phrase;
use bevy::prelude::*;

/// The outer row holding the top-of-table pill.
#[derive(Component)]
pub struct SpectatorBanner;

/// The line at the top of the table.
#[derive(Component)]
pub struct SpectatorLine;

/// What the line says, or `None` when there is nothing to say.
pub fn spectator_words(lang: Lang, watching: bool, count: u32) -> Option<String> {
    let counted = (count > 0).then(|| Phrase::SpectatorCount.fill(lang, &[&count.to_string()]));
    match (watching, counted) {
        (true, Some(counted)) => Some(format!(
            "{} \u{b7} {counted}",
            Phrase::YouAreWatching.text(lang)
        )),
        (true, None) => Some(Phrase::YouAreWatching.text(lang).to_string()),
        (false, counted) => counted,
    }
}

/// Keeps the line in step with the duel: spawned when there is something
/// to say, rewritten when it changes, gone when there is not.
pub fn sync_spectator_line(
    mut commands: Commands,
    duel: Res<Duel>,
    fonts: Res<UiFonts>,
    settings: Res<crate::settings::ClientSettings>,
    banner: Query<Entity, With<SpectatorBanner>>,
    mut line: Query<&mut Text, With<SpectatorLine>>,
    phase: Option<Res<State<crate::DuelPhase>>>,
) {
    let lang = Lang::of(&settings.lang);
    // A closed table says nothing: the duel keeps its last state until the
    // next one opens, and a line drawn from it stood over the lobby.
    let closed = phase.is_some_and(|p| *p.get() == crate::DuelPhase::Closed);
    // A replay names itself, where and when it was played and whose table
    // it draws (§7.2); it has no spectators to count.
    let words = match &duel.replay {
        _ if closed => None,
        Some(status) => Some(crate::replay::top_line(status, lang)),
        None => spectator_words(
            lang,
            duel.watching || (duel.stayed_after_loss && duel.ending().is_none()),
            duel.spectators,
        ),
    };
    match (words, line.single_mut()) {
        (Some(words), Ok(mut text)) => {
            if text.0 != words {
                text.0 = words;
            }
        }
        (Some(words), Err(_)) => {
            for entity in &banner {
                commands.entity(entity).try_despawn();
            }
            commands.spawn((
                SpectatorBanner,
                DetachedHud,
                Node {
                    position_type: PositionType::Absolute,
                    top: px(6),
                    width: percent(100),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                GlobalZIndex(5),
                Pickable::IGNORE,
                children![(
                    Node {
                        padding: UiRect::axes(px(10), px(3)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(999)),
                        ..default()
                    },
                    BackgroundColor(super::palette::DIALOG_LIT.with_alpha(0.88)),
                    BorderColor::all(super::palette::DIALOG_LINE),
                    Pickable::IGNORE,
                    children![(
                        SpectatorLine,
                        Text::new(words),
                        TextLayout::justify(Justify::Center),
                        tf(&fonts, 12.5),
                        TextColor(super::palette::DIALOG_INK),
                        Pickable::IGNORE,
                    )],
                )],
            ));
        }
        (None, Ok(_)) => {
            for entity in &banner {
                commands.entity(entity).try_despawn();
            }
        }
        (None, Err(_)) => {}
    }
}

/// A spectator's *Stop watching* closes the table; nothing is sent, since a
/// spectator has nothing to say to the game. A player's *Leave the table*
/// closes it the same way (report 33); the lobby tells the gateway on the way
/// back ([`Duel::departing`]).
pub fn leave_watching(mut duel: ResMut<Duel>, mut closes: MessageWriter<DuelCommand>) {
    if duel.leave_asked {
        duel.leave_asked = false;
        closes.write(DuelCommand::Close);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_says_who_watches_in_both_languages() {
        assert_eq!(spectator_words(Lang::En, false, 0), None);
        assert_eq!(
            spectator_words(Lang::De, false, 3).as_deref(),
            Some("3 Zuschauer")
        );
        assert_eq!(
            spectator_words(Lang::En, true, 2).as_deref(),
            Some("You are watching \u{b7} 2 watching")
        );
        assert_eq!(
            spectator_words(Lang::De, true, 0).as_deref(),
            Some("Du schaust zu")
        );
    }
}
