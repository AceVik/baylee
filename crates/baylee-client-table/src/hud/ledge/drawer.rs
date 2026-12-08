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
//! **It does not know its own width, and does not have to.** The centre it
//! stands on is the shelf's middle column, which `arrange` slides off the
//! window's centre when the outer columns need the room. A node the full
//! width of the window, centring its one child, with the slide paid out of
//! one side's padding puts the drawer over the question at any arrangement —
//! [`super::mid_padding`] is the same arithmetic the middle column itself
//! uses, so the two cannot drift.
//!
//! **It has a revision of its own.** [`super::sync_ledge`] despawns every
//! child of the shelf on each rebuild, and [`super::LedgeRevision`] sees none
//! of what this panel draws: the filter text, the picked row, the stepper's
//! value and the combat focus all change with no new snapshot behind them.
//! A drawer governed by the shelf's counter would be a panel that redraws
//! when nothing in it moved and stands still when everything in it did.

use super::*;

use baylee_client_core::Prompt;
use baylee_client_core::decisionfold::{Asked, Fate, Hung, reconcile};
use baylee_engine::choice::Pending;

mod attack;
mod block;
mod clear;
pub use clear::keep_the_asked_clear;
mod damage;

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

pub use sheet::{SheetPill, SheetSource, SheetTitle};
pub use sheet::{sheet_asked, sheet_up};

/// The widest, which is the slip's old ceiling: past this a line of prose
/// stops being one line and starts being a paragraph.
const MAX_W: f32 = 620.0;

/// Side padding.
const PAD_X: f32 = 16.0;

/// Top and bottom padding. Smaller than the sides because the bottom edge is
/// not really there — the panel runs into the shelf.
const PAD_Y: f32 = 10.0;

/// Between one row and the next.
const ROW_GAP: f32 = 7.0;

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

