//! The free table's hands (the owner, 16.12.2026; `docs/client/free.md`
//! §"The free table").
//!
//! What a free table *is* — the ring's boards, each carried by what the
//! player did to it — lives in `baylee_client_core::layout::free`. This
//! module holds the placements in effect at this table ([`FreeTable`]),
//! lays them over the ring the client seats ([`FreeTable::lay_over`], from
//! [`crate::rebuild_board`]), and gives the pointer the boards while the
//! player is **arranging**: an explicit state, entered by the arrangement
//! menu's last row or its key (`M`), left by the same, `Esc` or *Done*.
//! While it stands, every board wears a frame — its outline, a square at
//! each corner, a knob on a stalk off its edge toward the middle — the body
//! moves, a corner sizes, the knob turns (Shift: 15° steps), a double click
//! puts a board back; and the table's own presses (a card, a pile, a plate,
//! a step) answer nothing. The HUD around the table stays live: a clocked
//! question can arrive while the boards are being arranged, and its answers
//! are on the shelf. Off again, the table plays as before.
//!
//! Every placement is written to this device's settings when the pointer
//! lets go (`ClientSettings::table.free`), by the number of seats and each
//! seat's place counted from mine; the next table of that size is laid the
//! same way.
//!
//! The camera frames the ring the boards are laid over
//! ([`crate::Duel::framed_layout`]), never the boards themselves: a board
//! moved under the pointer moves on a table that holds still, and every
//! board's middle is kept on that table's felt, so nothing is lost off
//! screen. What reads where a seat **is** — the mats, the cards, the
//! piles, the plates and steps, the combat lines, the dial, the sound —
//! reads the laid boards, because they read the slots.

use baylee_client_core::layout::free::{self, Boards, Grip, Hold, MAX_SEATS, Placed};
use baylee_client_core::{SeatSlot, TableLayout};
use baylee_core::ids::PlayerId;
use bevy::ecs::system::SystemParam;
use bevy::picking::hover::HoverMap;
use bevy::picking::pointer::PointerId;
use bevy::prelude::*;
use bevy::ui::{ShadowStyle, UiTransform, Val2};

use crate::Duel;
use crate::hud::palette;
use crate::table::{Lens, ShownRig, TABLE_Y, to_world};

#[cfg(test)]
mod tests;

/// The free table at one table: the placements in effect, the ring they
/// are laid over, how high each board lies, and the pointer's arranging.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FreeTable {
    /// The placements for this table's seat count, as this device keeps
    /// them (copied by `arrangement::choose`, written back on a release).
    pub boards: Boards,
    /// The seat count they are for.
    pub seats: usize,
    /// The ring the boards are laid over, while the free table stands:
    /// what the camera, the slab and the theme's dressing are framed to,
    /// and what a held board's move is measured against.
    pub base: Option<TableLayout>,
    /// How high each seat's board lies over the felt (`free::raises`):
    /// zero but where two boards overlap.
    pub raises: Vec<(PlayerId, f32)>,
    /// Whether the pointer is arranging the boards.
    pub arranging: bool,
    /// The board the pointer holds, while it holds one.
    pub hold: Option<Hold>,
    /// The height the held board was taken at: the plane the pointer is
    /// read on for as long as it holds it, so a board that rises over
    /// another on the way does not jump under the hand.
    pub plane: f32,
    /// The board last taken (its place counted from mine): the one *Reset
    /// board* puts back, framed in the live gold.
    pub chosen: Option<usize>,
    /// When and which board was last **clicked** on its body — pressed and
    /// let go where it was pressed, the board not carried — for the double
    /// click that puts it back. Timed from that release, so a drag and a
    /// quick grab after it are never a double click.
    pub pressed: Option<(f32, usize)>,
    /// Where (HUD units) the board in the hand was pressed.
    pub grabbed: Option<Vec2>,
}

