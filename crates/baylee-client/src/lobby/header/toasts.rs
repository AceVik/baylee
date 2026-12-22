//! The lobby's lane of passing notices: what stands in it, how long, and
//! where it keeps clear of the update card and of a sheet's foot.

#[allow(clippy::wildcard_imports)] // the header's own vocabulary
use super::*;

/// What kind of item stands in `ToastLane`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ToastKind {
    /// A lobby status or error notice (`lobby.status()`).
    Status(Tone),
    /// A table notification from the bell.
    Bell,
    /// An undoable action toast.
    Undo,
}

/// Which toast a cross takes away: the Undo, or one of [`Toasts`] by the
/// number it was given when it came. Never by where it stands in the lane: a
/// status arrives at the front, so a place read when the cross was drawn can
/// name its neighbour by the time the press is carried out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ToastId {
    /// The Decks screen's Undo (`LobbyState::undo`).
    Undo,
    /// A status or bell toast.
    Shown(u64),
}

/// The toasts on show: each one's number, kind, sentence, and the seconds it
/// has left.
#[derive(Resource, Default)]
pub(in crate::lobby) struct Toasts {
    pub(super) shown: Vec<(u64, ToastKind, String, f32)>,
    pub(super) next: u64,
    pub(super) rung: u64,
    pub(super) last_status: String,
    pub(super) last_modal_foot: Option<f32>,
    pub(super) drawn: Vec<(ToastId, ToastKind, String)>,
    pub(super) animated: Vec<ToastId>,
}

/// Smooth arrival motion for newly spawned toast cards (`0.0..=1.0`).
#[derive(Component)]
pub(in crate::lobby) struct ToastCardMotion(f32);

impl Toasts {
    /// Gives a toast its number and stands it at `at`.
    fn stand(&mut self, at: usize, kind: ToastKind, said: String) {
        self.next += 1;
        self.shown.insert(
            at.min(self.shown.len()),
            (self.next, kind, said, TOAST_SECS),
        );
    }
}

/// How long a toast stays (15 s), and how many show at once (≤ 4).
pub(super) const TOAST_SECS: f32 = 15.0;
pub(super) const TOASTS_AT_ONCE: usize = 4;

/// Animates newly spawned toast cards smoothly into place.
pub(super) fn animate_toasts(
    mut commands: Commands,
    time: Res<Time>,
    mut cards: Query<(Entity, &mut ToastCardMotion, &mut UiTransform)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut motion, mut transform) in &mut cards {
        motion.0 = (motion.0 + dt / 0.15).min(1.0);
        let ease = 1.0 - (1.0 - motion.0).powi(3);
        transform.translation = Val2::px((1.0 - ease) * 18.0, (1.0 - ease) * 6.0);
        transform.scale = Vec2::splat(0.95 + 0.05 * ease);
        if motion.0 >= 1.0 {
            transform.translation = Val2::ZERO;
            transform.scale = Vec2::ONE;
            commands.entity(entity).try_remove::<ToastCardMotion>();
        }
    }
}

