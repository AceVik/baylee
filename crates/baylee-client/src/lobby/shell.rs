//! The lobby's shell: the tree's root, its size classes, and the system that
//! rebuilds it and hands each screen its part.
//!
//! Rebuilt whenever [`LobbyState`] changes and never otherwise, which is
//! why the scroll offsets and the hover preview live outside it.

#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;
use crate::vista::Loops;

// -------------------------------------------------------------------- UI

/// Everything the lobby owns on screen, camera included.
#[derive(Component)]
pub(super) struct LobbyScreen;

/// The root of the rebuilt node tree.
#[derive(Component)]
pub(crate) struct LobbyRoot;

pub(super) fn safe_padding(margin: Vec2) -> UiRect {
    let mut inset = UiRect::axes(px(margin.x), px(margin.y));
    if cfg!(target_os = "ios") {
        inset.top = px(0.);
    }
    inset
}

/// Let the veil paint and intercept taps all the way to the glass.
/// Equal padding on the inside keeps the sheet's layout in safe bounds.
/// A change of safe area rebuilds the lobby and its modal stack.
pub(super) fn extend_scrims(
    roots: Query<
        &Node,
        (
            With<LobbyRoot>,
            Without<crate::shellkit::surfaces::ModalScrim>,
        ),
    >,
    parents: Query<&ChildOf>,
    mut scrims: Query<(Entity, &mut Node), Added<crate::shellkit::surfaces::ModalScrim>>,
) {
    for (entity, mut node) in &mut scrims {
        let Some(root) = parents
            .iter_ancestors(entity)
            .find_map(|e| roots.get(e).ok())
        else {
            continue;
        };
        let (Val::Px(x), Val::Px(y)) = (root.left, root.top) else {
            continue;
        };
        expand_veil(&mut node, x, y);
        // On iPhone the home indicator is internal padding. The scrim
        // already spans that area, only its contents have to clear it.
        #[cfg(target_os = "ios")]
        if let (Val::Px(inset), Val::Px(pad)) = (root.padding.bottom, node.padding.bottom)
            && inset > 0.
        {
            node.padding.bottom = px(pad + inset);
        }
    }
}

fn expand_veil(node: &mut Node, x: f32, y: f32) {
    let pad = |v, extra| match v {
        Val::Px(p) => Val::Px(p + extra),
        _ => v,
    };
    if x > 0. {
        node.left = px(-x);
        node.right = px(-x);
        node.width = Val::Auto;
        node.padding.left = pad(node.padding.left, x);
        node.padding.right = pad(node.padding.right, x);
    }
    if y > 0. {
        node.top = px(-y);
        node.bottom = px(-y);
        node.height = Val::Auto;
        node.padding.top = pad(node.padding.top, y);
        node.padding.bottom = pad(node.padding.bottom, y);
    }
}

#[test]
fn veil_reaches_both_edges_without_moving_the_sheet() {
    let mut node = Node {
        width: percent(100),
        height: percent(100),
        padding: UiRect::axes(px(18), px(12)),
        ..default()
    };
    expand_veil(&mut node, 53., 0.);
    assert_eq!(
        (node.left, node.right, node.width),
        (px(-53), px(-53), Val::Auto)
    );
    assert_eq!(node.padding, UiRect::axes(px(71), px(12)));
    assert_eq!(node.height, percent(100));
}

/// How often [`ui`] has rebuilt the tree, and why (§10 of the shell design).
///
/// The measurement every perf claim about the lobby is held to: a rebuild
/// despawns and respawns every node, so "nothing changed" must read as zero
/// here, and a keystroke as one. Counted by cause because the gate in [`ui`]
/// has four doors and a bare total cannot say which one was open (more than
/// one can be, so the causes may sum past the total). Read by `devctl`'s
/// `/state.ui_rebuilds`; never reset by the client itself.
#[derive(Resource, Default, Clone, Copy, Debug)]
pub(crate) struct UiRebuilds {
    /// Full rebuilds: the tree despawned and drawn again.
    pub(crate) total: u64,
    /// Builder patches: the retained builder updated in place.
    pub(crate) patches: u64,
    /// The builder's sections those patches redrew (§10 #2): a key typed
    /// into its search is one patch of two sections, the toolbar and the
    /// list.
    pub(crate) sections: u64,
    /// Rebuilds a changed `LobbyState` asked for.
    pub(crate) state: u64,
    /// Rebuilds changed account preferences asked for.
    pub(crate) prefs: u64,
    /// Rebuilds the front door's cast asked for.
    pub(crate) cast: u64,
    /// Rebuilds a frame change (or an empty tree) asked for.
    pub(crate) frame: u64,
}

