//! The arrangement switcher (DESIGN-v8 §2): which arrangement is in effect
//! at this table, the pill in the top-left corner that says so, the menu it
//! opens, and the two keys (`P`, `Shift+P`).
//!
//! What an arrangement *is* lives in `baylee_client_core::layout::arrangement`:
//! an arm of `TableLayout::arranged` and a camera pose. This module only
//! decides which one stands, from this game's switch, the device's memory for
//! the seat count and its default (§2.6), and draws the control that changes
//! it. A switch writes [`Duel::arrangement`] and the layout is seated again
//! through [`crate::rebuild_board`], the one door every card's `Motion`
//! target comes out of — nothing here positions a table object.

use crate::ui_button::UiButton;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::tableview::{Arrangement, TableFrame, TableView};
use bevy::prelude::*;
use bevy::ui::{ShadowStyle, UiTransform};

use crate::ambience::Feel;
use crate::hud::{CORNER_BUTTON, EDGE, UiFonts, btn_radius, motion, palette, tf, tf_bold};
use crate::{Duel, DuelPhase};

/// The window and the table the arrangements are offered for, measured once
/// a frame by [`choose`].
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct ArrangementFrame {
    /// The window's class, once a window has been seen.
    pub frame: Option<TableFrame>,
    /// Seats at the table, mine included; zero before the first view.
    pub seats: usize,
    /// Seconds left of the pill's flash after a `Shift+P` (§2.3: 1.2 s).
    pub flash: f32,
    /// The window's logical height: a short one gets a menu without the
    /// one-line descriptions, so its eight rows still fit.
    pub height: f32,
    /// Omit the label when it would push the whole ring away from the camera.
    pub compact_pill: bool,
    /// The rules fix the seating at an Emperor table.
    pub formation: bool,
}

impl ArrangementFrame {
    /// The class, a wide window until one has been seen.
    #[must_use]
    pub fn class(&self) -> TableFrame {
        self.frame.unwrap_or(TableFrame::Wide)
    }

    /// Whether the switcher is offered at all: wherever more than one
    /// arrangement is — from three seats, and at a duel off a phone, where
    /// the ring has the free table beside it (§0; the owner, 16.12.2026).
    #[must_use]
    pub fn switchable(&self) -> bool {
        // Asked every frame at every table: a second offered one is
        // enough, and nothing is gathered to count them.
        let frame = self.class();
        !self.formation
            && self.seats >= 2
            && Arrangement::ALL
                .into_iter()
                .filter(|a| a.offered(self.seats, frame).is_ok())
                .nth(1)
                .is_some()
    }
}

/// How long the pill flashes the new name after `Shift+P` (§2.3).
pub const FLASH_SECS: f32 = 1.2;

mod regroup;
pub use regroup::Regroup;
pub(crate) use regroup::{roster, seat};

/// Chairs on the felt. A reader who is out no longer occupies a mat.
#[must_use]
pub fn seat_count(duel: &Duel) -> usize {
    duel.view.as_ref().map_or(0, |view| {
        duel.settled_layout()
            .map_or(view.seats.len(), |layout| layout.slots.len())
    })
}

/// The arrangement chosen at a table of `seats`, before the offer is asked:
/// this game's switch, else the device's memory for the count, else its
/// default (§2.6's reading order).
#[must_use]
pub fn chosen(duel: &Duel, table: &TableView, seats: usize) -> Arrangement {
    if duel.view.as_ref().is_some_and(|v| v.archenemy().is_some()) {
        return Arrangement::Ring;
    }
    duel.arrangement_game.unwrap_or_else(|| table.chosen(seats))
}

/// The arrangement in effect: [`chosen`], refused to the ring where it is not
/// offered, and the Turntable with rows resolved once per table and held
/// (the latch), so a resize never flips it in the middle of a game.
#[must_use]
pub fn in_effect(
    duel: &Duel,
    table: &TableView,
    seats: usize,
    frame: TableFrame,
) -> (Arrangement, Option<(Arrangement, usize, Arrangement)>) {
    if duel.emperor().is_some() {
        return (Arrangement::Ring, None);
    }
    let chosen = chosen(duel, table, seats);
    if chosen.offered(seats, frame).is_err() {
        return (Arrangement::Ring, None);
    }
    if let Some(latch) = duel.arrangement_latch
        && latch.0 == chosen
        && latch.1 == seats
    {
        return (latch.2, Some(latch));
    }
    let resolved = chosen.resolve(seats, frame);
    (resolved, Some((chosen, seats, resolved)))
}

/// Decides the arrangement in effect, once a frame, and seats the table
/// again when it changed. Before `track_canvas`, so a switch and a resize on
/// the same frame are one rebuild apart, not two frames.
pub fn choose(
    windows: Query<&Window>,
    (ui, input): (
        Option<Res<UiScale>>,
        Option<Res<crate::shellkit::InputClass>>,
    ),
    settings: Option<Res<crate::settings::ClientSettings>>,
    time: Res<Time>,
    mut duel: ResMut<Duel>,
    mut measured: ResMut<ArrangementFrame>,
) {
    let window = windows
        .single()
        .ok()
        .map(|w| crate::hud::scale::space(w, ui.as_deref()));
    let frame = window.map(|w| TableFrame::of(w.x, w.y));
    let seats = seat_count(&duel);
    let height = window.map_or(0.0, |w| w.y);
    let compact_pill = window.is_some_and(pictogram_alone);
    let formation = duel.emperor().is_some();
    if measured.frame != frame
        || measured.formation != formation
        || measured.seats != seats
        || (measured.height - height).abs() > 0.5
        || measured.compact_pill != compact_pill
    {
        measured.frame = frame;
        measured.formation = formation;
        measured.seats = seats;
        measured.height = height;
        measured.compact_pill = compact_pill;
    }
    if measured.flash > 0.0 {
        measured.flash = (measured.flash - time.delta_secs()).max(0.0);
    }
    let table = settings.as_deref().map_or_default(|s| s.table);
    if duel.follow != table.follow {
        duel.follow = table.follow;
        if !table.follow {
            duel.follow_pending = None;
        }
    }
    let finger = input.is_some_and(|input| *input == crate::shellkit::InputClass::Touch);
    let two = finger && !table.one_tap_lands;
    if duel.lands_take_two != two {
        duel.lands_take_two = two;
    }
    if duel.control_follow_off == table.follow_control {
        duel.control_follow_off = !table.follow_control;
    }
    let payment = match settings.as_deref().map_or_default(|s| s.mana_payment) {
        baylee_client_core::tableview::ManaPayment::Net => baylee_ai::mana::Payment::Net,
        baylee_client_core::tableview::ManaPayment::Heuristic => {
            baylee_ai::mana::Payment::Heuristic
        }
    };
    if duel.mana_payment != payment {
        duel.mana_payment = payment;
    }
    let (effective, latch) = in_effect(&duel, &table, seats, measured.class());
    if duel.arrangement_latch != latch {
        duel.arrangement_latch = latch;
    }
    // The free table's placements for this seat count, as this device keeps
    // them — not while a board is held: the hand holding it writes them
    // back when it lets go (`free::hold_the_boards`).
    let boards = table.free.at(seats);
    let placed =
        duel.free.hold.is_none() && (duel.free.boards != boards || duel.free.seats != seats);
    if placed {
        duel.free.boards = boards;
        duel.free.seats = seats;
    }
    // Arranging is the free table's, at a table being played.
    if duel.free.arranging && (effective != Arrangement::Free || duel.ending().is_some()) {
        duel.free.stop();
    }
    if duel.arrangement != effective {
        duel.arrangement = effective;
        crate::rebuild_board(&mut duel);
    } else if placed && effective == Arrangement::Free {
        crate::free::relay(&mut duel);
    }
    // Read before it is taken: `mem::take` through the `ResMut` would mark
    // the duel changed on every frame, and half the HUD rebuilds on that.
    if duel.arrangement_menu_asked {
        duel.arrangement_menu_asked = false;
        if duel.arrangement_menu.is_none()
            && let Some(settings) = settings.as_deref()
        {
            toggle_menu(&mut duel, settings, seats);
        }
    }
    // A menu open at a table that has become a duel has nothing to offer.
    if duel.arrangement_menu.is_some() && !measured.switchable() {
        duel.arrangement_menu = None;
    }
}

