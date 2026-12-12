//! Compact, owner-only deck rating strip for the selected shelf deck.
use super::{
    Action, Kit, Lang, League, Live, LobbyState, Phrase, Press, Weight, api, controls, league_name,
    orders, parts, queue, rank_name, tokens,
};
use crate::ambience::{ClickPulse, Feel, FeelBorder};
use crate::hud::{glyph, icon_tf, tf, tf_bold};
use crate::lobby::hint::HoverHint;
use crate::shellkit::{Role, px_fixed};
use api::{DeckPreview, PreviewSource};
use bevy::prelude::*;

#[derive(PartialEq, Eq)]
pub(super) struct Look {
    result: Option<DeckPreview>,
    busy: bool,
    failed: bool,
}

pub(super) fn look(state: &LobbyState) -> Look {
    let version = queue::selected(state).map(|(id, _)| (queue::effective_format(state), id));
    let result = state
        .ranked_net
        .preview
        .as_ref()
        .filter(|(format, id, _)| Some((*format, *id)) == version)
        .map(|(_, _, result)| result)
        .copied();
    Look {
        result,
        busy: state.ranked_net.preview_busy,
        failed: state.ranked_net.preview_error.is_some(),
    }
}

#[allow(clippy::too_many_lines)]
pub(super) fn draw(commands: &mut Commands, parent: Entity, kit: Kit, look: &Look) {
    let lang = kit.lang();
    if let Some(result) = &look.result {
        let strip = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(8.0),
                    padding: UiRect::axes(kit.m.px(9.0), kit.m.px(5.5)),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(8.0)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(tokens::CONTROL.with_alpha(0.42)),
                BorderColor::all(tokens::BORDER.with_alpha(0.55)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(parent).add_child(strip);

        if let Some(art) = crate::rank_art::RankArt::badge(
            league_name(result.rank.league, Lang::En),
            result.rank.division,
            true,
            None,
        ) {
            let icon = commands
                .spawn((
                    Node {
                        width: kit.m.px(28.0),
                        height: kit.m.px(28.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    art,
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(strip).add_child(icon);
        }

        let info = commands
            .spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: px_fixed(0.0),
                    min_width: px_fixed(0.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px_fixed(1.5),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let rank = rank_name(result.rank, lang);
        let score = Phrase::RankedElo.fill(lang, &[&result.elo.to_string()]);
        let headline_text = if result.rank.league == League::Unranked {
            format!(
                "{rank} · {score}\n{}",
                Phrase::RankedPlacements.fill(lang, &[&result.placement_games.to_string()])
            )
        } else {
            format!("{rank} · {score}")
        };
        let headline = commands
            .spawn((
                Text::new(headline_text),
                tf_bold(kit.fonts, kit.m.small * 0.94),
                TextColor(tokens::ACCENT),
                Node {
                    max_width: percent(100),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let reason_text = match result.source {
            PreviewSource::New => Phrase::RankedPreviewNew.text(lang).to_string(),
            PreviewSource::Recorded => Phrase::RankedPreviewRecorded.text(lang).to_string(),
            PreviewSource::Inherited => Phrase::RankedPreviewInherited.fill(
                lang,
                &[
                    &result.changed_copies.to_string(),
                    &result.compared_copies.to_string(),
                    &result.edit_loss.to_string(),
                ],
            ),
        };
        let reason = commands
            .spawn((
                Text::new(reason_text),
                tf(kit.fonts, kit.m.small * 0.84),
                TextColor(if look.failed {
                    tokens::DANGER
                } else {
                    tokens::MUTED
                }),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(info).add_children(&[headline, reason]);
        commands.entity(strip).add_child(info);

        // Compact icon-only refresh button right inside the deck rating strip.
        let rest_bg = tokens::CONTROL.with_alpha(0.55);
        let rest_rim = tokens::BORDER.with_alpha(0.65);
        let refresh = commands
            .spawn((
                Role::Button,
                Node {
                    width: kit.m.px(26.0),
                    height: kit.m.px(26.0),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(6.0)),
                    ..default()
                },
                BackgroundColor(rest_bg),
                BorderColor::all(rest_rim),
                HoverHint(
                    if look.busy {
                        Phrase::ChallengeLoading
                    } else {
                        Phrase::RankedPreviewRefresh
                    }
                    .text(lang)
                    .to_owned(),
                ),
                Press::Ranked(Action::Preview),
            ))
            .with_child((
                Text::new(glyph::REFRESH.to_string()),
                icon_tf(kit.fonts, kit.m.small * 0.86),
                TextColor(if look.busy {
                    tokens::DISABLED
                } else {
                    tokens::INK
                }),
                Pickable::IGNORE,
            ))
            .id();
        if look.busy {
            commands.entity(refresh).insert(controls::Disabled);
        } else {
            commands.entity(refresh).insert((
                Feel::tinting_to(rest_bg, tokens::ACCENT.with_alpha(0.20)),
                FeelBorder {
                    rest: rest_rim,
                    hot: tokens::ACCENT.with_alpha(0.85),
                    press: tokens::ACCENT.with_alpha(0.55),
                },
                ClickPulse::secondary(),
            ));
            orders::stop(commands, refresh, &super::ORDER, "preview");
        }
        commands.entity(strip).add_child(refresh);
        return;
    }

    // Compact unpreviewed strip: disclosure accessible via info tooltip + Preview button.
    let strip = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(7.0),
                padding: UiRect::axes(kit.m.px(9.0), kit.m.px(4.5)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(8.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.32)),
            BorderColor::all(if look.failed {
                tokens::DANGER.with_alpha(0.50)
            } else {
                tokens::BORDER.with_alpha(0.45)
            }),
            HoverHint(Phrase::RankedPreviewDisclosure.text(lang).to_owned()),
            Pickable::default(),
        ))
        .id();
    commands.entity(parent).add_child(strip);

    let info_mark = commands
        .spawn((
            Text::new(glyph::INFO.to_string()),
            icon_tf(kit.fonts, kit.m.small * 0.86),
            TextColor(if look.failed {
                tokens::DANGER
            } else {
                tokens::MUTED
            }),
            Pickable::IGNORE,
        ))
        .id();
    let caption = commands
        .spawn((
            Text::new(if look.failed {
                Phrase::RankedPreviewFailed.text(lang)
            } else if lang == Lang::De {
                "Deck-Wertung"
            } else {
                "Deck rating"
            }),
            tf(kit.fonts, kit.m.small * 0.88),
            TextColor(if look.failed {
                tokens::DANGER
            } else {
                tokens::MUTED
            }),
            Node {
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let live = if look.busy {
        Live::No(Phrase::ChallengeLoading.text(lang))
    } else {
        Live::Yes
    };
    let title = if look.busy {
        Phrase::ChallengeLoading
    } else {
        Phrase::RankedPreview
    };
    let button = controls::button_compact(
        commands,
        kit,
        None,
        title.text(lang),
        Weight::Ghost,
        live,
        Press::Ranked(Action::Preview),
    );
    if !look.busy {
        orders::stop(commands, button, &super::ORDER, "preview");
    }
    let _ = parts::grow;
    commands
        .entity(strip)
        .add_children(&[info_mark, caption, button]);
}
