//! The tray and sheet widgets, dragging and gliding a sheet, resizing the preview.

#[allow(clippy::wildcard_imports)] // the input module's shared vocabulary
use super::*;
use crate::hud::tray::stand;

/// Every widget the zone browser puts on screen, as one system parameter.
///
/// Bundled rather than four more arguments because `pointer` already sits at
/// Bevy's parameter limit — and because they are one thing: the tray, its
/// tabs, its close button, its filter box and its sort control.
///
/// The settings store rides along for the same reason and is the one member
/// that is not a query: the view buttons are the only control on this panel
/// whose state does not live on the `Browser`, and `pointer` has no room left
/// to be handed it separately.
#[derive(bevy::ecs::system::SystemParam)]
pub struct TrayWidgets<'w, 's> {
    pub(super) cards: Query<'w, 's, &'static TrayCard>,
    /// The end of each pile of an arrangement, while a card is held.
    pub(super) slots: Query<'w, 's, &'static crate::hud::ArrangeSlot>,
    /// The controls of the trigger sheet.
    pub(super) presses: Query<'w, 's, &'static crate::hud::tray::triggers::TriggerPress>,
    /// The row being carried across it.
    pub(super) trigger_drag: Option<Res<'w, crate::hud::tray::triggers::drag::TriggerDrag>>,
    /// The card being carried between two trays.
    pub(super) card_drag: Option<Res<'w, crate::hud::tray::drag::CardDrag>>,
    pub(super) tabs: Query<'w, 's, &'static TrayTab>,
    /// The piles of the rail, each shown alone by a press.
    pub(super) piles: Query<'w, 's, &'static crate::hud::tray::TrayPile>,
    /// What changes the answer beside its cards: a chosen one put back, all
    /// of them taken, and the last change undone.
    pub(super) taken: Query<'w, 's, &'static crate::hud::tray::TrayTaken>,
    pub(super) all: Query<'w, 's, &'static crate::hud::tray::TrayAll>,
    /// One more or one fewer of several equal cards, and the heading that
    /// folds what the question does not take.
    pub(super) steps: Query<'w, 's, &'static crate::hud::tray::TrayStep>,
    /// Its quick filters, its statistics and what they look ahead by.
    pub(super) acts_of_it: Query<'w, 's, &'static crate::hud::tray::TrayAct>,
    pub(super) folds: Query<'w, 's, &'static crate::hud::tray::TrayFold>,
    /// The assistant beside the list, and the words of its ready questions.
    pub(super) helps: Query<'w, 's, &'static crate::hud::tray::TrayHelp>,
    pub(super) ready: Query<'w, 's, &'static crate::hud::tray::helper::ReadyWords>,
    pub(super) help: Option<ResMut<'w, crate::zonehelp::ZoneHelp>>,
    pub(super) undo: Query<'w, 's, &'static crate::hud::tray::TrayUndo>,
    pub(super) close: Query<'w, 's, &'static TrayMinimise>,
    /// The bar a question leaves while it is put aside.
    pub(super) bar: Query<'w, 's, &'static crate::hud::tray::WaitingBar>,
    /// Everything that is drawn: a click on what is not says nothing.
    pub(super) nodes: Query<'w, 's, ()>,
    /// The sheet itself: a press beside it is a press on none of this.
    pub(super) panel: Query<'w, 's, &'static crate::hud::TrayPanel>,
    /// The tray's own button, which is not on the sheet at all — it
    /// stands on the ledge whether the sheet is up or down. It is in
    /// this bundle rather than beside it because what it operates is
    /// this panel, and a reader looking for who opens the browser
    /// should find every door in one place.
    pub(super) zones: Query<'w, 's, &'static crate::hud::TrayZones>,
    pub(super) sort: Query<'w, 's, &'static TraySort>,
    pub(super) views: Query<'w, 's, &'static crate::hud::TrayView>,
    pub(super) filter: Query<'w, 's, &'static TrayFilter>,
    pub(super) gear: Query<'w, 's, &'static crate::hud::TrayGear>,
    /// Every button the filter builder draws, in one query.
    ///
    /// One and not fourteen, because the model already named what each one
    /// means: `crate::filterui` puts a `FilterAct` on every button it draws
    /// and this hands it straight to the `Browser`. A control added to the
    /// builder is therefore wired by being drawn, which is the whole point of
    /// the vocabulary — this client has shipped a decision function no button
    /// reached.
    pub(super) acts: Query<'w, 's, &'static crate::filterui::FilterAct>,
    pub(super) done: Query<'w, 's, &'static crate::filterui::FilterDone>,
    pub(super) cancel: Query<'w, 's, &'static TrayNone>,
    pub(super) none_back: Query<'w, 's, &'static crate::hud::tray::TrayNoneBack>,
    pub(super) settings: ResMut<'w, crate::settings::ClientSettings>,
    /// The sheet's other size button, and the two things it takes to answer
    /// it. A placement is only meaningful against the band it was measured
    /// in, so the window comes with the button rather than being fetched by
    /// whoever happens to need it — `Placement::maximised`, `is_maximised`
    /// and `fit` all take one, and a band read from somewhere else is a sheet
    /// that maximises to the wrong rectangle.
    pub(super) grow: Query<'w, 's, &'static crate::hud::TrayMaximise>,
    pub(super) windows: Query<'w, 's, &'static Window>,
    /// The HUD's scale, which the band is measured under.
    pub(super) ui: Option<Res<'w, UiScale>>,
    pub(super) glide: ResMut<'w, TrayGlide>,
    pub(super) grips: Query<'w, 's, &'static crate::hud::TrayGrip>,
    pub(super) last: Option<ResMut<'w, LastPress>>,
    pub(super) clock: Option<Res<'w, Time<Real>>>,
}