pub(crate) mod parting;
mod transition;
pub(crate) use transition::{PageBody, ScreenTransition, animate_screen_transition};

/// How much room there is: the shell's five size classes (§2.7), one enum
/// for the lobby and the kit.
///
/// Breakpoints rather than a continuous scale: what changes between a phone
/// and a desktop is the *shape* of the screen — one column or two, a card that
/// fills the width or one that floats — and shape does not interpolate. The
/// lobby's screens still read [`Frame::of`], the width-only reading that
/// answers only `Compact`, `Narrow` and `Wide`; each screen's package moves
/// it onto `Frame::classify` (raw height, text step) with the shell.
pub(crate) use crate::shellkit::Frame;

/// Every size the layout takes from the frame, in one place.
#[derive(Clone, Copy)]
pub(crate) struct Metrics {
    pub(crate) frame: Frame,
    /// Body text.
    pub(crate) text: f32,
    /// Headings.
    pub(crate) head: f32,
    /// Captions and secondary lines.
    pub(crate) small: f32,
    /// The minimum height of anything meant to be tapped. 44 logical pixels
    /// is the smallest target a finger hits reliably.
    pub(crate) tap: f32,
    /// A text field's height, and the air beside its words.
    pub(crate) field: (f32, f32),
    /// Padding around and inside panels.
    pub(crate) pad: f32,
    /// Gap between stacked controls.
    pub(crate) gap: f32,
    /// Whether a finger presses it, so what stands inside a field is as
    /// large as the field.
    pub(crate) finger: bool,
    /// The family of colours, as the kit has it.
    pub(crate) hour: crate::shellkit::look::Hour,
}

impl Metrics {
    pub(crate) fn of(width: f32) -> Self {
        use crate::shellkit::look::Hour;
        match Frame::of(width) {
            Frame::Compact | Frame::Phone => Self {
                frame: Frame::Compact,
                text: 15.0,
                head: 17.0,
                small: 12.0,
                tap: 44.0,
                field: (44.0, 14.0 * 0.72),
                pad: 14.0,
                gap: 12.0,
                finger: false,
                hour: Hour::Tavern,
            },
            Frame::Narrow => Self {
                frame: Frame::Narrow,
                text: 15.0,
                head: 18.0,
                small: 11.5,
                tap: 38.0,
                field: (38.0, 16.0 * 0.72),
                pad: 16.0,
                gap: 10.0,
                finger: false,
                hour: Hour::Tavern,
            },
            Frame::Wide | Frame::Vast => Self {
                frame: Frame::Wide,
                text: 16.0,
                head: 22.0,
                small: 12.5,
                tap: 44.0,
                field: (44.0, 20.0 * 0.72),
                pad: 20.0,
                gap: 12.0,
                finger: false,
                hour: Hour::Tavern,
            },
        }
    }

    /// The same sizes at the shell's big-screen scale
    /// (`ShellMetrics::scale`), so that the lobby's older parts (its text
    /// fields) grow with the kit's on a 4K window.
    pub(crate) fn at_scale(self, scale: f32) -> Self {
        Self {
            text: self.text * scale,
            head: self.head * scale,
            small: self.small * scale,
            tap: self.tap * scale,
            field: (self.field.0 * scale, self.field.1 * scale),
            pad: self.pad * scale,
            gap: self.gap * scale,
            ..self
        }
    }

    /// A text field's height and the air beside its words, at a kit's sizes.
    pub(crate) fn field_of(kit: &crate::shellkit::ShellMetrics) -> (f32, f32) {
        if kit.on_a_phones_glass() {
            (kit.field, kit.field_pad)
        } else {
            (kit.control, kit.pad * 0.72)
        }
    }

    /// The same sizes on the kit's big screen, and held to what a finger
    /// needs there: these follow the window's width alone, and a phone's
    /// canvas is a tablet wide.
    pub(crate) fn held_to(self, kit: &crate::shellkit::ShellMetrics) -> Self {
        let own = self.at_scale(kit.scale);
        if !kit.touch() {
            return own;
        }
        let own = if kit.on_a_phones_glass() {
            Self {
                head: kit.head,
                tap: kit.control,
                field: Self::field_of(kit),
                pad: kit.pad,
                gap: kit.gap,
                ..own
            }
        } else {
            let tap = own.tap.max(kit.hit);
            let field = (own.field.0.max(kit.hit), own.field.1);
            Self { tap, field, ..own }
        };
        Self {
            text: own.text.max(kit.text),
            small: own.small.max(kit.small),
            finger: true,
            ..own
        }
    }

