//! The Mana-AI at a seat: which payment of a spell's cost to make, picked by
//! the net (`baylee_mana_net`) beside the heuristic planner (`manaplan`).
//!
//! ```text
//! view, offer ─ classes ──────────────┐
//!             ─ sources, tap prices ──┤ Parts ── options_fast ─┐
//!             ─ hand, abilities ──────┘ (static payability)    │
//!                                                              ▼
//! heuristic plan ── its taps per class ──────────────► candidates (≤ 32)
//!                                                              │
//!             tokens (classes, demands, context) + candidates ─┤
//!                                                              ▼
//!                              PackedNet (INT, SIMD) ── M, F ── pick
//!                                                              │
//!              planner over the pick's permanents only ◄───────┘ ── Steps
//! ```
//!
//! * **The net decides, the planner taps.** A pick is a count of taps per
//!   class of interchangeable permanents. It becomes [`Step`]s by running the
//!   caller's own planner over exactly those permanents; the planner answers
//!   the colour questions. There is no rule layer after the net: a pick the
//!   planner cannot realise is a counted fallback, never a filtered pick.
//! * **Both always run.** [`Payment`] says whose payment is played; the other
//!   is computed beside it and every difference is counted ([`Ledger`]).
//! * **Never a crash, never a stall.** No model, a situation outside the
//!   net's training domain ([`Outside`]) or a search past its bounds plays
//!   the heuristic's payment, which is what is played today.
//! * **One reader with the labeler.** The classes, the tokens and the static
//!   input are the functions `baylee_train::mana4` writes its rows with
//!   ([`classes`], [`context`], [`Demand`], [`Parts`]). What the runtime
//!   cannot share, because the labeler reads it off an engine walk, is listed
//!   in `MANA-CLIENT-DESIGN.md` (the skew table).
//!
//! The net's forward pass and the static payability function allocate
//! nothing per decision. The readers of the view around them (the sources,
//! the classes, the heuristic's own plan) do, as they did before.

mod classes;
mod encode;
pub mod house;
mod ledger;
mod payable;
mod specs;

use std::collections::{BTreeMap, BTreeSet};

use baylee_client_core::manaplan::{Plan, Step};
use baylee_core::ids::ObjectId;
use baylee_core::mana::ManaCost;
use baylee_core::types::TypeSet;
use baylee_engine::choice::{CastModeKind, LegalActions, Spend};
use baylee_mana_net::fast::Scratch;
/// The kernels a seat can ask for ([`Engine::set_kernel`]).
pub use baylee_mana_net::fast::kernel;
use baylee_mana_net::fast::kernel::Kernel;
/// The weights file and its check, for whoever seats an engine.
pub use baylee_mana_net::model;
use baylee_mana_net::model::{LoadError, Model, ModelId};
use baylee_mana_net::net2::{self, Net, Score, Situation};
use baylee_mana_net::net3;
use baylee_mana_net::options::{self, Outcome, Prepared};
use baylee_mana_net::options_fast::Fast;
use baylee_mana_net::shape2::{
    CANDIDATES, CLASS_FEATURES, CLASSES, CONTEXT, DEMAND_FEATURES, DEMANDS, PAIR_CARDS,
};
use baylee_mana_net::shape3::{self, CLASS_FEATURES3, CONTEXT3};
use baylee_view::PlayerView;

pub use classes::{
    Class, TapKind, amounts_after, classes, classes_of, pours, pours_next, static_left,
};
pub use encode::{
    Demand, Fields, byte, candidate_input, candidate_input3, context, cost_features, offset,
};
pub use ledger::{
    Counts, INPUT_BYTES, Ledger, Outside, Parted, SAMPLE_MAGIC, SAMPLE_MOST, SAMPLES_KEPT, Sample,
    input_bytes,
};
pub use payable::{DemandSpec, Facts, Features, Parts, StaticInput, X_GIVEN, demand, demand_with};
pub use specs::{
    SpellRead, card_spec, card_spec_priced, census_spell_spec, price_at, price_of, spell_read,
};

/// Multisets of taps one search may visit (the labeler's walk keeps 600 nodes
/// and drops the situation past them).
pub const SEARCH_CAP: usize = 600;
/// Taps of one multiset (the labeler's walk goes seven deep).
pub const DEPTH_CAP: usize = 7;
/// Other cards a row asks about.
pub const CARD_CAP: usize = 8;

/// Whose payment is played. The other is still computed and compared.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Payment {
    /// The net's pick; the heuristic's where the net has none.
    #[default]
    Net,
    /// The heuristic's, as before there was a net.
    Heuristic,
}