impl TrayWidgets<'_, '_> {
    /// Notes a press on `what`, and says whether it is the second one on it.
    pub(super) fn again(&mut self, what: Pressed) -> bool {
        let (Some(last), Some(clock)) = (&mut self.last, &self.clock) else {
            return false;
        };
        last.again(what, clock.elapsed_secs_f64())
    }
}

/// What a second press in a row means something on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pressed {
    /// The head.
    Head,
    /// A card in the list.
    Card(ObjectId),
}

/// What of the dialog was pressed last, and when. Picking counts the presses
/// on an entity, and the list is drawn anew with every choice, so there every
/// press is the first.
#[derive(Resource, Default)]
pub struct LastPress(Option<(Pressed, f64)>);

impl LastPress {
    /// The time two presses may lie apart and still be one gesture, in
    /// seconds.
    const TWICE_IN: f64 = 0.4;

    fn again(&mut self, what: Pressed, now: f64) -> bool {
        let twice = self
            .0
            .is_some_and(|(was, at)| was == what && now - at <= Self::TWICE_IN);
        // A third press begins anew.
        self.0 = (!twice).then_some((what, now));
        twice
    }
}

/// The sheet on its way between two rectangles.
///
/// Maximising and restoring used to be one assignment — `settings.zone_browser
/// = Some(next)` and the sheet was simply *there* on the next frame. The owner
/// asked for the movement on 19.09.2026: *"Das Maximiere und reverse soll auch
/// schön animiert sein"*.
///
/// What travels is the **rectangle**, not a `UiTransform`. A transform scales
/// what is already laid out, so a sheet stretched from 900×738 to the band's
/// shape would carry its type, its thumbnails and its row heights with it and
/// arrive as a distorted picture that snaps straight at the end. Writing
/// `Placement::lerp` into the `Node` re-lays the sheet out on every frame,
/// which is what makes the rows stay rows the whole way across.
///
/// The target is written to the store on the **first** frame, not the last:
/// `settings.zone_browser` is where a rebuild reads the sheet's rectangle
/// from, and a store that still held the old one would put the sheet back
/// where it started if a card arrived mid-flight. So the store says where the
/// sheet is going and this says where it is — the same split `tray_drag`
/// already keeps, and the reason `write_placement` exists at all.
/// It is one `Option` and not three fields with a flag among them, because
/// "nothing is moving" has no *from* and no *to* — a resting glide holding
/// two rectangles would need a zero `Placement` that is not a rectangle any
/// sheet could be at, and `Placement` deliberately has no `Default` for that
/// reason.
#[derive(Resource, Default)]
pub struct TrayGlide(pub(super) Option<Flight>);

impl TrayGlide {
    /// Sets off from one rectangle to another.
    pub(super) fn fly(&mut self, from: Placement, to: Placement) {
        self.0 = Some(Flight { from, to, t: 0.0 });
    }

    /// Whether the sheet is between two rectangles right now.
    ///
    /// The one thing about this resource anybody outside needs to ask, and
    /// the reason it is asked at all: "the store holds the band" and "the
    /// sheet is on its way to the band" are two different claims, and a test
    /// that only checked the first would pass on the jump this movement
    /// replaced.
    #[must_use]
    pub fn is_flying(&self) -> bool {
        self.0.is_some()
    }
}

