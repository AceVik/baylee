//! The drawer: what a question needs when it is more than one line.
//!
//! The shelf answers every question that fits on a line — the sentence, the
//! answers, the armed deed, a refusal. This is the other half of AX §5: a
//! panel that grows *upward* out of the shelf for the five things that are
//! more than a line, and that is closed the rest of the time.
//!
//! - a **pick hint**, for a choice that is answered by clicking the table;
//! - combat's **aim** and the **threat** coming the other way;
//! - the **number stepper**;
//! - the **creature-type filter**;
//! - the **indexed chooser** — a colour, a seat, a card, a target.
//!
//! Three things about its shape were measured rather than designed, and each
//! of them is a trap the first draft walked into.
//!
//! **It is not a child of the hand zone.** §5 said it was, and the zone
//! stands on `Overflow::clip()` ([`crate::hud::hand::spawn_hand_zone`]): a
//! child whose bottom edge sits a pixel under the zone's *top* edge and grows
//! upward is cut to that one pixel. Nothing about it would have looked
//! misconfigured — the drawer would simply have been absent. So it is an
//! absolute node of its own in the HUD root, a sibling of the shelf, exactly
//! as the slip row it replaces was.
//!
//! The open sheet and its compact bar share a centred bottom anchor. The
//! shelf below can rearrange as the other table controls gain or lose room.
//!
//! **It has a revision of its own.** [`super::sync_ledge`] despawns every
//! child of the shelf on each rebuild, and [`super::LedgeRevision`] sees none
//! of what this panel draws: the filter text, the picked row, the stepper's
//! value and the combat focus all change with no new snapshot behind them.
//! A drawer governed by the shelf's counter would be a panel that redraws
//! when nothing in it moved and stands still when everything in it did.

use super::*;

use baylee_client_core::Prompt;
use baylee_client_core::combat::forecast::ForecastCache;
use baylee_client_core::decisionfold::{Asked, Fate, Hung, reconcile};
use baylee_engine::choice::Pending;

mod attack;
mod block;
mod cards;
mod chooser;
mod compact;
mod damage;
mod kept;
pub(in crate::hud) mod place;
mod review;
mod targets;
mod touch;

use cards::selected_targets;
use chooser::chooser;
pub use kept::DrawerReading;
use place::Clear;
use targets::{selected_target_cards, target_filters, target_reading};

/// Combat's two named lists, the attack and the block declaration; at most
/// one of them reads anything for a question.
fn combat_reading(
    duel: &Duel,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
    lines: &mut Vec<Line>,
    rows: &mut Vec<crate::choices::ChoiceOption>,
) {
    attack::reading(duel, lang, texts, lines, rows);
    block::reading(duel, lang, texts, lines, rows);
}
pub use attack::FOLD as ATTACK_LIST_FOLD;
pub(in crate::hud) mod sheet;

pub use sheet::sheet_asked;
#[cfg(test)]
pub use sheet::sheet_up;
pub use sheet::{SheetPill, SheetSource, SheetTitle};

/// The widest, which is the slip's old ceiling: past this a line of prose
/// stops being one line and starts being a paragraph.
pub(super) const MAX_W: f32 = 620.0;

/// Side padding.
const PAD_X: f32 = 16.0;

/// Top and bottom padding. Smaller than the sides because the bottom edge is
/// not really there — the panel runs into the shelf.
const PAD_Y: f32 = 10.0;

/// Between one row and the next.
const ROW_GAP: f32 = 7.0;
const FOLDED_SCALE: f32 = 0.08;

/// A written line that is about the choice rather than being one of its
/// answers: the pick hint.
const HINT_PT: f32 = 12.0;

/// Combat's two lines, which are a little louder than the hint because one of
/// them is about damage arriving.
const LINE_PT: f32 = 13.0;

/// The number being chosen, which is the one numeral on this panel and is
/// read rather than pressed.
const NUMBER_PT: f32 = 20.0;

/// A step button is square.
const STEP: f32 = 30.0;

/// Between the two arrows and the number between them.
const STEP_GAP: f32 = 10.0;

/// The mana symbol a chooser row leads with. Large, because for the colour
/// chooser it is the whole answer — there is no word beside it.
const PIP_PT: f32 = 20.0;

/// A cost drawn after a row's words, which is read and not chosen.
const COST_PT: f32 = 15.0;

/// Between a row's parts, and between two rows.
const ROW_INNER_GAP: f32 = 5.0;

/// Subtle selection wash; the contrasting border carries the selected state.
pub(super) const PICKED_WASH: f32 = 0.10;

/// Inset controls share the dock ground and ivory text. Their quiet border
/// stays darker than the outer champagne trim so selected rows remain clear.
pub(super) const PANEL_KEY: (Color, Color, Color) = (
    palette::DOCK_GROUND,
    palette::DIALOG_LINE,
    palette::DOCK_INK,
);

/// The drawer's positioning node, which outlives every rebuild.
///
/// A marker on the node rather than on the panel, because the panel is what
/// comes and goes: this node is spawned once with the shelf, is exempted from
/// [`super::super::overlay::sync_overlay`]'s sweep by the same name, and is
/// empty whenever there is nothing to draw.
#[derive(Component)]
pub struct DrawerRoot;

/// Where the panel is in its own opening, and which way it is going.
///
/// Its own state and not the sheet's, for the reason `hud/motion.rs` gives:
/// the two are despawned by different systems and a shared component would
/// have to be told which. `t` is reset rather than reversed when the
/// direction changes, because the two spans and the two curves are different
/// — [`motion::ZOOM_OUT`] is shorter than [`motion::ZOOM_IN`] on purpose.
#[derive(Component, Default)]
pub struct DrawerZoom {
    /// 0 at the start of the movement, 1 at its end.
    t: f32,
    /// Whether this is the way out.
    closing: bool,
}

/// One written line above the rows.
#[derive(Clone, PartialEq, Debug)]
struct Line {
    text: String,
    size: f32,
    /// The only thing that varies: an attack that reaches this seat is
    /// written in [`palette::DANGER`] and everything else is quiet.
    ink: Color,
}

/// A public card on the sheet, or repeated in the selected strip.
#[derive(Clone, PartialEq, Debug)]
struct SelectedTarget {
    object: ObjectId,
    name: String,
    art: Option<baylee_client_core::images::ImageKey>,
    copies: usize,
    tapped: bool,
    combat: Option<char>,
    endangered: bool,
    /// What the pick comes to, and whether it kills.
    outcome: Option<(String, bool)>,
    colors: baylee_core::color::ColorSet,
    pt: Option<(i16, i16)>,
}

/// What the drawer is drawing, so it is not drawn again for nothing.
///
/// Every field is *what came out*, not what went in — the rows as they are
/// written, the value as it stands, the centre as it was placed. That is the
/// stricter comparison of the two: a new snapshot of the game that changes
/// none of them changes nothing on this panel, and rebuilding for it would
/// take a list out from under a pointer that was about to press it.
///
/// There is no `seq` here for exactly that reason, and no `lang`: a language
/// is already in every string below.
#[derive(Resource, Default, Clone, PartialEq, Debug)]
pub struct DrawerRevision {
    decision_id: Option<baylee_client_core::interaction::DecisionId>,
    /// The hint and combat's two lines, in the order they are drawn.
    lines: Vec<Line>,
    /// The value of the number being chosen, when one is.
    number: Option<u32>,
    damage: Option<damage::Share>,
    review: Option<review::Review>,
    /// What has been typed into the creature-type filter, when it is open.
    /// `Some("")` is an open and empty box, which is not the same as no box.
    ///
    /// This is the one field that keeps the drawer open on its own, and
    /// [`DrawerRevision::empty`] leans on it: a creature type is chosen from
    /// three hundred and fifty, so the list is cut to twelve and a filter that
    /// matches nothing leaves **no rows at all**. The box has to stay drawn
    /// there — it is where the typing goes, and a drawer that shut on the
    /// letter that narrowed the list to nothing would take the way out with
    /// it.
    filter: Option<String>,
    /// Every row of the indexed chooser, exactly as [`crate::choices`] wrote
    /// them.
    rows: Vec<crate::choices::ChoiceOption>,
    seat_filters: Vec<crate::choices::ChoiceOption>,
    previews: Vec<(usize, ObjectId)>,
    faces: Vec<SelectedTarget>,
    /// Only the combat and targeting lists scroll the whole sheet.
    room: Option<f32>,
    /// Chosen objects repeated at the foot, including ones hidden by a filter
    /// or standing on another page.
    selected_targets: Vec<SelectedTarget>,
    /// Which row has already been taken.
    picked: Option<usize>,
    /// The sheet's head, and whether it is folded to its pill.
    head: Option<sheet::Head>,
    compact: Option<compact::Summary>,
    /// The creature-type chooser's quick list: the deck's most-played
    /// offered types, each with its count (item 8).
    quick: Vec<crate::choices::ChoiceOption>,
    /// The letter group the type chooser's full list shows, while it
    /// stands (`typechooser::GROUPS`).
    group: Option<usize>,
    /// The compact layout and the actual touch controls are independent on
    /// desktop and in a browser with both mouse and touchscreen.
    phone: bool,
    /// Under a phone's table the bar is the question's: a folded question
    /// stands in its middle, and the fight is told there
    /// ([`fight_in_the_bar`]).
    bar: bool,
    controls: Controls,
    /// A controller is in hand: no sentence speaks of a finger.
    by_pad: bool,
    /// The fold control's key cap, which a player may rebind.
    fold_cap: Option<String>,
    /// What the name chooser draws beside its box, while a name is asked.
    naming: Option<Naming>,
}

