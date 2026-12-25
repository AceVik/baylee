//! Donations at the front door (owner, 18.11.2026 and 25.11.2026): a unified
//! smoked-glass Support/Funding card at the top left of the sign-in screen
//! combining „Baylee unterstützen" and the animated monthly goal meter, plus
//! an interactive sheet with the goal, transparent cost-coverage milestones,
//! monthly cost breakdown, the three places to give (each with QR code,
//! browser launch and one-click link copy), and what a gift is and is not.
//!
//! The figures are Central's public `PublicFunding` answer, read without an
//! account (`baylee_account::funding_read`), as the website shows them; the
//! words, goal and cost milestones are `client-core::funding`'s. What binds
//! every place a donation is asked for (`docs/legal.md` §"Donations"): it buys
//! nothing, no reward tiers or perks, no donor is named, Wizards never stands
//! beside it (the fan content notice is not part of this sheet), and it says
//! the gift is not tax-deductible.
//!
//! The corner card draws the eye by light and colour, never by changing its
//! size or its place: a rose-gold shimmer shader (`shaders/donate_aura.wesl`),
//! a liquid-light progress bar, and its heart's colour breathing slowly (all
//! held still under reduced motion, with zero uniform writes at rest).

use super::super::source;
#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::super::*;
use super::FrontPress;
use crate::ambience::{ClickPulse, Feel, FeelBorder, FeelShadow};
use crate::lobby::season::snow::Glass;
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::focus::Stop;
use crate::shellkit::metrics::px_fixed;
use crate::shellkit::role::Role;
use crate::shellkit::{surfaces, tokens};
use baylee_client_core::funding::{self, Funding, Milestone, Platform};
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

/// The heart's colour: a warm rose that stands apart from the kit's teal
/// accent and gold without shouting.
pub(super) const ROSE: Color = Color::srgb(0.94, 0.45, 0.52);

/// Warm golden partner to [`ROSE`] for the shimmer gradient and milestone highs.
const WARM_GOLD: Color = Color::srgb(0.98, 0.78, 0.36);

/// How often the figures are read again while the front door stands.
#[cfg(not(target_arch = "wasm32"))]
const READ_EVERY_SECS: f64 = 600.0;

/// How long the "Copied" confirmation stays visible after copying a link.
const COPIED_HOLD_SECS: f32 = 2.4;

/// What the front door knows about the donations: the last figures read,
/// whether the sheet is up, its QR codes, and transient copy confirmation.
#[derive(Default)]
pub(crate) struct Giving {
    /// The last figures Central gave; kept when a later read fails.
    pub(crate) funding: Option<Funding>,
    /// The sheet is up.
    pub(crate) open: bool,
    /// Each place's code, made when the sheet first opens.
    pub(crate) codes: Vec<(Platform, source::Code)>,
    /// Platform whose address was just copied, with remaining display seconds.
    pub(crate) copied: Option<(Platform, f32)>,
    /// A read in flight on its own thread.
    #[cfg(not(target_arch = "wasm32"))]
    reading: Option<std::sync::Arc<std::sync::Mutex<Option<Funding>>>>,
    /// When the last read was asked, in the app's seconds.
    asked_at: Option<f64>,
}

impl Giving {
    /// Records that `platform`'s donation link was just copied to the clipboard.
    pub(crate) fn mark_copied(&mut self, platform: Platform) {
        self.copied = Some((platform, COPIED_HOLD_SECS));
    }

    /// Clears the cooldown so [`read`] fetches fresh figures on the next tick.
    pub(crate) fn request_refresh(&mut self) {
        self.asked_at = None;
    }

    /// Whether `platform` currently displays its transient "Copied" badge.
    #[must_use]
    pub(crate) fn is_copied(&self, platform: Platform) -> bool {
        self.copied.is_some_and(|(p, _)| p == platform)
    }
}

/// Uniform parameters for `shaders/donate_aura.wesl`.
#[derive(Clone, Copy, ShaderType, Debug, PartialEq)]
pub struct DonateAuraParams {
    /// Primary rose glow colour (linear).
    pub rose: Vec4,
    /// Warm gold highlight colour (linear).
    pub gold: Vec4,
    /// `< 0.0` = card aura; `0.0..=1.0` = bar fill; `2.0..=3.0` = split-bar overlay.
    pub mode: f32,
    /// Pointer hover warmth in `0.0..=1.0`.
    pub hover: f32,
    /// Click pulse intensity in `0.0..=1.0`.
    pub pulse: f32,
    /// `1.0` animates with `globals.time`, `0.0` holds still (`reduce_motion`).
    pub motion: f32,
}

/// Luminous rose-gold shimmer & liquid-light bar UI material.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct DonateAuraMaterial {
    /// Everything the shader reads.
    #[uniform(0)]
    pub params: DonateAuraParams,
}

impl UiMaterial for DonateAuraMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/shaders/donate_aura.wesl".into()
    }
}

/// Marks a UI node that should be dressed with a [`DonateAuraMaterial`] overlay.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct DonateAura {
    /// Encoded shader mode and fill fraction.
    pub(crate) mode: f32,
    /// Inner corner radius matching the host node.
    pub(crate) radius: f32,
    /// Optional interactive host entity supplying [`Feel`] and [`ClickPulse`].
    pub(crate) source: Option<Entity>,
}

impl DonateAura {
    /// Card-level rose-gold glow & diagonal shimmer sweep.
    #[must_use]
    const fn card(radius: f32) -> Self {
        Self {
            mode: -1.0,
            radius,
            source: None,
        }
    }

    /// Integrated liquid-light progress bar fill (`0.0..=1.0`), optionally
    /// reacting to a parent card's hover and click pulse.
    #[must_use]
    fn bar(share: f32, radius: f32, source: Option<Entity>) -> Self {
        Self {
            mode: share.clamp(0.0, 1.0),
            radius,
            source,
        }
    }

    /// Translucent glossy highlight + specular sweep over the multi-platform split bar.
    #[must_use]
    fn split_overlay(share: f32, radius: f32) -> Self {
        Self {
            mode: 2.0 + share.clamp(0.0, 1.0),
            radius,
            source: None,
        }
    }
}

/// Handle to the spawned [`DonateAuraMaterial`] child on a dressed [`DonateAura`] node.
#[derive(Component, Clone, Debug)]
pub(crate) struct DonateAuraSurface(pub(crate) Handle<DonateAuraMaterial>);

/// Marker on the integrated monthly progress bar inside the top-left corner card.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct DonateCornerMeter;

/// Builds the shader uniform block for `mode`, pointer `warmth`, click `pulse`,
/// and `still` (`reduce_motion`).
#[must_use]
pub fn aura_params(mode: f32, warmth: f32, pulse: f32, still: bool) -> DonateAuraParams {
    DonateAuraParams {
        rose: ROSE.to_linear().to_vec4(),
        gold: WARM_GOLD.to_linear().to_vec4(),
        mode,
        hover: warmth.clamp(0.0, 1.0),
        pulse: pulse.clamp(0.0, 1.0),
        motion: if still { 0.0 } else { 1.0 },
    }
}

/// Registers the [`DonateAuraMaterial`] plugin (where a renderer exists) and
/// its driving system.
pub(in crate::lobby) fn install(app: &mut App) {
    app.add_systems(
        Update,
        drive_aura
            .after(crate::ambience::feel)
            .after(crate::ambience::click_pulse)
            .run_if(in_state(DuelPhase::Closed)),
    );
    if !app.world().contains_resource::<AssetServer>() {
        return;
    }
    app.add_plugins(UiMaterialPlugin::<DonateAuraMaterial>::default());
}

