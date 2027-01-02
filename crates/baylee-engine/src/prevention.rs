//! Resolved prevention/redirection shields and chosen damage sources.
//!
//! The shared `damage` procedure applies these alongside standing effects
//! using affected-player choices (CR 615.7, 616.1). Shields have stable IDs
//! and provenance, and last until cleanup unless consumed first.

use crate::event::DamageTarget;
use crate::object::ObjectKind;
use crate::state::GameState;
use crate::text_changes::{RuleContext, TextChangeMap};
use crate::zone::Zone;
use baylee_cards_dsl::Filter;
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};

mod store;
pub use store::{ShieldOrigin, ShieldStore};

/// What a shield stands in front of.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Shielded {
    /// A player.
    Player(PlayerId),
    /// A permanent, as the object it was when the shield was made: the id
    /// and the object's version at that moment (CR 400.7).
    Object(ObjectId, u32),
    /// Anything damage can be dealt to (Fog).
    Everything,
    /// A player and/or any permanent that player controls at damage time (*Harm's Way*).
    PlayerOrControlledPermanents(PlayerId),
}

/// Destination fixed by a resolved redirection effect.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RedirectDestination {
    /// The exact permanent chosen when the effect resolved.
    Object(DamageSourceRef),
    /// Controller of the source actually dealing damage, using its last known information.
    SourceController,
}

/// How a [`ShieldKind::NextWithThen`] shield identifies which damage source(s)
/// it prevents (CR 609.7, CR 615.7–615.8).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ShieldSourceFilter {
    /// One exact object incarnation (targeted creature, `ThisObject`, `EventObject`).
    Exact(ChosenSource),
    /// Any damage source matching `sources` at the moment damage would be dealt.
    Matching {
        /// Source criterion tested when damage would be dealt.
        sources: &'static Filter,
        /// Frozen chosen color of the resolving source or instruction.
        chosen_color: Option<baylee_core::mana::ManaColor>,
        /// Frozen chosen subtype of the resolving source or instruction.
        chosen_subtype: Option<baylee_core::ids::SubtypeId>,
        /// Frozen text changes of the resolving instruction.
        text: TextChangeMap,
        /// Source object ID ("this" to `sources`).
        this: ObjectId,
    },
}