/// The line under the name chooser's box that says which name is chosen and
/// how it is sent.
#[derive(Component)]
pub struct NamingHint;

/// The name chooser's search as the drawer draws it.
#[derive(Clone, Debug, PartialEq)]
struct Naming {
    /// The filter builder, while its gear is open.
    panel: Option<baylee_client_core::filterdialog::FilterPanel>,
    /// What the question restricts itself to, in words.
    restriction: Option<String>,
    /// The gateway's table, which the builder offers from.
    facts: Option<std::sync::Arc<baylee_client_core::cardquery::PoolFacts>>,
    /// The ban lists the client holds, likewise.
    lists: Option<std::sync::Arc<baylee_client_core::cardquery::ListShelf>>,
    /// What to say when the box asks what only a gateway answers, while this
    /// client has not got it.
    lacking: Option<Phrase>,
    /// Which name is chosen and how it is sent (`choices::naming_hint`).
    hint: String,
    /// Whether the `?` syntax help sheet is open under the box.
    syntax_open: bool,
}

/// Whether the card-name chooser's `?` search syntax sheet is open.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct DrawerSyntax {
    /// Open under the search field, mutually exclusive with the gear's builder.
    pub open: bool,
}

/// Marker on the card-name chooser's `?` syntax help button.
#[derive(Component)]
pub struct DrawerSyntaxHelp;

impl DrawerRevision {
    /// Whether all it draws is one written line (a line of combat, a pick
    /// hint): one row high, as the folded pill is, so it may stand beside
    /// the players' strip (`place`).
    fn lines_only(&self) -> bool {
        self.head.is_none()
            && self.lines.len() <= 1
            && self.number.is_none()
            && self.damage.is_none()
            && self.review.is_none()
            && self.filter.is_none()
            && self.rows.is_empty()
            && self.quick.is_empty()
            && self.selected_targets.is_empty()
    }

    /// Whether there is anything at all to draw.
    fn empty(&self) -> bool {
        self.head.is_none()
            && self.lines.is_empty()
            && self.number.is_none()
            && self.damage.is_none()
            && self.review.is_none()
            && self.filter.is_none()
            // Rows are drawn even when the list is empty *if* a filter is
            // open — see the filter's own comment — but an empty list with no
            // filter is a chooser with nothing in it, which is no chooser.
            && self.rows.is_empty()
            && self.selected_targets.is_empty()
    }
}

/// Where the drawer stands: across the window, over the shelf's top edge.
///
/// Its own function so a test can read it without an app, which is what the
/// slip row it replaces had for the same reason.
pub(in crate::hud) fn root_node() -> Node {
    Node {
        position_type: PositionType::Absolute,
        // One pixel of overlap with the shelf's lip, so the panel's own
        // bottom edge and the lip are one line and not two.
        bottom: drawer_bottom(false),
        left: px(0),
        right: px(0),
        display: Display::Grid,
        grid_template_columns: vec![GridTrack::fr(1.0)],
        justify_items: JustifyItems::Center,
        align_items: AlignItems::End,
        ..default()
    }
}

/// The replay's turn track stands above the ordinary shelf. Keep the
/// incoming combat summary clear of it even when the hand is folded.
fn drawer_bottom(replaying: bool) -> Val {
    px(drawer_foot(replaying))
}

/// [`drawer_bottom`] in logical pixels over the window's foot.
pub(in crate::hud) fn drawer_foot(replaying: bool) -> f32 {
    let extra = if replaying {
        super::replay_bar::BAR_H - hand::LEDGE_H
    } else {
        0.0
    };
    hand::HAND_ZONE_H - 1.0 + extra
}

/// How wide the drawer must stand to stay one row high (`place`): the folded
/// pill at whatever width it gets (its title is cut to fit), a single
/// written line unwrapped (`hud::text_width`, which errs wide); `None` for a
/// sheet.
fn one_row(asked: Asked, next: &DrawerRevision) -> Option<f32> {
    match asked {
        Asked::Pill => Some(0.0),
        Asked::Sheet if next.lines_only() => next.lines.first().map(|line| {
            let size = next.controls.size(line.size) * crate::hud::UI_SCALE;
            crate::hud::text_width(&line.text, size, false) + 2.0 * PAD_X + 2.0
        }),
        _ => None,
    }
}

/// The panel's lower edge: open into the shelf it grows out of, or closed
/// and rounded where it stands on the players' strip ([`Clear::lift`]).
/// Written only when it differs: a changed `Node` lays the interface out
/// again.
fn lip(mut node: Mut<Node>, lifted: bool, pill: bool) {
    let radius = if pill { 8.0 } else { BTN_R };
    let foot = bevy::ui::CornerRadius::from(if lifted { px(radius) } else { px(0) });
    if node.border_radius.bottom_left != foot || node.border_radius.bottom_right != foot {
        node.border_radius.bottom_left = foot;
        node.border_radius.bottom_right = foot;
    }
    let edge = if lifted || pill { px(1) } else { px(0) };
    if node.border.bottom != edge {
        node.border.bottom = edge;
    }
}

/// Spawns the node the panel hangs from, once, beside the shelf.
pub(in crate::hud) fn spawn_drawer_root(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            DrawerRoot,
            root_node(),
            ZIndex(Z_LEDGE),
            // The node is the width of the window and is empty most of the
            // time; a pickable one would take every click aimed at the table
            // under it. The panel inside it is pickable in its own right.
            Pickable::IGNORE,
        ))
        .id()
}

/// Where the bar was last laid out to ask its question.
type BarsMiddle<'w, 's> = Query<
    'w,
    's,
    (&'static ComputedNode, &'static bevy::ui::UiGlobalTransform),
    With<super::rail::QuestionPlace>,
>;

/// The room a phone's bar leaves between what goes back and what sends, in a
/// window `across`. `None` until it is laid out.
fn between_the_answers(middle: &BarsMiddle, across: f32) -> Option<Clear> {
    let (computed, at) = middle.iter().find(|(node, _)| node.size().x > 0.0)?;
    let scale = computed.inverse_scale_factor;
    let half = computed.size().x * scale * 0.5;
    let centre = at.translation.x * scale;
    Some(Clear {
        left: (centre - half).round(),
        right: (across - centre - half).round(),
        lift: 0.0,
    })
}

/// What a phone's bar says of the fight in the place of "your turn", and
/// whether it reaches this seat: nothing while this seat is asked for more
/// than its priority.
pub(super) fn fight_in_the_bar(
    duel: &Duel,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
) -> Option<(String, bool)> {
    let asked = duel.is_my_turn_to_act()
        && duel
            .interaction
            .as_ref()
            .is_some_and(|i| !matches!(i.pending(), Pending::Priority { .. }));
    if asked || duel.ending().is_some() || duel.cast_menu.is_some() {
        return None;
    }
    crate::hud::rail::incoming_line(
        duel.reader(),
        duel.view.as_ref()?,
        duel.interaction.as_ref(),
        duel.told_statics(),
        texts,
        lang,
    )
}

