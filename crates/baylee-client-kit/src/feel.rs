//! How a control answers the pointer: it leans towards it, gives way under a
//! press, flares when clicked, and a control a rebuild stands up where the
//! pointer was carries on from there.
//!
//! Moved out of `ambience`, which keeps the ambient surface, the click flare's
//! system (it lights the shell's sheen) and re-exports everything here. The
//! player's "reduce motion" reaches these systems as [`ReduceMotion`], which
//! the client keeps equal to the setting.

use bevy::picking::hover::{Hovered, PickingInteraction};
use bevy::prelude::*;
use bevy::ui::{Pressed, UiTransform};

use crate::elevation::elevation_control_at;
use crate::focus::Stop;
use crate::motion::ReduceMotion;

/// How fast a button reaches the state the pointer is asking for.
///
/// Exponential like the table's `glide` and for the same reason: it is
/// frame-rate independent, and a small correction does not take as long as a
/// large one. 18 is about 120 ms to settle, which is under the ~150 ms where
/// a control starts feeling sluggish and over the ~60 ms where it reads as an
/// instant snap.
///
/// Shared rather than restated: the slip under the hover preview
/// (the HUD's `slip`) answers a pointer too, and a second 18 written out
/// there would be the same decision in two places.
pub const FEEL_RATE: f32 = 18.0;

/// How much an ordinary button grows under the pointer, and gives way under a
/// press — 2.5% either way.
///
/// A *share* and not two scales, because the two were always ±0.025 and a pair
/// of numbers that must mirror each other is a pair that can stop mirroring.
/// It is [`Feel::lift`]'s default rather than the only value: a control small
/// enough to be one mark — a mana pip is 21 px of disc — moves 2.5% by half a
/// pixel, which is a movement nobody sees.
pub const BUTTON_LIFT: f32 = 0.025;

/// Where the client runs the click flare (`ambience::click_pulse`, which
/// lights the shell's sheen): the kit orders its own systems around it.
#[derive(SystemSet, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PulseSystems;

/// How far a hovered button is lightened towards white, and a pressed one
/// darkened. Small on purpose: the tone still has to read as the same button.
pub const HOVER_LIFT: f32 = 0.16;
/// How far a pressed button is darkened; see [`HOVER_LIFT`].
pub const PRESS_SINK: f32 = 0.10;

/// A button that answers the pointer.
///
/// It carries the tone it was built with rather than reading it back off the
/// node: the animation writes to [`BackgroundColor`] every frame, so after
/// one hover the node's own colour is no longer the colour it started with.
#[derive(Component, Clone, Copy)]
#[require(PickingInteraction)]
pub struct Feel {
    /// The colour the button rests at.
    pub base: Color,
    /// Where the pointer takes it, when lifting [`Self::base`] towards white
    /// is not the answer.
    ///
    /// [`shade`] mixes the channels towards white and **keeps the alpha**, so
    /// a control that rests at `Color::NONE` is lifted to a brighter nothing
    /// and never answers the pointer at all. That is not a hypothetical: a
    /// step tile the standing orders skip has no ground, and its hover is the
    /// ground a click would give it. So the hot end is stated where it cannot
    /// be derived, and derived everywhere else.
    pub hot: Option<Color>,
    /// How far into the hovered state it currently is, 0 to 1. Negative
    /// values are the pressed side, so one number carries both.
    pub warmth: f32,
    /// How far the pointer also *moves* it: the share it grows by under a
    /// hover, and gives way by under a press.
    ///
    /// [`BUTTON_LIFT`] for a button, which is a small object a pointer can
    /// lift. **Zero** where the control is a *line of writing*: growing a row
    /// grows the sentence on it, and a paragraph that changes size under the
    /// pointer is the one thing a reader cannot read past.
    ///
    /// A number rather than the flag it was, because the two ends of that flag
    /// are not the whole range. A mana pip is a disc 21 px across and the
    /// **whole** of its control — there is no sentence beside it to disturb
    /// and nothing to reflow — so it is the case that wants a *larger*
    /// movement than a button's, and with a flag the only way to say that was
    /// another constant read by one call site.
    pub lift: f32,
}

