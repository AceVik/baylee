//! A deck's border and medal always come from the same confirmed division.
use super::{DeckSummary, Kit, Lang, LobbyState};
use crate::rank_art::{RankArt, table::SeatFrame};
use bevy::prelude::*;

#[derive(Clone, Debug)]
pub(crate) struct LeagueMark {
    pub(crate) label: String,
    pub(crate) ink: Color,
    art: RankArt,
}

impl LeagueMark {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn recorded(state: &LobbyState, deck: &DeckSummary, lang: Lang) -> Option<Self> {
        Self::from_preview(crate::lobby::ranked::recorded_deck(state, deck)?, lang)
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn recorded(_: &LobbyState, _: &DeckSummary, _: Lang) -> Option<Self> {
        None
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn from_preview(
        value: baylee_account::ranked::DeckPreview,
        lang: Lang,
    ) -> Option<Self> {
        use baylee_account::ranked::{League, PreviewSource, Track};
        if value.source != PreviewSource::Recorded || value.rank.league == League::Unranked {
            return None;
        }
        let art = crate::lobby::ranked_profile::badge(value.rank, Track::Deck)?;
        Some(Self {
            label: Self::rating(value, lang),
            ink: art.label_ink(),
            art,
        })
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn rating(value: baylee_account::ranked::DeckPreview, lang: Lang) -> String {
        let rank = crate::lobby::ranked::rank_name(value.rank, lang);
        let score = super::Phrase::RankedElo.fill(lang, &[&value.elo.to_string()]);
        format!("{rank} · {score}")
    }

    pub(crate) fn frame(&self, commands: &mut Commands, card: Entity) {
        commands
            .entity(card)
            .insert(SeatFrame::deck(Some(self.art)));
    }

    pub(crate) fn medal(&self, commands: &mut Commands, kit: Kit, size: f32) -> Entity {
        commands
            .spawn((
                Node {
                    width: kit.m.px(size),
                    height: kit.m.px(size),
                    flex_shrink: 0.0,
                    ..default()
                },
                self.art,
                Pickable::IGNORE,
            ))
            .id()
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::lobby::deck_picker::choice_card;
    use crate::shellkit::{InputClass, ShellMetrics, TextSize, Viewport};
    use baylee_account::ranked::{DeckPreview, Format, League, PreviewSource, Rank};

    fn recorded() -> DeckPreview {
        DeckPreview {
            format: Format::Commander,
            source: PreviewSource::Recorded,
            elo: 2101,
            edit_loss: 0,
            changed_copies: 0,
            compared_copies: 100,
            placement_games: 10,
            rank: Rank {
                league: League::Diamond,
                division: Some(1),
                champion_place: None,
            },
        }
    }

    #[test]
    fn even_a_recorded_score_needs_a_placement_to_wear_a_medal() {
        let mut preview = recorded();
        preview.rank.league = League::Unranked;
        preview.rank.division = None;
        assert!(LeagueMark::from_preview(preview, Lang::De).is_none());
    }

    #[test]
    fn a_five_colour_choice_keeps_its_name_and_its_division_inside_the_tile() {
        let desktop = Viewport::desktop(1440., 900.);
        let touch = Viewport {
            input: InputClass::Touch,
            ..Viewport::desktop(390., 844.)
        };
        for (viewport, step, width) in [
            (desktop, TextSize::M, 453.),
            (desktop, TextSize::Xl, 568.),
            (touch, TextSize::M, 338.),
        ] {
            let (mut app, fonts) = crate::face::testing::layout_app();
            let kit = Kit {
                fonts: &fonts,
                m: ShellMetrics::of(viewport, step),
                language: Lang::De,
            };
            let mut commands = app.world_mut().commands();
            let deck = DeckSummary {
                name: "Solstice".into(),
                format: "commander".into(),
                identity: "WUBRG".into(),
                commanders: vec!["General Tazri".into()],
                copies: 100,
                ..default()
            };
            let mark = LeagueMark::from_preview(recorded(), kit.lang()).unwrap();
            let label = mark.label.clone();
            let art = mark.art;
            let tile = choice_card(&mut commands, kit, &deck, Some(mark), true, ());
            commands
                .spawn(Node {
                    width: px(width),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .add_child(tile);
            app.world_mut().flush();
            for _ in 0..4 {
                app.update();
            }
            let world = app.world_mut();
            assert!(world.get::<SeatFrame>(tile) == Some(&SeatFrame::deck(Some(art))));
            let (medal, badge) = world.query::<(Entity, &RankArt)>().single(world).unwrap();
            assert_eq!(art, *badge);
            let area = |world: &World, id| {
                Rect::from_center_size(
                    world
                        .get::<bevy::ui::UiGlobalTransform>(id)
                        .unwrap()
                        .translation,
                    world.get::<ComputedNode>(id).unwrap().size(),
                )
            };
            let card = area(world, tile);
            let icon = area(world, medal);
            assert!(card.contains(icon.min) && card.contains(icon.max));
            for expected in [deck.name, label] {
                let id = world
                    .query::<(Entity, &Text)>()
                    .iter(world)
                    .find_map(|(id, text)| (text.0 == expected).then_some(id))
                    .unwrap_or_else(|| panic!("missing {expected}"));
                let node = area(world, id);
                assert!(
                    node.width() > 0.
                        && card.contains(node.min)
                        && card.contains(node.max)
                        && node.intersect(icon).is_empty(),
                    "{width}: {expected} {node:?}, {card:?}, {icon:?}"
                );
            }
        }
    }
}