/// Fills the drawer, or empties it.
///
/// Runs after [`super::sync_ledge`] so the shared shelf has its current controls.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // one retained-UI rebuild, like the shelf's
pub fn sync_drawer(
    mut commands: Commands,
    duel: Res<Duel>,
    (mut revision, mut kept): (ResMut<DrawerRevision>, ResMut<DrawerReading>),
    mut root: Query<(Entity, Option<&Children>, &mut Node), With<DrawerRoot>>,
    mut zooms: Query<(&mut DrawerZoom, &mut Node, Has<SheetPill>), Without<DrawerRoot>>,
    fonts: Res<UiFonts>,
    settings: Res<crate::settings::ClientSettings>,
    (texts, prefs): (Res<crate::cardtext::CardTexts>, Res<crate::prefs::Prefs>),
    (mut textures, assets): (Option<ResMut<CardTextures>>, Option<Res<AssetServer>>),
    mut cloth: Option<ResMut<crate::frontal::Cloth>>,
    mut materials: Option<ResMut<Assets<crate::frontal::FrontalMaterial>>>,
    (pills, windows, strips, middle): (
        Query<(), With<SheetPill>>,
        Query<&Window>,
        crate::hud::stack::StripQuery,
        BarsMiddle,
    ),
    (ui, safe): (
        Option<Res<UiScale>>,
        Option<Res<crate::hud::scale::SafeEdges>>,
    ),
    (syntax, input, hand): (
        Option<Res<DrawerSyntax>>,
        Option<Res<crate::shellkit::InputClass>>,
        crate::pad::InHand,
    ),
    (layout, beside): (
        Option<Res<LedgeLayout>>,
        Option<ResMut<crate::hud::lostbanner::DrawerBeside>>,
    ),
    mut retained: Local<(Option<u64>, place::Memory)>,
) {
    let Ok((root, standing, mut node)) = root.single_mut() else {
        kept::forget(&mut kept);
        return;
    };
    let replaying = duel.replay.is_some();
    // Keep the bottom anchor inside the hand drawer's ride band. The
    // finger-sized answer tray takes room inside this grid instead.
    let rise = layout.as_deref().map_or(0., |s| s.controls.rise());
    if node.padding.bottom != px(rise) {
        node.padding.bottom = px(rise);
    }
    let lang = Lang::of(&settings.lang);
    let (last_art, held) = &mut *retained;
    let input = input.as_deref().copied().unwrap_or_default();
    let mut next = kept::read(&mut kept, &duel, &texts, lang);
    let raw_syntax = syntax.is_some_and(|s| s.open);
    if let Some(naming) = next.naming.as_mut() {
        naming.syntax_open = raw_syntax && naming.panel.is_none();
    }
    if raw_syntax && next.naming.as_ref().is_none_or(|n| !n.syntax_open) {
        commands.insert_resource(DrawerSyntax { open: false });
    }
    if let Ok(w) = windows.single() {
        next.fit(
            w,
            ui.as_deref(),
            safe.as_deref().copied().unwrap_or_default(),
            input,
            &duel,
        );
        if let Some(room) = &mut next.room {
            *room = (*room - rise).max(64.);
        }
    }
    next.by_pad = hand.signs().is_some();
    next.bar = Controls::of(&duel, Some(&input), ui.as_deref()).phone;
    // The bar tells it: a line over the bar lay on the lands.
    if next.bar
        && !next.lines.is_empty()
        && let Some((said, _)) = fight_in_the_bar(&duel, lang, &texts)
    {
        next.lines.retain(|line| line.text != said);
    }
    if !next.controls.gestures && hand.signs().is_none() {
        next.fold_cap = prefs
            .keymap()
            .chords(baylee_client_core::prefs::Action::FoldDecision)
            .first()
            .map(baylee_client_core::prefs::Chord::display);
    }
    let folded = next.head.as_ref().is_some_and(|h| h.folded);
    let asked = if next.empty() {
        Asked::Nothing
    } else if folded {
        Asked::Pill
    } else {
        Asked::Sheet
    };
    // Everything hanging from the root, as what it is, decided from the
    // reading alone (`decisionfold::reconcile`): whatever ended the last
    // question — a press, a key, a target picked under the pill, the stack
    // resolving, a resync — what hung for it stands for this reading or goes.
    let mut kids: Vec<Entity> = standing.into_iter().flatten().copied().collect();
    // Clear of the players' strip at a ring, whose chips are seats to press
    // (`place`); a one-row drawer may stand beside it. It stands still while
    // it is open and while a panel leaves; where the reading changes how it
    // must stand, what hangs goes at once and it opens afresh there.
    let foot = drawer_foot(replaying) + rise;
    let ring = duel.view.as_ref().is_some_and(|v| v.seats.len() >= 3);
    let open = asked != Asked::Nothing;
    let asking = match (open, one_row(asked, &next)) {
        (false, _) => place::Asking::Nothing,
        (true, None) => place::Asking::Sheet,
        (true, Some(need)) => place::Asking::Row(need),
    };
    let in_the_bar = next.bar && asked == Asked::Pill;
    let clear = match windows.single() {
        Ok(w) if in_the_bar => {
            held.forget();
            // Until the bar is laid out anew it stands where it stood.
            between_the_answers(&middle, crate::hud::scale::space(w, ui.as_deref()).x).unwrap_or(
                match (node.left, node.right) {
                    (Val::Px(left), Val::Px(right)) => Clear {
                        left,
                        right,
                        lift: 0.0,
                    },
                    _ => Clear::default(),
                },
            )
        }
        Ok(w) if ring && (open || !kids.is_empty()) => {
            let window = crate::hud::scale::space(w, ui.as_deref());
            let stood = held.stood();
            let clear = held.place(window, super::players::laid_out(&strips), foot, asking);
            if open && !kids.is_empty() && !clear.stands_as(stood) {
                for kid in kids.drain(..) {
                    commands.entity(kid).try_despawn();
                }
            }
            clear
        }
        _ => {
            held.forget();
            Clear::default()
        }
    };
    // Standing one row beside the strip, it takes the room the lost
    // connection's banner stands in at a ring, which steps aside for it.
    if let Some(mut beside) = beside {
        beside.set_if_neq(crate::hud::lostbanner::DrawerBeside(
            clear.left > clear.right + 0.5,
        ));
    }
    // A phone's pill stands in the bar, where the question's words are.
    let bottom = px(if in_the_bar {
        compact::IN_THE_BAR - rise
    } else {
        drawer_foot(replaying) + clear.lift
    });
    if node.bottom != bottom {
        node.bottom = bottom;
    }
    if node.left != px(clear.left) || node.right != px(clear.right) {
        node.left = px(clear.left);
        node.right = px(clear.right);
    }
    if let Some(room) = &mut next.room {
        *room = (*room - clear.lift).max(64.);
    }
    let lifted = clear.lift > 0.0 || in_the_bar;
    for &kid in &kids {
        if let Ok((_, panel, pill)) = zooms.get_mut(kid) {
            lip(panel, lifted, pill);
        }
    }
    let hung: Vec<Hung> = kids
        .iter()
        .map(|&kid| {
            if pills.contains(kid) {
                Hung::Pill
            } else if zooms.get(kid).is_ok_and(|(z, _, _)| z.closing) {
                Hung::Leaving
            } else {
                Hung::Sheet
            }
        })
        .collect();
    let plan = reconcile(asked, &hung);
    let art = textures.as_deref().map(CardTextures::epoch);
    let art_changed = *last_art != art;
    *last_art = art;
    let pictures = textures.is_some()
        && assets.is_some()
        && next
            .faces
            .iter()
            .chain(&next.selected_targets)
            .any(|t| t.art.is_some());
    // The second half is the same guard the shelf carries and is here for the
    // same reason turned the other way up: a node spawned afresh with the
    // revision still describing the panel that used to hang off it. The tree
    // agrees with the reading when exactly what the reading asks stands.
    if *revision == next && plan.settled() {
        // Never replace a button under a held finger when a picture arrives.
        if pictures && art_changed {
            commands.run_system_cached(cards::load);
        }
        return;
    }
    let reset_scroll =
        revision.decision_id != next.decision_id || revision.room.is_some() != next.room.is_some();
    *revision = next;

    let mut kept = None;
    for (&kid, fate) in kids.iter().zip(&plan.fates) {
        match fate {
            Fate::Keep => {}
            // Kept and refilled. Only its contents changed — the drawer did
            // not open again, and a question that gained a line must not
            // make the whole thing pop a second time. A pill is rewritten
            // too: emptied and left, it was a bare blob over the table.
            Fate::Refill => {
                crate::hud::despawn_children_if_alive(&mut commands, kid);
                kept = Some(kid);
            }
            // The zoom removes the old sheet at the end of its movement.
            // Its shrinking controls stop taking clicks immediately.
            Fate::SendAway => {
                if let Ok((mut zoom, _, _)) = zooms.get_mut(kid) {
                    zoom.closing = true;
                    zoom.t = 1.0 - zoom.t;
                }
                commands
                    .entity(kid)
                    .insert_recursive::<Children>(Pickable::IGNORE);
            }
            // A pill has no way out to run, and a panel on its way out
            // cannot be caught and turned round: its `t` runs on the closing
            // span and against the closing curve, so it goes and a fresh one
            // opens in its place on the same frame.
            Fate::Despawn => {
                commands.entity(kid).try_despawn();
            }
        }
    }

    let picture = picture_of(&revision, &duel, textures.as_deref_mut(), assets.as_deref());
    match asked {
        Asked::Nothing => {}
        Asked::Pill => {
            if let Some(pill) = kept {
                compact::fill(&mut commands, &fonts, &revision, pill);
            } else {
                let pill = compact::spawn(&mut commands, &fonts, &revision, root);
                commands
                    .entity(pill)
                    .entry::<Node>()
                    .and_modify(move |node| lip(node, lifted, true));
            }
        }
        Asked::Sheet => {
            let panel = kept.unwrap_or_else(|| {
                let panel = spawn_panel(
                    &mut commands,
                    root,
                    cloth
                        .as_deref_mut()
                        .and_then(|cloth| cloth.drawer(materials.as_deref_mut())),
                );
                commands
                    .entity(panel)
                    .entry::<Node>()
                    .and_modify(move |node| lip(node, lifted, false));
                panel
            });
            let body = cards::bounded_body(&mut commands, panel, &revision, reset_scroll);
            fill_panel(
                &mut commands,
                &fonts,
                lang,
                (&revision, &duel),
                body,
                picture,
            );
            if pictures {
                commands.run_system_cached(cards::load);
            }
        }
    }
}

