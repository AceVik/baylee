//! Tables for the Mana-AI's tests: a real `Session` with a given hand and
//! board, taken to the seat's first main phase, and the question the engine
//! is asked there (`MANA-CLIENT-TESTPLAN.md` §F's scenes, §G's S0).
#![allow(dead_code, reason = "Each test file uses a part of it")]

use baylee_ai::mana::{Engine, Payment, Question, model};
use baylee_client_core::manaplan::Plan;
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::mana::ManaCost;
use baylee_core::preset::{AIProfile, FormatId, GamePreset, SeatController};
use baylee_engine::choice::{CastModeKind, LegalActions, Pending, PlayerAction};
use baylee_gamehost::Session;
use baylee_view::{Phase, PlayerView};

/// The seat asked about.
pub const ME: PlayerId = PlayerId::new(0);
/// Its opponent.
pub const THEM: PlayerId = PlayerId::new(1);
/// The format the questions name: Commander (`FormatId::Commander as u8`).
pub const COMMANDER: u8 = FormatId::Commander as u8;

/// The house deck the scenario tables of the labeler use
/// (`baylee_train::mana4::scenario`): its library behind the hands.
const DECK: &str = include_str!("../../../../data/decks/victory.txt");

/// A two-seat preset: `me` and `them` each `(hand, battlefield)` by card
/// name, `ME` going first, every seat the house's.
pub fn preset(me: (&[&str], &[&str]), them: (&[&str], &[&str]), seed: u64) -> GamePreset {
    let deck = baylee_cards::decks::house_deck(DECK).expect("the victory deck");
    let mut preset = baylee_cards::decks::preset_for_all(seed, &[&deck, &deck]);
    preset.format = FormatId::Freeform;
    preset.modifiers.clear();
    preset.house_rules.starting_player = Some(ME.get());
    let card = |name: &str| {
        let mut entry = preset.seats[0].deck[0];
        entry.card = baylee_cards::decks::by_name(name).unwrap_or_else(|| panic!("card {name}"));
        entry.rule_print = None;
        entry.choices = baylee_core::card_metadata::DeckChoices::default();
        entry
    };
    let sides = [me, them].map(|(hand, board)| {
        (
            hand.iter().map(|name| card(name)).collect::<Vec<_>>(),
            board.iter().map(|name| card(name)).collect::<Vec<_>>(),
        )
    });
    for (spec, (hand, board)) in preset.seats.iter_mut().zip(sides) {
        spec.controller = SeatController::Ai(AIProfile::STEADY);
        spec.commanders.clear();
        spec.starting_hand = Some(hand);
        spec.starting_battlefield = board;
    }
    preset
}

/// The session of [`preset`], every seat taken over by the test.
pub fn table(me: (&[&str], &[&str]), them: (&[&str], &[&str])) -> Session {
    let mut session = Session::new(&preset(me, them, 915)).expect("a table");
    session.take_over(ME);
    session.take_over(THEM);
    session
}

/// Passes (keeping every hand) until `ME` has priority in its first main
/// phase with an empty stack; what it is offered and sees there.
pub fn first_main(session: &mut Session) -> (LegalActions, PlayerView) {
    for _ in 0..96 {
        if let Pending::Priority { player, .. } = session.pending()
            && *player == ME
        {
            let (pending, view) = session.view_for_with_context(ME).expect("a view");
            if view.active == ME && matches!(view.phase, Phase::FirstMain) && view.stack.is_empty()
            {
                let Pending::Priority { legal, .. } = pending else {
                    unreachable!("asked for priority");
                };
                return (*legal, view);
            }
        }
        let player = session.pending().asked().expect("someone is asked");
        let action = match session.pending() {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers {
                attackers: Vec::new(),
            },
            other => panic!("unexpected setup decision {other:?}"),
        };
        session.act(player, action).expect("a setup answer");
    }
    panic!("the main phase was not reached");
}

/// One table at `ME`'s first main phase: the view, the offer, and the
/// question about a card of its hand.
pub struct Scene {
    pub name: &'static str,
    pub session: Session,
    pub view: PlayerView,
    pub legal: LegalActions,
}

impl Scene {
    /// `ME` holds `hand` with `board` in play; the opponent has nothing.
    pub fn new(name: &'static str, hand: &[&str], board: &[&str]) -> Self {
        let mut session = table((hand, board), (&[], &[]));
        let (legal, view) = first_main(&mut session);
        Self {
            name,
            session,
            view,
            legal,
        }
    }

    /// The hand card named `name`.
    pub fn card(&self, name: &str) -> ObjectId {
        self.view
            .hand
            .iter()
            .find(|hand| hand.name == name)
            .unwrap_or_else(|| panic!("{}: no {name} in hand", self.name))
            .id
    }

