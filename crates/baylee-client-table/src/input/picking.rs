//! The cursor grid and picking an ability, a choice or a cast row.

#[allow(clippy::wildcard_imports)] // the input module's shared vocabulary
use super::*;
use baylee_client_core::BrowseZone;

/// Visits the next seat in ring order (`F`), or the previous (`Shift+F`),
/// coming home past either end (TABLE-KEYBOARD §9).
///
/// One key that walks the table rather than a numbered key per chair: a
/// four-seat game has three opponents, and a binding screen listing nine
/// "focus seat N" rows would be listing six that can never fire. Ring order
/// is the layout's slot order — clockwise in turn order from my own seat —
/// so `F` walks the table the way the eye goes round it.
pub(crate) fn visit_next_seat(duel: &mut Duel, forward: bool) {
    let (Some(layout), Some(me)) = (duel.layout.as_ref(), duel.seat()) else {
        return;
    };
    let ring: Vec<_> = layout.slots.iter().map(|slot| slot.player).collect();
    match baylee_client_core::tableview::step_seat(&ring, me, duel.visiting, forward) {
        Some(seat) => navigate_to_player(duel, seat),
        // Past the last seat is home again, so the key never dead-ends.
        None => navigate_home(duel),
    }
}

/// The selectable cards as a row grid: hand at the bottom, then each
/// seat's lanes from the local seat outward, then the stack. Row order
/// matches the visual layout, so W/S moves the way the eye expects.
///
/// The stack is last because it is drawn highest — the panel is pinned to the
/// top right — and it is here at all because a spell on the stack is a legal
/// target ("target spell", every counterspell in the game) and the keyboard
/// could not reach one. The grid was built out of the *board*, and the stack
/// is not on the board: the cursor walked the hand and the lanes and simply
/// never arrived, so a `ChooseTargets` naming only a spell was a question
/// with no keyboard answer. The pointer's half of the same gap is the row
/// carrying `HandCardVisual`; this is the other half.
pub(crate) fn cursor_grid(duel: &Duel) -> Vec<Vec<ObjectId>> {
    let Some(board) = duel.board.as_ref() else {
        return Vec::new();
    };
    let mut rows: Vec<Vec<ObjectId>> = Vec::new();
    let hand: Vec<ObjectId> = board.hand.iter().map(|c| c.id).collect();
    if !hand.is_empty() {
        rows.push(hand);
    }
    // Every hand an administrator is shown stands where their own would.
    if duel.shows_every_hand()
        && let Some(hidden) = duel.administrator.as_ref().and_then(|a| a.shown())
    {
        rows.extend(
            hidden
                .seats
                .iter()
                .filter(|seat| !seat.hand.is_empty())
                .map(|seat| seat.hand.iter().map(|card| card.id).collect()),
        );
    }
    for pod in board
        .pods
        .iter()
        .filter(|p| p.is_local)
        .chain(board.pods.iter().filter(|p| !p.is_local))
    {
        for lane in &pod.lanes {
            // A tucked card (#305) is visited right after its host.
            let row: Vec<ObjectId> = lane
                .groups
                .iter()
                .flat_map(baylee_client_core::board::CardGroup::with_attached)
                .map(|g| g.representative)
                .collect();
            if !row.is_empty() {
                rows.push(row);
            }
        }
        let offered = offered_in_piles(duel, pod);
        if !offered.is_empty() {
            rows.push(offered);
        }
    }
    // Top of the stack first, which is the order the panel draws and the
    // order the objects resolve in — so `A`/`D` walks the queue downwards.
    let stack: Vec<ObjectId> = board.stack.iter().map(|item| item.id).collect();
    if !stack.is_empty() {
        rows.push(stack);
    }
    rows
}

