//! Owner-only deck rating strip. It never needs a reveal click.
use super::{
    Action, Kit, Lang, League, LobbyState, Phrase, Press, api, league_name, orders, parts, queue,
    rank_name, tokens,
};
use crate::hud::{glyph, icon_tf, tf, tf_bold};
use crate::lobby::hint::HoverHint;
use crate::rank_art::{RankArt, table::SeatFrame};
use crate::shellkit::px_fixed;
use api::{DeckPreview, PreviewSource};
use bevy::prelude::*;
use uuid::Uuid;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Look {
    pub(super) selected: Option<Uuid>,
    pub(super) result: Option<DeckPreview>,
    busy: bool,
    failed: bool,
}

pub(super) fn look(state: &LobbyState) -> Look {
    let selected = queue::selected(state).map(|(id, _)| id);
    let format = queue::effective_format(state);
    let busy = state.ranked_net.preview_busy;
    let failed = state.ranked_net.preview_error.is_some();
    // A retry can leave the old value in the worker until the next reply.
    let result = state
        .ranked_net
        .preview
        .filter(|(requested, id, result)| {
            !busy
                && !failed
                && Some(*id) == selected
                && *requested == format
                && result.format == format
        })
        .map(|(_, _, result)| result);
    Look {
        selected,
        result,
        busy,
        failed,
    }
}

impl Look {
    /// The worker checks the saved or frozen revision. Only a confirmed
    /// rating of that exact deck earns an engraving, never an estimate or
    /// the owner's standing.
    fn recorded_rank(self) -> Option<api::Rank> {
        let result = self.result?;
        (result.source == PreviewSource::Recorded && result.rank.league != League::Unranked)
            .then_some(result.rank)
    }

    pub(super) fn frame(self) -> SeatFrame {
        SeatFrame::deck(self.recorded_rank().and_then(|rank| {
            RankArt::deck_frame(
                league_name(rank.league, Lang::En),
                rank.division,
                rank.champion_place.map(u32::from),
            )
        }))
    }
}

fn rating(lang: Lang, look: Look) -> (String, String) {
    let Some(result) = look.result else {
        let title = Phrase::DeckPickerRating.text(lang);
        let detail = if look.failed {
            Phrase::RankedPreviewFailed
        } else if look.busy {
            Phrase::ChallengeLoading
        } else {
            Phrase::RankedPreviewDisclosure
        };
        return (format!("{title} · —"), detail.text(lang).to_owned());
    };
    let title = match result.source {
        PreviewSource::Recorded => Phrase::DeckPickerRating,
        PreviewSource::Inherited | PreviewSource::New => Phrase::PlateEstimated,
    }
    .text(lang);
    let rank = rank_name(result.rank, lang);
    let score = Phrase::RankedElo.fill(lang, &[&result.elo.to_string()]);
    let mut detail = match result.source {
        PreviewSource::New => Phrase::RankedPreviewNew.text(lang).to_owned(),
        PreviewSource::Recorded => Phrase::RankedPreviewRecorded.text(lang).to_owned(),
        PreviewSource::Inherited => Phrase::RankedPreviewInherited.fill(
            lang,
            &[
                &result.changed_copies.to_string(),
                &result.compared_copies.to_string(),
                &result.edit_loss.to_string(),
            ],
        ),
    };
    if result.rank.league == League::Unranked {
        let games = Phrase::RankedPlacements.fill(lang, &[&result.placement_games.to_string()]);
        detail = format!("{games} · {detail}");
    }
    (format!("{title} · {score} · {rank}"), detail)
}