    /// Whether the table screen stacks its two panels instead of pairing them.
    pub(crate) fn stacked(self) -> bool {
        self.frame == Frame::Compact
    }
}

/// The lobby's own camera. The duel brings its own and the two never coexist:
/// this one is despawned on the way out of [`DuelPhase::Closed`], before the
/// stage is built.
pub(super) fn spawn_camera(
    mut commands: Commands,
    vista: Option<ResMut<Assets<crate::vista::VistaMaterial>>>,
    assets: Option<Res<AssetServer>>,
) {
    commands.spawn((
        LobbyScreen,
        Camera2d,
        Camera {
            clear_color: ClearColorConfig::Custom(BACKDROP),
            ..default()
        },
        // UI glyphs and rounded borders already carry coverage antialiasing.
        // Avoid a multisample resolve across two full-screen shader surfaces.
        Msaa::Off,
        parting::last::Remembered,
    ));
    // Spawned here rather than in `ui`, and this is the whole reason it is a
    // separate entity: the node tree is despawned and rebuilt on every state
    // change, and a material minted per rebuild would add one asset per
    // keystroke on the sign-in form. This one is made once per visit to the
    // lobby and torn down with the rest of `LobbyScreen`.
    //
    // `Option`, because a headless test has no render plugin and therefore no
    // `Assets` — the lobby's decisions are all tested that way.
    // The inner garden is ready under the arrival flight, and remains behind
    // both the lobby and the builder. No unrelated abstract field takes over.
    if let Some(mut vista) = vista {
        let interior = crate::vista::surface(
            &mut commands,
            &mut vista,
            crate::vista::Vista::Interior,
            assets.as_deref(),
        );
        commands.entity(interior).insert(LobbyScreen);
        let stage = super::home::scene::stage(&mut commands, interior);
        commands.entity(stage).insert(LobbyScreen);
        let scene = crate::vista::surface(
            &mut commands,
            &mut vista,
            crate::vista::Vista::Front,
            assets.as_deref(),
        );
        commands
            .entity(scene)
            .insert((LobbyScreen, GlobalZIndex(-1)));
    }
}

/// Drops the whole lobby when a duel takes the screen.
///
/// The veil goes with it. `waiting` raises it while a seat is being fetched
/// and only that system ever lowers it — and that system stops running the
/// moment the duel opens, which is exactly when the seat has arrived. Left
/// alone, "Taking your seat" sat over the table for the rest of the game.
pub(super) fn teardown(
    mut commands: Commands,
    mut loading: ResMut<crate::loading::Loading>,
    screen: Query<Entity, With<LobbyScreen>>,
) {
    loading.clear();
    for entity in &screen {
        commands.entity(entity).try_despawn();
    }
}

/// What the kit and the settings screen read beside the lobby (one
/// parameter, under Bevy's sixteen).
pub(super) type KitInputs<'w> = (
    Res<'w, crate::shellkit::InputClass>,
    Option<Res<'w, crate::settings::ClientSettings>>,
    Option<Res<'w, crate::quality::InUse>>,
    Option<Res<'w, crate::quality::DisplayTrial>>,
    Option<Res<'w, crate::hud::scale::SafeEdges>>,
    Option<Res<'w, Loops>>,
    Option<Res<'w, crate::quality::TwoSamples>>,
);

/// What the lobby's tree was last built for, on the kit's side: the size
/// class read on the raw height, the text step, the input class, and
/// whether a seated strip stands (the builder's patch path draws none).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct KitDrawn {
    margins: [u32; 2],
    frame: Frame,
    step: crate::shellkit::TextSize,
    input: crate::shellkit::InputClass,
    /// Too low for rows of full height (`ShellMetrics::low`).
    low: bool,
    strip: bool,
    /// Tall enough for the front door's full colophon.
    tall: bool,
    /// Quantised front-door logo width so vertical resizes within one width
    /// class (such as `860` → `720`) refit the logo without rebuilding at rest.
    front_logo: u16,
    /// The top line's height: the home's beam follows the window.
    header: u16,
    /// The big-screen scale in eighths (`ShellMetrics::scale`): crossing a
    /// step redraws, as crossing a frame does.
    scale: u8,
}

/// A height in whole pixels.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // under 200
fn whole(height: f32) -> u16 {
    height.round() as u16
}

/// A scale in whole eighths (it is stepped in eighths; 1 to 1.75 is 8 to 14).
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 8..=14
fn eighths(scale: f32) -> u8 {
    (scale * 8.0).round() as u8
}