/// How a shield prevents, and how much of it is left.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ShieldKind {
    /// Redirect combat damage from matching sources, without consuming the effect.
    RedirectCombat {
        /// Source criterion evaluated for each event.
        sources: &'static Filter,
        /// Destination bound on resolution.
        to: RedirectDestination,
        /// Source, wording, name and relational reference frozen on resolution.
        context: RuleContext,
    },
    /// Redirect matching source damage for the turn, or only its next event.
    RedirectSource {
        /// Exact chosen damage source.
        source: ChosenSource,
        /// New recipient.
        to: RedirectDestination,
        /// Consume after the next matching damage event.
        next: bool,
    },
    /// Preserve the original damage and create simultaneous reflected damage.
    ReflectNextSource {
        /// Exact chosen damage source.
        source: ChosenSource,
        /// The spell dealing the additional damage.
        reflection: DamageSourceRef,
    },
    /// Prevent damage whose causing spell or ability targeted the protected object.
    TargetingCauses,
    /// "Prevent the next N damage" (CR 615.7): each 1 damage prevented
    /// takes 1 off, and the shield is gone at 0.
    Next(u32),
    /// Redirect the next finite amount to a player; this is not prevention.
    RedirectNext {
        /// Remaining total damage redirected.
        remaining: u32,
        /// The new recipient.
        to: PlayerId,
    },
    /// "Prevent all combat damage that would be dealt this turn" (Fog):
    /// every combat damage event, never used up.
    AllCombat,
    /// Every damage event from this exact chosen source, until cleanup.
    AllFrom {
        /// Source identity, continuity and selection criterion.
        source: ChosenSource,
    },
    /// "The next time a red source of your choice would deal damage to you
    /// this turn, prevent that damage" (CR 615.8): the next instance of
    /// damage from the chosen source, however much, and then it is gone.
    NextFrom {
        /// The source it waits for.
        source: ChosenSource,
        /// How much of that instance is still dealt (Forcefield's "all but
        /// 1"); 0 prevents all of it.
        all_but: u32,
        /// Its controller gains the life it prevented (CR 615.5).
        gain_life: bool,
        /// Only combat damage from that source.
        combat_only: bool,
    },
    /// "The next time a source of your choice would deal damage to target
    /// creature this turn, that source deals that damage to you instead"
    /// (Jade Monolith): not a prevention shield but a redirection one
    /// (CR 614.9), made by a resolved ability like the rest and used up the
    /// same way as a finite prevention effect.
    RedirectNextFrom {
        /// The source it waits for.
        source: ChosenSource,
        /// The player the damage is dealt to instead.
        to: PlayerId,
    },
    /// "The next time a `<sources>` would deal [combat] damage [to `<protects>`]
    /// this turn, prevent that damage" (Circle of Solace, Trained Pronghorn;
    /// CR 615.7). Appended to preserve replay discriminants.
    NextMatching {
        /// Source criterion tested when damage would be dealt.
        sources: &'static Filter,
        /// Only combat damage.
        combat_only: bool,
        /// Frozen chosen color of the resolving source, when read by `sources`.
        chosen_color: Option<baylee_core::mana::ManaColor>,
        /// Frozen chosen subtype of the resolving source, when read by `sources`.
        chosen_subtype: Option<baylee_core::ids::SubtypeId>,
        /// Frozen text changes of the resolving instruction.
        text: TextChangeMap,
        /// Source object ID ("this" to `sources`).
        this: ObjectId,
    },
    /// "Prevent all [combat] damage that `<sources>` would deal [to `<protects>`]
    /// this turn" (Prismatic Strands; CR 615.1a). Appended to preserve replay
    /// discriminants.
    AllMatching {
        /// Source criterion tested when damage would be dealt.
        sources: &'static Filter,
        /// Only combat damage.
        combat_only: bool,
        /// Frozen chosen color of the resolving source or instruction.
        chosen_color: Option<baylee_core::mana::ManaColor>,
        /// Frozen chosen subtype of the resolving source or instruction.
        chosen_subtype: Option<baylee_core::ids::SubtypeId>,
        /// Frozen text changes of the resolving instruction.
        text: TextChangeMap,
        /// Source object ID ("this" to `sources`).
        this: ObjectId,
    },
    /// One-shot turn-long prevention shield that prevents the next matching
    /// damage event and immediately executes `then` with
    /// [`baylee_cards_dsl::ThisWay::DamagePrevented`] bound to the amount
    /// prevented (CR 615.5, CR 615.8; *Awe Strike* and prevention-with-rider
    /// spells). Appended to preserve replay discriminants.
    NextWithThen {
        /// Which damage source(s) trigger this shield.
        source: ShieldSourceFilter,
        /// Restrict to combat damage (`true`) or any damage (`false`).
        combat_only: bool,
        /// Rider effects executed after damage commits when prevented > 0.
        then: baylee_cards_dsl::DamageRider,
        /// Creating spell/ability source object ID.
        origin_source: ObjectId,
        /// Creating spell/ability source version (for `AddCounterSource` etc.).
        origin_version: Option<u32>,
        /// Frozen text changes of the resolving instruction.
        text: TextChangeMap,
        /// Frozen chosen subtype of the resolving source or instruction.
        chosen_subtype: Option<baylee_core::ids::SubtypeId>,
        /// Frozen chosen color of the resolving source or instruction.
        chosen_color: Option<baylee_core::mana::ManaColor>,
    },
    /// Every damage event from this exact chosen source until cleanup, with
    /// life gained only when the actual source satisfies a second filter.
    /// Appended to preserve replay discriminants.
    AllFromWithLifeCondition {
        /// Source identity, continuity and selection criterion.
        source: ChosenSource,
        /// Additional source criterion for gaining the prevented amount as life.
        gain_life_sources: &'static Filter,
    },
    /// Redirect the next finite amount of damage (optionally from a chosen
    /// source) to any damageable permanent or player (*Outrider en-Kor*,
    /// *Carom*, *Ward of Piety*, *Razia*, *Harm's Way*; `CR 614.9`, `CR 615.7`).
    /// Appended to preserve replay discriminants.
    RedirectNextTo {
        /// Remaining total damage redirected.
        remaining: u32,
        /// New recipient (permanent or player).
        to: DamageTarget,
        /// When `to` is an object, its required incarnation version (`CR 400.7`).
        to_version: Option<u32>,
        /// Optional exact chosen damage source (*Harm's Way*).
        source: Option<ChosenSource>,
    },
    /// [`Self::Next`] with something that happens each time it has prevented
    /// damage ("you gain life equal to the damage prevented this way";
    /// CR 615.5). Appended to preserve replay discriminants.
    NextAmountWithThen {
        /// How much is left of it.
        remaining: u32,
        /// What happens then.
        then: baylee_cards_dsl::DamageRider,
        /// The spell or ability's source.
        origin_source: ObjectId,
        /// The object that source was.
        origin_version: Option<u32>,
        /// Frozen text changes of the resolving instruction.
        text: TextChangeMap,
    },
}