impl FreeTable {
    /// Lays the boards over `layout`, the ring the client has just seated
    /// (its command strips given back), and keeps that ring as the base.
    pub fn lay_over(&mut self, layout: &mut TableLayout) {
        self.base = Some(layout.clone());
        *layout = free::lay(layout, &self.boards);
        self.raises = raises_of(layout, &self.boards);
    }

    /// Forgets the base: the table is not a free one.
    pub fn forget(&mut self) {
        if self.base.is_some() {
            self.base = None;
        }
        if !self.raises.is_empty() {
            self.raises.clear();
        }
        if self.arranging || self.hold.is_some() {
            self.stop();
        }
    }

    /// How high `player`'s board lies over the felt.
    #[must_use]
    pub fn raise_of(&self, player: PlayerId) -> f32 {
        self.raises
            .iter()
            .find(|(p, _)| *p == player)
            .map_or(0.0, |(_, r)| *r)
    }

    /// Stops arranging: the table plays again.
    pub fn stop(&mut self) {
        self.arranging = false;
        self.hold = None;
        self.chosen = None;
        self.pressed = None;
        self.grabbed = None;
    }
}

/// Each slot's raise, by its player.
fn raises_of(layout: &TableLayout, boards: &Boards) -> Vec<(PlayerId, f32)> {
    layout
        .slots
        .iter()
        .zip(free::raises(layout, boards))
        .map(|(slot, r)| (slot.player, r))
        .collect()
}

/// Lays the boards again over the base the table already has: what a held
/// board's every move and a reset cost, without seating the whole table
/// again. The tear never runs at a free table.
pub fn relay(duel: &mut Duel) {
    let Some(base) = duel.free.base.as_ref() else {
        return;
    };
    let laid = free::lay(base, &duel.free.boards);
    let raises = raises_of(&laid, &duel.free.boards);
    if duel.settled_layout() != Some(&laid) {
        crate::arrangement::seat(duel, laid);
    }
    if duel.free.raises != raises {
        duel.free.raises = raises;
    }
}

/// The key, the menu's row: arranging on, or off. Only at a free table;
/// elsewhere nothing happens and `false` says so. A board still in the
/// hand is let go first and kept, as a release keeps it: ending the
/// arranging mid-drag commits the drag (`Esc` is the way that throws it
/// away).
pub fn toggle(duel: &mut Duel, settings: &mut crate::settings::ClientSettings) -> bool {
    if duel.arrangement != baylee_client_core::tableview::Arrangement::Free {
        return false;
    }
    if duel.free.arranging {
        let_go(duel, settings);
        duel.free.stop();
    } else {
        if let Some(change) = duel.regroup.take() {
            duel.layout = Some(change.to);
        }
        duel.free.arranging = true;
        // A preview or a pile's fan the pointer had open belongs to the
        // play the boards are now taken from.
        duel.hovered = None;
        duel.hovered_at = None;
        duel.hovered_pile = None;
    }
    true
}

/// Puts the chosen board back where the ring lays it, and keeps that.
pub fn reset_board(duel: &mut Duel, settings: &mut crate::settings::ClientSettings) {
    let Some(board) = duel.free.chosen else {
        return;
    };
    if let Some(cell) = duel.free.boards.get_mut(board) {
        *cell = None;
    }
    duel.free.hold = None;
    keep(duel, settings);
}

/// Puts every board back where the ring lays it, and keeps that.
pub fn reset_all(duel: &mut Duel, settings: &mut crate::settings::ClientSettings) {
    duel.free.boards = [None; MAX_SEATS];
    duel.free.hold = None;
    keep(duel, settings);
}

/// The hand lets go of the board it holds, if it holds one: what it
/// changed — a place, a turn, a size, or only which board lies on top — is
/// kept on this device, once.
pub fn let_go(duel: &mut Duel, settings: &mut crate::settings::ClientSettings) {
    if duel.free.hold.take().is_none() {
        return;
    }
    duel.free.grabbed = None;
    let seats = duel.free.seats;
    if settings.table.free.at(seats) != duel.free.boards {
        settings.table.free.set(seats, &duel.free.boards);
        duel.free.boards = settings.table.free.at(seats);
        settings.save();
    }
}

