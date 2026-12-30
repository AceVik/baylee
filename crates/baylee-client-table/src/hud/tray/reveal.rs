//! The sheet arriving, being put away, and being answered.

#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;

/// How long the sheet takes to arrive.
///
/// It was the only number here when the sheet had no way out, and it stays
/// what it was: long enough to be a movement, over before a player has
/// finished looking down at it.
pub(super) const REVEAL_IN: f32 = 0.20;

/// And to be put away.
///
/// Shorter than the way in, which is [`super::motion::ZOOM_OUT`]'s rule — an
/// answer arriving and an answer being dismissed are not the same event, and
/// a dismissal that takes as long as the answer reads as reluctance. It is
/// nonetheless half as long again as that constant, because this sheet does
/// not shrink where it stands: it **travels**, the width of the window, and a
/// journey that is over in a tenth of a second is a jump.
pub(super) const REVEAL_OUT: f32 = 0.16;

/// How small the sheet is by the time it reaches the tray.
///
/// Not the button's own size. A 1020-pixel sheet folded into a 24-pixel
/// button is a ratio of 0.024, at which the last third of the movement is a dot
/// sliding along the shelf — the *sheet* has already stopped being legible as
/// one. This is the size at which it still reads as the panel that was there
/// a moment ago, arriving at the button rather than replaced by it.
pub(super) const REVEAL_FOLD: f32 = 0.08;

/// How far below its place the sheet starts, and rises through.
///
/// **Below**, not above: `bevy_ui`'s y runs downward, so the entrance writes
/// a *positive* offset that shrinks to nothing and the sheet comes up into
/// its place. A page being laid down would fall, which is the wrong reading
/// of a dialog that is being handed to the player rather than dropped in
/// front of them.
///
/// Neither way out has a use for it. Being put away is a journey and the
/// journey is the whole of its direction; being answered is a dismissal in
/// place, which is the one movement here that goes nowhere at all.
pub(super) const REVEAL_RISE: f32 = 12.0;

/// Where the sheet is in its own opening, and which way it is going.
///
/// A resource and not a component on the panel, which is where [`DrawerZoom`]
/// and [`SheetZoom`] keep the same two fields. The difference is how often
/// the thing underneath is rebuilt: this panel is despawned and written again
/// on every keystroke in its filter box, and progress kept on it would restart
/// the entrance on each one. The drawer solves that by refilling a panel it
/// keeps ([`super::ledge::drawer::sync_drawer`]'s "an open panel is kept and
/// refilled"); this sheet is a hundred rows deep and is rebuilt whole, so the
/// state is kept beside it instead.
///
/// `t` is reset rather than reversed when the direction changes, for
/// `DrawerZoom`'s reason: the two spans are different and so are the two
/// curves.
///
/// [`DrawerZoom`]: super::ledge::drawer::DrawerZoom
/// [`SheetZoom`]: super::sheet::SheetZoom
#[derive(Resource, Default)]
pub struct TrayReveal {
    /// 0 at the start of the movement, 1 at its end.
    pub(super) t: f32,
    /// Whether this is the way out — the movement at the end of which this
    /// system takes the sheet off the tree.
    pub(super) closing: bool,
    /// Whether the way out is the **tray**, recorded while the sheet is up.
    ///
    /// A sheet the player opened is *put away*, and where it goes is the
    /// button that brings it back. A sheet a **question** opened is
    /// *answered*: it has no button — the tray's is held for exactly as long
    /// as the question owns the sheet — so a flight to it would be a
    /// movement towards a door the player was not allowed through, and
    /// `hud::motion`'s own rule says a dismissal is not a journey.
    ///
    /// Recorded when the sheet is built and not when it closes, because by
    /// then the browser is shut and a shut browser answers `for_choice` with
    /// false. It is the sheet's provenance, and the sheet is what is moving.
    pub(super) to_tray: bool,
}

impl TrayReveal {
    /// Sends a standing sheet on its way out.
    ///
    /// Takes `showing` rather than reading the sheet itself, because the one
    /// thing this must not do is start a second flight on a sheet that is
    /// already in the air: the browser is shut for every frame of the way
    /// out, so a `closing` written unconditionally would hold `t` at nought
    /// and the sheet would hang over the tray for ever.
    pub(super) fn send_away(&mut self, showing: bool) {
        if showing {
            self.closing = true;
            self.t = 0.0;
        }
    }

    /// Starts, or keeps, the entrance of a sheet that is being built.
    ///
    /// A sheet that was on its way out cannot be caught and turned round: its
    /// `t` runs on the closing span and against the closing curve. So it goes,
    /// and a fresh one opens in its place on the same frame — from the
    /// beginning, because what the player asked for is the sheet arriving and
    /// not the last two frames of it. A rebuild of a sheet that is simply
    /// *standing* keeps its `t`, which is what stops every keystroke in the
    /// filter box replaying the entrance.
    pub(super) fn arrives(&mut self, fresh: bool, to_tray: bool) {
        if self.closing || fresh {
            self.t = 0.0;
        }
        self.closing = false;
        self.to_tray = to_tray;
    }
}