/// The cards of `player`'s graveyard, exile, command zone and library top
/// that a press does something with: a spell cast from there, an ability a
/// card in exile was given. They lie in no lane, so the keyboard passed them
/// by while the pointer reached them. What only lies there is no stop. The
/// top card comes first, as the pile shows it.
///
/// A stop is a card the player can see. For the offered cards the pile covers
/// the stop is the card a press opens the browser from ([`opens_its_pile`]),
/// and once the browser lists them they are stops themselves. Where both such
/// cards are offered too, a press on them is theirs, and the browser's own key
/// is the way to the rest.
fn offered_in_piles(duel: &Duel, pod: &baylee_client_core::SeatPod) -> Vec<ObjectId> {
    let Some(view) = duel.view.as_ref() else {
        return Vec::new();
    };
    let offered = |id: &ObjectId| {
        matches!(
            duel.reach_of(*id),
            Some(crate::Reach::Offered | crate::Reach::Taps)
        )
    };
    let mut stops = Vec::new();
    for (zone, cards) in piles_of(view, pod.player) {
        let listed = lists(duel, zone);
        let (seen, covered): (Vec<_>, Vec<_>) = cards
            .iter()
            .rev()
            .map(|card| card.id)
            .filter(offered)
            .partition(|id| listed || pod.piles.iter().any(|pile| pile.draws(*id)));
        stops.extend(seen);
        if !covered.is_empty() {
            stops.extend(
                pod.piles
                    .iter()
                    .filter(|pile| BrowseZone::of_pile(pile.kind, pod.player) == Some(zone))
                    .flat_map(opens_its_pile)
                    .find(|id| !offered(id)),
            );
        }
    }
    let tops = view.library_tops.iter();
    stops.extend(
        tops.filter(|top| top.owner == pod.player)
            .map(|top| top.id)
            .filter(offered),
    );
    stops
}

/// The zones of `player` whose cards lie in piles, and those cards.
fn piles_of(
    view: &baylee_view::PlayerView,
    player: baylee_core::ids::PlayerId,
) -> impl Iterator<Item = (BrowseZone, &[baylee_view::PublicObject])> {
    [
        (BrowseZone::Graveyard(player), &view.graveyards),
        (BrowseZone::Exile(player), &view.exile),
        (BrowseZone::Command(player), &view.command),
    ]
    .into_iter()
    .filter_map(move |(zone, all)| Some((zone, all.get(usize::from(player.get()))?.as_slice())))
}

/// Whether the browser stands open with every card of `zone` in its list. A
/// filter may leave any of them out, so a filtered list counts as none.
fn lists(duel: &Duel, zone: BrowseZone) -> bool {
    duel.browser.is_open() && duel.browser.shows(zone) && duel.browser.filter().is_empty()
}

/// The cards of a pile whose press opens the browser on it, where the press
/// means nothing else: the one on top, and the one left lying when a hover
/// lifts the hand off.
pub(super) fn opens_its_pile(
    pile: &baylee_client_core::ZonePile,
) -> impl Iterator<Item = ObjectId> {
    let rest = pile.rest.as_ref().map(|card| card.object);
    pile.top.into_iter().chain(rest)
}

/// Whether the player can see `object` in a pile: the table draws it there, or
/// does once the cursor on it lifts the hand off, or the open browser lists it.
pub(super) fn seen_in_a_pile(duel: &Duel, object: ObjectId) -> bool {
    let (Some(view), Some(board)) = (duel.view.as_ref(), duel.board.as_ref()) else {
        return false;
    };
    board.pods.iter().any(|pod| {
        pod.piles.iter().any(|pile| pile.draws(object))
            || piles_of(view, pod.player).any(|(zone, cards)| {
                lists(duel, zone) && cards.iter().any(|card| card.id == object)
            })
    })
}

/// Moves the card cursor; wraps inside a row and clamps the column when
/// changing rows. With no cursor yet, starts at the first hand card.
/// Walks the keyboard cursor over the hand and the lanes.
///
/// Every arm here clears `hovered_at`, because the keyboard cursor is not on
/// the screen: it names a card, not a place. Left behind, the anchor would
/// still be wherever the pointer last stopped, and the preview would open
/// beside a card the cursor walked away from three presses ago.
pub(super) fn move_cursor(duel: &mut Duel, d_row: i32, d_col: i32) {
    let grid = cursor_grid(duel);
    if grid.is_empty() {
        return;
    }
    let Some(current) = duel.hovered else {
        duel.hovered = Some(grid[0][0]);
        duel.hovered_at = None;
        return;
    };
    let Some((mut row, mut col)) = grid.iter().enumerate().find_map(|(r, row)| {
        row.iter()
            .position(|&id| id == current)
            .map(|c| (r as i32, c as i32))
    }) else {
        duel.hovered = Some(grid[0][0]);
        duel.hovered_at = None;
        return;
    };
    if d_col != 0 {
        let len = grid[row as usize].len() as i32;
        col = (col + d_col).rem_euclid(len);
    }
    if d_row != 0 {
        row = (row + d_row).rem_euclid(grid.len() as i32);
        col = col.min(grid[row as usize].len() as i32 - 1);
    }
    duel.hovered = Some(grid[row as usize][col as usize]);
    duel.hovered_at = None;
}

