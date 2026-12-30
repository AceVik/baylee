//! The curtain (#256), driven through `poll_host` and `flush_outbox`: when
//! this seat says it has drawn its table, and what it holds back until the
//! table is open.
//!
//! Through the real message loop rather than against `Duel` alone, because
//! both halves are wiring: a `ready` nobody calls holds every table behind
//! the engine's whole wait, and an outbox that is not held loses the
//! standing ability orders the client sends the moment it has a view.

use super::*;
use baylee_client_core::test_support::ViewBuilder;
use std::sync::{Arc, Mutex};

/// A host the test feeds frame by frame, which writes down what it was told.
struct Stage {
    inbox: Arc<Mutex<Vec<HostMessage>>>,
    told: Arc<Mutex<Vec<&'static str>>>,
}

impl DuelHost for Stage {
    fn poll(&mut self) -> Vec<HostMessage> {
        std::mem::take(&mut *self.inbox.lock().unwrap())
    }
    fn submit(&mut self, _: PlayerAction) {
        self.told.lock().unwrap().push("action");
    }
    fn ready(&mut self) {
        self.told.lock().unwrap().push("ready");
    }
    fn seat(&self) -> PlayerId {
        PlayerId::new(0)
    }
    fn link(&self) -> LinkState {
        LinkState::Up
    }
}

/// An open duel over a [`Stage`], with the two systems under test.
struct Table {
    app: App,
    inbox: Arc<Mutex<Vec<HostMessage>>>,
    told: Arc<Mutex<Vec<&'static str>>>,
}

impl Table {
    fn new() -> Self {
        let inbox = Arc::new(Mutex::new(Vec::new()));
        let told = Arc::new(Mutex::new(Vec::new()));
        let mut app = App::new();
        app.add_plugins(bevy::asset::AssetPlugin::default())
            .add_plugins(bevy::state::app::StatesPlugin)
            .init_asset::<Image>();
        let textures = {
            let mut images = app.world_mut().resource_mut::<Assets<Image>>();
            textures::CardTextures::new(&mut images, 1 << 20)
        };
        app.insert_resource(textures)
            .init_resource::<Duel>()
            .init_state::<DuelPhase>()
            .add_message::<DuelReport>()
            .add_message::<crate::Sent>()
            .insert_resource(InstalledHost(Box::new(Stage {
                inbox: inbox.clone(),
                told: told.clone(),
            })))
            .add_systems(Update, (poll_host, flush_outbox).chain());
        // `poll_host` reads nothing in `Closed`, where a phase starts.
        app.world_mut()
            .resource_mut::<NextState<DuelPhase>>()
            .set(DuelPhase::Opening);
        app.update();
        Self { app, inbox, told }
    }

    /// The host hands these over, and a frame runs.
    fn hear(&mut self, messages: Vec<HostMessage>) {
        self.inbox.lock().unwrap().extend(messages);
        self.app.update();
    }

    fn told(&self) -> Vec<&'static str> {
        self.told.lock().unwrap().clone()
    }

    fn duel(&mut self) -> Mut<'_, Duel> {
        self.app.world_mut().resource_mut::<Duel>()
    }
}

fn view() -> HostMessage {
    HostMessage::View(Box::new(ViewBuilder::new(2).build()), None)
}

fn statics() -> HostMessage {
    HostMessage::Static(Box::new(baylee_client_core::test_support::statics(2)))
}

/// The seat says it is ready once its first view is built, and once only:
/// every later view, and the curtain, leave it said.
#[test]
fn a_seat_says_it_is_ready_when_its_first_view_is_built() {
    let mut table = Table::new();
    table.hear(vec![statics()]);
    assert_eq!(table.told(), [] as [&str; 0], "no view, nothing drawn");
    table.hear(vec![view()]);
    assert_eq!(table.told(), ["ready"]);
    table.hear(vec![view(), view()]);
    assert_eq!(table.told(), ["ready"], "said once");
    table.hear(vec![HostMessage::Curtain, statics(), view()]);
    assert_eq!(table.told(), ["ready"], "and never again once it is open");
}

/// A seat that attaches again before the table is open opens with the
/// payload again, and the engine may not have heard it: it says it again.
#[test]
fn a_seat_that_attaches_again_before_the_curtain_says_it_again() {
    let mut table = Table::new();
    table.hear(vec![statics(), view()]);
    table.hear(vec![statics(), view()]);
    assert_eq!(table.told(), ["ready", "ready"]);
}