impl Feel {
    /// A button resting at `base`, hovering a shade lighter.
    #[must_use]
    pub fn new(base: Color) -> Self {
        Self {
            base,
            hot: None,
            warmth: 0.0,
            lift: BUTTON_LIFT,
        }
    }

    /// A button resting at `base` and hovering all the way to `hot`.
    #[must_use]
    pub fn rising_to(base: Color, hot: Color) -> Self {
        Self {
            base,
            hot: Some(hot),
            warmth: 0.0,
            lift: BUTTON_LIFT,
        }
    }

    /// The same, for a control the pointer may light but must not move.
    #[must_use]
    pub fn tinting_to(base: Color, hot: Color) -> Self {
        Self {
            lift: 0.0,
            ..Self::rising_to(base, hot)
        }
    }

    /// The same again, moving by a share the caller states.
    #[must_use]
    pub fn lifting(base: Color, hot: Color, lift: f32) -> Self {
        Self {
            lift,
            ..Self::rising_to(base, hot)
        }
    }
}

/// Optional border color interpolation paired with [`Feel`].
#[derive(Component, Clone, Copy, Debug)]
pub struct FeelBorder {
    /// Resting border color.
    pub rest: Color,
    /// Hovered border color.
    pub hot: Color,
    /// Pressed border color.
    pub press: Color,
}

/// Optional control shadow elevation interpolation paired with [`Feel`]:
/// lifts the drop shadow subtly under hover and settles it closer under press.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct FeelShadow;

/// Stationary optical click/press pulse for controls whose size and position
/// must never change (`Feel::lift == 0.0`, without [`FeelShadow`]).
///
/// Pressing or clicking surges [`Self::energy`] to `1.0`, flaring the surface,
/// border rim, and a centered zero-offset halo in place, then exponentially
/// decays back to `0.0` with zero per-frame ECS mutations at rest.
#[derive(Component, Clone, Copy, Debug)]
pub struct ClickPulse {
    /// Luminous peak surface colour on press/click.
    pub flash_bg: Color,
    /// Luminous peak border colour on press/click.
    pub flash_border: Color,
    /// Centered zero-offset radial halo colour (`alpha` scaled by `energy`).
    pub halo: Color,
    /// Whether resting [`BoxShadow`] keeps the shell's `surfaces::elevation_control`.
    pub keep_elevation: bool,
    /// Current pulse intensity in `0.0..=1.0`.
    pub energy: f32,
    /// Whether the control was pressed on the previous frame.
    pub was_pressed: bool,
}

impl ClickPulse {
    /// Stationary luminous click pulse for a primary action button.
    #[must_use]
    pub const fn primary() -> Self {
        Self {
            flash_bg: Color::srgb(0.24, 0.56, 0.78),
            flash_border: Color::srgb(0.76, 0.95, 1.0),
            halo: Color::srgba(0.38, 0.84, 0.98, 0.52),
            keep_elevation: true,
            energy: 0.0,
            was_pressed: false,
        }
    }

    /// Stationary luminous click pulse for a secondary glass/control button.
    #[must_use]
    pub const fn secondary() -> Self {
        Self {
            flash_bg: Color::srgba(0.16, 0.30, 0.42, 0.94),
            flash_border: Color::srgb(0.62, 0.90, 0.96),
            halo: Color::srgba(0.34, 0.78, 0.86, 0.42),
            keep_elevation: true,
            energy: 0.0,
            was_pressed: false,
        }
    }

    /// Stationary luminous click pulse for a warm gold CTA button.
    #[must_use]
    pub const fn gold() -> Self {
        Self {
            flash_bg: Color::srgb(0.72, 0.56, 0.24),
            flash_border: Color::srgb(1.0, 0.92, 0.66),
            halo: Color::srgba(0.96, 0.78, 0.34, 0.48),
            keep_elevation: true,
            energy: 0.0,
            was_pressed: false,
        }
    }