/// One movement between two rectangles.
pub(super) struct Flight {
    /// Where the sheet set off from.
    pub(super) from: Placement,
    /// Where it is going, which is also what the store already holds.
    pub(super) to: Placement,
    /// 0 at the start of the movement, 1 at its end.
    pub(super) t: f32,
}

/// Everything on the ability sheet a pointer can land on, bundled for the
/// same reason [`TrayWidgets`] is: `pointer` is at Bevy's parameter limit,
/// and these three are one surface. A row arms, the tenth row turns the
/// page, the cross in the head is the way out.
#[derive(bevy::ecs::system::SystemParam)]
pub struct SheetWidgets<'w, 's> {
    pub(super) rows: Query<'w, 's, &'static AbilityButton>,
    pub(super) pager: Query<'w, 's, &'static crate::hud::SheetPager>,
    pub(super) close: Query<'w, 's, &'static crate::hud::SheetClose>,
}

/// Finds a component on the clicked entity or one of its ancestors —
/// a click on a button's icon or text belongs to the button.
///
/// The query carries its own filter, which every caller but one leaves empty.
/// The exception is [`crate::touch`], and it is why the parameter is here:
/// [`HandCardVisual`] speaks for every card the *HUD* draws, the stack
/// panel's slots included, so a system that is about the hand **row** has to
/// say so — and the query is where saying it also narrows the walk.
pub fn find_in_lineage<'a, T: Component, F: bevy::ecs::query::QueryFilter>(
    entity: Entity,
    query: &'a Query<'_, '_, &T, F>,
    parents: &Query<&ChildOf>,
) -> Option<&'a T> {
    lineage_bearer(entity, query, parents).map(|(_, found)| found)
}

/// The same walk, answering *which* ancestor carried the component.
///
/// The entity is what a caller needs to ask a second question about the card
/// — where it is on the screen, for one, which is a `GlobalTransform` on that
/// same entity and not on whichever child the pointer happened to land on.
pub(super) fn lineage_bearer<'a, T: Component, F: bevy::ecs::query::QueryFilter>(
    entity: Entity,
    query: &'a Query<'_, '_, &T, F>,
    parents: &Query<&ChildOf>,
) -> Option<(Entity, &'a T)> {
    let mut current = Some(entity);
    for _ in 0..6 {
        let e = current?;
        if let Ok(found) = query.get(e) {
            return Some((e, found));
        }
        current = parents.get(e).ok().map(ChildOf::parent);
    }
    None
}

