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
    /// A complete, symmetric panel without an adjoining deck tile.
    Card(RankArt),
    /// The deck on a player card uses the same slow sweep as the outer frame.
    Cover(Option<RankArt>),
    /// Decks without a confirmed rating use an uncoloured card mount.
    Deck(Option<RankArt>),
}

impl SeatFrame {
    /// The badge and the rectangular frame share a single paint per deck rank.
    #[must_use]
    pub fn deck(art: Option<RankArt>) -> Self {
        Self::Deck(art.filter(|art| art.is_placed()).map(|mut art| {
            art.surface = super::super::Surface::DeckFrame;
            art
        }))
    }
}

/// Space above the player name or below the deck record reserved for a
/// division clasp. The fixed lineup layout supplies it once, before reveal.
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
#[component(immutable)]
pub struct LineupTrim(u8);

impl LineupTrim {
    /// Round down to a whole percent. This bounds the material cache and
    /// keeps the clasp clear of the text at every physical pixel scale.
    #[must_use]
    pub fn within(clearance: f32, height: f32) -> Self {
        Self((clearance * 100. / height.max(1.)).clamp(0., 16.) as u8)
    }
}

fn design(frame: SeatFrame, still: bool, lineup: LineupTrim) -> Option<PaletteParams> {
    let (art, mode) = match frame {
        SeatFrame::Card(art) => (Some(art), 1.),
        SeatFrame::Player(art) => (art, 2.),
        SeatFrame::Deck(art) | SeatFrame::Cover(art) => (art, 3.),
    };
    let mut trim = trim(art);
    if matches!(frame, SeatFrame::Card(_) | SeatFrame::Cover(_)) {
        trim.y = if !still && art.is_some_and(|a| a.tier >= 5) {
            trim.y.max(8.)
        } else {
            0.
        };
    }
    if trim.x == 0. && matches!(frame, SeatFrame::Player(_)) {
        return None;
    }
    let (metal, gem) = art.map_or(([115, 145, 161], [149, 179, 187]), RankArt::colours);
    let clearance = if trim.x > 0. {
        f32::from(lineup.0) * 0.01
    } else {
        0.
    };
    Some(PaletteParams {
        trim,
        metal: super::super::linear(metal),
        gem: super::super::linear(gem),
        signals: Vec4::new(clearance, 0., f32::from(!still), mode),
        interaction: Vec4::ZERO,
    })
}

/// Isolate the card sheen in frame-time samples with all other ambient motion held.
#[cfg(feature = "dev-control")]
#[derive(Component)]
pub struct SampleGlint(pub bool);

type Materials = HashMap<(SeatFrame, bool, LineupTrim), Handle<PaletteMaterial>>;

