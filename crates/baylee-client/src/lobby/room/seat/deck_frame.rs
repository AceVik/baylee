//! Mount the chosen deck independently of the person. The public best
//! deck in a profile does not identify a particular deck in the room.
use super::{Chair, Live, Phrase, Press, RoomPress, Weight, controls, parts, tokens};
use crate::lobby::ranked::{self, native};
use crate::rank_art::{RankArt, table::SeatFrame};
use baylee_account::ranked::{DeckPreview, League, PreviewSource};
use bevy::prelude::*;

#[derive(Component)]
struct Selection {
    game: String,
    seat: u32,
    name: String,
    format: String,
}

impl Selection {
    fn new(chair: Chair) -> Self {
        Self {
            game: chair.state.lobby.games()[chair.index].id.clone(),
            seat: chair.seat.seat,
            name: chair.seat.deck.clone(),
            format: chair.seat.format.clone(),
        }
    }
}

#[derive(Component)]
struct Readout {
    selection: Selection,
    detail: Detail,
}

#[derive(Clone, Copy)]
enum Detail {
    Picker,
    Caption { brief: bool },
}

impl Detail {
    fn line(
        self,
        value: Option<DeckPreview>,
        format: &str,
        lang: baylee_client_core::i18n::Lang,
    ) -> String {
        let Some(v) = value.filter(|v| matches!(self, Self::Picker) || badge(Some(*v)).is_some())
        else {
            return match self {
                Self::Picker => String::new(),
                Self::Caption { .. } => {
                    baylee_client_core::lobby::shelf::format_label(lang, format)
                }
            };
        };
        let rank = ranked::rank_name(v.rank, lang);
        if matches!(self, Self::Caption { brief: true }) {
            return rank;
        }
        let score = Phrase::RankedElo.fill(lang, &[&v.elo.to_string()]);
        if matches!(self, Self::Caption { .. }) {
            return format!("{rank} · {score}");
        }
        let label = if v.source == PreviewSource::Recorded {
            Phrase::PlateDeckRank
        } else {
            Phrase::PlateEstimated
        };
        format!("{} · {rank} · {score}", label.text(lang))
    }
}

/// Reuse the format line only when no warning or art credit occupies it.
/// The full format is always retained in the deck tooltip.
pub(super) fn caption(commands: &mut Commands, line: Entity, chair: Chair) {
    commands.entity(line).insert(Readout {
        selection: Selection::new(chair),
        detail: Detail::Caption {
            brief: chair.two_rows || chair.low,
        },
    });
}

#[derive(Component)]
struct Medal(Selection);

/// This socket sits after the deck name so that a late rank can never
/// move the thumbnail, the title's starting point or the picker arrow.
pub(super) fn medal(commands: &mut Commands, face: Entity, chair: Chair) {
    let size = chair.kit.m.px(if chair.compact { 28. } else { 34. });
    commands.entity(face).with_child((
        Medal(Selection::new(chair)),
        Node {
            width: size,
            height: size,
            display: Display::None,
            flex_shrink: 0.,
            ..default()
        },
        Pickable::IGNORE,
    ));
}

pub(in crate::lobby) fn install(app: &mut App) {
    app.add_systems(
        PostUpdate,
        refresh
            .before(crate::rank_art::Dress)
            .before(bevy::ui::UiSystems::Prepare),
    );
}

pub(super) fn attach(commands: &mut Commands, face: Entity, chair: Chair) {
    commands.entity(face).insert(SeatFrame::deck(None));
    if chair.seat.you && !chair.seat.guest {
        commands.entity(face).insert(Selection::new(chair));
    }
}

pub(super) fn ask(
    c: &mut Commands,
    parent: Entity,
    chair: Chair,
    walk: &mut impl FnMut(&mut Commands, Entity),
) {
    let Some(status) = native::room_rating_status(chair.state) else {
        return;
    };
    let kit = chair.kit;
    let lang = kit.lang();
    let row = parts::row(c, kit, true);
    let failed = status == Phrase::RankedPreviewFailed;
    let action = if failed {
        Phrase::RankedPreview
    } else {
        status
    };
    let button = controls::button(
        c,
        kit,
        action.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        Press::Room(RoomPress::PreviewSeat(chair.seat.seat)),
    );
    if status == Phrase::RankedBoardLoading {
        c.entity(button).insert(controls::Disabled);
    }
    walk(c, button);
    let score = parts::line(c, kit, "", kit.m.small, tokens::GOLD);
    c.entity(score).insert(Readout {
        selection: Selection::new(chair),
        detail: Detail::Picker,
    });
    c.entity(row).add_children(&[button, score]);
    let note = parts::line(
        c,
        kit,
        Phrase::RankedPreviewDisclosure.text(lang),
        kit.m.small,
        tokens::MUTED,
    );
    c.entity(parent).add_children(&[note, row]);
    if failed {
        let message = parts::line(c, kit, status.text(lang), kit.m.small, tokens::DANGER);
        c.entity(parent).add_child(message);
    }
}