/// The unified toast lane in the bottom-right corner (under the header on a
/// phone), above the update card when one stands there
/// ([`LaneRest::place`]): lobby status/error notices and
/// the bell's newest items for 15 seconds each, dismissible via `×`, narrow
/// (290 px) with word-wrapping, gradient background, and `Sheen` animation.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // a Bevy system; one lane, read in order
pub(in crate::lobby) fn toast_lane(
    mut commands: Commands,
    time: Res<Time>,
    state: Res<LobbyState>,
    mut toasts: ResMut<Toasts>,
    fonts: Option<Res<UiFonts>>,
    (windows, ui, cards): (Query<&Window>, Option<Res<UiScale>>, UpdateCards),
    modals: ModalStateQuery,
    input: Res<crate::shellkit::InputClass>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    lanes: Query<Entity, With<ToastLane>>,
) {
    let toasts = &mut *toasts;
    let lang = state.lobby.lang();
    let (modal_up, measured_foot) = modal_state(&modals);
    toasts.last_modal_foot = if modal_up {
        measured_foot.or(toasts.last_modal_foot)
    } else {
        None
    };
    let on_shell = matches!(state.lobby.screen(), Screen::Table | Screen::Build)
        || (state.showing_gateway_hub() && state.lobby.tone() == Tone::Refusal);
    let current_status = if on_shell { state.lobby.status() } else { "" };
    if current_status.is_empty() {
        toasts.last_status.clear();
        toasts
            .shown
            .retain(|(_, kind, _, _)| !matches!(kind, ToastKind::Status(_)));
    } else if current_status != toasts.last_status {
        toasts.last_status = current_status.to_string();
        // A line that is no news (signed in, playing offline, a table being
        // arranged) stands where it is said and leaves the lane as it was.
        if !state.lobby.status_quiet() {
            toasts
                .shown
                .retain(|(_, kind, _, _)| !matches!(kind, ToastKind::Status(_)));
            let said = baylee_client_core::i18n::sentence_case(&toasts.last_status).into_owned();
            toasts.stand(0, ToastKind::Status(state.lobby.tone()), said);
        }
    }
    if state.bell.rung() > toasts.rung {
        let new = usize::try_from(state.bell.rung() - toasts.rung).unwrap_or(usize::MAX);
        for item in state.bell.latest(new.min(TOASTS_AT_ONCE)) {
            toasts.stand(usize::MAX, ToastKind::Bell, item.sentence(lang));
        }
        toasts.rung = state.bell.rung();
    }
    let dt = time.delta_secs();
    for (_, kind, _, left) in &mut toasts.shown {
        // While a modal scrim holds the screen, non-refusal notices wait
        // behind it without ageing so they neither cover the modal's Accept
        // button nor expire unseen before the modal is answered.
        if !modal_up || matches!(kind, ToastKind::Status(Tone::Refusal)) {
            *left -= dt;
        }
    }
    toasts.shown.retain(|(_, _, _, left)| *left > 0.0);
    while toasts.shown.len() > TOASTS_AT_ONCE {
        toasts.shown.remove(0);
    }
    // The Undo the Decks screen offers (S-10) stands first, with its action.
    let undo = (!modal_up)
        .then_some(state.undo)
        .flatten()
        .map(|u| match u.kind {
            super::super::decks::UndoKind::Delete => {
                Phrase::ShellDeckDeleted.text(lang).to_string()
            }
            super::super::decks::UndoKind::Restore => {
                Phrase::HistoryRestored.text(lang).to_string()
            }
        });
    let now: Vec<(ToastId, ToastKind, String)> = undo
        .iter()
        .map(|t| (ToastId::Undo, ToastKind::Undo, t.clone()))
        .chain(
            toasts
                .shown
                .iter()
                .filter(|(_, k, _, _)| !modal_up || matches!(k, ToastKind::Status(Tone::Refusal)))
                .map(|(n, k, t, _)| (ToastId::Shown(*n), *k, t.clone())),
        )
        .collect();
    if now == toasts.drawn && (now.is_empty() || !lanes.is_empty()) {
        return;
    }
    let Some(fonts) = fonts else {
        return;
    };
    for lane in &lanes {
        commands.entity(lane).try_despawn();
    }
    toasts.drawn.clone_from(&now);
    toasts
        .animated
        .retain(|id| now.iter().any(|(cur, _, _)| cur == id));
    if now.is_empty() {
        return;
    }
    let (width, height) = windows.iter().next().map_or((1280.0, 800.0), |w| {
        crate::hud::scale::desktop_dimensions(w, ui.as_deref())
    });
    let step = settings
        .as_deref()
        .map_or_else(Default::default, |s| s.text_size);
    let kit = Kit {
        fonts: &fonts,
        m: kit_metrics(width, height, step, *input),
        language: lang,
    };
    let phone = kit.m.frame == Frame::Phone;
    let rest = LaneRest {
        edge: kit.m.body,
        gap: kit.m.gap,
    };
    // A phone's lane hangs under the header, clear of the card's corner.
    let (right, bottom) = if phone {
        (px_fixed(rest.edge), Val::Auto)
    } else {
        rest.place_above(update_card_corner(&cards), toasts.last_modal_foot)
    };
    let lane = commands
        .spawn((
            ToastLane,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Auto,
                right,
                top: if phone {
                    px_fixed(kit.m.header + kit.m.gap)
                } else {
                    Val::Auto
                },
                bottom,
                width: kit.m.px(290.0),
                flex_direction: FlexDirection::Column,
                row_gap: px_fixed(kit.m.gap),
                ..default()
            },
            Visibility::Inherited,
            GlobalZIndex(tokens::z::TOAST),
            Pickable::IGNORE,
        ))
        .id();
    if !phone {
        commands
            .entity(lane)
            .insert((rest, crate::social::drawer::LaneBase { right, bottom }));
    }
    for (id, kind, text) in &now {
        let action = (*id == ToastId::Undo).then(|| {
            controls::button_compact(
                &mut commands,
                kit,
                None,
                Phrase::ShellUndo.text(lang),
                Weight::Ghost,
                Live::Yes,
                Press::Decks(super::super::decks::DecksPress::Undo),
            )
        });
        let (icon, accent, title) = match kind {
            ToastKind::Status(Tone::Refusal) => (
                '\u{f071}',
                tokens::DANGER,
                Phrase::ToastTitleAlert.text(lang),
            ),
            ToastKind::Status(_) | ToastKind::Undo => (
                '\u{f05a}',
                tokens::ACCENT,
                Phrase::ToastTitleInfo.text(lang),
            ),
            ToastKind::Bell => ('\u{f0f3}', tokens::GOLD, Phrase::ToastTitleTable.text(lang)),
        };
        let toast = surfaces::toast_card(
            &mut commands,
            kit,
            icon,
            accent,
            title,
            text,
            Press::Header(HeaderPress::DismissToast(*id)),
            action,
        );
        if !toasts.animated.contains(id) {
            toasts.animated.push(*id);
            commands.entity(toast).insert((
                ToastCardMotion(0.0),
                UiTransform {
                    translation: Val2::px(18.0, 6.0),
                    scale: Vec2::splat(0.95),
                    ..default()
                },
            ));
        }
        commands.entity(lane).add_child(toast);
    }
}