/// Lays a [`DonateAuraMaterial`] overlay on every undressed [`DonateAura`] node.
#[allow(clippy::type_complexity)]
pub(in crate::lobby) fn dress_aura(
    mut commands: Commands,
    nodes: Query<
        (Entity, &DonateAura, Option<&Feel>, Option<&ClickPulse>),
        Without<DonateAuraSurface>,
    >,
    hosts: Query<(Option<&Feel>, Option<&ClickPulse>)>,
    materials: Option<ResMut<Assets<DonateAuraMaterial>>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
) {
    let Some(mut materials) = materials else {
        return;
    };
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    for (entity, aura, own_feel, own_pulse) in &nodes {
        let (warmth, pulse_energy) = match aura.source.and_then(|src| hosts.get(src).ok()) {
            Some((f, p)) => (f.map_or(0.0, |v| v.warmth), p.map_or(0.0, |v| v.energy)),
            None => (
                own_feel.map_or(0.0, |v| v.warmth),
                own_pulse.map_or(0.0, |v| v.energy),
            ),
        };
        let handle = materials.add(DonateAuraMaterial {
            params: aura_params(aura.mode, warmth, pulse_energy, still),
        });
        let radius = BorderRadius::all(px_fixed(aura.radius));
        let overlay_top = aura.mode > 1.5;
        commands
            .entity(entity)
            .queue_silenced(move |mut host: EntityWorldMut| {
                if host.contains::<DonateAuraSurface>() {
                    return;
                }
                let surface = host.world_scope(|world| {
                    world
                        .spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: px_fixed(0.0),
                                right: px_fixed(0.0),
                                top: px_fixed(0.0),
                                bottom: px_fixed(0.0),
                                border_radius: radius,
                                ..default()
                            },
                            MaterialNode(handle.clone()),
                            Pickable::IGNORE,
                        ))
                        .id()
                });
                host.insert(DonateAuraSurface(handle));
                if overlay_top {
                    host.add_child(surface);
                } else {
                    host.insert_children(0, &[surface]);
                }
            });
    }
}

/// Updates dressed [`DonateAuraSurface`] uniforms only when hover, click pulse,
/// mode, or `reduce_motion` changed — zero writes at rest.
#[allow(clippy::type_complexity)]
pub(in crate::lobby) fn drive_aura(
    nodes: Query<(
        Ref<DonateAura>,
        &DonateAuraSurface,
        Option<Ref<Feel>>,
        Option<Ref<ClickPulse>>,
    )>,
    hosts: Query<(Option<Ref<Feel>>, Option<Ref<ClickPulse>>)>,
    materials: Option<ResMut<Assets<DonateAuraMaterial>>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
) {
    let Some(mut materials) = materials else {
        return;
    };
    let switched = prefs.as_ref().is_some_and(Res::is_changed);
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    for (aura, surface, own_feel, own_pulse) in &nodes {
        let (warmth, pulse_energy, source_changed) =
            match aura.source.and_then(|src| hosts.get(src).ok()) {
                Some((f, p)) => (
                    f.as_ref().map_or(0.0, |v| v.warmth),
                    p.as_ref().map_or(0.0, |v| v.energy),
                    f.as_ref().is_some_and(Ref::is_changed)
                        || p.as_ref().is_some_and(Ref::is_changed),
                ),
                None => (
                    own_feel.as_ref().map_or(0.0, |v| v.warmth),
                    own_pulse.as_ref().map_or(0.0, |v| v.energy),
                    own_feel.as_ref().is_some_and(Ref::is_changed)
                        || own_pulse.as_ref().is_some_and(Ref::is_changed),
                ),
            };
        if !aura.is_changed() && !source_changed && !switched {
            continue;
        }
        let want = aura_params(aura.mode, warmth, pulse_energy, still);
        if materials.get(&surface.0).is_some_and(|m| m.params == want) {
            continue;
        }
        if let Some(mut mat) = materials.get_mut(&surface.0) {
            mat.params = want;
        }
    }
}

/// Counts down the transient "Copied" label without marking `LobbyState`
/// changed until it expires; zero writes while `copied` is `None`.
pub(in crate::lobby) fn tick_copied(time: Res<Time>, mut state: ResMut<LobbyState>) {
    let Some((_, rem)) = state.giving.copied else {
        return;
    };
    let dt = time.delta_secs();
    if !dt.is_finite() || dt <= 0.0 {
        return;
    }
    let next = rem - dt;
    if next <= 0.0 {
        state.giving.copied = None;
    } else if let Some((_, slot)) = state.bypass_change_detection().giving.copied.as_mut() {
        *slot = next;
    }
}

/// Reads the figures when the front door first stands and every ten
/// minutes while it does, on a thread of its own; takes the answer in.
///
/// A headless test asks nothing: it has no Central to reach.
pub(in crate::lobby) fn read(time: Res<Time>, state: ResMut<LobbyState>) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut state = state;
        let arrived = state
            .giving
            .reading
            .as_ref()
            .and_then(|inbox| inbox.try_lock().ok().and_then(|mut slot| slot.take()));
        if let Some(funding) = arrived {
            state.giving.reading = None;
            if state.giving.funding.as_ref() != Some(&funding) {
                state.giving.funding = Some(funding);
            }
        }
        if cfg!(test) || state.giving.reading.is_some() || !available(&state) {
            return;
        }
        let now = time.elapsed_secs_f64();
        if state
            .giving
            .asked_at
            .is_some_and(|at| now - at < READ_EVERY_SECS)
        {
            return;
        }
        let giving = &mut state.bypass_change_detection().giving;
        giving.asked_at = Some(now);
        let inbox: std::sync::Arc<std::sync::Mutex<Option<Funding>>> = std::sync::Arc::default();
        let writer = std::sync::Arc::clone(&inbox);
        let spawned = std::thread::Builder::new()
            .name("donation-figures".into())
            .spawn(move || {
                let read = crate::lobby::central::endpoint()
                    .ok()
                    .and_then(|endpoint| baylee_account::funding_read(&endpoint).ok());
                if let (Some(funding), Ok(mut slot)) = (read, writer.lock()) {
                    *slot = Some(funding);
                }
            });
        if spawned.is_ok() {
            giving.reading = Some(inbox);
        }
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (time, state);
}

/// Whether the corner card stands: the sign-in screen or the Gateway Hub,
/// where the top-left corner directly underneath the navigation bar is free.
pub(super) fn showing(state: &LobbyState) -> bool {
    available(state) && (!state.central_ready() || state.showing_gateway_hub())
}

pub(in crate::lobby) fn available(state: &LobbyState) -> bool {
    !state.lobby.offline() && !cfg!(target_arch = "wasm32")
}

/// Makes the three QR codes once the sheet is up, before it is drawn.
pub(in crate::lobby) fn keep_the_codes(
    mut state: ResMut<LobbyState>,
    images: Option<ResMut<Assets<Image>>>,
) {
    if !state.giving.open || !state.giving.codes.is_empty() {
        return;
    }
    let Some(mut images) = images else {
        return;
    };
    let codes = Platform::ALL
        .into_iter()
        .filter_map(|platform| {
            let (image, side) = source::code_image(platform.address())?;
            Some((
                platform,
                source::Code {
                    url: platform.address().to_string(),
                    image: images.add(image),
                    side,
                },
            ))
        })
        .collect();
    state.giving.codes = codes;
}

/// What the month's figures say, if any platform has reported one: the
/// covered amount in euro cents and the supporter count.
fn figures_summary(state: &LobbyState) -> Option<(u64, u64)> {
    state.giving.funding.as_ref().and_then(funding::covered)
}

#[derive(Component)]
pub(in crate::lobby) struct NavSupport;

#[derive(Component)]
pub(in crate::lobby) struct NavProgress;