/// Layout identity of a ranked desk retained across home gateway feed updates.
#[derive(Component)]
pub(super) struct RankedDesk(pub(super) crate::shellkit::ShellMetrics, pub(super) Lang);

/// The ranked desks standing now.
type RankedDesks<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static RankedDesk,
        Option<&'static bevy::app::Inherited<bevy::ui::ComputedUiTargetCamera>>,
        Option<&'static bevy::app::Inherited<bevy::ui::ComputedUiRenderTargetInfo>>,
    ),
>;

type LobbyRoots<'w, 's> = (
    Query<'w, 's, Entity, With<LobbyRoot>>,
    Query<
        'w,
        's,
        (
            Entity,
            &'static Children,
            &'static mut super::play::TableWindow,
        ),
    >,
    Query<
        'w,
        's,
        (
            Entity,
            &'static super::header::RetainedHeader,
            Option<&'static bevy::app::Inherited<bevy::ui::ComputedUiTargetCamera>>,
            Option<&'static bevy::app::Inherited<bevy::ui::ComputedUiRenderTargetInfo>>,
        ),
    >,
    RankedDesks<'w, 's>,
    Query<
        'w,
        's,
        (
            Entity,
            &'static super::header::BellMenu,
            Option<&'static bevy::app::Inherited<bevy::ui::ComputedUiTargetCamera>>,
            Option<&'static bevy::app::Inherited<bevy::ui::ComputedUiRenderTargetInfo>>,
        ),
    >,
    Query<
        'w,
        's,
        (
            Entity,
            &'static super::front::door::CommunityRow,
            Option<&'static bevy::app::Inherited<bevy::ui::ComputedUiTargetCamera>>,
            Option<&'static bevy::app::Inherited<bevy::ui::ComputedUiRenderTargetInfo>>,
        ),
    >,
);

/// What the lobby is laid out in, and what lies behind and over it.
type Surroundings<'w, 's> = (
    Query<'w, 's, &'static Window>,
    Option<Res<'w, UiScale>>,
    Option<Res<'w, super::home::Home>>,
    Option<Res<'w, super::home::light::Heat>>,
    Option<Res<'w, parting::Parting>>,
);

/// The frame drawn, what the history sheet over the builder was drawn from,
/// whether a rebuild waits for a page to stand, and which page was built last.
type Drawn = (
    Option<Frame>,
    Option<String>,
    bool,
    Option<(parting::Front, u64)>,
);