/// Seats a layout arrangement again whenever the seat of interest has moved
/// since the layout was solved, whoever moved it: a strip chip, `F`, `H`,
/// `Esc`, my turn beginning, a combat question (DESIGN-v8 §0's "one state,
/// two meanings"). A camera arrangement never comes here — its visit moves
/// the camera and no card.
///
/// The change tears the table where the arrangement tears
/// (`Arrangement::tears`; the owner, 07.10.2026; `layout::transition`):
/// the stages are layouts the cards glide to, the instant layout the last of
/// them. Reduced motion, or a table not laid out yet, takes the cut.
pub fn lay_the_interest(mut duel: ResMut<Duel>, prefs: Option<Res<crate::prefs::Prefs>>) {
    if duel.regroup.is_some()
        || !duel.arrangement.moves_cards()
        || duel.visiting == duel.interest_laid
    {
        return;
    }
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    let from = duel
        .tear
        .as_ref()
        .map(|t| t.to().clone())
        .or_else(|| duel.layout.clone());
    duel.tear = None;
    crate::rebuild_board(&mut duel);
    // The Turntable's change is two slides: the cards glide to the instant
    // layout.
    if still || !duel.arrangement.tears() {
        return;
    }
    let (Some(from), Some(to)) = (from, duel.layout.clone()) else {
        return;
    };
    // A seed from the table's own pattern and the interest: deterministic
    // per change, different from one change to the next.
    #[allow(clippy::cast_precision_loss)] // a sequence number, folded small
    let seed = duel.table_pattern.0.x * 13.7
        + f32::from(duel.visiting.map_or(0, baylee_core::ids::PlayerId::get)) * 5.3
        + duel
            .view
            .as_ref()
            .map_or(0.0, |v| (v.seq % 997) as f32 * 0.61);
    let plan = baylee_client_core::layout::transition::Tear::new(from, to);
    duel.layout = Some(plan.staged(0.0));
    duel.tear = Some(crate::Tear {
        plan,
        t: 0.0,
        seed: seed.rem_euclid(97.0),
    });
}

/// Runs the tear: its clock, and the stage the cards glide to, written when
/// it changes (`glide` carries them between). Over, the layout is the
/// instant one and the tear is gone. Reduced motion mid-tear ends it at once.
pub fn run_the_tear(
    mut duel: ResMut<Duel>,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
) {
    use baylee_client_core::layout::transition::{ENDS, Phase};
    // Asked before it is borrowed: `as_mut` through the `ResMut` is a write,
    // and with no tear this would mark the duel changed on every frame.
    if duel.tear.is_none() {
        return;
    }
    let Some(tear) = duel.tear.as_mut() else {
        return;
    };
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    tear.t = if still {
        ENDS
    } else {
        tear.t + time.delta_secs()
    };
    if tear.phase() == Phase::Done {
        let to = tear.to().clone();
        duel.tear = None;
        duel.layout = Some(to);
        return;
    }
    let stage = tear.plan.staged(tear.t);
    if duel.layout.as_ref() != Some(&stage) {
        duel.layout = Some(stage);
    }
}

/// The follow switch's clock and its one move: tells the duel the time
/// (past change detection, a clock ticking is not the duel changing) and
/// shows the seat whose turn has lasted [`crate::FOLLOW_DWELL`].
pub fn follow_after_the_dwell(time: Res<Time>, mut duel: ResMut<Duel>) {
    duel.bypass_change_detection().follow_now = time.elapsed_secs();
    if let Some(seat) = duel.follow_due() {
        duel.follow_show(seat);
    }
}

/// How long a follow's move may hold `Space`, in seconds. Longer than any move
/// takes: something that never settles must not cost the player the key.
const MOST_SETTLING: f32 = 2.0;

/// Clears [`Duel::follow_settling`] once every card the follow switch moved
/// is on its mark and the camera has arrived: from then on `Space` is a
/// press again. A flyer's drift is not a move: it never ends.
pub fn settle_the_follow(
    time: Res<Time<Real>>,
    mut duel: ResMut<Duel>,
    glide: Option<Res<crate::table::GlideReport>>,
    shown: Option<Res<crate::table::ShownRig>>,
    mut held: Local<f32>,
) {
    if !duel.follow_settling {
        *held = 0.0;
        return;
    }
    *held += time.delta_secs();
    let cards = glide.is_none_or(|g| g.grounded == 0);
    let camera = shown.is_none_or(|s| !s.moving());
    if (cards && camera) || *held >= MOST_SETTLING {
        duel.follow_settling = false;
    }
}

/// Switches to `arrangement`: into the device's memory for this seat count
/// when *remember* is ticked, else for this game only (§2.6). Not offered
/// here: nothing happens.
pub fn pick(
    duel: &mut Duel,
    settings: &mut crate::settings::ClientSettings,
    measured: &ArrangementFrame,
    arrangement: Arrangement,
) -> bool {
    let seats = measured.seats;
    if arrangement.offered(seats, measured.class()).is_err() {
        return false;
    }
    if duel.arrangement_remember {
        settings
            .table
            .arrangement_by_seats
            .set(seats, Some(arrangement));
        settings.save();
        duel.arrangement_game = None;
    } else {
        duel.arrangement_game = Some(arrangement);
    }
    true
}

/// `Shift+P`: the next offered arrangement after the one in effect, written
/// where a pick would write it, and the pill flashes the new name (§2.3).
/// At a table offering one, the flash alone.
pub fn cycle(
    duel: &mut Duel,
    settings: &mut crate::settings::ClientSettings,
    measured: &mut ArrangementFrame,
) {
    if !measured.switchable() {
        return;
    }
    let seats = measured.seats;
    let current = chosen(duel, &settings.table, seats);
    let next = current.next_offered(seats, measured.class());
    let remember = duel.arrangement_remember;
    duel.arrangement_remember = settings.table.arrangement_by_seats.get(seats).is_some();
    pick(duel, settings, measured, next);
    duel.arrangement_remember = remember;
    measured.flash = FLASH_SECS;
}

/// Opens the menu on the row in effect, or shuts it.
pub fn toggle_menu(duel: &mut Duel, settings: &crate::settings::ClientSettings, seats: usize) {
    if duel.arrangement_menu.is_some() {
        duel.arrangement_menu = None;
        return;
    }
    if seats < 2 {
        return;
    }
    let current = chosen(duel, &settings.table, seats);
    duel.arrangement_menu = Some(current.index());
    duel.arrangement_remember = settings.table.arrangement_by_seats.get(seats).is_some();
}

/// The menu's rows below the nine arrangements: *remember for this seat
/// count*.
pub const REMEMBER_ROW: usize = Arrangement::ALL.len();

/// The menu's last row at a free table: *arrange boards*, the boards into
/// the pointer's hands or back to play, as `M` does. The arranging lives in
/// the menu and the key, not in a button beside the pill: a control there
/// would push the table's home down (the owner, 16.12.2026: the boards are
/// not made smaller) or stand on a seat.
pub const ARRANGE_ROW: usize = REMEMBER_ROW + 1;