/// The toast lane's root.
#[derive(Component)]
pub(crate) struct ToastLane;

/// Where a desktop lane rests in the bottom-right corner with nothing under
/// it: `edge` from the window's right, clear of the bottom-right `About` pill
/// (one `gap` above it), its toasts `gap` apart.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(in crate::lobby) struct LaneRest {
    pub(in crate::lobby) edge: f32,
    pub(in crate::lobby) gap: f32,
}

impl LaneRest {
    /// The lane's `right` and `bottom` clear of the footer pill and an update
    /// card alone.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(in crate::lobby) fn place(self, card: Option<(f32, f32)>) -> (Val, Val) {
        self.place_above(card, None)
    }

    /// The lane's `right` and `bottom`. The bottom-right `About` pill sits at
    /// `FOOTER_BOTTOM` with height `FOOTER_PILL_H`, the update card holds the
    /// same corner (`update::card`), and a modal dialog's footer (`ModalFoot`,
    /// such as the terms sheet's Accept button) spans the lower band: the lane
    /// rests one gap above whichever of them stands highest.
    pub(in crate::lobby) fn place_above(
        self,
        card: Option<(f32, f32)>,
        modal_foot: Option<f32>,
    ) -> (Val, Val) {
        let footer_clear = super::super::front::door::FOOTER_BOTTOM
            + super::super::front::door::FOOTER_PILL_H
            + self.gap;
        let (right, mut bottom) = match card {
            Some((right, top)) => (right, (top + self.gap).max(footer_clear)),
            None => (self.edge, self.edge.max(footer_clear)),
        };
        if let Some(foot_top) = modal_foot {
            bottom = bottom.max(foot_top + self.gap);
        }
        (px_fixed(right), px_fixed(bottom))
    }
}

