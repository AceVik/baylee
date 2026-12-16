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

/// The narrowest room beside the players' strip the banner stands in: a
/// house chair's line or a lost connection's countdown, a long name with
/// its tag, on two lines at [`BESIDE_PT`]. Shorter than this, it stands at
/// the top, which at a ring is free there: the strip runs that far only
/// where the ring's width binds and its far boards stand well below the
/// top (`the_banner_lies_on_no_seat_and_no_chip`).
pub(super) const BESIDE_MIN: f32 = 300.0;

/// The text's size beside the strip: two lines of it in the strip's band.
const BESIDE_PT: f32 = 12.0;

/// The room the banner needs beside the strip in `lang`: the longer of a
/// lost connection's countdown and a house chair's line for a long name
/// and its tag, on two lines at [`BESIDE_PT`], and the pill's padding.
/// `hud::text_width` errs wide (0.58 of an em a letter, Alegreya Sans
/// sets about 0.5), which covers where the words break; the laid-out test
/// holds it (`the_banner_lies_on_no_seat_and_no_chip`).
#[must_use]
pub(in crate::hud) fn beside_need(lang: Lang) -> f32 {
    use baylee_client_core::i18n::Phrase;
    let long = "Abcdefghijklmn#ffff";
    let size = BESIDE_PT * super::UI_SCALE;
    let widest = [
        Phrase::LostWaiting.fill(lang, &[long, "2:41"]),
        Phrase::LostHousePlays.fill(lang, &[long]),
    ]
    .iter()
    .map(|said| super::text_width(said, size, true))
    .fold(0.0, f32::max);
    widest / 2.0 + 2.0 * 14.0 + 2.0
}

/// Where the banner's row stands, as its root node's edges.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Stands {
    /// At the top of the table, centred: a duel's, as it always stood.
    Top,
    /// On the shelf's edge, right of the players' strip, in its band:
    /// `left` from the window's left edge, the band's foot `bottom` over the
    /// window's and `tall` high, at most `wide`.
    Beside {
        left: f32,
        bottom: f32,
        tall: f32,
        wide: f32,
    },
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
    /// names the same seat. Where the strip leaves less than [`BESIDE_MIN`],
    /// it stays at the top. A duel keeps the top: its strip's band is not
    /// kept clear of the table.
    #[must_use]
    pub(in crate::hud) fn at(seats: usize, window: Vec2, strip: Option<Rect>, need: f32) -> Self {
        let Some(strip) = strip.filter(|s| seats >= 3 && s.width() > 0.0 && s.height() > 0.0)
        else {
            return Self::Top;
        };
        let left = strip.max.x + BESIDE_AIR;
        let wide = window.x - super::EDGE - left;
        if wide < need.max(BESIDE_MIN) {
            return Self::Top;
        }
        Self::Beside {
            left,
            bottom: window.y - strip.max.y,
            tall: strip.height(),
            wide,
        }
    }

    /// The banner's root `node`, standing here.
    pub(in crate::hud) fn apply(self, node: &mut Node) {
        match self {
            Self::Top => {
                node.top = px(14);
                node.bottom = Val::Auto;
                node.left = px(0);
                node.width = percent(100);
                node.height = Val::Auto;
                node.max_width = Val::Auto;
                node.justify_content = JustifyContent::Center;
                node.align_items = AlignItems::Default;
            }
            Self::Beside {
                left,
                bottom,
                tall,
                wide,
            } => {
                node.top = Val::Auto;
                node.bottom = px(bottom);
                node.left = px(left);
                node.width = Val::Auto;
                node.height = px(tall);
                node.max_width = px(wide);
                node.justify_content = JustifyContent::FlexStart;
                node.align_items = AlignItems::Center;
            }
        }
    }

    /// The pill's own `node` and its text's size, standing here: one line
    /// at the top; beside the strip as many lines as fit in its band.
    pub(in crate::hud) fn dress(self, pill: &mut Node, font: &mut TextFont) {
        let (height, padding, size) = match self {
            Self::Top => (px(PILL_H), UiRect::horizontal(px(18)), TEXT_PT),
            Self::Beside { .. } => (Val::Auto, UiRect::axes(px(14), px(0)), BESIDE_PT),
        };
        pill.height = height;
        pill.min_height = px(PILL_H.min(28.0));
        pill.padding = padding;
        font.font_size = bevy::text::FontSize::Px(size * super::UI_SCALE);
    }
}