/// Nothing leaves before the table is open, and nothing is lost either:
/// what was queued goes out on the frame the curtain arrives.
#[test]
fn the_outbox_is_held_until_the_curtain_and_sent_with_it() {
    let mut table = Table::new();
    let hand = HostMessage::Choice(
        Box::new(Pending::Mulligan {
            player: PlayerId::new(0),
            taken: 0,
            next_is_free: false,
            can_take: true,
        }),
        None,
    );
    table.hear(vec![statics(), view(), hand]);
    table.duel().submit(PlayerAction::MulliganKeep);
    table.hear(vec![]);
    table.hear(vec![]);
    assert_eq!(table.told(), ["ready"], "sent before the table was open");
    assert_eq!(table.duel().outbox().len(), 1, "and it is still queued");

    table.hear(vec![HostMessage::Curtain]);
    assert_eq!(table.told(), ["ready", "action"]);
    assert!(table.duel().outbox().is_empty());
}

/// The engine keeps a seat's standing orders for the whole game, so none is
/// sent twice (#285): not when a `GameStatic` is re-sent because the seat
/// earned a printing, and not when the seat comes back after a drop, which
/// opens on the same payloads and the curtain.
#[test]
fn a_standing_order_is_sent_once_a_game() {
    use baylee_client_core::recall::{Entry, Span};
    let mut table = Table::new();
    let mut prefs = prefs::Prefs::default();
    let ability = baylee_core::ids::AbilityRef::new(baylee_core::ids::CardIndex::new(12), 0);
    prefs.edit().recall.push(Entry {
        pass: true,
        ..Entry::empty(ability.into(), Span::Always)
    });
    table
        .app
        .insert_resource(prefs)
        .add_systems(Update, run_autopilot.after(poll_host).before(flush_outbox));
    let shown = || {
        HostMessage::View(
            Box::new(
                ViewBuilder::new(2)
                    .with_battlefield(
                        1,
                        vec![baylee_client_core::test_support::printed(
                            200, 1, "Shown", 12,
                        )],
                    )
                    .build(),
            ),
            None,
        )
    };
    table.hear(vec![statics(), shown()]);
    table.hear(vec![HostMessage::Curtain]);
    assert_eq!(
        table.told(),
        ["ready", "action"],
        "the order, once the table is open"
    );

    table.hear(vec![statics(), shown()]);
    table.hear(vec![]);
    assert_eq!(
        table.told(),
        ["ready", "action"],
        "a print table re-sent mid-game"
    );

    table.hear(vec![statics(), shown(), HostMessage::Curtain]);
    table.hear(vec![]);
    assert_eq!(
        table.told(),
        ["ready", "action"],
        "a reconnect to the same game"
    );
}

/// The renderer, when installed, owns readiness. Packet receipt cannot
/// release the cover or tell the server that an invisible table is ready.
#[test]
fn a_rendered_client_never_acknowledges_just_the_first_view() {
    let mut table = Table::new();
    table.app.init_resource::<crate::journey::Journey>();
    table.hear(vec![statics(), view()]);
    assert!(table.told().is_empty());
    assert_eq!(
        *table.app.world().resource::<State<DuelPhase>>().get(),
        DuelPhase::Opening
    );
    table.hear(vec![HostMessage::Curtain]);
    assert!(table.told().is_empty());
    assert_eq!(
        *table.app.world().resource::<State<DuelPhase>>().get(),
        DuelPhase::Opening
    );
}

/// The pass-only priority in front of the seat, as 01a24b77 had it after
/// Recruiter of the Guard's search resolved: empty stack, nothing castable.
fn pass_only_priority() -> HostMessage {
    HostMessage::Choice(
        Box::new(Pending::Priority {
            player: PlayerId::new(0),
            legal: Box::new(baylee_engine::choice::LegalActions {
                can_pass: true,
                ..Default::default()
            }),
        }),
        None,
    )
}