impl Payment {
    /// The switch as a setting names it: `net` or `heuristic`.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "net" | "mana-ai" | "mana_ai" => Some(Self::Net),
            "heuristic" | "manaplan" => Some(Self::Heuristic),
            _ => None,
        }
    }

    /// Its name, as [`Self::named`] reads it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Net => "net",
            Self::Heuristic => "heuristic",
        }
    }
}

/// The payment asked about.
#[derive(Clone, Copy)]
pub struct Question<'a> {
    /// The seat's view.
    pub view: &'a PlayerView,
    /// What it is offered.
    pub legal: &'a LegalActions,
    /// The spell being paid for.
    pub spell: ObjectId,
    /// The way it is cast.
    pub way: CastModeKind,
    /// The price the caller plans for.
    pub cost: &'a ManaCost,
    /// The game's format, `FormatId as u8`: the view does not carry it, so
    /// whoever seats the engine says it. `None` plays the heuristic.
    pub format: Option<u8>,
}

/// The caller's planner over only the permanents its argument admits: how a
/// pick of permanents becomes taps ([`Engine::decide`]).
pub type Replan<'a> = dyn FnMut(&dyn Fn(ObjectId) -> bool) -> Option<Plan> + 'a;

/// One candidate payment: taps per class, and how many of them are priced.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Taps {
    used: [u8; CLASSES],
    priced: u16,
}

/// The static function behind one face: the fast engine, or the reference
/// where a situation is past the fast one's fixed sizes.
enum Options<'a> {
    Fast(&'a mut Fast),
    Reference(Prepared),
}

impl Options<'_> {
    fn covers(&mut self, used: &[u16], priced: Option<u16>) -> bool {
        match self {
            Self::Fast(fast) => fast.covers(used, priced),
            Self::Reference(prepared) => prepared.covers(used, priced),
        }
    }

    fn outcome(&mut self, used: &[u16], priced: u16) -> Outcome {
        match self {
            Self::Fast(fast) => fast.outcome(used, Some(priced)),
            Self::Reference(prepared) => prepared.outcome_priced(used, Some(priced)),
        }
    }
}

/// What the net read and said about one question: the tokens, the candidates
/// in the order scored, the scores and the two picks. It is the engine's and
/// holds until the next question.
#[derive(Default)]
pub struct Assessment {
    /// The present class tokens with their row slots.
    pub classes: Vec<(u8, [u8; CLASS_FEATURES])>,
    /// The demand tokens with their row slots (slot 0 is the spell).
    pub demands: Vec<(u8, [u8; DEMAND_FEATURES])>,
    /// The context.
    pub context: [u8; CONTEXT],
    /// The candidates scored, at most [`CANDIDATES`].
    pub candidates: Vec<net2::Candidate>,
    /// Their scores.
    pub scores: Vec<Score>,
    /// The net's pick among them.
    pub pick: usize,
    /// The heuristic's own payment among them.
    pub planner: usize,
    /// Multisets of taps the search visited.
    pub visited: usize,
    /// Whether a static function ran on the reference (a situation past the
    /// fast engine's sizes): the one of the candidates, of the price search
    /// for a spell outside the hand, or of the amount after (a v3 net).
    pub reference: bool,
    /// The abilities whose payability the demands past the cards ask about.
    pub asked: Vec<(ObjectId, u32)>,
    /// Where the spell is cast from ([`shape3::from`]).
    pub source: u8,
    /// What a v3 net read: the class tokens with the amount after, the context
    /// with the source, the candidates with the pay bits after and the mana
    /// left. Empty for a v2 net.
    pub v3: Read3,
    taps: Vec<Taps>,
    outcomes: Vec<Outcome>,
    outcomes_after: Vec<Outcome>,
    members: Vec<Vec<ObjectId>>,
    class_rows: [[u8; CLASS_FEATURES]; CLASSES],
    demand_rows: [[u8; DEMAND_FEATURES]; DEMANDS],
}

impl Assessment {
    /// Whether the net picked another payment than the heuristic.
    #[must_use]
    pub const fn disagrees(&self) -> bool {
        self.pick != self.planner
    }