fn badge(value: Option<DeckPreview>) -> Option<RankArt> {
    value
        .filter(|v| v.source == PreviewSource::Recorded && v.rank.league != League::Unranked)
        .and_then(|v| {
            RankArt::badge(
                ranked::league_name(v.rank.league, baylee_client_core::i18n::Lang::En),
                v.rank.division,
                true,
                v.rank.champion_place.map(u32::from),
            )
        })
}

fn frame(value: Option<DeckPreview>) -> SeatFrame {
    SeatFrame::deck(badge(value))
}

fn refresh(
    mut commands: Commands,
    state: Res<crate::lobby::LobbyState>,
    ratings: Res<native::RoomRating>,
    mut faces: Query<(Ref<Selection>, &mut SeatFrame)>,
    mut scores: Query<(
        Ref<Readout>,
        &mut Text,
        Option<&mut crate::buildui::ElideText>,
    )>,
    mut medals: Query<(Entity, Ref<Medal>, &mut Node)>,
) {
    let lang = state.lobby.lang();
    let find = |s: &Selection| {
        #[cfg(feature = "dev-control")]
        if let Some(value) = ranked::visual_fixture::room_deck(&state, &s.game, s.seat, &s.name) {
            return Some(value);
        }
        ratings.for_seat(&s.game, s.seat, &s.name, &s.format)
    };
    for (s, mut border) in &mut faces {
        if ratings.is_changed() || s.is_added() {
            border.set_if_neq(frame(find(&s)));
        }
    }
    for (entity, medal, mut node) in &mut medals {
        if ratings.is_changed() || medal.is_added() {
            if let Some(art) = badge(find(&medal.0)) {
                commands.entity(entity).insert(art);
                node.display = Display::Flex;
            } else {
                node.display = Display::None;
            }
        }
    }
    for (s, mut text, elide) in &mut scores {
        if !ratings.is_changed() && !s.is_added() {
            continue;
        }
        let line = s.detail.line(find(&s.selection), &s.selection.format, lang);
        if let Some(mut label) = elide {
            if label.full() == line {
                continue;
            }
            *label = crate::buildui::ElideText::new(&line);
        }
        text.set_if_neq(Text::new(line));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_account::ranked::{Format, Rank};
    #[test]
    fn only_a_recorded_deck_can_gain_a_division_mount() {
        let lang = baylee_client_core::i18n::Lang::De;
        let caption = Detail::Caption { brief: false };
        let compact = Detail::Caption { brief: true };
        let preview = DeckPreview {
            format: Format::Commander,
            elo: 1600,
            source: PreviewSource::Recorded,
            edit_loss: 0,
            changed_copies: 0,
            compared_copies: 99,
            placement_games: 10,
            rank: Rank {
                league: League::Gold,
                division: Some(3),
                champion_place: None,
            },
        };
        assert!(
            frame(Some(preview)) == SeatFrame::deck(RankArt::deck_frame("gold", Some(3), None))
        );
        assert_eq!(
            caption.line(Some(preview), "commander", lang),
            "Gold III · 1600 Elo"
        );
        assert_eq!(compact.line(Some(preview), "commander", lang), "Gold III");
        assert_eq!(caption.line(None, "commander", lang), "Commander");
        for source in [PreviewSource::Inherited, PreviewSource::New] {
            let estimate = Some(DeckPreview { source, ..preview });
            assert!(frame(estimate) == frame(None));
            assert_eq!(caption.line(estimate, "commander", lang), "Commander");
            assert!(
                Detail::Picker
                    .line(estimate, "commander", lang)
                    .contains("1600 Elo")
            );
        }
    }
}