/// #18 (01a24b77): an automation setting answers no question. The engine
/// leaves the question standing and, for a setting that already stands,
/// sends no frame at all — so a client that dropped its question for one
/// stood with nothing to answer, every key dead, until the reconnect window
/// lost the game. The question stays until a real answer goes out.
#[test]
fn an_automation_setting_leaves_the_question_standing() {
    use baylee_engine::choice::PriorityHold;
    let mut table = Table::new();
    table.hear(vec![statics(), view(), HostMessage::Curtain]);
    table.hear(vec![pass_only_priority()]);
    assert!(table.duel().interaction.is_some(), "the seat is asked");

    table
        .duel()
        .submit(PlayerAction::SetPriorityHold(PriorityHold::Always));
    table.hear(vec![]);
    assert_eq!(table.told(), ["ready", "action"], "the setting went out");
    assert!(
        table.duel().interaction.is_some(),
        "and the question it did not answer is still there to answer"
    );

    assert!(
        table
            .duel()
            .interaction
            .as_ref()
            .is_some_and(baylee_client_core::Interaction::is_mine),
        "still this seat's own, for Space to pass"
    );

    table.duel().submit(PlayerAction::PassPriority);
    table.hear(vec![]);
    assert!(
        table.duel().interaction.is_none(),
        "a real answer hands the question back to the engine"
    );
}

/// The other half of #18: "let the stack resolve" over an empty stack is a
/// hold the engine drops before it begins, and answers with nothing; the
/// key sends no such promise.
#[test]
fn the_resolve_key_sends_nothing_over_an_empty_stack() {
    let mut table = Table::new();
    table.hear(vec![statics(), view(), HostMessage::Curtain]);
    table.hear(vec![pass_only_priority()]);
    assert_eq!(table.duel().hold_action(false), None);
    assert!(
        table.duel().hold_action(true).is_some(),
        "nothing more this turn still holds"
    );
}

/// An open table with a standing "let it resolve" order for a card that is
/// not on it yet, the autopilot running, and a clock the test moves.
fn table_with_an_order() -> Table {
    use baylee_client_core::recall::{Entry, Span};
    let mut table = Table::new();
    let mut prefs = prefs::Prefs::default();
    let ability = baylee_core::ids::AbilityRef::new(baylee_core::ids::CardIndex::new(12), 0);
    prefs.edit().recall.push(Entry {
        pass: true,
        ..Entry::empty(ability.into(), Span::Always)
    });
    table
        .app
        .insert_resource(prefs)
        .init_resource::<Time<Real>>()
        .add_systems(Update, run_autopilot.after(poll_host).before(flush_outbox));
    table.hear(vec![statics(), view(), HostMessage::Curtain]);
    table
}

/// The seat's own upkeep, which the standard rail skips, with the card the
/// order is about in view.
fn upkeep(seq: u64) -> Vec<HostMessage> {
    let mut view = ViewBuilder::new(2)
        .with_battlefield(
            1,
            vec![baylee_client_core::test_support::printed(
                200, 1, "Shown", 12,
            )],
        )
        .build();
    view.seq = seq;
    view.phase = baylee_view::Phase::Beginning;
    view.step = baylee_view::Step::Upkeep;
    let asked = Pending::Priority {
        player: PlayerId::new(0),
        legal: Box::new(baylee_engine::choice::LegalActions {
            can_pass: true,
            lands: vec![baylee_core::ids::ObjectId::new(9, 0)],
            ..Default::default()
        }),
    };
    vec![
        HostMessage::View(Box::new(view), None),
        HostMessage::Choice(Box::new(asked), None),
    ]
}

/// A setting is answered with the standing question sent again, so a pass
/// made before that copy arrives would be made twice, and the second one
/// would pass the next stop.
#[test]
fn the_standing_orders_pass_once_when_a_setting_brings_the_question_back() {
    let mut table = table_with_an_order();
    table.hear(upkeep(1));
    assert_eq!(table.told(), ["ready", "action"], "the order first");
    table.hear(vec![]);
    table.hear(vec![]);
    assert_eq!(
        table.told(),
        ["ready", "action"],
        "no pass while the order is unanswered"
    );
    table.hear(upkeep(2));
    table.hear(vec![]);
    assert_eq!(
        table.told(),
        ["ready", "action", "action"],
        "one pass, at the question the order brought back"
    );
}

/// A setting that changes nothing is answered with nothing: the wait ends.
#[test]
fn a_setting_nobody_answers_holds_the_standing_orders_only_briefly() {
    let mut table = table_with_an_order();
    table.hear(upkeep(1));
    table.hear(vec![]);
    assert_eq!(table.told(), ["ready", "action"]);
    table
        .app
        .world_mut()
        .resource_mut::<Time<Real>>()
        .advance_by(std::time::Duration::from_secs(3));
    table.hear(vec![]);
    assert_eq!(table.told(), ["ready", "action", "action"]);
}