/// Moves and stretches the zone browser's sheet.
///
/// A press that records what is being held, and a read of the cursor on every
/// frame after it: neither holds an entity, so both live on while the dialog
/// is drawn anew under the hand. Bevy's own drag is bound to the entity it
/// began on.
///
/// The dialog follows the hand without easing, and nothing is written to disk
/// before the hand lets go. Let go near an edge of the band it stands against
/// that edge ([`stand::show_the_dock`] shows which); taken off an edge it has
/// its own size again.
#[allow(clippy::too_many_arguments)] // two message readers, three queries, two stores
pub fn tray_drag(
    mut downs: MessageReader<PointerPress>,
    mut ups: MessageReader<PointerRelease>,
    grips: Query<&crate::hud::TrayGrip>,
    corners: Query<&crate::hud::TrayResize>,
    buttons: Query<&crate::ui_button::UiButton>,
    parents: Query<&ChildOf>,
    windows: Query<&Window>,
    mut panels: Query<&mut Node, With<crate::hud::TrayPanel>>,
    ui: Option<Res<UiScale>>,
    mut duel: ResMut<Duel>,
    mut settings: ResMut<ClientSettings>,
    mut revision: ResMut<crate::hud::TrayRevision>,
) {
    use crate::hud::{TrayDrag, TrayDragKind};

    // The sheet of the triggers and a short offer of targets stand where
    // there is room for them.
    if duel.tray_drag.is_none() && !stand::is_the_players(&duel) {
        downs.clear();
        ups.clear();
        return;
    }
    let cursor = windows
        .single()
        .ok()
        .and_then(|w| crate::hud::scale::cursor(w, ui.as_deref()));
    for down in downs.read() {
        // A control on the head has its own press, or closing the dialog
        // would first nudge it by what the hand wobbled.
        let kind = if find_in_lineage(down.entity, &corners, &parents).is_some() {
            Some(TrayDragKind::Resize)
        } else if find_in_lineage(down.entity, &buttons, &parents).is_none()
            && find_in_lineage(down.entity, &grips, &parents).is_some()
        {
            Some(TrayDragKind::Move)
        } else {
            None
        };
        // A press with no cursor comes from a harness that never moved one:
        // the first real position would throw the dialog across the band.
        if let (Some(kind), Some(at)) = (kind, cursor) {
            duel.tray_drag = Some(TrayDrag {
                kind,
                origin: at,
                last: at,
            });
        }
    }
    let ended = ups.read().count() > 0;
    let Some(drag) = duel.tray_drag else {
        return;
    };
    let band = crate::hud::band_of(&windows, ui.as_deref());
    if let Some(at) = cursor {
        let delta = at - drag.last;
        if delta != Vec2::ZERO {
            let place = panels
                .iter()
                .next()
                .and_then(standing_at)
                .unwrap_or_else(|| stand::free(&duel, &settings, band));
            let moved = match drag.kind {
                TrayDragKind::Move if stand::docked(&duel, &settings).is_some() => {
                    revision.relayout();
                    let free = stand::free(&duel, &settings, band);
                    taken_off(place, free, at.x).fit(band)
                }
                TrayDragKind::Move => place.moved_by((delta.x, delta.y), band),
                TrayDragKind::Resize => place.resized_by((delta.x, delta.y), band),
            };
            // A dialog that is low because it holds few cards is moved and
            // not made smaller for the next one.
            let kept = match drag.kind {
                TrayDragKind::Move => Placement {
                    height: stand::free(&duel, &settings, band).height.max(moved.height),
                    ..moved
                },
                TrayDragKind::Resize => moved,
            };
            stand::put(&mut duel, &mut settings, kept, None, band);
            write_placement(&mut panels, moved);
        }
        duel.tray_drag = Some(TrayDrag { last: at, ..drag });
    }
    if !ended {
        return;
    }
    duel.tray_drag = None;
    let moved = cursor.unwrap_or(drag.last) != drag.origin;
    let edge = windows.single().ok().and_then(|window| {
        let space = crate::hud::scale::space(window, ui.as_deref());
        let at = cursor? - Vec2::Y * crate::hud::sheet_edges(space).0;
        baylee_client_core::browser::habit::dock_at((at.x, at.y), band)
    });
    if let (TrayDragKind::Move, true, Some(edge)) = (drag.kind, moved, edge) {
        let free = stand::free(&duel, &settings, band);
        stand::put(&mut duel, &mut settings, free, Some(edge), band);
        revision.relayout();
    }
    settings.save();
    // What the dialog is drawn from is its width, so another size is drawn
    // once more; another place is not.
    if drag.kind == TrayDragKind::Resize {
        revision.relayout();
    }
}

/// The rectangle a panel was given, if it was given one.
fn standing_at(node: &Node) -> Option<Placement> {
    let (Val::Px(left), Val::Px(top), Val::Px(width), Val::Px(height)) =
        (node.left, node.top, node.width, node.height)
    else {
        return None;
    };
    Some(Placement {
        left,
        top,
        width,
        height,
    })
}

/// A dialog taken off its edge by a pointer at `x`: its own size again, with
/// the pointer as far along its head as it was before.
fn taken_off(docked: Placement, free: Placement, x: f32) -> Placement {
    let along = ((x - docked.left) / docked.width.max(1.0)).clamp(0.0, 1.0);
    Placement {
        left: x - free.width * along,
        top: docked.top,
        ..free
    }
}

/// Flies the sheet between two rectangles, and stops.
///
/// The counterpart of `hud::reveal_tray`: that one carries the sheet in and
/// out of the tray, this one carries it between two sizes. They are two
/// systems because they move two different things — a `UiTransform` there, a
/// `Node` here — and [`TrayGlide`]'s own docs carry why this one cannot be a
/// transform.
///
/// It is in `input` rather than in `hud` for one reason and it is a good one:
/// [`write_placement`] is here, because a drag is the other thing that moves
/// the sheet without going through the revision, and two writers of one
/// `Node` in two modules is how they come to disagree about which of them
/// owns it. A drag and a glide never run together — `tray_drag` takes the
/// press, and the maximise button is excluded from it.
///
/// `reduce_motion` is honoured the way everything else here honours it: the
/// movement still happens, it is simply already over on the frame it started.
pub fn glide_the_sheet(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut glide: ResMut<TrayGlide>,
    mut revision: ResMut<crate::hud::TrayRevision>,
    mut panels: Query<&mut Node, With<crate::hud::TrayPanel>>,
) {
    /// How long the sheet takes to change size.
    ///
    /// The ability sheet's own span (`hud::motion::ZOOM_IN`), because this is
    /// the same claim about the same interface: §7 measures everything
    /// against "160 ms ease-out-back", and a panel resizing is no more
    /// important than a panel arriving.
    const GLIDE: f32 = 0.16;

    let Some(flight) = glide.0.as_mut() else {
        return;
    };
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    flight.t = if still {
        1.0
    } else {
        (flight.t + time.delta_secs() / GLIDE).min(1.0)
    };
    // Ease-out, with no overshoot at all. A rectangle that overshot would put
    // an edge of the sheet outside the band for two frames — `lerp` does not
    // clamp, on purpose — and the one place this movement ends is exactly the
    // rectangle the store already holds.
    let eased = 1.0 - (1.0 - flight.t).powi(3);
    let at = flight.from.lerp(flight.to, eased);
    write_placement(&mut panels, at);
    if flight.t >= 1.0 {
        glide.0 = None;
        // And one rebuild, now that the sheet has stopped. The head's
        // maximise button is drawn from `is_maximised` and the grid's tiles
        // are packed from the sheet's width, and both were decided the last
        // time `sync_tray` ran — which was before any of this moved. Without
        // it a maximised sheet still offers to maximise.
        revision.relayout();
    }
}