    /// The situation as the net reads it.
    #[must_use]
    pub fn situation(&self) -> Situation<'_> {
        Situation {
            classes: &self.class_rows,
            demands: &self.demand_rows,
            context: &self.context,
            candidates: &self.candidates,
        }
    }

    /// The situation as a v3 net reads it (empty where the net is a v2 one).
    #[must_use]
    pub fn situation3(&self) -> net3::Situation<'_> {
        net3::Situation {
            classes: &self.v3.class_rows,
            demands: &self.demand_rows,
            context: &self.v3.context,
            candidates: &self.v3.candidates,
        }
    }

    /// The permanents of the pick: of each class, as many as it taps, in id
    /// order.
    fn picked(&self) -> BTreeSet<ObjectId> {
        let Some(taps) = self.taps.get(self.pick) else {
            return BTreeSet::new();
        };
        self.members
            .iter()
            .zip(taps.used)
            .flat_map(|(members, used)| members.iter().copied().take(usize::from(used)))
            .collect()
    }
}

/// The inputs of a v3 net beside the v2 ones ([`Assessment::v3`]).
pub struct Read3 {
    /// Per class, what one untapped member pours once the spell has resolved.
    pub after: Vec<u8>,
    /// The class tokens by row slot.
    pub class_rows: [[u8; CLASS_FEATURES3]; CLASSES],
    /// The context.
    pub context: [u8; CONTEXT3],
    /// The candidates scored, in the order of [`Assessment::candidates`].
    pub candidates: Vec<net3::Candidate>,
}

impl Default for Read3 {
    fn default() -> Self {
        Self {
            after: Vec::new(),
            class_rows: [[0; CLASS_FEATURES3]; CLASSES],
            context: [0; CONTEXT3],
            candidates: Vec::new(),
        }
    }
}

/// The Mana-AI of one seat: the model, its buffers, and the ledger of what
/// it and the heuristic said.
pub struct Engine {
    model: Result<Model, LoadError>,
    kernel: Kernel,
    scratch: Scratch,
    fast: Fast,
    fast_after: Fast,
    fast_search: Fast,
    work: Assessment,
    frontier: Vec<([u8; CLASSES], u8)>,
    next: Vec<([u8; CLASSES], u8)>,
    found: Vec<[u8; CLASSES]>,
    ledger: Ledger,
}

impl Default for Engine {
    fn default() -> Self {
        Self::embedded()
    }
}

impl Engine {
    /// An engine on the model built into the binary. One that fails its
    /// check is no error here: every decision is then the heuristic's.
    #[must_use]
    pub fn embedded() -> Self {
        Self::with(Model::embedded())
    }

    /// An engine on `model`, or on none.
    #[must_use]
    pub fn with(model: Result<Model, LoadError>) -> Self {
        if let Err(why) = &model {
            log::warn!("mana-ai: no model, the heuristic pays: {why}");
        }
        let width = model.as_ref().map_or(1, Model::width);
        Self {
            model,
            kernel: Kernel::best(),
            scratch: Scratch::new(width),
            fast: Fast::new(),
            fast_after: Fast::new(),
            fast_search: Fast::new(),
            work: Assessment::default(),
            frontier: Vec::new(),
            next: Vec::new(),
            found: Vec::new(),
            ledger: Ledger::default(),
        }
    }

    /// Runs the net on `kernel` from now on (a bench, a parity test).
    pub const fn set_kernel(&mut self, kernel: Kernel) {
        self.kernel = kernel;
    }

    /// The kernel the net runs on.
    #[must_use]
    pub const fn kernel(&self) -> Kernel {
        self.kernel
    }

    /// Which model it runs, or why it runs none.
    ///
    /// # Errors
    /// The reason no model was taken.
    pub fn model(&self) -> Result<ModelId, LoadError> {
        self.model.as_ref().map(Model::id).map_err(|why| *why)
    }

    /// The counts and the samples.
    pub const fn ledger(&mut self) -> &mut Ledger {
        &mut self.ledger
    }

    /// What a click would arm. A hover only uses the network's scratch
    /// space. It never writes a payment, comparison or disagreement sample.
    pub fn preview(
        &mut self,
        mode: Payment,
        question: &Question<'_>,
        heuristic: Plan,
        replan: &mut Replan<'_>,
    ) -> Plan {
        if mode == Payment::Net
            && self.assess(question, &heuristic).is_ok()
            && self.work.disagrees()
            && let Some(plan) = self.realise(replan)
        {
            return plan;
        }
        heuristic
    }