/// Sends the ability one row of the ability sheet stands for.
///
/// It is [`take_sheet_row`] and nothing else: a click on a row and the digit
/// drawn on that row are the same press, so the row arms on the first and
/// sends on the second exactly as the keyboard does — and the list is rebuilt
/// from `LegalActions` in there rather than trusted from the sheet, because a
/// sheet drawn a frame ago must not be able to send an ability the engine has
/// since stopped offering.
pub(super) fn pick_ability(duel: &mut Duel, index: usize) {
    take_sheet_row(duel, index);
}

/// Answers an indexed choice: a colour, a seat, one of several ways to cast.
///
/// It answers on the click that picks it -- there is no second "OK", because
/// there is nothing to combine. The rows are rebuilt from the *current*
/// prompt first, so a button drawn before the engine moved on answers nothing
/// rather than the wrong thing.
///
/// `pub` for the same reason [`activate_card`] is: a row of this chooser is a
/// press, and a test that built the answer by hand would pass just as loudly
/// with no button behind it.
pub fn pick_choice(duel: &mut Duel, index: usize) {
    if index == baylee_client_core::interaction::UNDO {
        if duel.cast_menu.is_none()
            && !duel.outbox.iter().any(crate::answers_the_question)
            && let Some(i) = duel.building().filter(|i| i.is_mine())
        {
            i.undo_last_edit();
        }
        return;
    }
    // A "choose one or more" chooser's own rows: a tick, or the row that
    // casts what is ticked (`crate::modesheet`).
    if super::mode_picks::press_mode_row(duel, index) {
        return;
    }
    if super::dungeon::press_answer(duel, index) {
        return;
    }
    // This client's own chooser first, because while it stands it *is* the
    // question on the bar — the engine is still holding an ordinary priority
    // window behind it. See [`take_cast_row`].
    if duel.cast_menu.is_some() {
        take_cast_row(duel, index);
        return;
    }
    if page_draft(duel, index) || pick_attack_choice(duel, index) || pick_block_choice(duel, index)
    {
        return;
    }
    if page_damage_choice(duel, index) {
        return;
    }
    if let Some(i) = duel.building()
        && matches!(
            i.pending(),
            baylee_engine::choice::Pending::ChooseTargets { .. }
        )
    {
        if let Some(filter) = baylee_client_core::targeting::filter_at(index) {
            duel.target_filter = filter;
            duel.target_page = 0;
            return;
        }
        let options = baylee_client_core::targeting::options(i.pending());
        match options.get(index) {
            Some(baylee_client_core::targeting::Target::Object(id)) => {
                i.toggle(*id);
            }
            Some(baylee_client_core::targeting::Target::Player(id)) => {
                i.toggle_player(*id);
            }
            None => {}
        }
        return;
    }
    // A creature type is answered from two lists (the deck's quick list and
    // a letter group), neither of which is the filter's first rows: any
    // offered type is a row of one of them.
    let a_type = duel
        .interaction
        .as_ref()
        .map(baylee_client_core::Interaction::prompt)
        .is_some_and(|p| matches!(p, Prompt::ChooseSubtype { options } if index < options.len()));
    let offered = a_type
        || duel
            .interaction
            .as_ref()
            .map(baylee_client_core::Interaction::prompt)
            // The language and the face names are irrelevant here and
            // deliberately not plumbed: only the *shape* of the answer is read
            // back -- whether this prompt is an indexed choice at all, and how
            // many rows it has. The labels are the renderer's business.
            .and_then(|p| {
                crate::choices::options(
                    &p,
                    baylee_client_core::Lang::En,
                    duel.statics.as_ref(),
                    duel.chooser_search(),
                    crate::choices::FaceNames::default(),
                )
            })
            // Not `index < rows.len()`: a filtered list's rows carry the
            // engine's own indices, and most of them are not on screen.
            .is_some_and(|rows| rows.iter().any(|row| row.index == index));
    if !offered {
        return;
    }
    let action = duel.building().and_then(|i| {
        if !crate::choices::pick(i, index) {
            return None;
        }
        if matches!(
            i.prompt(),
            Prompt::TextReplacement { .. }
                | Prompt::ChooseManaAbility { .. }
                | Prompt::ChooseDamageSource { .. }
                | Prompt::ChooseDamageEffect { .. }
                | Prompt::AllocatePrevention { .. }
        ) {
            return None;
        }
        i.confirm()
    });
    if let Some(action) = action {
        duel.submit(action);
    }
}