pub(super) fn dress(
    mut commands: Commands,
    tiles: Query<(Entity, Ref<SeatFrame>, Option<&LineupTrim>)>,
    #[cfg(feature = "dev-control")] sample: Query<&SampleGlint>,
    (atlas, mut materials): (Res<Engravings>, ResMut<Assets<PaletteMaterial>>),
    mut cache: Local<Materials>,
    (prefs, quality): (Res<crate::prefs::Prefs>, Option<Res<crate::quality::InUse>>),
    mut previous: Local<Option<bool>>,
) {
    let still = crate::quality::ambient_still(prefs.all().reduce_motion, quality.as_deref());
    let changed = previous.replace(still) != Some(still);
    for (entity, frame, lineup) in &tiles {
        if !frame.is_changed() && !changed {
            continue;
        }
        #[cfg(feature = "dev-control")]
        let still = sample.get(entity).map_or(still, |pulse| !pulse.0);
        let lineup = lineup.copied().unwrap_or_default();
        let Some(params) = design(*frame, still, lineup) else {
            commands
                .entity(entity)
                .try_remove::<MaterialNode<PaletteMaterial>>();
            continue;
        };
        let paint = cache.entry((*frame, still, lineup)).or_insert_with(|| {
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
    fn only_gold_and_higher_card_frames_move_and_never_faster_than_eight_seconds() {
        for tier in super::super::super::catalog::STYLES.iter().take(11) {
            let art = RankArt::frame(tier.english, None, None).unwrap();
            for frame in [SeatFrame::Card(art), SeatFrame::Cover(Some(art))] {
                let period = |still| design(frame, still, LineupTrim::default()).unwrap().trim.y;
                assert!(period(true).abs() < f32::EPSILON);
                if art.tier >= 5 {
                    assert!(period(false) >= 8.);
                } else {
                    assert!(period(false).abs() < f32::EPSILON);
                }
            }
        }
    }

    #[test]
    fn only_a_published_league_receives_an_engraving() {
        for art in [None, RankArt::frame("unranked", None, None)] {
            let lineup = LineupTrim::within(12., 100.);
            assert!(design(SeatFrame::Player(art), false, lineup).is_none());
            let neutral = design(SeatFrame::deck(art), false, lineup).unwrap();
            assert_eq!(neutral.trim, Vec4::ZERO);
            assert!(neutral.signals.x.abs() < f32::EPSILON);
        }
    }

    #[test]
    fn the_lineup_clasp_stays_in_its_own_margin_and_leaves_the_room_unchanged() {
        let player = SeatFrame::Player(RankArt::frame("silver", Some(1), None));
        let deck = SeatFrame::deck(RankArt::deck_frame("gold", Some(3), None));
        for frame in [player, deck] {
            let room = design(frame, false, LineupTrim::default()).unwrap();
            assert!(room.signals.x.abs() < f32::EPSILON);
            for (clearance, height) in [(2., 47.), (7., 69.), (11., 89.), (17., 104.)] {
                let rail = LineupTrim::within(clearance, height);
                let p = design(frame, false, rail).unwrap();
                let still = design(frame, true, rail).unwrap();
                assert!(p.signals.x > 0. && p.signals.x * height <= clearance);
                assert_eq!(p.trim, room.trim);
                assert_eq!(p.metal, room.metal);
                assert_eq!(p.signals.xy(), still.signals.xy());
                assert!(p.signals.z > still.signals.z);
            }
        }
    }

    #[test]
    fn matching_lineup_rails_share_one_paint_and_leave_it_untouched_at_rest() {
        let mut app = App::new();
        app.init_resource::<crate::prefs::Prefs>()
            .init_resource::<Assets<PaletteMaterial>>()
            .insert_resource(Engravings(Handle::default()))
            .add_systems(PostUpdate, dress);
        let frame = SeatFrame::Player(RankArt::frame("silver", Some(1), None));
        let rail = LineupTrim::within(14., 96.);
        let room = app.world_mut().spawn(frame).id();
        let a = app.world_mut().spawn((frame, rail)).id();
        let b = app.world_mut().spawn((SeatFrame::Player(None), rail)).id();
        app.update();
        let handle = |app: &App, entity| {
            app.world()
                .get::<MaterialNode<PaletteMaterial>>(entity)
                .map(|h| h.0.id())
        };
        assert!(handle(&app, a).is_some());
        assert!(handle(&app, b).is_none());
        assert_ne!(handle(&app, room), handle(&app, a));
        app.world_mut().entity_mut(b).insert(frame);
        app.update();
        assert_eq!(handle(&app, a), handle(&app, b));
        let paints = |app: &App| {
            app.world()
                .resource_ref::<Assets<PaletteMaterial>>()
                .last_changed()
        };
        let before = paints(&app);
        app.update();
        assert_eq!(paints(&app), before);
    }

    #[test]
    fn higher_divisions_and_podium_finishes_earn_richer_engravings() {
        for league in ["gold", "champion"] {
            let mut last = 0.;
            for step in (1..=3).rev() {
                let frame =
                    SeatFrame::Player(RankArt::frame(league, Some(step), Some(u32::from(step))));
                let animated = design(frame, false, LineupTrim::default()).unwrap();
                let still = design(frame, true, LineupTrim::default()).unwrap();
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
        let silver = design(SeatFrame::deck(frame), false, LineupTrim::default()).unwrap();
        let early = design(
            SeatFrame::deck(RankArt::deck_frame("silver", Some(2), None)),
            false,
            LineupTrim::default(),
        )
        .unwrap();
        assert!(silver.trim.w > early.trim.w);
        assert_ne!(silver.trim.x, early.trim.x);
    }
}