/// Whether the drawer stands one row high beside the players' strip
/// (`drawer::place`), where the banner stands at a ring: the question's
/// row takes the room and the banner steps aside until it is answered (the
/// away seat's chip still says it; lifted, the drawer lay on the near
/// boards' land rows at three and four seats).
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct DrawerBeside(pub bool);

/// Stands the banner where [`Stands::at`] says: at a ring beside the
/// players' strip, in a duel at the top; out of the way while the drawer
/// stands there ([`DrawerBeside`]). Read every frame from the strip as
/// bevy laid it out, written only when it moves.
#[allow(clippy::type_complexity, clippy::too_many_arguments)] // a Bevy system: one root, its pill and text
pub fn place_lost_banner(
    duel: Res<Duel>,
    settings: Res<ClientSettings>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    strips: super::stack::StripQuery,
    drawer: Option<Res<DrawerBeside>>,
    mut roots: Query<(&mut Node, &mut Visibility), With<LostBannerRoot>>,
    mut pills: Query<&mut Node, (With<LostBannerPill>, Without<LostBannerRoot>)>,
    mut texts: Query<&mut TextFont, With<LostBannerText>>,
) {
    let Ok((mut node, mut seen)) = roots.single_mut() else {
        return;
    };
    let seats = duel.view.as_ref().map_or(0, |v| v.seats.len());
    let stands = windows.single().map_or(Stands::Top, |w| {
        let window = super::scale::space(w, ui.as_deref());
        Stands::at(
            seats,
            window,
            super::ledge::players::laid_out(&strips),
            beside_need(Lang::of(&settings.lang)),
        )
    });
    // Written only when it moves: a changed `Node` lays the interface out
    // again.
    let mut want = node.clone();
    stands.apply(&mut want);
    if *node != want {
        *node = want;
    }
    let aside = matches!(stands, Stands::Beside { .. }) && drawer.is_some_and(|d| d.0);
    seen.set_if_neq(if aside {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
    if let (Ok(mut pill), Ok(mut font)) = (pills.single_mut(), texts.single_mut()) {
        let (mut want_pill, mut want_font) = (pill.clone(), font.clone());
        stands.dress(&mut want_pill, &mut want_font);
        if *pill != want_pill {
            pill.height = want_pill.height;
            pill.min_height = want_pill.min_height;
            pill.padding = want_pill.padding;
        }
        if font.font_size != want_font.font_size {
            font.font_size = want_font.font_size;
        }
    }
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
        // The strip as five seats leave it (measured live, 16.12.2026); a
        // longer one leaves less than `BESIDE_MIN`.
        for (window, right) in [
            (Vec2::new(1280.0, 720.0), 889.0),
            (Vec2::new(1920.0, 1080.0), 889.0),
        ] {
            let foot = window.y - crate::hud::HAND_ZONE_H + 1.0;
            let strip = Rect::new(12.0, foot - 47.0, right, foot);
            assert_eq!(
                Stands::at(2, window, Some(strip), beside_need(Lang::En)),
                Stands::Top
            );
            assert_eq!(
                Stands::at(5, window, None, beside_need(Lang::En)),
                Stands::Top
            );
            let Stands::Beside {
                left,
                bottom,
                tall,
                wide,
            } = Stands::at(5, window, Some(strip), beside_need(Lang::En))
            else {
                panic!("a ring stands it beside the strip");
            };
            assert!(wide >= BESIDE_MIN, "{wide}");
            let pill = Rect::new(
                left,
                window.y - bottom - tall,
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
        let laptop = Vec2::new(1280.0, 720.0);
        let foot = laptop.y - crate::hud::HAND_ZONE_H + 1.0;
        let eight = Rect::new(12.0, foot - 47.0, 1000.0, foot);
        assert_eq!(
            Stands::at(8, laptop, Some(eight), beside_need(Lang::En)),
            Stands::Top,
            "262 px is too little"
        );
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
        .insert_resource(ClientSettings::default())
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
        // The drawer standing one row beside the strip takes the room; the
        // banner steps aside until it goes, and is back after.
        let seen = |app: &mut App| {
            *app.world_mut()
                .query_filtered::<&Visibility, With<LostBannerRoot>>()
                .single(app.world())
                .expect("one root")
        };
        assert_eq!(seen(&mut app), Visibility::Inherited);
        app.insert_resource(DrawerBeside(true));
        app.update();
        assert_eq!(seen(&mut app), Visibility::Hidden, "under the drawer");
        app.insert_resource(DrawerBeside(false));
        app.update();
        assert_eq!(seen(&mut app), Visibility::Inherited, "back");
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