/// Writes the open sheet: its head, the lines, the stepper, the type
/// chooser's lists and the rows.
#[allow(clippy::too_many_lines)] // one retained panel in visual order
fn fill_panel(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    (revision, duel): (&DrawerRevision, &Duel),
    panel: Entity,
    picture: Option<Handle<Image>>,
) {
    let gestures = revision.gestures(commands, fonts, lang);
    if let Some(head) = revision.head.as_ref() {
        let written = sheet::spawn_choice_head(
            commands,
            fonts,
            head,
            picture,
            (MenuAction::FoldDecision, revision.fold_cap.as_deref()),
            None,
            (revision.controls, gestures),
        );
        crate::hud::add_child_if_alive(commands, panel, written);
    } else if let Some(gestures) = gestures {
        crate::hud::add_child_if_alive(commands, panel, gestures);
    }

    // A phone's type chooser has no line to spare: the box says it is
    // where the typing goes.
    let spare = !(revision.phone && revision.group.is_some());
    let alongside = revision.review.as_ref().is_some_and(|r| !r.combat());
    if let Some(review) = &revision.review {
        let content = if alongside {
            revision
                .number
                .map(|value| stepper(commands, fonts, value, revision.decision_id))
                .or_else(|| {
                    revision.lines.first().map(|line| {
                        sentence(
                            commands,
                            fonts,
                            &line.text,
                            revision.controls.size(line.size),
                            line.ink,
                        )
                    })
                })
        } else {
            None
        };
        let strip = review.spawn(commands, fonts, revision, content);
        crate::hud::add_child_if_alive(commands, panel, strip);
    }
    let used = usize::from(alongside && revision.number.is_none());
    for line in revision.lines.iter().skip(used).filter(|_| spare) {
        let written = sentence(
            commands,
            fonts,
            &line.text,
            revision.controls.size(line.size),
            line.ink,
        );
        // Centred as the panel's rows are, wrapped or not: a hint that ran
        // to two lines stood flush left under the centred ones (the block
        // list's, played 30.10.2026).
        commands.entity(written).insert((
            Node {
                max_width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            },
            TextLayout::justify(Justify::Center),
        ));
        crate::hud::add_child_if_alive(commands, panel, written);
    }

    if let Some(share) = &revision.damage {
        let body = damage::body(commands, fonts, lang, share, revision.decision_id);
        crate::hud::add_child_if_alive(commands, panel, body);
    } else if !alongside && let Some(value) = revision.number {
        let row = stepper(commands, fonts, value, revision.decision_id);
        crate::hud::add_child_if_alive(commands, panel, row);
    }

    if !revision.quick.is_empty() {
        let quick = quick_list(commands, fonts, lang, revision, spare);
        crate::hud::add_children_if_alive(commands, panel, &quick);
    }

    if let Some(typed) = revision.filter.clone() {
        let field = filter_field(commands, fonts, lang, &typed, revision.phone);
        if let Some(naming) = &revision.naming {
            let line = name_search(commands, fonts, lang, field, naming, revision.phone);
            crate::hud::add_child_if_alive(commands, panel, line);
        } else {
            crate::hud::add_child_if_alive(commands, panel, field);
        }
    }

    if let Some(group) = revision.group {
        let cells = letter_groups(
            commands,
            fonts,
            group,
            revision.filter.as_deref(),
            revision.phone,
        );
        crate::hud::add_child_if_alive(commands, panel, cells);
    }

    if !revision.seat_filters.is_empty() {
        let filters = chooser(
            commands,
            fonts,
            &revision.seat_filters,
            Some(baylee_client_core::targeting::filter_index(
                duel.target_filter,
            )),
            &[],
            &[],
            (revision.decision_id, revision.controls),
        );
        crate::hud::add_child_if_alive(commands, panel, filters);
    }
    if !revision.rows.is_empty() {
        let rows = chooser(
            commands,
            fonts,
            &revision.rows,
            revision.picked,
            &revision.previews,
            &revision.faces,
            (revision.decision_id, revision.controls),
        );
        if revision.group.is_some() {
            // The type chooser's full list is a letter's worth of types or
            // a filter's: a box of its own the wheel scrolls, so the sheet
            // stays on the window whatever the group holds.
            let scroller = commands
                .spawn((
                    crate::hud::scroll::Scrolls,
                    bevy::ui::ScrollPosition::default(),
                    Node {
                        width: percent(100),
                        // A phone's whole sheet fits in 390 px: its list
                        // keeps a row or two and scrolls the rest.
                        max_height: Val::Vh(if revision.phone { 15.0 } else { 28.0 }),
                        overflow: Overflow::scroll_y(),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                ))
                .id();
            commands.entity(scroller).add_child(rows);
            crate::hud::add_child_if_alive(commands, panel, scroller);
        } else {
            crate::hud::add_child_if_alive(commands, panel, rows);
        }
    }
    if !revision.selected_targets.is_empty() {
        let selected = selected_targets(
            commands,
            fonts,
            lang,
            &revision.selected_targets,
            revision.controls,
        );
        crate::hud::add_child_if_alive(commands, panel, selected);
    }
}

/// The type chooser's quick list under its caption; on a phone the caption
/// stands down for the room it takes.
fn quick_list(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    revision: &DrawerRevision,
    caption_shown: bool,
) -> [Entity; 2] {
    let caption = sentence(
        commands,
        fonts,
        Phrase::TypesInDeck.text(lang),
        HINT_PT,
        crate::shellkit::tokens::dusk::MUTED,
    );
    if !caption_shown {
        commands
            .entity(caption)
            .insert(Visibility::Hidden)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.display = Display::None;
            });
    }
    let quick = chooser(
        commands,
        fonts,
        &revision.quick,
        revision.picked,
        &[],
        &[],
        (revision.decision_id, revision.controls),
    );
    [caption, quick]
}

/// The source's picture for the sheet's head, when the view names a source
/// with one and the textures are there to draw it.
fn picture_of(
    revision: &DrawerRevision,
    duel: &Duel,
    textures: Option<&mut CardTextures>,
    assets: Option<&AssetServer>,
) -> Option<Handle<Image>> {
    let key = revision.head.as_ref()?.source?.art?;
    let statics = duel.display_statics()?;
    Some(textures?.get(key, statics, assets?))
}

/// The panel itself: the drawer's one child, and the thing that moves.
///
/// Spawned already small, the way the sheet is — a panel that appeared at
/// full size for the frame before [`zoom_the_drawer`] first ran would be a
/// flash, and the movement is supposed to be the whole of its arrival.
fn spawn_panel(
    commands: &mut Commands,
    root: Entity,
    cloth: Option<Handle<crate::frontal::FrontalMaterial>>,
) -> Entity {
    let panel = commands
        .spawn((
            DrawerZoom::default(),
            UiTransform {
                scale: Vec2::new(1.0, FOLDED_SCALE),
                translation: motion::from_bottom(FOLDED_SCALE),
                ..default()
            },
            Node {
                width: px(MAX_W),
                min_width: px(0),
                max_width: percent(96),
                grid_row: GridPlacement::start(1),
                grid_column: GridPlacement::start(1),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(ROW_GAP),
                padding: UiRect::axes(px(PAD_X), px(PAD_Y)),
                // Open at the bottom: the panel grows out of the shelf, and a
                // line across the join would say it is a thing standing on
                // the shelf rather than part of it.
                border: UiRect {
                    left: px(1),
                    right: px(1),
                    top: px(1),
                    bottom: px(0),
                },
                border_radius: BorderRadius {
                    top_left: px(BTN_R).into(),
                    top_right: px(BTN_R).into(),
                    bottom_left: px(0).into(),
                    bottom_right: px(0).into(),
                },
                ..default()
            },
            BackgroundColor(if cloth.is_some() {
                Color::NONE
            } else {
                palette::DOCK_GROUND
            }),
            BorderColor::all(palette::DOCK_EDGE),
            // Upward, onto the table. The shelf's own shadow falls the other
            // way, onto the cards, and the two together are what make the
            // pair read as one piece of furniture with a drawer out of it.
            palette::elevation_upward(),
        ))
        .id();
    if let Some(handle) = cloth {
        commands
            .entity(panel)
            .insert((MaterialNode(handle), crate::frontal::Hanging));
    }
    crate::hud::add_child_if_alive(commands, root, panel);
    panel
}

/// Opens and closes the drawer, and takes it off the tree at the end of a
/// close.
///
/// [`motion::from_bottom`] pins the bottom edge of both the panel and the
/// compact bar. They open and close on the same line above the shelf.
///
/// The despawn is here and not in [`sync_drawer`] for the reason the sheet's
/// is in `zoom_the_sheet`: a closing panel has outlived the question it was
/// about, and `sync_drawer` has already written the reading that says so.
pub fn zoom_the_drawer(
    mut commands: Commands,
    time: Res<Time>,
    prefs: Res<crate::prefs::Prefs>,
    mut panels: Query<(Entity, &mut DrawerZoom, &mut UiTransform)>,
) {
    let still = prefs.all().reduce_motion;
    for (panel, mut zoom, mut transform) in &mut panels {
        let span = if zoom.closing {
            motion::ZOOM_OUT
        } else {
            motion::ZOOM_IN
        };
        let next_t = motion::step(zoom.t, span, time.delta_secs(), still);
        if next_t.to_bits() != zoom.t.to_bits() {
            zoom.t = next_t;
        }
        if zoom.closing && next_t >= 1.0 {
            commands.entity(panel).try_despawn();
            continue;
        }
        let progress = if zoom.closing { 1.0 - next_t } else { next_t };
        let eased = progress * progress * (3.0 - 2.0 * progress);
        let scale = eased.mul_add(1.0 - FOLDED_SCALE, FOLDED_SCALE);
        let next_scale = Vec2::new(1.0, scale);
        let next_translation = motion::from_bottom(scale);
        if transform.scale != next_scale {
            transform.scale = next_scale;
        }
        if transform.translation != next_translation {
            transform.translation = next_translation;
        }
    }
}

