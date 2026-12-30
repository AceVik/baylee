//! The rebuild: `sync_ledge`.

#[allow(clippy::wildcard_imports)] // the ledge's shared vocabulary
use super::*;
use baylee_client_core::prefs::Action;

/// What the shelf asks the rest of the client.
type Aside<'w> = (
    Option<Res<'w, crate::outside::ChatNews>>,
    crate::pad::InHand<'w>,
);

/// Builds what stands on the shelf, when what is written on it changes.
///
/// After `sync_overlay`, because the shelf it fills is spawned there — and
/// the emptiness check below is what makes that ordering a preference rather
/// than a requirement: a shelf that has just been built afresh is filled even
/// when nothing in the revision moved.
#[allow(clippy::too_many_lines)] // one retained-UI rebuild, sectioned by comments
#[allow(clippy::too_many_arguments)]
pub fn sync_ledge(
    mut commands: Commands,
    duel: Res<Duel>,
    mut revision: ResMut<LedgeRevision>,
    mut layout: ResMut<LedgeLayout>,
    shelf: Query<(Entity, Option<&Children>), With<LedgeShelf>>,
    // Two exemptions from the rebuild below, and one query for both: the
    // pool's column, which outlives a rebuild so a mana can be drawn arriving
    // (`ledge/pool.rs`), and the two casts, which are spawned with the shelf
    // and never change.
    retained: Query<(), Retained>,
    fonts: Res<UiFonts>,
    settings: Res<crate::settings::ClientSettings>,
    prefs: Res<crate::prefs::Prefs>,
    texts: Res<crate::cardtext::CardTexts>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    input: Option<Res<crate::shellkit::InputClass>>,
    (chat_news, hand): Aside,
) {
    let Ok((shelf, standing)) = shelf.single() else {
        return;
    };
    let lang = Lang::of(&settings.lang);
    // A finished game is the one question this shelf does not answer: who won
    // is the end screen's whole subject, set at four times the size. The
    // column simply empties — see `sync_overlay`'s own note, which this is
    // the other half of.
    let over = duel.ending().is_some();
    let waiting = !duel.is_my_turn_to_act();
    let elsewhere = duel.browser.answers_here(duel.interaction.as_ref())
        || crate::hud::dungeonmap::answers_here(&duel);
    // Under a decision sheet the question is the sheet's head, and the shelf
    // under it is the sheet's foot: its answers, without the sentence again.
    // A replay asks nothing, and the transport bar stands in the middle
    // (`replay_bar`): no sentence under it.
    let controls = Controls::of(&duel, input.as_deref(), ui.as_deref());
    // A phone's bar tells the fight where it would say whose turn it is.
    let fight = (controls.phone && duel.answering().is_none())
        .then(|| super::drawer::fight_in_the_bar(&duel, lang, &texts))
        .flatten();
    let threatened = fight.as_ref().is_some_and(|(_, threatened)| *threatened);
    let prompt = if super::drawer::sheet_asked(&duel) || duel.replay.is_some() {
        None
    } else if let Some((said, _)) = fight {
        Some(said)
    } else {
        shelf_headline(&duel, lang, &texts)
    };
    let window_w = self::window_w(&windows, ui.as_deref());
    let pad = hand.signs();
    let doors = tray::Doors::of(&duel, chat_news.as_deref()).sized(controls, window_w);
    // Both spectator choices are local. Changes in a survivor's stack,
    // priority, clock or decision between press and release must not replace
    // the UI entity that owns the click.
    let next = if duel.my_seat_eliminated() {
        LedgeRevision {
            pad,
            over,
            prompt,
            threatened,
            error: duel.last_error.clone().filter(|_| !over),
            link_note: duel.link_note.filter(|_| !over),
            waiting: true,
            menu_open: duel.game_menu,
            lang: Some(lang),
            window_w,
            controls,
            doors,
            ..default()
        }
    } else {
        LedgeRevision {
            pad,
            chosen_index: duel
                .interaction
                .as_ref()
                .and_then(baylee_client_core::Interaction::chosen_index),
            decision_id: duel
                .interaction
                .as_ref()
                .and_then(baylee_client_core::Interaction::decision_id),
            whole: super::whole::pile(&duel).filter(|_| controls.gestures),
            can_undo: controls.phone
                && duel
                    .interaction
                    .as_ref()
                    .is_some_and(baylee_client_core::Interaction::can_undo),
            hand_order: duel.hand_order,
            seq: duel.board.as_ref().map(|b| b.seq),
            over,
            prompt,
            threatened,
            error: duel.last_error.clone().filter(|_| !over),
            link_note: duel.link_note.filter(|_| !over),
            clock: duel.clock.shown().is_some() && !over,
            waiting,
            elsewhere,
            selected: duel
                .interaction
                .as_ref()
                .map_or_default(|i| i.selected().collect()),
            selected_players: duel
                .interaction
                .as_ref()
                .map_or_default(|i| i.selected_players().collect()),
            declared: duel
                .interaction
                .as_ref()
                .map_or(0, baylee_client_core::Interaction::declared),
            armed: duel.armed.clone(),
            staged: duel.pay_staged.clone(),
            suggestion: if duel.drafting() {
                duel.owed_plan.clone()
            } else {
                None
            },
            cast_menu: duel.cast_menu.is_some() && !over,
            holdable: duel.can_hold_for_stack(),
            can_offer_draw: duel.can_offer_draw(),
            concede_armed: duel.concede_armed,
            menu_open: duel.game_menu,
            priority_held: duel.priority_held(),
            autopilot: duel.autopilot.is_some(),
            lang: Some(lang),
            // Compared in place below and cloned only for a rebuild: a keymap is
            // a map of lists, and copying it to compare it was ~70 allocations
            // on every frame of a table at rest.
            keys: None,
            window_w,
            controls,
            replay: duel.replay.is_some(),
            doors,
            recall: duel.recall_face(&prefs.all().recall),
        }
    };
    // The second half of the gate is what covers a shelf that was spawned
    // afresh with the revision still describing the tree before it. Everything
    // spawned *with* the shelf is exempt from the rebuild below and is
    // therefore also not evidence that the rebuild has run, so the question is
    // whether anything else is standing there.
    let filled = standing.is_some_and(|c| c.iter().any(|child| retained.get(child).is_err()));
    // The stored keymap is lifted out for the comparison and put back, past
    // change detection: comparing is not a rebuild.
    let kept = revision.bypass_change_detection().keys.take();
    let same = *revision == next && kept.as_ref() == Some(prefs.keymap());
    revision.bypass_change_detection().keys = kept;
    if same && filled {
        return;
    }
    *revision = LedgeRevision {
        keys: Some(prefs.keymap().clone()),
        ..next
    };

    for child in standing.into_iter().flatten() {
        // Everything the shelf was not spawned with. The two casts are
        // exempt because they are the shelf's own elevation and answer to
        // nothing this system knows about. The mana pool used to be the third
        // and is no longer a child of this node at all — see `ledge/pool.rs`,
        // which says why it had to outlive this rebuild long before it became
        // a strip: mana arrives and is spent *inside* one question, and §4.1
        // wants that drawn arriving.
        if retained.get(*child).is_err() {
            commands.entity(*child).try_despawn();
        }
    }

    let orders = tools::orders(&duel, window_w, controls);
    // A phone's stands beside the hand itself.
    if !controls.phone {
        let hand = tools::spawn(
            &mut commands,
            &fonts,
            lang,
            controls,
            &orders,
            duel.hand_order,
        );
        crate::hud::add_child_if_alive(&mut commands, shelf, hand);
    }

    // The middle is built first because it is the only one that knows how
    // wide it is, and how wide it is decides the arrangement of all three.
    let mut answers = answers_in(
        &duel,
        lang,
        (over, waiting, elsewhere),
        Some((&texts, &prefs.all().recall)),
    );
    // On a phone one control skips, by how long it is held; it stands with
    // the tools ([`tray`]).
    let skips = controls.phone && {
        let before = answers.len();
        answers.retain(|(says, _)| *says != Says::Answer(PromptAction::SkipTurn));
        answers.len() < before
    };
    if controls.phone
        && !elsewhere
        && !waiting
        && !over
        && let Some((id, cost)) = crate::planeworld::offer(&duel)
    {
        answers.push((
            Says::Command(super::MenuAction::RollPlanarDie(id, cost)),
            crate::planeworld::roll_label(lang, cost),
        ));
    }
    let answers = answers;
    layout.skips = skips;
    // A payment being drafted — an armed deed that taps for its mana, or an
    // open window — is answered on one row of its own, whoever it is for
    // (`ledge/payrow.rs`), in place of the armed row and the window's
    // answers. A cast's chooser standing over it keeps the shelf empty.
    let pay = if over || waiting || duel.cast_menu.is_some() {
        None
    } else {
        PayRow::of(&duel, lang)
    };
    let narrow = window_w < NARROW_PAY;
    let armed = duel
        .armed
        .as_ref()
        .filter(|_| !over && pay.is_none())
        .and_then(|a| super::overlay::armed_label(&duel, lang, a));
    let sentence = revision
        .link_note
        .map(|note| (note.text(lang), true))
        .or_else(|| {
            revision
                .error
                .as_ref()
                .map(|refusal| (refusal.text(lang), true))
        })
        // An armed card says what it is about to do on the button itself, so
        // the question above it would be the same sentence a second time —
        // §6: the shelf never shows two sentences, and the armed row is the
        // one state that takes the sentence away rather than replacing it.
        //
        // A running hold replaces it instead, and that is the whole of §4.4:
        // "why is nobody asking me?" is a question about the middle, so it is
        // answered in the middle, where the question would have been.
        .or_else(|| {
            if holding(&duel, over, waiting) {
                Some((Phrase::HoldingPriority.text(lang).to_string(), false))
            } else {
                let said = revision.prompt.clone();
                said.map(|text| (text, revision.threatened))
            }
            .filter(|_| armed.is_none())
        });
    // Beside the pay row the sentence names what is being paid for, in the
    // soft ink of a label — the row says the rest in symbols, and how to
    // correct it in its capsule's hint. A payment that names nothing (a
    // miracle's cost, a ward) has no sentence: the question before its
    // window named it, and the window's long one ran over the hand's tools
    // at 1440 px (live QA, 09.12.2026). A refusal still takes the place, as
    // it does over any answer.
    let refused = revision.link_note.is_some() || revision.error.is_some();
    let sentence = match (&pay, sentence) {
        (Some(_), Some((text, true))) if refused || !revision.threatened => Some((text, true)),
        // Pay would end the game: in words, for a finger too.
        (Some(pay), _) if pay.takes_the_last_life() => {
            Some((Phrase::PayLifeLast.text(lang).to_string(), true))
        }
        // A Phyrexian symbol nothing pays yet is the player's to settle.
        (Some(pay), _) if pay.asks_for_life() => {
            Some((Phrase::PhyrexianOpen.text(lang).to_string(), false))
        }
        (Some(_), _) => paid_for(&duel).map(|name| (name, false)),
        (None, sentence) => sentence,
    };

    let caps = if let Some(pad) = pad {
        // The payment's row and an armed deed are two buttons, go and back.
        if pay.is_some() || armed.is_some() {
            let back = duel.armed.is_some().then_some(Action::Cancel);
            signs_for(pad, [Some(Action::Confirm), back])
        } else {
            let held = duel.priority_held();
            signs_for(pad, answers.iter().map(|(says, _)| action_of(says, held)))
        }
    } else if controls.gestures {
        Vec::new()
    } else if let Some(pay) = pay.as_ref() {
        // The confirm keys answer the row as they answered what it replaced:
        // `Primary`/`Cancel` an armed deed's, the window's own confirm a
        // window's.
        if matches!(pay.primary, Says::Command(_)) {
            keys_for(&prefs, &[], true, false)
        } else {
            let mut caps = keys_for(
                &prefs,
                &[(Says::Answer(PromptAction::Confirm), String::new())],
                false,
                false,
            );
            caps.push(None);
            caps
        }
    } else if armed.is_none() && duel.writes_into_a_chooser() {
        keys_beside_a_box(&prefs, &answers, duel.priority_held())
    } else {
        keys_for(&prefs, &answers, armed.is_some(), duel.priority_held())
    };
    let caps_w: f32 = caps.iter().flatten().map(|c| cap_width(c) + CAP_GAP).sum();
    let (clock, clocked) = clock_placement(
        &duel,
        revision.clock,
        armed.is_some() || pay.is_some(),
        &answers,
    );
    let mid = if let Some(pay) = pay.as_ref() {
        mid_width(sentence.as_ref().map(|(t, _)| t.as_str()), clock, &[], &[])
            + pay.width(narrow, lang)
    } else {
        mid_width(
            sentence.as_ref().map(|(t, _)| t.as_str()),
            clock,
            &answers,
            &caps,
        )
    };
    let left = tools::reserved(orders.len(), controls);
    let right = doors.reserved(controls);
    #[allow(clippy::cast_precision_loss)]
    let window = window_w as f32;
    let columns = baylee_client_core::ledge::Columns { left, mid, right };
    let mut arrangement = baylee_client_core::ledge::arrange(window, columns, caps_w);
    // Finger-sized answers stand over the shelf, where there is room for what
    // a controller's buttons take. Fingers alone have no caps to draw.
    let capped = arrangement.density.shows_keycaps() || controls.gestures;
    // The last rung has no room for the sentence on one line. It has it on
    // two then, in what the answers leave of the room between the ends.
    let two_lines = (arrangement.density == baylee_client_core::ledge::Density::Split
        && !controls.gestures)
        .then(|| {
            let gap = baylee_client_core::ledge::COLUMN_GAP;
            let room = window - left - right - 2.0 * gap;
            arrangement.mid_x = left + gap + room / 2.0;
            room - (mid - caps_w)
        });
    // The drawer stands over the question, so it has to be told where the
    // question ended up. Written here rather than read from the node, because
    // a `Node`'s padding is bevy_ui's to lay out and would be a frame stale by
    // the time anything read it back.
    layout.window_w = window_w;
    layout.controls = if controls.phone || !answers.is_empty() || pay.is_some() || armed.is_some() {
        controls
    } else {
        Controls::default()
    };
    let sheet = super::drawer::sheet_asked(&duel);
    let room = controls::Room::between(left, right, window);
    layout.mid_x = if controls.phone {
        window / 2.
    } else if layout.controls.gestures {
        room.middle(if sheet { controls.panel_width() } else { 0. })
    } else {
        arrangement.mid_x
    };

    // Two, not three. The left column is gone: the mana pool hangs off the
    // shelf's left end as a strip of its own now, a child of the overlay's
    // root rather than of this node. See `ledge/pool.rs`.
    let columns = [
        column_node(Side::Mid(arrangement.mid_x, window_w)),
        column_node(Side::Right),
    ]
    .map(|node| commands.spawn(node).id());
    crate::hud::add_children_if_alive(&mut commands, shelf, &columns);

    if !controls.phone {
        ways_out(&mut commands, &fonts, lang, columns[1], &revision);
    }

    let middle = layout
        .controls
        .middle(&mut commands, columns[0], room, sheet);
    let rail = controls.phone.then(|| {
        let step = super::steps::chip_w(lang) + crate::shellkit::phone::GAP;
        super::rail::Rail::spawn(&mut commands, middle, step)
    });
    let asks = rail.map_or(middle, |rail| rail.question);

    // Left of the sentence, because a clock is read before the words it is
    // about. It is built here and written by `count_down_the_decision`, which
    // is why it starts empty: one frame with no digits is invisible, and a
    // revision that carried the digits would rebuild the shelf once a second.
    //
    // Only where no button on the row is what the clock presses: otherwise
    // the seconds are in that button (#258), and one number is drawn once.
    if clock == Clock::Beside {
        let cell = commands
            .spawn((
                DecisionClockLabel,
                BesideTheQuestion,
                Text::default(),
                // A readout and not prose, so the shelf's own bold rather
                // than the slant the question is written in. Its ink is
                // `count_down_the_decision`'s: soft while the clock is calm,
                // and turning at the two moments `Cue::ClockLow` sounds at,
                // because since the number is always on (owner, 08.10.2026)
                // its appearing no longer marks the last minute.
                super::tf_bold(&fonts, SENTENCE_PT),
                TextColor(palette::LEDGE_SOFT),
                Node {
                    width: px(clock_width()),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(asks).add_child(cell);
    }

    let shows_sentence = arrangement.density.shows_sentence()
        || arrangement.density == baylee_client_core::ledge::Density::Split;
    if let Some((text, alarming)) = sentence.filter(|_| shows_sentence) {
        // `LEDGE_SOFT` and not `DIALOG_SOFT`: this sentence stands on the
        // shelf's own ground, which is no longer opaque. The constant says
        // what that costs and why it is only for ink standing here.
        let ink = if alarming {
            palette::DANGER
        } else if waiting || pay.is_some() {
            palette::LEDGE_SOFT
        } else {
            palette::DIALOG_INK
        };
        let size = two_lines.map_or(layout.controls.size(SENTENCE_PT), |_| TWO_LINE_PT);
        let whole = text;
        let text = rail.map_or(whole.as_str(), |rail| {
            rail.asks(&mut commands, &fonts, controls, &whole)
        });
        let line = self::sentence(&mut commands, &fonts, text, size, ink);
        layout.controls.hold_sentence(&mut commands, line, text);
        if let Some(over) = two_lines {
            let room = super::text_width(text, SENTENCE_PT, false) + over;
            self::on_two_lines(&mut commands, line, room);
        }
        commands.entity(asks).insert_children(0, &[line]);
    }

    let row = rail.map_or_else(
        || {
            let row = commands
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(baylee_client_core::ledge::BUTTON_GAP),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(middle).add_child(row);
            row
        },
        |rail| rail.send,
    );
    // Where what declines or takes back stands: a phone's other thumb.
    let back = rail.map_or(row, |rail| rail.back);
    if let Some(pile) = revision.whole {
        let all = super::whole::button(&mut commands, &fonts, lang, controls, pile);
        commands.entity(row).add_child(all);
    }
    if controls.phone && revision.can_undo {
        let undo = super::rail::undo(&mut commands, &fonts, lang, controls, revision.decision_id);
        commands.entity(back).add_child(undo);
    }

    if let Some(pay) = pay.as_ref() {
        let cap = |at: usize| caps.get(at).and_then(Option::as_deref).filter(|_| capped);
        spawn_pay_row(
            &mut commands,
            &fonts,
            lang,
            (row, back),
            pay,
            [cap(0), cap(1)],
            narrow,
            controls,
            duel.interaction
                .as_ref()
                .and_then(baylee_client_core::Interaction::decision_id),
        );
    } else if let Some(words) = armed {
        // The armed card replaces the answers rather than joining them: the
        // first button *is* the answer, and the second is the way back.
        let rows = (row, back);
        armed_row(&mut commands, &fonts, lang, &caps, rows, &words, controls);
    } else {
        // What sends comes first and stands at a phone's right thumb.
        let ordered: Vec<usize> = if controls.phone {
            (0..answers.len()).rev().collect()
        } else {
            (0..answers.len()).collect()
        };
        // Another target is no answer: under a thumb it does not look like
        // the one that sends.
        let aims = |says: &Says| matches!(says, Says::Answer(PromptAction::AimNext));
        let lead = usize::from(controls.phone && answers.first().is_some_and(|(s, _)| aims(s)));
        for i in ordered {
            let (says, label) = &answers[i];
            let row = if super::rail::goes_back(*says) {
                back
            } else {
                row
            };
            let cap = caps.get(i).and_then(Option::as_deref).filter(|_| capped);
            // Only the first answer and the invitation to watch use the
            // candle. An unrelated command such as ReleaseHold never does.
            let weight = match says {
                Says::Command(super::MenuAction::ReleaseHold) => Weight::Ghost,
                Says::Command(super::MenuAction::KeepWatching) => Weight::Candle,
                // "Don't" and "stop" stand first where nothing is picked,
                // and are not what the confirm key sends.
                Says::Answer(PromptAction::No | PromptAction::StopRemembered) => Weight::Secondary,
                Says::Answer(PromptAction::Remember) => {
                    let button = super::remember::remember(
                        &mut commands,
                        &fonts,
                        lang,
                        controls,
                        (label.as_str(), cap),
                        revision.recall.remembers(),
                    );
                    commands.entity(row).add_child(button);
                    continue;
                }
                Says::Answer(_) if i == lead => Weight::Candle,
                Says::Answer(_) | Says::Command(_) => Weight::Secondary,
            };
            let button = controls.answer(&mut commands, &fonts, label, weight, cap);
            match *says {
                Says::Answer(action) => {
                    commands.entity(button).insert(PromptButton {
                        action,
                        decision_id: duel
                            .interaction
                            .as_ref()
                            .and_then(baylee_client_core::Interaction::decision_id),
                    });
                }
                Says::Command(action) => {
                    if let Some(mark) = match action {
                        super::MenuAction::ToggleGrantedActions => Some(super::glyph::HOURGLASS),
                        super::MenuAction::KeepWatching => Some(super::glyph::EYE),
                        _ => None,
                    } {
                        let icon = commands
                            .spawn((
                                Text::new(mark.to_string()),
                                super::icon_tf(&fonts, 13.0),
                                TextColor(weight.colours().2),
                                Pickable::IGNORE,
                            ))
                            .id();
                        commands.entity(button).add_child(icon);
                    }
                    commands.entity(button).insert(super::MenuButton { action });
                }
            }
            if clocked == Some(*says) {
                let (_, _, ink) = weight.colours();
                let seconds = button_clock(&mut commands, &fonts, ink);
                commands.entity(button).add_child(seconds);
            }
            commands.entity(row).add_child(button);
        }
    }
    if let Some(rail) = rail {
        super::rail::reach_the_corner(&mut commands, rail.send);
    }
}

/// How wide the shelf is, in the units it is laid out in.
#[allow(clippy::cast_possible_truncation)] // whole pixels are what it is told by
pub(super) fn window_w(windows: &Query<&Window>, ui: Option<&UiScale>) -> i32 {
    crate::hud::scale::window_space(windows, ui).map_or(1200, |w| w.x as i32)
}
