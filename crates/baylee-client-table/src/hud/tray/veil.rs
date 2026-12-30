//! The veil over the table behind a sheet that holds the whole answer.

#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;

/// How fast the veil rises, as the rate of `1 - e^(-rate·dt)`.
///
/// Nine, against the fourteen every button in this client hovers at: 90% of
/// the way in `ln(10)/9`, about a quarter of a second. A hover answers the
/// pointer and may be quick; a veil changes the whole scene and reads as an
/// accident if it simply appears — but it has to be settled before the eye has
/// finished reading the dialog's title, and anything past a third of a second
/// is the player waiting.
///
/// It used to rise and never fall **on screen**: the dialog was a retained
/// tree that went the instant it was answered and took the veil with it, so
/// the number eased back down with nothing to draw — which was still worth
/// doing, because it is what makes the *next* question fade in from nothing
/// rather than snapping from wherever the last one stopped.
///
/// It falls on screen now. A sheet that is put away or answered outlives the
/// browser being shut, and so does its veil — [`super::TrayVeil`] is what
/// lets the dialog's teardown tell its own from the end screen's — so the
/// table lightens under a sheet that is still leaving instead of at the
/// instant it stops existing. The number did not change; what changed is
/// that there is something on screen to paint with it.
pub(super) const VEIL_RATE: f32 = 9.0;

/// How dark the veil is while the dialog stands against an edge.
const BESIDE: f32 = 0.4;

/// This dialog's veil, hung under the overlay's root.
///
/// One function and not three statements, because the marker is the whole
/// point of it. [`spawn_veil`] is called by `hud::finish` as well, so the
/// node it makes is not owned by anybody in particular; [`TrayVeil`] is what
/// says this one is the zone sheet's, and a build that spawned the veil and
/// forgot the marker would hand the end screen's darkening to this dialog's
/// teardown — which is the defect that made the marker necessary. Marking it
/// here rather than inside `spawn_veil` keeps `hud::finish` able to make one
/// that is nobody's.
pub(super) fn spawn_tray_veil(commands: &mut Commands, root: Entity) {
    let veil = spawn_veil(commands);
    commands.entity(veil).insert(TrayVeil);
    super::add_child_if_alive(commands, root, veil);
}

/// The veil over the table, and the number behind it.
///
/// One full-window node, painting [`palette::TABLE_VEIL`] at whatever fraction the
/// fade has reached, answering no click at all. `Pickable::IGNORE` is the
/// whole of W2's scope: the owner asked for darkening, not for blocking, and
/// a veil that swallowed clicks would be making a claim the model does not
/// make — [`Browser::dims_the_table`] is drawn from `locked`, and even a
/// locked question leaves the board worth *pointing* at. A click that lands
/// here falls through to `input::pointer`'s "nothing interactive" branch,
/// which clears the preview, which is what a click on the table's empty felt
/// has always done.
///
/// It is the window and not [`band_of`]'s strip, because the hand zone is the
/// one thing under it a player might otherwise still reach for, and a question
/// whose every answer is in the dialog is exactly the question the hand cannot
/// answer.
///
/// It is spawned fully clear and painted by [`dim_the_table`], which runs
/// after the rebuild in the same frame: the fade lives in [`Veil`] rather than
/// on this node, and reading it here would mean a seventeenth system parameter
/// on `sync_overlay`, which already carries sixteen.
pub(in crate::hud) fn spawn_veil(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            TableVeil,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                ..default()
            },
            BackgroundColor(veil_at(0.0)),
            ZIndex(Z_VEIL),
            Pickable::IGNORE,
        ))
        .id()
}

/// [`palette::TABLE_VEIL`] at `lit` of its alpha.
pub(super) fn veil_at(lit: f32) -> Color {
    palette::TABLE_VEIL.with_alpha(palette::TABLE_VEIL.alpha() * lit.clamp(0.0, 1.0))
}

/// Eases the veil towards where the browser says it should be, and paints it.
///
/// After `sync_overlay` deliberately, for the reason [`spawn_veil`] gives: a
/// veil spawned this frame is spawned clear, and this is what gives it its
/// colour before anything is drawn. The number itself is eased whether a veil
/// exists or not, which is what lets it fall back to nothing while there is
/// nothing on screen to fall.
///
/// `reduce_motion` takes the whole step at once, the way [`Feel`] does — the
/// veil is still drawn, it simply arrives.
pub fn dim_the_table(
    time: Res<Time>,
    duel: Res<crate::Duel>,
    bursts: Option<Res<crate::elimination::Bursts>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    mut veil: ResMut<Veil>,
    mut nodes: Query<&mut BackgroundColor, With<TableVeil>>,
) {
    let still = prefs.as_ref().is_some_and(|p| p.all().reduce_motion);
    let speed = prefs.as_ref().map_or(1., |p| p.all().motion_speed.factor());
    // A finished game darkens the table for the same reason a search does,
    // and it is the stronger case of the two: a dialog holds the whole
    // answer, and a game that is over has no answer left anywhere. The end
    // screen spawns a veil of its own and this is what paints it, so the
    // two surfaces that dim this table dim it by the same arithmetic at the
    // same rate rather than by two fades that could disagree.
    // A sheet folded to its bar is out of the way so the table can be read.
    let folded = duel.triggers.goes_unseen()
        || duel
            .trigger_sheet
            .as_ref()
            .is_some_and(|sheet| sheet.desk.folded);
    // Against an edge the dialog stands beside the table to be read with it.
    let beside = settings.is_some_and(|settings| stand::docked(&duel, &settings).is_some());
    let target = if duel.ending().is_some() {
        1.0
    } else if duel.browser.dims_the_table() && !folded {
        if beside { BESIDE } else { 1.0 }
    } else {
        0.0
    };
    let step = super::motion::exp_step(VEIL_RATE, time.delta_secs() * speed, still);
    let mut next_lit = veil.lit + (target - veil.lit) * step;
    if !still
        && duel.ending().is_some()
        && let Some(lit) = bursts
            .as_deref()
            .and_then(crate::elimination::Bursts::reveal)
    {
        next_lit = lit;
    }
    if (next_lit - target).abs() < 0.001 {
        next_lit = target;
    }
    if next_lit.to_bits() != veil.lit.to_bits() {
        veil.lit = next_lit;
    }
    let colour = BackgroundColor(veil_at(next_lit));
    for mut background in &mut nodes {
        background.set_if_neq(colour);
    }
}