pub(super) fn draw(commands: &mut Commands, parent: Entity, kit: Kit, look: &Look) {
    let lang = kit.lang();
    let strip = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                padding: UiRect::axes(kit.m.px(9.0), kit.m.px(5.5)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(8.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.52)),
            BorderColor::all(tokens::BORDER.with_alpha(0.60)),
            look.frame(),
            HoverHint(Phrase::RankedPreviewDisclosure.text(lang).to_owned()),
            Pickable::default(),
        ))
        .id();
    commands.entity(parent).add_child(strip);
    seal(commands, strip, kit, *look);
    let (headline, detail) = rating(lang, *look);
    let words = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(2.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(headline),
            tf_bold(kit.fonts, kit.m.small),
            TextColor(tokens::ACCENT),
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(detail),
            tf(kit.fonts, kit.m.small * 0.90),
            TextColor(if look.failed {
                tokens::DANGER
            } else {
                tokens::MUTED
            }),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(strip).add_child(words);
    if look.busy {
        // Keep the text column and its wrapping stable across refreshes.
        commands.entity(strip).with_child((
            Node {
                width: px_fixed(kit.m.hit),
                height: px_fixed(kit.m.hit),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ));
    } else {
        let refresh = parts::icon_button(
            commands,
            kit,
            glyph::REFRESH,
            Press::Ranked(Action::Preview),
        );
        commands.entity(refresh).insert(HoverHint(
            Phrase::RankedPreviewRefresh.text(lang).to_owned(),
        ));
        orders::stop(commands, refresh, &super::ORDER, "preview");
        commands.entity(strip).add_child(refresh);
    }
}

/// Keep the same space for a pending or estimated rating without showing
/// an earned medal until the exact deck version is confirmed.
fn seal(commands: &mut Commands, strip: Entity, kit: Kit, look: Look) {
    let seal = commands
        .spawn((
            Node {
                width: kit.m.px(34.0),
                height: kit.m.px(34.0),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(strip).add_child(seal);
    if let Some(rank) = look.recorded_rank()
        && let Some(art) = RankArt::badge(
            league_name(rank.league, Lang::En),
            rank.division,
            true,
            None,
        )
    {
        commands.entity(seal).insert(art);
    } else {
        commands.entity(seal).with_child((
            Text::new(glyph::LIBRARY.to_string()),
            icon_tf(kit.fonts, kit.m.text),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::lobby::{DeckSummary, LobbyEvent};

    #[test]
    fn only_a_recorded_rating_of_the_selected_id_and_format_engraves_the_deck() {
        let mut state = LobbyState::from_settings(default());
        let format = api::Format::Highlander;
        let [one, two] = std::array::from_fn(|_| Uuid::now_v7());
        let decks = [one, two].map(|id| DeckSummary {
            id: id.to_string(),
            name: "Twin".into(),
            format: format.as_str().into(),
            ..default()
        });
        state.lobby.apply(LobbyEvent::Decks(decks.into()));
        state.ranked.queue_format = format;
        state.ranked.deck_id = Some(one);
        let recorded = DeckPreview {
            format,
            source: PreviewSource::Recorded,
            elo: 1463,
            edit_loss: 0,
            rank: api::Rank {
                league: League::Gold,
                division: Some(2),
                champion_place: None,
            },
            placement_games: 10,
            changed_copies: 0,
            compared_copies: 0,
        };
        let neutral = SeatFrame::deck(None);
        assert!(look(&state).frame() == neutral);
        for source in [PreviewSource::New, PreviewSource::Inherited] {
            state.ranked_net.preview = Some((format, one, DeckPreview { source, ..recorded }));
            let estimate = look(&state);
            assert!(estimate.frame() == neutral);
            assert!(
                rating(Lang::De, estimate)
                    .0
                    .contains(Phrase::PlateEstimated.text(Lang::De))
            );
        }
        state.ranked_net.preview = Some((format, one, recorded));
        assert!(
            look(&state).frame() == SeatFrame::deck(RankArt::deck_frame("gold", Some(2), None))
        );
        state.ranked_net.preview_busy = true;
        assert!(look(&state).frame() == neutral);
        state.ranked_net.preview_busy = false;
        state.ranked_net.preview_error = Some(baylee_account::Error::Conflict);
        assert!(look(&state).frame() == neutral);
        state.ranked_net.preview_error = None;
        state.ranked.deck_id = Some(two);
        assert!(look(&state).frame() == neutral);
        state.ranked_net.preview = Some((
            format,
            two,
            DeckPreview {
                format: api::Format::Commander,
                ..recorded
            },
        ));
        assert!(look(&state).frame() == neutral);
    }
}