/// The source a "source of your choice" shield waits for (CR 609.7a), and
/// what it must still be when it would deal the damage (CR 609.7b, 615.9).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ChosenSource {
    /// The object chosen.
    pub id: ObjectId,
    /// Its version when it was chosen (CR 400.7).
    pub version: u32,
    /// It was a spell on the stack: the permanent it becomes as it resolves
    /// is the same source (CR 609.7a).
    pub was_spell: bool,
    /// What it had to be to be chosen, and must still be.
    pub filter: &'static Filter,
    /// The shield's controller, "you" to `filter`.
    pub you: PlayerId,
    /// The object whose ability made the shield, "this" to `filter`.
    pub this: ObjectId,
    /// Literal words frozen when the creating spell or ability resolved.
    pub text: TextChangeMap,
    /// Frozen chosen color when `filter` reads `Filter::OfSourceChosenColor`.
    pub chosen_color: Option<baylee_core::mana::ManaColor>,
    /// Frozen chosen subtype when `filter` reads `Filter::MatchesChosenTypeOfSource`.
    pub chosen_subtype: Option<baylee_core::ids::SubtypeId>,
}

impl std::hash::Hash for ChosenSource {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
        self.version.hash(state);
        self.was_spell.hash(state);
        self.filter.hash(state);
        self.you.hash(state);
        self.this.hash(state);
        self.text.hash(state);
        if let Some(color) = self.chosen_color {
            (1_u8, color).hash(state);
        }
        if let Some(subtype) = self.chosen_subtype {
            (2_u8, subtype).hash(state);
        }
    }
}

impl ChosenSource {
    /// Match the actual incarnation dealing damage, including retained LKI
    /// after its card has left and returned (CR 400.7, 609.7a–b).
    pub(crate) fn deals_as(&self, state: &GameState, source: &crate::object::GameObject) -> bool {
        source.id == self.id
            && (source.version == self.version
                || (self.was_spell
                    && state.is_resolved_source(
                        DamageSourceRef {
                            object: self.id,
                            version: self.version,
                        },
                        DamageSourceRef {
                            object: source.id,
                            version: source.version,
                        },
                    )))
            && crate::eval::matches_damage_source_with_choices(
                self.filter,
                state,
                source,
                self.you,
                RuleContext {
                    source: self.this,
                    text: self.text,
                    resolved_name: None,
                    resolved_subtype: self.chosen_subtype,
                    reference: None,
                    event_mana_value: None,
                    event_amount: None,
                },
                self.chosen_color,
                self.chosen_subtype,
            )
    }
    /// `chosen` as it is now, picked by `you` for the ability of `this`.
    #[must_use]
    pub fn new(
        state: &GameState,
        chosen: DamageSourceRef,
        filter: &'static Filter,
        you: PlayerId,
        this: ObjectId,
    ) -> Option<Self> {
        Self::new_with_context(
            state,
            chosen,
            filter,
            you,
            crate::eval::live_context(state, this),
        )
    }

    /// Capture a source criterion under the resolving instruction's wording.
    #[must_use]
    pub fn new_with_context(
        state: &GameState,
        chosen: DamageSourceRef,
        filter: &'static Filter,
        you: PlayerId,
        context: RuleContext,
    ) -> Option<Self> {
        let color = state
            .object(context.source)
            .and_then(|src| src.chosen_color);
        let subtype = context.resolved_subtype.or_else(|| {
            state
                .object(context.source)
                .and_then(|src| src.chosen_subtype)
        });
        Self::new_with_choices(state, chosen, filter, you, context, color, subtype)
    }

    /// Capture a source criterion with explicit frozen source choices.
    #[must_use]
    pub fn new_with_choices(
        state: &GameState,
        chosen: DamageSourceRef,
        filter: &'static Filter,
        you: PlayerId,
        context: RuleContext,
        chosen_color: Option<baylee_core::mana::ManaColor>,
        chosen_subtype: Option<baylee_core::ids::SubtypeId>,
    ) -> Option<Self> {
        let obj = state.source_object(chosen)?;
        Some(Self {
            id: chosen.object,
            version: obj.version,
            was_spell: obj.zone == Zone::Stack && obj.kind == ObjectKind::Spell,
            filter,
            you,
            this: context.source,
            text: context.text,
            chosen_color: crate::eval::filter_reads_chosen_color(filter)
                .then_some(chosen_color)
                .flatten(),
            chosen_subtype: crate::eval::filter_reads_chosen_subtype(filter)
                .then_some(chosen_subtype)
                .flatten(),
        })
    }
}