/// A chosen object repeated at the foot of the sheet with its own picture.
#[derive(Clone, PartialEq, Debug)]
struct SelectedTarget {
    object: ObjectId,
    name: String,
    art: Option<baylee_client_core::images::ImageKey>,
    art_ready: bool,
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
    /// Chosen objects repeated at the foot, including ones hidden by a filter
    /// or standing on another page.
    selected_targets: Vec<SelectedTarget>,
    /// Which row has already been taken.
    picked: Option<usize>,
    /// The slide that puts the panel over the question, in logical pixels of
    /// padding on one side.
    shift: f32,
    /// The sheet's head, and whether it is folded to its pill.
    head: Option<sheet::Head>,
    /// The creature-type chooser's quick list: the deck's most-played
    /// offered types, each with its count (item 8).
    quick: Vec<crate::choices::ChoiceOption>,
    /// The letter group the type chooser's full list shows, while it
    /// stands (`typechooser::GROUPS`).
    group: Option<usize>,
    /// Whether the window is a phone's, where a chooser's cells are 44-px
    /// targets.
    phone: bool,
    /// The fold control's key cap, which a player may rebind.
    fold_cap: Option<String>,
    /// What the name chooser draws beside its box, while a name is asked.
    naming: Option<Naming>,
    /// Right-edge horizontal clearance while the Stack panel stands open.
    stack_clear: i32,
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
    /// Whether there is anything at all to draw.
    fn empty(&self) -> bool {
        self.head.is_none()
            && self.lines.is_empty()
            && self.number.is_none()
            && self.damage.is_none()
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
        bottom: px(hand::HAND_ZONE_H - 1.0),
        left: px(0),
        right: px(0),
        flex_direction: FlexDirection::Row,
        justify_content: JustifyContent::Center,
        ..default()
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

/// Fills the drawer, or empties it.
///
/// Runs after [`super::sync_ledge`], because the centre it stands on is what
/// that system worked out.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // one retained-UI rebuild, like the shelf's
pub fn sync_drawer(
    mut commands: Commands,
    duel: Res<Duel>,
    mut revision: ResMut<DrawerRevision>,
    layout: Res<super::LedgeLayout>,
    root: Query<(Entity, Option<&Children>), With<DrawerRoot>>,
    mut node: Query<&mut Node, With<DrawerRoot>>,
    mut zooms: Query<&mut DrawerZoom>,
    fonts: Res<UiFonts>,
    settings: Res<crate::settings::ClientSettings>,
    (texts, prefs): (Res<crate::cardtext::CardTexts>, Res<crate::prefs::Prefs>),
    (mut textures, assets): (Option<ResMut<CardTextures>>, Option<Res<AssetServer>>),
    mut cloth: Option<ResMut<crate::frontal::Cloth>>,
    mut materials: Option<ResMut<Assets<crate::frontal::FrontalMaterial>>>,
    (pills, windows): (Query<(), With<SheetPill>>, Query<&Window>),
    (ui, syntax): (Option<Res<UiScale>>, Option<Res<DrawerSyntax>>),
) {
    let Ok((root, standing)) = root.single() else {
        return;
    };
    let lang = Lang::of(&settings.lang);
    let mut next = reading(&duel, lang, &texts, &layout);
    for target in &mut next.selected_targets {
        target.art_ready = target
            .art
            .is_some_and(|key| textures.as_ref().is_some_and(|t| t.has_arrived(key)));
    }
    let raw_syntax = syntax.is_some_and(|s| s.open);
    if let Some(naming) = next.naming.as_mut() {
        naming.syntax_open = raw_syntax && naming.panel.is_none();
    }
    if raw_syntax && next.naming.as_ref().is_none_or(|n| !n.syntax_open) {
        commands.insert_resource(DrawerSyntax { open: false });
    }
    let window_space = crate::hud::scale::window_space(&windows, ui.as_deref())
        .unwrap_or(Vec2::new(width_of(layout.window_w).max(1280.0), 720.0));
    let stack_clear = crate::hud::stack::stack_clearance(&duel, window_space);
    next.stack_clear = stack_clear.round() as i32;
    next.phone = windows.single().is_ok_and(|w| {
        baylee_client_core::tableview::TableFrame::of(
            crate::hud::scale::desktop_space(w, ui.as_deref()).x,
            crate::hud::scale::desktop_space(w, ui.as_deref()).y,
        ) == baylee_client_core::tableview::TableFrame::Phone
    });
    next.fold_cap = prefs
        .keymap()
        .chords(baylee_client_core::prefs::Action::FoldDecision)
        .first()
        .map(baylee_client_core::prefs::Chord::display);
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
    let kids: Vec<Entity> = standing.into_iter().flatten().copied().collect();
    let hung: Vec<Hung> = kids
        .iter()
        .map(|&kid| {
            if pills.contains(kid) {
                Hung::Pill
            } else if zooms.get(kid).is_ok_and(|z| z.closing) {
                Hung::Leaving
            } else {
                Hung::Sheet
            }
        })
        .collect();
    let plan = reconcile(asked, &hung);
    // The second half is the same guard the shelf carries and is here for the
    // same reason turned the other way up: a node spawned afresh with the
    // revision still describing the panel that used to hang off it. The tree
    // agrees with the reading when exactly what the reading asks stands.
    if *revision == next && plan.settled() {
        return;
    }
    *revision = next;

    if let Ok(mut node) = node.single_mut() {
        // Folded, the pill stands at the window's right edge; open, the
        // sheet over the question.
        let (padding, justify) = if folded {
            (UiRect::right(px(EDGE)), JustifyContent::FlexEnd)
        } else {
            let mut pad = super::mid_padding(layout.mid_x, layout.window_w);
            if stack_clear > 0.0
                && width_of(layout.window_w) > stack_clear + EDGE + 240.0
                && layout.mid_x + MAX_W * 0.5 > width_of(layout.window_w) - stack_clear
            {
                pad = UiRect {
                    left: px(EDGE),
                    right: px(stack_clear),
                    top: Val::ZERO,
                    bottom: Val::ZERO,
                };
            }
            (pad, JustifyContent::Center)
        };
        if node.padding != padding || node.justify_content != justify {
            node.padding = padding;
            node.justify_content = justify;
        }
    }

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
            // Sent away rather than despawned. `zoom_the_drawer` is what
            // takes it off the tree, at the end of the movement — and until
            // then its rows are still pickable, which is safe because
            // `input::pick_choice` re-resolves every click against the
            // *current* interaction and answers nothing when there is none.
            Fate::SendAway => {
                if let Ok(mut zoom) = zooms.get_mut(kid) {
                    zoom.closing = true;
                    zoom.t = 0.0;
                }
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
    let selected_pictures: Vec<Option<Handle<Image>>> = revision
        .selected_targets
        .iter()
        .map(|target| {
            let key = target.art?;
            let statics = duel.display_statics()?;
            let handle = textures
                .as_deref_mut()?
                .get(key, statics, assets.as_deref()?);
            target.art_ready.then_some(handle)
        })
        .collect();
    match asked {
        Asked::Nothing => {}
        Asked::Pill => match kept {
            Some(pill) => refill_the_pill(&mut commands, &fonts, &revision, picture, pill),
            None => hang_the_pill(&mut commands, &fonts, &revision, picture, root),
        },
        Asked::Sheet => {
            let panel = kept.unwrap_or_else(|| {
                spawn_panel(
                    &mut commands,
                    root,
                    cloth
                        .as_deref_mut()
                        .and_then(|cloth| cloth.drawer(materials.as_deref_mut())),
                )
            });
            fill_panel(
                &mut commands,
                &fonts,
                lang,
                (&revision, &duel),
                panel,
                picture,
                &selected_pictures,
            );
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
    selected_pictures: &[Option<Handle<Image>>],
) {
    if let Some(head) = revision.head.as_ref() {
        let written = sheet::spawn_head(
            commands,
            fonts,
            head,
            picture,
            (MenuAction::FoldDecision, revision.fold_cap.as_deref()),
            None,
        );
        crate::hud::add_child_if_alive(commands, panel, written);
    }

    // A phone's type chooser has no line to spare: the box says it is
    // where the typing goes.
    let spare = !(revision.phone && revision.group.is_some());
    for line in revision.lines.iter().filter(|_| spare) {
        let written = sentence(commands, fonts, &line.text, line.size, line.ink);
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
    } else if let Some(value) = revision.number {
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
            (None, revision.phone),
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
            (revision.decision_id, revision.phone),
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
            selected_pictures,
        );
        crate::hud::add_child_if_alive(commands, panel, selected);
    }
}

/// Chosen objects stay visible even when their choice row is on another page.
#[allow(clippy::too_many_lines)] // one selected-object strip in visual order
fn selected_targets(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    targets: &[SelectedTarget],
    pictures: &[Option<Handle<Image>>],
) -> Entity {
    let root = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(4),
                padding: UiRect::top(px(5)),
                border: UiRect::top(px(1)),
                ..default()
            },
            BorderColor::all(palette::DIALOG_LINE),
            Pickable::IGNORE,
        ))
        .id();
    let caption_text = Phrase::TargetingSelected
        .fill(lang, &[""])
        .trim_end()
        .to_string();
    let caption = sentence(commands, fonts, &caption_text, HINT_PT, palette::DOCK_INK);
    let row = commands
        .spawn((
            Node {
                max_width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: px(8),
                row_gap: px(6),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (target, picture) in targets.iter().zip(pictures) {
        let tile = commands
            .spawn((
                ChoicePreview {
                    object: target.object,
                },
                Node {
                    width: px(72),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(3),
                    padding: UiRect::all(px(3)),
                    border: UiRect::all(px(2)),
                    border_radius: btn_radius(),
                    ..default()
                },
                BackgroundColor(palette::CANDLE.with_alpha(PICKED_WASH)),
                BorderColor::all(palette::CANDLE),
            ))
            .id();
        let slot = commands
            .spawn((
                Node {
                    width: px(46),
                    height: px(46.0 * 88.0 / 63.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(3)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(if picture.is_some() {
                    palette::DOCK_GROUND
                } else {
                    crate::face::table_color(target.colors)
                }),
                BorderColor::all(if picture.is_some() {
                    Color::NONE
                } else {
                    palette::DIALOG_LINE
                }),
                Pickable::IGNORE,
            ))
            .id();
        if let Some(image) = picture {
            let art = commands
                .spawn((
                    ImageNode::new(image.clone()),
                    Node {
                        width: percent(100),
                        height: percent(100),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(slot).add_child(art);
        } else {
            // Fallback mini card-face when a token has no printed artwork or
            // its texture is still downloading (report 01a230fd).
            let badge = if let Some((p, t)) = target.pt {
                commands
                    .spawn((
                        Text::new(format!("{p}/{t}")),
                        tf_bold(fonts, 12.0),
                        TextColor(palette::DOCK_INK),
                        Pickable::IGNORE,
                    ))
                    .id()
            } else {
                commands
                    .spawn((
                        Text::new(glyph::DIAMOND.to_string()),
                        icon_tf(fonts, 15.0),
                        TextColor(palette::CANDLE),
                        Pickable::IGNORE,
                    ))
                    .id()
            };
            commands.entity(slot).add_child(badge);
        }
        let name = commands
            .spawn((
                Text::new(target.name.clone()),
                tf_bold(fonts, 10.5),
                TextColor(palette::DOCK_INK),
                Node {
                    height: px(26),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(tile).add_children(&[slot, name]);
        commands.entity(row).add_child(tile);
    }
    commands.entity(root).add_children(&[caption, row]);
    root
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
        crate::shellkit::tokens::MUTED,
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
        (revision.decision_id, revision.phone),
    );
    [caption, quick]
}

/// Hangs the folded sheet's pill from the drawer's root, arriving as the
/// panel does.
fn hang_the_pill(
    commands: &mut Commands,
    fonts: &UiFonts,
    revision: &DrawerRevision,
    picture: Option<Handle<Image>>,
    root: Entity,
) {
    let Some(head) = revision.head.as_ref() else {
        return;
    };
    let pill = sheet::spawn_pill(
        commands,
        fonts,
        head,
        picture,
        (MenuAction::FoldDecision, revision.fold_cap.as_deref()),
        UiRect::bottom(px(crate::hud::STRIPS_H + 4.0)),
    );
    commands.entity(pill).insert((
        DrawerZoom::default(),
        UiTransform {
            scale: Vec2::splat(motion::ZOOM_FROM),
            translation: motion::from_bottom(motion::ZOOM_FROM),
            ..default()
        },
    ));
    crate::hud::add_child_if_alive(commands, root, pill);
}

/// Rewrites a standing pill (its children already gone) for a reading that
/// changed while it stood folded: the same pill, no second arrival.
fn refill_the_pill(
    commands: &mut Commands,
    fonts: &UiFonts,
    revision: &DrawerRevision,
    picture: Option<Handle<Image>>,
    pill: Entity,
) {
    let Some(head) = revision.head.as_ref() else {
        return;
    };
    sheet::fill_pill(
        commands,
        fonts,
        head,
        picture,
        revision.fold_cap.as_deref(),
        pill,
    );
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
                scale: Vec2::splat(motion::ZOOM_FROM),
                translation: motion::from_bottom(motion::ZOOM_FROM),
                ..default()
            },
            Node {
                width: px(MAX_W),
                min_width: px(0),
                max_width: percent(96),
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
/// The one movement §7 gives the shelf, and the only one on it that
/// overshoots: the drawer *appears* (like a sheet) where the answers on the
/// shelf merely *change* (like a sentence). What makes it a drawer and not a
/// second sheet is the origin — [`motion::from_bottom`] pins the bottom edge,
/// so it grows out of the lip instead of swelling around its own middle.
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
        let scale = if zoom.closing {
            motion::shutting(next_t)
        } else {
            motion::opening(next_t)
        };
        let next_scale = Vec2::splat(scale);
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
    duel.interaction
        .as_ref()
        .filter(|_| !waiting)
        .map(baylee_client_core::Interaction::prompt)
        .filter(|prompt| !crate::hud::sheet::casts_beside_card(prompt))
        .and_then(|p| {
            crate::choices::options(
                &p,
                lang,
                duel.display_statics(),
                duel.chooser_search(),
                crate::choices::FaceNames {
                    view: duel.view.as_ref(),
                    texts: Some(texts),
                },
            )
        })
        .unwrap_or_default()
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
            crate::choices::target_question(i, view, lang, texts, duel.display_statics())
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
/// it is run on every frame and the drawing is not, so what it costs is what
/// the comparison costs.
#[allow(clippy::too_many_lines)] // every decision kind shares one revision calculation
fn reading(
    duel: &Duel,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
    layout: &super::LedgeLayout,
) -> DrawerRevision {
    let shift = super::mid_shift(layout.mid_x, layout.window_w);
    let over = duel.ending().is_some();
    if over {
        // A finished game asks nothing, and the panel that was open when the
        // last spell resolved must not be left standing over the end screen.
        return DrawerRevision {
            shift,
            ..DrawerRevision::default()
        };
    }
    let waiting = !duel.is_my_turn_to_act();
    // Whether the zone browser's dialog is holding this question. The drawer
    // then draws nothing about *how* to answer: the dialog's own rows are the
    // answer, and "click a card on the board" points at a board behind a veil
    // with nothing on it to click. It is also §5's flat rule — over a dialog
    // stands nothing but the dialog's own sheet.
    let elsewhere = duel.browser.answers_here(duel.interaction.as_ref());
    let head = sheet::head_of(duel, lang, texts);
    if head.as_ref().is_some_and(|h| h.folded) {
        // Folded: the pill, and the table to pick on. The question stands.
        return DrawerRevision {
            shift,
            head,
            ..DrawerRevision::default()
        };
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

    let previews = rows
        .iter()
        .filter_map(|row| crate::choices::preview_object(duel, row.index).map(|id| (row.index, id)))
        .collect();
    let seat_filters = if waiting || elsewhere {
        Vec::new()
    } else {
        target_filters(duel, lang)
    };
    let selected_targets = if waiting || elsewhere {
        Vec::new()
    } else {
        selected_target_cards(duel, lang, texts)
    };
    DrawerRevision {
        decision_id: duel
            .interaction
            .as_ref()
            .and_then(baylee_client_core::Interaction::decision_id),
        lines,
        number,
        damage,
        filter,
        rows,
        seat_filters,
        previews,
        selected_targets,
        picked,
        shift,
        head,
        fold_cap: None,
        quick,
        group,
        phone: false,
        naming,
        stack_clear: 0,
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
        .and_then(|i| crate::hud::rail::combat_line(i, view, duel.display_statics(), texts, lang))
    {
        lines.push(Line {
            text: aim,
            size: LINE_PT,
            ink: palette::DOCK_INK,
        });
    }
    // Unlike the aim, this is not about a declaration this seat is making, so
    // it is not filtered on `waiting`: an attack aimed at you while the other
    // side is still choosing blockers is exactly the thing you need to be able
    // to read.
    if let Some((text, threatened)) = crate::hud::rail::incoming_line(
        duel.reader(),
        view,
        duel.interaction.as_ref(),
        duel.display_statics(),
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

/// The indexed chooser: a colour, a seat, a card, a way to cast.
///
/// Its own row and not one of the shelf's answers, because these are neither
/// "OK" nor things to do while holding priority — they are *the* answer, and
/// picking one sends it. Until this existed a tapped dual land drew "Choose a
/// colour" with nothing under it and the game stopped there.
#[allow(clippy::too_many_lines)] // the indexed chooser's complete row composition
fn chooser(
    commands: &mut Commands,
    fonts: &UiFonts,
    rows: &[crate::choices::ChoiceOption],
    picked: Option<usize>,
    previews: &[(usize, ObjectId)],
    (decision_id, phone): (Option<baylee_client_core::interaction::DecisionId>, bool),
) -> Entity {
    let row = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(baylee_client_core::ledge::BUTTON_GAP),
                row_gap: px(ROW_GAP),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                // The panel's whole width, not only at most: without a width
                // of its own the wrap was measured as one line and the panel
                // sized to that, and the lines past it hung out of the
                // panel's foot over the shelf's answers
                // (`a_chooser_that_wraps_stays_inside_its_panel`).
                width: percent(100),
                max_width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for option in rows {
        if let Some(heading) = &option.heading {
            let caption = commands
                .spawn((
                    Node {
                        width: percent(100),
                        min_height: px(22),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        column_gap: px(6),
                        padding: UiRect::horizontal(px(6)),
                        border: UiRect::bottom(px(1)),
                        ..default()
                    },
                    BorderColor::all(palette::DIALOG_LINE),
                    Pickable::IGNORE,
                ))
                .id();
            let icon = commands
                .spawn((
                    Text::new(heading.icon.to_string()),
                    icon_tf(fonts, 12.0),
                    TextColor(palette::CANDLE),
                    Pickable::IGNORE,
                ))
                .id();
            let label = commands
                .spawn((
                    Text::new(heading.label.clone()),
                    tf_bold(fonts, HINT_PT),
                    TextColor(palette::DOCK_INK),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(caption).add_children(&[icon, label]);
            commands.entity(row).add_child(caption);
        }
        let on = option.chosen || picked == Some(option.index);
        let (fill, edge, ink) = PANEL_KEY;
        // Taken, rather than louder: a picked row is still one answer among
        // several, so it is washed with the candle instead of being drawn as
        // one. `Weight::Candle` here would put two default answers on one
        // piece of furniture — the row and the shelf's own OK.
        let fill = if on {
            palette::CANDLE.with_alpha(PICKED_WASH)
        } else if option.assigned {
            palette::CANDLE.with_alpha(PICKED_WASH * 0.75)
        } else {
            fill
        };
        let edge = if on {
            palette::CANDLE
        } else if option.assigned {
            palette::CANDLE.with_alpha(0.65)
        } else {
            edge
        };
        let button = commands
            .spawn((
                ChoiceButton {
                    decision_id,
                    index: option.index,
                },
                Node {
                    padding: UiRect::axes(px(BUTTON_PAD_X), px(5)),
                    // A finger's 44 px on a phone.
                    min_height: if phone { px(44) } else { Val::Auto },
                    border: UiRect::all(px(1)),
                    border_radius: btn_radius(),
                    column_gap: px(ROW_INNER_GAP),
                    align_items: AlignItems::Center,
                    // An answer stays on its own panel. The cap is the
                    // drawer's content box and the floor is zero, and both are
                    // needed: without the floor a flex item's automatic
                    // minimum size is its content, so it refuses to shrink and
                    // the cap only moves the overflow; without the cap nothing
                    // bounds a row whose parent is itself sized to fit.
                    //
                    // `Wrap` is about the row's own parts and not about the
                    // sentence: an answer carrying cost marks as well as words
                    // drops the marks onto a second line instead of squeezing
                    // the words into a column beside them. Nothing in the pool
                    // prints both today, so it says what happens when one does.
                    max_width: percent(100),
                    min_width: px(0),
                    flex_wrap: FlexWrap::Wrap,
                    ..default()
                },
                BackgroundColor(fill),
                BorderColor::all(edge),
                Feel::new(fill),
            ))
            .id();
        // A row naming a card opens its preview on hover, as a card named in
        // the log does.
        if option.card.is_some() {
            commands.entity(button).insert(crate::hud::LogLink {
                card: option.card,
                token: None,
            });
        }
        if let Some((_, object)) = previews.iter().find(|(index, _)| *index == option.index) {
            commands
                .entity(button)
                .insert(ChoicePreview { object: *object });
        }
        if option.assigned {
            let check = commands
                .spawn((
                    Text::new(glyph::CHECK.to_string()),
                    icon_tf(fonts, 11.0),
                    TextColor(palette::CANDLE),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(button).add_child(check);
        }
        if let Some(pip) = option.pip {
            let mark = crate::manaui::spawn_pip(commands, fonts, pip, PIP_PT);
            commands.entity(button).add_child(mark);
        }
        if !option.label.is_empty() {
            // Rich, not plain: a label carries printed symbols in braces and
            // drawing them as letters is what made "Tap for WUBRG" a sentence
            // nobody could read.
            let text = crate::manaui::spawn_rich(commands, fonts, &option.label, LABEL_PT, ink);
            commands.entity(button).add_child(text);
        }
        if let Some(cost) = option.cost {
            for pip in baylee_client_core::manapip::cost(&cost) {
                let mark = crate::manaui::spawn_pip(commands, fonts, pip, COST_PT);
                commands.entity(button).add_child(mark);
            }
        }
        commands.entity(row).add_child(button);
    }
    row
}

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

fn target_seat_name(duel: &Duel, lang: Lang, seat: baylee_core::ids::PlayerId) -> String {
    use baylee_client_core::board::SeatRole;
    let role = duel
        .statics
        .as_ref()
        .and_then(|s| s.seats.iter().find(|s| s.player == seat))
        .map_or(SeatRole::Present, SeatRole::of);
    let called =
        crate::hud::seatbar::called(lang, duel.reader(), duel.display_statics(), seat, role);
    if duel.ai_badge(seat).is_some() {
        baylee_client_core::aiplayers::display_name(&called).to_owned()
    } else {
        called
    }
}

/// Whether a target list is long enough to page, or filtered already: the
/// lists that stand under the seats' filter.
fn filterable(duel: &Duel, pending: &Pending) -> bool {
    baylee_client_core::targeting::options(pending).len() > baylee_client_core::targeting::PAGE_SIZE
        || duel.target_filter.is_some()
}

/// Seat filters change only the visible list, preserving all chosen targets.
fn target_filters(duel: &Duel, lang: Lang) -> Vec<crate::choices::ChoiceOption> {
    use baylee_client_core::targeting;
    let Some((i, view)) = duel.interaction.as_ref().zip(duel.view.as_ref()) else {
        return Vec::new();
    };
    if !matches!(i.pending(), Pending::ChooseTargets { .. }) || !filterable(duel, i.pending()) {
        return Vec::new();
    }
    // The seat the list is filtered to is drawn chosen, "All seats" when
    // none is: nothing said which one was in force.
    let row = |player, label| {
        crate::choices::ChoiceOption::text(targeting::filter_index(player), label)
            .chosen(duel.target_filter == player)
    };
    // Under a caption of their own: the seats' chips looked like the seat
    // rows of the list under them, and read as the list said twice.
    let mut rows = vec![
        row(None, Phrase::TargetingAllSeats.text(lang).to_string()).headed(
            crate::choices::ChoiceHeading {
                label: Phrase::TargetingShowFrom.text(lang).into(),
                icon: glyph::MAGNIFIER,
            },
        ),
    ];
    for seat in &view.seats {
        if !targeting::filtered(i.pending(), view, Some(seat.player)).is_empty() {
            rows.push(row(
                Some(seat.player),
                target_seat_name(duel, lang, seat.player),
            ));
        }
    }
    rows
}

/// Every selected object, not only those on the visible target page.
fn selected_target_cards(
    duel: &Duel,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
) -> Vec<SelectedTarget> {
    use baylee_client_core::images::ArtSize;
    let Some((i, view)) = duel.interaction.as_ref().zip(duel.view.as_ref()) else {
        return Vec::new();
    };
    if !matches!(i.pending(), Pending::ChooseTargets { .. }) {
        return Vec::new();
    }
    i.selected()
        .filter_map(|id| {
            let object = view.object(id)?;
            Some(SelectedTarget {
                object: id,
                name: crate::face::name_in(object, view, texts, lang),
                art: baylee_client_core::board::art_in(
                    object,
                    ArtSize::Small,
                    crate::cardart::registry(),
                    view,
                ),
                art_ready: false,
                colors: object.colors,
                pt: object.power.zip(object.toughness),
            })
        })
        .collect()
}

/// One target's row in the target list: a seat's name, or a card's name and
/// its controller's. Where `among` (every option's plain label) holds the
/// same words twice, the card says what tells it apart on the table: a 3/2
/// attacking beside an untapped 1/1 both read "Optimistic Scavenger — You"
/// (QA 06.12.2026, #21).
fn target_label(
    duel: &Duel,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
    target: baylee_client_core::targeting::Target,
    among: Option<&[String]>,
) -> String {
    use baylee_client_core::targeting::Target;
    let Some(view) = duel.view.as_ref() else {
        return String::new();
    };
    let id = match target {
        Target::Player(p) => return target_seat_name(duel, lang, p),
        Target::Object(id) => id,
    };
    let Some(o) = view.object(id) else {
        return format!("#{id:?}");
    };
    let name = crate::face::name_in(o, view, texts, lang);
    let seat = target_seat_name(duel, lang, o.controller);
    let plain = format!("{name} — {seat}");
    let twins = among.is_some_and(|all| all.iter().filter(|p| **p == plain).count() > 1);
    match twins.then(|| twin_details(o, view, lang)).flatten() {
        Some(details) => format!("{name} ({details}) — {seat}"),
        None => plain,
    }
}

/// What tells a target apart from another that reads the same: its power
/// and toughness, and whether it is attacking, blocking or tapped, as the
/// table shows them. `None` when it shows none of these.
fn twin_details(
    object: &baylee_view::PublicObject,
    view: &baylee_view::PlayerView,
    lang: Lang,
) -> Option<String> {
    let mut parts = Vec::new();
    if let (Some(power), Some(toughness)) = (object.power, object.toughness) {
        parts.push(format!("{power}/{toughness}"));
    }
    if view
        .combat
        .attackers
        .iter()
        .any(|a| a.creature == object.id)
    {
        parts.push(Phrase::TargetAttacking.text(lang).to_string());
    } else if view.combat.blockers.iter().any(|b| b.blocker == object.id) {
        parts.push(Phrase::TargetBlocking.text(lang).to_string());
    }
    if object.status.is_tapped() {
        parts.push(Phrase::TargetTapped.text(lang).to_string());
    }
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// Source, exact sentence, selected identities and every legal option.
#[allow(clippy::too_many_lines)] // one reading in visual order
fn target_reading(
    duel: &Duel,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
    headed: bool,
    lines: &mut Vec<Line>,
    rows: &mut Vec<crate::choices::ChoiceOption>,
) {
    use baylee_client_core::targeting::{self, Target};
    let Some(i) = duel.interaction.as_ref() else {
        return;
    };
    let Pending::ChooseTargets { min, max, .. } = i.pending() else {
        return;
    };
    let Some(view) = duel.view.as_ref() else {
        return;
    };
    let mut say = |text: String| {
        lines.push(Line {
            text,
            size: LINE_PT,
            ink: palette::DOCK_INK,
        });
    };
    // Under a sheet's head the source and its sentence are the head's.
    if !headed {
        for line in crate::choices::target_question(i, view, lang, texts, duel.display_statics()) {
            say(line);
        }
    }
    if let Some(context) = &view.targeting
        && matches!(
            i.pending(),
            Pending::ChooseTargets {
                reason: baylee_engine::choice::TargetPrompt::Targets,
                ..
            }
        )
        && context.second
    {
        say(Phrase::TargetingSecond.text(lang).to_string());
    }
    let options = targeting::options(i.pending());
    let plains: Vec<String> = options
        .iter()
        .map(|t| target_label(duel, lang, texts, *t, None))
        .collect();
    let label = |target: Target| target_label(duel, lang, texts, target, Some(&plains));
    let selected = |target: Target| match target {
        Target::Player(p) => i.is_seat_selected(p),
        Target::Object(o) => i.is_selected(o),
    };
    let chosen = options
        .iter()
        .copied()
        .filter(|t| selected(*t))
        .map(label)
        .collect::<Vec<_>>();
    let tally = if min == max {
        Phrase::TargetingExactly
    } else {
        Phrase::TargetingChoices
    };
    if !matches!(
        i.pending(),
        Pending::ChooseTargets {
            reason: baylee_engine::choice::TargetPrompt::Retarget { .. },
            ..
        }
    ) {
        say(tally.fill(
            lang,
            &[
                &min.to_string(),
                &max.to_string(),
                &options.len().to_string(),
                &chosen.len().to_string(),
            ],
        ));
    }
    let visible = targeting::filtered(i.pending(), view, duel.target_filter);
    let page = crate::choices::Page::of(visible.len(), duel.target_page, targeting::PAGE_SIZE);
    if !chosen.is_empty() {
        // A chosen row on this page is drawn taken and says so itself; the
        // names are written only for a choice the page does not show.
        let shown = &visible[page.start..page.end];
        let unseen = options
            .iter()
            .any(|t| selected(*t) && !shown.iter().any(|(_, s)| s == t));
        if unseen {
            say(Phrase::TargetingSelected.fill(lang, &[&chosen.join("; ")]));
        }
        if let Some(context) = &view.targeting
            && context.batch_count > 1
        {
            say(Phrase::TargetingBatchHint.fill(lang, &[&context.batch_count.to_string()]));
        }
    }
    if page.count > 1 {
        say(Phrase::TargetingPage.fill(
            lang,
            &[
                &(page.start + 1).to_string(),
                &page.end.to_string(),
                &visible.len().to_string(),
            ],
        ));
    }
    *rows = visible[page.start..page.end]
        .iter()
        .map(|&(index, t)| crate::choices::ChoiceOption::text(index, label(t)).chosen(selected(t)))
        .collect();
    // Under the filter, the list has its caption too.
    if filterable(duel, i.pending())
        && let Some(first) = rows.first_mut()
    {
        first.heading = Some(crate::choices::ChoiceHeading {
            label: Phrase::TargetingTargets.text(lang).into(),
            icon: glyph::CHECK,
        });
    }
    crate::choices::page_arrows(rows, lang, page.earlier(), page.later());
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
                duel.display_statics(),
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
fn width_of(window_w: i32) -> f32 {
    window_w as f32
}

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
    let answers = chooser(&mut commands, &fonts, &rows, None, &[], (None, false));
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
        (None, false),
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
mod targeting_tests {
    use super::*;
    use baylee_client_core::{
        Interaction, targeting,
        test_support::{ViewBuilder, printed, token},
    };
    use baylee_core::ids::{ObjectId, PlayerId};
    use baylee_engine::choice::{PlayerAction, TargetPrompt};

    fn choices() -> Duel {
        let objects: Vec<_> = (10..29).map(|id| token(id, 1, "Bear", 2, 2)).collect();
        let view = ViewBuilder::new(3).with_battlefield(1, objects).build();
        let pending = Pending::ChooseTargets {
            player: view.seat,
            options: view.battlefield.iter().map(|o| o.id).collect(),
            player_options: vec![PlayerId::new(0), PlayerId::new(2)],
            min: 1,
            max: 1,
            reason: TargetPrompt::Targets,
        };
        Duel {
            interaction: Some(Interaction::new(pending, view.seat)),
            view: Some(view),
            ..Duel::default()
        }
    }
    fn read(duel: &Duel) -> (Vec<Line>, Vec<crate::choices::ChoiceOption>) {
        let mut lines = vec![];
        let mut rows = vec![];
        target_reading(
            duel,
            Lang::En,
            &crate::cardtext::CardTexts::default(),
            false,
            &mut lines,
            &mut rows,
        );
        (lines, rows)
    }

    /// QA 06.12.2026, #21: two Optimistic Scavengers, one attacking as a
    /// 3/2 and one a 1/1 at home, read the same in the target list. Each now
    /// says what tells it apart; a name that is not repeated stays bare.
    #[test]
    fn two_targets_of_one_name_say_what_tells_them_apart() {
        let mut big = token(10, 0, "Optimistic Scavenger", 3, 2);
        big.status = baylee_view::ObjectStatus::TAPPED;
        let small = token(11, 0, "Optimistic Scavenger", 1, 1);
        let other = token(12, 1, "Bear", 2, 2);
        let mut view = ViewBuilder::new(2)
            .with_battlefield(0, vec![big, small])
            .with_battlefield(1, vec![other])
            .build();
        view.combat.attackers.push(baylee_view::AttackerView {
            creature: ObjectId::new(10, 0),
            defending: baylee_core::ids::Defender::Player(PlayerId::new(1)),
            blocked: false,
        });
        let pending = Pending::ChooseTargets {
            player: view.seat,
            options: vec![
                ObjectId::new(10, 0),
                ObjectId::new(11, 0),
                ObjectId::new(12, 0),
            ],
            player_options: vec![],
            min: 1,
            max: 1,
            reason: TargetPrompt::Targets,
        };
        let duel = Duel {
            interaction: Some(Interaction::new(pending, view.seat)),
            view: Some(view),
            ..Duel::default()
        };
        let (_, rows) = read(&duel);
        let labels: Vec<&str> = rows.iter().map(|r| r.label.as_str()).collect();
        assert!(
            labels
                .iter()
                .any(|l| l.starts_with("Optimistic Scavenger (3/2, attacking, tapped) —")),
            "{labels:?}"
        );
        assert!(
            labels
                .iter()
                .any(|l| l.starts_with("Optimistic Scavenger (1/1) —")),
            "{labels:?}"
        );
        assert!(
            labels.iter().any(|l| l.starts_with("Bear —")),
            "a name said once stays as it was: {labels:?}"
        );
    }
    #[test]
    fn pages_reach_every_target_and_navigation_never_submits() {
        let mut duel = choices();
        let (_, rows) = read(&duel);
        assert_eq!(rows.len(), targeting::PAGE_SIZE + 1);
        assert_eq!(rows[0].index, 0);
        // The seats' filter and the list each stand under a caption, so the
        // seat chips are not read as the list's seat rows said twice.
        let caption =
            |row: &crate::choices::ChoiceOption| row.heading.as_ref().map(|h| h.label.clone());
        assert_eq!(caption(&rows[0]).as_deref(), Some("Targets"));
        assert_eq!(
            caption(&target_filters(&duel, Lang::En)[0]).as_deref(),
            Some("Show the targets of")
        );
        crate::input::pick_choice(&mut duel, targeting::NEXT);
        assert_eq!(duel.target_page, 1);
        assert!(duel.outbox.is_empty());
        let (_, rows) = read(&duel);
        assert_eq!(rows[0].index, 8);
        crate::input::pick_choice(&mut duel, 8);
        assert!(duel.outbox.is_empty(), "a row selects; confirmation sends");
        assert!(
            duel.interaction
                .as_ref()
                .unwrap()
                .is_selected(ObjectId::new(16, 0))
        );
        let (lines, rows) = read(&duel);
        assert!(lines.iter().any(|l| l.text.contains("Selected:")));
        assert!(
            rows[0].chosen && !rows[1].chosen,
            "the picked target is drawn taken"
        );
        assert!(!rows[0].label.contains("[x]"), "and not written so");
        // Its row says it on its own page; its name is written only on a
        // page that does not show it.
        let named = |lines: &[Line]| lines.iter().any(|l| l.text.starts_with("Selected: Bear"));
        assert!(!named(&lines), "the names repeat the row drawn taken");
        crate::input::pick_choice(&mut duel, targeting::NEXT);
        let (lines, rows) = read(&duel);
        assert_eq!(rows.last().unwrap().index, targeting::PREVIOUS);
        assert!(rows.iter().any(|r| r.index == 20));
        assert!(named(&lines), "a choice off the page is named");
        assert!(
            matches!(duel.interaction.as_ref().unwrap().confirm(), Some(PlayerAction::ChooseObjects { objects }) if objects == vec![ObjectId::new(16, 0)])
        );
    }

    #[test]
    fn versioned_retarget_keeps_target_pagination_and_draft_selection() {
        let mut duel = choices();
        let mut pending = duel.interaction.as_ref().unwrap().pending().clone();
        if let Pending::ChooseTargets { reason, .. } = &mut pending {
            *reason = TargetPrompt::Retarget {
                current: baylee_client_core::test_support::target(ObjectId::new(10, 0)),
                index: 0,
                of: 1,
            };
        }
        duel.view.as_mut().unwrap().targeting = Some(baylee_view::TargetingContext {
            source: token(100, 0, "Stale Fork context", 0, 0),
            text: None,
            whole_spell: true,
            second: true,
            batch_count: 1,
            side: None,
        });
        duel.receive_choice(pending);
        let (lines, mut rows) = read(&duel);
        assert!(
            lines
                .iter()
                .any(|l| l.text.contains("Previous target 1 of 1: Bear"))
        );
        assert!(lines.iter().all(|l| !l.text.contains("Stale Fork context")));
        assert!(
            lines
                .iter()
                .all(|l| l.text != Phrase::TargetingSecond.text(Lang::En))
        );
        damage_paging(&duel, Lang::En, &mut rows);
        assert_eq!(rows.len(), targeting::PAGE_SIZE + 1);
        crate::input::pick_choice(&mut duel, targeting::NEXT);
        assert_eq!(duel.target_page, 1);
        crate::input::pick_choice(&mut duel, 8);
        assert!(
            duel.interaction
                .as_ref()
                .unwrap()
                .is_selected(ObjectId::new(16, 0))
        );
        assert!(duel.outbox.is_empty());
    }

    /// Report 01a16ccd: Sakashima's `CopyOf` question offered exactly object
    /// 18. It needs the same rows, tally and selected-object foot as `Targets`.
    #[test]
    fn copy_of_object_18_gets_a_row_and_a_selected_preview_card() {
        let mut duel = choices();
        let mut pending = duel.interaction.as_ref().unwrap().pending().clone();
        if let Pending::ChooseTargets {
            options,
            player_options,
            min,
            max,
            reason,
            ..
        } = &mut pending
        {
            *options = vec![ObjectId::new(18, 0)];
            player_options.clear();
            *min = 0;
            *max = 1;
            *reason = TargetPrompt::CopyOf;
        }
        let object = duel
            .view
            .as_mut()
            .unwrap()
            .battlefield
            .iter_mut()
            .find(|object| object.id == ObjectId::new(18, 0))
            .unwrap();
        *object = printed(18, 1, "Bear", 17);
        duel.receive_choice(pending);
        let (lines, rows) = read(&duel);
        assert!(!lines.is_empty(), "CopyOf keeps its target reading");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].index, 0);
        assert!(rows[0].label.contains("Bear"));
        assert_eq!(
            crate::choices::preview_object(&duel, rows[0].index),
            Some(ObjectId::new(18, 0))
        );
        assert!(
            selected_target_cards(&duel, Lang::En, &crate::cardtext::CardTexts::default())
                .is_empty()
        );

        crate::input::pick_choice(&mut duel, 0);
        let selected =
            selected_target_cards(&duel, Lang::En, &crate::cardtext::CardTexts::default());
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].object, ObjectId::new(18, 0));
        assert_eq!(selected[0].name, "Bear");
        assert!(selected[0].art.is_some(), "the foot has a picture to draw");
        assert!(read(&duel).1[0].chosen);
        assert!(duel.outbox.is_empty());
    }

    #[test]
    fn small_target_offers_need_no_filter_but_an_active_filter_stays_reachable() {
        let mut duel = choices();
        let mut pending = duel.interaction.as_ref().unwrap().pending().clone();
        if let Pending::ChooseTargets { options, .. } = &mut pending {
            options.truncate(1);
        }
        duel.receive_choice(pending);
        assert!(target_filters(&duel, Lang::En).is_empty());
        assert_eq!(read(&duel).1.len(), 3);
        crate::input::pick_choice(&mut duel, targeting::filter_index(Some(PlayerId::new(1))));
        assert!(!target_filters(&duel, Lang::En).is_empty());
        crate::input::pick_choice(&mut duel, targeting::filter_index(None));
        assert_eq!(read(&duel).1.len(), 3);
    }

    #[test]
    fn filtering_keeps_choices_and_original_indices_across_pages() {
        let mut duel = choices();
        crate::input::pick_choice(&mut duel, targeting::NEXT);
        crate::input::pick_choice(&mut duel, targeting::filter_index(Some(PlayerId::new(1))));
        assert_eq!(duel.target_page, 0);
        let (_, rows) = read(&duel);
        assert_eq!(rows[0].index, 2);
        assert_eq!(
            crate::choices::preview_object(&duel, rows[0].index),
            Some(ObjectId::new(10, 0))
        );
        crate::input::pick_choice(&mut duel, targeting::NEXT);
        assert_eq!(read(&duel).1[0].index, 10);
        crate::input::pick_choice(&mut duel, 10);
        crate::input::pick_choice(&mut duel, targeting::filter_index(Some(PlayerId::new(2))));
        assert_eq!(
            read(&duel).1.iter().map(|r| r.index).collect::<Vec<_>>(),
            vec![1]
        );
        assert!(
            read(&duel)
                .0
                .iter()
                .any(|l| l.text.contains("Selected:") && l.text.contains("Bear"))
        );
        assert!(
            duel.interaction
                .as_ref()
                .unwrap()
                .is_selected(ObjectId::new(18, 0))
        );
        assert!(duel.outbox.is_empty());
        for index in [1, targeting::NEXT, targeting::filter_index(None)] {
            assert_eq!(crate::choices::preview_object(&duel, index), None);
        }
        crate::input::pick_choice(&mut duel, targeting::filter_index(None));
        assert_eq!(read(&duel).1[0].index, 0);
        assert_eq!(target_filters(&duel, Lang::En).len(), 4);
    }

    #[test]
    #[allow(clippy::too_many_lines)] // one click, from the `?` to the text it inserts
    fn name_search_syntax_help_inserts_into_naming_field() {
        use crate::ui_button::UiButton;
        use bevy::camera::NormalizedRenderTarget;
        use bevy::picking::backend::HitData;
        use bevy::picking::pointer::{Location, PointerButton, PointerId};
        use bevy::window::WindowRef;
        use std::time::Duration;

        let mut app = App::new();
        let fonts = UiFonts::default();
        app.init_resource::<Duel>();
        let naming = Naming {
            panel: None,
            restriction: None,
            facts: None,
            lists: None,
            lacking: None,
            syntax_open: false,
            hint: String::new(),
        };
        let col = {
            let mut queue = bevy::ecs::world::CommandQueue::default();
            let col = {
                let mut commands = Commands::new(&mut queue, app.world());
                let field = commands.spawn(Node::default()).id();
                name_search(&mut commands, &fonts, Lang::En, field, &naming, false)
            };
            queue.apply(app.world_mut());
            col
        };

        let help = app
            .world_mut()
            .query_filtered::<(Entity, &Node), With<DrawerSyntaxHelp>>()
            .single(app.world())
            .expect("DrawerSyntaxHelp `?` button exists in name_search");
        assert_eq!(help.1.min_height, px(28.0));
        let help_entity = help.0;

        let click = |app: &mut App, entity: Entity| {
            let ev = crate::test_pointer::aim(
                PointerId::Mouse,
                Location {
                    target: NormalizedRenderTarget::Window(
                        WindowRef::Primary
                            .normalize(Some(Entity::PLACEHOLDER))
                            .unwrap(),
                    ),
                    position: Vec2::ZERO,
                },
                crate::test_pointer::Click {
                    button: PointerButton::Primary,
                    hit: HitData::new(entity, 0.0, None, None),
                    duration: Duration::ZERO,
                    count: 1,
                },
                entity,
            );
            app.world_mut().trigger(ev);
            app.world_mut().flush();
        };

        click(&mut app, help_entity);
        assert!(
            app.world()
                .get_resource::<DrawerSyntax>()
                .is_some_and(|s| s.open),
            "clicking `?` opens DrawerSyntax"
        );

        app.world_mut().entity_mut(col).despawn();
        let open_naming = Naming {
            syntax_open: true,
            ..naming
        };
        {
            let mut queue = bevy::ecs::world::CommandQueue::default();
            {
                let mut commands = Commands::new(&mut queue, app.world());
                let field = commands.spawn(Node::default()).id();
                name_search(&mut commands, &fonts, Lang::En, field, &open_naming, false);
            }
            queue.apply(app.world_mut());
        }
        let oracle_row = app
            .world_mut()
            .query_filtered::<(Entity, &Children), With<UiButton>>()
            .iter(app.world())
            .find_map(|(entity, kids)| {
                kids.iter().find_map(|k| {
                    app.world()
                        .get::<Text>(k)
                        .filter(|t| t.0 == "o:draw")
                        .map(|_| entity)
                })
            })
            .expect("card name search supports POOL syntax (`o:draw`)");
        click(&mut app, oracle_row);
        assert_eq!(
            app.world().resource::<Duel>().naming.search.field.text(),
            "o:draw"
        );
        assert!(
            app.world()
                .get_resource::<DrawerSyntax>()
                .is_some_and(|s| !s.open)
        );
    }

    #[test]
    fn drawer_zoom_stays_quiet_at_rest() {
        use std::time::Duration;

        let mut zoom_app = App::new();
        zoom_app
            .init_resource::<Time>()
            .init_resource::<crate::prefs::Prefs>()
            .add_systems(Update, zoom_the_drawer);
        let panel = zoom_app
            .world_mut()
            .spawn((
                DrawerZoom {
                    t: 1.0,
                    closing: false,
                },
                UiTransform::default(),
            ))
            .id();
        zoom_app
            .world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(16));
        zoom_app.update();
        let tick = zoom_app.world().read_change_tick();
        zoom_app
            .world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(16));
        zoom_app.update();
        let now = zoom_app.world().read_change_tick();
        let p = zoom_app.world().entity(panel);
        let zoom_changed = p
            .get_ref::<DrawerZoom>()
            .unwrap()
            .last_changed()
            .is_newer_than(tick, now)
            || p.get_ref::<UiTransform>()
                .unwrap()
                .last_changed()
                .is_newer_than(tick, now);
        assert!(!zoom_changed, "`zoom_the_drawer` must stay quiet at rest");
    }

    /// Report 01a230fd: in German (`Lang::De`), target chooser options and
    /// `Ausgewählt:` localize Soldier & Treasure tokens (`Soldat`, `Schatz`)
    /// and resolve Soldier Artifact token artwork (`SOLDIER_ARTIFACT_1_1`),
    /// while rendering a non-blank fallback badge whenever artwork is absent.
    #[test]
    fn target_chooser_localizes_tokens_in_german_and_never_draws_blank_selected_box() {
        let soldier_id =
            baylee_cards::tokens::token_id(&baylee_cards::generated_tokens::SOLDIER_ARTIFACT_1_1);
        let treasure_id = baylee_cards::tokens::token_id(&baylee_cards::tokens::TREASURE);

        let mut soldier = baylee_client_core::test_support::token(240, 1, "Soldier", 1, 1);
        soldier.token = Some(soldier_id);
        soldier.status = baylee_view::ObjectStatus::TOKEN;

        let mut treasure = baylee_client_core::test_support::token(241, 0, "Treasure", 0, 0);
        treasure.token = Some(treasure_id);
        treasure.types = baylee_core::types::TypeSet::ARTIFACT;
        treasure.power = None;
        treasure.toughness = None;
        treasure.status = baylee_view::ObjectStatus::TOKEN;

        let view = baylee_client_core::test_support::ViewBuilder::new(2)
            .with_battlefield(0, vec![treasure])
            .with_battlefield(1, vec![soldier])
            .build();
        let mut duel = Duel {
            view: Some(view),
            interaction: Some(baylee_client_core::Interaction::new(
                Pending::ChooseTargets {
                    player: PlayerId::new(0),
                    options: vec![ObjectId::new(240, 0), ObjectId::new(241, 0)],
                    player_options: vec![],
                    min: 0,
                    max: 1,
                    reason: baylee_engine::choice::TargetPrompt::Targets,
                },
                PlayerId::new(0),
            )),
            ..default()
        };

        let texts = crate::cardtext::CardTexts::default();
        let mut lines = Vec::new();
        let mut rows = Vec::new();
        target_reading(&duel, Lang::De, &texts, false, &mut lines, &mut rows);
        assert!(
            rows.iter().any(|r| r.label.starts_with("Soldat —")),
            "expected German Soldier label in {rows:?}"
        );
        assert!(
            rows.iter().any(|r| r.label.starts_with("Schatz —")),
            "expected German Treasure label in {rows:?}"
        );

        // Selecting the Soldier populates `selected_targets` with localized
        // name, token art key, and 1/1 stats for non-blank fallback rendering.
        crate::input::pick_choice(&mut duel, 0);
        let chosen = selected_target_cards(&duel, Lang::De, &texts);
        assert_eq!(chosen.len(), 1);
        assert_eq!(chosen[0].name, "Soldat");
        assert_eq!(
            chosen[0].art,
            Some(baylee_client_core::images::ImageKey::token(
                soldier_id,
                baylee_client_core::images::ArtSize::Small,
            ))
        );
        assert_eq!(chosen[0].pt, Some((1, 1)));

        // Rendering the `Ausgewählt:` strip with `None` picture renders the
        // `1/1` fallback badge inside the card slot instead of an empty box.
        let mut app = App::new();
        let fonts = UiFonts::default();
        let mut queue = bevy::ecs::world::CommandQueue::default();
        {
            let mut commands = Commands::new(&mut queue, app.world());
            let _ = selected_targets(&mut commands, &fonts, Lang::De, &chosen, &[None]);
        }
        queue.apply(app.world_mut());
        let labels: Vec<String> = app
            .world_mut()
            .query::<&Text>()
            .iter(app.world())
            .map(|t| t.0.clone())
            .collect();
        assert!(
            labels.iter().any(|t| t == "Soldat"),
            "selected target label must be localized: {labels:?}"
        );
        assert!(
            labels.iter().any(|t| t == "1/1"),
            "fallback slot must show P/T instead of a blank box: {labels:?}"
        );
    }
}