/// Writes the placements to the device and lays them.
fn keep(duel: &mut Duel, settings: &mut crate::settings::ClientSettings) {
    relay(duel);
    let seats = duel.free.seats;
    settings.table.free.set(seats, &duel.free.boards);
    // Read back through the store's own rule (an untouched, unranked board
    // is forgotten), so what the table holds is what the file says.
    duel.free.boards = settings.table.free.at(seats);
    settings.save();
}

/// Whether a board has anything to put back: *Reset board* is live.
#[must_use]
pub fn chosen_is_placed(duel: &Duel) -> bool {
    duel.free
        .chosen
        .and_then(|i| duel.free.boards.get(i).copied().flatten())
        .is_some_and(|p| !p.untouched())
}

/// Whether any board has anything to put back: *Reset all* is live.
#[must_use]
pub fn any_placed(duel: &Duel) -> bool {
    duel.free.boards.iter().flatten().any(|p| !p.untouched())
}

// ------------------------------------------------------------- the frame

/// How far the knob stands off its board's edge, in the HUD's pixels.
pub const KNOB_REACH: f32 = 26.0;
/// The knob's diameter.
const KNOB: f32 = 16.0;
/// A corner square's side.
const CORNER: f32 = 12.0;
/// How far from a corner's or the knob's middle a press still takes it: a
/// little more than the drawn size, as a touch target is.
const GRAB: f32 = 13.0;
/// The outline's thickness.
const LINE: f32 = 2.0;
/// How long after a click on a body (its release) a second press on the
/// same body puts the board back.
const DOUBLE_CLICK: f32 = 0.4;

/// One board's frame as the eye sees it, in the HUD's pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// Its place counted from mine.
    pub board: usize,
    /// The slot's index in the layout.
    pub index: usize,
    /// The footprint's four corners: near-left, near-right, far-right,
    /// far-left ("far" toward the middle of the table).
    pub corners: [Vec2; 4],
    /// The knob's middle.
    pub knob: Vec2,
    /// Where its stalk leaves the board: the middle of the far edge.
    pub stalk: Vec2,
    /// How high the board lies.
    pub raise: f32,
}

/// Every board's frame through `lens`, lowest first (the stacking order).
#[must_use]
pub fn frames(layout: &TableLayout, table: &FreeTable, lens: &Lens) -> Vec<Frame> {
    free::stacking(layout, &table.boards)
        .into_iter()
        .filter_map(|index| {
            let slot = layout.slots.get(index)?;
            if slot.parked {
                return None;
            }
            let raise = table.raise_of(slot.player);
            let outline = free::outline(slot);
            let mut corners = [Vec2::ZERO; 4];
            for (at, point) in corners.iter_mut().zip(outline) {
                *at = lens.project_world(to_world(point, TABLE_Y + raise))?;
            }
            let middle = corners.iter().copied().sum::<Vec2>() / 4.0;
            let stalk = (corners[2] + corners[3]) / 2.0;
            let out = (stalk - middle).try_normalize().unwrap_or(Vec2::NEG_Y);
            Some(Frame {
                board: slot.ring_index,
                index,
                corners,
                knob: stalk + out * KNOB_REACH,
                stalk,
                raise,
            })
        })
        .collect()
}

/// What a press at `cursor` takes: the knob or a corner of the highest
/// board that has one there, else the body of the highest board under it
/// (read on the plane that board lies at), and the table point the press
/// stands for.
#[must_use]
pub fn pick(
    layout: &TableLayout,
    frames: &[Frame],
    lens: &Lens,
    cursor: Vec2,
) -> Option<(Frame, Grip, Vec2)> {
    let on = |frame: &Frame| {
        lens.on_plane(cursor, TABLE_Y + frame.raise)
            .map(|w| Vec2::new(w.x, -w.z))
    };
    for frame in frames.iter().rev() {
        let grip = if frame.knob.distance(cursor) <= GRAB {
            Some(Grip::Turn)
        } else if frame.corners.iter().any(|c| c.distance(cursor) <= GRAB) {
            Some(Grip::Scale)
        } else {
            None
        };
        if let (Some(grip), Some(at)) = (grip, on(frame)) {
            return Some((*frame, grip, at));
        }
    }
    frames.iter().rev().find_map(|frame| {
        let at = on(frame)?;
        let slot = layout.slots.get(frame.index)?;
        free::holds(slot, at).then_some((*frame, Grip::Move, at))
    })
}

