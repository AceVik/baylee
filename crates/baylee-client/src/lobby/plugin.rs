//! Lobby system registration.
use super::destination::{Destination, LobbyShown};
#[allow(clippy::wildcard_imports)]
use super::*;

impl Plugin for LobbyPlugin {
    // Ordering the lobby's systems dominates the first Update. Every plugin
    // has finished registering them here, before the arrival clock starts.
    // Initialize the schedules without running any of the player's systems.
    fn cleanup(&self, app: &mut App) {
        fn prepare(world: &mut World, schedule: &mut Schedule) {
            schedule.initialize(world).unwrap_or_else(|error| {
                panic!(
                    "could not prepare {:?}: {}",
                    schedule.label(),
                    error.to_string(schedule.graph(), world)
                )
            });
        }
        app.world_mut().schedule_scope(Update, prepare);
        app.world_mut().schedule_scope(PostUpdate, prepare);
    }

    #[allow(clippy::too_many_lines)] // one plugin: every system the lobby runs, in order
    fn build(&self, app: &mut App) {
        // A press on any of these outlives a redraw of what it landed on.
        crate::ui_button::install(app);
        crate::ui_button::know::<Press>(app.world_mut());
        crate::ui_button::know::<press::subject::Subject>(app.world_mut());
        app.add_systems(PostUpdate, press::subject::remember);
        crate::ui_button::know::<crate::filterui::FilterAct>(app.world_mut());
        crate::ui_button::know::<crate::filterui::FilterDone>(app.world_mut());
        app.init_state::<Destination>()
            .add_computed_state::<LobbyShown>();
        // The keymap is the account's, and the account is signed into here —
        // shared with the duel, whichever of the two got there first.
        if !app.is_plugin_added::<bevy::ui_widgets::ScrollbarPlugin>() {
            app.add_plugins(bevy::ui_widgets::ScrollbarPlugin);
        }
        crate::prefs::install(app);
        languages::install(app);
        crate::buildui::stats::install(app);
        app.add_systems(
            PostUpdate,
            shell::extend_scrims.before(bevy::ui::UiSystems::Prepare),
        );
        app.add_systems(
            PostUpdate,
            (
                play::create::seats::settle,
                play::create::seats::drift,
                play::create::questions::tell_the_kind,
                play::create::strip::slide,
                play::create::park_the_folded_name,
            )
                .before(bevy::ui::UiSystems::Prepare)
                .run_if(in_state(LobbyShown))
                .run_if(resource_exists::<Time>),
        );
        app.add_systems(
            PostUpdate,
            field::lift_form
                .before(crate::raise::Raise)
                .run_if(resource_exists::<UiScale>),
        );
        app.add_message::<bevy::window::FileDragAndDrop>();
        crate::ambience::install(app);
        crate::rank_art::install(app);
        // A deletion waiting for its Undo goes out before the client can end.
        #[cfg(not(target_arch = "wasm32"))]
        crate::leaving::on_leaving(app, decks::send_the_deletion);
        crate::leaving::on_leaving(app, decks::keep_the_edit);
        // The system runs short of memory during a game above all.
        app.add_systems(Update, thumbnails::let_go.after(thumbnails::load_art));
        app.add_systems(Update, central::sync_gateways);
        central::install_security(app);
        app.add_systems(Update, play::create::last::keep.after(poll));
        app.add_systems(Update, lend_the_pool.after(poll));
        app.add_systems(Update, decks::say_what_plays_now.after(poll));
        // `poll` also takes seats and opens duels, so it rests while a table
        // is open; what became of the end sheet's consent is heard there.
        app.add_systems(
            Update,
            replays::hear_share.run_if(not(in_state(DuelPhase::Closed))),
        );
        app.add_systems(
            Update,
            drafting::update
                .after(poll)
                .before(ui)
                .run_if(in_state(DuelPhase::Closed)),
        );
        app.add_systems(
            Update,
            (drafting::know_the_match, drafting::keep_time)
                .chain()
                .after(drafting::update)
                .before(ui),
        );
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        {
            app.add_systems(Update, room::mcp::sync.before(poll));
            let mut ways = app.world_mut().get_resource_or_init::<home::Ways>();
            ways.adventure = Some(LobbyState::way_to_adventure);
        }
        // Closing the application only disconnects. Explicit table actions
        // alone may depart; dropping the World must leave the seat resumable.
        crate::vista::install(app);
        home::install(app);
        gateway::install(app);
        season::install(app);
        scenery::install(app);
        app.add_plugins((memorial::CloudPlugin, memorial::BookPlugin));
        // The same orchestra continues through the lobby and every table.
        crate::music::install(app);
        // The report form stands over the lobby and every table (#309).
        crate::report::install(app);
        // The table's mana stream, sent to the gateway of its game (#574).
        crate::mana_sender::install(app);
        // Its comparison data (`mana_compare_v1`), a channel of its own.
        crate::mana_compare_sender::install(app);
        // Friends and chat, over the lobby and every table (beta.8).
        crate::social::install(app);
        // What the lobby, the chat and the report form tell the table.
        outside::install(app);
        crate::loading::install(app);
        // The cover between the lobby and a table.
        crate::arrival::install(app);
        // The kit's gallery (dev-control) reads the painting, not the lobby.
        #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
        app.add_systems(Update, hide_for_the_gallery);
        crate::shellkit::install(app);
        // The Tab orders of every screen this plugin draws.
        orders::register(app);
        // The pointer's shape over the lobby and every table.
        crate::cursor::install(app);
        crate::raise::install(app);
        // The wheel scrolls every list the same way; the lobby remembers
        // where its own were left (`remember_wheel`).
        baylee_client_kit::scroll::install(app);
        carry::install(app);
        front::donate::install(app);
        header::install(app);
        profilebook::install(app);
        ranked_profile::install(app);
        invites::install(app);
        #[cfg(not(target_arch = "wasm32"))]
        manage::install(app);
        deck_appearance::install(app);
        challenges::install(app);
        drafting::install(app);
        ranked::install(app);
        ranked::native::install_room_rating(app);
        room::install_deck_frames(app);
        advent::install(app);
        app.add_systems(Update, http::submitted::worn::renew.after(poll));
        advent_table::install(app);
        crate::advent_duel::install(app);
        echoes::install(app);
        room::teams::drag::install(app);
        room::motion::install(app);
        room::reasons::install(app);
        assistant::install(app);
        lan::install(app);
        shell::parting::last::install(app);
        install_builder(app);
        #[cfg(target_arch = "wasm32")]
        app.add_systems(Startup, websign::enter.after(ask_about_saved_gateways))
            .add_systems(
                Update,
                (websign::leave_the_table, central::attend, central::in_use),
            );
        // `--auto-login-env`, between the mailbox and the door's motion as
        // they are chained below. A page has no arguments.
        #[cfg(not(target_arch = "wasm32"))]
        app.add_systems(
            Update,
            auto_login::trigger
                .after(poll)
                .before(entrance::advance)
                .run_if(in_state(DuelPhase::Closed)),
        );
        // A `baylee:` link the lobby follows once it can (`links`): after
        // the mailbox, before the tree, so a question it raises is drawn the
        // same frame. The resource is the links plugin's; a lobby without
        // it (a test) simply never hears one.
        app.init_resource::<crate::links::Arrived>();
        app.add_message::<crate::memory::LetGo>();
        app.add_systems(Update, front::waiting::hear.after(poll).before(ui));
        app.add_systems(
            Update,
            links::follow
                .after(front::waiting::hear)
                .before(ui)
                .run_if(in_state(LobbyShown)),
        );
        // Restarting into an update, and coming back to where the player was.
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        resume::install(app);
        crate::flip::install(app);
        // The system's file dialog (the profile picture, a deck to import).
        crate::filepick::install(app);
        crate::account::install(app);
        app.init_resource::<thumbnails::Cache>()
            .init_resource::<thumbnails::ArtCache>()
            .init_resource::<thumbnails::palette::Taken>()
            .add_systems(
                PostUpdate,
                thumbnails::palette::take
                    .after(bevy::asset::AssetEventSystems)
                    .before(crate::pixels::HandOver)
                    .run_if(resource_exists::<Messages<AssetEvent<Image>>>),
            )
            .init_resource::<Mailbox>()
            .init_resource::<play::create::seats::Seating>()
            .init_resource::<play::create::strip::Strips>()
            .init_resource::<feed::Feed>()
            .init_resource::<ChatJoins>()
            .init_resource::<SoftKeyboard>()
            .init_resource::<Scrolled>()
            .init_resource::<focusing::Kept>()
            .init_resource::<UiRebuilds>()
            .init_resource::<shell::ScreenTransition>()
            .init_resource::<shell::parting::Parting>()
            .insert_resource(LobbyState::new())
            .init_resource::<hint::Hinted>()
            .init_resource::<front::FrontMotion>()
            .init_resource::<entrance::Entrance>()
            .init_resource::<front::FrontCast>()
            .init_resource::<front::StageAtRest>()
            .init_resource::<front::RowPlaces>()
            .init_resource::<front::terms::SheetFocus>()
            .init_resource::<front::keys::MovedByTheLobby>()
            .init_resource::<front::door::FrontLogoMemory>()
            .init_resource::<front::progress::AuthProgressMemory>()
            .init_resource::<menus::MenuMemory>()
            .add_systems(Startup, (ask_about_registration, ask_about_saved_gateways))
            // One chain, each link on its own condition: most of it is the
            // lobby's alone, and the links the settings screen needs run
            // while it stands over a table too (`table_settings`).
            .add_systems(
                Update,
                (
                    (feed::feed, versions::pass_the_word).chain(),
                    chat_joins.run_if(in_state(LobbyShown)),
                    (poll, entrance::advance)
                        .chain()
                        .run_if(in_state(DuelPhase::Closed)),
                    localization::update.run_if(in_state(LobbyShown)),
                    (
                        watch,
                        play::discovery::animate_loading,
                        play::discovery::hover_cards.after(crate::ambience::feel),
                    )
                        .run_if(in_state(LobbyShown)),
                    softkeys.run_if(table_settings::lobby_or_over_table),
                    scrollbars::remember.run_if(table_settings::lobby_or_over_table),
                    (
                        crate::seatpanel::poll.run_if(in_state(LobbyShown)),
                        room::reasons::tend.run_if(in_state(LobbyShown)),
                        // Before the kit's walker reads the same keys: an
                        // Enter that activates a focused control (which may
                        // put the caret in a field) is not also the field's.
                        keyboard
                            .before(crate::shellkit::focus::FocusSystems)
                            .run_if(table_settings::lobby_or_over_table),
                        play::values::sync.run_if(in_state(LobbyShown)),
                        crate::tableseats::reconcile.run_if(in_state(LobbyShown)),
                    )
                        .chain(),
                    // A press asks the clipboard or the disk; the ask is
                    // answered in the same frame.
                    (
                        clicks.run_if(table_settings::lobby_or_over_table),
                        crate::buildui::transfer::act.run_if(in_state(LobbyShown)),
                    )
                        .chain(),
                    (
                        remember_wheel.after(baylee_client_kit::scroll::scroll_lists),
                        scroll_the_preview.run_if(in_state(LobbyShown)),
                    ),
                    (hovers.run_if(in_state(LobbyShown)), hint::hint_hovers),
                    // The motion decides which panels are drawn, and the
                    // pose lands on the panels the rebuild just stood up.
                    (
                        source::keep_the_code,
                        front::donate::read,
                        front::donate::tick_copied,
                        front::donate::keep_the_codes,
                        front::move_front,
                        front::progress::tick_auth_progress,
                        front::show_scene.before(crate::vista::paint),
                        // A switch the rebuild stands up starts its slide
                        // on the frame it appears, and not from its end.
                        // The page one leaves is kept before the next is
                        // built, and goes from then on.
                        (
                            shell::parting::leave,
                            shell::parting::go,
                            crate::buildui::board::prepare,
                            ui.before(crate::shellkit::controls::animate_toggles),
                        )
                            .chain(),
                        // The control a rebuild stands up under the pointer
                        // is warm on the frame it appears.
                        crate::ambience::warm_the_new,
                        shell::animate_screen_transition,
                        retrace_runs,
                        // The cards take the ring before it and the caret are
                        // made one again.
                        (
                            gateway::begin,
                            gateway::menu_has_the_keys,
                            front::keys::lobby_to_kit,
                        )
                            .chain(),
                        front::pose_front,
                        front::glide_the_stage,
                        // After the rebuild, so a tile or emblem just stood up glows
                        // as the round says on its first frame.
                        front::door::beckon,
                        front::door::animate_front_logo,
                        front::donate::beat,
                        front::donate::dress_aura,
                        front::links::animate_hyperlinks,
                        front::progress::paint_auth_progress,
                    )
                        .chain()
                        .run_if(in_state(LobbyShown)),
                    // The settings over a table, where the lobby's tree
                    // stands no more: drawn where `ui` draws the lobby's.
                    table_settings::draw.before(crate::shellkit::controls::animate_toggles),
                    // After the rebuild, so a music switch it just stood up
                    // says the right thing on its first frame.
                    blink.run_if(table_settings::lobby_or_over_table),
                    (button_style::materialize, crate::shellkit::sheen::dress)
                        .run_if(table_settings::lobby_or_over_table),
                    hint::hint_panel,
                    // The duel's own runs only while there is a duel, and a
                    // text face in the deckbuilder shows its scrollbar too.
                    (
                        (
                            (preview, preview::animate_preview).chain(),
                            crate::face::show_scrollbars,
                        ),
                        (
                            crate::buildui::virtual_rows::update,
                            crate::buildui::virtual_rows::in_deck,
                            (
                                crate::buildui::board::gestures,
                                crate::buildui::board::draw,
                                crate::buildui::board::arrive,
                            )
                                .chain(),
                            crate::buildui::focus::light_the_cursor,
                            crate::buildui::focus::scroll_to_the_cursor,
                            crate::buildui::focus::place_menus,
                            crate::buildui::focus::place_set_popup,
                            crate::buildui::focus::elide_cells,
                        ),
                        (
                            (preview::editions::resolve, thumbnails::load).chain(),
                            thumbnails::prefetch_art,
                            (thumbnails::load_art, thumbnails::palette::paint).chain(),
                            thumbnails::fade_art,
                            deck_frame::animate_deck_frames,
                            crate::shellkit::waiting::fit_bands,
                        ),
                        thumbnails::quantities,
                        waiting,
                    )
                        .chain()
                        .run_if(in_state(LobbyShown)),
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (menus::animate, crate::shellkit::states::animate_skeletons)
                    .after(ui)
                    .run_if(in_state(LobbyShown)),
            )
            // After `Update` and layout, so that newly built panels have their
            // computed width and whatever else wrote a colour this frame has
            // written it first.
            .add_systems(
                PostUpdate,
                (
                    front::pose_front,
                    front::fade_front,
                    front::fade_primary_surfaces,
                    front::terms::read_the_terms,
                )
                    .chain()
                    .after(bevy::ui::UiSystems::Layout)
                    .run_if(in_state(LobbyShown)),
            )
            // After layout, which is what says whether a page runs over, and
            // before the frame's visibility is passed down: a bar that stops
            // being needed is gone from the picture that shows why.
            .add_systems(
                PostUpdate,
                (
                    scrollbars::remember_bars
                        .after(baylee_client_kit::scrollbars::show_when_needed)
                        .after(bevy::ui::UiSystems::Layout)
                        .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
                    field::keep_caret_in_view
                        .after(bevy::ui::UiSystems::Layout)
                        .before(bevy::ui::UiSystems::PostLayout),
                ),
            )
            .add_systems(
                Update,
                (
                    leave_clicks,
                    leave_keys
                        .after(crate::hud::log_search::finished_keys)
                        .after(crate::outside::TellTheTable),
                )
                    .run_if(in_state(DuelPhase::Finished)),
            )
            // The front door's half of the kit's focus (`front::keys`), and
            // the terms sheet's: after the walker moved focus, before the
            // tree is drawn again.
            .add_systems(
                Update,
                (
                    // After `Esc` or a click put the settings over a table
                    // away, so the search lets the caret go the same frame;
                    // and in every phase, so a close this group's own Enter
                    // made is followed the next frame even at a table, where
                    // the lobby's systems stop with the screen. It writes
                    // only when the two flags differ.
                    crate::settingsui::keys::settings_over
                        .after(table_settings::close_on_escape)
                        .after(clicks),
                    // Enter on a settings control, and the kit's focus and
                    // the lobby's caret as one (the search): over a table too.
                    (
                        front::keys::activate_by_key,
                        front::keys::kit_to_lobby,
                        front::keys::unpark_on_placement,
                        front::keys::lobby_to_kit,
                    )
                        .chain()
                        .run_if(table_settings::lobby_or_over_table),
                    (
                        front::terms::follow_the_session,
                        front::terms::follow_the_language,
                        front::terms::terms_keys,
                        front::terms::read_the_terms,
                        front::terms::place_sheet_focus,
                    )
                        .chain()
                        .run_if(in_state(LobbyShown)),
                )
                    .chain()
                    .after(crate::shellkit::focus::FocusSystems)
                    .after(poll)
                    .after(scrollbars::remember)
                    .before(ui),
            )
            // The settings over a table (`table_settings`): asked for by the
            // game menu; `Esc` puts them away before the lobby's keyboard
            // reads it, and the table being put down puts them away too.
            .add_systems(
                Update,
                (
                    table_settings::open_asked.before(table_settings::draw),
                    table_settings::forget_game_rules,
                    table_settings::close_on_escape.before(keyboard),
                )
                    .run_if(in_state(DuelPhase::Playing)),
            )
            .add_systems(OnExit(DuelPhase::Playing), table_settings::put_away)
            // The settings screen's controls read back (WP5).
            .add_systems(
                Update,
                (
                    crate::settingsui::keys::mirror_in_use,
                    crate::settingsui::keys::slider_keys,
                    crate::settingsui::keys::apply_sliders,
                    crate::settingsui::keys::follow_nav,
                    crate::settingsui::keys::watch_trial,
                    crate::settingsui::keys::copy_out,
                )
                    .chain()
                    .after(crate::shellkit::focus::FocusSystems)
                    .run_if(table_settings::lobby_or_over_table),
            )
            // The shell keymap: the lobby says what is open, and answers
            // the screen moves a shell key asks for (`shortcuts`).
            .add_systems(
                Update,
                (
                    (
                        shortcuts::write_stack.in_set(crate::shellkit::keys::StackSystems),
                        // After the lobby's own typing, so the key that moves
                        // the caret into a field is not typed into it (`/`).
                        // And before the tree is drawn, so what a key opened
                        // (the builder's Export) is on screen that frame;
                        // unordered, it was sometimes a frame late.
                        shortcuts::run_fired
                            .after(crate::shellkit::keys::KeySystems)
                            .after(keyboard)
                            .before(ui),
                    )
                        .run_if(in_state(LobbyShown)),
                    shortcuts::focus_the_settings_search
                        .after(crate::shellkit::keys::KeySystems)
                        .after(crate::shellkit::focus::FocusSystems)
                        .run_if(table_settings::lobby_or_over_table),
                ),
            )
            // The Decks screen's Undo, Play's first-run house list (WP2,
            // WP3), and the menus placed once laid out.
            .add_systems(
                Update,
                (
                    decks::undo_clock,
                    decks::write_clipboard,
                    decks::paste_or_drop,
                    play::ask_for_house,
                    (room::aidecks::tend, room::assist::tend).chain(),
                    play::follow_the_room,
                    // After the mailbox and the clicks: what they left to be
                    // done of the way back to the table is done this frame.
                    over::go_on.after(poll).before(ui),
                    // The Replays tab reads its lists, and a replay asked
                    // for is opened (after the mailbox, before the tree).
                    (replays::visit, replays::open_replay)
                        .after(poll)
                        .before(ui),
                )
                    .run_if(in_state(LobbyShown)),
            )
            .add_systems(
                PostUpdate,
                (
                    (
                        // And before visibility is passed down: a menu drawn
                        // anew is there for the pointer in its first frame.
                        menus::place
                            .after(bevy::ui::UiSystems::Layout)
                            .before(bevy::ui::UiSystems::PostLayout)
                            .before(
                                bevy::camera::visibility::VisibilitySystems::VisibilityPropagate,
                            ),
                        crate::buildui::focus::place_menus
                            .after(bevy::ui::UiSystems::Layout)
                            .before(bevy::ui::UiSystems::PostLayout),
                        crate::buildui::focus::place_set_popup
                            .after(bevy::ui::UiSystems::Layout)
                            .before(bevy::ui::UiSystems::PostLayout),
                        crate::buildui::focus::elide_cells.after(bevy::ui::UiSystems::Layout),
                        room::fit_set_faces.after(bevy::ui::UiSystems::Layout),
                        crate::buildui::sample_hand::reveal.after(bevy::ui::UiSystems::Layout),
                        memorial::return_focus
                            .after(focusing::follow_focus)
                            .before(crate::shellkit::focus::FocusVisuals),
                    )
                        .run_if(in_state(LobbyShown)),
                    (
                        focusing::follow_focus,
                        crate::settingsui::keys::scroll_to_jump.after(bevy::ui::UiSystems::Layout),
                    )
                        .run_if(table_settings::lobby_or_over_table),
                ),
            )
            // The keyboard on the stops the screens draw (WP2, WP3): Enter
            // and Space, a tile's own keys, a screen's first focus.
            .add_systems(
                Update,
                (
                    (
                        focusing::keys_press,
                        focusing::initial_focus,
                        focusing::down_from_search,
                    )
                        .run_if(table_settings::lobby_or_over_table),
                    // And before the book is written: what a key means is
                    // what stood there when it was struck.
                    focusing::tile_keys
                        .before(home::Measured)
                        .run_if(in_state(LobbyShown)),
                )
                    .after(crate::shellkit::focus::FocusSystems)
                    // Before the tree is drawn: a press a key made lands in
                    // this frame's tree, and the focused entity a key reads
                    // is not one a rebuild has just despawned (unordered,
                    // Enter on the Create-table sheet found no focus).
                    .before(ui),
            )
            // In every phase: a table is where most pictures and text are
            // asked for.
            .init_resource::<crate::cardtext::TextGateway>()
            .add_systems(Update, (art_follows_the_session, text_follows_the_session))
            .init_resource::<card_fill::FillBoard>()
            .add_systems(
                Update,
                (
                    card_fill::steer.after(art_follows_the_session),
                    card_fill::stand_panel
                        .after(card_fill::show_mark)
                        .before(card_fill::show),
                    (
                        card_fill::read,
                        card_fill::show.after(card_fill::read).after(ui),
                        card_fill::show_mark.after(card_fill::read).after(ui),
                        card_fill::update_panel.after(card_fill::stand_panel),
                    )
                        .run_if(in_state(LobbyShown)),
                ),
            )
            .add_systems(OnEnter(DuelPhase::Closed), came_back)
            .add_systems(OnEnter(LobbyShown), spawn_camera)
            .add_systems(OnExit(LobbyShown), shell::parting::go_away)
            .init_resource::<Hovered>()
            .add_message::<PointerOver>()
            .add_message::<PointerOut>()
            .add_message::<bevy::picking::events::PointerPress>()
            .add_message::<PointerRelease>()
            .add_message::<bevy::picking::pointer::PointerInput>()
            .add_systems(
                OnExit(LobbyShown),
                (
                    teardown,
                    despawn_preview,
                    hint::despawn_hint,
                    shortcuts::clear_stack,
                ),
            )
            .add_systems(
                Update,
                spawn_leave_button.run_if(in_state(DuelPhase::Finished)),
            )
            .add_systems(OnExit(DuelPhase::Finished), despawn_leave_button);
    }
}

/// The deck builder's systems beside the lobby's: Enter on a focused
/// control, its keyboard place and the kit's focus as one, its draft, its
/// save state — after the kit's focus and the lobby's keys, before the tree
/// is drawn.
/// The lobby's own tree stands aside while the kit's gallery is up: the
/// gallery's panels are translucent, and the contrast check is to read the
/// painting under them, as a shell screen's would, not a lobby button behind
/// them.
#[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
fn hide_for_the_gallery(
    gallery: Res<crate::shellkit::gallery::Gallery>,
    mut roots: Query<(&mut Visibility, Ref<LobbyRoot>)>,
) {
    for (mut shown, root) in &mut roots {
        if !gallery.is_changed() && !root.is_added() {
            continue;
        }
        let want = if gallery.open {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        if *shown != want {
            *shown = want;
        }
    }
}

fn install_builder(app: &mut App) {
    app.init_resource::<crate::buildui::virtual_rows::ListProbe>()
        .add_systems(
            Update,
            (
                build_press::activate_focused,
                crate::buildui::focus::follow,
                crate::buildui::draft::keep_the_draft,
                crate::buildui::draft::follow_the_save,
            )
                .chain()
                .after(crate::shellkit::focus::FocusSystems)
                .after(keyboard)
                .before(ui)
                .run_if(in_state(LobbyShown)),
        )
        // The printing picker's card, where its picture never comes: after
        // the frame's tree is drawn, and in a schedule of its own so that it
        // moves no system in `Update`.
        .add_systems(
            PostUpdate,
            crate::buildui::print_picker::face_lost_art.run_if(in_state(LobbyShown)),
        );
}

// ------------------------------------------------------------- resources
