//! Owner-only deck rating strip. It never needs a reveal click.
use super::{
    Action, Kit, Lang, League, LobbyState, Phrase, Press, api, league_name, orders, parts, queue,
    rank_name, tokens,
};
use crate::hud::{glyph, tf, tf_bold};
use crate::lobby::hint::HoverHint;
use crate::shellkit::px_fixed;
use api::{DeckPreview, PreviewSource};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Look {
    pub(super) result: Option<DeckPreview>,
    busy: bool,
    failed: bool,
}

pub(super) fn look(state: &LobbyState) -> Look {
    let version = queue::selected(state).map(|(id, _)| (queue::effective_format(state), id));
    let result = state
        .ranked_net
        .preview
        .filter(|(format, id, _)| Some((*format, *id)) == version)
        .map(|(_, _, result)| result);
    Look {
        result,
        busy: state.ranked_net.preview_busy,
        failed: state.ranked_net.preview_error.is_some(),
    }
}

fn rating(lang: Lang, look: Look) -> (String, String) {
    let title = Phrase::DeckPickerRating.text(lang);
    let Some(result) = look.result else {
        let detail = if look.failed {
            Phrase::RankedPreviewFailed
        } else if look.busy {
            Phrase::ChallengeLoading
        } else {
            Phrase::RankedPreviewDisclosure
        };
        return (format!("{title} · —"), detail.text(lang).to_owned());
    };
    let rank = rank_name(result.rank, lang);
    let score = Phrase::RankedElo.fill(lang, &[&result.elo.to_string()]);
    let mut detail = if look.failed {
        Phrase::RankedPreviewFailed.text(lang).to_owned()
    } else {
        match result.source {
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
        }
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
            HoverHint(Phrase::RankedPreviewDisclosure.text(lang).to_owned()),
            Pickable::default(),
        ))
        .id();
    commands.entity(parent).add_child(strip);
    if let Some(result) = look.result
        && let Some(art) = crate::rank_art::RankArt::badge(
            league_name(result.rank.league, Lang::En),
            result.rank.division,
            true,
            None,
        )
    {
        commands.entity(strip).with_child((
            Node {
                width: kit.m.px(34.0),
                height: kit.m.px(34.0),
                flex_shrink: 0.0,
                ..default()
            },
            art,
            Pickable::IGNORE,
        ));
    }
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
    if !look.busy {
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
    } else {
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
    }
}
