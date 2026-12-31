//! When the sheet is drawn again, and from what.

#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;

/// The tray's scrolling list of rows.
#[derive(Component)]
pub struct TrayScroll(pub(super) usize);

/// The cards of the list in the order they are drawn, which is the order the
/// keyboard walks them in.
#[derive(Resource, Clone, Default, PartialEq, Eq, Debug)]
pub struct TrayOrder {
    /// The cards, the first row's first.
    pub cards: Vec<ObjectId>,
    /// How many stand beside each other in a line.
    pub across: usize,
    /// First card of the right list, where there are two.
    pub right: Option<usize>,
    /// Every card the list holds, those behind a stack or a fold too.
    pub listed: Vec<ObjectId>,
}

/// What the dialog was last drawn from.
///
/// The **sixth** retained tree in this client and the fifth revision counter
/// beside [`super::HudRevision`], and it exists for the reason every one of
/// the others does: `HudRevision` counts `hovered`, so it is rebuilt on every
/// pointer move that changes which object is under the cursor — and the
/// dialog draws a hundred rows that the pointer is moving *across*.
///
/// The owner reported it as instability: *„Das Zonen-Dialog ist noch sehr
/// instabil! Beim Hover flackert alles"*. The flicker is what a despawn and
/// respawn looks like from outside. Two halves of it were paid off in
/// 429e5a1a — the row no longer grows under the pointer, so a list stopped
/// reflowing while it was being read — and this is the third: a row torn down
/// and written again comes back with a fresh [`Feel`] at `warmth: 0`, and
/// picking needs a frame to send `Over` to the new entity, so the row under
/// the pointer goes dark for a frame *every time the pointer moves onto it*.
///
/// What is **not** here is as load-bearing as what is. The dialog reads no
/// hover at all: `Feel` lights a row through picking, frame by frame, without
/// anything being rebuilt, and `RowStanding::focused` is
/// `Interaction::aim` — the keyboard's row, not the pointer's — which is why
/// [`Self::aim`] is in the gate and `hovered` is not. And the *placement* is
/// not here either, deliberately: `input::tray_drag` writes the panel's `Node`
/// directly precisely so that dragging the sheet does not rebuild it, and a
/// field here would undo that at the first pixel of the drag.
#[derive(Resource, Default)]
#[allow(clippy::struct_excessive_bools)] // independent revision-gate inputs
pub struct TrayRevision {
    /// The panel's own state: open, which tab, the filter, the sort.
    browser: super::BrowserGate,
    /// The snapshot the rows describe.
    seq: Option<u64>,
    /// And the hidden cards an administrator is shown beside it.
    hidden: Option<u64>,
    /// The cards that stand first in a search, and how often they were found.
    often: Vec<(ObjectId, u16)>,
    /// Which rows are ticked — and, in an ordering, their place numbers.
    selected: Vec<ObjectId>,
    /// "None of them" was pressed once and is asked back.
    none_asked: bool,
    /// Why the last press changed nothing, where the dialog may have to say
    /// it.
    refused: Option<baylee_client_core::i18n::Refusal>,
    /// Which question it was drawn for (`Aside::question`).
    question: u32,
    /// A clock runs, whose seconds are written in place.
    clocked: bool,
    /// Where the keyboard is standing, as `(position, count)`.
    ///
    /// [`baylee_client_core::Interaction::focus_position`] rather than `aim`
    /// itself, because the two read the same `focus` and this one is `Copy`.
    aim: Option<(usize, usize)>,
    /// The arrangement being built, whole.
    ///
    /// Neither field above sees it move: `selected` is the interaction's
    /// picks, which an arrangement keeps none of, and `aim` is a position in
    /// the walk that a card nudged from the end of one pile to the end of
    /// the next can keep. A value and not a counter, for the reason the
    /// others are — it is compared, not bumped.
    arrangement: Option<baylee_client_core::arrange::Arrangement>,
    /// The trigger sheet's reason and marks, which come a frame after the
    /// question and may leave the arrangement as it was.
    trigger_sheet: Option<baylee_client_core::triggerorder::sheet::Sheet>,

    /// Which pile cards this seat is offered, and by whom
    /// ([`crate::Duel::reach_of`]): the rows' two lights, in zone order.
    ///
    /// A value of its own and not left to `seq`, because the two sets it
    /// reads are rebuilt from the interaction as well as the view, and a row
    /// drawn lit for a card the engine has stopped offering is a click that
    /// answers with a refusal.
    lit: Vec<(ObjectId, crate::Reach)>,
    /// A finger points here, and wants larger targets.
    touch: bool,
    /// A controller is in hand, which no key's cap is for.
    pad: bool,