    /// Stationary luminous click pulse for a destructive / sign-out button.
    #[must_use]
    pub const fn danger() -> Self {
        Self {
            flash_bg: Color::srgb(0.68, 0.22, 0.26),
            flash_border: Color::srgb(1.0, 0.72, 0.74),
            halo: Color::srgba(0.92, 0.34, 0.38, 0.46),
            keep_elevation: true,
            energy: 0.0,
            was_pressed: false,
        }
    }

    /// Stationary luminous click pulse for a transparent ghost button.
    #[must_use]
    pub const fn ghost() -> Self {
        Self {
            flash_bg: Color::srgba(0.18, 0.34, 0.44, 0.72),
            flash_border: Color::srgba(0.58, 0.88, 0.96, 0.85),
            halo: Color::srgba(0.34, 0.78, 0.88, 0.36),
            keep_elevation: false,
            energy: 0.0,
            was_pressed: false,
        }
    }

    /// Stationary luminous click pulse derived from a custom button accent
    /// colour (e.g., community pills, donation card, utility buttons).
    #[must_use]
    pub fn accent(accent: Color, keep_elevation: bool) -> Self {
        let flash_bg = blend(Color::srgba(0.10, 0.17, 0.24, 0.94), accent, 0.42);
        let flash_border = lighter(accent, 0.38).with_alpha(0.98);
        let halo = accent.with_alpha(0.46);
        Self {
            flash_bg,
            flash_border,
            halo,
            keep_elevation,
            energy: 0.0,
            was_pressed: false,
        }
    }

    /// Stationary luminous click pulse for a compact dialog `×` close button
    /// or inline/chip hyperlink.
    #[must_use]
    pub const fn subtle(flash_bg: Color, flash_border: Color, halo: Color) -> Self {
        Self {
            flash_bg,
            flash_border,
            halo,
            keep_elevation: false,
            energy: 0.0,
            was_pressed: false,
        }
    }
}

/// Stable logical identity for a [`ClickPulse`] control so active click flares
/// survive full UI rebuilds (for example when clicking a Login button parks a
/// text field's caret or toggles a corner switch).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PulseKey(pub u64);

/// Remembers in-flight [`ClickPulse`] energies across UI tree rebuilds and
/// decays them quietly to zero with zero allocations or writes at rest.
#[derive(Resource, Default, Debug)]
pub struct ClickPulseMemory {
    active: Vec<(u64, f32)>,
}

impl ClickPulseMemory {
    /// Whether no flare is in flight: read before borrowing it mutably, which
    /// would mark the resource changed at rest.
    #[must_use]
    pub fn is_idle(&self) -> bool {
        self.active.is_empty()
    }

    /// Triggers a full-energy stationary click pulse for logical control `key`.
    pub fn trigger(&mut self, key: u64) {
        if let Some((_, energy)) = self.active.iter_mut().find(|(k, _)| *k == key) {
            *energy = 1.0;
        } else {
            if self.active.len() >= 16 {
                self.active.remove(0);
            }
            self.active.push((key, 1.0));
        }
    }

    /// Records the current energy of a live control so a rebuild mid-pulse
    /// resumes smoothly rather than vanishing.
    pub fn record(&mut self, key: u64, energy: f32) {
        if energy <= 0.004 {
            if let Some(pos) = self.active.iter().position(|(k, _)| *k == key) {
                self.active.swap_remove(pos);
            }
            return;
        }
        if let Some((_, stored)) = self.active.iter_mut().find(|(k, _)| *k == key) {
            *stored = stored.max(energy);
        } else {
            if self.active.len() >= 16 {
                self.active.remove(0);
            }
            self.active.push((key, energy));
        }
    }

    /// The energy remembered for `key`, zero when there is none.
    #[must_use]
    pub fn get(&self, key: u64) -> f32 {
        self.active
            .iter()
            .find(|(k, _)| *k == key)
            .map_or(0.0, |(_, e)| *e)
    }