/// Eligible exact sources under a captured source-selection criterion and
/// frozen source choices.
#[must_use]
pub fn source_options_with_choices(
    state: &mut GameState,
    filter: &'static Filter,
    you: PlayerId,
    context: RuleContext,
    chosen_color: Option<baylee_core::mana::ManaColor>,
    chosen_subtype: Option<baylee_core::ids::SubtypeId>,
) -> Vec<DamageSourceRef> {
    crate::sources::options_with_choices(state, filter, you, context, chosen_color, chosen_subtype)
}

/// Every currently eligible exact source matching the filter (CR 609.7a).
#[must_use]
pub fn source_options(
    state: &mut GameState,
    filter: &'static Filter,
    you: PlayerId,
    this: ObjectId,
) -> Vec<DamageSourceRef> {
    crate::sources::options(state, filter, you, this)
}

/// Eligible exact sources under a captured source-selection criterion.
#[must_use]
pub fn source_options_with_context(
    state: &mut GameState,
    filter: &'static Filter,
    you: PlayerId,
    context: RuleContext,
) -> Vec<DamageSourceRef> {
    crate::sources::options_with_context(state, filter, you, context)
}

/// One prevention shield.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Shield {
    /// Whom it protects.
    pub protects: Shielded,
    /// How it prevents.
    pub kind: ShieldKind,
    /// The player who controlled the spell or ability that made it.
    pub controller: PlayerId,
}

impl Shield {
    /// CR 801.13b. A shield with no named endpoint needs both in
    /// range. A named endpoint is checked even after a change of control.
    pub(crate) fn in_range(&self, state: &GameState, source: PlayerId, to: DamageTarget) -> bool {
        let Some(scope) = state.scope(self.controller) else {
            return true;
        };
        let names_source = !matches!(
            self.kind,
            ShieldKind::AllCombat
                | ShieldKind::Next(_)
                | ShieldKind::NextAmountWithThen { .. }
                | ShieldKind::RedirectNext { .. }
                | ShieldKind::RedirectNextTo { source: None, .. }
        );
        let names_target = self.protects != Shielded::Everything;
        if (names_source || !names_target) && !scope.contains(source) {
            return false;
        }
        (names_source && !names_target) || state.can_affect_damage_target(self.controller, to)
    }
}

impl GameState {
    pub(crate) fn can_affect_damage_target(&self, player: PlayerId, to: DamageTarget) -> bool {
        match to {
            DamageTarget::Player(p) => self.in_range(player, p),
            DamageTarget::Object(id) => self.object_in_range(player, id),
        }
    }
}

impl Shielded {
    /// Whether damage to `recipient` is damage to what this shields.
    pub(crate) fn covers(self, state: &GameState, recipient: DamageTarget) -> bool {
        match (self, recipient) {
            (Self::Everything, _) => true,
            (Self::Player(p) | Self::PlayerOrControlledPermanents(p), DamageTarget::Player(q)) => {
                p == q
            }
            (Self::Object(id, version), DamageTarget::Object(target)) => {
                id == target && state.object(target).is_some_and(|o| o.version == version)
            }
            (Self::PlayerOrControlledPermanents(p), DamageTarget::Object(target)) => state
                .object(target)
                .is_some_and(|o| o.zone == Zone::Battlefield && o.controller == p),
            _ => false,
        }
    }
}

/// Whether `recipient` is something a redirection may move damage from or
/// to: a player, or a battlefield battle, creature or planeswalker (CR 614.9).
pub(crate) fn damageable_recipient(state: &GameState, recipient: DamageTarget) -> bool {
    match recipient {
        DamageTarget::Player(player) => !state.has_left(player),
        DamageTarget::Object(id) => state.object(id).is_some_and(|obj| {
            obj.zone == Zone::Battlefield
                && obj.characteristics().types.intersects(
                    baylee_core::types::TypeSet::CREATURE
                        .union(baylee_core::types::TypeSet::PLANESWALKER)
                        .union(baylee_core::types::TypeSet::BATTLE),
                )
        }),
    }
}