/// Damage and source dialogs page independently of ordinary target rows.
fn page_damage_choice(duel: &mut Duel, index: usize) -> bool {
    if let Some(i) = duel.interaction.as_ref().filter(|i| {
        matches!(
            i.decision_id(),
            Some(
                baylee_client_core::interaction::DecisionId::Damage(_)
                    | baylee_client_core::interaction::DecisionId::Source(_)
            )
        )
    }) {
        let count = match i.prompt() {
            Prompt::TextReplacement { .. } => 10,
            Prompt::ChooseManaAbility { options, .. } => options.len(),
            Prompt::ChooseDamageSource { options } => options.len(),
            Prompt::ChooseDamageEffect { options, .. } => options.len(),
            Prompt::AllocatePrevention { damage, .. } => damage.len(),
            _ => 0,
        };
        if index == baylee_client_core::targeting::PREVIOUS {
            duel.target_page = duel.target_page.saturating_sub(1);
            return true;
        }
        if index == baylee_client_core::targeting::NEXT {
            duel.target_page = crate::choices::Page::of(
                count,
                duel.target_page + 1,
                crate::choices::DAMAGE_PAGE_SIZE,
            )
            .index;
            return true;
        }
    }
    false
}

/// Navigation uses the same grouped list as the drawer. An edit or a new
/// blocker aim may have shortened it since the last frame.
fn page_draft(duel: &mut Duel, index: usize) -> bool {
    use baylee_client_core::{
        interaction::piles::TOGGLE,
        targeting::{NEXT, PREVIOUS},
    };
    if !matches!(index, NEXT | PREVIOUS | TOGGLE) {
        return false;
    }
    let Some(i) = duel.interaction.as_ref().filter(|i| {
        i.is_mine()
            && (i.is_combat()
                || matches!(
                    i.pending(),
                    baylee_engine::choice::Pending::ChooseTargets { .. }
                ))
    }) else {
        return false;
    };
    let rows = i.offers(duel.view.as_ref(), duel.target_filter);
    let last = rows.pages() - 1;
    match index {
        TOGGLE if rows.switch => {
            if let Some(i) = duel.building() {
                i.toggle_choice_detail();
                duel.target_page = 0;
            }
        }
        PREVIOUS => duel.target_page = duel.target_page.min(last).saturating_sub(1),
        NEXT => duel.target_page = duel.target_page.saturating_add(1).min(last),
        _ => {}
    }
    true
}

/// Combat rows edit a draft; the ordinary confirmation remains the only send.
fn pick_attack_choice(duel: &mut Duel, index: usize) -> bool {
    let Some(i) = duel.building() else {
        return false;
    };
    if !matches!(
        i.pending(),
        baylee_engine::choice::Pending::ChooseAttackers { .. }
    ) {
        return false;
    }
    if index == crate::hud::ATTACK_LIST_FOLD {
        duel.fold_decision();
    } else if let Some(option) = i.attack_options().get(index) {
        i.edit_attack(*option);
    }
    true
}

/// The block list's rows edit the draft as the table's clicks do
/// (report 31); the ordinary confirmation remains the only send.
fn pick_block_choice(duel: &mut Duel, index: usize) -> bool {
    let Some(i) = duel.building() else {
        return false;
    };
    if !matches!(
        i.pending(),
        baylee_engine::choice::Pending::ChooseBlockers { .. }
    ) {
        return false;
    }
    if let Some(row) = i.block_rows().get(index) {
        i.edit_block(*row);
    }
    true
}

/// Where the way `old` named stands in a list of ways built again.
fn same_way(
    modes: &[crate::castmodes::ReachableMode],
    old: &crate::castmodes::ReachableMode,
) -> Option<usize> {
    crate::castmodes::way_at_price(
        modes.iter().map(|mode| (mode.kind, mode.cost)),
        old.kind,
        Some(old.cost),
    )
}