    /// Lets every remembered flare fade by `factor`, or forgets them all when
    /// motion is off.
    pub fn decay(&mut self, factor: f32, still: bool) {
        if self.active.is_empty() {
            return;
        }
        if still {
            self.active.clear();
            return;
        }
        for (_, energy) in &mut self.active {
            *energy *= factor;
        }
        self.active.retain(|(_, energy)| *energy >= 0.004);
    }
}

/// What the pointer made of the controls it was on, by focus stop: this
/// run's of [`feel`] and the last one's, for the control a rebuild draws in
/// the place of one of them. Written only while the pointer is on a control.
#[derive(Resource, Default, Debug)]
pub struct Held {
    last: Vec<(Stop, f32, f32)>,
    now: Vec<(Stop, f32, f32)>,
}

impl Held {
    fn idle(&self) -> bool {
        self.last.is_empty() && self.now.is_empty()
    }

    /// A new run: what this one kept is what the next one carries on from.
    fn turn(&mut self) {
        std::mem::swap(&mut self.last, &mut self.now);
        self.now.clear();
    }

    fn of(kept: &[(Stop, f32, f32)], stop: Stop) -> Option<(f32, f32)> {
        kept.iter()
            .find(|(held, ..)| *held == stop)
            .map(|&(_, warmth, target)| (warmth, target))
    }

    /// The warmth and the pointer's pull the control under `stop` had at
    /// the last run, if the pointer was on it.
    fn carried(&self, stop: Stop) -> Option<(f32, f32)> {
        Self::of(&self.last, stop)
    }

    /// The same as it stands now: at this run, else at the last one.
    fn standing(&self, stop: Stop) -> Option<(f32, f32)> {
        Self::of(&self.now, stop).or_else(|| self.carried(stop))
    }

    /// Notes a control the pointer is on.
    fn keep(&mut self, stop: Stop, warmth: f32, target: f32) {
        self.now.push((stop, warmth, target));
    }
}