fn choice_rows(
    duel: &Duel,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
    waiting: bool,
) -> Vec<crate::choices::ChoiceOption> {
    let mut rows = duel
        .interaction
        .as_ref()
        .filter(|_| !waiting)
        .map(baylee_client_core::Interaction::prompt)
        .filter(|prompt| !crate::hud::sheet::casts_beside_card(prompt))
        .and_then(|p| {
            crate::choices::options(
                &p,
                lang,
                duel.told_statics(),
                duel.chooser_search(),
                crate::choices::FaceNames {
                    view: duel.view.as_ref(),
                    texts: Some(texts),
                },
            )
        })
        .unwrap_or_default();
    let prompt = duel
        .interaction
        .as_ref()
        .map(baylee_client_core::Interaction::prompt);
    if let Some(Prompt::ChoosePlayer { options }) = prompt {
        for (row, player) in rows.iter_mut().zip(options) {
            if let Some(mark) = &mut row.glyph {
                mark.glyph = duel.figure(player);
            }
        }
    }
    rows
}

fn resolving_lines(
    duel: &Duel,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
    lines: &mut Vec<Line>,
) {
    if let (Some(i), Some(view)) = (duel.interaction.as_ref(), duel.view.as_ref())
        && matches!(i.prompt(), Prompt::TextReplacement { .. })
    {
        lines.extend(
            crate::choices::target_question(i, view, lang, texts, duel.told_statics())
                .into_iter()
                .map(|text| Line {
                    text,
                    size: LINE_PT,
                    ink: palette::DOCK_INK,
                }),
        );
    }
    {
        if let Some(Prompt::ChooseManaAbility { processed, .. }) = duel
            .interaction
            .as_ref()
            .map(baylee_client_core::Interaction::prompt)
        {
            lines.push(Line {
                text: Phrase::RequiredManaProgress.fill(lang, &[&processed.to_string()]),
                size: HINT_PT,
                ink: palette::DOCK_INK,
            });
        }
        // A controlled player's question says whose it is in its headline
        // ("For Mia: …", `shelf_headline`), so nothing here says it twice.
    }
}

/// What the drawer would draw right now.
///
/// Separate from the drawing for the reason every revision in this client is:
/// it is compared on every frame and the drawing is not done. It runs again
/// only when what it reads has changed ([`kept`]), so it reads the duel, the
/// texts and the language and nothing else.
#[allow(clippy::too_many_lines)] // every decision kind shares one revision calculation
fn reading(
    duel: &Duel,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
    cache: &mut ForecastCache,
) -> DrawerRevision {
    let over = duel.ending().is_some();
    if over || duel.recall.is_answering() {
        // A finished game asks nothing, and the panel that was open when the
        // last spell resolved must not be left standing over the end screen.
        // An answer the memory gives is said on the shelf, with its stop.
        return DrawerRevision::default();
    }
    let waiting = !duel.is_my_turn_to_act();
    // Whether the zone browser's dialog is holding this question. The drawer
    // then draws nothing about *how* to answer: the dialog's own rows are the
    // answer, and "click a card on the board" points at a board behind a veil
    // with nothing on it to click. It is also §5's flat rule — over a dialog
    // stands nothing but the dialog's own sheet.
    let elsewhere = duel.browser.answers_here(duel.interaction.as_ref());
    let head = sheet::head_of(duel, lang, texts);
    let review = duel
        .interaction
        .as_ref()
        .filter(|i| !waiting && !elsewhere && i.has_draft_undo());
    if head.as_ref().is_some_and(|h| h.folded) {
        // Folded: the pill, and the table to pick on. The question stands.
        return DrawerRevision {
            head,
            compact: duel.interaction.as_ref().map(compact::Summary::of),
            review: review
                .filter(|i| i.is_combat())
                .map(|i| review::Review::read(duel, i, lang, texts, cache)),
            ..DrawerRevision::default()
        };
    }
    if crate::hud::dungeonmap::answers_here(duel) {
        // The map is a sheet of its own and holds the whole answer.
        return DrawerRevision::default();
    }
    let mut lines = Vec::new();

    // A choice that is answered by clicking has to say so. The bar used to
    // draw "Discard 1 card(s)" and stop: no button, because nothing is
    // submittable until something is picked, and no hint, because none
    // existed. A player who did not already know to click their hand had no
    // way to find out.
    if let Some(hint) = duel
        .interaction
        .as_ref()
        .filter(|i| !waiting && !elsewhere && i.selected().next().is_none())
        .and_then(|i| pick_hint(&i.prompt()))
    {
        lines.push(Line {
            text: hint.text(lang).to_string(),
            size: HINT_PT,
            ink: palette::DOCK_INK,
        });
    }

    if let Some(i) = duel.interaction.as_ref().filter(|_| !waiting && !elsewhere)
        && let Pending::DiscardChoice { count, .. } = i.pending()
    {
        lines.push(Line {
            text: Phrase::BrowseTallyExact.fill(
                lang,
                &[&i.selected().count().to_string(), &count.to_string()],
            ),
            size: LINE_PT,
            ink: palette::DOCK_INK,
        });
    }

    if let Some((have, need)) = duel
        .interaction
        .as_ref()
        .filter(|_| !waiting && !elsewhere)
        .and_then(baylee_client_core::Interaction::power_tally)
    {
        lines.push(Line {
            text: Phrase::PowerTally.fill(lang, &[&have.to_string(), &need.to_string()]),
            size: LINE_PT,
            ink: palette::DOCK_INK,
        });
    }

    if !waiting && !elsewhere {
        resolving_lines(duel, lang, texts, &mut lines);
    }
    combat_lines(duel, lang, texts, waiting, &mut lines);

    prevention_line(duel, lang, texts, waiting, &mut lines);

    // The one choice with nothing on the table to click. The headline on the
    // shelf says the range; what was missing was the value itself and any way
    // at all to change it with a pointer.
    let number = duel
        .interaction
        .as_ref()
        .filter(|_| !waiting)
        .and_then(|i| i.edits_number().then(|| i.number()));
    let damage = (!waiting && !elsewhere)
        .then(|| damage::Share::read(duel, lang, texts))
        .flatten();

    // Drawn whether or not anything matches: a filter with no rows under it
    // is exactly when a player needs to see what they typed.
    let filter = duel
        .interaction
        .as_ref()
        .filter(|i| {
            !waiting
                && matches!(
                    i.prompt(),
                    Prompt::ChooseSubtype { .. } | Prompt::ChooseCardName { .. }
                )
        })
        .map(|_| duel.chooser_search().text.to_string());
    let naming = duel
        .interaction
        .as_ref()
        .filter(|_| !waiting)
        .and_then(|i| match i.prompt() {
            Prompt::ChooseCardName {
                types,
                excluded_types,
                excluded_supertypes,
            } => Some(Naming {
                panel: duel.naming.search.panel().cloned(),
                restriction: crate::choices::name_restriction(
                    types,
                    excluded_types,
                    excluded_supertypes,
                    lang,
                ),
                facts: duel.pool_facts.clone(),
                lists: duel.list_shelf.clone(),
                lacking: baylee_client_core::cardsearch::lacking(
                    &duel.naming.search.parsed(),
                    naming_surface(duel.pool_facts.as_deref(), duel.list_shelf.as_deref()),
                ),
                hint: crate::choices::naming_hint(i, lang),
                syntax_open: false,
            }),
            _ => None,
        });

    // **Neither cast chooser is drawn here.** Both stand on the parchment leaf
    // beside the card (`hud::sheet`), which is the owner's answer of
    // 14.09.2026: the chooser belongs to the card and not to the question, and
    // that sentence was already §5's reason for leaving the ability chooser
    // there. What is left in this drawer is everything with no card to stand
    // beside — a colour, a seat, a target, the stepper, the subtype filter and
    // combat's two lines.
    //
    // *Both*, and not only this client's own `CastMenu`: the engine asks
    // `Prompt::CastMode` itself whenever this client did not get there first,
    // and a drawer that dropped one and kept the other would draw one question
    // in two different places depending on how it had arrived.
    let mut rows = choice_rows(duel, lang, texts, waiting);
    let (quick, group) = type_reading(duel, lang, waiting, &mut rows);
    if !waiting && !elsewhere {
        target_reading(duel, lang, texts, head.is_some(), &mut lines, &mut rows);
        combat_reading(duel, lang, texts, &mut lines, &mut rows);
    }
    // The cursor of the one chooser this drawer still draws. `CastMenu::pick`
    // went with its rows to the sheet.
    let picked = duel.interaction.as_ref().and_then(crate::choices::picked);

    damage_paging(duel, lang, &mut rows);

    let review = review.map(|i| review::Review::read(duel, i, lang, texts, cache));
    let faces = rows
        .iter()
        .filter_map(|row| {
            let picture = row.picture.as_ref()?;
            let mut face = SelectedTarget::of(
                duel.view.as_ref()?,
                picture.object,
                picture.copies,
                texts,
                lang,
            )?;
            face.outcome.clone_from(&picture.outcome);
            face.endangered = picture.copies == 1
                && review
                    .as_ref()
                    .is_some_and(|r| r.endangered(picture.object));
            Some(face)
        })
        .collect();
    // The draft already identified every card. Resolving each remaining
    // control would rebuild the entire block matrix for every page arrow.
    let previews = if duel
        .interaction
        .as_ref()
        .is_some_and(|i| i.is_combat() || matches!(i.pending(), Pending::ChooseTargets { .. }))
    {
        Vec::new()
    } else {
        rows.iter()
            .filter_map(|row| {
                crate::choices::preview_object(duel, row.index).map(|id| (row.index, id))
            })
            .collect()
    };
    let seat_filters = if waiting || elsewhere {
        Vec::new()
    } else {
        target_filters(duel, lang)
    };
    let selected_targets = if waiting || elsewhere {
        Vec::new()
    } else {
        let chosen = selected_target_cards(duel, lang, texts);
        // A run marks its targets where they are offered. A second row of the
        // same cards would only lift the sheet over the table with each click.
        let marked = targets::trigger_asks(duel)
            && chosen.iter().all(|target| {
                rows.iter().any(|row| {
                    row.chosen
                        && row
                            .picture
                            .as_ref()
                            .is_some_and(|p| p.object == target.object)
                })
            });
        if marked { Vec::new() } else { chosen }
    };
    DrawerRevision {
        by_pad: false,
        decision_id: duel
            .interaction
            .as_ref()
            .and_then(baylee_client_core::Interaction::decision_id),
        lines,
        number,
        damage,
        review,
        filter,
        rows,
        seat_filters,
        previews,
        faces,
        room: None,
        selected_targets,
        picked,
        head,
        compact: None,
        fold_cap: None,
        quick,
        group,
        phone: false,
        bar: false,
        controls: Controls::default(),
        naming,
    }
}