/// The seats' own ink and the frames: interface nodes that are the table's.
type TableInk = Or<(With<crate::hud::SeatBarRoot>, With<BoardFrames>)>;

/// Whether a press under the mouse belongs to the HUD and not to the
/// table: any interface node under it but the seats' own ink (plates,
/// steps) and the frames, which are the table's.
#[derive(SystemParam)]
pub struct OverTheHud<'w, 's> {
    hovers: Option<Res<'w, HoverMap>>,
    nodes: Query<'w, 's, (), With<Node>>,
    table_ink: Query<'w, 's, (), TableInk>,
    parents: Query<'w, 's, &'static ChildOf>,
}

impl OverTheHud<'_, '_> {
    /// Whether the mouse is over a control of the HUD.
    fn mouse(&self) -> bool {
        self.hovers
            .as_ref()
            .and_then(|h| h.get(&PointerId::Mouse))
            .is_some_and(|hits| {
                hits.keys()
                    .any(|&e| self.nodes.contains(e) && !self.is_table_ink(e))
            })
    }

    /// Whether `entity` is the seats' ink or a frame.
    pub fn is_table_ink(&self, entity: Entity) -> bool {
        let mut at = Some(entity);
        for _ in 0..12 {
            let Some(e) = at else {
                return false;
            };
            if self.table_ink.contains(e) {
                return true;
            }
            at = self.parents.get(e).ok().map(ChildOf::parent);
        }
        false
    }

    /// Whether a press on `entity` is the table's (a card, a pile, the felt,
    /// a seat's plate or step), which arranging answers instead of play.
    #[must_use]
    pub fn on_the_table(&self, entity: Entity) -> bool {
        !self.nodes.contains(entity) || self.is_table_ink(entity)
    }
}

/// Where the pointer reads the table, for [`covered`]: the window, its UI
/// scale and the rig the table is drawn from.
#[derive(SystemParam)]
pub struct Covering<'w, 's> {
    windows: Query<'w, 's, &'static Window>,
    ui: Option<Res<'w, UiScale>>,
    shown: Option<Res<'w, ShownRig>>,
}

impl Covering<'_, '_> {
    /// Whether the table card `object`, met by the pointer at `position`
    /// (logical window pixels, as picking reports it), lies there under a
    /// board drawn over its own: see [`covered`].
    #[must_use]
    pub fn covered(&self, duel: &Duel, position: Vec2, object: baylee_core::ids::ObjectId) -> bool {
        if duel.free.raises.iter().all(|(_, raise)| *raise <= 0.0) {
            return false;
        }
        let (Ok(window), Some(rig)) = (
            self.windows.single(),
            self.shown.as_ref().and_then(|s| s.rig()),
        ) else {
            return false;
        };
        let scale = self.ui.as_ref().map_or(1.0, |ui| ui.0.max(f32::EPSILON));
        let lens = Lens::new(rig, crate::hud::scale::space(window, self.ui.as_deref()));
        covered(duel, &lens, position / scale, object)
    }
}