pub(in crate::lobby) fn nav_button(
    commands: &mut Commands,
    state: &LobbyState,
    kit: Kit,
    table: &'static str,
    show_text: bool,
) -> Entity {
    let m = kit.m;
    let face = commands
        .spawn((
            Role::Button,
            Node {
                min_width: m.px(36.0),
                min_height: m.px(34.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: m.px(3.0),
                padding: UiRect::axes(m.px(9.0), m.px(4.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(ROSE.with_alpha(0.10)),
            BorderColor::all(ROSE.with_alpha(0.29)),
            UiTransform::default(),
            Feel::tinting_to(ROSE.with_alpha(0.10), ROSE.with_alpha(0.24)),
        ))
        .id();
    let line = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let heart = commands
        .spawn((
            Heartbeat,
            Text::new("\u{f004}"),
            crate::hud::icon_tf(kit.fonts, m.small),
            TextColor(ROSE),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(line).add_child(heart);
    if show_text {
        let label = controls::label(
            commands,
            kit,
            Phrase::DonateNav.text(kit.lang()),
            m.small,
            kit.look().ink,
        );
        commands.entity(line).add_child(label);
    }
    let track = commands
        .spawn((
            Node {
                width: m.px(18.0),
                height: m.px(2.0),
                overflow: Overflow::clip(),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(ROSE.with_alpha(0.20)),
            Pickable::IGNORE,
        ))
        .id();
    let fill = commands
        .spawn((
            NavProgress,
            Node {
                height: percent(100),
                width: nav_width(state),
                ..default()
            },
            BackgroundColor(ROSE),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(track).add_child(fill);
    commands.entity(face).add_children(&[line, track]);
    controls::hit(
        commands,
        kit,
        face,
        (
            NavSupport,
            Stop::new(table, "donate"),
            Press::Front(FrontPress::Donate),
            super::super::hint::HoverHint(Phrase::DonateNav.text(kit.lang()).to_string()),
        ),
    )
}

fn nav_width(state: &LobbyState) -> Val {
    percent(100.0 * figures_summary(state).map_or(0.0, |(month, _)| funding::share(month)))
}

/// The unified Support/Funding card at the top left: one cohesive clickable
/// smoked-glass surface combining „Baylee unterstützen", a breathing heart
/// emblem, the animated liquid-light monthly goal bar with cost-milestone
/// notches, and live funding figures (or the compact goal tagline until
/// figures arrive).
#[allow(clippy::too_many_lines)]
pub(super) fn corner(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    let lang = state.lobby.lang();
    let summary = figures_summary(state);
    let share = summary.map_or(0.0, |(month, _)| funding::share(month));
    let card_width = if kit.m.frame == Frame::Compact {
        kit.m.px(214.0)
    } else {
        kit.m.px(238.0)
    };
    let bg = kit.look().plate.rest;
    let hot = kit.look().plate.hot;
    let border = ROSE.with_alpha(0.50);
    let radius = tokens::RADIUS_CONTROL + 2.0;

    let face = commands
        .spawn((
            Role::Button,
            Glass::ledge(radius),
            Node {
                width: card_width,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                row_gap: kit.m.px(7.0),
                padding: UiRect::axes(kit.m.px(12.0), kit.m.px(9.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(radius)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(border),
            surfaces::elevation_control(),
            Feel::tinting_to(bg, hot),
            FeelBorder {
                rest: border,
                hot: ROSE.with_alpha(0.86),
                press: WARM_GOLD,
            },
            FeelShadow,
            ClickPulse::accent(kit.look(), ROSE, true),
            DonateAura::card(radius - 1.0),
        ))
        .id();

    // Top row: breathing rose heart badge + bold label + percentage pill / chevron.
    let top_row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let heart_badge = commands
        .spawn((
            Node {
                width: kit.m.px(22.0),
                height: kit.m.px(22.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(kit.m.px(11.0)),
                ..default()
            },
            BackgroundColor(ROSE.with_alpha(0.18)),
            BorderColor::all(ROSE.with_alpha(0.45)),
            Pickable::IGNORE,
        ))
        .id();
    let heart = commands
        .spawn((
            Text::new(crate::hud::glyph::HEART.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.84),
            TextColor(ROSE),
            Heartbeat,
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(heart_badge).add_child(heart);

    let title = commands
        .spawn((
            Text::new(Phrase::DonateButton.text(lang)),
            crate::hud::tf_bold(kit.fonts, kit.m.small),
            TextColor(kit.look().ink),
            TextLayout::no_wrap(),
            Node {
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    let trailing = if let Some((month, _)) = summary {
        let pct = funding::percent(month);
        let badge = commands
            .spawn((
                Node {
                    padding: UiRect::axes(kit.m.px(6.0), kit.m.px(2.0)),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(ROSE.with_alpha(0.22)),
                BorderColor::all(ROSE.with_alpha(0.62)),
                Pickable::IGNORE,
            ))
            .id();
        let pct_text = commands
            .spawn((
                Text::new(format!("{pct}\u{a0}%")),
                crate::hud::tf_bold(kit.fonts, kit.m.small * 0.80),
                TextColor(Color::srgb(1.0, 0.90, 0.92)),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(badge).add_child(pct_text);
        badge
    } else {
        commands
            .spawn((
                Text::new("\u{f054}"),
                crate::hud::icon_tf(kit.fonts, kit.m.small * 0.72),
                TextColor(ROSE.with_alpha(0.75)),
                Pickable::IGNORE,
            ))
            .id()
    };
    commands
        .entity(top_row)
        .add_children(&[heart_badge, title, trailing]);

    // Middle: integrated animated liquid-light progress bar with milestone notches.
    let bar = commands
        .spawn((
            DonateCornerMeter,
            Node {
                width: Val::Percent(100.0),
                height: kit.m.px(7.0),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(kit.m.px(4.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(kit.look().plate.well),
            BorderColor::all(kit.look().border.with_alpha(0.55)),
            DonateAura::bar(share, 3.0, Some(face)),
            Pickable::IGNORE,
        ))
        .id();
    // Subtle milestone tick notches (€100 servers, €280 ops/tools).
    for milestone in [Milestone::Servers, Milestone::Operations] {
        let tick = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(milestone.share() * 100.0),
                    top: px_fixed(0.0),
                    bottom: px_fixed(0.0),
                    width: px_fixed(1.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.24)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(bar).add_child(tick);
    }

    // Bottom meta line: live covered amount + supporters, or compact goal tagline.
    let footer_row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: kit.m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let caption_text = if let Some((month, _)) = summary {
        Phrase::DonateCovered.fill(
            lang,
            &[
                &funding::euros(month, lang),
                &funding::euros(funding::GOAL, lang),
            ],
        )
    } else {
        Phrase::DonateCornerTagline.fill(lang, &[&funding::euros(funding::GOAL, lang)])
    };
    let caption = commands
        .spawn((
            Text::new(caption_text),
            crate::hud::tf(kit.fonts, kit.m.small * 0.82),
            // The caption's ink: these pills stand on the picture itself.
            TextColor(kit.look().field[3]),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(footer_row).add_child(caption);
    if let Some((_, supporters)) = summary
        && supporters > 0
    {
        let count_row = commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(3.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let mini_heart = commands
            .spawn((
                Text::new(crate::hud::glyph::HEART.to_string()),
                crate::hud::icon_tf(kit.fonts, kit.m.small * 0.70),
                TextColor(ROSE.with_alpha(0.88)),
                Pickable::IGNORE,
            ))
            .id();
        let count = commands
            .spawn((
                Text::new(supporters.to_string()),
                crate::hud::tf_bold(kit.fonts, kit.m.small * 0.80),
                TextColor(kit.look().ink),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ))
            .id();
        commands
            .entity(count_row)
            .add_children(&[mini_heart, count]);
        commands.entity(footer_row).add_child(count_row);
    }

    commands
        .entity(face)
        .add_children(&[top_row, bar, footer_row]);

    let clickable = controls::hit(
        commands,
        kit,
        face,
        (
            Press::Front(FrontPress::Donate),
            crate::shellkit::focus::Stop::new(super::keys::table_of(state).name, "donate"),
        ),
    );
    let holder = commands
        .spawn((
            crate::quality::CornerTile,
            Node {
                position_type: PositionType::Absolute,
                top: px_fixed(14.0),
                left: px_fixed(16.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                ..default()
            },
            GlobalZIndex(tokens::z::PAGE + 1),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(holder).add_child(clickable);
    holder
}

/// The heart on the corner card and sheet header: its colour breathes once
/// every 2.4 seconds.
#[derive(Component)]
pub(in crate::lobby) struct Heartbeat;

/// Lets each [`Heartbeat`] breathe: a colour write on a frame that changes
/// it, nothing under reduced motion (the rose holds still).
pub(in crate::lobby) fn beat(
    time: Res<Time>,
    prefs: Res<crate::prefs::Prefs>,
    state: Res<LobbyState>,
    mut hearts: Query<&mut TextColor, With<Heartbeat>>,
    mut progress: Query<&mut Node, With<NavProgress>>,
) {
    if state.is_changed() {
        let width = nav_width(&state);
        for mut fill in &mut progress {
            if fill.width != width {
                fill.width = width;
            }
        }
    }
    let still = prefs.all().reduce_motion;
    for mut ink in &mut hearts {
        let next = if still {
            ROSE
        } else {
            let phase = (time.elapsed_secs() * std::f32::consts::TAU / 2.4).sin();
            let lift = 0.5 + 0.5 * phase;
            ROSE.mix(&Color::srgb(1.0, 0.72, 0.76), 0.55 * lift * lift)
        };
        if ink.0 != next {
            ink.0 = next;
        }
    }
}

/// The donation sheet: the goal with animated split bar & cost-coverage
/// milestones, what a month costs, the three places with QR codes, open and
/// copy-link actions, and what a gift is and is not.
#[allow(clippy::too_many_lines)]
pub(in crate::lobby) fn sheet(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    kit: Kit,
    scrolled: &Scrolled,
) {
    if !state.giving.open {
        return;
    }
    let lang = state.lobby.lang();
    let phone = kit.m.frame == Frame::Phone;
    let wide = kit.m.px(920.0);
    let dialog = surfaces::dialog(
        commands,
        kit,
        wide,
        ROSE.with_alpha(0.55),
        Press::Shared(SharedPress::PickerNothing),
    );
    commands
        .entity(dialog)
        // The solid glass, unlike the small community card: a sheet this
        // full is read, and the sign-in form must not show through its words.
        .insert(crate::shellkit::glass::ground_of(
            kit.look(),
            crate::shellkit::glass::Density::Solid,
        ));
    let scrim = surfaces::scrim(
        commands,
        kit,
        tokens::z::SHEET,
        Press::Front(FrontPress::CloseDonate),
        dialog,
    );
    commands.entity(scrim).insert((
        surfaces::ModalKey(0x0000_D04A),
        BackgroundColor(kit.look().opaque),
    ));

    let head_wrap = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_shrink: 0.0,
                padding: UiRect::axes(kit.m.px(22.0), kit.m.px(14.0)),
                border: UiRect::bottom(px_fixed(1.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BorderColor::all(ROSE.with_alpha(0.30)),
            DonateAura::card(0.0),
            Pickable::IGNORE,
        ))
        .id();
    let head = sheet_header(commands, kit, lang);
    commands.entity(head_wrap).add_child(head);

    let scroller = commands
        .spawn((
            surfaces::SheetScroller,
            Role::Scroll,
            Scrollable(List::Donate),
            ScrollPosition(Vec2::new(0.0, scrolled.get(List::Donate))),
            Pickable::default(),
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 1.0,
                flex_grow: 1.0,
                min_height: px_fixed(0.0),
                padding: UiRect::axes(kit.m.px(22.0), kit.m.px(10.0)),
                row_gap: kit.m.px(9.0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
        ))
        .id();
    let lead = paragraph(commands, kit, Phrase::DonateLead.text(lang), kit.look().ink);
    commands.entity(scroller).add_child(lead);
    // The goal (with milestones) and what it pays for side by side, equally wide.
    let pair = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                column_gap: kit.m.px(12.0),
                row_gap: kit.m.px(12.0),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Stretch,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(scroller).add_child(pair);
    goal(commands, pair, state, kit);
    costs(commands, pair, kit, lang);
    ways(commands, scroller, state, kit);
    let nothing = paragraph(
        commands,
        kit,
        Phrase::DonateNothing.text(lang),
        kit.look().muted,
    );
    let privacy = paragraph(
        commands,
        kit,
        Phrase::DonatePrivacy.text(lang),
        kit.look().muted,
    );
    commands.entity(scroller).add_children(&[nothing, privacy]);
    let body_band = super::super::scrollbars::band_when_needed(commands, scroller, phone);
    super::super::scrollbars::keep_hour(commands, body_band, kit.m.hour);
    commands
        .entity(dialog)
        .add_children(&[head_wrap, body_band]);
    commands.entity(root).add_child(scrim);
}

/// Pinned header inside the Support/Funding sheet: breathing heart badge,
/// title, optional live-refresh button (native), and close `×`.
fn sheet_header(commands: &mut Commands, kit: Kit, lang: Lang) -> Entity {
    let head = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: kit.m.px(10.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let left = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(10.0),
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let badge = commands
        .spawn((
            Node {
                width: kit.m.px(32.0),
                height: kit.m.px(32.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(kit.m.px(16.0)),
                ..default()
            },
            BackgroundColor(ROSE.with_alpha(0.20)),
            BorderColor::all(ROSE.with_alpha(0.50)),
            Pickable::IGNORE,
        ))
        .id();
    let heart = commands
        .spawn((
            Text::new(crate::hud::glyph::HEART.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.text),
            TextColor(ROSE),
            Heartbeat,
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(badge).add_child(heart);
    let heading = commands
        .spawn((
            Text::new(Phrase::DonateTitle.text(lang)),
            crate::hud::tf_bold(kit.fonts, kit.m.head),
            TextColor(kit.look().ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(left).add_children(&[badge, heading]);

    let actions = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    #[cfg(not(target_arch = "wasm32"))]
    {
        let refresh = icon_action_button(
            commands,
            kit,
            '\u{f021}',
            kit.look().muted,
            Press::Front(FrontPress::RefreshGiving),
        );
        controls::attach_tooltip(commands, refresh, kit, Phrase::DonateRefresh.text(lang));
        commands.entity(actions).add_child(refresh);
    }
    let close = icon_action_button(
        commands,
        kit,
        '\u{f00d}',
        kit.look().muted,
        Press::Front(FrontPress::CloseDonate),
    );
    commands.entity(actions).add_child(close);
    commands.entity(head).add_children(&[left, actions]);
    head
}

/// Compact square glass action button used in the donation sheet header.
fn icon_action_button(
    commands: &mut Commands,
    kit: Kit,
    glyph: char,
    ink: Color,
    press: Press,
) -> Entity {
    let bg = kit.look().plate.rest;
    let hot = kit.look().plate.hot;
    let rim = kit.look().border.with_alpha(0.55);
    let btn = commands
        .spawn((
            Role::Button,
            Node {
                width: kit.m.px(30.0),
                height: kit.m.px(30.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(rim),
            BoxShadow::default(),
            Feel::tinting_to(bg, hot),
            FeelBorder {
                rest: rim,
                hot: ROSE.with_alpha(0.70),
                press: ROSE,
            },
            ClickPulse::subtle(
                Color::srgba(0.26, 0.16, 0.22, 0.92),
                ROSE.with_alpha(0.95),
                ROSE.with_alpha(0.40),
            ),
            press,
        ))
        .id();
    let icon = commands
        .spawn((
            Text::new(glyph.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.small),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(btn).add_child(icon);
    btn
}

fn paragraph(commands: &mut Commands, kit: Kit, text: &str, ink: Color) -> Entity {
    commands
        .spawn((
            Text::new(text),
            crate::hud::tf(
                kit.fonts,
                if ink == kit.look().muted {
                    kit.m.small
                } else {
                    kit.m.text
                },
            ),
            TextColor(ink),
            Node {
                width: Val::Percent(100.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// A caption in small capitals, the kit's way of naming a group.
fn caption(commands: &mut Commands, kit: Kit, text: &str) -> Entity {
    commands
        .spawn((
            Text::new(text.to_uppercase()),
            crate::hud::tf_bold(kit.fonts, kit.m.small * 0.90),
            TextColor(kit.look().muted),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// The goal: its amount, the animated multi-platform bar with milestone
/// notches, who is counted, and transparent cost-coverage milestones.
#[allow(clippy::too_many_lines)]
fn goal(commands: &mut Commands, dialog: Entity, state: &LobbyState, kit: Kit) {
    let lang = state.lobby.lang();
    let block = inset(commands, kit);
    halve(commands, block);
    let figures = state
        .giving
        .funding
        .as_ref()
        .and_then(|funding| funding::covered(funding).map(|covered| (funding, covered)));

    let top = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: kit.m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let title = caption(commands, kit, Phrase::DonateGoalTitle.text(lang));
    commands.entity(top).add_child(title);
    if let Some((_, (month, _))) = figures {
        let pill = commands
            .spawn((
                Node {
                    padding: UiRect::axes(kit.m.px(8.0), kit.m.px(2.0)),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(ROSE.with_alpha(0.20)),
                BorderColor::all(ROSE.with_alpha(0.55)),
                Pickable::IGNORE,
            ))
            .id();
        let share_lbl = commands
            .spawn((
                Text::new(
                    Phrase::DonatePercent.fill(lang, &[&funding::percent(month).to_string()]),
                ),
                crate::hud::tf_bold(kit.fonts, kit.m.small * 0.84),
                TextColor(Color::srgb(1.0, 0.88, 0.90)),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(pill).add_child(share_lbl);
        commands.entity(top).add_child(pill);
    }

    let amount = commands
        .spawn((
            Text::new(Phrase::DonateGoalAmount.fill(lang, &[&funding::euros(funding::GOAL, lang)])),
            crate::hud::tf_bold(kit.fonts, kit.m.head * 0.96),
            TextColor(kit.look().ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(block).add_children(&[top, amount]);

    let month_opt = if let Some((figures, (month, supporters))) = figures {
        let track = split_bar(commands, kit, figures, month);
        let missing: Vec<&str> = Platform::ALL
            .into_iter()
            .filter(|platform| platform.monthly(figures).is_none())
            .map(Platform::name)
            .collect();
        let have = commands
            .spawn((
                Text::new(Phrase::DonateCovered.fill(
                    lang,
                    &[
                        &funding::euros(month, lang),
                        &funding::euros(funding::GOAL, lang),
                    ],
                )),
                crate::hud::tf_bold(kit.fonts, kit.m.small),
                TextColor(kit.look().ink),
                Pickable::IGNORE,
            ))
            .id();
        let legend = legend(commands, kit, lang, figures);
        let mut said = if month == 0 && supporters == 0 {
            Phrase::DonateFirst.text(lang).to_string()
        } else {
            Phrase::DonateSupporters.fill(lang, &[&supporters.to_string()])
        };
        if !missing.is_empty() {
            said.push(' ');
            said.push_str(&Phrase::DonateMissing.fill(lang, &[&missing.join(", ")]));
        }
        let counted = paragraph(commands, kit, &said, kit.look().muted);
        commands
            .entity(block)
            .add_children(&[track, have, legend, counted]);
        Some(month)
    } else {
        let dormant = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: kit.m.px(10.0),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(kit.m.px(5.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(kit.look().control),
                BorderColor::all(kit.look().border.with_alpha(0.55)),
                DonateAura::bar(0.0, 4.0, None),
                Pickable::IGNORE,
            ))
            .id();
        let none = paragraph(
            commands,
            kit,
            Phrase::DonateNoFigures.text(lang),
            kit.look().muted,
        );
        commands.entity(block).add_children(&[dormant, none]);
        None
    };

    let ms_strip = milestones_strip(commands, kit, lang, month_opt);
    commands.entity(block).add_child(ms_strip);
    commands.entity(dialog).add_child(block);
}

/// Transparent monthly cost-coverage milestones strip inside the Goal block.
#[allow(clippy::too_many_lines)]
fn milestones_strip(commands: &mut Commands, kit: Kit, lang: Lang, month: Option<u64>) -> Entity {
    let wrap = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(5.0),
                margin: UiRect::top(kit.m.px(2.0)),
                padding: UiRect::top(kit.m.px(8.0)),
                border: UiRect::top(px_fixed(1.0)),
                ..default()
            },
            BorderColor::all(kit.look().border.with_alpha(0.45)),
            Pickable::IGNORE,
        ))
        .id();
    let title = caption(commands, kit, Phrase::DonateMilestonesTitle.text(lang));
    let row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                column_gap: kit.m.px(6.0),
                row_gap: kit.m.px(6.0),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Stretch,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for milestone in Milestone::ALL {
        let reached = month.is_some_and(|m| milestone.reached(m));
        let label_phrase = match milestone {
            Milestone::Servers => Phrase::DonateMilestoneServers,
            Milestone::Operations => Phrase::DonateMilestoneOps,
            Milestone::Full => Phrase::DonateMilestoneFull,
        };
        let (card_bg, card_border, badge_col, glyph) = if reached {
            (
                WARM_GOLD.with_alpha(0.14),
                WARM_GOLD.with_alpha(0.55),
                WARM_GOLD,
                '\u{f058}',
            )
        } else {
            (
                kit.look().plate.rest,
                kit.look().border.with_alpha(0.55),
                ROSE.with_alpha(0.85),
                '\u{f192}',
            )
        };
        let chip = commands
            .spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: Val::Px(0.0),
                    min_width: kit.m.px(108.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: kit.m.px(2.0),
                    padding: UiRect::axes(kit.m.px(8.0), kit.m.px(6.0)),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                    ..default()
                },
                BackgroundColor(card_bg),
                BorderColor::all(card_border),
                Pickable::IGNORE,
            ))
            .id();
        let top = commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(5.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let icon = commands
            .spawn((
                Text::new(glyph.to_string()),
                crate::hud::icon_tf(kit.fonts, kit.m.small * 0.78),
                TextColor(badge_col),
                Pickable::IGNORE,
            ))
            .id();
        let euros = commands
            .spawn((
                Text::new(funding::euros(milestone.cents(), lang)),
                crate::hud::tf_bold(kit.fonts, kit.m.small * 0.84),
                TextColor(if reached { WARM_GOLD } else { kit.look().ink }),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(top).add_children(&[icon, euros]);
        let name = commands
            .spawn((
                Text::new(label_phrase.text(lang)),
                crate::hud::tf(kit.fonts, kit.m.small * 0.78),
                TextColor(kit.look().muted),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(chip).add_children(&[top, name]);
        if let Some(m) = month {
            let status_text = if reached {
                Phrase::DonateMilestoneReached.text(lang).to_string()
            } else {
                Phrase::DonateMilestoneLeft
                    .fill(lang, &[&funding::euros(milestone.remaining(m), lang)])
            };
            let status = commands
                .spawn((
                    Text::new(status_text),
                    crate::hud::tf_bold(kit.fonts, kit.m.small * 0.74),
                    TextColor(if reached {
                        WARM_GOLD
                    } else {
                        kit.look().muted.with_alpha(0.85)
                    }),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(chip).add_child(status);
        }
        commands.entity(row).add_child(chip);
    }
    commands.entity(wrap).add_children(&[title, row]);
    wrap
}

/// What a month costs, rounded: each cost item with its category icon,
/// colour-coded bar against the goal, and euro amount.
fn costs(commands: &mut Commands, dialog: Entity, kit: Kit, lang: Lang) {
    let block = inset(commands, kit);
    halve(commands, block);
    let title = caption(commands, kit, Phrase::DonateCostsTitle.text(lang));
    commands.entity(block).add_child(title);
    for (glyph, accent, phrase, euros) in [
        (
            '\u{f544}',
            Color::srgb(0.68, 0.54, 0.96),
            Phrase::DonateCostAi,
            430_u64,
        ),
        (
            '\u{f233}',
            kit.look().accent,
            Phrase::DonateCostServers,
            100,
        ),
        ('\u{f09d}', WARM_GOLD, Phrase::DonateCostFees, 80),
        ('\u{f53f}', ROSE, Phrase::DonateCostArt, 50),
        (
            '\u{f7d9}',
            Color::srgb(0.42, 0.78, 0.96),
            Phrase::DonateCostTools,
            50,
        ),
    ] {
        let row = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(10.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let icon_box = commands
            .spawn((
                Node {
                    width: kit.m.px(22.0),
                    height: kit.m.px(22.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    flex_shrink: 0.0,
                    border_radius: BorderRadius::all(kit.m.px(6.0)),
                    ..default()
                },
                BackgroundColor(accent.with_alpha(0.16)),
                Pickable::IGNORE,
            ))
            .id();
        let icon = commands
            .spawn((
                Text::new(glyph.to_string()),
                crate::hud::icon_tf(kit.fonts, kit.m.small * 0.76),
                TextColor(accent),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(icon_box).add_child(icon);

        let name = commands
            .spawn((
                Text::new(phrase.text(lang)),
                crate::hud::tf(kit.fonts, kit.m.small),
                TextColor(kit.look().ink),
                Node {
                    width: kit.m.px(166.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        #[allow(clippy::cast_precision_loss)] // whole euros
        let share = (euros * 100) as f32 / funding::GOAL as f32;
        let bar = crate::lobby::parts::meter(commands, kit, share, Val::Auto, accent);
        commands.entity(bar).entry::<Node>().and_modify(|mut n| {
            n.flex_grow = 1.0;
        });
        let amount = commands
            .spawn((
                Text::new(funding::euros(euros * 100, lang)),
                crate::hud::tf_bold(kit.fonts, kit.m.small),
                TextColor(kit.look().ink),
                TextLayout::justify(Justify::Right),
                Node {
                    width: kit.m.px(58.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands
            .entity(row)
            .add_children(&[icon_box, name, bar, amount]);
        commands.entity(block).add_child(row);
    }
    commands.entity(dialog).add_child(block);
}

/// The three places to give, side by side: each one's sign, name, optional
/// monthly figure badge, line, QR code, browser button, and one-click link copy.
#[allow(clippy::too_many_lines)]
fn ways(commands: &mut Commands, dialog: Entity, state: &LobbyState, kit: Kit) {
    let lang = state.lobby.lang();
    let title = caption(commands, kit, Phrase::DonateWaysTitle.text(lang));
    let lead = paragraph(
        commands,
        kit,
        Phrase::DonateWaysLead.text(lang),
        kit.look().muted,
    );
    let row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                column_gap: kit.m.px(12.0),
                row_gap: kit.m.px(12.0),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Stretch,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for platform in Platform::ALL {
        let accent = colour(platform);
        let card_bg = kit.look().control.with_alpha(0.48);
        let card_hot = kit.look().plate.hot;
        let card_rim = accent.with_alpha(0.32);
        let card = commands
            .spawn((
                Node {
                    width: Val::Auto,
                    flex_grow: 1.0,
                    flex_basis: Val::Px(0.0),
                    min_width: Val::Px(190.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: kit.m.px(5.0),
                    padding: UiRect::all(kit.m.px(10.0)),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                    ..default()
                },
                BackgroundColor(card_bg),
                BorderColor::all(card_rim),
                Feel::tinting_to(card_bg, card_hot),
                FeelBorder {
                    rest: card_rim,
                    hot: accent.with_alpha(0.70),
                    press: accent.with_alpha(0.55),
                },
            ))
            .id();
        let (glyph, lead_phrase) = match platform {
            Platform::GitHub => (crate::hud::glyph::HEART, Phrase::DonateGitHubLead),
            Platform::Liberapay => ('\u{f363}', Phrase::DonateLiberapayLead),
            Platform::Kofi => ('\u{f7b6}', Phrase::DonateKofiLead),
        };
        let head = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: kit.m.px(6.0),
                    flex_wrap: FlexWrap::Wrap,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let name = crate::lobby::parts::marked_line(
            commands,
            kit,
            glyph,
            platform.name(),
            kit.m.text,
            accent,
        );
        commands.entity(head).add_child(name);
        if let Some(monthly) = state
            .giving
            .funding
            .as_ref()
            .and_then(|f| platform.monthly(f))
            && monthly.month > 0
        {
            let tag = commands
                .spawn((
                    Node {
                        padding: UiRect::axes(kit.m.px(6.0), kit.m.px(1.5)),
                        border: UiRect::all(px_fixed(1.0)),
                        border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                        ..default()
                    },
                    BackgroundColor(accent.with_alpha(0.16)),
                    BorderColor::all(accent.with_alpha(0.45)),
                    Pickable::IGNORE,
                ))
                .id();
            let tag_text = commands
                .spawn((
                    Text::new(
                        Phrase::DonatePlatformMonth
                            .fill(lang, &[&funding::euros(monthly.month, lang)]),
                    ),
                    crate::hud::tf_bold(kit.fonts, kit.m.small * 0.76),
                    TextColor(accent),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(tag).add_child(tag_text);
            commands.entity(head).add_child(tag);
        }

        let words = paragraph(commands, kit, lead_phrase.text(lang), kit.look().muted);
        commands
            .entity(words)
            .insert(TextLayout::justify(Justify::Center));
        let grow = crate::lobby::parts::grow(commands);
        commands.entity(card).add_children(&[head, words, grow]);
        if let Some((_, code)) = state.giving.codes.iter().find(|(p, _)| *p == platform) {
            let qr = super::door::qr_sized(commands, code, kit.m.px(72.0));
            commands.entity(card).add_child(qr);
        }
        let open = controls::button_with_icon(
            commands,
            kit,
            '\u{f35d}',
            &Phrase::DonateOpen.fill(lang, &[platform.name()]),
            Weight::Secondary,
            Live::Yes,
            None,
            Press::Front(FrontPress::OpenGiving(platform)),
        );
        commands
            .entity(open)
            .entry::<Node>()
            .and_modify(|mut n| n.width = Val::Percent(100.0));

        let copied = state.giving.is_copied(platform);
        let copy = compact_copy_button(commands, kit, lang, platform, copied, accent);
        commands.entity(card).add_children(&[open, copy]);
        commands.entity(row).add_child(card);
    }
    commands.entity(dialog).add_children(&[title, lead, row]);
}

/// Compact one-click "Copy link" / "Copied" button under each platform CTA.
fn compact_copy_button(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    platform: Platform,
    copied: bool,
    accent: Color,
) -> Entity {
    let bg = if copied {
        accent.with_alpha(0.18)
    } else {
        kit.look().plate.rest
    };
    let hot = accent.with_alpha(0.24);
    let rim = if copied {
        accent.with_alpha(0.65)
    } else {
        kit.look().border.with_alpha(0.55)
    };
    let (glyph, text, ink) = if copied {
        ('\u{f00c}', Phrase::DonateCopied.text(lang), kit.look().ink)
    } else {
        (
            '\u{f0c5}',
            Phrase::DonateCopyLink.text(lang),
            kit.look().muted,
        )
    };
    let face = commands
        .spawn((
            Role::Button,
            Node {
                width: Val::Percent(100.0),
                min_height: kit.m.px(28.0),
                padding: UiRect::axes(kit.m.px(8.0), kit.m.px(3.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: kit.m.px(6.0),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(rim),
            BoxShadow::default(),
            Feel::tinting_to(bg, hot),
            FeelBorder {
                rest: rim,
                hot: accent.with_alpha(0.82),
                press: accent,
            },
            ClickPulse::accent(kit.look(), accent, false),
            Press::Front(FrontPress::CopyGiving(platform)),
        ))
        .id();
    let icon = commands
        .spawn((
            Text::new(glyph.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.78),
            TextColor(if copied { accent } else { ink }),
            Pickable::IGNORE,
        ))
        .id();
    let label = commands
        .spawn((
            Text::new(text),
            crate::hud::tf_bold(kit.fonts, kit.m.small * 0.84),
            TextColor(ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(face).add_children(&[icon, label]);
    face
}

/// Each platform's colour on the bar, its legend and its card.
fn colour(platform: Platform) -> Color {
    match platform {
        Platform::GitHub => Color::srgb(0.72, 0.56, 0.96),
        Platform::Liberapay => Color::srgb(0.98, 0.79, 0.33),
        Platform::Kofi => Color::srgb(0.38, 0.76, 0.93),
    }
}

/// A block of the sheet: the control ground under a hairline.
fn inset(commands: &mut Commands, kit: Kit) -> Entity {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(5.0),
                padding: UiRect::all(kit.m.px(10.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(kit.look().control.with_alpha(0.45)),
            BorderColor::all(kit.look().border),
            Pickable::IGNORE,
        ))
        .id()
}

/// Gives a block of the goal's row an equal share of it, down to a width a
/// bar and its words still fit in (narrower, the row wraps).
fn halve(commands: &mut Commands, block: Entity) {
    commands.entity(block).entry::<Node>().and_modify(|mut n| {
        n.width = Val::Auto;
        n.flex_grow = 1.0;
        n.flex_basis = Val::Px(0.0);
        n.min_width = Val::Px(300.0);
    });
}

/// One bar of the goal, a part in its colour for each platform that reports,
/// overlaid with milestone ticks and a glossy liquid-light shimmer wave.
fn split_bar(commands: &mut Commands, kit: Kit, figures: &Funding, month: u64) -> Entity {
    let share = funding::share(month);
    let track = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: kit.m.px(11.0),
                border_radius: BorderRadius::all(kit.m.px(5.5)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(kit.look().control),
            DonateAura::split_overlay(share, 5.5),
            Pickable::IGNORE,
        ))
        .id();
    let whole = month.max(funding::GOAL);
    for platform in Platform::ALL {
        let Some(monthly) = platform.monthly(figures) else {
            continue;
        };
        #[allow(clippy::cast_precision_loss)] // euro cents a month
        let part = (monthly.month as f32) / (whole as f32);
        if part <= 0.0 {
            continue;
        }
        let piece = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0 * part),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(colour(platform)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(track).add_child(piece);
    }
    for milestone in [Milestone::Servers, Milestone::Operations] {
        #[allow(clippy::cast_precision_loss)]
        let at = (milestone.cents() as f32 / whole as f32).clamp(0.0, 1.0);
        let tick = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(at * 100.0),
                    top: px_fixed(0.0),
                    bottom: px_fixed(0.0),
                    width: px_fixed(1.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.30)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(track).add_child(tick);
    }
    track
}

/// The bar's legend: each reporting platform's dot, name and month.
fn legend(commands: &mut Commands, kit: Kit, lang: Lang, figures: &Funding) -> Entity {
    let legend = commands
        .spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: kit.m.px(12.0),
                row_gap: kit.m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for platform in Platform::ALL {
        let Some(monthly) = platform.monthly(figures) else {
            continue;
        };
        let key = crate::lobby::parts::glyph_line(
            commands,
            kit,
            '\u{f111}',
            &format!(
                "{} · {}",
                platform.name(),
                funding::euros(monthly.month, lang)
            ),
            colour(platform),
        );
        commands.entity(legend).add_child(key);
    }
    legend
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shellkit::{ShellMetrics, TextSize, Viewport};
    use baylee_client_core::funding::Monthly;
    use bevy::ui_widgets::Scrollbar;

    fn is_descendant(world: &World, entity: Entity, ancestor: Entity) -> bool {
        let mut current = Some(entity);
        while let Some(e) = current {
            if e == ancestor {
                return true;
            }
            current = world.get::<ChildOf>(e).map(ChildOf::parent);
        }
        false
    }

    fn open_state(lang: Lang) -> LobbyState {
        let mut state = LobbyState::default();
        state.lobby.set_lang(lang);
        state.giving.open = true;
        state.giving.codes = Platform::ALL
            .into_iter()
            .map(|platform| {
                (
                    platform,
                    source::Code {
                        url: platform.address().to_string(),
                        image: Handle::default(),
                        side: 29,
                    },
                )
            })
            .collect();
        state
    }

    #[test]
    fn donate_aura_shader_validates_under_naga() {
        let prelude = r"
struct Globals {
    time: f32,
    delta_time: f32,
    frame_count: u32,
}
struct UiVertexOutput {
    @location(0) uv: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) border_radius_x: vec4<f32>,
}
";
        let raw = include_str!("../../../../baylee-client-table/src/shaders/donate_aura.wesl");
        let stripped: String = raw
            .lines()
            .filter(|line| !line.trim_start().starts_with("import "))
            .collect::<Vec<_>>()
            .join("\n");
        crate::cardmat::testing::check_wgsl(&stripped, prelude);
    }

    #[test]
    fn donate_aura_respects_reduce_motion_and_does_zero_writes_at_rest() {
        let moving = aura_params(-1.0, 0.5, 0.0, false);
        assert!((moving.motion - 1.0).abs() < f32::EPSILON);
        assert!((moving.hover - 0.5).abs() < f32::EPSILON);
        let still = aura_params(0.4, 1.0, 0.0, true);
        assert!(still.motion.abs() < f32::EPSILON);

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<DonateAuraMaterial>()
            .add_systems(Update, drive_aura);
        let handle = app
            .world_mut()
            .resource_mut::<Assets<DonateAuraMaterial>>()
            .add(DonateAuraMaterial {
                params: aura_params(-1.0, 0.0, 0.0, false),
            });
        let face = app
            .world_mut()
            .spawn((
                Feel::new(tokens::PRIMARY),
                ClickPulse::accent(&crate::shellkit::look::TAVERN, ROSE, true),
                DonateAura::card(8.0),
                DonateAuraSurface(handle.clone()),
            ))
            .id();
        app.update();
        app.update();
        let written = |app: &mut App| {
            app.world_mut()
                .resource_mut::<Messages<AssetEvent<DonateAuraMaterial>>>()
                .drain()
                .filter(|e| matches!(e, AssetEvent::Modified { .. }))
                .count()
        };
        let _ = written(&mut app);
        app.update();
        app.update();
        assert_eq!(
            written(&mut app),
            0,
            "donate aura at rest must write nothing"
        );

        app.world_mut().get_mut::<Feel>(face).unwrap().warmth = 0.75;
        app.update();
        assert!(written(&mut app) > 0, "hover change reaches aura material");
        let hover = app
            .world()
            .resource::<Assets<DonateAuraMaterial>>()
            .get(&handle)
            .map(|m| m.params.hover);
        assert_eq!(hover, Some(0.75));
    }

    #[test]
    fn unified_corner_card_combines_button_and_progress_bar_into_one_clickable_card() {
        let (mut app, fonts) = crate::face::testing::layout_app();
        let mut state = LobbyState::default();
        state.lobby.set_lang(Lang::De);
        state.giving.funding = Some(Funding {
            github: Some(Monthly {
                month: 16_000,
                supporters: 5,
            }),
            liberapay: Some(Monthly {
                month: 8_000,
                supporters: 3,
            }),
            kofi: None,
            once: None,
        });
        let kit = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(Viewport::desktop(1280.0, 720.0), TextSize::M),
            language: baylee_client_core::Lang::De,
        };
        let mut commands = app.world_mut().commands();
        let holder = corner(&mut commands, &state, kit);
        app.world_mut().flush();

        let world = app.world_mut();
        // CornerTile sits on holder so quality::show_frame_rate clears it.
        assert!(world.get::<crate::quality::CornerTile>(holder).is_some());

        // Exactly one clickable Donate hit target holds BOTH the title text and
        // the integrated progress bar (no detached plate beneath it).
        let donate_hits: Vec<Entity> = world
            .query::<(Entity, &Press)>()
            .iter(world)
            .filter(|(_, p)| **p == Press::Front(FrontPress::Donate))
            .map(|(e, _)| e)
            .collect();
        assert_eq!(donate_hits.len(), 1);
        let hit = donate_hits[0];
        assert!(is_descendant(world, hit, holder));

        let meters: Vec<(Entity, f32)> = world
            .query_filtered::<(Entity, &DonateAura), With<DonateCornerMeter>>()
            .iter(world)
            .map(|(e, a)| (e, a.mode))
            .collect();
        assert_eq!(meters.len(), 1);
        assert!(
            is_descendant(world, meters[0].0, hit),
            "progress bar lives inside the unified clickable Support card"
        );
        assert!((meters[0].1 - 0.30).abs() < 1e-4, "240/800 = 30%");

        let has_label = world.query::<(Entity, &Text)>().iter(world).any(|(e, t)| {
            t.0 == Phrase::DonateButton.text(Lang::De) && is_descendant(world, e, hit)
        });
        assert!(has_label, "Baylee unterstützen label lives inside the card");
        let has_pct = world
            .query::<(Entity, &Text)>()
            .iter(world)
            .any(|(e, t)| t.0.contains("30") && t.0.contains('%') && is_descendant(world, e, hit));
        assert!(has_pct, "percentage badge lives inside the card");
    }

    #[test]
    fn copy_link_sets_clipboard_and_expires_cleanly_without_idle_writes() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(250),
            ))
            .insert_resource(LobbyState::new())
            .add_systems(Update, tick_copied);
        app.update();
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            state.giving.mark_copied(Platform::Liberapay);
            assert!(state.giving.is_copied(Platform::Liberapay));
            assert!(!state.giving.is_copied(Platform::Kofi));
            state.giving.asked_at = Some(123.0);
            state.giving.request_refresh();
            assert!(state.giving.asked_at.is_none());
        }
        // Advance virtual time past COPIED_HOLD_SECS (12 * 250ms = 3.0s > 2.4s).
        for _ in 0..12 {
            app.update();
        }
        assert!(app.world().resource::<LobbyState>().giving.copied.is_none());
        // Once cleared, further ticks must never mark LobbyState changed.
        let before = app.world().read_change_tick();
        app.update();
        let after = app.world().read_change_tick();
        assert!(
            !app.world()
                .resource_ref::<LobbyState>()
                .last_changed()
                .is_newer_than(before, after),
            "tick_copied must not mutate LobbyState at rest"
        );
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn donate_sheet_pins_head_and_scrolls_body_with_bar_only_when_overflowing() {
        for lang in [Lang::En, Lang::De] {
            let (mut app, fonts) = crate::face::testing::layout_app();
            app.add_systems(Update, crate::lobby::scrollbars::show_when_needed);
            let state = open_state(lang);
            let kit = Kit {
                fonts: &fonts,
                m: ShellMetrics::of(Viewport::desktop(1280.0, 720.0), TextSize::M),
                language: lang,
            };
            let scrolled = Scrolled::default();
            let mut commands = app.world_mut().commands();
            let root = commands
                .spawn(Node {
                    width: px_fixed(1280.0),
                    height: px_fixed(720.0),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .id();
            sheet(&mut commands, root, &state, kit, &scrolled);
            app.world_mut().flush();
            for _ in 0..4 {
                app.update();
            }

            let world = app.world_mut();
            let (scroller, scroller_size, scroller_content, scroller_inv, scroller_rect) = world
                .query::<(
                    Entity,
                    &Scrollable,
                    &ComputedNode,
                    &bevy::ui::UiGlobalTransform,
                )>()
                .iter(world)
                .find(|(_, s, ..)| s.0 == List::Donate)
                .map(|(e, _, c, t)| {
                    (
                        e,
                        c.size(),
                        c.content_size(),
                        c.inverse_scale_factor(),
                        Rect::from_center_size(t.translation, c.size()),
                    )
                })
                .expect("donate sheet body scroller");
            assert!(
                scroller_content.y > scroller_size.y + 4.0,
                "{lang:?} at 1280x720 overflows and needs scrolling (content {} vs view {})",
                scroller_content.y,
                scroller_size.y
            );

            let (track_display, is_only_when_needed) = world
                .query::<(
                    &Scrollbar,
                    &Node,
                    Has<crate::lobby::scrollbars::OnlyWhenNeeded>,
                )>()
                .iter(world)
                .find(|(bar, ..)| bar.target == scroller)
                .map(|(_, node, own)| (node.display, own))
                .expect("donate sheet scrollbar track");
            assert!(is_only_when_needed);
            assert_eq!(
                track_display,
                Display::Flex,
                "{lang:?} at 1280x720 shows scrollbar when body overflows"
            );

            let title_text = Phrase::DonateTitle.text(lang);
            let (title_entity, title_y_before) = world
                .query::<(Entity, &Text, &bevy::ui::UiGlobalTransform)>()
                .iter(world)
                .find(|(_, text, _)| text.0 == title_text)
                .map(|(e, _, t)| (e, t.translation.y))
                .expect("donate sheet title");
            assert!(
                !is_descendant(world, title_entity, scroller),
                "header stands outside the scrolling body"
            );

            let nothing_text = Phrase::DonateNothing.text(lang);
            let privacy_text = Phrase::DonatePrivacy.text(lang);
            let nothing_entity = world
                .query::<(Entity, &Text)>()
                .iter(world)
                .find(|(_, text)| text.0 == nothing_text)
                .map(|(e, _)| e)
                .expect("DonateNothing disclaimer");
            let privacy_entity = world
                .query::<(Entity, &Text)>()
                .iter(world)
                .find(|(_, text)| text.0 == privacy_text)
                .map(|(e, _)| e)
                .expect("DonatePrivacy disclaimer");
            assert!(is_descendant(world, nothing_entity, scroller));
            assert!(is_descendant(world, privacy_entity, scroller));

            // Scroll the body all the way to the bottom: header stays pinned
            // and both legal disclaimers are reachable inside the viewport.
            let max_scroll = (scroller_content.y - scroller_size.y) * scroller_inv;
            world.get_mut::<ScrollPosition>(scroller).unwrap().y = max_scroll;
            for _ in 0..3 {
                app.update();
            }

            let world = app.world();
            let title_y_after = world
                .get::<bevy::ui::UiGlobalTransform>(title_entity)
                .unwrap()
                .translation
                .y;
            assert!(
                (title_y_after - title_y_before).abs() < 0.5,
                "header must stay fixed when body scrolls ({title_y_before} -> {title_y_after})"
            );
            for (name, entity) in [
                ("DonateNothing", nothing_entity),
                ("DonatePrivacy", privacy_entity),
            ] {
                let c = world.get::<ComputedNode>(entity).unwrap();
                let t = world.get::<bevy::ui::UiGlobalTransform>(entity).unwrap();
                let rect = Rect::from_center_size(t.translation, c.size());
                assert!(
                    rect.min.y >= scroller_rect.min.y - 1.0
                        && rect.max.y <= scroller_rect.max.y + 1.0,
                    "{lang:?} {name} {rect:?} should be visible inside {scroller_rect:?} at bottom scroll"
                );
            }
        }

        // At 1920x1080 in English the whole sheet fits, so the bar stays hidden.
        let (mut app, fonts) = crate::face::testing::layout_app();
        app.add_systems(Update, crate::lobby::scrollbars::show_when_needed);
        let state = open_state(Lang::En);
        let kit = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(Viewport::desktop(1920.0, 1080.0), TextSize::M),
            language: baylee_client_core::Lang::En,
        };
        let scrolled = Scrolled::default();
        let mut commands = app.world_mut().commands();
        let root = commands
            .spawn(Node {
                width: px_fixed(1920.0),
                height: px_fixed(1080.0),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .id();
        sheet(&mut commands, root, &state, kit, &scrolled);
        app.world_mut().flush();
        for _ in 0..4 {
            app.update();
        }
        let world = app.world_mut();
        let scroller = world
            .query::<(Entity, &Scrollable)>()
            .iter(world)
            .find(|(_, s)| s.0 == List::Donate)
            .map(|(e, _)| e)
            .expect("donate scroller at 1920x1080");
        let track_display = world
            .query::<(&Scrollbar, &Node)>()
            .iter(world)
            .find(|(bar, _)| bar.target == scroller)
            .map(|(_, node)| node.display)
            .expect("donate scrollbar at 1920x1080");
        assert_eq!(
            track_display,
            Display::None,
            "scrollbar stays hidden when donate sheet fits at 1920x1080"
        );
    }
}
