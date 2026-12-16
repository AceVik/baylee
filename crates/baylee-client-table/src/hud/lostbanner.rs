//! The banner over the table while another player's connection is lost:
//! "Mia lost the connection – waiting 2:41", ticking down, then "The house
//! AI plays for Mia", gone when she is back (`docs/protocol.md`
//! §"Leaving, and losing the connection"). What it says is
//! `baylee_client_core::lostbanner`'s; this file only stands it on screen.
//!
//! **Built once, written once a second.** One pill per duel, hidden by
//! `Display`; [`tick_lost_banner`] counts [`Duel::lost_seats`] down every
//! frame past change detection and writes the `Text` only when the
//! [`Banner`] value (the case and the shown second) or the language
//! changes. No tree is rebuilt on a tick.
//!
//! **Where it stands.** A duel's at the top of the table; at a ring beside
//! the players' strip on the shelf's edge, where it lies on no seat's place
//! ([`Stands::at`] says why, [`place_lost_banner`] stands it there).

use super::{UiFonts, palette, tf_bold};
use crate::Duel;
use crate::settings::ClientSettings;
use baylee_client_core::Lang;
use baylee_client_core::lostbanner::Banner;
use bevy::prelude::*;

/// The text's size.
const TEXT_PT: f32 = 15.0;
/// The pill's height.
const PILL_H: f32 = 34.0;

/// The banner's full-width row at the top of the table.
#[derive(Component)]
pub struct LostBannerRoot;

/// The pill inside it, shown while there is something to say.
#[derive(Component)]
pub struct LostBannerPill;

/// The pill's sentence.
#[derive(Component)]
pub struct LostBannerText;

/// Builds the banner once a duel has a view; it lives as long as the duel's
/// stage.
pub fn spawn_lost_banner(
    mut commands: Commands,
    duel: Res<Duel>,
    roots: Query<(), With<LostBannerRoot>>,
    fonts: Res<UiFonts>,
) {
    if duel.view.is_none() || !roots.is_empty() {
        return;
    }
    commands.spawn((
        LostBannerRoot,
        crate::table::DuelStage,
        Node {
            position_type: PositionType::Absolute,
            top: px(14),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Pickable::IGNORE,
        // Over the felt and the plates, under everything summoned over the
        // table (the seat bars' `GlobalZIndex(-1)` and its reason).
        GlobalZIndex(-1),
        children![(
            LostBannerPill,
            Node {
                display: Display::None,
                height: px(PILL_H),
                padding: UiRect::horizontal(px(18)),
                align_items: AlignItems::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(PILL_H * 0.5)),
                ..default()
            },
            BackgroundColor(palette::PANEL),
            BorderColor::all(palette::ACTIVE.with_alpha(0.55)),
            palette::elevation_pill(),
            Pickable::IGNORE,
            children![(
                LostBannerText,
                Text::default(),
                tf_bold(&fonts, TEXT_PT),
                TextColor(palette::INK),
                Pickable::IGNORE,
            )],
        )],
    ));
}

/// Counts the lost seats down and writes the banner when what it says
/// changes: at most once a second while a wait runs, never while it rests.
pub fn tick_lost_banner(
    time: Res<Time>,
    mut duel: ResMut<Duel>,
    settings: Res<ClientSettings>,
    mut pill: Query<&mut Node, With<LostBannerPill>>,
    mut text: Query<&mut Text, With<LostBannerText>>,
    mut shown: Local<Option<(Option<Banner>, Lang)>>,
) {
    // Past change detection: a wait counting down is not the duel changing.
    if !duel.clock_paused() {
        duel.bypass_change_detection()
            .lost_seats
            .advance(time.delta_secs());
    }
    let me = duel.view.as_ref().map(|v| v.seat);
    let banner = me.and_then(|me| {
        if duel.ranked_clock_running.is_some() {
            duel.lost_seats.ranked_banner(me)
        } else {
            duel.lost_seats.banner(duel.display_statics(), me)
        }
    });
    let lang = Lang::of(&settings.lang);
    let (Ok(mut node), Ok(mut text)) = (pill.single_mut(), text.single_mut()) else {
        *shown = None;
        return;
    };
    if *shown == Some((banner, lang)) {
        return;
    }
    *shown = Some((banner, lang));
    if let Some(banner) = banner {
        text.0 = banner.line(lang, duel.display_statics());
        node.display = Display::Flex;
    } else {
        text.0.clear();
        node.display = Display::None;
    }
}

/// Between the players' strip and the banner standing beside it.
const BESIDE_AIR: f32 = 6.0;

/// Where the banner's row stands, as its root node's edges.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Stands {
    /// At the top of the table, centred: a duel's, as it always stood.
    Top,
    /// On the shelf's edge, right of the players' strip and as tall as it:
    /// `left` from the window's left edge, its foot `bottom` over the
    /// window's, at most `wide`.
    Beside { left: f32, bottom: f32, wide: f32 },
}