/// The creature type is the one chooser with two lists: the deck's own
/// types first (returned), then every offered type by letter or by what is
/// typed (written over `rows`), and the letter group shown.
fn type_reading(
    duel: &Duel,
    lang: Lang,
    waiting: bool,
    rows: &mut Vec<crate::choices::ChoiceOption>,
) -> (Vec<crate::choices::ChoiceOption>, Option<usize>) {
    let Some(Prompt::ChooseSubtype { options }) = duel
        .interaction
        .as_ref()
        .filter(|_| !waiting)
        .map(baylee_client_core::Interaction::prompt)
    else {
        return (Vec::new(), None);
    };
    let deck = crate::choices::own_cards(duel);
    let (quick, full) = crate::choices::type_lists(
        &options,
        &duel.subtype_filter,
        duel.subtype_group,
        lang,
        &deck,
    );
    *rows = full;
    (quick, Some(duel.subtype_group))
}

/// Combat's two lines: where this seat is aiming, and what is coming back.
fn combat_lines(
    duel: &Duel,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
    waiting: bool,
    lines: &mut Vec<Line>,
) {
    let Some(view) = duel.view.as_ref() else {
        return;
    };
    // Combat is the one choice where clicking a creature is not enough: the
    // engine asks *which* defender (CR 508.1b), and a player who cannot see
    // the answer is guessing. This line says where the aim points and how many
    // declarations stand, and it is the same aim the keyboard cycles.
    if let Some(aim) = duel
        .interaction
        .as_ref()
        .filter(|i| i.is_combat() && !waiting)
        .and_then(|i| crate::hud::rail::combat_line(i, view, duel.told_statics(), texts, lang))
    {
        lines.push(Line {
            text: aim,
            size: LINE_PT,
            ink: palette::DOCK_INK,
        });
    }
    // The local estimate already includes every defender. The raw power
    // tally would disagree for e.g. double strike, trample or infect.
    if !waiting
        && duel
            .interaction
            .as_ref()
            .is_some_and(baylee_client_core::Interaction::is_combat)
    {
        return;
    }
    // Unlike the aim, this is not about a declaration this seat is making, so
    // it is not filtered on `waiting`: an attack aimed at you while the other
    // side is still choosing blockers is exactly the thing you need to be able
    // to read.
    if let Some((text, threatened)) = crate::hud::rail::incoming_line(
        duel.reader(),
        view,
        duel.interaction.as_ref(),
        duel.told_statics(),
        texts,
        lang,
    ) {
        lines.push(Line {
            text,
            size: LINE_PT,
            ink: if threatened {
                palette::DANGER
            } else {
                palette::DOCK_INK
            },
        });
    }
}

/// The number, with an arrow either side of it.
fn stepper(
    commands: &mut Commands,
    fonts: &UiFonts,
    value: u32,
    decision_id: Option<baylee_client_core::interaction::DecisionId>,
) -> Entity {
    let row = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(STEP_GAP),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let minus = arrow(commands, fonts, -1, "\u{2212}", decision_id);
    let shown = commands
        .spawn((
            Text::new(value.to_string()),
            tf(fonts, NUMBER_PT),
            TextColor(palette::DOCK_INK),
            Pickable::IGNORE,
        ))
        .id();
    let plus = arrow(commands, fonts, 1, "+", decision_id);
    commands.entity(row).add_children(&[minus, shown, plus]);
    row
}

/// One of the stepper's two arrows, in the shelf's own register.
///
/// It was brass on parchment, which is the slip's register and the wrong one
/// here: a button on this panel is a button on the shelf, and two registers
/// on one piece of furniture is what §3 is written to stop.
fn arrow(
    commands: &mut Commands,
    fonts: &UiFonts,
    delta: i32,
    glyph: &str,
    decision_id: Option<baylee_client_core::interaction::DecisionId>,
) -> Entity {
    let (fill, edge, ink) = PANEL_KEY;
    commands
        .spawn((
            PromptButton {
                decision_id,
                action: PromptAction::Step(delta),
            },
            Node {
                width: px(STEP),
                height: px(STEP),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(fill),
            BorderColor::all(edge),
            Feel::new(fill),
            children![(
                Text::new(glyph.to_string()),
                tf_bold(fonts, 17.0),
                TextColor(ink),
                // A label is a node, and a node under the pointer is what the
                // pointer is over.
                Pickable::IGNORE,
            )],
        ))
        .id()
}

/// The type chooser's letter groups: six cells, the one shown lit; dimmed
/// while a filter is typed, which is what the list shows then.
fn letter_groups(
    commands: &mut Commands,
    fonts: &UiFonts,
    group: usize,
    typed: Option<&str>,
    phone: bool,
) -> Entity {
    let filtering = typed.is_some_and(|t| !t.trim().is_empty());
    let row = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(4),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                max_width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (at, label) in baylee_client_core::typechooser::GROUP_LABELS
        .iter()
        .enumerate()
    {
        let on = at == group && !filtering;
        let (fill, edge, ink) = PANEL_KEY;
        let fill = if on {
            palette::CANDLE.with_alpha(PICKED_WASH)
        } else {
            fill
        };
        let cell = commands
            .spawn((
                MenuButton {
                    action: MenuAction::TypeGroup(u8::try_from(at).unwrap_or(0)),
                },
                Node {
                    min_width: px(44),
                    // A finger's 44 px on a phone (C3-4).
                    min_height: px(if phone { 44 } else { 26 }),
                    padding: UiRect::axes(px(8), px(3)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(1)),
                    border_radius: btn_radius(),
                    ..default()
                },
                BackgroundColor(fill),
                BorderColor::all(if on { palette::CANDLE } else { edge }),
                Feel::new(fill),
                children![(
                    Text::new(*label),
                    tf_bold(fonts, LABEL_PT),
                    TextColor(if filtering { ink.with_alpha(0.5) } else { ink }),
                    Pickable::IGNORE,
                )],
            ))
            .id();
        commands.entity(row).add_child(cell);
    }
    row
}

/// The name chooser's search: its box with the gear beside it, what the
/// question itself restricts (fixed: no filter can take it away), and the
/// filter builder the deck builder and the zone dialog open, while it is open.
/// What the name chooser's rows can be asked: they are pool rows, read
/// against whatever table and lists the lobby lent.
fn naming_surface<'a>(
    facts: Option<&'a baylee_client_core::cardquery::PoolFacts>,
    lists: Option<&'a baylee_client_core::cardquery::ListShelf>,
) -> baylee_client_core::cardquery::Surface<'a> {
    baylee_client_core::cardquery::Surface::POOL
        .with_pool_facts(facts)
        .with_lists(lists)
}