    /// The price of casting `card` from the hand, as the engine reads it.
    pub fn price(&self, card: ObjectId) -> ManaCost {
        let hand = self
            .view
            .hand
            .iter()
            .find(|hand| hand.id == card)
            .expect("a hand card");
        baylee_ai::mana::price_of(&self.view, &self.legal, hand)
            .expect("a card with a price")
            .0
    }

    /// The seat's floating mana.
    pub fn pool(&self) -> baylee_view::ManaPoolView {
        let actor = self.view.decision_player.unwrap_or(self.view.seat);
        self.view.seat(actor).expect("the seat").mana_pool
    }

    /// The planner's payment of `card`, as the house and the census make it.
    pub fn plan(&self, card: ObjectId) -> Option<Plan> {
        baylee_ai::plan_for_spell(
            &self.price(card),
            &self.pool(),
            &self.view,
            &self.legal,
            card,
            CastModeKind::Normal,
        )
    }

    /// The question about paying for `card` at `cost`.
    pub fn question<'a>(&'a self, card: ObjectId, cost: &'a ManaCost) -> Question<'a> {
        Question {
            view: &self.view,
            legal: &self.legal,
            spell: card,
            way: CastModeKind::Normal,
            cost,
            format: Some(COMMANDER),
        }
    }

    /// The planner over only the permanents `admit` lets through.
    pub fn replan(&self, card: ObjectId, admit: &dyn Fn(ObjectId) -> bool) -> Option<Plan> {
        baylee_ai::plan_for_spell_among(
            &self.price(card),
            &self.pool(),
            &self.view,
            &self.legal,
            card,
            CastModeKind::Normal,
            admit,
        )
    }

    /// `engine.decide` about `card` in `mode`, with the planner's own plan
    /// (or `heuristic` where given) and a replanner that counts its calls.
    pub fn decide(
        &self,
        engine: &mut Engine,
        mode: Payment,
        card: ObjectId,
        heuristic: Option<Plan>,
        calls: &mut usize,
    ) -> Option<Plan> {
        let cost = self.price(card);
        let question = self.question(card, &cost);
        engine.decide(mode, &question, heuristic, &mut |admit| {
            *calls += 1;
            self.replan(card, admit)
        })
    }
}

/// S1: 3 Forest, 2 Island; a {1}{G} creature and a {U}{U} creature.
pub fn s1() -> Scene {
    Scene::new(
        "S1",
        &["Elvish Visionary", "Thassa's Oracle"],
        &["Forest", "Forest", "Forest", "Island", "Island"],
    )
}

/// S2: Forest, Island and a pain land; a {G} creature and a {U} instant.
pub fn s2() -> Scene {
    Scene::new(
        "S2",
        &["Wild Nacatl", "Opt"],
        &["Forest", "Island", "Yavimaya Coast"],
    )
}

/// S3: 2 Forest, Arcane Signet, Llanowar Elves (ready); a {2}{G} sorcery
/// and a {1}{G}{G} creature.
pub fn s3() -> Scene {
    Scene::new(
        "S3",
        &["Cultivate", "Eternal Witness"],
        &["Forest", "Forest", "Arcane Signet", "Llanowar Elves"],
    )
}

/// S0: two lands of two classes that pay alike (Forest and Snow-Covered
/// Forest) and one card for one green mana: two candidates of equal M.
pub fn s0() -> Scene {
    Scene::new("S0", &["Wild Nacatl"], &["Forest", "Snow-Covered Forest"])
}

/// The spell each of S0–S3 asks about.
pub const SPELLS: [(&str, &str); 4] = [
    ("S0", "Wild Nacatl"),
    ("S1", "Elvish Visionary"),
    ("S2", "Wild Nacatl"),
    ("S3", "Eternal Witness"),
];

/// The model that is sure to disagree where two payments tie at the top of
/// M (`model::contrary`).
pub fn contrary() -> Engine {
    Engine::with(model::Model::unverified(&model::contrary(16)))
}

/// The classes the engine lists its payments over (`classes_of`).
pub fn walk(scene: &Scene) -> Vec<baylee_ai::mana::Class> {
    let sources = baylee_ai::seat_mana_sources(&scene.view, &scene.legal);
    baylee_ai::mana::classes_of(&scene.view, &scene.legal, &sources)
}

/// The permanents a candidate taps: of each class, as many as it uses, in
/// id order (as the engine hands a pick to the planner).
pub fn permanents(
    walk: &[baylee_ai::mana::Class],
    candidate: &baylee_mana_net::net2::Candidate,
) -> std::collections::BTreeSet<ObjectId> {
    walk.iter()
        .zip(candidate.used)
        .flat_map(|(class, used)| class.members.iter().copied().take(usize::from(used)))
        .collect()
}