/// Whether the table card `object`, under the pointer at `at` (HUD units),
/// lies under a board drawn over its own there. A board laid over another
/// is drawn over the other's cards (`free::RAISE`), and the cards' meshes
/// are what picking finds — the mats take no press — so without this a
/// press on the bare felt of the board on top would tap, target or preview
/// a permanent the player cannot see. The pointer reaches the board on
/// top, and the card under it answers nothing until that board is moved.
#[must_use]
pub fn covered(duel: &Duel, lens: &Lens, at: Vec2, object: baylee_core::ids::ObjectId) -> bool {
    if duel.arrangement != baylee_client_core::tableview::Arrangement::Free {
        return false;
    }
    let (Some(layout), Some(board)) = (duel.layout.as_ref(), duel.board.as_ref()) else {
        return false;
    };
    let Some(owner) = board_drawing(board, object) else {
        return false;
    };
    let order = free::stacking(layout, &duel.free.boards);
    let Some(mine) = order.iter().position(|&i| layout.slots[i].player == owner) else {
        return false;
    };
    order[mine + 1..].iter().any(|&i| {
        let slot = &layout.slots[i];
        !slot.parked
            && lens
                .on_plane(at, TABLE_Y + duel.free.raise_of(slot.player))
                .is_some_and(|w| free::holds(slot, Vec2::new(w.x, -w.z)))
    })
}

/// The seat whose board draws `object`: a card in its rows, or one on a
/// pile it keeps.
fn board_drawing(
    board: &baylee_client_core::board::BoardModel,
    object: baylee_core::ids::ObjectId,
) -> Option<PlayerId> {
    board
        .pods
        .iter()
        .find(|pod| {
            pod.lanes
                .iter()
                .flat_map(|lane| &lane.groups)
                .flat_map(baylee_client_core::board::CardGroup::with_attached)
                .any(|group| group.representative == object || group.members.contains(&object))
                || pod.piles.iter().any(|pile| {
                    pile.top == Some(object)
                        || pile
                            .fan
                            .iter()
                            .chain(&pile.rest)
                            .any(|card| card.object == object)
                })
        })
        .map(|pod| pod.player)
}

/// The pointer's hands on the boards, while the player is arranging: a
/// press takes a board by its knob, a corner or its body (the highest
/// first), every frame it is held carries it, the release keeps it on this
/// device. A double click on a body puts that board back. Nothing at a
/// table that is not arranging.
#[allow(clippy::too_many_arguments)] // the input, the window, the rig, the store
pub fn hold_the_boards(
    mut duel: ResMut<Duel>,
    mut settings: ResMut<crate::settings::ClientSettings>,
    buttons: Option<Res<ButtonInput<MouseButton>>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    shown: Res<ShownRig>,
    hud: OverTheHud,
    time: Res<Time<Real>>,
) {
    // Read, not borrowed: a `ResMut` deref'd mutably marks the duel changed.
    if !duel.free.arranging {
        return;
    }
    let Some(buttons) = buttons else {
        return;
    };
    let (Ok(window), Some(rig)) = (windows.single(), shown.rig()) else {
        return;
    };
    let lens = Lens::new(rig, crate::hud::scale::space(window, ui.as_deref()));
    let cursor = crate::hud::scale::cursor(window, ui.as_deref());
    if buttons.just_pressed(MouseButton::Left)
        && let Some(cursor) = cursor
        && !hud.mouse()
    {
        take(&mut duel, &mut settings, &lens, cursor, time.elapsed_secs());
    }
    let Some(hold) = duel.free.hold else {
        return;
    };
    if buttons.pressed(MouseButton::Left) {
        let snap = keys
            .as_ref()
            .is_some_and(|k| k.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]));
        if let Some(cursor) = cursor {
            carry(&mut duel, hold, &lens, cursor, snap);
        }
        return;
    }
    // Let go. A body let go where it was pressed is a click, and the first
    // of a double click is timed from here; a board carried away is not.
    let clicked = hold.grip == Grip::Move
        && cursor
            .zip(duel.free.grabbed)
            .is_some_and(|(now, at)| now.distance(at) <= CLICK_SLOP);
    duel.free.pressed = clicked.then_some((time.elapsed_secs(), hold.board));
    let_go(&mut duel, &mut settings);
}

/// How far (HUD px) the pointer may stray between a press and its release
/// and still have clicked rather than dragged.
const CLICK_SLOP: f32 = 4.0;