fn spawn_drawer_syntax_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    row_h: f32,
    open: bool,
    phone: bool,
) -> Entity {
    commands
        .spawn((
            DrawerSyntaxHelp,
            crate::ui_button::UiButton,
            Feel::new(palette::DOCK_GROUND),
            crate::hud::Hint(Phrase::BuildSyntaxTitle.text(lang).to_string()),
            Node {
                min_width: px(if phone { 44.0 } else { 32.0 }),
                min_height: px(row_h),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(palette::DOCK_GROUND),
            BorderColor::all(if open {
                palette::CANDLE
            } else {
                palette::DOCK_INK.with_alpha(0.3)
            }),
            children![(
                Text::new(glyph::QUESTION_CIRCLE.to_string()),
                icon_tf(fonts, SENTENCE_PT * 0.8),
                TextColor(if open {
                    palette::CANDLE
                } else {
                    palette::DOCK_INK
                }),
                Pickable::IGNORE,
            )],
        ))
        .observe(
            |mut click: On<bevy::picking::events::PointerClick>,
             mut commands: Commands,
             mut duel: ResMut<Duel>,
             syntax: Option<Res<DrawerSyntax>>| {
                click.propagate(false);
                let next = !syntax.is_some_and(|s| s.open);
                if next {
                    duel.naming.search.close_panel();
                }
                commands.insert_resource(DrawerSyntax { open: next });
            },
        )
        .id()
}

fn spawn_drawer_gear_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    row_h: f32,
    open: bool,
) -> Entity {
    commands
        .spawn((
            crate::ui_button::UiButton,
            Feel::new(palette::DOCK_GROUND),
            MenuButton {
                action: MenuAction::NameFilters,
            },
            Node {
                min_width: px(44),
                min_height: px(row_h),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(palette::DOCK_GROUND),
            BorderColor::all(if open {
                palette::CANDLE
            } else {
                palette::DOCK_INK.with_alpha(0.3)
            }),
            children![(
                Text::new(glyph::GEAR.to_string()),
                icon_tf(fonts, SENTENCE_PT * 0.8),
                TextColor(if open {
                    palette::CANDLE
                } else {
                    palette::DOCK_INK
                }),
                Pickable::IGNORE,
            )],
        ))
        .id()
}

#[allow(clippy::too_many_lines)]
fn name_search(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    field: Entity,
    naming: &Naming,
    phone: bool,
) -> Entity {
    let row_h = if phone { 44.0 } else { 28.0 };
    let column = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let line = commands
        .spawn((
            Node {
                column_gap: px(6),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let help = spawn_drawer_syntax_button(commands, fonts, lang, row_h, naming.syntax_open, phone);
    let gear = spawn_drawer_gear_button(commands, fonts, row_h, naming.panel.is_some());
    if let Some(panel) = &naming.panel
        && let Some(badge) = crate::filterui::gear_badge(
            commands,
            fonts,
            crate::filterui::active_count(panel),
            crate::filterui::Register::TRAY,
        )
    {
        commands.entity(gear).add_child(badge);
    }
    commands.entity(line).add_children(&[field, help, gear]);
    commands.entity(column).add_child(line);
    let hint = commands
        .spawn((
            NamingHint,
            Text::new(naming.hint.clone()),
            tf(fonts, HINT_PT),
            TextColor(palette::DOCK_INK.with_alpha(0.9)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(column).add_child(hint);
    if let Some(fixed) = &naming.restriction {
        let words = commands
            .spawn((
                Text::new(fixed.clone()),
                tf(fonts, HINT_PT),
                TextColor(palette::DOCK_INK.with_alpha(0.75)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(column).add_child(words);
    }
    // An empty list under a line of the query language reads as "no such
    // card", and here it is not: nothing could be asked.
    if let Some(lacking) = naming
        .lacking
        .filter(|_| naming.panel.is_none() && !naming.syntax_open)
    {
        let words = commands
            .spawn((
                Text::new(lacking.text(lang).to_string()),
                tf(fonts, HINT_PT),
                TextColor(palette::DOCK_INK.with_alpha(0.75)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(column).add_child(words);
    }
    let surface = naming_surface(naming.facts.as_deref(), naming.lists.as_deref());
    if let Some(panel) = &naming.panel {
        let veil = commands
            .spawn((
                crate::ui_button::UiButton,
                MenuButton {
                    action: MenuAction::NameFilters,
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(-4000.0),
                    right: px(-4000.0),
                    top: px(-4000.0),
                    bottom: px(-4000.0),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                GlobalZIndex(crate::shellkit::tokens::z::POPOVER - 1),
            ))
            .id();
        let built = crate::filterui::floating_popover(
            commands,
            fonts,
            panel,
            surface,
            None,
            lang,
            crate::filterui::Register::TRAY,
            0.0,
        );
        // The ledge drawer sits directly above the hand zone near the bottom of
        // the viewport, so anchor the floating popover upward above the search row.
        commands
            .entity(built)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.top = Val::Auto;
                node.bottom = px(row_h + 6.0);
                node.right = px(0.0);
            });
        commands.entity(line).add_children(&[veil, built]);
    } else if naming.syntax_open {
        let built = spawn_drawer_syntax(commands, fonts, lang, surface, phone);
        commands.entity(column).add_child(built);
    }
    column
}

fn spawn_drawer_syntax(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    surface: baylee_client_core::cardquery::Surface<'_>,
    phone: bool,
) -> Entity {
    let sheet = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(2.0),
                padding: UiRect::axes(px(10.0), px(8.0)),
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                max_height: px(if phone { 150.0 } else { 200.0 }),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            BackgroundColor(palette::DOCK_GROUND),
            BorderColor::all(palette::DOCK_INK.with_alpha(0.25)),
            crate::hud::scroll::Scrolls,
            bevy::ui::ScrollPosition::default(),
        ))
        .id();
    let title = commands
        .spawn((
            Text::new(Phrase::BuildSyntaxTitle.text(lang)),
            tf_bold(fonts, HINT_PT),
            TextColor(palette::DOCK_INK),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(sheet).add_child(title);
    for (example, meaning) in crate::hud::tray::syntax_for_surface(surface) {
        let row = commands
            .spawn((
                crate::ui_button::UiButton,
                Node {
                    width: percent(100),
                    min_height: px(if phone { 36.0 } else { 24.0 }),
                    align_items: AlignItems::Center,
                    column_gap: px(10.0),
                    padding: UiRect::axes(px(6.0), px(2.0)),
                    border_radius: btn_radius(),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(Color::NONE),
                Feel::tinting_to(Color::NONE, palette::CANDLE_WASH_LIT),
            ))
            .observe(
                move |mut click: On<bevy::picking::events::PointerClick>,
                      mut commands: Commands,
                      mut duel: ResMut<Duel>| {
                    click.propagate(false);
                    let current = duel.naming.search.field.text().to_owned();
                    let next = if current.is_empty() || current.ends_with(' ') {
                        format!("{current}{example}")
                    } else {
                        format!("{current} {example}")
                    };
                    let end = next.len();
                    duel.naming.search.field.set(&next, end, None);
                    commands.insert_resource(DrawerSyntax { open: false });
                },
            )
            .id();
        let code = commands
            .spawn((
                Text::new(example),
                tf_bold(fonts, HINT_PT),
                TextColor(palette::CANDLE),
                TextLayout::no_wrap(),
                Node {
                    width: px(140.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let what = commands
            .spawn((
                Text::new(meaning.text(lang)),
                tf(fonts, HINT_PT),
                TextColor(palette::DOCK_INK.with_alpha(0.75)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(row).add_children(&[code, what]);
        commands.entity(sheet).add_child(row);
    }
    sheet
}

/// The type-to-filter box, for the one choice whose list is too long to look
/// at.
fn filter_field(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    typed: &str,
    phone: bool,
) -> Entity {
    // A search box that looks like one (report 16: a player naming a card
    // for Pithing Needle saw "no text box to search"): a magnifier, the
    // words typed or, before any, what to type in the quieter ink, and the
    // caret. The keys reach it wherever the pointer is.
    let field = commands
        .spawn((
            crate::shellkit::pointer::Writable,
            Node {
                padding: UiRect::axes(px(BUTTON_PAD_X), px(5)),
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                align_items: AlignItems::Center,
                column_gap: px(8),
                min_width: px(FILTER_MIN_W),
                min_height: px(if phone { 44.0 } else { 28.0 }),
                ..default()
            },
            BackgroundColor(palette::DOCK_GROUND),
            BorderColor::all(palette::CANDLE.with_alpha(0.55)),
            Pickable::IGNORE,
        ))
        .id();
    let glass = commands
        .spawn((
            Text::new(glyph::MAGNIFIER.to_string()),
            icon_tf(fonts, SENTENCE_PT * 0.8),
            TextColor(palette::DOCK_INK.with_alpha(0.55)),
            Pickable::IGNORE,
        ))
        .id();
    let (words, ink) = if typed.is_empty() {
        (
            format!("_ {}", Phrase::FilterPlaceholder.text(lang)),
            palette::DOCK_INK.with_alpha(0.55),
        )
    } else {
        (format!("{typed}_"), palette::DOCK_INK)
    };
    let text = commands
        .spawn((
            Text::new(words),
            tf(fonts, SENTENCE_PT),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(field).add_children(&[glass, text]);
    field
}

/// The search box's least width: wide enough to read as a box to type in
/// before anything is typed.
const FILTER_MIN_W: f32 = 280.0;

/// The line that says how a choice is answered, when it is answered by
/// clicking something rather than by pressing a button.
///
/// `None` for every choice that draws its own answers, so a hint never appears
/// next to a row of buttons that already says what to do. A creature type is
/// the exception, because there the hint is not about where to click — it is
/// about the box, and a list cut to twelve of three hundred and fifty says
/// nothing about typing on its own.
const fn pick_hint(prompt: &Prompt) -> Option<Phrase> {
    match prompt {
        // The seat's own hand, which the engine does not enumerate because it
        // is already private — `Interaction::selectable` is empty for both.
        Prompt::Discard { .. } | Prompt::BottomCards { .. } => Some(Phrase::HintClickHand),
        Prompt::ChooseCards { .. } | Prompt::LegendRule => Some(Phrase::HintClickBoard),
        Prompt::ChooseSubtype { .. } | Prompt::ChooseCardName { .. } => {
            Some(Phrase::HintTypeToFilter)
        }
        _ => None,
    }
}

/// Identical permanents in the two heads' rows need their controllers' names.
fn combat_card_name(
    duel: &Duel,
    view: &baylee_view::PlayerView,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
    id: baylee_core::ids::ObjectId,
) -> String {
    let Some(card) = view.object(id) else {
        return Phrase::NounCards.fill_count(lang, 1, &[]);
    };
    let name = crate::face::name_in(card, view, texts, lang);
    if view.two_headed_giant() {
        format!("{} · {name}", target_seat_name(duel, lang, card.controller))
    } else {
        name
    }
}

pub(crate) fn target_seat_name(
    duel: &Duel,
    lang: Lang,
    seat: baylee_core::ids::PlayerId,
) -> String {
    use baylee_client_core::board::SeatRole;
    let role = duel
        .statics
        .as_ref()
        .and_then(|s| s.seats.iter().find(|s| s.player == seat))
        .map_or(SeatRole::Present, SeatRole::of);
    crate::hud::seatbar::called(lang, duel.reader(), duel.told_statics(), seat, role)
}

fn prevention_line(
    duel: &Duel,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
    waiting: bool,
    lines: &mut Vec<Line>,
) {
    if let Some(Prompt::AllocatePrevention { effect, .. }) = duel
        .interaction
        .as_ref()
        .filter(|_| !waiting)
        .map(baylee_client_core::Interaction::prompt)
    {
        lines.push(Line {
            text: crate::choices::damage_effect_label(
                &effect,
                &[],
                lang,
                duel.told_statics(),
                crate::choices::FaceNames {
                    view: duel.view.as_ref(),
                    texts: Some(texts),
                },
            ),
            size: HINT_PT,
            ink: palette::DOCK_INK,
        });
    }
}
fn damage_paging(duel: &Duel, lang: Lang, rows: &mut Vec<crate::choices::ChoiceOption>) {
    if duel.interaction.as_ref().is_some_and(|i| {
        matches!(
            i.decision_id(),
            Some(
                baylee_client_core::interaction::DecisionId::Damage(_)
                    | baylee_client_core::interaction::DecisionId::Source(_)
            )
        )
    }) {
        crate::choices::damage_page(rows, duel.target_page, lang);
    }
}

/// A chooser whose answers wrap onto several lines stays inside its panel.
///
/// The row wrapped without a width of its own, so the layout measured it as
/// one line and sized the panel to that; the panel grows up from the shelf,
/// so every line past the first hung out of its bottom, over the shelf's
/// answers ("Declare attack", "No"), which the last row hid (played
/// 30.10.2026: six attackers and one defender).
/// A window width in logical pixels as a float, for comparing with layout
/// sizes (a window is never wider than `f32` counts exactly).
#[allow(clippy::cast_precision_loss)]
#[cfg(test)]
#[test]
fn a_chooser_that_wraps_stays_inside_its_panel() {
    use crate::shellkit::header::testing::{bounds, layout_app};
    let (mut app, fonts) = layout_app();
    let mut commands = app.world_mut().commands();
    let window = commands
        .spawn(Node {
            width: px(1280),
            height: px(800),
            ..default()
        })
        .id();
    let root = commands.spawn(root_node()).id();
    commands.entity(window).add_child(root);
    let panel = spawn_panel(&mut commands, root, None);
    // Arrived: the zoom is a transform and moves no layout, but it would
    // scale the rectangles read below.
    commands.entity(panel).insert(UiTransform::default());
    let heading = |label: &str| crate::choices::ChoiceHeading {
        label: label.into(),
        icon: glyph::SEND,
    };
    let mut rows: Vec<_> = (0..9)
        .map(|i| {
            crate::choices::ChoiceOption::text(i, format!("Attack: Pearled Unicorn {i} → steady 1"))
        })
        .collect();
    rows[0].heading = Some(heading("Players"));
    rows[3].heading = Some(heading("Creatures"));
    let answers = chooser(
        &mut commands,
        &fonts,
        &rows,
        None,
        &[],
        &[],
        (None, Controls::default()),
    );
    commands.entity(panel).add_child(answers);
    app.world_mut().flush();
    app.update();
    app.update();
    let world = app.world_mut();
    let inside = bounds(world, panel);
    let mut buttons = world.query_filtered::<Entity, With<ChoiceButton>>();
    let buttons: Vec<Entity> = buttons.iter(world).collect();
    assert_eq!(buttons.len(), rows.len());
    let lines = buttons
        .iter()
        .map(|b| bounds(world, *b).min.y.round() as i32)
        .collect::<std::collections::BTreeSet<_>>();
    assert!(lines.len() >= 4, "the answers did not wrap: {lines:?}");
    for button in buttons {
        let drawn = bounds(world, button);
        assert!(
            drawn.max.y <= inside.max.y + 0.5 && drawn.min.y >= inside.min.y - 0.5,
            "an answer at {drawn:?} hangs out of its panel at {inside:?}"
        );
    }
}

/// The join of `place` and the nodes it moves: the drawer's own root, with
/// the room and lift `Clear` gives it written as `sync_drawer` writes them,
/// an open panel a declaration tall and the folded pill, laid out by bevy
/// against a players' strip as five seats leave it at 1280 and 1920. Neither
/// lies on the strip, the pill and the sheet stand above the shelf, and a
/// lifted panel's foot is closed.
#[cfg(test)]
#[test]
fn the_drawer_s_own_nodes_stand_clear_of_the_strip() {
    use crate::shellkit::header::testing::{bounds, layout_app};
    for (size, strip_right) in [
        (Vec2::new(1280.0, 720.0), 889.0),
        (Vec2::new(1280.0, 720.0), 712.0),
        (Vec2::new(1920.0, 1080.0), 889.0),
    ] {
        for row in [None, Some(0.0)] {
            let (mut app, _) = layout_app();
            let foot = drawer_foot(false);
            let chips = Rect::new(12.0, size.y - foot - 41.0, strip_right, size.y - foot);
            let clear = Clear::of(size, Some(chips), foot, row);
            let mut node = root_node();
            node.bottom = px(foot + clear.lift);
            node.left = px(clear.left);
            node.right = px(clear.right);
            let mut commands = app.world_mut().commands();
            let window = commands
                .spawn(Node {
                    width: px(size.x),
                    height: px(size.y),
                    ..default()
                })
                .id();
            let root = commands.spawn(node).id();
            commands.entity(window).add_child(root);
            let shown = if row.is_some() {
                commands
                    .spawn((
                        Node {
                            width: percent(86),
                            max_width: px(520),
                            height: px(31),
                            grid_row: GridPlacement::start(1),
                            grid_column: GridPlacement::start(1),
                            ..default()
                        },
                        ChildOf(root),
                    ))
                    .id()
            } else {
                let panel = spawn_panel(&mut commands, root, None);
                commands.entity(panel).insert(UiTransform::default());
                let tall = commands.spawn(Node {
                    height: px(360),
                    width: px(10),
                    ..default()
                });
                let tall = tall.id();
                commands.entity(panel).add_child(tall);
                commands
                    .entity(panel)
                    .entry::<Node>()
                    .and_modify(move |node| lip(node, clear.lift > 0.0, false));
                panel
            };
            app.world_mut().flush();
            app.update();
            app.update();
            let world = app.world_mut();
            let drawn = bounds(world, shown);
            let at = format!("{size}, strip to {strip_right}, row {row:?}: {clear:?} {drawn:?}");
            assert!(drawn.width() > 200.0, "{at}");
            assert!(drawn.intersect(chips).is_empty(), "{at}");
            assert!(
                drawn.max.y <= size.y - foot + 0.5,
                "{at}: below the shelf's lip"
            );
            assert!(drawn.max.x <= size.x && drawn.min.x >= 0.0, "{at}");
            if row.is_none() && clear.lift > 0.0 {
                let edge = world.get::<Node>(shown).expect("a panel").border.bottom;
                assert_eq!(edge, px(1), "{at}: a lifted panel's foot is closed");
            }
        }
    }
}

/// A chosen row is drawn taken as a picked one is, from its `chosen` alone.
#[cfg(test)]
#[test]
fn a_chosen_row_is_drawn_taken_like_a_picked_one() {
    let mut world = World::new();
    let rows = [
        crate::choices::ChoiceOption::text(0, "Aim: Bob".into()).chosen(true),
        crate::choices::ChoiceOption::text(1, "Aim: Carol".into()),
        crate::choices::ChoiceOption::text(2, "Aim: Dana".into()),
    ];
    let row = chooser(
        &mut world.commands(),
        &UiFonts::default(),
        &rows,
        Some(2),
        &[],
        &[],
        (None, Controls::default()),
    );
    world.flush();
    let edges: Vec<Color> = world
        .entity(row)
        .get::<Children>()
        .expect("the row has its buttons")
        .iter()
        .map(|button| {
            world
                .entity(button)
                .get::<BorderColor>()
                .expect("a button has an edge")
                .top
        })
        .collect();
    assert_eq!(
        edges,
        [palette::CANDLE, PANEL_KEY.1, palette::CANDLE],
        "chosen and picked are taken, the other row is not"
    );
}

#[cfg(test)]
mod targeting_tests;