/// Puts a placement on whatever sheet is currently drawn.
///
/// The renderer would get there on its own at the next rebuild — the sheet is
/// built from `settings.zone_browser` — but only at the next rebuild, and a
/// drag deliberately does not cause one. See [`tray_drag`]'s own docs for why
/// the geometry is kept out of the revision.
fn write_placement(panels: &mut Query<&mut Node, With<crate::hud::TrayPanel>>, place: Placement) {
    for mut node in panels {
        node.left = px(place.left);
        node.top = px(place.top);
        node.width = px(place.width);
        node.height = px(place.height);
    }
}

/// Drags on the preview's resize handle, and the resize shortcut
/// (Command/Alt + Shift + Up/Down). The size is persisted.
#[allow(clippy::too_many_arguments)] // events + queries + state, all needed
pub fn preview_resize(
    keys: Res<ButtonInput<KeyCode>>,
    mut downs: MessageReader<PointerPress>,
    mut ups: MessageReader<PointerRelease>,
    resize: Query<&PreviewResize>,
    parents: Query<&ChildOf>,
    mut motions: MessageReader<MouseMotion>,
    mut duel: ResMut<Duel>,
    mut settings: ResMut<ClientSettings>,
    outside: Option<Res<crate::outside::OuterKeys>>,
) {
    for down in downs.read() {
        if find_in_lineage(down.entity, &resize, &parents).is_some() {
            duel.resize_drag = true;
        }
    }
    let mut ended = false;
    for _up in ups.read() {
        ended |= duel.resize_drag;
        duel.resize_drag = false;
    }
    if duel.resize_drag {
        let dx: f32 = motions.read().map(|m| m.delta.x).sum();
        if dx != 0.0 {
            settings.preview_scale = (settings.preview_scale + dx * 0.004).clamp(0.5, 1.75);
        }
    } else {
        motions.clear();
    }
    if ended {
        settings.save();
    }

    // Command/Alt + Shift + Up/Down resizes too, but not under the settings
    // standing over the table, which have every key (`lobby::table_settings`).
    if outside.is_some_and(|o| o.settings_over_table) {
        return;
    }
    let meta = keys.pressed(KeyCode::SuperLeft)
        || keys.pressed(KeyCode::SuperRight)
        || keys.pressed(KeyCode::AltLeft)
        || keys.pressed(KeyCode::AltRight);
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    if meta && shift {
        if keys.just_pressed(KeyCode::ArrowUp) {
            settings.preview_scale = (settings.preview_scale + 0.05).clamp(0.5, 1.75);
            settings.save();
        }
        if keys.just_pressed(KeyCode::ArrowDown) {
            settings.preview_scale = (settings.preview_scale - 0.05).clamp(0.5, 1.75);
            settings.save();
        }
    }
}

#[cfg(test)]
mod press_tests {
    use super::*;

    #[test]
    fn two_presses_on_one_thing_soon_after_each_other_are_one_gesture() {
        let card = |n| Pressed::Card(ObjectId::new(n, 0));
        let mut last = LastPress::default();
        assert!(!last.again(card(1), 1.0));
        assert!(!last.again(card(2), 1.1), "another card");
        assert!(last.again(card(2), 1.3));
        assert!(!last.again(card(2), 1.4), "a third begins anew");
        assert!(!last.again(card(2), 2.0), "too late");
        assert!(!last.again(Pressed::Head, 2.1));
        assert!(last.again(Pressed::Head, 2.2));
    }
}