impl Stands {
    /// Where the banner stands at a table of `seats` in a `window` (UI
    /// units) whose players' strip is laid out at `strip`.
    ///
    /// At the top it lay on the far boards wherever the ring's depth
    /// binds: at three and four seats on every desktop window, and at five
    /// on 1920 × 1080 (report 01a27b892711, 15.12.2026: "Die Haus-KI spielt
    /// für …" over two far boards). Keeping the ring below it costs 7 to 12 %
    /// of every board's size there; the shelf's edge right of the strip
    /// costs nothing, because the camera already keeps every seat's place
    /// above the strip's band at a ring (`camera::reaches_the_strips`,
    /// `camera::space::TableSpace`), and it stands beside the roster that
    /// names the same seat. A duel keeps the top: its strip's band is not
    /// kept clear of the table.
    #[must_use]
    pub(super) fn at(seats: usize, window: Vec2, strip: Option<Rect>) -> Self {
        let Some(strip) = strip.filter(|s| seats >= 3 && s.width() > 0.0 && s.height() > 0.0)
        else {
            return Self::Top;
        };
        let left = strip.max.x + BESIDE_AIR;
        Self::Beside {
            left,
            bottom: (window.y - strip.max.y) + ((strip.height() - PILL_H) / 2.0).max(0.0),
            wide: (window.x - super::EDGE - left).max(0.0),
        }
    }

    /// The banner's root `node`, standing here.
    pub(super) fn apply(self, node: &mut Node) {
        let (top, bottom, left, width, max_width, justify) = match self {
            Self::Top => (
                px(14),
                Val::Auto,
                px(0),
                percent(100),
                Val::Auto,
                JustifyContent::Center,
            ),
            Self::Beside { left, bottom, wide } => (
                Val::Auto,
                px(bottom),
                px(left),
                Val::Auto,
                px(wide),
                JustifyContent::FlexStart,
            ),
        };
        node.top = top;
        node.bottom = bottom;
        node.left = left;
        node.width = width;
        node.max_width = max_width;
        node.justify_content = justify;
    }
}

/// Stands the banner where [`Stands::at`] says: at a ring beside the
/// players' strip, in a duel at the top. Read every frame from the strip as
/// bevy laid it out, written only when it moves.
pub fn place_lost_banner(
    duel: Res<Duel>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    strips: super::stack::StripQuery,
    mut roots: Query<&mut Node, With<LostBannerRoot>>,
) {
    let Ok(mut node) = roots.single_mut() else {
        return;
    };
    let seats = duel.view.as_ref().map_or(0, |v| v.seats.len());
    let stands = windows.single().map_or(Stands::Top, |w| {
        let window = super::scale::space(w, ui.as_deref());
        Stands::at(seats, window, super::ledge::players::laid_out(&strips))
    });
    // Written only when it moves: a changed `Node` lays the interface out
    // again.
    let mut want = node.clone();
    stands.apply(&mut want);
    if *node != want {
        *node = want;
    }
}

/// The banner's pill, as `shown_pill` reads it.
pub type BannerPills<'w, 's> = Query<
    'w,
    's,
    (&'static ComputedNode, &'static bevy::ui::UiGlobalTransform),
    With<LostBannerPill>,
>;