/// The sheet's entrance, its flight into the tray, and the despawn at the end
/// of one.
///
/// After [`sync_tray`] deliberately. `sync_tray` is what decides that the
/// sheet is leaving — it writes [`TrayReveal::closing`] instead of despawning
/// — and if this ran first, a sheet reopened on the frame its `t` reached 1
/// would be despawned here and rebuilt there, both of them acting on the same
/// entity in one frame. The despawn is here and not there for
/// [`super::ledge::drawer::zoom_the_drawer`]'s reason: a sheet on its way out
/// has outlived the question it was about, and `sync_tray` has already
/// written the reading that says so.
///
/// The flight is one interpolation of two things at once. The panel's centre
/// travels to [`super::ledge::tray::zones_button_centre`] and its scale falls
/// to [`REVEAL_FOLD`] — a `UiTransform` scales about the node's own centre, so
/// moving that centre onto the button's is the whole of "it went in there".
/// Both are read off the panel's own `Node`, which is where a drag has just
/// written the sheet's position; nothing here asks a `ComputedNode`, so there
/// is no logical-versus-physical question to get wrong.
#[allow(clippy::too_many_arguments)] // a Bevy system
pub fn reveal_tray(
    mut commands: Commands,
    time: Res<Time>,
    prefs: Res<crate::prefs::Prefs>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    strip: Option<Res<super::StripRevision>>,
    mut reveal: ResMut<TrayReveal>,
    mut panels: Query<(&Node, &mut UiTransform), With<TrayPanel>>,
    // The same two queries [`sync_tray`] tears the sheet down with, and
    // deliberately the same handle: what this despawns at the end of a
    // flight is exactly what that despawns on a rebuild, and two signatures
    // naming the same pair of nodes differently is how one of them comes to
    // be missing a node. `Or<(With<TrayBand>, With<TrayVeil>)>` says it in
    // one query and is `clippy::type_complexity`; two bare queries say it in
    // two and are an eighth argument. This says it in none of its own.
    tree: TrayTree,
) {
    if panels.is_empty() {
        return;
    }
    let still = prefs.all().reduce_motion;
    let span = if reveal.closing {
        REVEAL_OUT
    } else {
        REVEAL_IN
    };
    let next_t = super::motion::step(reveal.t, span, time.delta_secs(), still);
    if next_t.to_bits() != reveal.t.to_bits() {
        reveal.t = next_t;
    }
    if reveal.closing && next_t >= 1.0 {
        for entity in tree.panel.iter().chain(tree.veil.iter()) {
            commands.entity(entity).try_despawn();
        }
        return;
    }

    let band = band_of(&windows, ui.as_deref());
    let controls = strip.map_or_else(default, |strip| strip.built);
    let target = super::ledge::tray::zones_button_centre(band, controls);
    // Ease-out on the way in, ease-*in* on the way out: a thing arriving
    // slows into place and a thing leaving gathers speed, which is the same
    // pair `motion::opening` and `motion::shutting` are.
    let eased = if reveal.closing {
        next_t * next_t
    } else {
        1.0 - (1.0 - next_t).powi(3)
    };
    for (node, mut transform) in &mut panels {
        let (scale, travel, drop) = match (reveal.closing, reveal.to_tray) {
            // Put away: it folds down to [`REVEAL_FOLD`] and its middle
            // travels onto the tray button's.
            (true, true) => {
                let here = centre_of(node, band);
                (
                    1.0 - (1.0 - REVEAL_FOLD) * eased,
                    (target - here) * eased,
                    0.0,
                )
            }
            // Answered: it goes where it stands. `motion::shutting`'s range
            // exactly, because this *is* a dismissal and the drawer's is the
            // movement it should read like.
            (true, false) => (super::motion::shutting(next_t), Vec2::ZERO, 0.0),
            // Arriving, either way. One entrance, because a sheet is a sheet
            // however it was asked for, and a player who saw two would be
            // learning a distinction the interface does not otherwise make.
            (false, _) => (
                0.965 + 0.035 * eased,
                Vec2::ZERO,
                (1.0 - eased) * REVEAL_RISE,
            ),
        };
        let next_scale = Vec2::splat(scale);
        let next_translation = Val2::new(px(travel.x), px(travel.y + drop));
        if transform.scale != next_scale {
            transform.scale = next_scale;
        }
        if transform.translation != next_translation {
            transform.translation = next_translation;
        }
    }
}

/// The middle of the sheet, in the same coordinates the tray's button is
/// measured in.
///
/// The `Node`'s four numbers are `Val::Px` because `Placement` is written
/// there in pixels; anything else means the sheet has not been placed yet,
/// and falling back to the middle of the band is a flight that starts from
/// where a sheet with no placement would be drawn.
pub(super) fn centre_of(node: &Node, band: (f32, f32)) -> Vec2 {
    let px_of = |v: Val, or: f32| if let Val::Px(n) = v { n } else { or };
    let width = px_of(node.width, Placement::DEFAULT_W);
    let height = px_of(node.height, Placement::DEFAULT_H);
    Vec2::new(
        px_of(node.left, (band.0 - width) / 2.0) + width / 2.0,
        px_of(node.top, (band.1 - height) / 2.0) + height / 2.0,
    )
}