/// Takes one row of the cast chooser: the way is remembered, the deed is
/// armed, the chooser closes.
///
/// It **arms** rather than sending, which is the same two-stage rule the
/// ability sheet's rows follow ([`take_sheet_row`]) and for the same reason:
/// there is no undo in the engine, and a spell on the stack is the least
/// undoable thing in the game. So the press that answers this client's
/// question leaves the deed standing in the prompt bar, and the next one
/// sends it.
///
/// The list is rebuilt from the current `LegalActions` before the row is
/// read, exactly as every other chooser in this file does — a bar drawn a
/// frame ago must not be able to pick a way the board no longer offers.
pub fn take_cast_row(duel: &mut Duel, at: usize) {
    let Some(menu) = duel.cast_menu.take() else {
        return;
    };
    let card = menu.card;
    let Some(fresh) = cast_rows_for(duel, card) else {
        duel.last_error = Some(Refusal::Said(Phrase::DeedWithdrawn));
        return;
    };
    if at == menu.modes.len()
        && menu.suspend_cost.is_some()
        && fresh.suspend_cost.is_some()
        && arm_suspend(duel, card)
    {
        return;
    }
    // A stale row must still name the same play even when another row has
    // appeared or disappeared in front of it.
    let Some(mode) = menu.mode(at).and_then(|old| {
        let at = same_way(&fresh.modes, old)?;
        fresh.modes.into_iter().nth(at)
    }) else {
        duel.last_error = Some(Refusal::Said(Phrase::DeedWithdrawn));
        return;
    };
    if matches!(mode.kind, baylee_engine::choice::CastModeKind::Foretell) {
        // This is a special action from hand, not a cast mode to remember for
        // the engine's later ChooseCastMode question.
        duel.cast_answer = None;
        arm(
            duel,
            card,
            Deed::Run {
                plan: mode.plan,
                then: crate::RunEnd::Foretell,
            },
        );
        return;
    }
    if matches!(
        mode.kind,
        baylee_engine::choice::CastModeKind::PlayLandFace(_)
    ) {
        duel.cast_answer = None;
        arm(duel, card, Deed::Play);
        return;
    }
    duel.cast_answer = Some((card, mode.kind));
    duel.cast_price = Some(mode.cost);
    arm(
        duel,
        card,
        Deed::Run {
            plan: mode.plan,
            then: crate::RunEnd::Cast,
        },
    );
}

/// The open cast chooser: the cursor keys walk it, the primary key or confirm
/// takes the row, cancel puts it away. Returns whether it consumed the frame.
///
/// Its own handler rather than a branch of [`ability_menu_keys`], because the
/// two menus are about different things and never stand together — but the
/// same shape, so the keyboard answers this list the way it answers that one.
/// The rows are a single column here, so up and down are the whole of the
/// walk.
///
/// "Never together" is a property of one place and not an observation:
/// [`activate_card`] is the only door either menu is opened through, and it
/// closes the other one before it takes any branch at all.
pub fn cast_menu_keys(fired: Fired, duel: &mut Duel) -> bool {
    let Some(menu) = duel.cast_menu.as_ref() else {
        return false;
    };
    if fired.has(Action::Cancel) {
        duel.cast_menu = None;
        return true;
    }
    let step = i32::from(fired.has(Action::CursorDown)) - i32::from(fired.has(Action::CursorUp))
        + i32::from(fired.has(Action::CursorRight))
        - i32::from(fired.has(Action::CursorLeft));
    if step == 0
        && (fired.has(Action::Primary)
            || fired.has(Action::Confirm)
            || fired.has(Action::ActivateCard))
    {
        let at = menu.pick;
        take_cast_row(duel, at);
        return true;
    }
    let Some(mut fresh) = cast_menu_for(duel, menu.card) else {
        // Fewer than two ways left: the chooser is stale, and holding it open
        // would keep the keyboard hostage over a question that has answered
        // itself.
        duel.cast_menu = None;
        return false;
    };
    let len = fresh.row_count();
    fresh.pick = if let Some(old) = menu.mode(menu.pick) {
        same_way(&fresh.modes, old).unwrap_or(0)
    } else if menu.suspend_cost.is_some() && fresh.suspend_cost.is_some() {
        fresh.modes.len()
    } else {
        0
    };
    if step != 0 {
        let at = i32::try_from(fresh.pick).unwrap_or(0);
        let wide = i32::try_from(len).unwrap_or(1);
        fresh.pick = usize::try_from((at + step).rem_euclid(wide)).unwrap_or(0);
    }
    duel.cast_menu = Some(fresh);
    step != 0
}