/// A press: which board it takes, by what; or the double click that puts a
/// board back.
fn take(
    duel: &mut Duel,
    settings: &mut crate::settings::ClientSettings,
    lens: &Lens,
    cursor: Vec2,
    now: f32,
) {
    let Some(layout) = duel.layout.as_ref() else {
        return;
    };
    let frames = frames(layout, &duel.free, lens);
    let Some((frame, grip, at)) = pick(layout, &frames, lens, cursor) else {
        // A press on bare felt chooses nothing.
        duel.free.chosen = None;
        duel.free.pressed = None;
        return;
    };
    let Some(slot) = layout.slots.get(frame.index).copied() else {
        return;
    };
    let board = frame.board;
    duel.free.chosen = Some(board);
    if grip == Grip::Move
        && duel
            .free
            .pressed
            .is_some_and(|(when, which)| which == board && now - when <= DOUBLE_CLICK)
    {
        duel.free.pressed = None;
        reset_board(duel, settings);
        return;
    }
    // The release says whether this press was a click (`hold_the_boards`).
    duel.free.pressed = None;
    duel.free.grabbed = Some(cursor);
    free::to_top(&mut duel.free.boards, board);
    let from = duel.free.boards[board].unwrap_or(Placed::UNTOUCHED);
    duel.free.hold = Some(Hold {
        board,
        grip,
        from,
        at,
        pivot: slot.footprint_center(),
    });
    duel.free.plane = frame.raise;
    // Taken to the top: the stack is laid again at once, so the board in
    // the hand is drawn over the ones it is moved across.
    relay(duel);
}

/// A held board, carried to where the pointer is now.
fn carry(duel: &mut Duel, hold: Hold, lens: &Lens, cursor: Vec2, snap: bool) {
    let Some(base) = duel.free.base.as_ref() else {
        return;
    };
    let (Some(felt), Some(slot)) = (
        base.extent(),
        base.slots.iter().find(|s| s.ring_index == hold.board),
    ) else {
        return;
    };
    let Some(now) = lens
        .on_plane(cursor, TABLE_Y + duel.free.plane)
        .map(|w| Vec2::new(w.x, -w.z))
    else {
        return;
    };
    let placed = hold.to(slot, felt, now, snap);
    if duel.free.boards[hold.board] != Some(placed) {
        duel.free.boards[hold.board] = Some(placed);
        relay(duel);
    }
}

// ------------------------------------------------------------ the drawing

/// The root of the boards' frames: over the table, under the HUD, its
/// parts never pickable (the press is read by [`pick`], from the same
/// geometry they are drawn from).
#[derive(Component)]
pub struct BoardFrames;

/// One part of one board's frame.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct FramePart {
    /// The board's place counted from mine.
    pub board: usize,
    /// Which part.
    pub part: Part,
}

/// The parts of a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// One of the outline's four edges.
    Edge(u8),
    /// One of the four corner squares.
    Corner(u8),
    /// The knob's stalk.
    Stalk,
    /// The knob.
    Knob,
}

/// The base width of a line node, scaled to each edge's length.
const LINE_BASE: f32 = 100.0;

/// What the frames were last built for: the boards on the felt.
#[derive(Default)]
pub struct FramesBuilt(Option<Vec<usize>>);