    /// The payment to make for `question`.
    ///
    /// `heuristic` is the planner's own payment, as the caller has always
    /// made it. `replan` runs the same planner over only the permanents its
    /// argument admits. With [`Payment::Heuristic`] the answer is `heuristic`
    /// itself, untouched; the net is still asked, for the ledger.
    pub fn decide(
        &mut self,
        mode: Payment,
        question: &Question<'_>,
        heuristic: Option<Plan>,
        replan: &mut Replan<'_>,
    ) -> Option<Plan> {
        self.ledger.counts_mut().decisions += 1;
        let assessed = match &heuristic {
            None => Err(Outside::NoHeuristicPlan),
            Some(plan) => self.assess(question, plan),
        };
        let mut played_net = false;
        let mut answer = None;
        if let Err(why) = assessed {
            self.ledger.outside(why);
        } else {
            self.ledger.counts_mut().compared += 1;
            if mode == Payment::Net && self.work.disagrees() {
                answer = self.realise(replan);
                if answer.is_none() {
                    self.ledger.outside(Outside::Unrealised);
                }
            }
            // The heuristic's own payment is the net's pick as well.
            played_net = mode == Payment::Net && (answer.is_some() || !self.work.disagrees());
            if self.work.disagrees() {
                self.ledger.counts_mut().disagreements += 1;
                self.keep_sample(question, played_net);
            }
        }
        if played_net {
            self.ledger.counts_mut().played_net += 1;
        } else if mode == Payment::Net {
            self.ledger.counts_mut().fallbacks += 1;
        }
        answer.or(heuristic)
    }

    /// Counts a payment the net is not asked about at all (a cast from a
    /// pile, another face, an activation): the heuristic's is played.
    pub fn skip(&mut self, mode: Payment, why: Outside) {
        self.ledger.counts_mut().decisions += 1;
        self.ledger.outside(why);
        if mode == Payment::Net {
            self.ledger.counts_mut().fallbacks += 1;
        }
    }

    /// The net's pick as taps: the planner's plan over exactly the pick's
    /// permanents, when it taps every one of them and no other.
    fn realise(&self, replan: &mut Replan<'_>) -> Option<Plan> {
        let picked = self.work.picked();
        let plan = replan(&|id| picked.contains(&id))?;
        let tapped: BTreeSet<ObjectId> = plan.steps.iter().map(|step: &Step| step.source).collect();
        (tapped == picked && plan.steps.len() == picked.len()).then_some(plan)
    }

    /// Keeps the situation a v2 net and the heuristic parted in, for the
    /// comparison and for rescoring.
    ///
    /// A v3 net keeps NO sample, for now: it scored the v3 inputs
    /// ([`Assessment::v3`]: class tokens with the amount after, its own context
    /// and candidates), while a sample holds the v2 ones next to those scores,
    /// and an outside-hand cast has no card to name. Such a sample could not be
    /// rescored. Until a v3 sample format exists the disagreement is still
    /// counted in [`Counts::disagreements`], only no sample is kept for it.
    fn keep_sample(&mut self, question: &Question<'_>, played_net: bool) {
        if self
            .model
            .as_ref()
            .is_ok_and(|model| model.packed3().is_some())
        {
            self.ledger.counts_mut().samples_skipped += 1;
            return;
        }
        let Ok(model) = self.model.as_ref().map(Model::id) else {
            return;
        };
        let card = question
            .view
            .hand
            .iter()
            .find(|hand| hand.id == question.spell)
            .map_or(u32::MAX, |hand| hand.card.index.get());
        let sample = Sample::of(&Parted {
            model,
            card,
            format: question.format.unwrap_or(u8::MAX),
            seats: byte(question.view.seats.len()),
            classes: &self.work.classes,
            demands: &self.work.demands,
            context: &self.work.context,
            candidates: &self.work.candidates,
            scores: &self.work.scores,
            net: byte(self.work.pick),
            heuristic: byte(self.work.planner),
            played_net,
        });
        self.ledger.keep(sample);
    }

    /// What the net read and said about the last question [`Self::assess`]
    /// answered with `Ok`.
    #[must_use]
    pub const fn assessment(&self) -> &Assessment {
        &self.work
    }

