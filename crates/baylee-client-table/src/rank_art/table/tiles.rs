//! Profile-driven frames on room tiles and the travelling player plates.
//! A material belongs to the design, never to the account or seat.
use super::{Engravings, PaletteMaterial, PaletteParams, RankArt, trim};
use bevy::prelude::*;
use std::collections::HashMap;

/// Framing for player tiles and the separate selected deck underneath.
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SeatFrame {
    /// An absent or unplaced profile leaves the normal team rim alone.
    Player(Option<RankArt>),
    /// Decks without a confirmed rating use an uncoloured card mount.
    Deck(Option<RankArt>),
}

impl SeatFrame {
    /// The badge and the rectangular frame share a single paint per deck rank.
    #[must_use]
    pub fn deck(art: Option<RankArt>) -> Self {
        Self::Deck(
            art.filter(|art| art.tier < super::super::catalog::UNRANKED)
                .map(|mut art| {
                    art.surface = super::super::Surface::DeckFrame;
                    art
                }),
        )
    }
}

fn design(frame: SeatFrame, still: bool) -> Option<PaletteParams> {
    let (art, mode) = match frame {
        SeatFrame::Player(art) => (art, 2.),
        SeatFrame::Deck(art) => (art, 3.),
    };
    let trim = trim(art);
    if trim.x == 0. && matches!(frame, SeatFrame::Player(_)) {
        return None;
    }
    let (metal, gem) = art.map_or(([115, 145, 161], [149, 179, 187]), RankArt::colours);
    Some(PaletteParams {
        trim,
        metal: super::super::linear(metal),
        signals: Vec4::new(0., 0., f32::from(!still), mode),
        interaction: super::super::linear(gem),
    })
}

type Materials = HashMap<(SeatFrame, bool), Handle<PaletteMaterial>>;

pub(super) fn dress(
    mut commands: Commands,
    tiles: Query<(Entity, Ref<SeatFrame>)>,
    atlas: Res<Engravings>,
    mut materials: ResMut<Assets<PaletteMaterial>>,
    mut cache: Local<Materials>,
    prefs: Res<crate::prefs::Prefs>,
    mut previous: Local<Option<bool>>,
) {
    let still = prefs.all().reduce_motion;
    let changed = previous.replace(still) != Some(still);
    for (entity, frame) in &tiles {
        if !frame.is_changed() && !changed {
            continue;
        }
        let Some(params) = design(*frame, still) else {
            commands
                .entity(entity)
                .try_remove::<MaterialNode<PaletteMaterial>>();
            continue;
        };
        let paint = cache.entry((*frame, still)).or_insert_with(|| {
            materials.add(PaletteMaterial {
                params,
                engraving: atlas.0.clone(),
            })
        });
        commands
            .entity(entity)
            .try_insert(MaterialNode(paint.clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_published_league_receives_an_engraving() {
        for art in [None, RankArt::frame("unranked", None, None)] {
            assert!(design(SeatFrame::Player(art), false).is_none());
            let neutral = design(SeatFrame::deck(art), false).unwrap();
            assert_eq!(neutral.trim, Vec4::ZERO);
        }
    }

    #[test]
    fn higher_divisions_and_podium_finishes_earn_richer_engravings() {
        for league in ["gold", "champion"] {
            let mut last = 0.;
            for step in (1..=3).rev() {
                let frame =
                    SeatFrame::Player(RankArt::frame(league, Some(step), Some(u32::from(step))));
                let animated = design(frame, false).unwrap();
                let still = design(frame, true).unwrap();
                assert!(animated.trim.w > last);
                assert_eq!(animated.trim, still.trim);
                assert!(animated.signals.z > still.signals.z);
                last = animated.trim.w;
            }
        }
    }

    #[test]
    fn the_deck_badge_and_deck_frame_share_the_same_material_and_division() {
        let badge = RankArt::badge("silver", Some(1), true, None);
        let frame = RankArt::deck_frame("silver", Some(1), None);
        assert!(SeatFrame::deck(badge) == SeatFrame::deck(frame));
        let silver = design(SeatFrame::deck(frame), false).unwrap();
        let early = design(
            SeatFrame::deck(RankArt::deck_frame("silver", Some(2), None)),
            false,
        )
        .unwrap();
        assert!(silver.trim.w > early.trim.w);
        assert_ne!(silver.trim.x, early.trim.x);
    }
}