/// Active modal scrims and feet, disjoint from `ToastLane` and `UpdateToast`.
pub(super) type ModalStateQuery<'w, 's> = (
    Query<'w, 's, (Entity, Option<&'static ComputedNode>), With<surfaces::ModalScrim>>,
    Query<
        'w,
        's,
        (Entity, &'static ComputedNode, &'static UiGlobalTransform),
        With<surfaces::ModalFoot>,
    >,
    Query<'w, 's, &'static ChildOf>,
    Query<'w, 's, &'static Visibility, Without<ToastLane>>,
    Query<'w, 's, &'static Node, (Without<ToastLane>, Without<crate::update::UpdateToast>)>,
);

pub(super) fn ancestor_visible(
    mut cur: Entity,
    parents: &Query<&ChildOf>,
    vis: &Query<&Visibility, Without<ToastLane>>,
    nodes: &Query<&Node, (Without<ToastLane>, Without<crate::update::UpdateToast>)>,
) -> bool {
    loop {
        if matches!(vis.get(cur), Ok(Visibility::Hidden)) {
            return false;
        }
        if nodes.get(cur).is_ok_and(|n| n.display == Display::None) {
            return false;
        }
        let Ok(parent) = parents.get(cur) else {
            return true;
        };
        cur = parent.parent();
    }
}

/// Asks whether a sheet is up, also one spawned earlier in the same frame,
/// whose inherited visibility is not worked out yet.
#[cfg(not(target_arch = "wasm32"))]
#[derive(bevy::ecs::system::SystemParam)]
pub(in crate::lobby) struct ModalProbe<'w, 's> {
    scrims: Query<'w, 's, Entity, With<surfaces::ModalScrim>>,
    parents: Query<'w, 's, &'static ChildOf>,
    vis: Query<'w, 's, &'static Visibility, Without<ToastLane>>,
    nodes: Query<'w, 's, &'static Node, (Without<ToastLane>, Without<crate::update::UpdateToast>)>,
}

#[cfg(not(target_arch = "wasm32"))]
impl ModalProbe<'_, '_> {
    pub(in crate::lobby) fn up(&self) -> bool {
        self.scrims
            .iter()
            .any(|scrim| ancestor_visible(scrim, &self.parents, &self.vis, &self.nodes))
    }
}

/// Whether a visible [`surfaces::ModalScrim`] stands, and if its modal foot has
/// been laid out, how far that foot's top edge stands above the viewport's
/// bottom (in UI units).
pub(super) fn modal_state(
    (scrims, feet, parents, vis, nodes): &ModalStateQuery<'_, '_>,
) -> (bool, Option<f32>) {
    let modal_up = scrims
        .iter()
        .any(|(scrim, _)| ancestor_visible(scrim, parents, vis, nodes));
    if !modal_up {
        return (false, None);
    }
    let mut foot_top: Option<f32> = None;
    for (foot, foot_cn, foot_gt) in feet {
        if foot_cn.size().y <= 0.0 || !ancestor_visible(foot, parents, vis, nodes) {
            continue;
        }
        let mut cur = parents.get(foot).ok().map(ChildOf::parent);
        let scrim_cn = loop {
            let Some(e) = cur else {
                break None;
            };
            if let Ok((_, Some(cn))) = scrims.get(e)
                && ancestor_visible(e, parents, vis, nodes)
            {
                break Some(cn);
            }
            cur = parents.get(e).ok().map(ChildOf::parent);
        };
        let Some(scrim_cn) = scrim_cn.filter(|cn| cn.size().y > 0.0) else {
            continue;
        };
        let inv = foot_cn.inverse_scale_factor();
        let top_y = (foot_gt.translation.y - foot_cn.size().y * 0.5) * inv;
        let viewport_h = scrim_cn.size().y * scrim_cn.inverse_scale_factor();
        let above_bottom = (viewport_h - top_y).max(0.0);
        foot_top = Some(foot_top.map_or(above_bottom, |prev| prev.max(above_bottom)));
    }
    (true, foot_top)
}

/// The update card as the lane reads it.
pub(super) type UpdateCards<'w, 's> =
    Query<'w, 's, (&'static ComputedNode, &'static Node), With<crate::update::UpdateToast>>;

/// The lobby's update card: how far its right edge is from the window's and
/// its top from the window's bottom, in UI units. `None` at a table, where
/// the card stands top centre, and while it has not been laid out.
pub(super) fn update_card_corner(cards: &UpdateCards<'_, '_>) -> Option<(f32, f32)> {
    cards.iter().find_map(|(drawn, node)| {
        let (Val::Px(right), Val::Px(bottom)) = (node.right, node.bottom) else {
            return None;
        };
        let height = drawn.size().y * drawn.inverse_scale_factor();
        (height > 0.0).then_some((right, bottom + height))
    })
}

/// The lanes that stand on the update card or above a modal's foot, told apart
/// from the card, which is a `Node` as they are.
pub(super) type StandingLanes<'w, 's> = Query<
    'w,
    's,
    (
        &'static LaneRest,
        &'static mut Node,
        &'static mut Visibility,
        Option<&'static mut crate::social::drawer::LaneBase>,
    ),
    (With<ToastLane>, Without<crate::update::UpdateToast>),
>;

/// Keeps a standing lane clear of the update card and any active modal footer
/// as either comes, grows and goes. Compares before it writes.
pub(in crate::lobby) fn stand_over_the_update_card(
    cards: UpdateCards,
    modals: ModalStateQuery,
    mut toasts: ResMut<Toasts>,
    mut lanes: StandingLanes,
) {
    let (modal_up, measured_foot) = modal_state(&modals);
    let next_foot = if modal_up {
        measured_foot.or(toasts.last_modal_foot)
    } else {
        None
    };
    if toasts.last_modal_foot != next_foot {
        toasts.bypass_change_detection().last_modal_foot = next_foot;
    }
    if lanes.is_empty() {
        return;
    }
    let card = update_card_corner(&cards);
    for (rest, mut node, mut vis, base) in &mut lanes {
        let (right, bottom) = rest.place_above(card, next_foot);
        let moved = match base {
            Some(mut base) => {
                if base.right != right || base.bottom != bottom {
                    base.right = right;
                    base.bottom = bottom;
                    true
                } else {
                    false
                }
            }
            None => node.right != right || node.bottom != bottom,
        };
        if moved {
            node.right = right;
            node.bottom = bottom;
            if measured_foot.is_some() {
                vis.set_if_neq(Visibility::Hidden);
            }
        } else if !modal_up || measured_foot.is_some() || next_foot.is_none() {
            vis.set_if_neq(Visibility::Inherited);
        }
    }
}

/// Takes the lobby's toasts away as a table opens (owner, 22.10.2026: "they
/// don't go away, and their X doesn't close them").
///
/// The lane is a root of its own, not part of the lobby's screen, so the
/// lobby's teardown leaves it standing; and [`toast_lane`], which ages it,
/// and [`carry_out`], which answers its cross, both run only while the lobby
/// does. A toast that stood when the table opened stayed over the whole game,
/// as old as it was and with a cross that answered nothing. What it said is
/// the lobby's news, stale by the time the player is back, so it does not
/// come back either: the last status stays remembered, and only a new one is
/// news again.
pub(super) fn put_the_toasts_away(
    mut commands: Commands,
    mut toasts: ResMut<Toasts>,
    lanes: Query<Entity, With<ToastLane>>,
) {
    for lane in &lanes {
        commands.entity(lane).try_despawn();
    }
    toasts.shown.clear();
    toasts.drawn.clear();
    toasts.last_modal_foot = None;
}