/// How many rows the menu walks: the arrangements, *remember*, and at a
/// free table *arrange boards*.
fn menu_rows(duel: &Duel) -> usize {
    REMEMBER_ROW + 1 + usize::from(duel.arrangement == Arrangement::Free)
}

/// The keys while the menu stands, and the two that open and cycle it
/// (§2.3): `↑↓` (and `W`/`S`) move, `Enter`/`Space` choose, a digit `1`–`9`
/// chooses its row, `Esc` shuts. The menu holds the keyboard: everything
/// else is swallowed while it is up. At a free table the arranging key
/// (`M`) takes the boards into the pointer's hands or gives them back, and
/// `Esc` gives them back first. Returns whether the keys were the menu's
/// or the arranging's.
pub fn keys(
    fired: crate::keys::Fired,
    digits: &[u32],
    duel: &mut Duel,
    settings: &mut crate::settings::ClientSettings,
    measured: &mut ArrangementFrame,
) -> bool {
    use baylee_client_core::prefs::Action;
    let Some(focus) = duel.arrangement_menu else {
        if fired.has(Action::ArrangementMenu) {
            toggle_menu(duel, settings, measured.seats);
            return true;
        }
        if fired.has(Action::NextArrangement) {
            cycle(duel, settings, measured);
            return true;
        }
        if fired.has(Action::ArrangeBoards) {
            return crate::free::toggle(duel, settings);
        }
        // The first rung of `Esc`: the boards go back to play before any
        // answer is taken back.
        if duel.free.arranging && fired.has(Action::Cancel) {
            duel.free.stop();
            return true;
        }
        return false;
    };
    let rows = menu_rows(duel);
    if fired.has(Action::Cancel) || fired.has(Action::ArrangementMenu) {
        duel.arrangement_menu = None;
    } else if fired.has(Action::NumberUp) || fired.has(Action::CursorUp) {
        duel.arrangement_menu = Some((focus + rows - 1) % rows);
    } else if fired.has(Action::NumberDown) || fired.has(Action::CursorDown) {
        duel.arrangement_menu = Some((focus + 1) % rows);
    } else if fired.has(Action::Primary) || fired.has(Action::Confirm) {
        press_row(duel, settings, measured, focus);
    } else if let Some(&digit) = digits.first()
        && (1..=9).contains(&digit)
    {
        let row = usize::try_from(digit - 1).unwrap_or(0);
        duel.arrangement_menu = Some(row);
        press_row(duel, settings, measured, row);
    }
    true
}

/// A row pressed, by the pointer or the keyboard: an arrangement offered
/// here is chosen and the menu shuts; a greyed one does nothing; the last
/// row ticks or unticks *remember*.
pub fn press_row(
    duel: &mut Duel,
    settings: &mut crate::settings::ClientSettings,
    measured: &ArrangementFrame,
    row: usize,
) {
    if row == ARRANGE_ROW {
        duel.arrangement_menu = None;
        crate::free::toggle(duel, settings);
        return;
    }
    if row == REMEMBER_ROW {
        duel.arrangement_remember = !duel.arrangement_remember;
        // Ticking it writes what stands now, unticking forgets it: the box
        // says whether this count has a memory.
        let seats = measured.seats;
        let current = chosen(duel, &settings.table, seats);
        if duel.arrangement_remember {
            settings
                .table
                .arrangement_by_seats
                .set(seats, Some(current));
            duel.arrangement_game = None;
        } else {
            settings.table.arrangement_by_seats.set(seats, None);
            duel.arrangement_game = Some(current);
        }
        settings.save();
        return;
    }
    if let Some(&arrangement) = Arrangement::ALL.get(row)
        && pick(duel, settings, measured, arrangement)
    {
        duel.arrangement_menu = None;
    }
}

/// The per-count memory stepped by one: *Default* (`None`), then the built
/// arrangements in the menu's order, round (DESIGN-v8 §2.6) — those
/// `seats` can take in some window: a duel's row walks the ring and the
/// free table, not six arrangements it would refuse.
#[must_use]
pub fn step_remembered(
    seats: usize,
    now: Option<baylee_client_core::tableview::Arrangement>,
    step: i8,
) -> Option<baylee_client_core::tableview::Arrangement> {
    use baylee_client_core::tableview::{Arrangement, TableFrame};
    let cycle: Vec<Option<Arrangement>> = std::iter::once(None)
        .chain(
            Arrangement::ALL
                .into_iter()
                .filter(|a| {
                    a.built()
                        && TableFrame::ALL
                            .into_iter()
                            .any(|frame| a.offered(seats, frame).is_ok())
                })
                .map(Some),
        )
        .collect();
    let at = cycle.iter().position(|c| *c == now).unwrap_or(0);
    let len = cycle.len();
    let next = if step < 0 {
        (at + len - 1) % len
    } else {
        (at + 1) % len
    };
    cycle[next]
}

// --------------------------------------------------------------- drawing

/// The pill's root: top-left, `(EDGE, EDGE)`, [`CORNER_BUTTON`] tall.
#[derive(Component)]
pub struct ArrangementPill;

/// The pill's name.
#[derive(Component)]
pub struct PillName;

/// The pill's picture of its arrangement.
#[derive(Component)]
pub struct PillPicture;

/// The veil behind an open menu: a press on it shuts the menu and reaches
/// nothing under it.
#[derive(Component)]
pub struct ArrangementVeil;

/// The open menu's panel.
#[derive(Component)]
pub struct ArrangementPanel;

/// One row of the menu.
#[derive(Component, Clone, Copy)]
pub struct ArrangementRow(pub usize);

/// The pill's and the menu's root rung: over the table's HUD (0) and the
/// end screen (1), under the report button's (900) and its form.
pub const G_SWITCHER: i32 = 800;

/// The pill's text size.
const PILL_PT: f32 = 13.0;
/// The disc's side.
const DISC: f32 = 18.0;
/// The menu's width on a window that is not a phone's.
pub const MENU_W: f32 = 460.0;
/// A row's least height: a touch target (§2.3: 44).
const ROW_H: f32 = 44.0;

/// The pill's padding either side, and the gap between its three parts.
const PILL_PAD: f32 = 6.0;

/// Room in em for the bold label across all shipped languages, checked by
/// `arrangement_labels_fit`. Measuring them here would parse every locale
/// when the first seat asks how much of the corner to leave clear.
const fn label_ems(arrangement: Arrangement) -> f32 {
    match arrangement {
        // The free table as narrow as the ring, so its pill stands in the
        // ring's corner and its home is the ring's.
        Arrangement::Ring | Arrangement::Pods | Arrangement::Free => 3.75,
        Arrangement::Spotlight | Arrangement::Turntable => 7.5,
        Arrangement::UprightRing => 9.25,
        Arrangement::TurntableRows | Arrangement::FocusRing | Arrangement::ArcRail => 8.5,
    }
}

/// How wide the pill is drawn when it names `arrangement`: its disc, the
/// name at its widest, the caret, padding and border. Below a
/// wide window the name is left out: the design leaves it out on a compact
/// one (§2.2), and at 800 × 600 the ring's left flank reaches the corner a
/// named pill would take — the pictogram alone keeps the ring's shot as v7
/// measured it rather than pushing its top down (the fallback §2.2 names). The node is **set** to this
/// width, so the corner the camera tests hold clear is the corner it stands
/// in (`camera_tests::the_arrangement_pill_lies_on_no_seat_s_place`).
#[must_use]
pub fn pill_width(arrangement: Arrangement, compact: bool) -> f32 {
    let size = PILL_PT * crate::hud::UI_SCALE;
    let name = if compact {
        0.0
    } else {
        label_ems(arrangement) * size + PILL_PAD
    };
    let caret = size * 0.6;
    2.0 * PILL_PAD + DISC + PILL_PAD + name + caret + 2.0
}