/// The banner's pill as bevy laid it out, while it is shown: what the
/// drawer keeps clear of beside the strip (`drawer::place`).
pub(super) fn shown_pill(pills: &BannerPills) -> Option<Rect> {
    pills
        .iter()
        // A hidden pill (`Display::None`) is laid out at no size.
        .filter(|(computed, _)| computed.size().x > 0.0)
        .map(|(computed, place)| {
            let scale = computed.inverse_scale_factor;
            Rect::from_center_size(place.translation * scale, computed.size() * scale)
        })
        .next()
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::ids::PlayerId;

    /// Counts frames on which the banner's `Text` was written.
    #[derive(Resource, Default)]
    struct Writes(usize);

    fn count(texts: Query<(), (Changed<Text>, With<LostBannerText>)>, mut writes: ResMut<Writes>) {
        writes.0 += texts.iter().count();
    }

    /// A duel keeps the banner at the top; at a ring it stands beside the
    /// players' strip, on the same edge and inside its band (which the
    /// camera keeps clear of every seat's place at a ring), and ends on the
    /// window.
    #[test]
    fn a_ring_stands_the_banner_beside_the_strip_and_a_duel_at_the_top() {
        for window in [Vec2::new(1280.0, 720.0), Vec2::new(1920.0, 1080.0)] {
            // The strip as five seats leave it, measured live (16.12.2026).
            let foot = window.y - crate::hud::HAND_ZONE_H + 1.0;
            let strip = Rect::new(12.0, foot - 47.0, 889.0, foot);
            assert_eq!(Stands::at(2, window, Some(strip)), Stands::Top);
            assert_eq!(Stands::at(5, window, None), Stands::Top);
            let Stands::Beside { left, bottom, wide } = Stands::at(5, window, Some(strip)) else {
                panic!("a ring stands it beside the strip");
            };
            let pill = Rect::new(
                left,
                window.y - bottom - PILL_H,
                left + wide,
                window.y - bottom,
            );
            assert!(pill.min.x > strip.max.x, "{pill:?} on the chips {strip:?}");
            assert!(
                pill.max.x <= window.x - crate::hud::EDGE + 0.5,
                "{pill:?} off {window}"
            );
            assert!(
                pill.min.y >= strip.min.y - 0.5 && pill.max.y <= strip.max.y + 0.5,
                "{pill:?} out of the strip's band {strip:?}"
            );
        }
    }

    /// Placed every frame, written only when it moves: a table at rest
    /// writes the banner's root once and then never again.
    #[test]
    fn the_banner_s_place_is_written_once_at_rest() {
        #[derive(Resource, Default)]
        struct Moves(usize);
        fn count(
            roots: Query<(), (Changed<Node>, With<LostBannerRoot>)>,
            mut moves: ResMut<Moves>,
        ) {
            moves.0 += roots.iter().count();
        }
        let mut app = App::new();
        app.insert_resource(Duel {
            view: Some(baylee_client_core::test_support::ViewBuilder::new(5).build()),
            ..Duel::default()
        })
        .init_resource::<Moves>()
        .add_systems(Update, (place_lost_banner, count).chain());
        let mut window = Window::default();
        window.resolution.set(1280.0, 720.0);
        app.world_mut().spawn(window);
        app.world_mut().spawn((
            crate::hud::PlayersStrip,
            ComputedNode {
                size: Vec2::new(877.0, 47.0),
                inverse_scale_factor: 1.0,
                ..default()
            },
            bevy::ui::UiGlobalTransform::from_xy(12.0 + 877.0 / 2.0, 497.0),
            InheritedVisibility::VISIBLE,
        ));
        app.world_mut()
            .spawn((LostBannerRoot, Node::default()))
            .insert(Node {
                position_type: PositionType::Absolute,
                top: px(14),
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            });
        app.update();
        let placed = app
            .world_mut()
            .query_filtered::<&Node, With<LostBannerRoot>>()
            .single(app.world())
            .expect("one root")
            .left;
        assert_eq!(placed, px(889.0 + BESIDE_AIR), "beside the strip");
        let moved = app.world().resource::<Moves>().0;
        app.update();
        app.update();
        assert_eq!(
            app.world().resource::<Moves>().0,
            moved,
            "rewritten at rest"
        );
    }

    /// The pill ticks once a second — a frame inside a second writes
    /// nothing — turns to the house once the wait is out, and goes away
    /// when the player is back.
    #[test]
    fn the_banner_is_written_once_a_second_and_goes_when_they_are_back() {
        let mut app = App::new();
        let mut statics = baylee_client_core::test_support::statics(0);
        statics.seats.push(baylee_view::SeatIdentity {
            player: PlayerId::new(1),
            display_name: "Mia".to_owned(),
            is_ai: false,
            away: false,
            team: None,
            guest: false,
        });
        let mut duel = Duel {
            statics: Some(statics),
            view: Some(baylee_client_core::test_support::ViewBuilder::new(2).build()),
            ..Duel::default()
        };
        duel.lost_seats.sync(&[baylee_view::LostSeat {
            seat: PlayerId::new(1),
            remaining_ms: Some(3_000),
        }]);
        app.insert_resource(duel)
            .insert_resource(ClientSettings::default())
            .insert_resource(Time::<()>::default())
            .init_resource::<Writes>()
            .add_systems(Update, (tick_lost_banner, count).chain());
        app.world_mut().spawn((
            LostBannerPill,
            Node {
                display: Display::None,
                ..default()
            },
        ));
        app.world_mut().spawn((LostBannerText, Text::default()));
        let tick = |app: &mut App, secs: f32| {
            app.world_mut()
                .resource_mut::<Time<()>>()
                .advance_by(std::time::Duration::from_secs_f32(secs));
            app.update();
        };
        let said = |app: &mut App| {
            let world = app.world_mut();
            let text = world
                .query_filtered::<&Text, With<LostBannerText>>()
                .single(world)
                .expect("one text")
                .0
                .clone();
            let shown = world
                .query_filtered::<&Node, With<LostBannerPill>>()
                .single(world)
                .expect("one pill")
                .display;
            (text, shown)
        };
        tick(&mut app, 0.0);
        let (text, shown) = said(&mut app);
        assert!(text.contains("0:03"), "{text}");
        assert_eq!(shown, Display::Flex);
        let writes = app.world().resource::<Writes>().0;
        tick(&mut app, 0.4);
        tick(&mut app, 0.4);
        assert_eq!(
            app.world().resource::<Writes>().0,
            writes,
            "a second that did not turn was written"
        );
        tick(&mut app, 0.3);
        assert!(said(&mut app).0.contains("0:02"));
        tick(&mut app, 2.5);
        let (text, _) = said(&mut app);
        assert!(text.contains("Mia") && !text.contains("0:0"), "{text}");
        app.world_mut().resource_mut::<Duel>().lost_seats.sync(&[]);
        tick(&mut app, 0.0);
        assert_eq!(said(&mut app).1, Display::None, "back: gone");
    }
}
