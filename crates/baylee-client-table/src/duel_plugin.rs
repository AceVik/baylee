//! The duel's plugin: its configuration, its system sets and the schedules it installs.

#[allow(clippy::wildcard_imports)] // the parent's own vocabulary
use super::*;

/// How the duel is configured when it opens.
#[derive(Resource, Clone, Debug)]
pub struct DuelConfig {
    /// Texture budget in bytes.
    pub texture_budget: usize,
    /// Whether to draw the debug overlay.
    pub debug_overlay: bool,
}

impl Default for DuelConfig {
    fn default() -> Self {
        Self {
            texture_budget: textures::default_budget_bytes(),
            debug_overlay: false,
        }
    }
}

/// System sets, so an embedding application can order its own work around the
/// duel's without depending on individual system names.
#[derive(SystemSet, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DuelSet {
    /// Draining the host and rebuilding the board model.
    Sync,
    /// Turning input into actions.
    Input,
    /// Updating the scene and the overlay.
    Present,
}

/// The duel client, as a plugin.
#[derive(Default)]
pub struct DuelPlugin {
    /// Configuration applied on insert.
    pub config: DuelConfig,
}

/// Everything the duel *draws*: the scene, the sky, the overlay, and the
/// three animations that live above the retained tree.
///
/// A function of its own rather than another link in `build`'s chain,
/// because it is the longest of the four sets and it grows every time the
/// client learns to animate something. The inner tuple is the overlay's own
/// animations — a system tuple holds twenty and the outer list has already
/// outgrown one. `ease_the_stack_in` runs after the rebuild deliberately: a
/// stack row spawned this frame is spawned at rest, so without the ordering
/// it is drawn once at full strength before its arrival is ever applied.
#[allow(clippy::too_many_lines)] // one registration list, which grows with every animation
pub(super) fn add_present_systems(app: &mut App) {
    crate::shellkit::entry::install::<hud::log_search::LogSearch>(app);
    hud::tower::install(app);
    elimination::install(app);
    xpreview::install(app);
    app.init_resource::<hud::StackFold>()
        .add_message::<crate::OpenLogAssistant>()
        .init_resource::<hud::HandArrival>()
        .init_resource::<depart::draw::Draws>()
        .init_resource::<hud::PreviewPop>()
        .init_resource::<hud::TrayReveal>()
        .init_resource::<hud::MenuRevision>()
        .init_resource::<hud::SkipHold>()
        .init_resource::<input::answer_guard::AnswerGuard>()
        .init_resource::<hud::StepRevision>()
        .init_resource::<hud::HandToolsRevision>()
        .init_resource::<hud::LogRevision>()
        .init_resource::<hud::logpanel::focus::Focus>()
        .init_resource::<hud::log_search::LogSearch>()
        .init_resource::<hud::LogFolds>()
        .init_resource::<crate::LogCitations>()
        .init_resource::<hud::StepPace>()
        .init_resource::<hud::WaitPace>()
        .init_resource::<hud::StepLights>()
        .init_resource::<hud::revealed::RevealRevision>()
        .init_resource::<hud::TrayCarry>()
        .init_resource::<hud::tray::ZonePictures>()
        .init_resource::<hud::tray::PilesSeen>()
        .init_resource::<crate::zonehelp::ZoneHelp>()
        .init_resource::<hud::tray::drag::CardDrag>()
        .init_resource::<hud::tray::settle::CardSpots>()
        .add_observer(hud::tray::settle::a_card_leaves)
        .add_observer(hud::tray::settle::a_chosen_card_leaves)
        .init_resource::<hud::tray::triggers::drag::TriggerDrag>()
        .init_resource::<hud::StackDrag>()
        .init_resource::<input::TrayGlide>()
        .init_resource::<input::LastPress>();
    app.add_systems(
        Update,
        (
            (
                table::track_canvas
                    .before(table::frame_table)
                    .before(table::sync_scene),
                hud::logpanel::focus::sync.before(table::sync_scene),
                crate::mana_ai::refresh
                    .before(table::track_proposals)
                    .before(hud::sync_overlay),
                table::track_proposals.before(table::sync_scene),
                rowbar::follow_the_rows.before(table::sync_scene),
                rowbar::sync_row_bars.after(table::sync_scene),
            ),
            // Ahead of both things that draw a card, so a card arriving is
            // placed with its sheen already decided rather than a frame late.
            sheen::watch_for_arrivals
                .before(table::sync_scene)
                .before(hud::sync_overlay),
            table::sync_scene,
            (table::sync_zones, table::sync_pile_counts).chain(),
            (
                table::sync_table,
                table::sync_table_deco,
                table::animate_table_deco,
                dial::turn_the_dial,
                feltmat::install_the_bake,
                feltmat::take_the_noise,
            )
                .chain(),
            sky::hang_sky,
            (
                planeworld::show
                    .after(feltmat::take_the_noise)
                    .before(table::sync_zones),
                sky::sync_sky,
            )
                .chain(),
            sky::light_the_table.after(sky::sync_sky),
            // One entry and not four: a system tuple holds twenty and this
            // list is at its limit. Chained rather than merely ordered
            // because that is what the first pair is — a card that left this
            // frame is moved once before it is counted against its own clock,
            // so a table running at ten frames a second still shows the exit
            // instead of skipping it. The last reads where the glide left
            // each card: a flying one's shadow.
            (
                combatfx::animate.before(table::sync_scene),
                combatfx::age.before(table::sync_scene),
                table::scatter.after(table::sync_scene),
                table::glide,
                table::retire,
                table::ground_the_shadows,
                table::keep_upright,
                // Where the camera stands this frame and the cards have glided:
                // a count is grown to be read at the size its card is drawn.
                table::size_the_counts.after(table::apply_camera_rig),
                table::read_on_a_phone,
                // Where the camera is this frame, as well as the cards.
                table::fit_the_shells.after(table::apply_camera_rig),
            )
                .chain(),
            // After the glide, and deliberately: a line is welded to where
            // its two cards *are* this frame, so it has to be computed once
            // they have moved.
            combatlines::sync_combat_lines.after(table::glide),
            combatlines::sync_focus_ring.after(table::glide),
            (table::frame_table, table::apply_camera_rig).chain(),
            // One entry and not two, because the tuple is at its twenty: a card
            // that has left the hand is taken out of the row before the row
            // is rebuilt, and chaining is what says so. The commands of the
            // first are queued before the commands of the second, so the
            // node is out of the hand zone when the hand zone is despawned.
            (depart::send_off, hud::sync_overlay).chain(),
            hud::apply_hand_scroll,
            (
                hud::flash_the_designation,
                hud::ease_the_stack_in.after(hud::sync_overlay),
                hud::fold_the_stack.after(hud::sync_overlay),
                hud::reveal_tray.after(hud::sync_tray),
                // The same ordering, and the same reason: the slip under
                // the hover preview is spawned written, and this is what
                // takes the ink back off and washes it on.
                // And after the rebuild too: a preview rebuilt this frame is
                // stood back where its text had been scrolled to, and its
                // scrollbar shown if the text runs over (#259).
                // And a stack entry's sentence the same way: stood where it
                // had been scrolled to, its keys' steps taken, and its bar
                // shown while it runs over.
                (
                    hud::wash_the_slip_in,
                    hud::keep_the_preview_scrolled,
                    // The preview spawned this frame stands at the pose its
                    // opening is at; this carries it on from there.
                    hud::pop_the_preview,
                    face::show_scrollbars,
                    hud::stack_text,
                )
                    .after(hud::sync_overlay),
                // After the rebuild for the reason `ease_the_stack_in` is:
                // a hand card spawned this frame is spawned where the card
                // already was, and this is what moves it from there.
                touch::settle.after(hud::sync_overlay),
                // A hand shown from another chair (CR 724.5) rises into
                // place, after the rebuild that drew it.
                hud::arrive_the_hand.after(hud::sync_overlay),
                // After the rebuild too, and for the mirror of that reason:
                // a card taken out of the row this frame is written to its
                // window position by `send_off` and moved from there by
                // this, and a flight advanced before the hand had let go of
                // it would spend its first frame twice.
                (depart::fly, depart::draw::track)
                    .chain()
                    .after(hud::sync_overlay),
                // The seat bars are ink pinned to a rectangle of felt, so
                // they are measured from the rig the camera was just set
                // from and placed in the same schedule. `bevy_ui` runs its
                // layout *before* transform propagation, so a placer reading
                // the camera's propagated `GlobalTransform` in `PostUpdate`
                // would write a position the layout had already read past,
                // and the ink would swim a frame behind the felt.
                (
                    hud::measure_shelves,
                    // The step the bars draw: the view's, held a while per
                    // step so a person can follow the turn going round.
                    hud::pace_the_steps,
                    hud::sync_seat_bars,
                    // After the rebuild, so a tile spawned this frame wears
                    // its light on the frame it is first drawn.
                    hud::glow_the_steps,
                    hud::place_seat_bars,
                    hud::clip_only_level,
                    hud::stretch_step_tiles,
                    // Each seat's clock beside its plate: built when the
                    // seats change, then counted and stood beside the plate
                    // `place_seat_bars` has just placed, from the same rig.
                    hud::sync_plate_clocks,
                    hud::tick_plate_clocks,
                    // The banner over the table while another player's
                    // connection is lost: built once, written once a second.
                    hud::spawn_lost_banner,
                    hud::tick_lost_banner,
                    // At a ring, beside the players' strip rather than over the
                    // far boards (`lostbanner::Stands`).
                    hud::place_lost_banner,
                    // And who decides for whom (CR 723.5): built once,
                    // written when the line changes.
                    hud::spawn_control_banner,
                    // What the memory answered, or that it is stopped.
                    (
                        hud::show_control_banner,
                        hud::recallnote::show_recall_note,
                        hud::recallnote::fade_the_note,
                    )
                        .chain(),
                    hud::chosen_type::sync.after(table::glide),
                    hud::describe_phase,
                    hud::highlight_player,
                )
                    .chain()
                    .after(table::apply_camera_rig),
                // The ability sheet is pinned to a *card* rather than to a
                // rectangle of felt, and to where that card **stands** rather
                // than the pose it is drawn in: `table::CardRest` is written
                // by `sync_scene` before a hover or an arming lifts the card,
                // so the paper is not dragged about by the hand crossing the
                // thing it is describing. After that write, and after the rig
                // for the reason the bars are.
                //
                // `zoom_the_sheet` is between the two on purpose. It is what
                // despawns a closing sheet, so it has to run after the system
                // that hands one over; and the scale it writes is one the
                // placer never reads — that one is about *where* the paper
                // is, this one about how much of it has arrived.
                (
                    hud::sync_granted_sheet,
                    hud::sync_ability_sheet,
                    hud::zoom_the_sheet,
                    hud::place_ability_sheet,
                    hud::focus_granted_sheet,
                )
                    .chain()
                    .after(table::apply_camera_rig)
                    .after(table::sync_scene)
                    .before(hud::sync_overlay),
                // A life total changing is drawn over the cell that carries
                // it, so this runs once the bar holding that cell has been
                // rebuilt and placed. It reads `bevy_ui`'s own layout for
                // where the cell is, which is a frame old for the reason
                // above — and a frame is nothing to a number that hangs for
                // a second, where guessing the position from the shelf and
                // the tilt would be the bar's layout written out twice.
                // The Ring's sign grows out of the same bar.
                (
                    lifeflash::flash_life_changes,
                    hud::ringmark::show_the_temptation,
                )
                    .after(hud::place_seat_bars),
                // The veil behind a dialog that holds the whole answer. After
                // the rebuild, because the veil *is* part of the retained tree
                // and is spawned clear: how far the fade has risen lives in
                // `hud::Veil`, where a rebuild cannot reach it, and this is
                // what paints it on. See `tray::spawn_veil`.
                // The shelf is filled after the tree that holds it is built, and
                // has a revision of its own for the reason `LedgeRevision`
                // gives: `HudRevision` counts the hover, and a question
                // rebuilt on every pointer move would lose the warmth under
                // the pointer that is about to press it.
                hud::sync_ledge.after(hud::sync_overlay),
                // And the drawer after the shelf, because the centre it stands
                // over is what the shelf has just worked out.
                hud::sync_drawer.after(hud::sync_ledge),
                // And the movement after the reading, on the same frame: a
                // panel `sync_drawer` has just sent away has to be able to
                // leave, and a panel it has just spawned is drawn small on
                // the frame it first appears rather than a frame later.
                hud::zoom_the_drawer.after(hud::sync_drawer),
                // After the shelf, because the cell it writes into is one
                // `sync_ledge` spawns: ordered the other way, a countdown
                // appearing would show an empty cell for its first frame.
                hud::count_down_the_decision.after(hud::sync_ledge),
                // The two of them nested as one element on purpose: bevy
                // implements `IntoScheduleConfigs` for tuples up to twenty,
                // and this tuple was at nineteen. A nested tuple is a tuple
                // of systems like any other, so the grouping costs nothing at
                // run time and the pair that belongs together is the one that
                // pays for the ceiling.
                (
                    // The game menu's panel and its movement, nested for
                    // the ceiling's reason — the tuple above is at bevy's
                    // twenty — and ordered after the shelf because the
                    // burger that opens it is drawn there. It hangs off
                    // `HudRoot` rather than off the shelf, so it needs
                    // nothing the shelf worked out; what it must not do is
                    // stand over a shelf that is not there yet.
                    hud::sync_menu
                        .after(hud::sync_ledge)
                        .after(crate::outside::TellTheTable),
                    (hud::grow_the_menu, hud::hang_pictures, hud::roomy_rows).after(hud::sync_menu),
                    // The game log's panel, in the same nest for the same
                    // reason, and after the shelf because it stands on the
                    // strip that hangs off it. `follow_the_log` reads where
                    // the rows the sync just added have been laid out, which
                    // is the frame after they were spawned.
                    hud::keep_the_folds.before(hud::sync_log),
                    hud::sync_log.after(hud::sync_ledge),
                    hud::logpanel::insights::update.after(hud::sync_log),
                    hud::logpanel::media::load.after(hud::sync_log),
                    hud::grow_the_log.after(hud::sync_log),
                    hud::follow_the_log.after(hud::sync_log),
                    hud::hover_log_links.after(hud::sync_log),
                    (
                        crate::triggersheet::keep_the_book,
                        crate::triggersheet::keep_up,
                    )
                        .chain(),
                    hud::update_ai_log,
                    // Cards another seat revealed, after the shelf for the
                    // log's reason (both hang off the overlay's root).
                    (
                        hud::revealed::swipe,
                        hud::revealed::read_filter,
                        hud::revealed::read_row,
                        hud::revealed::save_mode,
                        hud::revealed::sync,
                        hud::revealed::tick,
                        hud::revealed::leave,
                        hud::revealed::peek,
                    )
                        .chain()
                        .after(hud::sync_ledge),
                    // Every hand of a table an administrator follows.
                    (
                        hud::administrator::sync,
                        hud::administrator::run_the_clocks,
                        hud::administrator::light_the_hovered,
                    )
                        .chain()
                        .after(hud::sync_ledge)
                        .after(hud::hover_log_links),
                    // The map of a dungeon, on the same terms, and then what
                    // moves and changes on it.
                    (
                        hud::dungeonmap::art::fetch
                            .run_if(not(resource_exists::<hud::dungeonmap::art::MapArt>)),
                        hud::dungeonmap::sheet::sync,
                        hud::dungeonmap::walk_the_marker,
                        (
                            hud::dungeonmap::motion::move_the_map,
                            hud::dungeonmap::motion::close_the_map,
                            hud::dungeonmap::seal::press_the_seal,
                        ),
                        hud::dungeonmap::read_the_room,
                    )
                        .chain()
                        .after(hud::sync_drawer),
                    // Its hovered card's edge, once the sheet and the hover
                    // of this frame are both settled.
                    hud::revealed::light_the_hovered
                        .after(hud::revealed::sync)
                        .after(hud::hover_log_links),
                ),
                // The tray's doors stand in the shelf's row but not in its
                // layout, so they need nothing the shelf worked out — but
                // they are ordered after it anyway, because they are spawned
                // by the same rebuild the shelf is and a frame where they
                // exist and the shelf does not would draw buttons standing
                // on air. The players' strip (#264) hangs off the same shelf
                // for the same reason, and its three edges move after it is
                // filled. Nested with the doors, because the tuple around
                // them is at bevy's twenty.
                (
                    // The standing orders beside the doors are kept when the
                    // doors are redrawn, so they come after them.
                    (
                        hud::sync_tray_strip,
                        hud::sync_switches,
                        hud::doors_clear_the_bar,
                    )
                        .chain()
                        .after(hud::sync_ledge),
                    (hud::sync_steps, hud::sync_hand_tools).after(hud::sync_ledge),
                    hud::sync_players.after(hud::sync_ledge),
                    hud::glow_the_players.after(hud::sync_players),
                    hud::show_the_tags.after(hud::sync_players),
                    // Who controls whom, over the chips (CR 723.5).
                    hud::show_the_control_badges.after(hud::sync_players),
                    hud::show_priority_switch,
                    // A chip's or a plate's name in words, under a pointer
                    // resting on it.
                    (hud::show_hint, hud::hint::seat::sync)
                        .chain()
                        .after(hud::sync_players),
                ),
                // The zone dialog, on a revision of its own for the same
                // reason as the shelf and with a louder symptom: the dialog
                // is a hundred rows, and a tree rebuilt on every pointer move
                // despawned the row under the pointer *as the pointer reached
                // it* — the replacement starting at `warmth: 0` and waiting a
                // frame for picking to say `Over` again. The owner reported
                // it as the dialog being unstable.
                //
                // After the overlay, because it hangs its two nodes off that
                // system's root; `sync_overlay` passes them over by marker
                // the way it passes over the shelf and the drawer.
                (
                    hud::sync_tray.after(hud::sync_overlay),
                    // The rows a rebuild replaced hand their warmth on before
                    // the buttons are painted (report 11).
                    hud::carry_the_rows
                        .after(hud::sync_tray)
                        .before(crate::ambience::feel),
                    // The trigger sheet's rows glide from where they were
                    // seen, so after the rebuild that puts them elsewhere.
                    (
                        hud::tray::triggers::drag::move_the_rows,
                        hud::tray::triggers::head::name_the_tool,
                        hud::tray::triggers::row::show_the_hands,
                        hud::tray::triggers::tell_the_time,
                        hud::tray::triggers::light_the_table,
                        hud::tray::triggers::ghosts::tell_the_table,
                        hud::tray::triggers::ghosts::place_the_ghosts,
                    )
                        .chain()
                        .after(hud::sync_tray),
                ),
                // After the dialog too: a veil it has just spawned is painted
                // on the frame it appears rather than standing clear for one.
                (
                    hud::dim_the_table
                        .after(hud::sync_overlay)
                        .after(hud::sync_tray),
                    // The bar of a question put aside, and before it what
                    // opens that question again in its last seconds.
                    (
                        crate::aside::reopen_in_time,
                        crate::aside::let_a_reason_go.before(hud::sync_overlay),
                        hud::tray::drag::press_the_cards,
                    )
                        .before(hud::sync_tray),
                    crate::zonehelp::carry.before(hud::sync_tray),
                    hud::tray::helper::count_the_wait.after(hud::sync_tray),
                    hud::tray::stand::lay_out_the_dialog.before(hud::sync_tray),
                    hud::tray::stand::show_the_dock.after(hud::sync_tray),
                    hud::tray::spot::show_the_spot.after(hud::sync_tray),
                    // A card carried between two trays, and one that settles
                    // where it was put: over what the hover paints.
                    hud::tray::remember_the_piles.after(hud::sync_tray),
                    (
                        hud::tray::settle::send_the_cards,
                        hud::tray::settle::settle_the_cards,
                        hud::tray::drag::carry_the_cards,
                        hud::tray::drag::light_the_chosen,
                    )
                        .chain()
                        .after(hud::sync_tray)
                        .after(crate::ambience::feel),
                    hud::sync_the_bar.after(hud::sync_overlay),
                    hud::breathe_the_bar.after(hud::sync_the_bar),
                ),
                // The end screen settles as that veil rises, off the very
                // number `dim_the_table` has just written: one movement, one
                // rate, one `reduce_motion`.
                hud::settle_the_sheet.after(hud::dim_the_table),
            ),
            textures::drive_preloads,
            textures::load_the_card_back,
            textures::note_load_states,
            textures::retry_failed_loads,
        )
            .in_set(DuelSet::Present)
            .run_if(not(in_state(DuelPhase::Closed))),
    );
    // Its own call because the tuple above is at its twenty, and its own
    // *system* because it belongs to none of them: it is where a frame stops
    // deciding what is worth hearing and hands it over. In `Present` rather
    // than `Sync` for the one reason that matters — that is what lets a cue
    // be taken back, since every source of one and everything that answers a
    // question have run by the time this does.
    app.add_systems(
        Update,
        sound::play_the_cues
            .after(combatfx::age)
            .in_set(DuelSet::Present)
            .run_if(not(in_state(DuelPhase::Closed))),
    );
    app.add_systems(Update, sound::silence_effects);
}