    /// The text-face latch, which turns every thumbnail over at once.
    faces: bool,
    /// Which filing of the card-text table this was drawn at
    /// ([`CardTexts::generation`](crate::cardtext::CardTexts::generation)).
    texts: u64,
    /// Whether the gateway's table has arrived, which decides rows and offers.
    facts: bool,
    /// Which lists it read (`lists_lent`).
    lists: usize,
    /// The window, rounded to whole pixels — a band a sheet is re-fitted to.
    window: (i32, i32),
    /// Whether the search field's `?` syntax sheet stands open.
    syntax: bool,
    /// Whether the Stack panel stands in its column on the right edge (shifts
    /// the sheet left of it): an open stack whose panel the player has not
    /// put elsewhere (`stack::holds_its_column`).
    stack_open: bool,
    /// What the account offers of the assistant.
    help: crate::zonehelp::Offered,
    /// Why it cannot be asked just now.
    held: Option<Phrase>,
    /// Set by whatever has just finished changing the sheet's **size**.
    ///
    /// The rectangle is deliberately not one of the fields above: a drag
    /// writes it on every frame and rebuilding two hundred nodes per pixel
    /// would make the sheet unusable, which is why `input::write_placement`
    /// exists at all. But a sheet built at one size and then resized *behind*
    /// the gate is drawn from numbers that are no longer true — the grid's
    /// tiles keep the width they were packed at, and the head's maximise
    /// button keeps the mark it was given. So the movement writes this when
    /// it stops, and exactly one rebuild follows.
    ///
    /// A flag rather than the rectangle itself, because what is being said is
    /// "something ended", not "here is a new value to compare": the value is
    /// already in `settings.zone_browser`, which is where the rebuild reads
    /// it from.
    stale: bool,
}

impl TrayRevision {
    /// Asks for one rebuild, at the end of a movement that resized the sheet.
    ///
    /// Called by `input::glide_the_sheet` when a maximise or a restore lands,
    /// and by `input::tray_drag` when a drag of the corner is let go of. Not
    /// during either: that is the whole point of keeping the rectangle out of
    /// the gate.
    pub fn relayout(&mut self) {
        self.stale = true;
    }
}