/// The widest the pill is ever drawn, whatever it names: what the table's
/// own ink keeps clear of (`hud::hud_corners`).
#[must_use]
pub fn widest_pill() -> f32 {
    // Asked every frame for every seat's plate, and the same number every
    // time: measured once.
    static WIDEST: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *WIDEST.get_or_init(|| {
        Arrangement::ALL
            .into_iter()
            .map(|a| pill_width(a, false))
            .fold(0.0, f32::max)
    })
}

/// The gap between the arranging bar's buttons.
const ARRANGE_GAP: f32 = 6.0;

/// Where the pill stands when it names `arrangement` in a window `window`
/// big: what the camera tests hold that arrangement's seats clear of (§2.2).
/// The free table adds nothing to it: its arranging is a row of the menu
/// and a key, never a button beside the pill (the owner, 16.12.2026: the
/// boards are not made smaller for a control).
#[must_use]
pub fn pill_corner(window: Vec2, arrangement: Arrangement) -> Rect {
    let compact = pictogram_alone(window);
    Rect::new(
        EDGE,
        EDGE,
        EDGE + pill_width(arrangement, compact),
        EDGE + CORNER_BUTTON,
    )
}

/// A four-seat ring at 1180 × 820 reaches the labelled control with
/// longer translations. Keep the same clearance as a narrow window
/// until 1280, both when framing the camera and when drawing the pill.
#[must_use]
pub fn pictogram_alone(window: Vec2) -> bool {
    window.x < 1280.0
}

/// The arrangement the pill names: the one chosen where it is offered (the
/// Turntable with rows by that name, not what it resolved to), else the ring
/// the table fell back to.
#[must_use]
pub fn pill_names(duel: &Duel, table: &TableView, measured: &ArrangementFrame) -> Arrangement {
    let chosen = chosen(duel, table, measured.seats);
    if chosen.offered(measured.seats, measured.class()).is_ok() {
        chosen
    } else {
        Arrangement::Ring
    }
}

/// The pill's ground: the dialog's, opaque.
///
/// It was the dialog's at .88 (§2.1), which is glass over the felt and a
/// grey smear over the sky: the pill stands in the table's cut corner, over
/// the brightest thing on the screen, and the renderer blends in linear
/// light, where twelve hundredths of a cloud are most of what the eye sees.
/// The pill's quiet ink read 1.8 : 1 there. A plate this small gains nothing
/// from being seen through.
fn pill_ground() -> Color {
    palette::DIALOG
}

/// Below this logical height the menu leaves its descriptions out: eight
/// rows of three lines are 714 px tall at 1708 × 1028.
const SHORT_WINDOW: f32 = 860.0;

/// What the pill and the menu were last drawn from.
#[derive(Resource, Default, Clone, PartialEq, Debug)]
#[allow(clippy::struct_excessive_bools)] // the facts one drawing is keyed on
pub struct SwitcherRevision {
    shown: bool,
    effective: Option<Arrangement>,
    compact: bool,
    menu: Option<usize>,
    remember: bool,
    seats: usize,
    frame: Option<TableFrame>,
    short: bool,
    lang: Option<Lang>,
    resolved_to: Option<Arrangement>,
    /// The free table's arranging: whether it stands, and whether its
    /// two resets have anything to put back.
    arranging: bool,
    resets: (bool, bool),
}

/// Whether the pill stands: wherever there is a choice (from three seats,
/// and a duel off a phone), not on a phone (its switcher is the game
/// menu's row, §2.2), not under the end screen.
fn pill_shown(duel: &Duel, measured: &ArrangementFrame) -> bool {
    measured.switchable() && measured.class() != TableFrame::Phone && duel.ending().is_none()
}

/// The pill, the menu's panel and its veil: what a redraw takes down.
type SwitcherParts = Or<(
    With<ArrangementPill>,
    With<ArrangementPanel>,
    With<ArrangementVeil>,
    With<ArrangeBar>,
)>;

/// Builds and redraws the pill and the menu when what they say changed, and
/// takes both down off the table.
#[allow(clippy::too_many_arguments)] // one switcher, its two surfaces
pub fn sync_switcher(
    mut commands: Commands,
    phase: Option<Res<State<DuelPhase>>>,
    fonts: Option<Res<UiFonts>>,
    duel: Res<Duel>,
    measured: Res<ArrangementFrame>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    mut revision: ResMut<SwitcherRevision>,
    standing: Query<Entity, SwitcherParts>,
    outside: Option<Res<crate::outside::OuterKeys>>,
) {
    // Down while the settings cover the table (`lobby::table_settings`):
    // the pill stands over their root, where their nav's Back is.
    let up = phase.is_some_and(|p| matches!(p.get(), DuelPhase::Playing | DuelPhase::Finished))
        && !outside.is_some_and(|o| o.settings_over_table);
    let Some(fonts) = fonts.filter(|_| up) else {
        for e in &standing {
            commands.entity(e).despawn();
        }
        *revision = SwitcherRevision::default();
        return;
    };
    let lang = settings.as_ref().map_or(Lang::En, |s| Lang::of(&s.lang));
    let table = settings.as_ref().map_or_default(|s| s.table);
    let resolved_to = (chosen(&duel, &table, measured.seats) == Arrangement::TurntableRows)
        .then_some(duel.arrangement);
    let next = SwitcherRevision {
        shown: pill_shown(&duel, &measured),
        effective: Some(duel.arrangement),
        compact: measured.compact_pill,
        menu: duel.arrangement_menu.filter(|_| duel.ending().is_none()),
        remember: duel.arrangement_remember,
        seats: measured.seats,
        frame: measured.frame,
        short: measured.height < SHORT_WINDOW,
        lang: Some(lang),
        resolved_to,
        arranging: duel.free.arranging,
        resets: (
            crate::free::chosen_is_placed(&duel),
            crate::free::any_placed(&duel),
        ),
    };
    if *revision == next && (standing.iter().next().is_some() || !next.shown) {
        return;
    }
    revision.clone_from(&next);
    for e in &standing {
        commands.entity(e).despawn();
    }
    let chosen_now = chosen(&duel, &table, measured.seats);
    if next.shown {
        let named = pill_names(&duel, &table, &measured);
        spawn_pill(
            &mut commands,
            &fonts,
            lang,
            named,
            next.compact,
            (next.menu.is_some(), next.arranging),
        );
        // While the player arranges the free table's boards, the bar over
        // the hand.
        if duel.arrangement == Arrangement::Free && next.arranging {
            spawn_arrange_bar(&mut commands, &fonts, lang, next.resets);
        }
    }
    if let Some(focus) = next.menu {
        let phone = measured.class() == TableFrame::Phone;
        spawn_menu(
            &mut commands,
            &fonts,
            lang,
            MenuLook {
                chosen: chosen_now,
                resolved_to,
                focus,
                remember: next.remember,
                seats: measured.seats,
                frame: measured.class(),
                phone,
                short: measured.height > 0.0 && measured.height < SHORT_WINDOW,
                arrange: (duel.arrangement == Arrangement::Free).then_some(next.arranging),
            },
        );
    }
}