    /// Reads `question` as the net's row, lists the candidate payments,
    /// scores them and picks. `heuristic` is the planner's payment, which is
    /// one of the candidates.
    ///
    /// # Errors
    /// Why the question is outside what the net is asked about.
    #[allow(
        clippy::too_many_lines,
        reason = "One situation read top to bottom, as the labeler's `analyse` reads it"
    )]
    pub fn assess(&mut self, question: &Question<'_>, heuristic: &Plan) -> Result<(), Outside> {
        let Question {
            view,
            legal,
            spell,
            way,
            cost,
            format,
        } = *question;
        let model = self.model.as_ref().map_err(|_| Outside::NoModel)?;
        let format = format.ok_or(Outside::FormatUnknown)?;
        if way != CastModeKind::Normal {
            return Err(Outside::NotNormalCast);
        }
        let v3 = model.packed3().is_some();
        // A v2 net was never shown a spell from outside the hand; a v3 net is
        // asked about the command zone, the graveyard and exile as well, with
        // the source in its context.
        let read = spell_read(view, legal, spell)
            .filter(|read| v3 || read.source == shape3::from::HAND)
            .ok_or(Outside::NotFromHand)?;
        if read.variable {
            return Err(Outside::VariableCost);
        }
        let price = read.price;
        if price != *cost {
            return Err(Outside::CostDiffers);
        }
        if heuristic.steps.is_empty() {
            return Err(Outside::NoHeuristicPlan);
        }
        let sources = crate::seat_mana_sources(view, legal);
        let walk = classes::classes_of(view, legal, &sources);
        let n = walk.len();
        if n > CLASSES {
            return Err(Outside::Classes);
        }
        let class_of = |id: ObjectId| walk.iter().position(|class| class.members.contains(&id));

        // The heuristic's payment, as taps per class.
        let mut planner = Taps {
            used: [0; CLASSES],
            priced: 0,
        };
        for step in &heuristic.steps {
            let class = class_of(step.source).ok_or(Outside::TapOutsideClasses)?;
            planner.used[class] = planner.used[class].saturating_add(1);
            planner.priced += u16::from(walk[class].priced.contains(&TapKind::of(step.tap)));
        }

        // What a payment may leave payable: the other cards the seat could
        // cast, then the abilities it could activate.
        let cards: Vec<ObjectId> = legal
            .castable
            .iter()
            .chain(&legal.payable)
            .copied()
            .filter(|id| *id != spell && view.hand.iter().any(|hand| hand.id == *id))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .take(CARD_CAP)
            .collect();
        // How many taps the labeler's walk goes deep.
        let deepest = view
            .hand
            .iter()
            .filter(|hand| hand.id == spell || cards.contains(&hand.id))
            .map(|hand| hand.mana_value as usize)
            .max()
            .unwrap_or(0)
            .max(heuristic.steps.len());
        let depth = (deepest + 1).min(DEPTH_CAP);
        // The walk lists an ability only at a node that has made its mana, so
        // one that costs more than `depth` taps can make (at most the best
        // class's amount each) is never listed, and so never asked about.
        let reach = depth
            * walk
                .iter()
                .map(|class| usize::from(class.features[12]))
                .max()
                .unwrap_or(1)
                .max(1);
        let is_tap = |id: ObjectId, index: u32| {
            walk.iter().any(|class| {
                class.members.contains(&id) && class.taps.contains(&TapKind::Ability(index))
            })
        };
        let abilities: Vec<(ObjectId, u32)> = legal
            .abilities
            .iter()
            .copied()
            .chain(
                legal
                    .unpaid_abilities
                    .iter()
                    .map(|&(id, index, _)| (id, index)),
            )
            .filter(|&(id, index)| !is_tap(id, index) && !crate::is_mana_ability(view, id, index))
            .filter(|&(id, index)| {
                legal
                    .unpaid_abilities
                    .iter()
                    .find(|(of, at, _)| (*of, *at) == (id, index))
                    .is_none_or(|(.., cost)| cost.cmc() as usize <= reach)
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .take(options::MAX_DEMANDS - 1 - cards.len())
            .collect();
        let unpaid = |id: ObjectId, index: u32| {
            legal
                .unpaid_abilities
                .iter()
                .find(|(of, at, _)| (*of, *at) == (id, index))
                .map(|(.., cost)| *cost)
        };
        let mut specs: Vec<DemandSpec> = Vec::with_capacity(cards.len() + abilities.len());
        let mut card_prices: Vec<Option<ManaCost>> = Vec::with_capacity(cards.len());
        for &id in &cards {
            let (spec, price) = specs::card_spec_priced(view, legal, id);
            specs.push(spec);
            card_prices.push(price);
        }
        for &(id, index) in &abilities {
            let cost = unpaid(id, index).unwrap_or(ManaCost::ZERO);
            specs.push(DemandSpec {
                cost,
                cost_x0: cost,
                own: class_of(id),
                spend: Some(Spend::Activate(id)),
                alternatives: Vec::new(),
                only_alternatives: false,
            });
        }

        // The static input: the labeler's own mapping, with the price of a
        // tap read off the ability where the labeler reads it off a fork.
        let prices: Vec<BTreeMap<TapKind, (i32, i32)>> = walk
            .iter()
            .map(|class| {
                class
                    .taps
                    .iter()
                    .filter_map(|&tap| Some((tap, tap_price(view, *class.members.first()?, tap))))
                    .collect()
            })
            .collect();
        let restricted = crate::spend::restricted_sources(view, legal);
        // The spell's own demand, as the net was trained on it (a spell outside the
        // hand has no price in it; see `census_spell_spec`).
        let spell_spec = specs::census_spell_spec(view, legal, spell);
        let actor = view.decision_player.unwrap_or(view.seat);
        let facts = Facts {
            view,
            legal,
            sources: &sources,
            restricted: &restricted,
            walk: &walk,
            prices: &prices,
            spell: Some(&spell_spec),
            life: view.seat(actor).map_or(0, |seat| seat.life),
        };
        let parts = Parts::new(&facts, &specs, Features::ALL);
        let (fits, mut options) = options_of(&mut self.fast, &parts);
        // Which payments pay the spell is asked of its real price. For a spell
        // outside the hand the census's demand is a free one (see
        // `census_spell_spec`), which any tap covers: those payments are found
        // with the price, and only read (the pay bits, what they leave) with the
        // census's demand. A hand spell has one demand for both.
        let mut fits_search = true;
        let mut search = (read.source != shape3::from::HAND).then(|| {
            let priced = specs::priced_spell_spec(&price, spell);
            let facts = Facts {
                spell: Some(&priced),
                ..facts
            };
            let parts = Parts::new(&facts, &specs, Features::ALL);
            let (fits, options) = options_of(&mut self.fast_search, &parts);
            fits_search = fits;
            options
        });
        // What a payment leaves payable once the spell has resolved: the same
        // function with every class pouring its amount after (a v3 net).
        let after: Vec<u8> = if v3 {
            amounts_after(view, &walk, spell)
        } else {
            Vec::new()
        };
        let parts_after = v3.then(|| Parts::new_after(&facts, &specs, Features::ALL, Some(&after)));
        let mut fits_after = true;
        let mut options_after = parts_after.as_ref().map(|parts| {
            let (fits, options) = options_of(&mut self.fast_after, parts);
            fits_after = fits;
            options
        });
        // Taps per static class: the walk classes in order, then what floats.
        let mut stat = [0_u16; 64];
        let stat = &mut stat[..parts.classes.len().min(64)];
        let covers = |search: &mut Option<Options>,
                      options: &mut Options,
                      stat: &[u16],
                      priced: Option<u16>| {
            search.as_mut().map_or_else(
                || options.covers(stat, priced),
                |search| search.covers(stat, priced),
            )
        };
        let load = |stat: &mut [u16], used: &[u8; CLASSES]| {
            for (slot, &used) in stat.iter_mut().zip(&used[..n]) {
                *slot = u16::from(used);
            }
        };

        // The payments: the smallest multisets of taps that pay the spell,
        // by size and then by class, as the labeler's walk meets them.
        let work = &mut self.work;
        // Any of the three static functions past the fast engine counts: the
        // flag says that some of what the net read came off the reference.
        work.reference = !(fits && fits_search && fits_after);
        self.found.clear();
        self.frontier.clear();
        self.frontier.push(([0; CLASSES], 0));
        let mut visited = 0;
        for _ in 0..depth {
            self.next.clear();
            for &(set, last) in &self.frontier {
                for class in usize::from(last)..n {
                    if usize::from(set[class]) >= walk[class].members.len() {
                        continue;
                    }
                    let mut child = set;
                    child[class] += 1;
                    let above =
                        |found: &[u8; CLASSES]| found.iter().zip(&child).all(|(a, b)| a <= b);
                    if self.found.iter().any(above) {
                        continue;
                    }
                    visited += 1;
                    if visited > SEARCH_CAP {
                        return Err(Outside::SearchCut);
                    }
                    load(stat, &child);
                    if covers(&mut search, &mut options, stat, None) {
                        self.found.push(child);
                    } else {
                        self.next.push((child, class as u8));
                    }
                }
            }
            core::mem::swap(&mut self.frontier, &mut self.next);
            if self.frontier.is_empty() {
                break;
            }
        }
        work.visited = visited;
        if self.found.is_empty() {
            return Err(Outside::NoPayment);
        }
        // A payment with several ways to tap a class is one candidate per
        // count of priced taps that still pays.
        work.taps.clear();
        for used in &self.found {
            load(stat, used);
            let (mut fixed, mut open) = (0_u16, 0_u16);
            for (class, &taps) in parts.classes.iter().zip(stat.iter()) {
                if class.ways.len() > 1 {
                    open += taps;
                } else if class.ways.first().map_or(class.priced, |way| way.priced) {
                    fixed += taps;
                }
            }
            if open == 0 {
                work.taps.push(Taps {
                    used: *used,
                    priced: fixed,
                });
                continue;
            }
            for priced in fixed..=fixed + open {
                if covers(&mut search, &mut options, stat, Some(priced)) {
                    work.taps.push(Taps {
                        used: *used,
                        priced,
                    });
                }
            }
        }
        // The heuristic's own payment is a candidate: flagged where the
        // search found it, added where it did not; past the row's slots it
        // takes the last.
        let found_at = work.taps.iter().position(|taps| *taps == planner);
        if found_at.is_none() {
            work.taps.push(planner);
        }
        let listed = work.taps.len();
        let mut planner_at = found_at.unwrap_or(listed - 1);
        if listed > CANDIDATES {
            if planner_at >= CANDIDATES {
                work.taps[CANDIDATES - 1] = planner;
                planner_at = CANDIDATES - 1;
            }
            work.taps.truncate(CANDIDATES);
        }
        work.outcomes.clear();
        work.outcomes_after.clear();
        for taps in &work.taps {
            load(stat, &taps.used);
            work.outcomes.push(options.outcome(stat, taps.priced));
            if let Some(options) = &mut options_after {
                work.outcomes_after.push(options.outcome(stat, taps.priced));
            }
        }

        // Only the abilities whose answer differs between the candidates are
        // asked about: one that reads the same after every payment tells the
        // net nothing.
        let differs = |demand: usize| {
            let bit = |out: &Outcome| out.pay >> demand & 1;
            work.outcomes
                .first()
                .is_some_and(|first| work.outcomes.iter().any(|out| bit(out) != bit(first)))
        };
        let asked: Vec<usize> = (0..abilities.len())
            .filter(|&at| differs(cards.len() + at))
            .take(DEMANDS - 1 - cards.len())
            .collect();

        // The row: tokens, context, candidates.
        work.class_rows = [[0; CLASS_FEATURES]; CLASSES];
        work.classes.clear();
        work.members.clear();
        for (slot, class) in walk.iter().enumerate() {
            work.class_rows[slot] = class.features;
            work.classes.push((slot as u8, class.features));
            work.members.push(class.members.clone());
        }
        work.asked.clear();
        work.asked.extend(asked.iter().map(|&at| abilities[at]));
        let mut demands = Vec::with_capacity(1 + cards.len() + asked.len());
        demands.push(Demand {
            kind: 1,
            cost: Some(price),
            mana_value: read.mana_value,
            types: read.types,
            class: None,
            source_kind: 0,
            tap_only: false,
            targets: 0,
        });
        for (id, price) in cards.iter().zip(&card_prices) {
            let other = view.hand.iter().find(|other| other.id == *id);
            demands.push(Demand {
                kind: 2,
                cost: *price,
                mana_value: other.map_or(0, |other| other.mana_value),
                types: other.map_or(TypeSet::EMPTY, |other| other.types),
                class: None,
                source_kind: 0,
                tap_only: false,
                targets: 0,
            });
        }
        for &at in &asked {
            let (id, index) = abilities[at];
            let cost = unpaid(id, index);
            let types = view
                .object(id)
                .map_or(TypeSet::EMPTY, |object| object.types);
            demands.push(Demand {
                kind: 3,
                tap_only: cost.is_some_and(|cost| cost.symbols().next().is_none()),
                cost,
                mana_value: 0,
                types: TypeSet::EMPTY,
                class: class_of(id),
                source_kind: if types.contains(TypeSet::LAND) {
                    1
                } else if types.contains(TypeSet::CREATURE) {
                    2
                } else {
                    3
                },
                targets: 0,
            });
        }
        work.demand_rows = [[0; DEMAND_FEATURES]; DEMANDS];
        work.demands.clear();
        for (slot, demand) in demands.iter().enumerate().take(DEMANDS) {
            work.demand_rows[slot] = demand.features();
            work.demands.push((slot as u8, work.demand_rows[slot]));
        }
        work.context = context(view, format, n, demands.len(), listed);
        work.source = read.source;
        work.candidates.clear();
        work.v3.candidates.clear();
        let paired = cards.len().min(PAIR_CARDS);
        for (at, (taps, out)) in work.taps.iter().zip(&work.outcomes).enumerate() {
            let pay_of = |pay: u64| {
                let mut bits = 0;
                let singles = (0..cards.len()).chain(asked.iter().map(|&at| cards.len() + at));
                for (place, demand) in singles.enumerate() {
                    if pay >> demand & 1 == 1 && place + 1 < DEMANDS {
                        bits |= 1 << (place + 1);
                    }
                }
                bits
            };
            let mut fields = Fields {
                creatures: out.creatures,
                power: out.power,
                life: out.life,
                permanents: out.permanents,
                pay: pay_of(out.pay),
                ..Fields::default()
            };
            for a in 0..paired {
                for b in a + 1..paired {
                    let bit = options::pair_index(a, b);
                    fields.pair |= out.pair & 1 << bit;
                }
            }
            let used: [u16; CLASSES] = taps.used.map(u16::from);
            work.candidates.push(candidate_input(
                &used[..n],
                taps.priced,
                at == planner_at,
                &fields,
            ));
            if let Some(out_after) = work.outcomes_after.get(at) {
                let fields_after = Fields {
                    pay: pay_of(out_after.pay),
                    ..fields
                };
                work.v3.candidates.push(candidate_input3(
                    &used[..n],
                    taps.priced,
                    at == planner_at,
                    &fields,
                    &fields_after,
                    static_left(&walk, &after, &used[..n]),
                ));
            }
        }
        if v3 {
            work.v3.class_rows = [[0; CLASS_FEATURES3]; CLASSES];
            for (slot, (class, &grown)) in walk.iter().zip(&after).enumerate() {
                work.v3.class_rows[slot] = shape3::class_token(&class.features, grown);
            }
            work.v3.context = shape3::context_of(&work.context, read.source);
            work.v3.after = after;
        }

        // The net.
        let scores = if let Some(packed) = model.packed3() {
            packed.scores(self.kernel, &work.situation3(), &mut self.scratch)
        } else {
            let packed = model.packed().ok_or(Outside::NoModel)?;
            packed.scores(self.kernel, &work.situation(), &mut self.scratch)
        };
        work.scores.clear();
        work.scores.extend_from_slice(scores);
        work.pick = Net::pick(&work.scores).unwrap_or(planner_at);
        work.planner = planner_at;
        Ok(())
    }
}

/// The static function over `parts`: on `fast` where they fit its fixed
/// sizes (the first answer says so), on the reference where they do not.
fn options_of<'a>(fast: &'a mut Fast, parts: &Parts) -> (bool, Options<'a>) {
    let fits = fast
        .prepare(
            &parts.classes,
            &parts.demands,
            parts.life,
            parts.splittable,
            parts.payer,
        )
        .is_ok();
    if fits {
        return (true, Options::Fast(fast));
    }
    let mut prepared = Prepared::with_life(&parts.classes, &parts.demands, parts.life);
    if let Some(payer) = parts.payer {
        prepared = prepared.paying(payer);
    }
    if parts.splittable {
        prepared = prepared.splittable();
    }
    (false, Options::Reference(prepared))
}

