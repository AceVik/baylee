//! The rebuild: `sync_overlay`.

#[allow(clippy::wildcard_imports)] // the overlay's shared vocabulary
use super::*;

/// The fonts, their assets and the UI scale, in one parameter.
type Lettering<'w> = (
    Res<'w, UiFonts>,
    Option<Res<'w, Assets<Font>>>,
    Option<Res<'w, UiScale>>,
    crate::pad::InHand<'w>,
    Option<Res<'w, crate::pad::reach::Reached>>,
    Option<Res<'w, crate::pad::glance::Looked>>,
);

/// The cards of the hand and the rows of the stack the question standing in
/// front of this seat is about: those it takes, and the spells the one being
/// cast could target at the X on the dial ([`crate::xpreview`]), which are lit
/// and take no press.
pub fn lit_by_the_question(
    duel: &Duel,
    board: &baylee_client_core::board::BoardModel,
) -> Vec<ObjectId> {
    let Some(question) = duel.interaction.as_ref() else {
        return Vec::new();
    };
    board
        .hand
        .iter()
        .map(|c| c.id)
        .chain(board.stack.iter().map(|item| item.id))
        .filter(|id| question.is_selectable(*id) || crate::xpreview::would_be_target(duel, *id))
        .collect()
}

/// Rebuilds the overlay when anything it shows changes.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_lines)] // one retained-UI rebuild, sectioned by comments
pub fn sync_overlay(
    mut commands: Commands,
    duel: Res<Duel>,
    mut revision: ResMut<HudRevision>,
    mut tree: OverlayTree,
    mut textures: ResMut<CardTextures>,
    assets: Res<AssetServer>,
    windows: Query<&Window>,
    // With the font's own asset, which the text faces are fitted by: in one
    // parameter, because the system is at its limit of sixteen.
    (fonts, font_assets, ui, hand, reached, looked): Lettering,
    settings: Res<crate::settings::ClientSettings>,
    prefs: Res<crate::prefs::Prefs>,
    texts: Res<crate::cardtext::CardTexts>,
    mode: Res<crate::face::FaceMode>,
    mut motion: super::CardMotion,
    // Both come from the render plugins. A headless app has neither, and
    // every card below falls back to a plain image rather than growing a
    // second code path for it.
    ui_materials: Option<ResMut<UiCardMaterials>>,
    material_assets: Option<ResMut<Assets<CardUiMaterial>>>,
    mut surfaces: Surfaces,
) {
    let skirt = surfaces.skirt();
    let rail = surfaces.rail();
    let mut cards = match (ui_materials, material_assets) {
        (Some(cache), Some(assets)) => Some((cache, assets)),
        _ => None,
    };
    let mut cards = cards.as_mut().map(|(cache, assets)| UiCards {
        cache: cache.as_mut(),
        assets: assets.as_mut(),
    });
    let faces = FaceCtx {
        texts: &texts,
        mode: &mode,
        settings: &settings,
        view: duel.view.as_ref(),
        widths: crate::face::Widths::of(font_assets.as_deref().and_then(|a| a.get(&fonts.text)))
            .at(mode.step),
    };
    let lang = Lang::of(&settings.lang);
    let seq = duel.board.as_ref().map(|b| b.seq);
    // A finished game is the one question this bar does not answer. Who won
    // is the end screen's whole subject, set at four times this size; a
    // dimmed second copy of it under the screen's own would be the same
    // sentence twice, and `Prompt::GameOver`'s headline ("The game is over")
    // would be a third wording of it beside the other two. So the bar simply
    // stops: there is no question left for a question bar to hold.
    //
    // It stops **whole**, and that is the part worth stating. The slip is
    // drawn for a question *or* a refusal *or* a word about the connection,
    // so silencing only the question leaves two ways for the bar to come
    // back under the end screen — and both are answers to a game that is
    // still being played. A refusal is the engine turning down an action,
    // and there are no actions left (`DuelSet::Input` does not run in
    // `Finished`). A word about the connection is a table waiting for you,
    // and this one has stopped waiting: the gateway drops the socket after
    // `GameEnded`, and a red "the connection to the table was lost" under
    // "You won" would be reporting a loss that cost the player nothing.
    let over = duel.ending().is_some();
    // The client's own cast chooser speaks in the bar's own voice while it
    // stands. The engine is holding an ordinary priority window behind it —
    // which is exactly the window this client has to ask *inside*, because
    // the engine cannot count a spell's ways until the mana is floating and
    // this is the thing that floats it. See [`crate::CastMenu`].
    let cast_menu = duel
        .cast_menu
        .as_ref()
        .filter(|_| !over)
        .map(|m| (m.card, m.row_count(), m.pick));
    let prompt = duel.headline(lang, &texts);
    // A refusal used to *stand in* for the headline, which meant it was only
    // ever seen when nothing was being asked — and the engine refuses an
    // answer precisely while a question is standing. The player clicked, the
    // bar went on saying "Choose a target", and nothing else happened. It is
    // its own line now, under whatever the bar was already saying.
    let error = duel.last_error.clone().filter(|_| !over);
    // The connection, when it has something to say. Drawn in the same bar
    // rather than in a banner of its own because that is where this client
    // already speaks to the player, and above the rest of it because a table
    // that cannot hear you makes every other line on the bar moot.
    let link_note = duel.link_note.filter(|_| !over);
    let answering = reached.is_some_and(|reached| reached.at_the_answers());
    // The card the cursor stands on, which is lit.
    let lit = duel.hovered.filter(|_| !over && !answering);
    // And the card that is held up. A controller's focus always stands
    // somewhere, so its picture comes only when it is wanted (`pad::glance`).
    let looks = looked.and_then(|looked| looked.0).filter(|_| !over);
    let by_pad = hand.signs();
    let hovered = if by_pad.is_some() {
        looks.map(|looks| looks.at.card)
    } else {
        lit
    };
    let secret = Secret::of(&duel, hovered);
    let held =
        duel.hovered_log.is_none() && hovered.is_some_and(|id| motion.touch.reading.held(id));
    let selected: Vec<ObjectId> = duel
        .interaction
        .as_ref()
        .map_or_default(|i| i.selected().collect::<Vec<_>>());
    let orders = prefs.orders().clone();
    let autopilot = duel.autopilot;
    let combat = duel.interaction.as_ref().and_then(|i| {
        i.focus_position()
            .map(|(focus, count)| (focus, count, i.declared()))
    });
    let focus = duel.visiting;
    let preview_scale = settings.preview_scale;
    let armed_deed = duel.armed.clone();
    // Rounded to whole pixels: a window being dragged reports fractional
    // sizes, and a revision keyed on an `f32` would rebuild the whole tree on
    // a sub-pixel wobble.
    let canvas = crate::hud::scale::window_space(&windows, ui.as_deref())
        .map_or((1200, 800), |w| (w.x as i32, w.y as i32));
    let number = duel
        .interaction
        .as_ref()
        .and_then(|i| i.edits_number().then(|| i.number()));
    let choice = duel
        .interaction
        .as_ref()
        .and_then(baylee_client_core::Interaction::chosen_index);

    let top = duel
        .board
        .as_ref()
        .and_then(|board| board.stack.first())
        .map(|item| item.id);
    let (stack_scroll, full_height) = tree.stack_scroll.iter().next().map_or_else(
        || (ScrollPosition::default(), super::stack::STACK_FULL_HEIGHT),
        |(scroll, node, body)| (scroll.clone(), body.full_height(node, top)),
    );
    let stack_window = super::stack::window_start(stack_scroll.y, full_height);
    // A card of the zone dialog is shown beside the dialog.
    let pointed = match &duel.hovered_log {
        Some(log) => log.card.map_or(PreviewAt::Pointer(log.at), PreviewAt::Card),
        None => PreviewAt::of(duel.hovered_at),
    }
    .in_ui(ui.as_deref().map_or(1.0, |ui| ui.0));
    let dialog = tree.dialog().filter(|dialog| match pointed.rect() {
        Some(at) => dialog.contains(at.center()),
        None => hovered.is_some_and(|card| {
            duel.browser.spot() == Some(baylee_client_core::browser::spot::Spot::Row(card))
        }),
    });
    let keep_out = dialog.or_else(|| tree.keep_out());
    let keep_out_gate = (hovered.is_some() || duel.hovered_log.is_some())
        .then(|| {
            keep_out.map(|r| {
                [
                    r.min.x as i32,
                    r.min.y as i32,
                    r.max.x as i32,
                    r.max.y as i32,
                ]
            })
        })
        .flatten();
    if revision.seq == seq
        && revision.lang == Some(lang)
        && revision.stack_selected == duel.stack_selected
        && revision.remembered.0 == prefs.all().recall
        && revision.remembered.1 == duel.recall.session
        && revision.stack_window == stack_window
        && revision.hand_order == duel.hand_order
        && revision.prompt == prompt
        && revision.error == error
        && revision.link_note == link_note
        && revision.hovered == lit
        && revision.looks == (by_pad.is_some(), looks)
        && revision.secret == secret
        && revision.reading_by_touch == held
        && revision.mana_preview == duel.mana_preview
        && revision.hovered_log == duel.hovered_log
        && revision.selected == selected
        && revision.orders.as_ref().is_some_and(|o| o.same_as(&orders))
        && revision.autopilot == autopilot
        && revision.focus == focus
        && (revision.preview_scale - preview_scale).abs() < f32::EPSILON
        && revision.face_step == mode.step
        && revision.faces == faces.always()
        && revision.texts == texts.generation()
        && revision.arrivals == textures.epoch()
        && revision.combat == combat
        && revision.armed == armed_deed
        && revision.number == number
        && revision.choice == choice
        && revision.cast_menu == cast_menu
        && revision.window == canvas
        && revision.keep_out == keep_out_gate
        && revision.perspective == duel.perspective_epoch
        && !tree.root.is_empty()
    {
        return;
    }
    revision.seq = seq;
    revision.lang = Some(lang);
    revision.stack_selected = duel.stack_selected;
    revision.remembered.0.clone_from(&prefs.all().recall);
    revision.remembered.1.clone_from(&duel.recall.session);
    revision.stack_window = stack_window;
    revision.hand_order = duel.hand_order;
    revision.prompt.clone_from(&prompt);
    revision.error.clone_from(&error);
    revision.link_note = link_note;
    revision.hovered = lit;
    revision.looks = (by_pad.is_some(), looks);
    revision.secret = secret;
    revision.reading_by_touch = held;
    revision.mana_preview.clone_from(&duel.mana_preview);
    revision.hovered_log = duel.hovered_log;
    revision.selected.clone_from(&selected);
    revision.orders = Some(orders);
    revision.autopilot = autopilot;
    revision.focus = focus;
    revision.preview_scale = preview_scale;
    revision.face_step = mode.step;
    revision.faces = faces.always();
    revision.texts = texts.generation();
    revision.arrivals = textures.epoch();
    revision.combat = combat;
    revision.armed.clone_from(&armed_deed);
    revision.number = number;
    revision.choice = choice;
    revision.cast_menu = cast_menu;
    revision.window = canvas;
    revision.keep_out = keep_out_gate;
    revision.perspective = duel.perspective_epoch;

    let (Some(board), Some(view)) = (duel.board.as_ref(), duel.view.as_ref()) else {
        // Nothing to draw yet, or nothing left: the tree describes a game
        // that is not there, so all of it goes — the shelf included. The
        // guard above then finds no root and rebuilds from the first frame
        // there is one, which is what this early return has always bought.
        for (root, _) in &tree.root {
            commands.entity(root).try_despawn();
        }
        *tree.hand_key = None;
        return;
    };

    // Which of the objects the *overlay* draws this choice will actually
    // accept. `selected` says what a player has picked; this says what they
    // may pick, which is the thing the hand had no way of showing: a cleanup
    // discard lit nothing up at all, so the only clue that the hand was
    // clickable was clicking it.
    //
    // The stack joined it by the same road. Every card in the game that says
    // "target spell" points at a row of that panel, and until those rows
    // became clickable there was nothing there to light.
    let selectable = lit_by_the_question(&duel, board);

    // The rebuild, which is no longer a clean sweep: the root and the shelf
    // stand, everything else is torn down and written again.
    //
    // The shelf is the exception because it is the one thing here that is not
    // a picture of the snapshot — it is the edge the window ends at, and the
    // buttons on it hold a `Feel` whose warmth would be lost every time the
    // pointer crossed a card. `ledge::LedgeShelf` has the whole argument,
    // including why it cannot simply be a second root the way the seat bars
    // are.
    //
    // The design (§10.2 step 1) put the shelf in this tree and (§6) asked for
    // a revision counter of its own in the same breath, which cannot both be
    // true while a rebuild despawns the root: a counter governing a subtree
    // that is deleted on every pointer move governs nothing. Keeping the root
    // is the smaller of the two ways out — the other moves four `ZIndex`
    // layers to `GlobalZIndex` to make room for a ledge root between the veil
    // and the preview.
    //
    // The hover preview is the other exception, and only half of one: its
    // nodes are replaced like everything else when a preview is drawn again,
    // but when the pointer has left they are handed over to their leaving
    // instead of being swept, and a preview already leaving is left alone
    // (`pop`).
    let mut stood: Vec<(Entity, PreviewRise)> = Vec::new();
    let root = if let Ok((root, children)) = tree.root.single() {
        for child in children.into_iter().flatten() {
            if let Ok((node, rise)) = tree.rising.get(*child) {
                stood.push((node, *rise));
                continue;
            }
            if !tree.leaving.contains(*child)
                && !tree.shelf.contains(*child)
                && !tree.drawer.contains(*child)
                && !tree.veil.contains(*child)
                && !tree.panel.contains(*child)
                && !tree.bar.contains(*child)
                && !tree.tray.contains(*child)
                && !tree.steps.contains(*child)
                && !tree.players.contains(*child)
                && !tree.menu.contains(*child)
                && !tree.log.contains(*child)
                && !tree.ai_log.contains(*child)
                && !tree.replay.contains(*child)
                && !tree.reveal.contains(*child)
                && !tree.hand.contains(*child)
            {
                commands.entity(*child).try_despawn();
            }
        }
        root
    } else {
        let root = commands
            .spawn((
                HudRoot,
                Node {
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                // The overlay must never eat clicks meant for the table.
                Pickable::IGNORE,
            ))
            .id();
        // The ledge stands on top of the hand zone and is a *sibling* of it,
        // not a child: `ZIndex` counts among siblings, and the question has
        // to stand over the table veil the zone dialog paints while the hand
        // goes dark under it. `ledge::spawn_ledge` has the whole reason.
        //
        // Spawned with the root rather than with the hand below it, because
        // it outlives every rebuild the hand does not, and because it is
        // drawn whether or not there is a hand to draw: §6's first principle
        // is that the zone's height never changes.
        let ledge = ledge::spawn_ledge(&mut commands, rail);
        commands.entity(root).add_child(ledge);
        // The players' strip (#264), at the shelf's rung and spawned before
        // the drawer so that the drawer, growing out of the same edge,
        // stands over it: a question is read over the roster. See
        // [`ledge::players`].
        let players = ledge::players::spawn_players_strip(&mut commands);
        commands.entity(root).add_child(players);
        // The drawer's node, which outlives every
        // rebuild this system does, and what fills it is not any of this
        // system's business. See [`ledge::drawer`].
        let drawer = ledge::drawer::spawn_drawer_root(&mut commands);
        commands.entity(root).add_child(drawer);
        // And the tray, for the third time and the same two reasons. It is
        // the one of the three whose *whole point* is outliving this rebuild:
        // the shelf's own children come and go with every sentence, and the
        // owner asked for a button that is always there. See [`ledge::tray`].
        let tray = ledge::tray::spawn_tray_strip(&mut commands);
        commands.entity(root).add_child(tray);
        let steps = ledge::steps::spawn(&mut commands);
        commands.entity(root).add_children(&steps);
        let beside = ledge::handtools::spawn(&mut commands);
        commands.entity(root).add_child(beside);
        // And the game menu's panel, which is the fifth and the only one that
        // is usually not on the screen at all. What it has to outlive is not
        // this rebuild but the *shelf's*: arming a concession changes
        // `LedgeRevision`, which despawns the shelf's columns, and the panel
        // is where the second press has to be made. See [`ledge::menu`].
        let menu = ledge::menu::spawn_menu_panel(&mut commands);
        commands.entity(root).add_child(menu);
        // And the game log's panel (#262), for the menu's reason and one of
        // its own: its lines are appended as they arrive, and a panel swept
        // with the tree would write every line again on each pointer move.
        let log = ledge::log::spawn_log_panel(&mut commands);
        // The AI log is a debug build's alone (`docs/protocol/seats.md`
        // §"An AI seat's reasoning"): a release client stands no panel
        // for it.
        if cfg!(debug_assertions) {
            let ai_log = ledge::ai_log::spawn(&mut commands);
            commands.entity(root).add_child(ai_log);
        }
        commands.entity(root).add_child(log);
        root
    };

    // The question and everything it needs are no longer drawn here. The four
    // things that are one line each went to the shelf in §10.2 step 3, and in
    // step 6 the rest followed them into the drawer: the pick hint, combat's
    // aim and its threat, the number stepper, the subtype filter and the
    // indexed chooser. The slip that carried them is gone with them; what
    // still uses this sheet is the hover preview, further down.

    // Whether this rebuild drew a preview, which decides what becomes of the
    // one that stood before it.
    let mut previewed = false;

    // ---- bottom: the hand zone (always on top) ---------------------------
    if let Some(statics) = duel.display_statics() {
        let available = hand_available(
            crate::hud::scale::window_space(&windows, ui.as_deref()).map_or(1200.0, |w| w.x),
            crate::hud::hand_beside(&duel),
        );
        let layout = grouped_hand_layout(board.hand.len(), available, &duel.hand_groups);
        let hand_selected: Vec<ObjectId> = selected
            .iter()
            .copied()
            .filter(|id| board.hand.iter().any(|c| c.id == *id))
            .collect();
        let hand_selectable: Vec<ObjectId> = selectable
            .iter()
            .copied()
            .filter(|id| board.hand.iter().any(|c| c.id == *id))
            .collect();
        let hand_armed = duel
            .armed
            .as_ref()
            .map(|a| a.object)
            .filter(|id| board.hand.iter().any(|c| c.id == *id));
        let faces_always = faces.always();
        let needs_face_snapshot =
            faces_always || board.hand.iter().any(|c| !textures.has_arrived(c.art));
        let face_snapshot = if needs_face_snapshot {
            view.hand
                .iter()
                .map(|h| (h.id, h.name.clone(), h.commander))
                .collect()
        } else {
            Vec::new()
        };
        let next_hand_key = crate::hud::hand::HandZoneKey {
            cards: board
                .hand
                .iter()
                .map(|c| {
                    (
                        c.id,
                        c.art,
                        c.playable,
                        c.reachable,
                        motion.sheen.of(c.id, crate::sheen::Surface::Hand),
                    )
                })
                .collect(),
            selected: hand_selected,
            selectable: hand_selectable,
            armed: hand_armed,
            order: duel.hand_order,
            groups: duel.hand_groups.iter().map(|g| (g.start, g.key)).collect(),
            available_bits: available.to_bits(),
            perspective_other: duel.perspective.other(),
            perspective_epoch: duel.perspective_epoch,
            lang,
            face_step: mode.step,
            faces_always,
            texts_gen: texts.generation(),
            textures_epoch: textures.epoch(),
            has_cloth: skirt.is_some(),
            face_snapshot,
        };
        let hand_live = !tree.hand.is_empty();
        if !hand_live || tree.hand_key.as_ref() != Some(&next_hand_key) {
            for old_hand in &tree.hand {
                commands.entity(old_hand).try_despawn();
            }
            *tree.hand_key = Some(next_hand_key);
            let hand_zone = spawn_hand_zone(
                &mut commands,
                lang,
                board,
                view,
                statics,
                lit,
                &selected,
                &selectable,
                duel.armed.as_ref(),
                layout,
                available,
                duel.hand_scroll,
                duel.hand_order,
                &duel.hand_groups,
                &mut textures,
                &assets,
                &fonts,
                &faces,
                &motion.sheen,
                &motion.touch,
                cards.as_mut(),
                skirt,
            );
            // Shown from a controlled player's chair (CR 724.5): the hand says
            // whose it is, in a frame of its own, under the cards.
            if let Some(player) = duel.perspective.other() {
                let name = baylee_client_core::i18n::seat_name(lang, duel.told_statics(), player);
                let frame = crate::hud::hand::control_frame(
                    &mut commands,
                    &fonts,
                    &Phrase::ControlHandOf.fill(lang, &[&name]),
                );
                commands.entity(hand_zone).insert_children(1, &frame);
            }
            crate::hud::add_child_if_alive(&mut commands, root, hand_zone);
        }

        // ---- card preview: a speech-bubble tooltip over the hovered
        // card (hand, own battlefield, or command zone). No title text —
        // the image is big enough to read.
        //
        // Or over a card a log line names, while the pointer is on its link
        // (#300): the printing the line showed, beside the pointer, and in
        // place of any card the keyboard cursor holds. Everything below that
        // reads the table's own object (its strip, its count, its sheen, the
        // stack's sentence) is then asked about none, since the line's card
        // is not the object as it stands now and may be nowhere at all.
        let hovered = hovered.filter(|_| duel.hovered_log.is_none());
        let secret = secret.filter(|_| duel.hovered_log.is_none());
        let anchor = match duel.hovered_log {
            // A revealed card's link lies over the whole card, so the
            // preview opens at that card's edge as a permanent's does — the
            // same place wherever the pointer came in. A word in a line has
            // no card: beside the pointer.
            Some(log) => log.link.art(ArtSize::Normal).map(|art| {
                (
                    Some(art),
                    log.card.map_or(PreviewAt::Pointer(log.at), PreviewAt::Card),
                )
            }),
            None => match secret {
                Some(secret) => Some((secret.art, PreviewAt::of(duel.hovered_at))),
                None => preview_anchor(
                    board,
                    view,
                    hovered,
                    layout,
                    duel.hand_scroll,
                    duel.hovered_at,
                ),
            },
        };
        let anchor = anchor.map(|(art, at)| {
            // A finger covers part of the screen above its contact. Even a
            // hand card opens beside that finger, leaving its swipe free.
            let at = if held && matches!(at, PreviewAt::Hand(_)) {
                match duel.hovered_at {
                    Some(crate::HoverSpot::Card(rect)) => PreviewAt::Card(rect),
                    Some(crate::HoverSpot::Point(point)) => PreviewAt::Pointer(point),
                    None => at,
                }
            } else if by_pad.is_some()
                && let Some(looks) = looks
            {
                PreviewAt::Resting(looks.at.place, looks.held)
            } else {
                at
            };
            (art, at.in_ui(ui.as_deref().map_or(1.0, |ui| ui.0)))
        });
        if let Some((art, anchor)) = anchor {
            let scale = settings.preview_scale;
            let window = crate::hud::scale::window_space(&windows, ui.as_deref())
                .unwrap_or(Vec2::new(1200.0, 800.0));
            // What the scale slider asked for, and then what this window can
            // actually show: a preview larger than the screen is cut off
            // wherever it is placed, and no amount of arithmetic in
            // `preview_place` can rescue it. The slider is a preference; the
            // window is not.
            let want = super::hand::preview_want(scale);
            let key = art.map(|art| ImageKey {
                size: ArtSize::Normal,
                ..art
            });
            // What can actually be drawn *this frame*, which is not always
            // what the preview asks for. This is the only place that wants
            // `Normal`, and `Preload` warms that size for the hand and the
            // local command zone alone — a battlefield has no bound, and
            // eighty permanents at 1.3 MB apiece would spend the whole browser
            // budget on a convenience. So hovering an opponent's permanent
            // arrives here with nothing at this size every single time.
            //
            // What filled the gap was the *constructed face*: a text card,
            // reading "Rules text unavailable" wherever the catalog is not
            // wired up, for as long as the fetch takes. The board's own
            // `Small` art is already resident for anything on the table, and
            // stretching 146 pixels to 308 is soft for half a second — but it
            // is a picture of the card, and the other thing is not.
            let small = art.map(|art| ImageKey {
                size: ArtSize::Small,
                ..art
            });
            let stopgap = match (key, small) {
                (Some(big), Some(small))
                    if !textures.has_arrived(big) && textures.has_arrived(small) =>
                {
                    Some(small)
                }
                _ => None,
            };
            let shown = stopgap.or(key);
            // The face first: it only borrows the cache, and the image below
            // needs it mutably. Asked about `shown`, so the stopgap counts as
            // art having arrived and the text card stays off the screen.
            let object = hovered.and_then(|id| view.object(id));
            let hidden = crate::event_cosmetics::shown_back(
                object.and_then(crate::event_cosmetics::concealed),
                shown,
                &mode,
                &settings,
            );
            let built = match secret {
                Some(secret) => secret.face(&faces, &textures, shown),
                None => hovered
                    .filter(|_| hidden.is_none())
                    .and_then(|id| preview_face(&faces, view, &textures, id, shown)),
            };
            // How the picture is read (owner, 13.10.2026): a split card and a
            // battle lie across their box, and a flip card or an Aftermath
            // card rotates to its other half under shift. Only a scan is
            // turned — a constructed text face is drawn upright already.
            let pictured = match (duel.hovered_log, secret) {
                (Some(log), _) => log.link.card,
                (None, Some(secret)) => secret.card,
                (None, None) => super::preview::hovered_card(view, hovered),
            };
            let reading = match (key, built.as_ref()) {
                (Some(_), None) => super::preview::reading_of(pictured),
                _ => crate::flip::Reading::UPRIGHT,
            };
            // The sentence the stack is abbreviating, when that is what the
            // pointer is on. It is part of the bubble's *size* and therefore
            // has to be resolved before the picture is: a card sized to the
            // window and a sheet hung under it would put the sheet off the
            // bottom of the screen. See `super::slip`.
            // The one hint a preview wears, and only where it says something
            // about this card: the key that shows its other side. Part of the
            // bubble's size, like the sheet. See `super::preview_keys`.
            let has_back =
                pictured.is_some_and(|card| baylee_cards::sides::has_back_image(card.index));
            let reverse = far_face(key, has_back);
            // No button of a controller turns the card, and one of them keeps
            // its picture open.
            let keeps = by_pad.zip(looks).map(|(signs, looks)| {
                let says = if looks.held {
                    Phrase::PicturePutsAway
                } else {
                    Phrase::PictureKeeps
                };
                (crate::pad::reads(signs), says)
            });
            let turn = match &keeps {
                Some((_, says)) => Some(*says),
                None => super::preview_keys::turn(reading, reverse.is_some() || held),
            };
            // As large as under a finger where the whole table is drawn small.
            let on_a_phone = crate::hud::sheet_edges(window).1 < HAND_ZONE_H;
            let large = held || keeps.is_some() && on_a_phone;
            let guidance = hovered
                .and_then(|id| super::mana::Guidance::for_hover(&duel, id, &texts, lang, window.y));
            // What only an administrator's preview says: the others see a blank.
            let note = secret
                .filter(|secret| secret.face_down)
                .map(|_| Phrase::CardFaceDown);
            let hint_h =
                super::preview_keys::hint_height(turn, large) + super::preview_keys::room(note);
            let keys_h = hint_h + guidance.as_ref().map_or(0.0, super::mana::Guidance::height);
            let impact = hovered
                .filter(|_| !over && duel.hovered_log.is_none() && duel.is_my_turn_to_act())
                .and_then(|id| {
                    crate::recall::foretold(
                        &duel,
                        baylee_client_core::targeting::Target::Object(id),
                    )
                });
            let impact_h = impact.map_or(0.0, |_| super::preview::impact::HEIGHT);
            // In a low window the four stages of the Ring would take the card
            // its size, and the heading over them says the level.
            let slip =
                super::slip::says(board, view, statics, lang, &faces, hovered).map(|mut slip| {
                    slip.ring = slip.ring.filter(|_| window.y >= 800.0);
                    slip
                });
            let runs = slip.as_ref().map_or_default(super::slip::runs);
            // Count, marks and combat figures share the edge above the
            // print. Measure their visible rows before scaling the picture,
            // including while a constructed face stands in for the scan.
            let group = hovered.and_then(|id| board.group(id));
            let count = baylee_client_core::cardplate::count_word(
                group.map_or(1, baylee_client_core::board::CardGroup::count),
            );
            let badge = if count == 0 {
                None
            } else {
                surfaces.badge(count)
            };
            let shells = group.map_or_default(|group| duel.protections.shells(group));
            let edge = object
                .map(|object| {
                    let bearer = duel
                        .view
                        .as_ref()
                        .is_some_and(|view| view.seat_of_ring_bearer(object.id).is_some());
                    crate::marksmat::strip_of(object, bearer)
                })
                .filter(|strip| !strip.is_empty())
                .and_then(|strip| {
                    let material = surfaces.strip(strip)?;
                    Some(super::preview::rail::EdgeRail::new(
                        strip,
                        material,
                        badge.is_some(),
                    ))
                });
            let plate = object.and_then(crate::platemat::words_of);
            let beside = dialog
                .map(|dialog| super::preview::dialog::Room::beside(dialog, anchor, want.x, window));
            let fit_window = if let Some(room) = beside {
                room.as_window()
            } else if held {
                super::preview::rail::reading_space(window, keep_out, plate.is_some())
            } else if let Some(looks) = by_pad.and(looks) {
                super::hand::resting_space(window, keep_out, looks.held)
            } else {
                window
            };
            // The box the card stands in: landscape for one that lies across
            // it, which is the card's own size turned.
            let stands = |art: Vec2| {
                if reading.lies_across() {
                    Vec2::new(art.y, art.x)
                } else {
                    art
                }
            };
            let super::slip::Hung {
                art: art_size,
                sheet,
            } = super::slip::hang(
                slip.as_ref(),
                &runs,
                want.x,
                window.y,
                12.0 + keys_h + impact_h,
                |under| {
                    super::preview::rail::fit(
                        want,
                        fit_window,
                        under + keys_h + impact_h,
                        edge.as_ref(),
                        badge.is_some(),
                        shells.reach_off_the_card(),
                    )
                },
                stands,
            );
            let (img_w, img_h) = (art_size.x, art_size.y);
            let card_box = stands(art_size);
            let slip_h = sheet.y;
            // How far a sheet wider than the card stands out on either side.
            let slip_over = (sheet.x - card_box.x).max(0.0) / 2.0;
            // The panel is the picture plus its six pixels of padding on
            // every side, the sheet under it when there is one, and the
            // hint's room when it wears one.
            let panel = card_box
                + Vec2::splat(12.0)
                + Vec2::new(2.0 * slip_over, slip_h + keys_h + impact_h);
            let reach = edge
                .as_ref()
                .map_or(0.0, |row| row.reach(img_w))
                .max(badge.as_ref().map_or(0.0, |_| badge_reach(img_w)));
            // And the plate, where the print cannot say the numbers (the
            // owner, 25.09): beside the printed box over the black border,
            // so a little of it hangs past the card's right edge. The panel
            // is placed as one that much wider, and the clip lets it out.
            let plate_over = if plate.is_some() {
                plate_reach(img_w)
            } else {
                0.0
            };
            // And the shells it wears on the felt (the PM, 25.09), from the
            // door the table asks: a border's foot off every edge. The panel
            // is placed as one that much bigger all round, and the clip lets
            // them out as far.
            let mut shell = shell_reach(img_w, shells);
            // On a rotated print the edge can be at a side or the foot.
            if reading.rest != 0 {
                shell[0] = shell[0].max(reach);
            }
            let [shell_side, shell_top] = shell;
            let place = if let (Some(room), Some(dialog)) = (beside, dialog) {
                let corner = Vec2::new(shell_side, reach.max(shell_top));
                let past = Vec2::new(shell_side.max(plate_over), shell_side);
                room.place(corner + panel + past, anchor, dialog) + corner
            } else {
                place_around(anchor, panel, window, keep_out, [reach, plate_over], shell)
            };
            let standing = shells.standing();
            let image = match key {
                // Always ask for the full-size art, even when the stopgap is
                // what gets drawn — asking is what starts the fetch, and a
                // preview that settled for `Small` would never sharpen.
                Some(key) => {
                    let full = textures.get(key, statics, &assets);
                    match stopgap {
                        Some(small) => textures.get(small, statics, &assets),
                        None => full,
                    }
                }
                None => textures.card_back(),
            };
            let visual = spawn_card_art(
                &mut commands,
                lang,
                image,
                built.as_ref(),
                img_w,
                img_h,
                crate::face::Detail::Full,
                &fonts,
                {
                    // `shown`, not `key`: the look is the cache key for the
                    // material, and one naming the full-size art while the
                    // handle beside it holds the stopgap would hand the same
                    // material two different textures on consecutive frames.
                    // The sweep is the preview's own, keyed on the panel
                    // having *opened*: the permanent may have been on the
                    // table since turn one, and the thing that is new is the
                    // player looking at it.
                    let sweep =
                        hovered.and_then(|id| motion.sheen.of(id, crate::sheen::Surface::Preview));
                    match shown {
                        Some(shown) => {
                            CardLook::art(shown, finish_of(statics, Some(shown))).with_sweep(sweep)
                        }
                        None => CardLook::back(FinishTreatment::Plain).with_sweep(sweep),
                    }
                },
                cards.as_mut(),
                &faces.widths,
            );
            if let Some(seat) = hidden {
                commands
                    .entity(visual)
                    .insert(crate::event_cosmetics::HiddenPreview(seat));
            }
            // The preview comes up from what it describes and is the same
            // preview across a rebuild (`pop`): spawned at the pose its
            // opening has reached, never at full size for a frame first.
            let rise = PreviewRise {
                toward: toward(anchor, place, panel),
                lean: Vec2::ZERO,
            };
            let still = prefs.all().reduce_motion;
            let open = motion.preview.as_deref_mut().map_or(1.0, |pop| {
                pop.stand(
                    PreviewSubject {
                        object: hovered,
                        art: key,
                    },
                    !stood.is_empty(),
                    still,
                )
            });
            previewed = true;
            // Two nodes, since the hint stands under the card and is no part
            // of what casts the shadow: the preview's place and movement are
            // the outer one's, the bubble inside it is the card held up.
            let tooltip = commands
                .spawn((
                    PreviewBounds,
                    rise,
                    rising(open, rise),
                    Node {
                        position_type: PositionType::Absolute,
                        top: px(place.y),
                        left: px(place.x),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        border_radius: preview_radius(img_w),
                        ..default()
                    },
                    // The held reader can stand over the hand. Its footer
                    // stays opaque even above the brightest seat details.
                    BackgroundColor(if held {
                        palette::PANEL.with_alpha(1.)
                    } else {
                        Color::NONE
                    }),
                    ZIndex(Z_PREVIEW),
                    Pickable::IGNORE,
                ))
                .id();
            let bubble = commands
                .spawn((
                    PreviewShade,
                    Node {
                        padding: UiRect::all(px(PREVIEW_PAD)),
                        // A column, because the bubble is a card and — when
                        // the pointer is on the stack — a sheet under it.
                        flex_direction: FlexDirection::Column,
                        // A sheet wider than the card stands out on both
                        // sides of it alike.
                        align_items: AlignItems::Center,
                        border_radius: preview_radius(img_w),
                        overflow: Overflow::clip(),
                        overflow_clip_margin: OverflowClipMargin::padding_box()
                            .with_margin(reach.max(plate_over).max(shell_side).max(shell_top)),
                        ..default()
                    },
                    // Transparent, like the hand zone under it and for the
                    // same reason: the preview is a *card* held up to the
                    // light, and it was drawn as a card inside a dark tile
                    // six pixels bigger on every side. The padding stays —
                    // it is the gap the shadow needs in order to read as a
                    // shadow rather than as a rim — and the card's own alpha
                    // cut keeps the scan's white corners off the screen.
                    BackgroundColor(Color::NONE),
                    shade(height(open)),
                    Pickable::IGNORE,
                    children![(
                        // Resize handle, bottom right — of the *card*, which
                        // is not the bottom of the bubble once a sheet hangs
                        // under it. It resizes the picture, so it stays on
                        // the picture's corner rather than landing in the
                        // middle of a sentence.
                        PreviewResize,
                        Node {
                            // Nothing but a mouse takes hold of it.
                            display: if held || by_pad.is_some() {
                                Display::None
                            } else {
                                Display::Flex
                            },
                            position_type: PositionType::Absolute,
                            right: px(4.0 + slip_over),
                            bottom: px(4.0 + slip_h + impact_h + keys_h - hint_h),
                            padding: UiRect::all(px(4)),
                            border_radius: btn_radius(),
                            ..default()
                        },
                        BackgroundColor(palette::PANEL),
                        children![(
                            Text::new(glyph::EXPAND.to_string()),
                            icon_tf(&fonts, 11.0),
                            TextColor(palette::MUTED),
                        )],
                    ),],
                ))
                .id();
            commands.entity(tooltip).add_child(bubble);
            // Every card can be turned over with shift. The frame holds both
            // sides and the turn, so the shape of the tree does not depend on
            // the card — what differs is only what is *on* the far side: the
            // second face of a double-faced printing, or the printed back,
            // which is what a card looks like from behind and what everyone
            // else at the table is looking at while you hold it.
            let frame = commands
                .spawn((
                    crate::flip::Flip {
                        reading,
                        ..default()
                    },
                    crate::flip::rest_transform(reading),
                    Node {
                        width: px(img_w),
                        height: px(img_h),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            if let Some(id) = hovered {
                commands.entity(frame).insert(crate::touch::ReadSide(id));
            }
            commands.entity(visual).insert((
                crate::flip::Side::Front,
                Visibility::Inherited,
                face_node(img_w, img_h),
            ));
            // A card that turns in the plane must not be cut to its upright
            // box: Bevy clips to a node's box as laid out, unturned.
            if reading != crate::flip::Reading::UPRIGHT {
                super::preview::unclip(&mut commands, visual);
            }
            commands.entity(frame).add_child(visual);
            // A card read by rotating has no back to turn to: the owner's
            // rule for a card with two faces on its front (13.10.2026).
            if reading.over {
                let (art, look) = match reverse {
                    Some(back) => (
                        textures.get(back, statics, &assets),
                        CardLook::art(back, finish_of(statics, Some(back))),
                    ),
                    // No corner on the back: power, toughness and counters
                    // are printed on the face and a card lying face down
                    // shows none of them.
                    None => (textures.card_back(), CardLook::back(FinishTreatment::Plain)),
                };
                let far = spawn_card_art(
                    &mut commands,
                    lang,
                    art,
                    None,
                    img_w,
                    img_h,
                    crate::face::Detail::Full,
                    &fonts,
                    look,
                    cards.as_mut(),
                    &faces.widths,
                );
                if !has_back
                    && let Some(owner) =
                        hovered.and_then(|id| crate::event_cosmetics::visible_owner(view, id))
                {
                    commands
                        .entity(far)
                        .insert(crate::event_cosmetics::HiddenPreview(owner));
                }
                commands.entity(far).insert((
                    crate::flip::Side::Back,
                    // Hidden until the turn passes the quarter, where the
                    // card is edge-on and the swap cannot be seen.
                    Visibility::Hidden,
                    face_node(img_w, img_h),
                ));
                if reading != crate::flip::Reading::UPRIGHT {
                    super::preview::unclip(&mut commands, far);
                }
                commands.entity(frame).add_child(far);
            }
            // The shells, the wave and the border, hang off the frame for the
            // badge's reason below, and are laid before the card's own
            // objects: on the table they lie under the strip, the plate and
            // the badge too.
            for look in standing {
                spawn_shell(&mut commands, &mut surfaces, frame, look, img_w, img_h);
            }
            if let Some(edge) = edge {
                edge.spawn(&mut commands, frame, img_w);
            }
            // The badge hangs off the frame and not off the face, whose node
            // clips to the card: it is one side's, so it turns with the front
            // and is hidden with it at the quarter turn.
            if let Some(material) = badge {
                let [x0, y0, x1, y1] =
                    baylee_client_core::cardplate::badge_quad_rect(crate::badgemat::PREVIEW);
                let down = img_h / baylee_client_core::cardrail::CARD_TALL;
                let node = commands
                    .spawn((
                        MaterialNode(material),
                        crate::flip::Side::Front,
                        Visibility::Inherited,
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(x0 * img_w),
                            top: px(y0 * down),
                            width: px((x1 - x0) * img_w),
                            height: px((y1 - y0) * down),
                            ..default()
                        },
                    ))
                    .id();
                commands.entity(frame).add_child(node);
            }
            // A constructed face already states the current P/T.
            if let Some(words) = plate
                && built.is_none()
                && let Some(material) = surfaces.plate(words)
            {
                let kind = words.word >> baylee_client_core::cardplate::KIND_SHIFT;
                let [x0, y0, x1, y1] = crate::platemat::preview_quad(kind);
                let down = img_h / baylee_client_core::cardrail::CARD_TALL;
                let node = commands
                    .spawn((
                        MaterialNode(material),
                        crate::flip::Side::Front,
                        Visibility::Inherited,
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(x0 * img_w),
                            top: px(y0 * down),
                            width: px((x1 - x0) * img_w),
                            height: px((y1 - y0) * down),
                            ..default()
                        },
                    ))
                    .id();
                commands.entity(frame).add_child(node);
            }
            // A card lying across stands in a landscape box, centred, and is
            // turned into it; any other in its own.
            if reading.lies_across() {
                let holder = commands
                    .spawn((
                        Node {
                            width: px(card_box.x),
                            height: px(card_box.y),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(holder).add_child(frame);
                commands.entity(bubble).add_child(holder);
            } else {
                commands.entity(bubble).add_child(frame);
            }
            // The preview is a *description of* the hovered card, so it must
            // never take the pointer from it. The frame above already ignores
            // the pointer — but `Pickable` does not inherit, and the card face
            // inside it is a UI node like any other, 308 by 430 of it. A board
            // card's preview is centred on the window, which is exactly where
            // a player's own lands sit, so hovering one dropped a pickable
            // panel over the very pointer that opened it. The card reported
            // `Out` on the next frame, the preview closed, the card reported
            // `Over`, and it blinked — the flicker reported on "my own mana
            // cards". It was found by photographing the table, not by reading
            // this code: an opponent's permanent behaved perfectly, because
            // the panel opens nowhere near the top of the felt.
            //
            // Standing still is the worse half. The grace window in
            // `pointer_hover` expires mid-oscillation, and the `Out` it
            // discards is the only one there will ever be: the card is out of
            // the hover map from then on, so every later `Out` names the panel
            // instead and matches no `CardVisual`. The hover latches on a card
            // the pointer left minutes ago.
            //
            // Recursive, because the face has children of its own and each
            // would take the pointer alone. The resize handle hangs off
            // `tooltip` rather than `frame`, so it stays pickable — which is
            // the whole reason those are two entities.
            commands
                .entity(frame)
                .insert_recursive::<Children>(Pickable::IGNORE);
            // The sheet, under the card and inside the same bubble — so the
            // two move together, are clipped together, and read as one thing
            // held up rather than as a panel that opened beside a panel.
            if let Some(effect) = impact {
                let info =
                    super::preview::impact::spawn(&mut commands, &fonts, effect, lang, card_box.x);
                commands.entity(bubble).add_child(info);
            }
            if let Some(slip) = slip {
                let sheet = super::slip::spawn(
                    &mut commands,
                    &slip,
                    runs,
                    sheet.x,
                    window.y,
                    &fonts,
                    surfaces.sheets.as_deref(),
                );
                commands.entity(bubble).add_child(sheet);
            }
            if let Some(guide) = guidance {
                let info = guide.spawn(&mut commands, &fonts, &faces.widths, card_box.x);
                commands.entity(bubble).add_child(info);
            }
            if let Some(note) = note {
                let words = note.text(lang);
                let note = super::preview_keys::note(&mut commands, &fonts, words, card_box.x);
                commands.entity(tooltip).add_child(note);
            }
            if let Some(turn) = turn {
                let hint = super::preview_keys::spawn(
                    &mut commands,
                    &fonts,
                    lang,
                    card_box.x,
                    turn,
                    large,
                    keeps.as_ref().map(|(sign, _)| sign.as_str()),
                );
                commands.entity(tooltip).add_child(hint);
            }
            crate::hud::add_child_if_alive(&mut commands, root, tooltip);
            // Over the end screen once it stands: its log's links open this
            // preview, and one drawn at the overlay's own rung is behind the
            // sheet the pointer is on. Everything below that hangs off the
            // preview stands with it.
            let over_the_finish = duel.ending().is_some();
            let lift = |commands: &mut Commands, node: Entity| {
                if over_the_finish {
                    commands
                        .entity(node)
                        .insert(GlobalZIndex(G_PREVIEW_OVER_FINISH));
                }
            };
            lift(&mut commands, tooltip);

            // What the preview stands in, with the card underneath a copy
            // once it stands beside it: the cards attached to it go beside
            // both.
            let mut taken = preview_taken(place, panel, plate_over, shell);

            // ---- the card underneath a copy ---------------------------
            //
            // The preview above draws what this permanent *is*: a Spark
            // Double wearing Llanowar Elves is a Llanowar Elves, corner mark
            // and all. That is backlog item 1, and it spends the one thing
            // the table used to say plainly — which piece of cardboard is
            // actually lying there. The mark says *that* it is a copy; this
            // says of what.
            //
            // It stands beside the preview rather than on the card. The
            // owner asked for it on the card, and that is a second texture
            // binding on `CardMaterial` and both card shaders — a material
            // change, and not one to make silently inside a pass about how
            // the table looks.
            //
            // Resolved from the view here rather than read off the board
            // model, for the same reason `cardmat::glow_of` reaches the
            // registry itself: this block already resolves everything else
            // about the hovered object, and two lookups that could disagree
            // would be two answers for one card. `CardGroup::original` is
            // the same judgement made once more, and it earns its place by
            // putting the picture in `required_images` — a hover has no
            // frame to spend fetching one.
            if let Some(under) = hovered.and_then(|id| view.object(id)).and_then(|o| {
                baylee_client_core::board::original_of(
                    o,
                    ArtSize::Normal,
                    crate::cardart::registry(),
                )
            }) {
                let thumb_w = beside_width(img_w, (1, 1), taken, window);
                let thumb_h = thumb_w * 88.0 / 63.0;
                let size = Vec2::new(thumb_w, thumb_h + CAPTION_H);
                let at = underneath_place(taken, size, window);
                taken = taken.union(Rect::from_corners(at, at + size));
                // The preview's own stopgap (above): the table's `Small`
                // picture until the `Normal` one has arrived, never a blank.
                let under = beside_art(under, &textures);
                let image = textures.get(under, statics, &assets);
                let card = spawn_card_art(
                    &mut commands,
                    lang,
                    image,
                    None,
                    thumb_w,
                    thumb_h,
                    crate::face::Detail::Compact,
                    &fonts,
                    // No corner and no glow: power, toughness and counters
                    // belong to the permanent on the table, and the
                    // permanent on the table is the big card. This is a
                    // picture of a printing.
                    CardLook::art(under, finish_of(statics, Some(under))),
                    cards.as_mut(),
                    &faces.widths,
                );
                commands.entity(card).insert(upward_shadow());
                let beside = commands
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(at.x),
                            top: px(at.y),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: px(2),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        ZIndex(Z_PREVIEW),
                        Pickable::IGNORE,
                        rise.beside(at, size, place, panel),
                        rising(open, rise.beside(at, size, place, panel)),
                        children![(
                            Text::new(Phrase::CardUnderneath.text(lang).to_string()),
                            tf(&fonts, 9.0),
                            TextColor(palette::MUTED),
                            Pickable::IGNORE,
                        )],
                    ))
                    .id();
                commands.entity(beside).add_child(card);
                // For the reason the preview itself is unpickable, and it is
                // the worse case here: this panel stands *beside* the
                // preview, which on a board card means directly over the
                // neighbouring permanent.
                commands
                    .entity(beside)
                    .insert_recursive::<Children>(Pickable::IGNORE);
                crate::hud::add_child_if_alive(&mut commands, root, beside);
                lift(&mut commands, beside);
            }

            // ---- the cards attached to it (#305) -----------------------
            //
            // On the table they lie under their host and peek out past it,
            // or, where the row leaves them no room to peek out whole, lie
            // flush under it and the host wears the attachment mark, which
            // says only how many. This says which: each as a small card, in
            // columns of two, captioned as the card underneath a copy is.
            // Each drawn as the preview draws a card: its art, or where it
            // has none (a Role is a token) its characteristics.
            let attached = hovered
                .and_then(|id| board.group(id))
                .map_or(&[][..], |group| group.attached.as_slice());
            if !attached.is_empty() {
                const GAP: f32 = 4.0;
                let rows = attached.len().min(2);
                let columns = attached.len().div_ceil(2);
                let thumb_w = beside_width(img_w, (columns, rows), taken, window);
                let thumb_h = thumb_w * 88.0 / 63.0;
                #[expect(clippy::cast_precision_loss)] // a handful of cards
                let size = Vec2::new(
                    columns as f32 * (thumb_w + GAP) - GAP,
                    rows as f32 * (thumb_h + GAP) - GAP + CAPTION_H,
                );
                let at = underneath_place(taken, size, window);
                let grid = commands
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: px(GAP),
                        ..default()
                    })
                    .id();
                for pair in attached.chunks(2) {
                    let column = commands
                        .spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: px(GAP),
                            ..default()
                        })
                        .id();
                    for group in pair {
                        // At the size it is drawn at now (report 29), not
                        // the table's thumbnail.
                        let key = group.art.map(|key| {
                            beside_art(
                                ImageKey {
                                    size: ArtSize::Normal,
                                    ..key
                                },
                                &textures,
                            )
                        });
                        let built = match key {
                            Some(_) => None,
                            None => {
                                preview_face(&faces, view, &textures, group.representative, None)
                            }
                        };
                        let image = match key {
                            Some(key) => textures.get(key, statics, &assets),
                            None => textures.card_back(),
                        };
                        let card = spawn_card_art(
                            &mut commands,
                            lang,
                            image,
                            built.as_ref(),
                            thumb_w,
                            thumb_h,
                            crate::face::Detail::Compact,
                            &fonts,
                            match key {
                                Some(key) => CardLook::art(key, finish_of(statics, Some(key))),
                                None => CardLook::back(FinishTreatment::Plain),
                            },
                            cards.as_mut(),
                            &faces.widths,
                        );
                        if let Some(owner) = view
                            .object(group.representative)
                            .and_then(crate::event_cosmetics::concealed)
                        {
                            commands
                                .entity(card)
                                .insert(crate::event_cosmetics::HiddenPreview(owner));
                        }
                        commands.entity(card).insert(upward_shadow());
                        commands.entity(column).add_child(card);
                    }
                    commands.entity(grid).add_child(column);
                }
                let beside = commands
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(at.x),
                            top: px(at.y),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: px(2),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        ZIndex(Z_PREVIEW),
                        PreviewAttached,
                        rise.beside(at, size, place, panel),
                        rising(open, rise.beside(at, size, place, panel)),
                        children![(
                            Text::new(Phrase::CardAttached.text(lang).to_string()),
                            tf(&fonts, 9.0),
                            TextColor(palette::MUTED),
                        )],
                    ))
                    .id();
                commands.entity(beside).add_child(grid);
                // Beside the preview is over the permanents next to the
                // hovered one, as the card underneath a copy is.
                commands
                    .entity(beside)
                    .insert_recursive::<Children>(Pickable::IGNORE);
                crate::hud::add_child_if_alive(&mut commands, root, beside);
                lift(&mut commands, beside);
            }

            // The speech-bubble tail, pointing down at the hovered card —
            // and only for a hand card, which is the only one the tail can
            // point *at*. A panel standing beside a permanent needs none: it
            // is already next to the thing it describes, and a caret aimed
            // down into the hand zone from there would name a card at random.
            if let PreviewAt::Hand(x) = anchor {
                let tail = commands
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            bottom: px(HAND_ZONE_H + 2.0),
                            left: px(x - 9.0),
                            ..default()
                        },
                        Pickable::IGNORE,
                        children![(
                            Text::new(glyph::CARET_DOWN.to_string()),
                            icon_tf(&fonts, 18.0),
                            TextColor(palette::PANEL_LIT),
                        )],
                    ))
                    .id();
                crate::hud::add_child_if_alive(&mut commands, root, tail);
                lift(&mut commands, tail);
            }
        }
    }

    // The preview that stood before this rebuild: replaced by the one just
    // drawn, or, where the pointer has left, sent on its way (`pop::leave`).
    if previewed {
        for (node, _) in stood {
            commands.entity(node).try_despawn();
        }
    } else {
        let animated = motion.preview.is_some() && !prefs.all().reduce_motion;
        if let Some(pop) = motion.preview.as_deref_mut() {
            pop.fall();
        }
        leave(&mut commands, stood, &tree.resize, animated);
    }

    // ---- the stack (left of the rail, when non-empty) --------------------
    //
    // And not once the game is over, which is the rule the prompt bar keeps
    // six hundred lines above and for the same reason. The owner pressed
    // "concede" with one of Sheoldred's triggers still on the stack, and the
    // end screen came up with that trigger drawn beside it — an entry whose
    // whole job is to say something is about to happen, in a game where
    // nothing will. `Duel::ending` names three readers in its own doc (the
    // veil, the end screen, the prompt bar); this panel is the fourth, and
    // nobody had connected it.
    if let (false, false, Some(statics)) = (
        duel.ending().is_some(),
        board.stack.is_empty(),
        duel.told_statics(),
    ) {
        // The window is in the revision, so one crossing a phone's height
        // rebuilds the sentence's box at its other height.
        #[allow(clippy::cast_precision_loss)] // a window's size in pixels
        let window = Vec2::new(canvas.0 as f32, canvas.1 as f32);
        let text_lines = super::stack::text_lines(window.y);
        // Where it stands, and on a phone its compact shape; the drawer's
        // part `fold_the_stack` keeps up to date every frame.
        let room = super::stack::room_for(
            window,
            (
                duel.hand_shown,
                super::stack::strip_right(tree.players_strip.iter()),
            ),
            settings.stack_panel_at,
            0.0,
        );
        let stack = spawn_stack_panel(
            &mut commands,
            duel.stack_selected,
            (&prefs.all().recall, &duel.recall.session),
            stack_scroll,
            (full_height, text_lines, room),
            lang,
            board,
            view,
            statics,
            (duel.reader(), duel.watching),
            &super::stack::Picks {
                hovered: lit,
                selected: &selected,
                selectable: &selectable,
            },
            &mut textures,
            &assets,
            &fonts,
            &faces,
            cards.as_mut(),
        );
        crate::hud::add_child_if_alive(&mut commands, root, stack);
    }

    // ---- the zone browser ------------------------------------------------
    //
    // Drawn here until the owner reported it flickering under the pointer,
    // and the report was about this system rather than about the dialog:
    // `hovered` is in the gate above, so every pointer move that changed
    // which object was under the cursor despawned the whole tree — and the
    // dialog is a hundred rows the pointer moves *across*. It is
    // `tray::sync_tray` now, with `tray::TrayRevision` counting the things
    // the dialog actually draws from, none of which is a hover.
}