/// The sources a plan taps.
pub fn tapped(plan: &Plan) -> std::collections::BTreeSet<ObjectId> {
    plan.steps.iter().map(|step| step.source).collect()
}

/// The reference's static function for paying `card` alone, over the
/// engine's own classes: whether a count of taps per class pays the spell.
pub struct SpellOnly {
    pub prepared: baylee_mana_net::options::Prepared,
    /// Static classes: the walk's, then what floats.
    pub classes: usize,
    /// The walk's classes.
    pub walk: usize,
}

impl SpellOnly {
    pub fn new(scene: &Scene, card: ObjectId) -> Self {
        use baylee_ai::mana::{Facts, Features, Parts, card_spec, tap_price};
        let (view, legal) = (&scene.view, &scene.legal);
        let sources = baylee_ai::seat_mana_sources(view, legal);
        let walk = baylee_ai::mana::classes_of(view, legal, &sources);
        let prices: Vec<std::collections::BTreeMap<_, _>> = walk
            .iter()
            .map(|class| {
                class
                    .taps
                    .iter()
                    .filter_map(|&tap| Some((tap, tap_price(view, *class.members.first()?, tap))))
                    .collect()
            })
            .collect();
        let restricted = baylee_ai::spend::restricted_sources(view, legal);
        let spell = card_spec(view, legal, card);
        let actor = view.decision_player.unwrap_or(view.seat);
        let parts = Parts::new(
            &Facts {
                view,
                legal,
                sources: &sources,
                restricted: &restricted,
                walk: &walk,
                prices: &prices,
                spell: Some(&spell),
                life: view.seat(actor).map_or(0, |seat| seat.life),
            },
            &[],
            Features::ALL,
        );
        let mut prepared = baylee_mana_net::options::Prepared::with_life(
            &parts.classes,
            &parts.demands,
            parts.life,
        );
        if let Some(payer) = parts.payer {
            prepared = prepared.paying(payer);
        }
        if parts.splittable {
            prepared = prepared.splittable();
        }
        Self {
            prepared,
            classes: parts.classes.len(),
            walk: walk.len(),
        }
    }

    /// Whether `used` (taps per walk class) pays the spell.
    pub fn covers(&self, used: &[u8]) -> bool {
        let mut all = vec![0_u16; self.classes];
        for (slot, &used) in all.iter_mut().zip(&used[..self.walk]) {
            *slot = u16::from(used);
        }
        self.prepared.covers(&all, None)
    }
}

/// A random `BMN2` net of `width` (one round, the planner flag set): every
/// weight any `i8`, every shift in the format's range. Seeded; the seed is
/// the caller's to name.
pub fn random_net(seed: u64, width: usize) -> Vec<u8> {
    use baylee_mana_net::net2::{F_FIELDS, M_FIELDS};
    let mut state = seed;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let d = width;
    let mut out = b"BMN2".to_vec();
    for value in [1, d, 1, 1] {
        out.extend_from_slice(&(value as u32).to_le_bytes());
    }
    let mut layer = |rows: usize, cols: usize| {
        let shift = 1 + (next() >> 11) % 15;
        for value in [rows as u64, cols as u64, shift] {
            out.extend_from_slice(&(value as u32).to_le_bytes());
        }
        for _ in 0..rows * cols {
            out.push(next().to_le_bytes()[2]);
        }
        for _ in 0..rows {
            out.extend_from_slice(&((next() >> 40) as i32 - (1 << 23)).to_le_bytes());
        }
    };
    for _ in 0..3 {
        layer(d, 24);
    }
    layer(d, 3 * d);
    layer(d, 3 * d);
    layer(d, 4 * d + 3);
    layer(d, d + F_FIELDS);
    layer(1, d);
    layer(2, 3 * d);
    layer(M_FIELDS, 2 * d);
    out
}

/// S4: a `{1}{G}` commander in the command zone with 2 Forest and 2 Island.
/// Its card is the commander of seat `ME`; the hand is empty.
pub fn commander_scene() -> Scene {
    let mut preset = preset(
        (&[], &["Forest", "Forest", "Island", "Island"]),
        (&[], &[]),
        915,
    );
    let mut entry = preset.seats[0].deck[0];
    entry.card = baylee_cards::decks::by_name("Elvish Visionary").expect("the commander");
    entry.rule_print = None;
    entry.choices = baylee_core::card_metadata::DeckChoices::default();
    preset.seats[0].commanders = vec![entry];
    let mut session = Session::new(&preset).expect("a table");
    session.take_over(ME);
    session.take_over(THEM);
    let (legal, view) = first_main(&mut session);
    Scene {
        name: "S4",
        session,
        view,
        legal,
    }
}