/// Everything a hand does, in the order the frame has to read it in.
///
/// Lifted out of [`DuelPlugin::build`] for [`add_present_systems`]'s
/// reason and no other: this one tuple carries five ordering constraints
/// and about as many paragraphs saying why, and a `build` that holds it
/// inline is a function nobody can read the shape of. Registration order
/// says nothing in Bevy — every order that matters here is written as a
/// `before` or an `after` — so where the call stands does not either.
pub(super) fn add_input_systems(app: &mut App) {
    app.add_systems(
        Update,
        (
            // Before the key path, and for the reason the lobby's
            // sits there too: on a platform that owns the typing the
            // client must not also read raw keys, or a character is
            // entered twice.
            input::browser_softkeys,
            hud::log_search::softkeys
                .after(input::browser_softkeys)
                .after(input::browser_takes_the_keyboard)
                .after(crate::outside::TellTheTable)
                .before(input::keyboard),
            // Before the key path, so the frame the sheet opens on is
            // already one the filter box owns. A letter that reached
            // `look_around` instead is a display toggle or an engine
            // answer fired out of somebody's search term.
            input::browser_takes_the_keyboard.before(input::keyboard),
            // After what the interface around the table says holds the keys
            // (`crate::outside`): the key that opened the chat's composer is
            // the chat's on the frame it is pressed.
            input::keyboard.after(crate::outside::TellTheTable),
            // Before the click, and it has to be: a press and the
            // click it turns into arrive on the same frame, so a
            // finger put down *after* its own tap had been answered
            // would leave the card pressed with nothing to lift it.
            (
                touch::watch_the_finger,
                input::answer_guard::watch_the_question,
            )
                .before(input::pointer),
            // Before `pointer`, and on the *press* rather than the
            // click it becomes: a click on another card has to close
            // this sheet and then open that one, which is two things
            // in that order and not one thing twice.
            input::close_the_sheet_on_a_press_outside_it.before(input::pointer),
            // And the game menu, on the same mechanics and the same
            // ordering: a press outside it shuts it, and a press on its
            // own button is spared so the click can toggle.
            // A phone's sheet of steps goes the same way.
            (
                input::close_the_menu_on_a_press_outside_it,
                hud::close_the_steps_on_a_press_outside,
            )
                .before(input::pointer),
            input::pointer,
            input::pointer_hover
                .before(input::pointer)
                .before(crate::flip::turn),
            // Claim a two-finger gesture before either release can play a card.
            table::inspect_table
                .after(crate::outside::TellTheTable)
                .before(input::pointer)
                .before(input::pointer_hover),
            // Told apart from that by its one finger.
            crate::boards::swipe_the_board
                .after(table::inspect_table)
                .after(input::pointer),
            // Before the wheel, so a wheel over a card the pointer has just
            // reached scrolls that card's preview from its top (#259).
            hud::follow_the_hover
                .after(input::pointer_hover)
                .before(hud::scrolls),
            input::preview_resize.after(crate::outside::TellTheTable),
            input::tray_drag,
            // After the drag, for the reason `glide_the_sheet`'s own
            // doc gives: both write the sheet's `Node` outside the
            // revision, and a frame in which the two disagreed would
            // be a frame the later one wins by accident rather than
            // by a stated order. They cannot both be running — the
            // maximise button is excluded from `tray_drag`'s press —
            // so the order costs nothing and says so.
            input::glide_the_sheet.after(input::tray_drag),
            // The stack panel by its head: a press it takes, read beside the
            // sheet's for the same reason (`hud::stack::place`).
            hud::stack_drag,
            face::track_modifier,
        )
            .in_set(DuelSet::Input)
            .run_if(in_state(DuelPhase::Playing)),
    );
    // The log and its notebook remain readable after the last answer.
    app.add_systems(
        Update,
        hud::revealed::finished
            .in_set(DuelSet::Input)
            .run_if(in_state(DuelPhase::Finished)),
    );
    app.add_systems(
        Update,
        hud::scrolls
            .in_set(DuelSet::Input)
            .run_if(in_state(DuelPhase::Playing).or_else(in_state(DuelPhase::Finished))),
    );
}