/// Leans a hovered button towards the pointer and lets a pressed one give
/// way.
///
/// One system for every button in the client, driven by
/// [`PickingInteraction`] — which bevy maintains for anything the pointer can
/// hit, so a button gets this by carrying [`Feel`] and nothing else. Doing it
/// per screen would mean every new screen forgetting it once.
///
/// A face the pointer cannot hit itself (`Pickable::IGNORE`: the kit's
/// controls put the press on a hit area around the face, `shellkit::controls::hit`)
/// answers its parent's interaction: the hit area is what the pointer is
/// over, and the face is what moves. Before this the kit's buttons, chips
/// and segments carried a `Feel` that never felt anything (owner, 09.10.).
///
/// A screen is rebuilt from its state, so a press and every answer draw a
/// new control where the old one stood: a fresh `Feel` at rest, with nothing
/// known about the pointer until picking has seen the new entity a frame
/// later. The button just pressed went dark and warmed up again, at every
/// press and every answer (owner, 04.12.2026: the Daily page flickers). A
/// control that stands up under the focus stop the pointer was on at the
/// last run therefore carries on from there ([`Held`]); what picking says a
/// frame later decides from then on, so one that stood up elsewhere cools.
/// Where the rebuild runs after this system, [`warm_the_new`] paints the new
/// control on the frame it appears.
#[allow(clippy::type_complexity)] // one row per button, and the parent's state
pub fn feel(
    time: Res<Time>,
    reduce: Option<Res<ReduceMotion>>,
    mut buttons: Query<(
        &mut Feel,
        Option<&PickingInteraction>,
        Option<&Hovered>,
        Has<Pressed>,
        Option<&Pickable>,
        Option<&ChildOf>,
        Option<&Stop>,
        &mut BackgroundColor,
        &mut UiTransform,
        Option<(&FeelBorder, &mut BorderColor)>,
        Option<(&FeelShadow, &mut BoxShadow)>,
    )>,
    held: Query<(
        Option<&PickingInteraction>,
        Option<&Hovered>,
        Has<Pressed>,
        Option<&Stop>,
    )>,
    mut carried: Option<ResMut<Held>>,
) {
    if let Some(carried) = carried.as_mut()
        && !carried.idle()
    {
        carried.turn();
    }
    let still = ReduceMotion::on(reduce.as_deref());
    let raw_dt = time.delta_secs();
    let dt = if raw_dt.is_finite() {
        raw_dt.clamp(0.0, 0.1)
    } else {
        0.0
    };
    let step = if still {
        1.0
    } else {
        1.0 - (-FEEL_RATE * dt).exp()
    };
    for (
        mut feel,
        own,
        own_hovered,
        own_pressed,
        pickable,
        parent,
        own_stop,
        mut colour,
        mut transform,
        border_opt,
        shadow_opt,
    ) in &mut buttons
    {
        let ignored = pickable.is_some_and(|p| !p.is_hoverable && !p.should_block_lower);
        let (interaction, hovered, pressed, stop) = if ignored {
            parent
                .and_then(|p| held.get(p.parent()).ok())
                .map_or((None, false, false, None), |(p, h, pr, stop)| {
                    (p, h.is_some_and(Hovered::get), pr, stop)
                })
        } else {
            (
                own,
                own_hovered.is_some_and(Hovered::get),
                own_pressed,
                own_stop,
            )
        };
        let mut target = if pressed || matches!(interaction, Some(PickingInteraction::Pressed)) {
            -1.0
        } else if hovered || matches!(interaction, Some(PickingInteraction::Hovered)) {
            1.0
        } else {
            0.0
        };
        // A control just stood up where the pointer was: picking has not
        // seen it yet, and it goes on as the one it replaces stood.
        if feel.is_added()
            && let Some((warmth, towards)) = stop
                .zip(carried.as_deref())
                .and_then(|(stop, carried)| carried.carried(*stop))
        {
            feel.warmth = warmth;
            if target == 0.0 {
                target = towards;
            }
        }
        // `is_changed` and not `is_added`: a control whose resting tone was
        // changed in place (the report's boxes, `report::form::retick`) has
        // to be painted again although the pointer never moved.
        let settled = (feel.warmth - target).abs() < f32::EPSILON;
        if settled && !feel.is_changed() {
            keep(&mut carried, stop, feel.warmth, target);
            continue;
        }
        if !settled {
            let mut next_warmth = feel.warmth + (target - feel.warmth) * step;
            if (next_warmth - target).abs() < 0.001 {
                next_warmth = target;
            }
            if next_warmth.to_bits() != feel.warmth.to_bits() {
                feel.warmth = next_warmth;
            } else if !feel.is_changed() {
                keep(&mut carried, stop, feel.warmth, target);
                continue;
            }
        }
        keep(&mut carried, stop, feel.warmth, target);
        paint(&feel, &mut colour, &mut transform, border_opt, shadow_opt);
    }
}

/// Notes a control the pointer is on, for the one a rebuild puts there.
fn keep(carried: &mut Option<ResMut<Held>>, stop: Option<&Stop>, warmth: f32, target: f32) {
    if target != 0.0
        && let Some(stop) = stop
        && let Some(carried) = carried.as_mut()
    {
        carried.keep(*stop, warmth, target);
    }
}

