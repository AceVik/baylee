//! [`Duel::rewind`]: what a [`crate::host::HostMessage::Jump`] does to the
//! duel (§7.1, "`HostMessage::Jump` in `Duel`").
//!
//! The table is about to be told another moment of the game from its first
//! log line, so everything the duel derived from the frames it was told is
//! forgotten, and everything that is the player's (where the camera stands,
//! which panels are open, how the hand is ordered) stays.
//!
//! Every field is named below, on purpose without `..Default::default()`: a
//! field added to `Duel` does not compile here until somebody says whether a
//! jump keeps it or forgets it.

use std::mem::take;

use crate::Duel;

impl Duel {
    /// Forgets what the frames told, keeps what the player chose.
    #[allow(clippy::too_many_lines)]
    // one line per field of `Duel`, by design
    // `Default::default()` is what forgetting a field means here, whatever
    // its type; naming each type would say nothing more.
    #[allow(clippy::default_trait_access)]
    pub fn rewind(&mut self) {
        let old = take(self);
        *self = Duel {
            #[cfg(feature = "dev-control")]
            past: std::mem::take(&mut self.past),
            #[cfg(feature = "dev-control")]
            hold_house_turn: false,
            // ---- forgotten: the question and every answer being built.
            // A replay asks nothing; a jump from the end takes the end's
            // `GameOver` down with the interaction that held it.
            combat_auto: None,
            keep_targets: None,
            target_page: 0,
            target_filter: None,
            interaction: None,
            mulligans: Default::default(),
            mana_run: None,
            pay_staged: Default::default(),
            pay_for: None,
            pay_colours: None,
            pay_first: None,
            pay_reason: None,
            reachable: Default::default(),
            suspend_reach: Default::default(),
            foretell_reach: Default::default(),
            ability_reach: Default::default(),
            activatable: Default::default(),
            proposed: Default::default(),
            x_targets: Default::default(),
            ability_menu: None,
            granted_menu: Default::default(),
            cast_menu: None,
            cast_answer: None,
            cast_price: None,
            life_answers: None,
            settled_deed: None,
            mode_ticks: baylee_client_core::modepick::Ticks::default(),
            ability_pick: 0,
            ability_page: 0,
            ability_tap: None,
            armed: None,
            owed_plan: None,
            carried_plan: None,
            priority_legal: None,
            outbox: Vec::new(),
            seat_settings_outbox: Vec::new(),
            // A replay is no table the player pays at: its stream starts
            // empty and never writes (no record tells a replay any line).
            mana_stream: Default::default(),
            mana_clock: None,
            subtype_filter: String::new(),
            naming: Default::default(),
            pool_facts: Default::default(),
            list_shelf: Default::default(),
            subtype_group: 0,
            decision_fold: Default::default(),
            stack_selected: None,
            stack_stop_requested: false,
            autopilot: None,
            keep_reveal_ready: false,
            // ---- forgotten: what was read off the difference between two
            // views. Across a jump there is no difference to read: a life
            // total that moved by five turns is no flash, no cue.
            view: None,
            table_mana: [0.0; 5],
            protections: Default::default(),
            board: None,
            life_flash: Default::default(),
            ring_signs: Default::default(),
            dungeons: Default::default(),
            tally: Default::default(),
            cues: Default::default(),
            strikes: Vec::new(),
            impacts: Default::default(),
            clock: Default::default(),
            ranked_clock_running: None,
            seat_clocks: Default::default(),
            lost_seats: Default::default(),
            // ---- forgotten: the log, told again from line 0, and the
            // reveals held up off it (a telling from line 0 reveals nothing).
            log: Default::default(),
            reveals: Default::default(),
            planes: Default::default(),
            glass: Default::default(),
            throws: Default::default(),
            reveal_fold: Default::default(),
            hovered_log: None,
            trigger_sheet: None,
            trigger_answer: None,
            triggers: Default::default(),
            // ---- forgotten: the end. A jump back takes the end sheet down.
            closed: None,
            last_error: None,
            ai_said: Vec::new(),
            // ---- forgotten: a hover names an object the next board may not
            // hold; the next pointer move finds it again.
            hovered: None,
            hovered_pile: None,
            hovered_at: None,
            // ---- forgotten: a tear is a passage between two seatings, and
            // a jump places the table where it lands.
            tear: None,
            regroup: None,
            stayed_after_loss: false,
            // ---- kept: the table itself, the player's arrangement and
            // camera, laid out again from the next view.
            table_pattern: old.table_pattern,
            // Counts on: the first question after a jump is a new one too.
            question_number: old.question_number,
            // ---- forgotten: a replay answers nothing, so nothing is put
            // aside or half built in one.
            kept_draft: None,
            in_flight: None,
            aside: Default::default(),
            answered_for: Default::default(),
            written: Default::default(),
            hand_order: old.hand_order,
            hand_groups: old.hand_groups,
            statics: old.statics,
            // The replay roster contains only the names on its own tape.
            participant_names: Default::default(),
            layout: old.layout,
            visiting: old.visiting,
            inspection: old.inspection,
            permanent_fan: None,
            arrangement: old.arrangement,
            arrangement_game: old.arrangement_game,
            arrangement_menu: old.arrangement_menu,
            arrangement_remember: old.arrangement_remember,
            follow: old.follow,
            follow_pending: old.follow_pending,
            follow_since: old.follow_since,
            follow_now: old.follow_now,
            follow_settling: old.follow_settling,
            // A jump lands on another moment, whose control the next view
            // says; the chair shown is read again from it.
            perspective: Default::default(),
            perspective_epoch: old.perspective_epoch.wrapping_add(1),
            control_follow_off: old.control_follow_off,
            lands_take_two: old.lands_take_two,
            mana_payment: old.mana_payment,
            mana_preview: None,
            mana_format: old.mana_format,
            arrangement_menu_asked: old.arrangement_menu_asked,
            arrangement_latch: old.arrangement_latch,
            interest_laid: old.interest_laid,
            boards: Default::default(),
            // The player's placements and the arranging hands: the next view
            // lays the boards again over its ring.
            free: old.free,
            canvas_aspect: old.canvas_aspect,
            canvas_frame: old.canvas_frame,
            attack_list_folded: old.attack_list_folded,
            // ---- kept: panels and their places, the player's.
            hand_drawer: old.hand_drawer,
            hand_shown: old.hand_shown,
            hand_drawn_open: old.hand_drawn_open,
            hand_keeps: old.hand_keeps,
            hand_carried: false,
            hand_scroll: old.hand_scroll,
            rows: old.rows,
            resize_drag: old.resize_drag,
            tray_drag: old.tray_drag,
            tray_restore: old.tray_restore,
            tray_stand: old.tray_stand,
            browser: old.browser,
            game_menu: old.game_menu,
            steps_open: old.steps_open,
            tower_inventory: old.tower_inventory,
            log_open: old.log_open,
            // The chat's door is a press this frame; the panel's being the
            // chat window is the session's, which a jump does not change.
            chat_door: None,
            chat_panel: old.chat_panel,
            ai_log_open: old.ai_log_open,
            ai_log_heard: old.ai_log_heard,
            report_asked: old.report_asked,
            settings_asked: old.settings_asked,
            concede_armed: old.concede_armed,
            leave_armed: old.leave_armed,
            departing: old.departing,
            leave_asked: old.leave_asked,
            // ---- kept: facts of this table, not of a moment in it.
            ability_orders_applied: old.ability_orders_applied,
            setting_in_flight: None,
            searches: {
                let mut searches = old.searches;
                searches.let_go();
                searches
            },
            recall: {
                let mut recall = old.recall;
                recall.let_go();
                recall
            },
            priority_stops: old.priority_stops,
            known_cards: old.known_cards,
            curtain_up: old.curtain_up,
            ready_sent: old.ready_sent,
            own_deck: old.own_deck,
            watching: old.watching,
            watching_friend: None,
            spectators: old.spectators,
            administrator: old.administrator,
            link_note: old.link_note,
            replay: old.replay,
            starter_given: old.starter_given,
            opening: Default::default(),
            kept_back: Default::default(),
        };
    }
}