/// The pill: the arrangement's picture, its name (not on a compact window),
/// and a caret. While the free table's boards are arranged it stands in
/// the candle's light, the state the menu's row and `M` turn off.
fn spawn_pill(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    arrangement: Arrangement,
    compact: bool,
    (open, arranging): (bool, bool),
) {
    let ground = if arranging {
        palette::DIALOG_LIT
    } else {
        pill_ground()
    };
    let (edge, name_ink) = if arranging {
        (palette::CANDLE, palette::CANDLE)
    } else {
        (palette::DIALOG_LINE, palette::DIALOG_SOFT)
    };
    let pill = commands
        .spawn((
            ArrangementPill,
            Node {
                position_type: PositionType::Absolute,
                left: px(EDGE),
                top: px(EDGE),
                height: px(CORNER_BUTTON),
                width: px(pill_width(arrangement, compact)),
                overflow: Overflow::clip(),
                padding: UiRect::horizontal(px(PILL_PAD)),
                column_gap: px(PILL_PAD),
                align_items: AlignItems::Center,
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(edge),
            hanging_shadow(0.35),
            UiButton,
            Feel::new(ground),
            GlobalZIndex(G_SWITCHER),
        ))
        .observe(pill_pressed)
        .id();
    let disc = pictogram(
        commands,
        arrangement,
        palette::DIALOG_SOFT,
        palette::ACTIVE,
        Vec2::new(DISC, PILL_PICTURE_H),
    );
    commands.entity(disc).insert(PillPicture);
    commands.entity(pill).add_child(disc);
    if !compact {
        let name = commands
            .spawn((
                PillName,
                Text::new(arrangement.name().text(lang)),
                tf_bold(fonts, PILL_PT),
                TextColor(name_ink),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(pill).add_child(name);
    }
    let caret = commands
        .spawn((
            Text::new(
                if open {
                    crate::hud::glyph::CHEVRON_UP
                } else {
                    crate::hud::glyph::CHEVRON_DOWN
                }
                .to_string(),
            ),
            crate::hud::icon_tf(fonts, PILL_PT * 0.85),
            TextColor(palette::DIALOG_SOFT),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(pill).add_child(caret);
}

/// The bar while the player arranges the free table's boards: *Reset
/// board*, *Reset all*, *Done*, and the line that says what each part of a
/// board does. It stands over the hand, in the zone along the bottom the
/// camera never frames the table into, so it covers no seat; the pill and
/// the ledge's question stay where they are.
#[derive(Component)]
pub struct ArrangeBar;

/// What one of the arranging controls does.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrangeAct {
    /// The board last taken back where the ring lays it.
    ResetBoard,
    /// Every board back where the ring lays it.
    ResetAll,
    /// Arranging off: the table plays again.
    Done,
}

/// One arranging control pressed.
pub fn arrange(act: ArrangeAct, duel: &mut Duel, settings: &mut crate::settings::ClientSettings) {
    match act {
        ArrangeAct::ResetBoard => crate::free::reset_board(duel, settings),
        ArrangeAct::ResetAll => crate::free::reset_all(duel, settings),
        ArrangeAct::Done => duel.free.stop(),
    }
}

/// How far above the window's bottom the arranging bar stands: in the
/// middle of the hand's room under the ledge, for a bar of its buttons and
/// two lines of words.
const ARRANGE_BAR_BOTTOM: f32 = (crate::hud::HAND_ZONE_H - crate::hud::LEDGE_H - 92.0) / 2.0;

/// The arranging bar: a panel on the menu's ground, centred over the hand,
/// its three buttons in a row and the line under them. A reset with
/// nothing to put back is drawn quiet and answers nothing.
fn spawn_arrange_bar(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    (board, all): (bool, bool),
) {
    let bar = commands
        .spawn((
            ArrangeBar,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                width: percent(100),
                bottom: px(ARRANGE_BAR_BOTTOM.max(EDGE)),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
            GlobalZIndex(G_SWITCHER),
        ))
        .id();
    let panel = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(6.0),
                padding: UiRect::all(px(8.0)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(8.0)),
                ..default()
            },
            BackgroundColor(palette::DIALOG),
            BorderColor::all(palette::DIALOG_LINE),
            hanging_shadow(1.0),
            // The panel takes a press: nothing under it, hand card or not.
            Pickable::default(),
        ))
        .observe(|mut click: On<PointerClick>| click.propagate(false))
        .id();
    commands.entity(bar).add_child(panel);
    let row = commands
        .spawn((
            Node {
                height: px(CORNER_BUTTON),
                column_gap: px(ARRANGE_GAP),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let buttons = [
        (
            ArrangeAct::ResetBoard,
            Phrase::FreeResetBoard,
            crate::hud::glyph::UNDO,
            board,
        ),
        (
            ArrangeAct::ResetAll,
            Phrase::FreeResetAll,
            crate::hud::glyph::UNDO,
            all,
        ),
        (
            ArrangeAct::Done,
            Phrase::FreeDone,
            crate::hud::glyph::CHECK,
            true,
        ),
    ];
    for (act, words, icon, live) in buttons {
        let button = arrange_control(commands, fonts, act, words.text(lang), icon, live);
        commands.entity(row).add_child(button);
    }
    commands.entity(panel).add_child(row);
    let hint = commands
        .spawn((
            Text::new(Phrase::FreeArrangeHint.text(lang)),
            tf(fonts, 12.0),
            TextColor(palette::DIALOG_SOFT),
            TextLayout::justify(bevy::text::Justify::Center),
            // One line in German at its 12 points, two for a longer language,
            // and narrower than the smallest desktop window (1024).
            Node {
                max_width: px(640.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(panel).add_child(hint);
}

/// One of the bar's buttons, the stack panel's look: a mark in the
/// candle's ink, its words on one line.
fn arrange_control(
    commands: &mut Commands,
    fonts: &UiFonts,
    act: ArrangeAct,
    words: &str,
    icon: char,
    live: bool,
) -> Entity {
    let fill = palette::LOG_GLASS_TOP;
    let (mark, ink) = if live {
        (palette::CANDLE, palette::INK)
    } else {
        (
            palette::MUTED.with_alpha(0.5),
            palette::MUTED.with_alpha(0.6),
        )
    };
    let mut button = commands.spawn((
        act,
        Node {
            height: px(CORNER_BUTTON),
            padding: UiRect::horizontal(px(10.0)),
            column_gap: px(6.0),
            align_items: AlignItems::Center,
            border: UiRect::all(px(1)),
            border_radius: btn_radius(),
            ..default()
        },
        BackgroundColor(fill),
        BorderColor::all(palette::LOG_GLASS_EDGE),
        hanging_shadow(0.35),
        children![
            (
                Text::new(icon.to_string()),
                crate::hud::icon_tf(fonts, PILL_PT * 0.85),
                TextColor(mark),
                Pickable::IGNORE,
            ),
            (
                Text::new(words),
                tf(fonts, 12.0),
                TextLayout::linebreak(bevy::text::LineBreak::NoWrap),
                TextColor(ink),
                Pickable::IGNORE,
            )
        ],
    ));
    if live {
        button.insert((UiButton, Feel::tinting_to(fill, palette::DIALOG_LIT)));
        button.observe(arrange_pressed);
    }
    button.id()
}

/// An arranging control pressed.
fn arrange_pressed(
    mut click: On<PointerClick>,
    acts: Query<&ArrangeAct>,
    mut duel: ResMut<Duel>,
    mut settings: ResMut<crate::settings::ClientSettings>,
) {
    click.propagate(false);
    if let Ok(act) = acts.get(click.entity) {
        arrange(*act, &mut duel, &mut settings);
    }
}

/// One mat of a pictogram: its left, top, width and height as shares of the
/// picture, and whether it is the player's own.
type Mat = (f32, f32, f32, f32, bool);

/// An arrangement as a picture: the table from above at four seats, each
/// board a mat, mine at the near edge.
///
/// The pill and the menu's rows wore an icon in a ring (a magnifier, an eye,
/// two people), which named an arrangement and showed nothing of it. These
/// show what choosing one does to the table: where the boards go, which are
/// large, which are turned. They are schematic on purpose: the same picture
/// at three seats and at eight, as a street sign is the same for every car.
const fn mats(arrangement: Arrangement) -> &'static [Mat] {
    match arrangement {
        // Every seat on the ring, the flanks turned along it.
        Arrangement::Ring => &[
            (0.30, 0.70, 0.40, 0.26, true),
            (0.30, 0.04, 0.40, 0.26, false),
            (0.03, 0.20, 0.17, 0.60, false),
            (0.80, 0.20, 0.17, 0.60, false),
        ],
        // The ring's places, every board upright.
        Arrangement::UprightRing => &[
            (0.30, 0.70, 0.40, 0.26, true),
            (0.30, 0.04, 0.40, 0.26, false),
            (0.02, 0.38, 0.34, 0.24, false),
            (0.64, 0.38, 0.34, 0.24, false),
        ],
        // A duel in the middle, the others small on the flanks.
        Arrangement::Turntable => &[
            (0.24, 0.58, 0.52, 0.38, true),
            (0.24, 0.04, 0.52, 0.38, false),
            (0.03, 0.38, 0.15, 0.24, false),
            (0.82, 0.38, 0.15, 0.24, false),
        ],
        // The others on one arc above me.
        Arrangement::ArcRail => &[
            (0.30, 0.68, 0.40, 0.28, true),
            (0.02, 0.26, 0.28, 0.22, false),
            (0.36, 0.06, 0.28, 0.22, false),
            (0.70, 0.26, 0.28, 0.22, false),
        ],
        // Every opponent a pod in a row above mine.
        Arrangement::Pods => &[
            (0.34, 0.62, 0.32, 0.34, true),
            (0.02, 0.06, 0.28, 0.34, false),
            (0.36, 0.06, 0.28, 0.34, false),
            (0.70, 0.06, 0.28, 0.34, false),
        ],
        // A duel and nothing else on the felt.
        Arrangement::Spotlight => &[
            (0.14, 0.56, 0.72, 0.40, true),
            (0.14, 0.04, 0.72, 0.40, false),
        ],
        // The Turntable, its flanks in rows.
        Arrangement::TurntableRows => &[
            (0.24, 0.58, 0.52, 0.38, true),
            (0.24, 0.04, 0.52, 0.38, false),
            (0.03, 0.20, 0.15, 0.22, false),
            (0.03, 0.56, 0.15, 0.22, false),
            (0.82, 0.20, 0.15, 0.22, false),
            (0.82, 0.56, 0.15, 0.22, false),
        ],
        // A duel in the middle, the others as peeks at the edges.
        Arrangement::FocusRing => &[
            (0.20, 0.56, 0.60, 0.40, true),
            (0.20, 0.04, 0.60, 0.40, false),
            (0.02, 0.28, 0.10, 0.44, false),
            (0.88, 0.28, 0.10, 0.44, false),
        ],
        // Every board where the player put it: of three sizes, turned
        // ([`turns`]).
        Arrangement::Free => &[
            (0.30, 0.68, 0.40, 0.28, true),
            (0.06, 0.12, 0.32, 0.22, false),
            (0.56, 0.08, 0.36, 0.28, false),
            (0.08, 0.46, 0.18, 0.14, false),
        ],
    }
}

/// How far each of [`mats`]' boards is turned, in degrees, clockwise on the
/// picture: none but the free table's, which is the one that turns them.
const fn turns(arrangement: Arrangement) -> &'static [f32] {
    match arrangement {
        Arrangement::Free => &[0.0, -14.0, 16.0, 34.0],
        _ => &[],
    }
}

/// The pill's picture: as wide as the disc it replaced, so the pill is as
/// wide as the camera tests measured it ([`pill_width`]), and flatter, as a
/// table is.
const PILL_PICTURE_H: f32 = 14.0;

/// A menu row's picture.
const ROW_PICTURE: Vec2 = Vec2::new(36.0, 27.0);

/// [`mats`] drawn `size` large: the table's edge as a hairline, the boards
/// in `ink` at half strength and mine in `mine`.
fn pictogram(
    commands: &mut Commands,
    arrangement: Arrangement,
    ink: Color,
    mine: Color,
    size: Vec2,
) -> Entity {
    // The mats are laid out inside the hairline.
    let inner = size - Vec2::splat(2.0);
    let picture = commands
        .spawn((
            Node {
                width: px(size.x),
                height: px(size.y),
                flex_shrink: 0.0,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(3.0)),
                ..default()
            },
            BorderColor::all(ink.with_alpha(ink.alpha() * 0.6)),
            Pickable::IGNORE,
        ))
        .id();
    let turned = turns(arrangement);
    for (i, &(left, top, width, height, own)) in mats(arrangement).iter().enumerate() {
        let turn = turned.get(i).copied().unwrap_or(0.0);
        let mat = commands
            .spawn((
                UiTransform::from_rotation(Rot2::degrees(turn)),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(left * inner.x),
                    top: px(top * inner.y),
                    width: px(width * inner.x),
                    height: px(height * inner.y),
                    border_radius: BorderRadius::all(px(1.0)),
                    ..default()
                },
                BackgroundColor(if own {
                    mine
                } else {
                    ink.with_alpha(ink.alpha() * 0.5)
                }),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(picture).add_child(mat);
    }
    picture
}

/// What one drawing of the menu shows.
#[derive(Clone, Copy)]
struct MenuLook {
    chosen: Arrangement,
    resolved_to: Option<Arrangement>,
    focus: usize,
    remember: bool,
    seats: usize,
    frame: TableFrame,
    phone: bool,
    short: bool,
    /// At a free table, whether its boards are being arranged: the
    /// *arrange boards* row stands.
    arrange: Option<bool>,
}

/// The menu: one row per arrangement — picture, name, what it does, the reason
/// it is greyed or its *experimentell* tag, its digit — then *remember for
/// this seat count* under a rule, and the note on the letters (§2.1). On a
/// phone it is a sheet over the whole window.
fn spawn_menu(commands: &mut Commands, fonts: &UiFonts, lang: Lang, look: MenuLook) {
    commands
        .spawn((
            ArrangementVeil,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                ..default()
            },
            BackgroundColor(Color::NONE),
            GlobalZIndex(G_SWITCHER - 1),
        ))
        .observe(veil_pressed);
    let node = if look.phone {
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(12.0)),
            row_gap: px(2.0),
            overflow: Overflow::scroll_y(),
            ..default()
        }
    } else {
        Node {
            position_type: PositionType::Absolute,
            left: px(EDGE),
            top: px(EDGE + CORNER_BUTTON + 6.0),
            width: px(MENU_W),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(8.0)),
            row_gap: px(2.0),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8.0)),
            ..default()
        }
    };
    let panel = commands
        .spawn((
            ArrangementPanel,
            node,
            BackgroundColor(palette::DIALOG),
            BorderColor::all(palette::DIALOG_LINE),
            GlobalZIndex(G_SWITCHER),
            Pickable::default(),
        ))
        .id();
    // The phone's sheet is the whole window: it has no corner to grow out
    // of and nothing behind it to cast a shadow on.
    if !look.phone {
        commands
            .entity(panel)
            .insert((FromThePill, hanging_shadow(1.0)));
    }
    for (row, arrangement) in Arrangement::ALL.into_iter().enumerate() {
        let entity = arrangement_row(commands, fonts, lang, look, row, arrangement);
        commands.entity(panel).add_child(entity);
    }
    let rule = commands
        .spawn((
            Node {
                height: px(1),
                margin: UiRect::vertical(px(4.0)),
                ..default()
            },
            BackgroundColor(palette::DIALOG_LINE),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(panel).add_child(rule);
    let remember = remember_row(commands, fonts, lang, look);
    commands.entity(panel).add_child(remember);
    if let Some(on) = look.arrange {
        let arrange = arrange_row(commands, fonts, lang, look.focus == ARRANGE_ROW, on);
        commands.entity(panel).add_child(arrange);
    }
    if !look.phone {
        let hint = commands
            .spawn((
                Text::new(Phrase::ArrKeysHint.text(lang)),
                tf(fonts, 11.0),
                TextColor(palette::DIALOG_SOFT),
                Node {
                    margin: UiRect::top(px(4.0)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(panel).add_child(hint);
    }
}

/// One arrangement's row.
#[allow(clippy::too_many_lines)] // one row: disc, three lines of words, a digit
fn arrangement_row(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    look: MenuLook,
    row: usize,
    arrangement: Arrangement,
) -> Entity {
    let offered = arrangement.offered(look.seats, look.frame);
    let live = offered.is_ok();
    let current = arrangement == look.chosen;
    let focused = row == look.focus;
    let ground = if focused {
        palette::DIALOG_LIT
    } else {
        palette::DIALOG
    };
    let (ink, soft) = if live {
        (palette::DIALOG_INK, palette::DIALOG_SOFT)
    } else {
        (
            palette::DIALOG_SOFT.with_alpha(0.55),
            palette::DIALOG_SOFT.with_alpha(0.55),
        )
    };
    let mut line = commands.spawn((
        ArrangementRow(row),
        Node {
            min_height: px(ROW_H),
            padding: UiRect::axes(px(8.0), px(4.0)),
            column_gap: px(10.0),
            align_items: AlignItems::Center,
            border: UiRect::left(px(2.0)),
            border_radius: BorderRadius::all(px(4.0)),
            ..default()
        },
        BackgroundColor(ground),
        BorderColor::all(if current {
            palette::DIALOG_INK
        } else {
            Color::NONE
        }),
        UiButton,
    ));
    if live {
        line.insert(Feel::new(ground));
    }
    let line = line.observe(row_pressed).id();
    // A row that cannot be chosen keeps its own board as dim as the rest.
    let mine = if live { palette::ACTIVE } else { ink };
    let disc = pictogram(commands, arrangement, ink, mine, ROW_PICTURE);
    let mut words: Vec<Entity> = Vec::new();
    words.push(
        commands
            .spawn((
                Text::new(arrangement.name().text(lang)),
                tf_bold(fonts, 13.0),
                TextColor(ink),
                Pickable::IGNORE,
            ))
            .id(),
    );
    if !look.short {
        let blurb = match (arrangement, look.resolved_to) {
            (Arrangement::TurntableRows, Some(to)) if current => format!(
                "{} {}",
                arrangement.blurb().text(lang),
                Phrase::ArrResolvedTo.fill(lang, &[to.name().text(lang)])
            ),
            _ => arrangement.blurb().text(lang).to_string(),
        };
        words.push(
            commands
                .spawn((
                    Text::new(blurb),
                    tf(fonts, 11.0),
                    TextColor(soft),
                    Pickable::IGNORE,
                ))
                .id(),
        );
    }
    let tag = match offered {
        Err(Phrase::ArrComing) => Some(Phrase::ArrComing.fill(lang, &[arrangement.package()])),
        Err(reason) => Some(reason.text(lang).to_string()),
        Ok(()) if arrangement.experimental() => {
            Some(Phrase::ArrExperimental.text(lang).to_string())
        }
        Ok(()) => None,
    };
    if let Some(tag) = tag {
        words.push(
            commands
                .spawn((
                    Text::new(tag),
                    crate::hud::tf_italic(fonts, 11.0),
                    TextColor(soft),
                    Pickable::IGNORE,
                ))
                .id(),
        );
    }
    let column = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&words)
        .id();
    let cap = commands
        .spawn((
            Text::new((row + 1).to_string()),
            tf(fonts, 11.0),
            TextColor(soft),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(line).add_children(&[disc, column, cap]);
    line
}

/// The last row: *remember for N seats*, a tick box.
fn remember_row(commands: &mut Commands, fonts: &UiFonts, lang: Lang, look: MenuLook) -> Entity {
    let focused = look.focus == REMEMBER_ROW;
    let ground = if focused {
        palette::DIALOG_LIT
    } else {
        palette::DIALOG
    };
    // A drawn box, and the icon face's check in it: the text face has no
    // ballot box (U+2610 drew as nothing at all, measured live).
    let mark = if look.remember {
        crate::hud::glyph::CHECK.to_string()
    } else {
        String::new()
    };
    let tick = commands
        .spawn((
            Node {
                width: px(16.0),
                height: px(16.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(3.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BorderColor::all(palette::DIALOG_INK),
            Pickable::IGNORE,
            children![(
                Text::new(mark),
                crate::hud::icon_tf(fonts, 9.0),
                TextColor(palette::DIALOG_INK),
                Pickable::IGNORE,
            )],
        ))
        .id();
    let row = commands
        .spawn((
            ArrangementRow(REMEMBER_ROW),
            Node {
                min_height: px(ROW_H),
                padding: UiRect::axes(px(8.0), px(4.0)),
                column_gap: px(10.0),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(4.0)),
                ..default()
            },
            BackgroundColor(ground),
            UiButton,
            Feel::new(ground),
            children![(
                Text::new(Phrase::ArrRememberForSeats.fill(lang, &[&look.seats.to_string()])),
                tf(fonts, 13.0),
                TextColor(palette::DIALOG_INK),
                Pickable::IGNORE,
            )],
        ))
        .observe(row_pressed)
        .id();
    commands.entity(row).insert_children(0, &[tick]);
    row
}

/// The free table's last row: *arrange boards*, the four arrows in the
/// candle's ink; while the boards are arranged its edge is lit, as the
/// current arrangement's is.
fn arrange_row(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    focused: bool,
    on: bool,
) -> Entity {
    let ground = if focused {
        palette::DIALOG_LIT
    } else {
        palette::DIALOG
    };
    commands
        .spawn((
            ArrangementRow(ARRANGE_ROW),
            Node {
                min_height: px(ROW_H),
                padding: UiRect::axes(px(8.0), px(4.0)),
                column_gap: px(10.0),
                align_items: AlignItems::Center,
                border: UiRect::left(px(2.0)),
                border_radius: BorderRadius::all(px(4.0)),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(if on { palette::CANDLE } else { Color::NONE }),
            UiButton,
            Feel::new(ground),
            children![
                (
                    Text::new(crate::hud::glyph::MOVE.to_string()),
                    crate::hud::icon_tf(fonts, 13.0),
                    TextColor(palette::CANDLE),
                    Node {
                        width: px(16.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ),
                (
                    Text::new(Phrase::ActArrangeBoards.text(lang)),
                    tf(fonts, 13.0),
                    TextColor(palette::DIALOG_INK),
                    Pickable::IGNORE,
                ),
            ],
        ))
        .observe(row_pressed)
        .id()
}

/// The pill pressed: the menu opens, or shuts.
fn pill_pressed(
    mut click: On<PointerClick>,
    mut duel: ResMut<Duel>,
    settings: Res<crate::settings::ClientSettings>,
    measured: Res<ArrangementFrame>,
) {
    click.propagate(false);
    toggle_menu(&mut duel, &settings, measured.seats);
}

/// A row pressed.
fn row_pressed(
    mut click: On<PointerClick>,
    rows: Query<&ArrangementRow>,
    mut duel: ResMut<Duel>,
    mut settings: ResMut<crate::settings::ClientSettings>,
    measured: Res<ArrangementFrame>,
) {
    click.propagate(false);
    if let Ok(row) = rows.get(click.entity) {
        duel.arrangement_menu = Some(row.0);
        press_row(&mut duel, &mut settings, &measured, row.0);
    }
}

/// A press beside the menu shuts it, and goes no further.
fn veil_pressed(mut click: On<PointerClick>, mut duel: ResMut<Duel>) {
    click.propagate(false);
    duel.arrangement_menu = None;
}

/// The shadow of what hangs from the top edge: the pill at `lift` 0.35, the
/// menu at 1.
///
/// Every other raised thing on this HUD rises from the lower edge and throws
/// its shadow up onto the felt ([`crate::hud::upward_shadow`]). These two
/// hang from the upper one, so theirs falls down onto the table, as a sign's
/// does on the wall it hangs from.
fn hanging_shadow(lift: f32) -> BoxShadow {
    let lift = lift.clamp(0.0, 1.0);
    BoxShadow(vec![
        ShadowStyle {
            color: palette::SHADOW.with_alpha(0.34),
            x_offset: Val::Px(0.0),
            y_offset: Val::Px(1.0 + 2.0 * lift),
            spread_radius: Val::Px(0.0),
            blur_radius: Val::Px(4.0 + 4.0 * lift),
        },
        ShadowStyle {
            color: palette::SHADOW.with_alpha(0.50 * lift),
            x_offset: Val::Px(0.0),
            y_offset: Val::Px(12.0 * lift),
            spread_radius: Val::Px(0.0),
            blur_radius: Val::Px(30.0 * lift),
        },
    ])
}

/// The menu's panel off a phone: the one that grows out of the pill.
#[derive(Component)]
pub struct FromThePill;

/// Where the menu's arrival stands: whether a panel stood last frame, and
/// how far the one that stands has come.
#[derive(Default)]
pub struct MenuPop {
    stood: bool,
    t: f32,
}

/// The menu's arrival: the panel grows out of the pill's corner on the HUD's
/// one curve ([`motion::opening`], [`motion::ZOOM_IN`]), its top-left corner
/// held where the pill hangs.
///
/// The menu is redrawn whole whenever what it says changes (an arrow key
/// moves its focus), so the arrival is not the panel's: it starts when a
/// panel stands where none stood the frame before, and a panel redrawn in
/// the middle of it is carried on from where the last one was. Nothing is
/// written once it has arrived, and under `reduce_motion` it arrives at
/// once.
pub fn pop_the_menu(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut pop: Local<MenuPop>,
    mut panels: Query<&mut UiTransform, With<FromThePill>>,
) {
    let Some(mut transform) = panels.iter_mut().next() else {
        *pop = MenuPop::default();
        return;
    };
    if !pop.stood {
        *pop = MenuPop {
            stood: true,
            t: 0.0,
        };
    } else if pop.t >= 1.0 {
        return;
    }
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    pop.t = motion::step(pop.t, motion::ZOOM_IN, time.delta_secs(), still);
    *transform = if pop.t >= 1.0 {
        // Exactly at rest: the curve's end is a sum of two floats.
        UiTransform::default()
    } else {
        let scale = motion::opening(pop.t);
        UiTransform {
            translation: motion::from_top_left(scale),
            scale: Vec2::splat(scale),
            ..default()
        }
    };
}

/// The pill's flash after `Shift+P`: its name goes from the quiet ink to
/// the full one and back over [`FLASH_SECS`]. Writes only while a
/// flash runs, and once more as it ends.
pub fn flash_the_pill(
    measured: Res<ArrangementFrame>,
    mut was: Local<bool>,
    mut names: Query<&mut TextColor, With<PillName>>,
) {
    let running = measured.flash > 0.0;
    if !running && !*was {
        return;
    }
    *was = running;
    let t = 1.0 - measured.flash / FLASH_SECS;
    // Up in the first third, held, down in the last third.
    let lift = (3.0 * t.min(1.0 - t)).clamp(0.0, 1.0);
    let ink = palette::DIALOG_SOFT.mix(&palette::DIALOG_INK, lift);
    for mut colour in &mut names {
        if colour.0 != ink {
            colour.0 = ink;
        }
    }
}

/// Drops the table's arrangement switcher, peeks and hand tab when returning
/// to the lobby (`DuelPhase::Closed`), so their root-level `GlobalZIndex`
/// nodes never linger over the lobby header.
#[allow(clippy::type_complexity)]
fn teardown(
    mut commands: Commands,
    mut measured: ResMut<ArrangementFrame>,
    mut switcher_rev: ResMut<SwitcherRevision>,
    mut peeks_rev: ResMut<crate::hud::peeks::PeeksRevision>,
    mut tab_rev: ResMut<crate::hud::hand_drawer::HandTabRevision>,
    standing: Query<
        Entity,
        Or<(
            With<ArrangementPill>,
            With<ArrangementPanel>,
            With<ArrangementVeil>,
            With<ArrangeBar>,
            // Not the free table's frames: their root is part of the
            // stage (`DuelStage`), which `table::despawn_stage` takes down,
            // and a second despawn is #321's warning.
            With<crate::hud::peeks::PeekColumn>,
            With<crate::hud::hand_drawer::HandTab>,
            With<crate::hud::whose::Whose>,
        )>,
    >,
) {
    for entity in &standing {
        commands.entity(entity).despawn();
    }
    *measured = ArrangementFrame::default();
    *switcher_rev = SwitcherRevision::default();
    *peeks_rev = crate::hud::peeks::PeeksRevision::default();
    *tab_rev = crate::hud::hand_drawer::HandTabRevision::default();
}

/// Registers the switcher's systems. Its own call, because the present
/// tuple is at bevy's twenty.
pub fn plugin(app: &mut App) {
    // Final hand placement belongs after every HUD spawn, not beside the
    // switcher: a rebuilt folded hand must never spend a frame at its default
    // open transform.
    crate::hud::hand_drawer::register(app);
    crate::free::plugin(app);
    app.init_resource::<ArrangementFrame>()
        .init_resource::<crate::table::GlideReport>()
        .init_resource::<SwitcherRevision>()
        .init_resource::<crate::hud::peeks::PeeksRevision>()
        .init_resource::<crate::hud::hand_drawer::HandTabRevision>()
        .init_resource::<crate::hud::hand_drawer::TabPress>()
        .add_systems(OnEnter(DuelPhase::Closed), teardown);
    app.add_systems(
        Update,
        (
            choose.before(crate::table::track_canvas),
            lay_the_interest
                .after(choose)
                .before(crate::table::sync_scene),
            run_the_tear
                .after(lay_the_interest)
                .before(crate::table::sync_scene),
            regroup::animate
                .after(run_the_tear)
                .before(crate::table::sync_table)
                .before(crate::table::sync_zones)
                .before(crate::table::frame_table)
                .before(crate::table::sync_scene),
            crate::table::tear_the_slab
                .after(run_the_tear)
                .before(crate::table::glide),
            crate::hud::whose::say_whose_board.after(crate::boards::follow_what_matters),
            crate::hud::whose::count_what_is_ready.after(crate::boards::follow_what_matters),
            crate::boards::follow_what_matters
                .after(choose)
                .before(follow_after_the_dwell)
                .before(crate::table::frame_table)
                .before(crate::table::sync_scene),
            settle_the_follow.after(crate::table::glide),
            follow_after_the_dwell.before(lay_the_interest),
        )
            .in_set(crate::DuelSet::Present)
            .run_if(not(in_state(DuelPhase::Closed))),
    );
    app.add_systems(
        Update,
        (
            sync_switcher,
            flash_the_pill.after(sync_switcher),
            pop_the_menu.after(sync_switcher),
            crate::hud::peeks::sync_peeks,
            crate::hud::hand_drawer::sync_hand_tab,
        )
            // The settings over the table put these away (`crate::outside`).
            .after(crate::outside::TellTheTable)
            .in_set(crate::DuelSet::Present)
            .run_if(not(in_state(DuelPhase::Closed))),
    );
}

#[cfg(test)]
#[path = "arrangement_tests.rs"]
mod tests;