/// Draws a control as warm as its [`Feel`] says; writes what differs.
fn paint(
    feel: &Feel,
    colour: &mut Mut<BackgroundColor>,
    transform: &mut Mut<UiTransform>,
    border_opt: Option<(&FeelBorder, Mut<BorderColor>)>,
    shadow_opt: Option<(&FeelShadow, Mut<BoxShadow>)>,
) {
    let hot = feel.warmth.max(0.0);
    let cold = (-feel.warmth).max(0.0);
    // Hover never grows a control's scale (preventing edge-hover flicker);
    // only a press sinks the face slightly inward.
    let scale = Vec2::splat(1.0 - feel.lift * cold);
    if transform.scale != scale {
        transform.scale = scale;
    }
    // The press is a shade either way; only the hover has two readings,
    // and a stated hot end is interpolated in all four channels so an
    // alpha of zero can rise out of nothing.
    let resting = match feel.hot {
        Some(target) => blend(feel.base, target, hot),
        None => shade(feel.base, HOVER_LIFT * hot),
    };
    let next = shade(resting, -PRESS_SINK * cold);
    colour.set_if_neq(BackgroundColor(next));
    if let Some((fb, mut border)) = border_opt {
        let b_hover = blend(fb.rest, fb.hot, hot);
        let b_next = blend(b_hover, fb.press, cold);
        border.set_if_neq(BorderColor::all(b_next));
    }
    if let Some((_, mut shadow)) = shadow_opt {
        shadow.set_if_neq(elevation_control_at(feel.warmth));
    }
}

/// Paints the controls a rebuild has just stood up as the pointer left the
/// ones they replace, on the frame they appear: [`feel`] has run by then (the
/// lobby draws its tree after it) and would find them a frame late, one
/// frame in which the control under the pointer stood at rest.
#[allow(clippy::type_complexity)] // one row per new button, and its hit area's stop
pub fn warm_the_new(
    carried: Option<Res<Held>>,
    mut fresh: Query<
        (
            &mut Feel,
            Option<&Pickable>,
            Option<&ChildOf>,
            Option<&Stop>,
            &mut BackgroundColor,
            &mut UiTransform,
            Option<(&FeelBorder, &mut BorderColor)>,
            Option<(&FeelShadow, &mut BoxShadow)>,
        ),
        Added<Feel>,
    >,
    stops: Query<&Stop>,
) {
    let Some(carried) = carried.filter(|carried| !carried.idle()) else {
        return;
    };
    for (mut feel, pickable, parent, own_stop, mut colour, mut transform, border_opt, shadow_opt) in
        &mut fresh
    {
        let ignored = pickable.is_some_and(|p| !p.is_hoverable && !p.should_block_lower);
        let stop = if ignored {
            parent.and_then(|p| stops.get(p.parent()).ok())
        } else {
            own_stop
        };
        let Some((warmth, _)) = stop.and_then(|stop| carried.standing(*stop)) else {
            continue;
        };
        feel.warmth = warmth;
        paint(&feel, &mut colour, &mut transform, border_opt, shadow_opt);
    }
}

/// Lightens (positive) or darkens (negative) a colour, keeping its alpha.
///
/// Mixing towards white rather than scaling the channels: scaling a colour
/// that is already at 1.0 in one channel shifts its hue, and the accent green
/// turning yellow under the pointer is exactly the kind of thing nobody can
/// name but everybody sees.
pub fn shade(base: Color, by: f32) -> Color {
    let mut rgba = base.to_srgba();
    let towards = if by >= 0.0 { 1.0 } else { 0.0 };
    let amount = by.abs();
    rgba.red += (towards - rgba.red) * amount;
    rgba.green += (towards - rgba.green) * amount;
    rgba.blue += (towards - rgba.blue) * amount;
    rgba.into()
}

/// `base` lightened by `by` towards white, alpha kept: the hover a stated
/// hot end names when [`Feel::new`]'s own lift is not the one wanted.
#[must_use]
pub fn lighter(base: Color, by: f32) -> Color {
    shade(base, by)
}

/// `from` at `t` of the way to `to`, **alpha included**.
///
/// The one difference from [`shade`] that matters: a control resting at
/// `Color::NONE` has to be able to rise out of nothing, and an interpolation
/// that kept the alpha could never do it.
pub fn blend(from: Color, to: Color, t: f32) -> Color {
    let (a, b) = (from.to_srgba(), to.to_srgba());
    Srgba {
        red: a.red + (b.red - a.red) * t,
        green: a.green + (b.green - a.green) * t,
        blue: a.blue + (b.blue - a.blue) * t,
        alpha: a.alpha + (b.alpha - a.alpha) * t,
    }
    .into()
}