/// Draws the zone dialog, and only when the dialog has changed.
///
/// Two nodes rather than one subtree, and that is forced rather than chosen:
/// the veil stands at [`Z_VEIL`] and the panel at [`Z_SHEET`], with the
/// ledge's [`Z_LEDGE`] **between** them, because the shelf carries the
/// question and its answers and a question drawn dimmed is a question the
/// player is being told not to answer. A `ZIndex` orders a node among its own
/// parent's children, so the two have to be siblings of the shelf and
/// therefore two children of [`super::HudRoot`], not one wrapper.
///
/// It runs after `sync_overlay` and keeps its nodes out of that system's
/// sweep by marker ([`super::OverlayTree`]), the same bargain the shelf and
/// the drawer already have. When the overlay tears the root down — a game
/// that is over, or one that has not started — these go with it, the queries
/// below come back empty, and the gate rebuilds from the first frame there is
/// a root again.
#[allow(clippy::too_many_arguments)] // a panel, a view, and the stores
#[allow(clippy::too_many_lines)] // One retained dialog lifecycle, including viewport preservation.
pub fn sync_tray(
    mut commands: Commands,
    mut duel: ResMut<crate::Duel>,
    mut revision: ResMut<TrayRevision>,
    mut reveal: ResMut<TrayReveal>,
    tree: TrayTree,
    mut textures: ResMut<CardTextures>,
    assets: Res<AssetServer>,
    windows: Query<&Window>,
    fonts: Res<UiFonts>,
    settings: Res<crate::settings::ClientSettings>,
    texts: Res<crate::cardtext::CardTexts>,
    ui: Option<Res<UiScale>>,
    mode: Res<crate::face::FaceMode>,
    ui_materials: Option<ResMut<UiCardMaterials>>,
    material_assets: Option<ResMut<Assets<CardUiMaterial>>>,
    (rows, mut carry, (syntax, input, drag, hands, mut pictures, seen, help)): (
        TrayRows,
        ResMut<TrayCarry>,
        TrayAside,
    ),
) {
    let Ok(root) = tree.root.single() else {
        // No overlay yet. Nothing of ours can be standing either — a despawn
        // takes the descendants — so there is nothing to tear down and the
        // gate is left untouched, ready to build on the frame a root appears.
        return;
    };
    let touch = input.is_some_and(|input| *input == crate::shellkit::InputClass::Touch);
    let window =
        super::scale::window_space(&windows, ui.as_deref()).unwrap_or(Vec2::new(1280.0, 720.0));
    let on_a_phone = touch && super::sheet_edges(window).1 < HAND_ZONE_H;
    if duel.browser.is_open() {
        use baylee_client_core::browser::frame::Dock;
        let single = matches!(
            stand::docked(&duel, &settings),
            Some(Dock::Left | Dock::Right)
        ) || duel
            .interaction
            .as_ref()
            .is_some_and(baylee_client_core::Interaction::is_ordering);
        duel.bypass_change_detection()
            .browser
            .fit_lists(on_a_phone, single);
    }
    let browser = super::BrowserGate {
        comparison: duel.browser.comparison().clone(),
        sides: duel.browser.sides(),
        // What was answered without the player is not shown to them for the
        // moment its answer is on its way.
        sheet: if duel.triggers.goes_unseen() {
            super::SheetOwner::Shut
        } else {
            super::SheetOwner::of(&duel.browser)
        },
        ticked: duel.browser.ticked().clone(),
        filter: duel.browser.filter_field().clone(),
        typing: duel.browser.is_typing(),
        sort: duel.browser.sort(),
        descending: duel.browser.descending(),
        view: super::tray::stand::view_mode(
            &duel.browser,
            &settings,
            super::tray::stand::docked(&duel, &settings),
            duel.browser.is_open() && super::tray::stand::is_few(&duel),
        ),
        builder: duel.browser.builder().cloned(),
        peek: duel.browser.peek(),
        spot: duel.browser.spot(),
        others: duel.browser.others_shown(),
        chips: duel.browser.shows_every_chip(),
        figures: duel
            .browser
            .figures()
            .map(|turns| (turns, duel.browser.pointed_out())),
        helper: (
            duel.browser.helper_seen(),
            duel.browser
                .helper()
                .and_then(|_| duel.browser.pointed_out()),
        ),
    };
    let clock = duel.clock.shown();
    let nothing = crate::zonehelp::Offered::default();
    let offered = help.as_deref().map_or(&nothing, |help| &help.offered);
    let (advice, held) = helper::told(&duel, offered);
    let pad = hands.is_some_and(|hands| hands.pad().is_some());
    let refused = duel.last_error.clone().filter(|_| touch);
    let raw_syntax = syntax.is_some_and(|s| s.open);
    let syntax_open = raw_syntax && browser.sheet.open() && duel.browser.builder().is_none();
    let stack_open = super::stack::holds_its_column(&duel, settings.stack_panel_at);
    if raw_syntax && !syntax_open {
        commands.insert_resource(TraySyntax { open: false });
    }
    let seq = duel.board.as_ref().map(|b| b.seq);
    let hidden = duel
        .administrator
        .as_ref()
        .map(baylee_client_core::administrator::Administrator::revision);
    let selected: Vec<ObjectId> = duel
        .interaction
        .as_ref()
        .map_or_default(|i| i.selected().collect());
    let aim = duel
        .interaction
        .as_ref()
        .and_then(baylee_client_core::Interaction::focus_position);
    let arrangement = duel
        .interaction
        .as_ref()
        .and_then(baylee_client_core::Interaction::arrangement);
    let lit = pile_reach(&duel);
    // Rounded to whole pixels for `HudRevision`'s reason: a window being
    // dragged reports fractional sizes, and a gate keyed on an `f32` would
    // rebuild on a sub-pixel wobble.
    let canvas = super::scale::window_space(&windows, ui.as_deref())
        .map_or((1200, 800), |w| (w.x as i32, w.y as i32));
    let faces = FaceCtx {
        texts: &texts,
        mode: &mode,
        settings: &settings,
        view: duel.view.as_ref(),
        // The browser's thumbnails are always the art, so nothing is fitted.
        widths: crate::face::Widths::of(None),
    };
    let faces_always = faces.always();
    // `!drawn` is this gate's `!tree.root.is_empty()`: the overlay can take
    // the root away under us, and a revision that still said "open, already
    // drawn" would leave the dialog missing until something else about it
    // changed.
    let drawn = !tree.panel.is_empty();
    // And whether what is drawn is a sheet that is *up*. A sheet flying into
    // the tray is not: the reading it belonged to is already gone and it is
    // on screen only because the owner asked for a way out as well as a way
    // in. This is the drawer's `open` one dialog along, and it is what stops
    // the close animation dying on its second frame — with `drawn` alone, a
    // standing sheet beside a shut browser fails this gate on every frame,
    // and the body below despawns the thing that is still moving.
    let showing = drawn && !reveal.closing;
    if revision.browser == browser
        && revision.seq == seq
        && revision.hidden == hidden
        && revision.selected == selected
        && revision.none_asked == duel.none_is_asked()
        && revision.refused == refused
        && revision.question == duel.aside.question
        && revision.clocked == clock.is_some()
        && revision.aim == aim
        && revision.arrangement.as_ref() == arrangement
        && revision.trigger_sheet == duel.trigger_sheet
        && revision.touch == touch
        && revision.pad == pad
        && revision.lit == lit
        && revision.faces == faces_always
        && revision.texts == texts.generation()
        && revision.facts == duel.pool_facts.is_some()
        && revision.lists == lists_lent(&duel)
        && revision.window == canvas
        && revision.often == duel.browser.often()
        && revision.syntax == syntax_open
        && revision.help == *offered
        && (duel.browser.helper().is_none() || revision.held == held)
        && revision.stack_open == stack_open
        && showing == browser.sheet.open()
        && !revision.stale
    {
        return;
    }
    // Image handles become drawable in place; their arrival must not tear
    // down the list. Preserve the viewport on selection and snapshot updates.
    let mut scroll_y = [0.0; 2];
    if revision.browser.sheet == browser.sheet
        && revision.browser.sides == browser.sides
        && revision.browser.comparison.stands() == browser.comparison.stands()
        && revision.browser.ticked == browser.ticked
        && revision.browser.peek == browser.peek
        && revision.browser.filter.text() == browser.filter.text()
        && revision.browser.sort == browser.sort
        && revision.browser.descending == browser.descending
        && revision.browser.view == browser.view
    {
        for (list, p) in &tree.scroll {
            scroll_y[list.0] = p.y;
        }
    }
    let rail_y = tree.rail.iter().next().map_or(0.0, |p| p.y);
    if revision.question != duel.aside.question {
        revision.question = duel.aside.question;
        presses::forget(&mut commands, tree.panel.iter());
    }
    revision.stale = false;
    revision.browser = browser.clone();
    revision.seq = seq;
    revision.hidden = hidden;
    revision.often = duel.browser.often().to_vec();
    revision.selected.clone_from(&selected);
    revision.none_asked = duel.none_is_asked();
    revision.refused.clone_from(&refused);
    revision.clocked = clock.is_some();
    revision.aim = aim;
    revision.arrangement = arrangement.cloned();
    revision.trigger_sheet.clone_from(&duel.trigger_sheet);
    revision.touch = touch;
    revision.pad = pad;
    revision.lit.clone_from(&lit);
    revision.faces = faces_always;
    revision.texts = texts.generation();
    revision.facts = duel.pool_facts.is_some();
    revision.lists = lists_lent(&duel);
    revision.window = canvas;
    revision.syntax = syntax_open;
    revision.stack_open = stack_open;
    revision.help.clone_from(offered);
    revision.held = held;

    // Sent away rather than despawned, which is `sync_drawer`'s word for the
    // same handover: [`reveal_tray`] flies the sheet into the tray and takes
    // it off the tree at the end of that. Until then its rows are still
    // pickable, which is safe for the drawer's reason — every click is
    // re-resolved against the *current* interaction, and there is none.
    if !browser.sheet.open() {
        reveal.send_away(showing);
        return;
    }

    // What the pointer had made of each row, handed to the rows that replace
    // them ([`carry_the_rows`]): a tick is a rebuild, and the row just
    // clicked is the row under the pointer.
    carry.0 = rows
        .iter()
        .map(|(card, feel, held)| (card.object, feel.warmth, held.copied()))
        .collect();
    for entity in &tree.panel {
        commands.entity(entity).try_despawn();
    }
    reveal.arrives(!drawn, !browser.sheet.for_choice());

    let (Some(view), Some(statics)) = (duel.view.as_ref(), duel.told_statics()) else {
        return;
    };

    let mut cards = match (ui_materials, material_assets) {
        (Some(cache), Some(assets)) => Some((cache, assets)),
        _ => None,
    };
    let mut cards = cards.as_mut().map(|(cache, assets)| UiCards {
        cache: cache.as_mut(),
        assets: assets.as_mut(),
    });
    let lang = Lang::of(&settings.lang);

    // W2: the table goes dark behind a dialog that holds the whole answer,
    // and behind no other — `Browser::dims_the_table` carries the argument
    // for why that is a narrower question than "a question opened this".
    //
    // The node is spawned whenever the *sheet* is, and it is `dim_the_table`
    // that decides how dark it is: a question answered by a second one that
    // the sheet only partly holds leaves the sheet standing with its lock
    // gone, and a veil that was spawned on the lock would vanish there
    // instead of lifting. Clear, it is one node painting nothing and
    // answering nothing.
    //
    // Kept, where one stands: a veil spawned again comes up clear until
    // `dim_the_table` paints it, and a tick in the list is no reason for the
    // table behind it to blink.
    if tree.veil.is_empty() {
        spawn_tray_veil(&mut commands, root);
    }
    let ui = ui.as_deref().map_or(1.0, |ui| ui.0);
    FINGER.set(Finger {
        side: match touch {
            _ if on_a_phone => phone::CONTROL,
            true => crate::shellkit::tokens::HIT / ui,
            false => 0.0,
        },
        letters: if touch {
            11.0 / (ui * super::UI_SCALE)
        } else {
            0.0
        },
        phone: on_a_phone,
        whole: if on_a_phone {
            window.y - super::sheet_edges(window).0 - phone::EDGE
        } else {
            0.0
        },
    });
    let size = triggers::Size::of(window * ui, ui, mode.step.factor());
    let clear = (
        super::stack::stack_clearance(&duel, settings.stack_panel_at, window),
        // In the band's coordinates, which start under the corner buttons.
        super::stack::placed_panel(&duel, settings.stack_panel_at, window).map(|panel| {
            Rect::from_corners(
                panel.min - Vec2::Y * super::sheet_edges(window).0,
                panel.max - Vec2::Y * super::sheet_edges(window).0,
            )
        }),
    );
    let placed = |most: f32| {
        tray_placement(
            duel.trigger_sheet.is_some().then_some(size),
            &duel.browser,
            duel.interaction.as_ref(),
            view,
            band_in(window),
            clear,
            (duel.tray_stand, &settings),
            most,
        )
    };
    // Where it would stand with all the height it may have says how large a
    // few cards can be, and they say how much of that height it needs.
    let (place, _, dock) = placed(f32::INFINITY);
    let rules = head::rules_high(&duel, lang, &texts, place.width);
    let shows = few::Shows {
        browser: &duel.browser,
        view,
        interaction: duel.interaction.as_ref(),
        mode: browser.view,
    };
    let few = few::few(shows, (place, dock), rules).filter(|_| duel.trigger_sheet.is_none());
    let (place, maximised, dock) = placed(few.map_or(f32::INFINITY, |few| few.high));
    // A controller goes to a row and presses it: no key says how.
    let keys = SaidKeys {
        hint: (!pad && !touch).then(|| keys_hint(lang)),
        none_asked: duel.none_is_asked(),
        refused: refused
            .filter(|_| on_a_phone)
            .map(|refused| refused.text(lang)),
    };
    let asked = super::tray::head::Asked::of(&duel, lang, &texts);
    let pile = duel.browser.alone().or_else(|| duel.browser.locked());
    let picture = pictures
        .as_mut()
        .and_then(|pictures| pictures.of(pile, &assets));
    let tray = spawn_tray(
        &mut commands,
        &Drawing {
            lang,
            browser: &duel.browser,
            view,
            interaction: duel.interaction.as_ref(),
            asked: &asked,
            statics,
            assets: &assets,
            fonts: &fonts,
            faces: &faces,
            picture: picture.as_ref(),
            lit: &lit,
            seen: seen.as_deref(),
            log: &duel.log,
            facts: duel.pool_facts.as_deref(),
            lists: duel.list_shelf.as_deref(),
            keys: &keys,
            help: offered,
            help_held: held,
            advice,
            deck: &duel.own_deck,
            look: Look {
                place,
                dock,
                maximised,
                mode: browser.view,
                few,
                syntax_open,
                edges: super::sheet_edges(window),
                scroll: (scroll_y, rail_y),
                clock,
            },
        },
        &mut textures,
        cards.as_mut(),
        duel.trigger_sheet.as_ref().map(|sheet| {
            let stand = triggers::Stand {
                place,
                seen: window * ui,
                zoom: size.zoom,
                ui,
                touch,
                scroll_y: scroll_y[0],
                held: drag.as_deref().and_then(triggers::drag::TriggerDrag::held),
            };
            (sheet, stand)
        }),
    );
    super::add_child_if_alive(&mut commands, root, tray);
}

/// Which lists the lobby has lent: their place, or nothing. A list edited in
/// the lobby is a new shelf, and a `list:` in the box reads it.
pub(super) fn lists_lent(duel: &crate::Duel) -> usize {
    duel.list_shelf
        .as_ref()
        .map_or(0, |lists| std::sync::Arc::as_ptr(lists) as usize)
}