impl Plugin for DuelPlugin {
    #[allow(clippy::too_many_lines)] // the client plugins are registered together
    fn build(&self, app: &mut App) {
        crate::ui_button::install(app);
        sound::install(app);
        crate::outside::install(app);
        hud::tray::presses::install(app);
        crate::shellkit::entry::install::<Duel>(app);
        face::world_text::install(app);
        add_present_systems(app);
        #[cfg(target_os = "android")]
        hud::scale::android::install(app);
        softkeys::install(app);
        app.init_resource::<UiScale>().add_systems(
            PreUpdate,
            // The class and the canvas it asks for change in one frame.
            hud::scale::follow_the_window.after(crate::shellkit::hands::follow_the_input),
        );
        hud::scale::write_at_the_scale(app);
        arrangement::plugin(app);
        add_input_systems(app);
        // Shared with the lobby, which is a separate plugin and may already
        // have installed it.
        prefs::install(app);
        ambience::install(app);
        loading::install(app);
        flip::install(app);
        // A rules face is a picture only on a card printed on both sides: an
        // Adventure cast as its Adventure is face 1 and one piece of card.
        baylee_client_core::images::know_second_pictures(baylee_cards::sides::has_back_image);
        // The game log's scrollbar is Bevy's own, so its thumb can be dragged
        // (#262). The lobby installs the same plugin, and either may be first.
        if !app.is_plugin_added::<bevy::ui_widgets::ScrollbarPlugin>() {
            app.add_plugins(bevy::ui_widgets::ScrollbarPlugin);
        }
        crate::event_cosmetics::install(app);
        crate::rank_art::table::install(app);
        crate::dice::install(app);
        #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
        crate::upkeep_dice::install(app);
        app.init_resource::<hud::hint::seat::TouchCard>()
            .add_systems(OnExit(DuelPhase::Playing), hud::hint::seat::release);
        app.init_resource::<hud::hint::seat::Request>().add_systems(
            PostUpdate,
            (hud::hint::seat::place, hud::hint::place)
                .after(bevy::ui::UiSystems::Layout)
                .before(bevy::ui::UiSystems::PostLayout),
        );
        // A card of the zone dialog that glides or is carried is drawn off the
        // place the layout has just given it.
        app.add_systems(
            PostUpdate,
            (
                hud::tray::drag::draw_the_carried,
                hud::tray::settle::start_the_cards,
            )
                .chain()
                .after(bevy::ui::UiSystems::Layout)
                .before(bevy::ui::UiSystems::PostLayout)
                .run_if(not(in_state(DuelPhase::Closed))),
        );
        app.add_systems(
            PostUpdate,
            depart::draw::begin.after(bevy::ui::UiSystems::PostLayout),
        );
        // The lobby's elision pass only runs while the table is closed.
        // Resolve names against their actual glyph widths at the table too.
        app.add_systems(
            PostUpdate,
            baylee_client_kit::elide::elide_cells
                .after(bevy::ui::UiSystems::PostLayout)
                .run_if(not(in_state(DuelPhase::Closed))),
        );
        crate::memory::install(app);
        crate::leaving::install(app);
        app.add_plugins(cardmat::CardMaterialPlugin)
            .add_plugins(markatlas::MarkAtlasPlugin)
            .add_plugins(marksmat::MarksMaterialPlugin)
            .add_plugins(badgemat::BadgeMaterialPlugin)
            .add_plugins(platemat::PlateMaterialPlugin)
            .add_plugins(floormat::FloorMaterialPlugin)
            .add_plugins(shellmat::ShellMaterialPlugin)
            .add_plugins(shellui::ShellUiPlugin)
            .add_plugins(feltmat::FeltMaterialPlugin)
            .add_plugins(frontal::FrontalPlugin)
            .add_plugins(matmat::MatMaterialPlugin)
            .add_plugins(arrowmat::ArrowMaterialPlugin)
            .add_plugins(tilenoise::TileNoisePlugin)
            .add_plugins(sky::SkyPlugin)
            .add_plugins(scenepass::ScenePassPlugin)
            // Without this nothing on the 3D table can be pointed at, ever.
            //
            // Bevy's UI picking backend is on by default and its *mesh* one is
            // not, so the hand zone — which is UI nodes — answered the pointer
            // while the battlefield, the stack of a hovered permanent and
            // every pile beside a mat did not: `PointerOver` and
            // `PointerClick` simply never fired for a `Mesh3d`. That is why
            // `Interaction::activate` could be written, wired to `input.rs`,
            // and still leave a Forest inert under the cursor, and why the
            // preview only ever appeared for cards in hand. Measured rather
            // than guessed: hovering a hand card reports its object, hovering
            // an opponent's land at the pixel the card is drawn on reports
            // nothing at all.
            //
            // `require_markers` stays `false` — the default, and the one the
            // `Pickable::IGNORE` already on the contact shadows was written
            // against. Everything on the table that is not a card carries
            // that marker, so the felt itself never answers a click, and a
            // card needs no marker of its own. Measured that way round too:
            // with a `Pickable::default()` added to every card the hover was
            // no different, so it is not there.
            //
            // The `mesh_picking` cargo feature this needs cannot be dropped
            // by a later `default-features = false` audit without the build
            // saying so — the path below names the module the feature gates.
            .add_plugins(bevy::picking::mesh_picking::MeshPickingPlugin)
            .init_state::<DuelPhase>()
            .insert_resource(self.config.clone())
            .insert_resource(settings::ClientSettings::load())
            .init_resource::<Duel>()
            .init_resource::<hud::PreviewScroll>()
            .init_resource::<hud::StackTextScroll>()
            // Both are written by systems that run every frame; a missing
            // resource here is a panic at the table, not a compile error.
            .init_resource::<table::SceneIndex>()
            .init_resource::<table::TableDecoState>()
            .init_resource::<table::ZoneWatch>()
            .init_resource::<table::CameraRig>()
            .init_resource::<table::ShownRig>()
            .init_resource::<table::Placing>()
            .init_resource::<table::CameraPose>()
            .init_resource::<dial::DialReport>()
            .init_resource::<Reconnect>()
            .init_resource::<crate::passing::Passing>()
            .add_systems(First, crate::passing::tell_the_clocks)
            .add_message::<bevy::window::AppLifecycle>()
            .init_resource::<sheen::Sheen>()
            .init_resource::<touch::Touched>()
            .init_resource::<hud::HudRevision>()
            .init_resource::<hud::StackMotion>()
            .init_resource::<hud::SlipWash>()
            .init_resource::<hud::DesignationFlash>()
            .init_resource::<hud::Shelves>()
            .init_resource::<hud::BarRevision>()
            .init_resource::<hud::LedgeRevision>()
            .init_resource::<hud::LedgeLayout>()
            .init_resource::<hud::DrawerRevision>()
            .init_resource::<hud::DrawerReading>()
            .init_resource::<hud::lostbanner::DrawerBeside>()
            .init_resource::<hud::PlayersRevision>()
            .init_resource::<hud::StripRevision>()
            .init_resource::<hud::TrayRevision>()
            .init_resource::<hud::SheetRevision>()
            .init_resource::<hud::Veil>()
            .init_resource::<textures::Preload>()
            .init_resource::<cardtext::CardTexts>()
            .init_resource::<cardtext::TextGateway>()
            .insert_resource(face::FaceMode::initial())
            .init_resource::<face::FaceBuilds>()
            .init_resource::<combatlines::LineAssets>()
            .init_resource::<combatlines::FocusAssets>()
            // Shared with the lobby, which may already have installed it: the
            // table has one text field of its own, the browser's filter box.
            .add_message::<DuelCommand>()
            .add_message::<crate::OpeningFormat>()
            .add_message::<DuelReport>()
            .add_message::<crate::Sent>()
            .init_resource::<crate::manaui::ManaCoverage>()
            .add_systems(
                PostUpdate,
                hud::scripts::register
                    .after(bevy::text::load_font_assets_into_font_collection)
                    .before(bevy::text::detect_text_needs_rerender),
            )
            .add_systems(
                PostUpdate,
                baylee_client_kit::fonts::dress_signs.before(bevy::ui::UiSystems::Prepare),
            )
            // The roster's words follow what the host said of it this frame.
            .add_systems(
                Update,
                crate::participant_names::tell_the_names
                    .after(DuelSet::Sync)
                    .before(DuelSet::Present),
            )
            // The one door between a symbol's glyph and its fallback letters,
            // before UI and text layout so nothing flashes the other form.
            .add_systems(
                PostUpdate,
                crate::manaui::ink_the_marks.before(bevy::ui::UiSystems::Prepare),
            )
            .configure_sets(
                Update,
                (DuelSet::Sync, DuelSet::Input, DuelSet::Present).chain(),
            )
            .add_systems(
                Startup,
                (
                    textures::setup,
                    hud::setup_fonts,
                    hud::setup_sheets,
                    hud::ringmark::hang_the_picture,
                    // The shared recording cache is empty until first playback.
                    sound::voice_the_cues,
                ),
            )
            .add_systems(
                Update,
                (
                    // The cue queue's clock, before anything can decide a cue.
                    sound::tell_the_cues_the_time.before(poll_host),
                    handle_commands,
                    poll_host,
                    hud::spectators::sync_spectator_line,
                    hud::spectators::leave_watching,
                    lifecycle::observe,
                    keep_the_table_connected.run_if(duel_is_live),
                    run_mana_plan,
                    // After the run and before the HUD is built, which is
                    // both halves of where it belongs: the run is what puts
                    // the mana up and sends the cast, and a frame drawn
                    // between the engine's question and this answer would
                    // flash the engine's own chooser over a choice the player
                    // already made.
                    answer_the_chosen_cast_mode,
                    // The same for the life or mana chosen on the pay row.
                    answer_the_chosen_life,
                    recall::answer_what_is_known,
                    searched::keep_searches,
                    standing_orders(),
                    aside::restart::keep_the_question,
                    flush_outbox,
                    // After the answer went out, so a question answered by
                    // the standing orders this frame reads as answered, and
                    // before anything is drawn from the seat it settles.
                    hud::pace_the_wait,
                    cardtext::request,
                    cardtext::poll,
                    cardtext::poll_scryfall,
                )
                    .chain()
                    .in_set(DuelSet::Sync),
            )
            // A replay (`docs/client/replay.md` §"Replays"): its keys and the
            // bar's presses go to the host with the clock's tick, after the
            // host is drained; the bar follows the status the next drain
            // writes.
            .init_resource::<hud::replay_bar::ReplayAsks>()
            .init_resource::<hud::replay_bar::ScrubDrag>()
            .init_resource::<hud::replay_bar::ReplayBarRevision>()
            .init_resource::<hud::replay_bar::BarUi>()
            .add_systems(
                Update,
                (
                    hud::replay_bar::replay_keys.after(crate::outside::TellTheTable),
                    hud::replay_bar::drive,
                    hud::replay_bar::sync_replay_bar,
                    hud::replay_bar::place_playhead,
                )
                    .chain()
                    .after(poll_host)
                    .in_set(DuelSet::Sync),
            )
            .add_systems(
                OnEnter(DuelPhase::Opening),
                (table::forget_the_last_table, table::spawn_stage),
            )
            // The end screen. Built on the edge because a result never
            // changes, and taken down on the way out of `Finished` — which
            // covers the way to `Closed` too, so it needs no line in the
            // teardown below.
            .add_systems(OnEnter(DuelPhase::Finished), hud::spawn_finish)
            .add_systems(
                OnEnter(DuelPhase::Closed),
                (hud::logpanel::citations::clear, planeworld::release),
            )
            .add_systems(
                Update,
                hud::planeplate::sync
                    .in_set(DuelSet::Present)
                    .after(hud::sync_overlay),
            )
            .add_systems(
                Update,
                hud::logpanel::citations::prepare
                    .after(hud::keep_the_folds)
                    .after(hud::log_search::finished_keys)
                    .before(hud::sync_log)
                    .before(hud::sync_finish_log)
                    .run_if(in_state(DuelPhase::Playing).or_else(in_state(DuelPhase::Finished))),
            )
            .add_systems(
                Update,
                hud::logpanel::frame::animate_turn
                    .after(hud::sync_log)
                    .after(hud::sync_finish_log)
                    .run_if(in_state(DuelPhase::Playing).or_else(in_state(DuelPhase::Finished))),
            )
            .add_systems(
                Update,
                (
                    hud::log_search::softkeys.after(crate::outside::TellTheTable),
                    hud::log_search::finished_keys,
                    hud::sync_finish_log
                        .before(hud::settle_the_sheet)
                        .before(hud::logpanel::insights::update)
                        .before(hud::logpanel::media::load),
                )
                    .chain()
                    .run_if(in_state(DuelPhase::Finished)),
            )
            .add_systems(OnExit(DuelPhase::Finished), hud::despawn_finish);
        tear_the_table_down(app);
    }
}

/// What closing a duel takes down: the stage, the overlay, the game's
/// printings.
///
/// Its own function so that `teardown_tests` runs the very schedule a real
/// client runs on leaving a table, rather than a copy of it that could drift.
pub fn tear_the_table_down(app: &mut App) {
    app.add_systems(
        OnEnter(DuelPhase::Closed),
        (
            table::despawn_stage,
            table::reset_table_deco,
            hud::despawn_overlay,
            textures::reset_game,
            feltmat::reset_table_theme,
        ),
    );
}