/// Builds the frames while the player arranges, one set per board on the
/// felt, and takes them down otherwise.
pub fn sync_the_frames(
    mut commands: Commands,
    duel: Res<Duel>,
    roots: Query<Entity, With<BoardFrames>>,
    mut built: Local<FramesBuilt>,
) {
    let boards: Option<Vec<usize>> = duel
        .free
        .arranging
        .then(|| {
            duel.layout
                .as_ref()
                .map(|l| l.on_felt().map(|s| s.ring_index).collect::<Vec<usize>>())
        })
        .flatten();
    if built.0 == boards && (boards.is_none() || !roots.is_empty()) {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    built.0.clone_from(&boards);
    let Some(boards) = boards else {
        return;
    };
    let root = commands
        .spawn((
            BoardFrames,
            crate::table::DuelStage,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            Pickable::IGNORE,
            // With the seats' ink: over the felt, under every panel the
            // player summons and under the hand zone.
            GlobalZIndex(-1),
        ))
        .id();
    for board in boards {
        let mut parts: Vec<Entity> = Vec::new();
        for k in 0..4_u8 {
            parts.push(line(&mut commands, board, Part::Edge(k)));
        }
        parts.push(line(&mut commands, board, Part::Stalk));
        for k in 0..4_u8 {
            parts.push(square(&mut commands, board, Part::Corner(k), CORNER, 2.0));
        }
        parts.push(square(&mut commands, board, Part::Knob, KNOB, KNOB / 2.0));
        commands.entity(root).add_children(&parts);
    }
}

/// A line part: a bar [`LINE_BASE`] wide, stretched and turned into place.
fn line(commands: &mut Commands, board: usize, part: Part) -> Entity {
    commands
        .spawn((
            FramePart { board, part },
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: px(LINE_BASE),
                height: px(LINE),
                ..default()
            },
            BackgroundColor(Color::NONE),
            UiTransform::default(),
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id()
}

/// A handle: a square (or with `radius` half its side, a disc) with a
/// light rim over a dark ground, so it reads on felt and on cards alike.
fn square(commands: &mut Commands, board: usize, part: Part, side: f32, radius: f32) -> Entity {
    commands
        .spawn((
            FramePart { board, part },
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: px(side),
                height: px(side),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(radius)),
                ..default()
            },
            BackgroundColor(palette::DIALOG),
            BorderColor::all(palette::DIALOG_INK),
            BoxShadow(vec![ShadowStyle {
                color: palette::SHADOW,
                x_offset: Val::Px(0.0),
                y_offset: Val::Px(1.0),
                spread_radius: Val::Px(0.0),
                blur_radius: Val::Px(3.0),
            }]),
            UiTransform::default(),
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id()
}

/// How one part is drawn: where, turned how, stretched how, in what ink.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drawn {
    at: Vec2,
    turn: f32,
    stretch: f32,
    ink: Color,
}

/// The ink of a board's frame: the live gold for the board last taken, the
/// HUD's ivory for the others, brighter under the pointer.
fn ink(chosen: bool, lit: bool) -> Color {
    let base = if chosen {
        palette::ACTIVE
    } else {
        palette::DIALOG_INK
    };
    if lit || chosen {
        base
    } else {
        base.with_alpha(0.72)
    }
}

/// The frames as last drawn, in the HUD's pixels: what `/state` reports, so
/// a harness can take a board by its knob or a corner.
#[derive(Resource, Default, Clone, Debug, PartialEq)]
pub struct FramesShown(pub Vec<Frame>);

/// Where each part of each frame stands this frame, from the rig the camera
/// was just set from (as the seats' ink is placed): written only where it
/// changed, so a still table under a still pointer writes nothing.
#[allow(clippy::type_complexity, clippy::too_many_lines)] // a Bevy query; one arm per part
pub fn place_the_frames(
    duel: Res<Duel>,
    shown: Res<ShownRig>,
    mut seen: ResMut<FramesShown>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    mut parts: Query<(
        &FramePart,
        &mut UiTransform,
        &mut BackgroundColor,
        &mut BorderColor,
        &mut Visibility,
    )>,
) {
    if !duel.free.arranging || parts.is_empty() {
        if !seen.0.is_empty() {
            seen.0.clear();
        }
        return;
    }
    let (Some(layout), Ok(window), Some(rig)) =
        (duel.layout.as_ref(), windows.single(), shown.rig())
    else {
        return;
    };
    let lens = Lens::new(rig, crate::hud::scale::space(window, ui.as_deref()));
    let frames = frames(layout, &duel.free, &lens);
    if seen.0 != frames {
        seen.0.clone_from(&frames);
    }
    let cursor = crate::hud::scale::cursor(window, ui.as_deref());
    let held = duel.free.hold.map(|h| (h.board, h.grip));
    let under = held.or_else(|| {
        cursor
            .and_then(|c| pick(layout, &frames, &lens, c))
            .map(|(f, g, _)| (f.board, g))
    });
    for (part, mut transform, mut ground, mut rim, mut visibility) in &mut parts {
        let Some(frame) = frames.iter().find(|f| f.board == part.board) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let chosen = duel.free.chosen == Some(frame.board);
        let lit = |grip: Grip| under == Some((frame.board, grip));
        let drawn = match part.part {
            Part::Edge(k) => {
                let (a, b) = (
                    frame.corners[usize::from(k)],
                    frame.corners[usize::from((k + 1) % 4)],
                );
                along(a, b, ink(chosen, lit(Grip::Move)))
            }
            Part::Stalk => along(frame.stalk, frame.knob, ink(chosen, lit(Grip::Turn))),
            Part::Corner(k) => Drawn {
                at: frame.corners[usize::from(k)] - Vec2::splat(CORNER / 2.0),
                turn: edge_turn(frame.corners[0], frame.corners[1]),
                stretch: 1.0,
                ink: ink(chosen, lit(Grip::Scale)),
            },
            Part::Knob => Drawn {
                at: frame.knob - Vec2::splat(KNOB / 2.0),
                turn: 0.0,
                stretch: 1.0,
                ink: ink(chosen, lit(Grip::Turn)),
            },
        };
        let want = UiTransform {
            translation: Val2::new(Val::Px(drawn.at.x), Val::Px(drawn.at.y)),
            rotation: Rot2::radians(drawn.turn),
            scale: if matches!(part.part, Part::Edge(_) | Part::Stalk) {
                Vec2::new(drawn.stretch, 1.0)
            } else {
                Vec2::ONE
            },
        };
        transform.set_if_neq(want);
        visibility.set_if_neq(Visibility::Inherited);
        match part.part {
            Part::Edge(_) | Part::Stalk => {
                ground.set_if_neq(BackgroundColor(drawn.ink));
            }
            Part::Corner(_) | Part::Knob => {
                let fill = if chosen || under.is_some_and(|(b, _)| b == frame.board) {
                    drawn.ink
                } else {
                    palette::DIALOG
                };
                ground.set_if_neq(BackgroundColor(fill));
                rim.set_if_neq(BorderColor::all(if chosen {
                    palette::DIALOG
                } else {
                    drawn.ink
                }));
            }
        }
    }
}

/// A line part from `a` to `b`: its node's middle on the segment's middle,
/// turned along it and stretched to its length (`UiTransform` turns and
/// stretches about the node's middle).
fn along(a: Vec2, b: Vec2, ink: Color) -> Drawn {
    let middle = (a + b) / 2.0;
    Drawn {
        at: middle - Vec2::new(LINE_BASE, LINE) / 2.0,
        turn: edge_turn(a, b),
        stretch: a.distance(b) / LINE_BASE,
        ink,
    }
}

/// The screen angle of the segment from `a` to `b` (y down), as the seats'
/// shelves are turned.
fn edge_turn(a: Vec2, b: Vec2) -> f32 {
    let d = b - a;
    d.y.atan2(d.x)
}

/// The board the slot list holds at `ring_index`, if it is on the felt.
#[must_use]
pub fn slot_of(layout: &TableLayout, ring_index: usize) -> Option<&SeatSlot> {
    layout.on_felt().find(|s| s.ring_index == ring_index)
}

/// Registers the hands and the frames.
pub fn plugin(app: &mut App) {
    app.init_resource::<FramesShown>();
    app.add_systems(
        Update,
        (
            hold_the_boards
                .after(crate::arrangement::choose)
                .before(crate::table::sync_scene),
            sync_the_frames.after(hold_the_boards),
            place_the_frames
                .after(sync_the_frames)
                .after(crate::table::apply_camera_rig),
        )
            .in_set(crate::DuelSet::Present)
            .run_if(not(in_state(crate::DuelPhase::Closed))),
    );
}