/// Rebuilds the node tree when the lobby changed, or when the window crossed
/// into a different frame.
///
/// The same retained-UI trick the HUD uses, with change detection standing in
/// for a revision struct. Resizing *within* a frame is left to flexbox — the
/// layout is written in percentages and gaps for exactly that reason.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
#[allow(clippy::too_many_lines)] // one screen per arm, and nothing else
pub(super) fn ui(
    mut commands: Commands,
    state: Res<LobbyState>,
    scrolled_to: Res<Scrolled>,
    fonts: Option<Res<UiFonts>>,
    (windows, ui, beam, heat, parting): Surroundings,
    roots: LobbyRoots<'_, '_>,
    // Only the printing picker draws a remote image, and a headless test has
    // no asset server, nor should it reach the CDN to build a tree.
    (assets, cloud): (
        Option<Res<AssetServer>>,
        Option<Res<super::memorial::CloudArt>>,
    ),
    ui_materials: Option<ResMut<UiCardMaterials>>,
    material_assets: Option<ResMut<Assets<CardUiMaterial>>>,
    prefs: Res<crate::prefs::Prefs>,
    cast: Res<super::front::FrontCast>,
    // The shell's header and strips are measured by the kit: the text step
    // and the input class (WP0b-3).
    // And the settings screen's graphics rows (WP5): what is in force,
    // and the display mode's trial.
    kit_inputs: KitInputs,
    mut drawn: Local<Drawn>,
    mut kit_drawn: Local<Option<KitDrawn>>,
    mut builder_drawn: Local<Option<crate::buildui::Retained>>,
    mut rebuilds: ResMut<UiRebuilds>,
) {
    let (root, mut tables, headers, desks, bells, community_rows) = roots;
    let (width, height, margin) = windows
        .iter()
        .next()
        .map_or((1280., 800., Vec2::ZERO), |w| {
            let full = crate::hud::scale::desktop_space(w, ui.as_deref());
            let margin = kit_inputs
                .4
                .as_deref()
                .copied()
                .unwrap_or_default()
                .margin(w, ui.as_deref().map_or(1., |s| s.0.min(1.)));
            let content = crate::hud::scale::SafeEdges::content_size(full, margin);
            (content.x, content.y, margin)
        });
    let metrics = Metrics::of(width);
    let step = kit_inputs
        .1
        .as_deref()
        .map_or_else(Default::default, |s| s.text_size);
    let mut shell_m = super::header::kit_metrics(width, height, step, *kit_inputs.0);
    if let Some(fit) = beam.as_ref().and_then(|home| home.fit) {
        // The home's beam is the top line of every page.
        shell_m.header = fit.beam;
    }
    let metrics = metrics.held_to(&shell_m);
    // Only what the header draws from the kit's side; compared, never read
    // off a change flag (a settings save is not a rebuild).
    let on_front = !state.settings.is_open()
        && (matches!(state.lobby.screen(), Screen::SignIn { .. }) || state.showing_gateway_hub());
    let tall = height >= super::front::door::FULL_COLOPHON_HEIGHT;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let front_logo = if on_front {
        let full = matches!(shell_m.frame, Frame::Wide | Frame::Vast) && tall;
        ((super::front::logo_width(shell_m, height, full) / 8.0).round() as u16) * 8
    } else {
        0
    };
    let kit_now = KitDrawn {
        margins: margin.to_array().map(f32::to_bits),
        frame: shell_m.frame,
        step,
        input: *kit_inputs.0,
        low: shell_m.low,
        strip: super::header::seated(&state).is_some(),
        tall,
        front_logo,
        header: whole(shell_m.header),
        scale: eighths(shell_m.scale),
    };
    let kit_same = kit_drawn.as_ref() == Some(&kit_now);
    if !drawn.2
        && !state.is_changed()
        && !prefs.is_changed()
        && !cast.is_changed()
        && !root.is_empty()
        && drawn.0 == Some(metrics.frame)
        && kit_same
        && (!scrolled_to.is_changed()
            || tables
                .iter()
                .all(|(_, _, window)| window.matches_page(&state)))
    {
        // Keep the viewport, scroll thumb and hovered rows alive across
        // virtual page boundaries. A layout or feed change still draws afresh.
        if scrolled_to.is_changed()
            && let Some(fonts) = fonts.as_deref()
        {
            let kit = crate::shellkit::controls::Kit {
                fonts,
                m: shell_m,
                language: state.lobby.lang(),
            };
            for (list, children, mut window) in &mut tables {
                window.show(
                    &mut commands,
                    list,
                    children,
                    &state,
                    kit,
                    scrolled_to.get(List::Games),
                );
            }
        }
        return;
    }
    // A deck's history over the builder is drawn whole (the builder's patch
    // path draws only the builder), so it is drawn again only when what it
    // shows changed: a builder system that writes the lobby every frame
    // otherwise respawned the sheet every frame, and no click or Tab could
    // land on it (found on the live walk).
    // The page of ban lists over it is drawn the same way.
    let history_now = if state.lobby.screen() == &Screen::Build && state.lobby.bans_open() {
        Some(super::bans::drawn_from(&state))
    } else {
        None
    };
    let history_now = history_now.or_else(|| {
        (state.lobby.screen() == &Screen::Build && state.lobby.library().page.is_some()).then(
            || {
                format!(
                    "{:?}|{}|{}|{:?}|{:?}",
                    state.lobby.library(),
                    state.confirm_restore,
                    state.decks.show_all,
                    state.lobby.lang(),
                    // Export… over the sheet: the dialog is part of what it shows.
                    state
                        .lobby
                        .builder()
                        .export_version()
                        .and(state.lobby.builder().transfer()),
                )
            },
        )
    });
    if history_now.is_some()
        && history_now == drawn.1
        && !drawn.2
        && !prefs.is_changed()
        && !cast.is_changed()
        && !root.is_empty()
        && drawn.0 == Some(metrics.frame)
        && kit_same
    {
        return;
    }
    let mut cards = match (ui_materials, material_assets) {
        (Some(cache), Some(assets)) => Some((cache, assets)),
        _ => None,
    };
    let mut cards = cards.as_mut().map(|(cache, assets)| UiCards {
        cache: cache.as_mut(),
        assets: assets.as_mut(),
    });
    // The fonts are inserted by the duel plugin's startup system, so the first
    // frame or two has none. Leaving the tree empty until then is correct; the
    // `root.is_empty()` arm above brings us back.
    let Some(fonts) = fonts else {
        return;
    };
    let kit = crate::shellkit::controls::Kit {
        fonts: &fonts,
        m: shell_m,
        language: state.lobby.lang(),
    };
    // The builder's Save key cap, from the account's keymap.
    let save_keys = prefs.all().shell_keys.hint(
        baylee_client_core::shellkeys::ShellAction::SaveDeck,
        crate::shellkit::keys::mac(),
        &baylee_client_core::shellkeys::Learnt::default(),
    );
    let build_env = crate::buildui::Env {
        kit,
        state: &state,
        prefs: prefs.all(),
        scrolled: &scrolled_to,
        layout: crate::buildui::Layout::of(shell_m.frame, width),
        save_keys: save_keys.as_deref(),
    };
    if state.lobby.screen() == &Screen::Build
        && !state.settings.is_open()
        && state.lobby.library().page.is_none()
        && !state.lobby.bans_open()
        && state.confirmation.is_none()
        && drawn.0 == Some(metrics.frame)
        && kit_same
        && !root.is_empty()
        && let Some(cached) = builder_drawn.as_mut()
        && cached.fits(&build_env)
    {
        let redrawn = cached.patch(&mut commands, &build_env, assets.as_deref(), cards.as_mut());
        drawn.2 = false;
        rebuilds.patches += 1;
        rebuilds.sections += u64::from(redrawn);
        return;
    }
    // The lists a page reads again as it opens answer while it still comes up,
    // and to build it again for that was seen as a jerk: it waits until the
    // page stands. What a press has changed does not wait.
    let front = parting
        .as_deref()
        .map(|parting| (parting.front(), state.taken));
    drawn.2 = !root.is_empty()
        && drawn.3 == front
        && drawn.0 == Some(metrics.frame)
        && kit_same
        && (parting.is_some_and(|parting| parting.lies())
            || heat.is_some_and(|heat| heat.over_the_page().is_some()));
    if drawn.2 {
        return;
    }
    drawn.3 = front;
    rebuilds.total += 1;
    rebuilds.state += u64::from(state.is_changed());
    rebuilds.prefs += u64::from(prefs.is_changed());
    rebuilds.cast += u64::from(cast.is_changed());
    rebuilds.frame += u64::from(root.is_empty() || drawn.0 != Some(metrics.frame) || !kit_same);
    *builder_drawn = None;
    let header_key = super::header::identity(&state, kit);
    // Kept with what it inherited where it stood, which its new parent is
    // given before it is attached: moved under a parent built this frame, a
    // bar went undrawn but for its own panel for a frame, on nearly every
    // click (`shellkit::retain`).
    let retained_header = headers
        .iter()
        .find(|(_, stored, _, _)| stored.0 == header_key)
        .map(|(entity, _, camera, target)| {
            crate::shellkit::retain::Kept::of(entity, camera, target)
        });
    for (entity, ..) in &headers {
        commands.entity(entity).try_remove::<ChildOf>();
    }
    let is_ranked = state.hub == Hub::Ranked;
    let retained_ranked = (is_ranked
        && !state.settings.is_open()
        && (state.lobby.awaiting().is_none() || state.room_away)
        && matches!(state.lobby.screen(), Screen::SignIn { .. } | Screen::Table))
    .then(|| {
        desks
            .iter()
            .find(|(_, desk, ..)| desk.0 == kit.m && desk.1 == kit.lang())
    })
    .flatten()
    .map(|(entity, _, camera, target)| {
        commands.entity(entity).try_remove::<ChildOf>();
        crate::shellkit::retain::Kept::of(entity, camera, target)
    });
    // Gateway probes repaint the cards. The buttons retain their hover
    // and inherited camera while the surrounding page is redrawn.
    let uses_door = !state.settings.is_open()
        && match state.lobby.screen() {
            Screen::SignIn { .. } if !state.central_ready() => !is_ranked,
            Screen::SignIn { .. } | Screen::Table => state.showing_gateway_hub(),
            _ => false,
        };
    let kept_community = uses_door
        .then(|| super::front::door::CommunityRow::identity(&state, kit, height))
        .and_then(|key| community_rows.iter().find(|(_, old, ..)| **old == key))
        .map(|(entity, _, camera, target)| {
            commands.entity(entity).try_remove::<ChildOf>();
            crate::shellkit::retain::Kept::of(entity, camera, target)
        });
    let show_bell = state.header_menu == Some(super::header::HeaderMenu::Bell)
        && (super::header::wears_header(&state) || *state.lobby.screen() == Screen::Build);
    let kept_bell = bells
        .iter()
        .find(|(_, menu, ..)| show_bell && menu.0 == kit.m && menu.1 == kit.lang())
        .map(|(entity, _, camera, target)| {
            commands.entity(entity).try_remove::<ChildOf>();
            crate::shellkit::retain::Kept::of(entity, camera, target)
        });
    for entity in &root {
        commands.entity(entity).try_despawn();
    }
    drawn.0 = Some(metrics.frame);
    drawn.1.clone_from(&history_now);
    *kit_drawn = Some(kit_now);

    let full_bleed = true;
    // A phone puts the sign-in form near the top instead of centring it: the
    // soft keyboard takes the bottom half of the screen, and a centred form
    // ends up underneath it.
    let top = full_bleed || metrics.frame == Frame::Compact;
    let inset = safe_padding(margin);
    let root = commands
        .spawn((
            LobbyScreen,
            LobbyRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px(margin.x),
                top: inset.top,
                right: px(margin.x),
                bottom: inset.top,
                width: if margin.x > 0. {
                    Val::Auto
                } else {
                    percent(100)
                },
                height: if inset.top == px(0.) {
                    percent(100)
                } else {
                    Val::Auto
                },
                flex_direction: FlexDirection::Column,
                align_items: if full_bleed {
                    AlignItems::Stretch
                } else {
                    AlignItems::Center
                },
                justify_content: if top {
                    JustifyContent::FlexStart
                } else {
                    JustifyContent::Center
                },
                overflow: Overflow::scroll_y(),
                padding: if cfg!(target_os = "ios") {
                    UiRect::bottom(px(margin.y))
                } else if full_bleed {
                    UiRect::ZERO
                } else {
                    UiRect::all(px(metrics.pad))
                },
                ..default()
            },
            // Transparent, so the drifting ground behind it shows. The
            // camera's clear colour is the same `BACKDROP`, which is what the
            // surface is drawn over — a solid fill here would hide it.
            BackgroundColor(Color::NONE),
            // Blank space is transparent to the cloud beneath this root.
            // Panel/control nodes still own their own hit regions.
            Pickable {
                should_block_lower: false,
                ..default()
            },
        ))
        .id();

    if let Some(bell) = kept_bell {
        bell.attach(&mut commands, root);
    } else if show_bell {
        let bell = super::header::popover(
            &mut commands,
            &state,
            kit,
            super::header::HeaderMenu::Bell,
            true,
        );
        commands
            .entity(bell)
            .insert(super::header::BellMenu(kit.m, kit.lang()));
        commands.entity(root).add_child(bell);
    }

    // Settings sit over the lobby rather than beside it: they are the
    // account's, not the gateway's, and coming back has to land exactly where
    // the player left — including halfway through a deck.
    if state.settings.is_open() {
        super::header::draw(&mut commands, root, &state, kit, retained_header.as_ref());
        let (_, _, in_use, trial, _, scenes, two) = &kit_inputs;
        let settings = kit_inputs.1.as_deref();
        let view = crate::settingsui::View {
            state: &state,
            prefs: prefs.all(),
            settings,
            graphics: crate::settingsui::keys::shown_graphics(settings, in_use.as_deref()),
            trial: trial
                .as_deref()
                .and_then(|t| t.previous.map(|_| t.seconds())),
            stands_still: scenes.as_deref().and_then(Loops::stands_still),
            builds: crate::settingsui::builds(),
            two_samples: two.as_deref().is_some_and(|two| two.0),
            metrics,
            scroll: scrolled_to.get(List::Settings),
            sheet_scroll: scrolled_to.get(List::ProfileSheet),
            nav_scroll: scrolled_to.get(List::SettingsNav),
        };
        crate::settingsui::screen(&mut commands, root, &view, kit);
        super::front::donate::sheet(&mut commands, root, &state, kit, &scrolled_to);
        super::front::door::about(&mut commands, root, &state, kit, &scrolled_to);
        // Reset this section asks here, over the settings.
        super::confirm::draw(&mut commands, root, &state, &fonts, metrics);
        super::confirm::draw_deletion(&mut commands, root, &state, &fonts, metrics);
        return;
    }

    match state.lobby.screen() {
        Screen::SignIn { .. } if state.hub == Hub::Ranked && !state.central_ready() => {
            super::ranked::draw(
                &mut commands,
                root,
                metrics,
                kit,
                &scrolled_to,
                retained_ranked.as_ref(),
            );
        }
        Screen::SignIn { .. } if state.central_ready() && !state.showing_gateway_hub() => {
            table(
                &mut commands,
                root,
                &state,
                &fonts,
                metrics,
                &scrolled_to,
                kit,
                retained_header.as_ref(),
                retained_ranked.as_ref(),
            );
        }
        Screen::SignIn { .. } => {
            commands.entity(root).insert((
                Scrollable(List::Table),
                ScrollPosition(Vec2::new(0.0, scrolled_to.get(List::Table))),
            ));
            if state.central_ready() {
                super::header::draw(&mut commands, root, &state, kit, retained_header.as_ref());
            }
            let music_on = kit_inputs.1.as_deref().is_none_or(|s| s.music.gain() > 0.0);
            super::front::front_door(
                &mut commands,
                root,
                &state,
                &cast,
                kit,
                &scrolled_to,
                assets.as_deref(),
                cloud.as_deref(),
                music_on,
                Vec2::new(width, height),
                kept_community.as_ref(),
            );
            super::front::door::about(&mut commands, root, &state, kit, &scrolled_to);
        }
        Screen::Table if state.showing_gateway_hub() => {
            commands.entity(root).insert((
                Scrollable(List::Table),
                ScrollPosition(Vec2::new(0.0, scrolled_to.get(List::Table))),
            ));
            super::header::draw(&mut commands, root, &state, kit, retained_header.as_ref());
            let music_on = kit_inputs.1.as_deref().is_none_or(|s| s.music.gain() > 0.0);
            super::front::front_door(
                &mut commands,
                root,
                &state,
                &cast,
                kit,
                &scrolled_to,
                assets.as_deref(),
                cloud.as_deref(),
                music_on,
                Vec2::new(width, height),
                kept_community.as_ref(),
            );
            super::front::door::about(&mut commands, root, &state, kit, &scrolled_to);
        }
        Screen::Table => {
            table(
                &mut commands,
                root,
                &state,
                &fonts,
                metrics,
                &scrolled_to,
                kit,
                retained_header.as_ref(),
                retained_ranked.as_ref(),
            );
            if kit.m.frame != crate::shellkit::Frame::Phone
                && !state.covered
                && !super::home::reads_the_book(&state)
                && !state.draft.fills(&state)
            {
                let ver = super::front::door::version_line(&mut commands, &state, kit);
                let info = super::front::door::info_line(&mut commands, &state, kit);
                commands.entity(root).add_children(&[ver, info]);
            }
            super::front::door::about(&mut commands, root, &state, kit, &scrolled_to);
        }
        Screen::Build => {
            // The builder keeps its own header; the seated strip stands
            // above it.
            super::header::draw(&mut commands, root, &state, kit, retained_header.as_ref());
            *builder_drawn = Some(crate::buildui::builder(
                &mut commands,
                root,
                &build_env,
                assets.as_deref(),
                cards.as_mut(),
            ));
            // A deck's history: the one sheet the Decks screen draws too,
            // over the builder (DESIGN §C.3; the builder's page is retired).
            super::history::sheet(&mut commands, root, &state, kit);
            // The builder's patch path draws only the builder: with the
            // sheet up, the next frame draws whole again, or the sheet
            // would outlive its page (found on the live walk: Esc closed
            // the history and its sheet stayed on screen).
            if state.lobby.library().page.is_some() {
                *builder_drawn = None;
            }
        }
        // The persistent preparation cover takes over in the same frame.
        Screen::Seated(_) | Screen::Replay(_) => {}
    }
    if let Some(slot) = crate::buildui::reader::room_slot(&state) {
        crate::buildui::reader::preset(&mut commands, root, &build_env, slot);
    } else if state.lobby.screen() == &Screen::Table
        && let Some(picker) = state.lobby.builder().picker()
    {
        let dialog = crate::buildui::print_picker::printing_picker(
            &mut commands,
            &fonts,
            metrics,
            state.lobby.lang(),
            state.lobby.builder(),
            picker,
            assets.as_deref(),
            cards.as_mut(),
            &scrolled_to,
        );
        commands.entity(root).add_child(dialog);
    }
    super::front::donate::sheet(&mut commands, root, &state, kit, &scrolled_to);
    super::quick::offer(&mut commands, root, &state, kit);
    super::bans::sheet(&mut commands, root, &state, kit, metrics, &scrolled_to);
    super::confirm::draw(&mut commands, root, &state, &fonts, metrics);
    #[cfg(not(target_arch = "wasm32"))]
    super::confirm::draw_pairing(&mut commands, root, &state, &fonts, metrics);
    super::confirm::draw_refusal(&mut commands, root, &state, &fonts, metrics);
    if state.confirmation.is_some() || state.lobby.refusal().is_some() || state.lobby.bans_open() {
        *builder_drawn = None;
    }
    // The terms stand over whatever the sign-in led to, until answered;
    // their Decline's confirmation stands over them.
    super::front::terms::sheet(&mut commands, root, &state, kit, &scrolled_to);
    if state.terms.up() {
        super::confirm::draw_deletion(&mut commands, root, &state, &fonts, metrics);
    }
}