/// What one tap of `id` the way `tap` says costs beyond the tap: the change
/// in life and in permanents (#595). Read off the ability's cost and effects;
/// the labeler reads the same two numbers off the fork with that one tap made.
#[must_use]
pub fn tap_price(view: &PlayerView, id: ObjectId, tap: TapKind) -> (i32, i32) {
    let index = match tap {
        TapKind::Intrinsic => None,
        TapKind::Ability(index) => Some(index),
    };
    let (life, permanents) = crate::policy::mana_ability_price(view, id, index);
    (-life, -permanents)
}

/// The Mana-AI as a server seat holds it: the engine its copies share, whose
/// payment is played, and the format of the game it sits in.
#[derive(Clone)]
pub struct ManaSeat {
    engine: std::sync::Arc<std::sync::Mutex<Engine>>,
    /// Whose payment is played.
    pub payment: Payment,
    /// The game's format, `FormatId as u8`.
    pub format: Option<u8>,
}

impl core::fmt::Debug for ManaSeat {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ManaSeat")
            .field("payment", &self.payment)
            .field("format", &self.format)
            .finish_non_exhaustive()
    }
}

impl ManaSeat {
    /// A seat on the model built in.
    #[must_use]
    pub fn new(payment: Payment, format: Option<u8>) -> Self {
        Self::on(Engine::embedded(), payment, format)
    }

    /// A seat on `engine`.
    #[must_use]
    pub fn on(engine: Engine, payment: Payment, format: Option<u8>) -> Self {
        Self {
            engine: std::sync::Arc::new(std::sync::Mutex::new(engine)),
            payment,
            format,
        }
    }

    /// Runs `with` on the engine. A lock another holder poisoned is taken
    /// all the same: the engine keeps no state a panic could leave half made
    /// that the next question does not write again.
    pub fn engine<R>(&self, with: impl FnOnce(&mut Engine) -> R) -> R {
        let mut engine = self
            .engine
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        with(&mut engine)
    }
}
