//! baylee-cards-dsl — the card authoring framework.
//!
//! M0 defines the compiled data model ([`CardDef`]); the ability/effect
//! vocabulary ([`AbilityDef`]) is filled during M1–M2 and frozen as the LLM
//! authoring contract (`docs/card-dsl.md`).

#![warn(missing_docs)]

pub mod ability;
pub mod build;
pub mod cost;
pub mod counters;
pub mod deck_rule;
pub mod effect;
mod entry;
pub mod filter;
mod lane_filters;
pub mod mana_rule;
pub mod manaread;
mod per_player;
mod relation;
pub mod special;
pub mod static_ability;
pub mod static_rule;
pub mod text;
pub use entry::{EntryCards, EntryCount, EntryDeed, EntryFrom, EntryReward};
pub use special::{SpecialActionCost, SpecialActionEffect, SpecialActionTiming};
pub use text::TextWordKind;

/// All five mana colors (choice-mana abilities: Cavern of Souls, City
/// of Brass, Moxen, …).
pub const ALL_MANA_COLORS: &[baylee_core::mana::ManaColor] = &[
    baylee_core::mana::ManaColor::White,
    baylee_core::mana::ManaColor::Blue,
    baylee_core::mana::ManaColor::Black,
    baylee_core::mana::ManaColor::Red,
    baylee_core::mana::ManaColor::Green,
];

/// The reusable "add one mana of any color" effect (Chromatic Lantern,
/// City of Brass, Great Divide Guide).
pub static ANY_COLOR_MANA: &[crate::effect::Effect] = &[crate::effect::Effect::mana_of_any_color()];

/// Shared copy modifications for Embalm (CR 702.128a): white Zombie with no mana cost.
pub static EMBALM_MODS: &[CopyMod] = &[
    CopyMod::SetColor(ColorSet::from_slice(&[Color::White])),
    CopyMod::AddSubtype(baylee_core::generated::subtypes::creature::ZOMBIE),
    CopyMod::NoManaCost,
];

/// Shared copy modifications for Eternalize (CR 702.129a): 4/4 black Zombie with no mana cost.
pub static ETERNALIZE_MODS: &[CopyMod] = &[
    CopyMod::SetPT(4, 4),
    CopyMod::SetColor(ColorSet::from_slice(&[Color::Black])),
    CopyMod::AddSubtype(baylee_core::generated::subtypes::creature::ZOMBIE),
    CopyMod::NoManaCost,
];

static INCUBATOR_TRANSFORM_ABILITIES: &[AbilityDef] = &[AbilityDef::Activated {
    cost: Cost {
        mana: baylee_core::mana!("{2}"),
        parts: &[],
    },
    effects: &[Effect::TransformSource],
    targets: None,
    second_targets: None,
    third_targets: None,
    timing: ActivationTiming::InstantSpeed,
    mana_ability: false,
    zone: ActivationZone::Battlefield,
    limit: ActivationLimit::Unlimited,
    x_value: ActivationX::Any,
    cost_reduction: None,
}];

/// Back face of an Incubator token (CR 111.10i, CR 701.53b): 0/0 colorless
/// Phyrexian artifact creature token.
pub static PHYREXIAN_TOKEN: TokenDef = TokenDef {
    name: "Phyrexian",
    types: TypeSet::ARTIFACT.union(TypeSet::CREATURE),
    subtypes: &[baylee_core::generated::subtypes::creature::PHYREXIAN],
    power: Some(0),
    toughness: Some(0),
    ..TokenDef::DEFAULT
};

/// Predefined double-faced Incubator token (CR 111.10i, CR 701.53a–b):
/// colorless Incubator artifact with `{2}: Transform this token.` whose back
/// face is [`PHYREXIAN_TOKEN`].
pub static INCUBATOR_TOKEN: TokenDef = TokenDef {
    name: "Incubator",
    types: TypeSet::ARTIFACT,
    subtypes: &[baylee_core::generated::subtypes::artifact::INCUBATOR],
    abilities: INCUBATOR_TRANSFORM_ABILITIES,
    back_face: Some(&PHYREXIAN_TOKEN),
    ..TokenDef::DEFAULT
};

/// 1/1 red Warrior creature token created by Mobilize (CR 702.181a).
pub static WARRIOR_1_1_RED: TokenDef = TokenDef {
    name: "Warrior",
    colors: ColorSet::from_slice(&[Color::Red]),
    types: TypeSet::CREATURE,
    subtypes: &[baylee_core::generated::subtypes::creature::WARRIOR],
    power: Some(1),
    toughness: Some(1),
    ..TokenDef::DEFAULT
};

/// 1/1 white and black Spirit creature token with flying created by Afterlife
/// (CR 702.135a).
pub static SPIRIT_1_1_WHITE_BLACK_FLYING: TokenDef = TokenDef {
    name: "Spirit",
    colors: ColorSet::from_slice(&[Color::White, Color::Black]),
    types: TypeSet::CREATURE,
    subtypes: &[baylee_core::generated::subtypes::creature::SPIRIT],
    power: Some(1),
    toughness: Some(1),
    keywords: KeywordSet::FLYING,
    ..TokenDef::DEFAULT
};

/// Dynamically sized N/N white Spirit creature token created by Endure N
/// (CR 701.63a); power and toughness are supplied by resolution (`Some(n)`).
pub static SPIRIT_X_X_WHITE: TokenDef = TokenDef {
    name: "Spirit",
    colors: ColorSet::from_slice(&[Color::White]),
    types: TypeSet::CREATURE,
    subtypes: &[baylee_core::generated::subtypes::creature::SPIRIT],
    ..TokenDef::DEFAULT
};

pub use ability::{
    AbilityDef, ActivationLimit, ActivationTiming, ActivationX, ActivationZone, AmountCmp,
    AttackedTargetKind, Condition, CopyMod, CopyWhen, CounterPlacementSubject, DealtTo,
    KeywordAction, LifeTotalOperand, ModeCount, OncePer, SpellMode, StepKind, TargetSourceKind,
    Trigger, TriggerEventKind, TriggerModes, TriggerZone,
};
pub use build::prelude;
pub use build::{
    ActivatedParts, EQUIP_TARGET, LoyaltyParts, ModalTriggeredParts, SagaChapterParts, SpellParts,
    StaticParts, TriggeredParts,
};
pub use cost::{
    AltCondition, AlternativeCost, Cost, CostDeed, CostFrom, CostPart, CostReduction, CostTo,
    MoveCost,
};
pub use effect::{
    Amount, AnyPlayerCost, AttachHost, AttachmentSource, ChooseMove, ChooseZone, ColorSubject,
    CombatWatchEvent, CopyCleanup, CounterDestination, CounterDonor, CounterKind, CounterScope,
    CounterSubject, DamageRedirectTo, DamageRider, DamageTo, DefinedObjects, DelayedDuration,
    DelayedObservation, DelayedStep, DelayedTriggerWhen, DiceRollMode, DivisionAmount,
    DoublePtSubject, Effect, ExileMana, ExilePermission, ExilePlay, ExileUntil, FaceDownSpec, Find,
    LookRest, ManaDistribution, ManaRestriction, ManaSource, ManaUse, ManaValueBound, ManaValueCmp,
    ModalRestriction, MoveCounterCount, MoveCounterDest, MoveCounterSource, MoveSubject,
    MultiPlayerChoice, MultiPlayerChoiceAggregate, NumberChoiceKind, PeekPickDest, PeekRestDest,
    PlayCostMode, PlayCount, PlaySource, PlayWindow, PlayerFilter, PlayerRel, PriceTogether,
    ReflexiveEvent, ReflexiveWhen, RemoveCounterCount, RemoveCounterSubject, RepeatDomain,
    RevealUntilFound, RevealUntilRest, SearchDest, SecretNumberChoice, SourceLeaveAction,
    SpendRider, StateSubject, StateTransition, SubtypeKind, TargetChooser, TargetConstraint,
    TargetReq, TargetSlot, TargetSpec, ThisWay, TokenDef, TriggerRemember, TurnDeed,
    VariablePayKind, VoteObjectAction, VoteOption, VoteOutcome, ZoneSel,
};
// Lane "zones", 22.12.2026.
pub use effect::{CardPick, PickFrom};
pub use filter::{
    ComparedWith, DefenderIs, Filter, OriginalExpansion, PlayerMeasure, SpentManaSource, ZoneRef,
    ZoneRef as ZoneKind,
};
// d2-2 (23.12.2026).
pub use relation::{Deed, Shared, SharedWith, Since, Trait};
// Lane "effects".
pub use ability::ModesInstead;
pub use effect::ReselectedAttackers;
pub use manaread::{
    BranchedMana, Conversion, SimpleMana, mana_branched, mana_bundle, mana_conversion, mana_made,
    mana_of_each_color, mana_offer, mana_shape, mana_with_riders, mana_written, simple_mana,
    tap_only,
};
// Re-exported so the authoring macros can name them through `$crate`, and so
// a card file needs exactly one import (see `build::prelude`).
pub use baylee_core::color::{Color, ColorSet};
pub use baylee_core::ids::{CardIndex, SubtypeId};
pub use baylee_core::mana;
pub use baylee_core::mana::{ManaColor, ManaCost};
pub use baylee_core::types::{SupertypeSet, TypeSet};
pub use deck_rule::{CardPhrase, DeckRule};
pub use static_ability::{
    AbilityDonorZone, ActivatedAbilityKind, AltCastPrice, AltCastZones, AttackTaxTarget,
    CounterReplaceOp, DamageAmountReplacement, DamageRecipients, DamageRiderScope, DamagedByScope,
    DestructionInstead, DrawInstead, Duration, EntryInsteadZone, EntryPredicate, EquipTargetMetric,
    GraveyardAltKind, GraveyardExileRider, GraveyardRedirectDest, HandSizeChange, LAYERS, Layer,
    LifeGainOp, MiracleGrant, Modifier, MultiDrawReplacementKind, NextDrawReplacement, PtCount,
    ReplacementRule, SpellCastMetric, StaticAbility, TargetCostCheck, TriggerCause,
    ZonePlayCastRider, ZonePlayGrant, ZonePlayManaSpending,
};
pub use static_rule::{
    Activations, StaticRule, TapPower, TapUse, cant_be_copied, cost_or_instead, harmonize_cost,
    is_compleated, sacrificed_after_flash,
};

/// A compiled card definition: zero-cost, `'static`, registry-resident.
#[derive(Debug)]
pub struct CardDef {
    /// Rules identity, assigned once over the whole card corpus and never
    /// reused (`docs/card-identity.md`). Not a position: most indices name a
    /// card this repo compiles no `CardDef` for.
    pub index: CardIndex,
    /// Scryfall oracle id — rules identity shared by all printings.
    pub oracle_id: &'static str,
    /// Scryfall id of the reference printing used by codegen.
    pub scryfall_id: &'static str,
    /// Faces: one for normal cards, two for MDFC/split/adventure/…
    pub faces: &'static [FaceDef],
    /// Color identity across all faces (deckbuilding rule, CR 903.4).
    pub color_identity: ColorSet,
    /// Simple keyword abilities printed on the card.
    pub keywords: KeywordSet,
    /// Commander eligibility.
    pub commander: CommanderRule,
    /// Partner-family membership.
    pub partner: PartnerKind,
    /// Implementation coverage (surfaced by the gateway deckbuilder).
    pub coverage: Coverage,
    /// Ability definitions; empty until the card is implemented.
    pub abilities: &'static [AbilityDef],
    /// Fuse (CR 702.102a–d): whether both halves of this split spell card may
    /// be cast together from a player's hand as a fused split spell.
    pub fuse: bool,
    /// How many copies one deck may hold, where the card prints a number of
    /// its own. Deck construction only: `baylee_cards::formats` reads it.
    pub copies: CopyLimit,
    /// What a deck led by this card can hold that its format would refuse.
    /// Deck construction only, as [`Self::copies`] is.
    pub deck_rules: &'static [DeckRule],
}

impl CardDef {
    /// Name of the front face.
    #[must_use]
    pub fn name(&self) -> &'static str {
        self.faces.first().map_or("<unnamed>", |f| f.name)
    }

    /// Whether the card is rules-complete and tested
    /// ([`Coverage::Implemented`] only).
    #[must_use]
    pub const fn is_implemented(&self) -> bool {
        matches!(self.coverage, Coverage::Implemented)
    }

    /// Whether the card claims every printed sentence:
    /// [`Coverage::Implemented`] or [`Coverage::Generated`]. This is what
    /// makes a card playable, and what every pool-wide check of a complete
    /// card's claims asks; [`Self::is_implemented`] adds "and tested".
    #[must_use]
    pub const fn is_fully_read(&self) -> bool {
        matches!(self.coverage, Coverage::Implemented | Coverage::Generated)
    }

    /// Abilities of a face. Face 0 uses the face's own list when
    /// non-empty, else the card-level list (single-face convention).
    /// The faces a player may play as a land out of hand (or any zone a land
    /// is played from), in printed order.
    ///
    /// The front face when it is a land, because in hand a double-faced card
    /// has only its front face's characteristics (CR 712.6a). A back face
    /// only when it is a land *and* the card is modal (CR 712.9), which a
    /// `FaceDef` says as `castable_from_hand`: codegen writes it `false` on
    /// every transforming back from Scryfall's `layout`, and `xtask
    /// validate` holds it against the layout. A transforming card's land back
    /// is reached by turning over, never by a land drop.
    ///
    /// The engine's offer, its face choice and the house AI all ask this, so
    /// the agent can never count a land drop the engine will not make.
    pub fn land_faces_from_hand(&self) -> impl Iterator<Item = usize> + '_ {
        self.faces.iter().enumerate().filter_map(|(index, face)| {
            (face.types.contains(baylee_core::types::TypeSet::LAND)
                && (index == 0 || face.castable_from_hand))
                .then_some(index)
        })
    }

    /// Back faces (MDFC) use ONLY their own list — they never inherit
    /// the front's abilities.
    #[must_use]
    pub fn abilities_for_face(&self, face: usize) -> &'static [crate::ability::AbilityDef] {
        if face == 0 {
            let face_abilities: &'static [crate::ability::AbilityDef] =
                self.faces.first().map_or(&[], |f| f.abilities);
            if face_abilities.is_empty() {
                self.abilities
            } else {
                face_abilities
            }
        } else {
            self.faces
                .get(face.min(self.faces.len().saturating_sub(1)))
                .map_or(&[], |f| f.abilities)
        }
    }

    /// What `face` is wanted for besides its mana: the abilities its
    /// controller activates on the battlefield that are not mana abilities
    /// (CR 605.1a), Karakas's bounce, a creature land's animation, Mind
    /// Stone's draw. A mana planner keeps such a permanent back
    /// (`manaplan::prioritize`). Statics (Urborg) and abilities activated
    /// from elsewhere (cycling) do not count: tapping for mana costs them
    /// nothing.
    #[must_use]
    pub fn use_beyond_mana(&self, face: usize) -> UseBeyondMana {
        use crate::ability::{AbilityDef, ActivationZone};
        self.abilities_for_face(face)
            .iter()
            .filter(|ability| !ability.is_mana_ability())
            .filter_map(|ability| match ability {
                AbilityDef::Activated {
                    zone: ActivationZone::Battlefield | ActivationZone::BattlefieldOwner,
                    cost,
                    ..
                }
                | AbilityDef::ActivatedConditional {
                    zone: ActivationZone::Battlefield | ActivationZone::BattlefieldOwner,
                    cost,
                    ..
                }
                | AbilityDef::ModalActivated {
                    zone: ActivationZone::Battlefield | ActivationZone::BattlefieldOwner,
                    cost,
                    ..
                } => Some(if cost.mana == ManaCost::ZERO {
                    UseBeyondMana::Free
                } else {
                    UseBeyondMana::Paid
                }),
                _ => None,
            })
            .max()
            .unwrap_or(UseBeyondMana::Nothing)
    }

    /// Whether this is a split card (CR 709.1): two halves printed on one
    /// face, either two instant/sorcery spells (Fire // Ice) or a Room with
    /// one shared type line ([`Self::has_shared_type_line`], CR 709.5). In
    /// every zone except the stack and the battlefield such a card has both
    /// halves' characteristics combined (CR 709.4): both mana costs, so both
    /// colours and their sum for a mana value, and each half's types; the
    /// engine builds that from the two faces (`Characteristics::of_card`). On
    /// the battlefield a Room instead carries the characteristics of its
    /// unlocked doors (CR 709.5).
    ///
    /// Read off the faces, because a card file states no layout: either a
    /// Room, or two faces each castable out of a hand, neither an Adventure,
    /// and nothing on either but instant and sorcery. A double-faced card
    /// whose faces are both instants or sorceries would read as one too; none
    /// is in the pool, and a test of the pool (`baylee_cards::sides`) holds
    /// this answer against every printing's layout, so one cannot come in
    /// unseen.
    #[must_use]
    pub fn is_split_spell_card(&self) -> bool {
        if self.has_shared_type_line() {
            return true;
        }
        let spells =
            baylee_core::types::TypeSet::INSTANT.union(baylee_core::types::TypeSet::SORCERY);
        let [left, right] = self.faces else {
            return false;
        };
        left.castable_from_hand
            && [left, right].iter().all(|half| {
                (half.castable_from_hand || half.aftermath)
                    && !half.adventure
                    && !half.omen
                    && !half.flip
                    && !half.types.is_empty()
                    && half.types.difference(spells).is_empty()
            })
    }

    /// Whether this is a Kamigawa flip card (CR 710.1): two halves printed on
    /// one physical face, where `faces[1]` is the flipped version.
    #[must_use]
    pub fn is_flip_card(&self) -> bool {
        self.faces.len() >= 2 && self.faces[1].flip
    }

    /// Whether this is an Omen card (CR 720): a main face with an inset Omen
    /// instant/sorcery face (`faces[1].omen`).
    #[must_use]
    pub fn is_omen_card(&self) -> bool {
        self.faces.len() >= 2 && self.faces[1].omen
    }

    /// Whether this card is half of a meld pair (CR 712.1, CR 701.42).
    #[must_use]
    pub fn is_meld_card(&self) -> bool {
        self.faces.first().is_some_and(|f| f.meld_partner.is_some())
    }

    /// Whether this card uses the Prepare inset-spell layout (CR 723.3).
    #[must_use]
    pub fn is_prepare_card(&self) -> bool {
        self.abilities_for_face(0)
            .iter()
            .any(|a| matches!(a, crate::ability::AbilityDef::Prepared { .. }))
    }

    /// Whether this is a double-faced card under CR 712.1 (transforming DFC,
    /// modal DFC, or meld card). Split, Adventure, Omen, Vengeance, Flip, and
    /// Prepare cards are single-faced physical cards.
    #[must_use]
    pub fn is_double_faced(&self) -> bool {
        self.is_meld_card()
            || (self.faces.len() >= 2
                && !self.is_split_spell_card()
                && !self.is_flip_card()
                && !self.is_omen_card()
                && !self.faces[1].adventure
                && !self.faces[1].aftermath
                && !self.is_prepare_card())
    }

    /// Whether this card can transform (CR 701.27d, CR 712.10): a double-faced
    /// card that is not a meld card. Modal double-faced cards transform too:
    /// Eddie Brock, Tony Stark, Monica Rambeau, King T'Challa and Bruce
    /// Banner are printed as modal double-faced cards whose own abilities say
    /// "Transform", and Scryfall and `xtask validate` keep their backs
    /// castable from hand.
    #[must_use]
    pub fn can_transform(&self) -> bool {
        self.faces.len() >= 2 && self.is_double_faced() && !self.is_meld_card()
    }

    /// Whether this is a split card with one shared type line (CR 709.5), a
    /// Room: two halves, each a door that is locked or unlocked on the
    /// battlefield.
    #[must_use]
    pub fn has_shared_type_line(&self) -> bool {
        self.faces.len() == 2
            && self.faces.iter().all(|f| {
                f.subtypes
                    .contains(&baylee_core::generated::subtypes::enchantment::ROOM)
            })
    }

    /// The rules text a permanent with a shared type line has while the
    /// halves `unlocked` names are unlocked (bit 0 the left half, bit 1 the
    /// right; CR 709.5c): a locked half has none (CR 709.5). One half is
    /// that half's own list; both are the card-level list, which a Room
    /// writes as its halves' lists end to end, the left first
    /// (`lints::a_rooms_card_list_is_its_doors_lists_end_to_end` holds it).
    ///
    /// Each half's own list and never [`Self::abilities_for_face`], whose
    /// face 0 falls back to the card-level list: a Room whose left half
    /// prints nothing would have had the right half's text with only the
    /// left door open.
    #[must_use]
    pub fn door_abilities(&self, unlocked: u8) -> &'static [crate::ability::AbilityDef] {
        match unlocked & 0b11 {
            0 => &[],
            0b11 => self.abilities,
            half => self
                .faces
                .get(usize::from(half >> 1))
                .map_or(&[], |f| f.abilities),
        }
    }

    /// Keywords of a face, with [`Self::abilities_for_face`]'s rule: face 0
    /// falls back to the card-level set when it states none of its own, a
    /// back face uses only what it prints.
    ///
    /// The fallback is what keeps every single-faced card writing its
    /// keywords once. The *absence* of a fallback on the back is the load-
    /// bearing half: a front face with daybound and a back face with
    /// nightbound are opposite faces of one card (CR 702.145a), and a card
    /// whose keywords were one set would answer "has daybound" for the
    /// night side too — so CR 702.145g's "no permanents with daybound on
    /// the battlefield" could never be true and CR 702.145c would turn a
    /// permanent that is already turned over.
    #[must_use]
    pub fn keywords_for_face(&self, face: usize) -> KeywordSet {
        let mut keywords = if face == 0 {
            let own = self.faces.first().map_or(KeywordSet::EMPTY, |f| f.keywords);
            if own.is_empty() { self.keywords } else { own }
        } else {
            self.faces
                .get(face.min(self.faces.len().saturating_sub(1)))
                .map_or(KeywordSet::EMPTY, |f| f.keywords)
        };
        // Generic partner is a keyword ability, not only deckbuilding
        // metadata. Keeping it in the same projection as every other keyword
        // lets copy effects, ability removal and rules that count abilities
        // all observe it. `PartnerWith` is deliberately a different ability.
        if face == 0 && self.partner == PartnerKind::Partner {
            keywords = keywords.union(KeywordSet::PARTNER);
        }
        let face_idx = face.min(self.faces.len().saturating_sub(1));
        if self.faces.get(face_idx).is_some_and(|f| {
            f.freerunning.is_some()
                || f.alternative_costs.iter().any(|alt| {
                    matches!(
                        alt.condition,
                        AltCondition::If(
                            Condition::DealtCombatDamageToPlayerByAssassinOrCommanderThisTurn
                        )
                    )
                })
        }) {
            keywords = keywords.union(KeywordSet::FREERUNNING);
        }
        if self.faces.get(face_idx).is_some_and(|f| {
            f.enter_modifiers
                .iter()
                .any(|m| matches!(m, EnterModifier::Sunburst))
        }) {
            keywords = keywords.union(KeywordSet::SUNBURST);
        }
        if self.abilities_for_face(face).iter().any(|ability| {
            matches!(
                ability,
                AbilityDef::Static(StaticAbility {
                    filter: Filter::This,
                    modifier: Modifier::Sneak(_),
                    condition: None,
                    ..
                })
            )
        }) {
            keywords = keywords.union(KeywordSet::SNEAK);
        }
        keywords
    }

    /// Every keyword printed anywhere on the card.
    ///
    /// For the checks that ask about the card rather than the permanent —
    /// "does any rule read this bit" — where reading one face would miss
    /// what the other prints.
    #[must_use]
    pub fn all_keywords(&self) -> KeywordSet {
        (0..self.faces.len().max(1))
            .map(|f| self.keywords_for_face(f))
            .fold(self.keywords, KeywordSet::union)
    }

    /// Returns the label of the `option`-th [`VoteOption`] printed on `face`
    /// (`CR 701.38`), if any.
    #[must_use]
    pub fn vote_option_name(&self, face: usize, option: u8) -> Option<&'static str> {
        let mut found = None;
        let walk_slice = |slice: &'static [Effect], out: &mut Option<&'static str>| {
            let mut seen = 0;
            Effect::walk(slice, &mut seen, &mut |effect| {
                if out.is_none()
                    && let Effect::Vote { options, .. } = effect
                {
                    *out = options.get(usize::from(option)).map(|o| o.name);
                }
            });
        };
        for ability in self.abilities_for_face(face) {
            match ability {
                AbilityDef::Spell { effects, .. }
                | AbilityDef::Activated { effects, .. }
                | AbilityDef::ActivatedConditional { effects, .. }
                | AbilityDef::Loyalty { effects, .. }
                | AbilityDef::Triggered { effects, .. }
                | AbilityDef::SagaChapter { effects, .. } => walk_slice(effects, &mut found),
                AbilityDef::ModalSpell { modes, .. }
                | AbilityDef::Modal { modes, .. }
                | AbilityDef::ModalActivated { modes, .. }
                | AbilityDef::ModalTriggered { modes, .. } => {
                    for mode in *modes {
                        walk_slice(mode.effects, &mut found);
                    }
                }
                _ => {}
            }
            if found.is_some() {
                return found;
            }
        }
        None
    }

    /// Returns the combined per-extra-target mana cost (`CR 207.2c` Strive /
    /// `CR 601.2f`) printed on `face`, if any.
    #[must_use]
    pub fn per_extra_target_cost(&self, face: usize) -> Option<ManaCost> {
        let mut out: Option<ManaCost> = None;
        for ability in self.abilities_for_face(face) {
            if let Some(cost) = ability.per_extra_target_cost() {
                out = Some(out.map_or(cost, |acc| acc.combine(&cost)));
            }
        }
        out
    }
}

impl CardDef {
    /// The neutral card: no faces, no abilities, not implemented.
    ///
    /// Card files spell out only what distinguishes the card and finish with
    /// `..CardDef::DEFAULT`. Two defaults are deliberately the *pessimistic*
    /// choice rather than the common one:
    ///
    /// - `index` is 0, which every other card's index collides with. The
    ///   registry consistency test in `baylee-cards` fails loudly if a card
    ///   file forgets it, instead of silently shadowing card 0.
    /// - `coverage` is [`Coverage::Unimplemented`], so a stub that was never
    ///   finished cannot claim to be playable in the deckbuilder just because
    ///   somebody deleted a line.
    pub const DEFAULT: Self = Self {
        index: CardIndex::new(0),
        oracle_id: "",
        scryfall_id: "",
        faces: &[],
        color_identity: ColorSet::EMPTY,
        keywords: KeywordSet::EMPTY,
        commander: CommanderRule::NotEligible,
        partner: PartnerKind::None,
        coverage: Coverage::Unimplemented,
        abilities: &[],
        fuse: false,
        copies: CopyLimit::Format,
        deck_rules: &[],
    };
}

impl Default for CardDef {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// What a permanent is wanted for besides its mana
/// ([`CardDef::use_beyond_mana`]), the stronger claim on staying untapped last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum UseBeyondMana {
    /// Nothing: a plain land, a static one (Urborg).
    Nothing,
    /// An ability that costs mana of its own: Mind Stone's draw. Keeping the
    /// permanent up is worth something only with that mana beside it.
    Paid,
    /// An ability that costs no mana: Karakas's bounce.
    Free,
}

/// Prototype's alternative characteristics (CR 702.160, CR 719.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Prototype {
    /// Mana cost, which also determines color and mana value.
    pub cost: ManaCost,
    /// Base power.
    pub power: i16,
    /// Base toughness.
    pub toughness: i16,
}

impl Prototype {
    /// Construct a prototype characteristic block (CR 702.160, CR 719.3).
    #[must_use]
    pub const fn new(cost: ManaCost, power: i16, toughness: i16) -> Self {
        Self {
            cost,
            power,
            toughness,
        }
    }
}

/// Emerge's alternative casting cost (CR 702.119a–b): pay `cost` and sacrifice
/// a permanent matching `from` rather than paying the printed mana cost,
/// reducing the spell's total generic mana cost by the sacrificed permanent's
/// mana value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Emerge {
    /// Base emerge mana cost.
    pub cost: ManaCost,
    /// Filter for the controlled permanent sacrificed (normally `&Filter::CREATURE`,
    /// or e.g. `&Filter::ARTIFACT` for "Emerge from artifact", CR 702.119b).
    pub from: &'static Filter,
}

impl Emerge {
    /// Standard creature emerge (`Emerge [cost]`, CR 702.119a).
    #[must_use]
    pub const fn creature(cost: ManaCost) -> Self {
        Self {
            cost,
            from: &Filter::CREATURE,
        }
    }

    /// Variant emerge (`Emerge from [quality] [cost]`, CR 702.119b).
    #[must_use]
    pub const fn from(cost: ManaCost, from: &'static Filter) -> Self {
        Self { cost, from }
    }
}

/// Escape's cost (CR 702.138a): "Escape—[mana], Exile [N] other cards from
/// your graveyard." Every printed escape cost is that shape.
#[derive(Clone, Copy, Debug)]
pub struct Escape {
    /// The mana part, paid rather than the mana cost.
    pub cost: ManaCost,
    /// How many *other* cards in the caster's graveyard are exiled with it.
    pub exile: u8,
}

/// "As an additional cost to cast this spell, behold a [filter] or pay [cost]"
/// (CR 701.60a): choose a permanent you control matching `filter` or reveal a
/// card in your hand matching `filter`, or pay `cost`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BeholdOrPay {
    /// What permanent or hand card satisfies the behold option.
    pub filter: &'static Filter,
    /// Alternative additional mana cost paid if not beholding.
    pub cost: ManaCost,
}

/// One face of a card.
#[derive(Debug)]
#[allow(clippy::struct_excessive_bools)] // card faces accumulate boolean rule markers
pub struct FaceDef {
    /// Secondary copiable cost and size when cast prototyped (CR 719).
    pub prototype: Option<Prototype>,
    /// Disguise cost to turn this permanent face up (CR 702.168).
    pub disguise: Option<ManaCost>,
    /// Replicate (CR 702.56a): "as an additional cost to cast this spell,
    /// you may pay [cost] any number of times" and "when you cast this
    /// spell, if a replicate cost was paid for it, copy it for each time
    /// its replicate cost was paid; if the spell has any targets, you may
    /// choose new targets for any of the copies".
    ///
    /// A face field and not an ability, as miracle and disguise are: the
    /// cast wizard asks how many times as it announces the additional costs
    /// (CR 601.2b), the payment adds the cost that many times (CR 601.2f),
    /// and the engine writes a counted `Effect::CopyThisSpell` instruction
    /// on the cast trigger. Every printed replicate cost is mana.
    pub replicate: Option<ManaCost>,
    /// Multikicker (CR 702.33c): "you may pay an additional [cost] any
    /// number of times as you cast this spell". A multikicker cost is a
    /// kicker cost, so a spell paid once or more has been kicked (702.33d):
    /// `Effect::IfKicked` and `Filter::Kicked` read it as they read kicker,
    /// and `Amount::TimesKicked` is how many times.
    ///
    /// A face field for the reason [`Self::replicate`] gives. Every printed
    /// multikicker cost is mana, one of them a hybrid symbol.
    pub multikicker: Option<ManaCost>,
    /// Buyback (CR 702.27a): "you may pay an additional [cost] as you cast
    /// this spell" and "if the buyback cost was paid, put this spell into
    /// its owner's hand instead of into that player's graveyard as it
    /// resolves".
    ///
    /// A face field and not an ability: both halves function on the stack
    /// and neither can be aimed at anything, so the wizard asks it with the
    /// other additional costs (CR 601.2b) and `Engine::finalize_spell` reads
    /// the answer. Printed buyback costs are mana or a list of parts
    /// ("Sacrifice a land", "Pay 3 life, Discard a card at random").
    pub buyback: Option<crate::cost::Cost>,
    /// Only actual mana of this color may pay the X portion. Cost
    /// reductions still reduce that generic portion before mana is paid.
    pub x_mana_color: Option<baylee_core::color::Color>,
    /// Only these actual mana colors may pay the X component.
    pub x_mana_colors: Option<baylee_core::color::ColorSet>,
    /// Additional generic mana for each chosen target beyond the first.
    /// This changes the casting cost, never the spell's mana value.
    pub extra_target_cost: u32,
    /// Face name.
    pub name: &'static str,
    /// Mana cost (`ManaCost::ZERO` for lands/MDFC backs without cost).
    pub mana_cost: ManaCost,
    /// Types.
    pub types: TypeSet,
    /// Supertypes.
    pub supertypes: SupertypeSet,
    /// Subtypes (definition-side list; instances use the 1024-bit bitmap).
    pub subtypes: &'static [SubtypeId],
    /// Power (creatures).
    pub power: Option<i16>,
    /// Toughness (creatures).
    pub toughness: Option<i16>,
    /// Loyalty (planeswalkers).
    pub loyalty: Option<u16>,
    /// Printed starting defense of a battle.
    pub defense: Option<u16>,
    /// Alternative costs (pitch, evoke, conditional free — CR 601.2b).
    pub alternative_costs: &'static [crate::cost::AlternativeCost],
    /// Optional additional costs offered at cast (kicker, CR 702.33).
    pub additional_costs: &'static [crate::cost::Cost],
    /// Replaces the first target requirement when kicker is paid. Such
    /// spells offer ordinary and kicked casts with their complete prices.
    pub kicked_targets: Option<crate::effect::TargetReq>,
    /// Mandatory additional cost parts paid at cast (Toxic Deluge's
    /// "pay X life").
    pub mandatory_additional_costs: &'static [crate::cost::CostPart],
    /// As-it-enters-the-battlefield modifiers (taplands, shocklands).
    pub enter_modifiers: &'static [EnterModifier],
    /// Per-face abilities (MDFC backs; face 0 falls back to the
    /// card-level list when empty).
    pub abilities: &'static [crate::ability::AbilityDef],
    /// Simple keywords printed on *this* face, with the same fallback as
    /// [`FaceDef::abilities`] — see [`CardDef::keywords_for_face`].
    ///
    /// A single-faced card leaves this empty and states its keywords once,
    /// at card level. A transforming card cannot: daybound is printed on
    /// the front face and nightbound on the back (CR 702.145a), and a card
    /// claiming both at once would be a permanent that is simultaneously
    /// the thing that turns over at night and the thing that turns back.
    pub keywords: KeywordSet,
    /// Color indicator (CR 202.2e): the dot printed on a face with no mana
    /// cost, which is where its color comes from.
    ///
    /// Empty on every face that has a cost — the cost already says it. It
    /// exists for transformed backs: Dire-Strain Brawler is green, and
    /// nothing but this says so, so without it every werewolf stopped being
    /// green the moment it turned over.
    pub color_indicator: ColorSet,
    /// Whether this face can be cast from the hand. False exactly on a
    /// nonmodal double-faced card's back face — a transforming back, which
    /// is reached by turning over, and a disturb back, which is cast from
    /// the graveyard (`xtask validate` holds it against Scryfall's
    /// `layout`). The engine reads it as that: such a face's mana value is
    /// its front face's (CR 202.3b, `Characteristics::front_mana_value`).
    pub castable_from_hand: bool,
    /// Foretell cost: pay {2} to exile this from hand face down during its
    /// owner's turn, then cast it after that turn for this alternative cost.
    /// The permission is part of the exiled incarnation, not a suspend counter.
    pub foretell: Option<ManaCost>,
    /// Miracle cost: when revealed as the first card drawn this turn, the
    /// card may be cast for this cost (CR 702.94).
    pub miracle: Option<ManaCost>,
    /// Flashback (CR 702.34a): this card may be cast from its owner's
    /// graveyard for this cost rather than its mana cost, and is exiled
    /// instead of going anywhere else afterwards. A non-mana-only flashback
    /// cost uses [`ManaCost::ZERO`] here and [`Self::flashback_parts`] below.
    pub flashback: Option<ManaCost>,
    /// Non-mana parts of this face's flashback cost, paid while casting.
    /// Empty for an ordinary mana-only flashback cost.
    pub flashback_parts: &'static [crate::cost::CostPart],
    /// Beam me up: graveyard alternative mana cost plus returning a creature.
    /// The spell is exiled whenever it leaves the stack after paying this cost.
    pub beam_me_up: Option<ManaCost>,
    /// Delve (CR 702.66): each card exiled from your graveyard while
    /// casting pays for {1} — as many cards as the spell's total cost has
    /// generic mana, and no more (CR 702.66a).
    pub delve: bool,
    /// Convoke (CR 702.51a): each untapped creature tapped while casting
    /// pays for {1} of the spell's total cost. Creatures only, never an
    /// artifact; paying a coloured pip with a creature of that colour is #230.
    pub convoke: bool,
    /// Improvise (CR 702.126a): "for each generic mana in this spell's total
    /// cost, you may tap an untapped artifact you control rather than pay
    /// that mana", after the total cost is determined (CR 702.126b). With
    /// convoke on the same face an artifact creature is one permanent and
    /// pays once. `Effect::NextSpellThisTurnHasImprovise` gives a player's
    /// next spell the same.
    pub improvise: bool,
    /// Waterbend (CR 701.67a): the face's optional additional cost is a
    /// waterbend cost, so when it is paid each untapped artifact or creature
    /// tapped pays for {1} of *that* cost's generic mana and of nothing else
    /// (CR 701.67b). A declined waterbend taps nothing.
    ///
    /// Not convoke, which it was written as until #229: convoke taps
    /// creatures only, for any part of the whole cost, whether or not an
    /// additional cost was paid.
    pub waterbend: bool,
    /// A conditional cost reduction printed on the card.
    pub cost_reduction: Option<crate::cost::CostReduction>,
    /// Disturb (CR 702.146): this face may be cast from the graveyard
    /// for its mana cost; exile it after.
    pub disturb: bool,
    /// Adventure (CR 716): this face is an Adventure spell — when it
    /// resolves, exile the card; the front face may then be cast from
    /// exile.
    pub adventure: bool,
    /// Dash (CR 702.109a): the card may be cast for this cost rather than
    /// its mana cost; if it was, the permanent it becomes has haste and
    /// returns to its owner's hand at the beginning of the next end step.
    /// Mana only, as every printed dash cost is.
    pub dash: Option<ManaCost>,
    /// Blitz (CR 702.152a): the card may be cast for this cost rather than
    /// its mana cost; if it was, the permanent it becomes has haste,
    /// "When this permanent dies, draw a card", and is sacrificed at the
    /// beginning of the next end step.
    pub blitz: Option<crate::cost::Cost>,
    /// Escape (CR 702.138a): the card may be cast from its owner's
    /// graveyard for this cost rather than its mana cost. A spell cast so,
    /// and the permanent it becomes, "escaped" (CR 702.138b), which
    /// `Condition::Escaped` asks.
    pub escape: Option<Escape>,
    /// Printed freerunning cost; presence is a spell characteristic even when this cost is not paid.
    pub freerunning: Option<ManaCost>,
    /// "As an additional cost to cast this spell, behold a [filter] or pay [cost]" (CR 701.60a).
    pub behold_or_pay: Option<BeholdOrPay>,
    /// Morph cost to turn this permanent face up (CR 702.37).
    pub morph: Option<ManaCost>,
    /// Megamorph cost to turn this permanent face up and put a +1/+1 counter on it (CR 702.37b).
    pub megamorph: Option<ManaCost>,
    /// Non-mana parts of this face's morph/megamorph/disguise cost, paid when turning face up.
    pub morph_parts: &'static [crate::cost::CostPart],
    /// Bestow cost to cast this card as an Aura enchantment with enchant creature (CR 702.103).
    pub bestow: Option<crate::cost::Cost>,
    /// Jump-start (CR 702.133a): cast from owner's graveyard by discarding a card in addition to
    /// its other costs, and exile it instead of putting it anywhere else when leaving the stack.
    pub jump_start: bool,
    /// Aftermath (CR 702.127a), and the inset Vengeance spell of a creature card, which says the
    /// same without the keyword: this half can only be cast from its owner's graveyard,
    /// and is exiled instead of put anywhere else when leaving the stack.
    pub aftermath: bool,
    /// Mutate cost to cast this creature spell merging with a non-Human creature you own (CR 702.140).
    pub mutate: Option<ManaCost>,
    /// Entwine cost to choose all modes of this modal spell (CR 702.42).
    pub entwine: Option<crate::cost::Cost>,
    /// How many modes are chosen instead of the printed count while a
    /// condition holds.
    pub modes_instead: Option<crate::ability::ModesInstead>,
    /// Madness (CR 702.35): discard this card into exile instead, then its
    /// owner may cast it for this cost as that triggered ability resolves.
    pub madness: Option<crate::cost::Cost>,
    /// Bargain (CR 702.166a): as an optional additional cost to cast this
    /// spell, its controller may sacrifice an artifact, enchantment, or token.
    pub bargain: bool,
    /// Emerge (CR 702.119a–b): alternative cost sacrificing a matching
    /// permanent and reducing generic mana by its mana value.
    pub emerge: Option<Emerge>,
    /// Squad (CR 702.157a–b): optional repeatable additional cost; when this
    /// creature enters, create a token copy of it for each time paid.
    pub squad: Option<crate::cost::Cost>,
    /// Offspring (CR 702.175a–b): optional additional cost; when this permanent
    /// enters, create a 1/1 token copy of it if paid.
    pub offspring: Option<crate::cost::Cost>,
    /// Plot (CR 702.170a–f): sorcery-speed special action from hand paying this
    /// cost to exile the card face up as plotted; on any later turn its owner
    /// may cast it from exile as a sorcery without paying its mana cost.
    pub plot: Option<ManaCost>,
    /// Casualty N (CR 702.153a–b): optional additional cost sacrificing a
    /// creature with power N or greater; when cast with casualty paid, copy
    /// this spell on the stack (`may_choose_new_targets = true`).
    pub casualty: Option<u8>,
    /// Impending N—[cost] (CR 702.176a): alternative cost `(N, cost)`; when
    /// paid, enters with `N` time counters, is not a creature while it has a
    /// time counter on it, and removes a time counter at the beginning of each
    /// of your end steps.
    pub impending: Option<(u8, ManaCost)>,
    /// Gift a [something] (CR 702.174a–i): optional additional cost choosing an
    /// opponent (`Rider::GiftPromisedTo`); delivers the promised gift on spell
    /// resolution (instants/sorceries) or permanent entry.
    pub gift: Option<GiftKind>,
    /// Warp (CR 702.185a–b): alternative cost to cast this card from your hand;
    /// if its warp cost was paid, exile the permanent this spell becomes at the
    /// beginning of the next end step, and its owner may cast it from exile on
    /// a later turn.
    pub warp: Option<crate::cost::Cost>,
    /// Mayhem [cost] (`CR 702.187a`): alternative cost to cast this card from
    /// its owner's graveyard if that player discarded this exact graveyard
    /// incarnation this turn. Timing rules still apply, and the spell is not
    /// exiled when it leaves the stack.
    pub mayhem: Option<ManaCost>,
    /// Non-kicker optional additional spell cost (`"As an additional cost to
    /// cast this spell, you may [cost]"`, CR 118.8b). Distinct from
    /// [`Self::additional_costs`] so paying it sets
    /// [`crate::Condition::OptionalCostPaid`] without kicking the spell or
    /// triggering kicker synergies.
    pub optional_cost: Option<crate::cost::Cost>,
    /// Paying `optional_cost` also lets this spell be cast as though it had
    /// flash. The ordinary route keeps its printed timing and cost.
    pub optional_cost_grants_flash: bool,
    /// Flip (CR 710): this face (`faces[1]`) is the alternative (flipped) half
    /// of a Kamigawa flip card. Never cast from hand (`castable_from_hand = false`);
    /// once flipped, its name, type line, text box, power, and toughness replace
    /// face 0 while retaining face 0's mana cost and color.
    pub flip: bool,
    /// Omen (CR 720): this face (`faces[1]`) is an Omen spell — when cast as an
    /// Omen and it resolves, its owner shuffles it into their library instead of
    /// putting it into their graveyard.
    pub omen: bool,
    /// Meld partner card name (CR 701.42, CR 712.1): marks both halves of a meld
    /// pair as double-faced meld cards (`MeldPair:`).
    pub meld_partner: Option<&'static str>,
}

impl FaceDef {
    /// Whether this face prints morph, megamorph, or disguise to be cast face down for `{3}`.
    #[must_use]
    pub const fn has_face_down_cast(&self) -> bool {
        self.disguise.is_some() || self.morph.is_some() || self.megamorph.is_some()
    }

    /// The `(mana, parts, is_megamorph)` paid to turn a face-down permanent with this face up.
    #[must_use]
    pub const fn turn_face_up_cost(
        &self,
    ) -> Option<(ManaCost, &'static [crate::cost::CostPart], bool)> {
        if let Some(cost) = self.disguise {
            Some((cost, self.morph_parts, false))
        } else if let Some(cost) = self.megamorph {
            Some((cost, self.morph_parts, true))
        } else if let Some(cost) = self.morph {
            Some((cost, self.morph_parts, false))
        } else {
            None
        }
    }

    /// The neutral face: nameless, costless, typeless, castable from hand.
    ///
    /// Every card file builds its faces as `FaceDef { …, ..FaceDef::DEFAULT }`
    /// so that a face lists only what is printed on it. Adding a field to
    /// [`FaceDef`] then costs one line here instead of one line in every card
    /// file, and a card that does not care about the new rule keeps compiling.
    ///
    /// `castable_from_hand` defaults to `true` because that is what a printed
    /// face normally is; only a nonmodal double-faced card's back opts out.
    pub const DEFAULT: Self = Self {
        prototype: None,
        disguise: None,
        replicate: None,
        multikicker: None,
        buyback: None,
        x_mana_color: None,
        x_mana_colors: None,
        extra_target_cost: 0,
        name: "",
        mana_cost: ManaCost::ZERO,
        types: TypeSet::EMPTY,
        supertypes: SupertypeSet::EMPTY,
        subtypes: &[],
        power: None,
        toughness: None,
        loyalty: None,
        defense: None,
        alternative_costs: &[],
        additional_costs: &[],
        kicked_targets: None,
        mandatory_additional_costs: &[],
        enter_modifiers: &[],
        abilities: &[],
        keywords: KeywordSet::EMPTY,
        color_indicator: ColorSet::EMPTY,
        castable_from_hand: true,
        foretell: None,
        miracle: None,
        flashback: None,
        flashback_parts: &[],
        beam_me_up: None,
        delve: false,
        convoke: false,
        improvise: false,
        waterbend: false,
        cost_reduction: None,
        disturb: false,
        adventure: false,
        dash: None,
        blitz: None,
        escape: None,
        freerunning: None,
        behold_or_pay: None,
        morph: None,
        megamorph: None,
        morph_parts: &[],
        bestow: None,
        jump_start: false,
        aftermath: false,
        mutate: None,
        entwine: None,
        modes_instead: None,
        madness: None,
        bargain: false,
        emerge: None,
        squad: None,
        offspring: None,
        plot: None,
        casualty: None,
        impending: None,
        gift: None,
        warp: None,
        mayhem: None,
        optional_cost: None,
        optional_cost_grants_flash: false,
        flip: false,
        omen: false,
        meld_partner: None,
    };
}

impl Default for FaceDef {
    fn default() -> Self {
        Self::DEFAULT
    }
}

const CASUALTY_CLAUSES: [[Filter; 2]; 256] = {
    let mut out = [[Filter::CREATURE, Filter::PowerAtLeast(0)]; 256];
    let mut i = 0_usize;
    while i < 256 {
        #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
        {
            out[i] = [Filter::CREATURE, Filter::PowerAtLeast(i as i16)];
        }
        i += 1;
    }
    out
};

const CASUALTY_FILTERS: [Filter; 256] = {
    let mut out = [Filter::CREATURE; 256];
    let mut i = 0_usize;
    while i < 256 {
        out[i] = Filter::And(&CASUALTY_CLAUSES[i]);
        i += 1;
    }
    out
};

/// Creature with projected power `min_power` or greater, used by
/// [`FaceDef::casualty`] (`CR 702.153a`).
#[must_use]
pub const fn casualty_creature_filter(min_power: u8) -> &'static Filter {
    &CASUALTY_FILTERS[min_power as usize]
}

/// Gift promised to a chosen opponent as an optional additional spell cost
/// (`CR 702.174a–i`).
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub enum GiftKind {
    /// "Gift a card" — the chosen player draws a card (`CR 702.174e`).
    Card,
    /// "Gift a Food" — the chosen player creates a Food token (`CR 702.174d`).
    Food,
    /// "Gift a tapped Fish" — the chosen player creates a tapped 1/1 blue Fish
    /// creature token (`CR 702.174f`).
    TappedFish,
    /// "Gift a Treasure" — the chosen player creates a Treasure token (`CR 702.174h`).
    Treasure,
    /// "Gift an Octopus" — the chosen player creates an 8/8 blue Octopus
    /// creature token (`CR 702.174i`).
    Octopus,
    /// "Gift an extra turn" — the chosen player takes an extra turn after this
    /// one (`CR 702.174g`).
    ExtraTurn,
}

/// As-it-enters-the-battlefield modifiers (CR 614.1c/d).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EnterModifier {
    /// Choose and remember an inclusive bounded number before entry.
    ChooseNumber {
        /// Lowest permitted choice, inclusive.
        min: u8,
        /// Highest permitted choice, inclusive.
        max: u8,
    },
    /// Choose copiable characteristic changes before entry.
    ChooseShape(&'static [&'static [CopyMod]]),
    /// Sacrifice exactly these permanents before entry, or put this card in its owner's graveyard.
    SacrificeOrGraveyard {
        /// Permanents the entering controller may sacrifice.
        filter: &'static Filter,
        /// Exact number required for the entry.
        count: u8,
    },
    /// Discard a matching hand card before entry, or put this card in its owner's graveyard.
    DiscardOrGraveyard(&'static Filter),
    /// Sacrifice any number of matching permanents and remember how many for a P/T CDA.
    SacrificeForPowerToughness(&'static Filter),
    /// Sacrifice all matching permanents controlled by the entering controller, before entry.
    SacrificeOthers(&'static Filter),
    /// Enters tapped unless this condition holds as it enters.
    TappedUnlessCondition(crate::Condition),
    /// Enters tapped (triomes, Arcane Sanctum).
    Tapped,
    /// Enters tapped unless you control a matching permanent (checklands).
    TappedUnless(&'static Filter),
    /// Enters tapped unless you control at least `at_least` matching
    /// permanents (the battle lands' "two or more basic lands").
    ///
    /// A variant of its own rather than a count on [`Self::TappedUnless`]: a
    /// checkland asks about *a* permanent, which is what its sentence says,
    /// and a card never restates a default.
    TappedUnlessCount {
        /// What each of them has to be.
        filter: &'static Filter,
        /// How many of them it takes.
        at_least: u8,
    },
    /// Enters tapped unless you control **at most** `at_most` matching
    /// permanents (the fast lands' "two or fewer other lands").
    ///
    /// The upper bound to [`Self::TappedUnlessCount`]'s lower one, and a
    /// variant rather than a signed count because no card prints a bound it
    /// does not mean: a fast land is turned *off* by a board a slow land is
    /// turned on by, and a reader that had to pick a direction from a number
    /// would be guessing at the one thing the sentence is about.
    ///
    /// Magic prints the same predicate from both ends and the reference
    /// spells it three ways. A fast land prints the bound — "enters tapped
    /// unless you control two or fewer other lands", `GT2` — and the
    /// Forgotten Realms manlands print the complement — "if you control two
    /// or more other lands, this land enters tapped", written `GE2` on three
    /// of them and `GT1` on the other two. All of it is one `at_most`, which
    /// is why this carries no comparison of its own.
    ///
    /// "Other" needs no clause here either: the count skips the entering
    /// permanent, for the reason `Engine::controls_count` gives.
    TappedUnlessAtMost {
        /// What each of them has to be.
        filter: &'static Filter,
        /// How many of them it may be and still enter untapped.
        at_most: u8,
    },
    /// Enters tapped unless you have `at_least` opponents (the Battlebond
    /// "crowd" lands: "unless you have two or more opponents").
    ///
    /// Not a [`Self::TappedUnlessCount`] over some filter, because no filter
    /// reaches a *player*: this counts seats, and which seats count is a rule
    /// rather than a description. A **teammate is not an opponent**
    /// (`GameState::is_opponent` reads the sides `SeatSpec::team` put players
    /// on), and a player who has already lost is not one either — in a
    /// four-player game that has gone to three, these lands are looking at
    /// two.
    TappedUnlessOpponents {
        /// How many opponents it takes to enter untapped.
        at_least: u8,
    },
    /// Enters tapped unless **some** player is at `life` or below (the
    /// Duskmourn "unlucky" lands: "unless a player has 13 or less life").
    ///
    /// *A* player, which includes you: your own twelve life turns your own
    /// land on, and that is the half a test at twenty-all cannot see. Signed,
    /// because a life total can be negative between a loss and the
    /// state-based action that reads it (CR 704.5a), and a player at −2 has
    /// thirteen or less life by any reading.
    TappedUnlessSomeoneAtOrBelow {
        /// The life total that counts as low enough.
        life: i32,
    },
    /// "You may pay N life; if you don't, this enters tapped" (shocklands).
    TappedOrPayLife(u16),
    /// Optional tapped entry; choosing it also gives the entering controller player counters.
    TappedForPlayerCounters {
        /// Kind of player counter.
        kind: CounterKind,
        /// Number received when this entry replacement is accepted.
        amount: u16,
    },
    /// "As this enters, you lose life equal to your life total" (Lich). A
    /// replacement on the way in (CR 614.12), so it has happened before the
    /// permanent's static abilities are first asked anything. A total of 0
    /// or less loses nothing: life can't be lost in a negative amount.
    LoseLifeEqualToLife,
    /// "As this enters, you may reveal a matching card from your **hand**.
    /// If you don't, this enters tapped" (the Lorwyn reveal lands and the
    /// Shadows/M21 snarls).
    ///
    /// The one modifier in this family whose filter is read against a card
    /// in a **hidden zone**. Every `TappedUnless…` sibling counts permanents
    /// on the battlefield, which is why not one of them could say this
    /// sentence and why nineteen lands sat at `Coverage::Partial` with the
    /// clause dropped — they entered untapped unconditionally, which is the
    /// half of the card that is pure upside.
    ///
    /// It is a *choice of card* rather than a yes-or-no, because CR 701.20a
    /// shows the card to every player: a hand holding two Faeries reveals
    /// one of them and the opponent learns which. Naming nothing is how the
    /// offer is declined, so a hand with no matching card is not asked at
    /// all — the same shape [`Self::TappedOrPayLife`] takes when the life
    /// cannot be paid. CR 701.20b: the card does not leave the hand.
    TappedUnlessReveal(&'static Filter),
    /// Reveal a matching card or already control a matching permanent.
    TappedUnlessRevealOrControl(&'static Filter),
    /// "As this enters, choose a creature type" (Roaming Throne,
    /// Reflections of Littjara, Cavern of Souls).
    ChooseSubtype,
    /// Choose one of this explicitly printed list of creature types.
    ChooseSubtypeFrom(&'static [baylee_core::ids::SubtypeId]),
    /// As this permanent enters, choose an opponent (Black Vise).
    ChooseOpponent,
    /// "As this enters, choose a basic land type" (Phantasmal Terrain): one
    /// of the five CR 205.3i names, kept where [`Self::ChooseSubtype`] keeps
    /// its answer, and read back by [`crate::Modifier::SetLandTypeToChosen`].
    ChooseBasicLandType,
    /// Choose an ordered pair of basic land types. The same type may be
    /// chosen twice; the first is read by `MatchesChosenTypeOfSource`, the
    /// second by `SetLandTypeToSecondChosen`.
    ChooseTwoBasicLandTypes,
    /// "As this enters, choose a card name" (Pithing Needle).
    ///
    /// Any card's name, and of any of its faces (CR 201.4, 201.4b–f); the
    /// name of a token only when a card has it too, so the pool's cards are
    /// the whole list a game can mean. The answer is kept on the permanent
    /// as the card and face it was read off, and
    /// [`crate::Modifier::ChosenNameCantActivate`] reads it back.
    ChooseCardName,
    /// As this enters, choose a card name whose printed face has none of
    /// these types (Meddling Mage's "nonland card name"). The answer is
    /// remembered exactly as [`Self::ChooseCardName`] remembers it.
    ChooseCardNameExcept(TypeSet),
    /// "As this enters, choose a card type" (Serra's Emissary, CR 205.2a).
    /// The answer belongs to this permanent and is read by
    /// [`crate::Filter::OfSourceChosenCardType`].
    ChooseCardType,
    /// "As this enters, choose a color" (Uncharted Haven, Shimmerdrift Vale,
    /// the Gates).
    ///
    /// The colour is kept on the permanent and read back by
    /// [`ManaSource::Chosen`], which is what "one mana of the chosen color"
    /// means. A permanent that never went through this modifier has no
    /// chosen colour, and the reader treats that as producing nothing rather
    /// than as a colour of its own — a copy of one of these lands made by
    /// something that is not an entry is the case that reaches it.
    ChooseColor,
    /// "As this enters, choose a color other than *c*" (the Thriving cycle,
    /// the Gates of the guildless).
    ///
    /// A variant of its own rather than an option on [`Self::ChooseColor`],
    /// for the reason [`Self::TappedUnlessCount`] is one: the card that says
    /// "choose a color" says nothing about an exclusion, and a card never
    /// restates a default. Exactly one colour, because the reference corpus
    /// prints the exclusion ten times and never with two.
    ChooseColorExcept(baylee_core::mana::ManaColor),
    /// Enters with the prepared marker (Emeritus of Woe).
    Prepared,
    /// "This enters with N [kind] counters on it" (the Vivid lands, Tendo
    /// Ice Bridge, the storage lands, Wishclaw Talisman).
    ///
    /// A replacement effect like every other modifier here (CR 614.1c), and
    /// that is the load-bearing part rather than a citation: a counter
    /// doubler applies to what a replacement effect places (CR 614.16), so
    /// a Vivid land arriving under a Doubling Season brings four charge
    /// counters and not two. The engine therefore puts them through
    /// `replacement::put_counters`, the same door a resolving spell uses,
    /// and inherits that for nothing.
    ///
    /// **Not** the same thing as a counter paid as a cost, which takes the
    /// other door on purpose — see [`crate::CostPart::RemoveCounterSelf`].
    ///
    /// The count is an [`Amount`] and not a number, because Walking Ballista
    /// and every other `{X}{X}` body says "enters with X +1/+1 counters".
    /// CR 107.3m is the rule that makes that expressible at all: a
    /// replacement effect on a permanent that refers to X uses the value of
    /// X chosen for **the spell that became that object as it resolved** —
    /// and the same sentence adds that the value of X for the *permanent* is
    /// 0. So the engine reads the announced X off the object it came down
    /// as, and only when it came down off the stack: the same card
    /// reanimated, blinked or put onto the battlefield by an effect was
    /// never announced with an X and arrives with nothing.
    WithCounters {
        /// Which counter.
        kind: crate::effect::CounterKind,
        /// How many, before any replacement multiplies them.
        amount: Amount,
    },
    /// "As [this] enters, exile X [filter] cards from your graveyard. If you
    /// can't, put [this] into its owner's graveyard instead of onto the
    /// battlefield" (Frankenstein's Monster): exiles `X` matching cards from
    /// your graveyard and records `X` as the entry count, or refuses entry to
    /// the owner's graveyard if fewer than `X` matching cards exist.
    ExileFromGraveyardXOrGraveyard(&'static Filter),
    /// "For each card exiled/sacrificed this way, [this] enters with a [choice
    /// of counter] on it" (Frankenstein's Monster): for each count recorded by
    /// an earlier entry modifier, asks the controller to choose one counter
    /// kind from the slice and places it on the entering permanent.
    ChooseCounterPerEntryCount(&'static [crate::effect::CounterKind]),
    /// "As [this] enters, pay any amount of life" up to the evaluated cap
    /// (Nameless Race): asks the controller for `0..=cap` life, pays it, and
    /// records the paid amount as the permanent's chosen number for
    /// `PtCount::ChosenNumber`.
    PayLifeUpTo(Amount),
    /// "If this creature was kicked [with its [cost] kicker], it enters with
    /// [N] +1/+1 counters on it and with [abilities]" (CR 614.1c, CR 611.2e,
    /// CR 702.33e, CR 702.33f — the Volver cycle).
    ///
    /// When `index` is `None`, applies whenever the spell was kicked at all;
    /// when `Some(i)`, applies when `face.additional_costs[i]` was paid.
    /// Counters go through counter replacements (CR 614.16); `modifiers`
    /// register indefinite Layer 6 continuous effects on this incarnation
    /// (not copiable per CR 707.2, dropped on zone change per CR 400.7).
    IfKicked {
        /// Index into `FaceDef::additional_costs`, or `None` for any kick.
        index: Option<u8>,
        /// Number of +1/+1 counters placed as this permanent enters.
        counters: u8,
        /// Continuous-effect modifiers granted indefinitely to this incarnation.
        modifiers: &'static [Modifier],
    },
    /// "Amplify N" (CR 702.38a, CR 702.38b, CR 614.1c, CR 614.12, CR 614.12a):
    /// as this object enters the battlefield, reveal any number of cards from
    /// your hand that share a creature type with it (excluding this card and
    /// any cards entering simultaneously). This permanent enters with `N`
    /// +1/+1 counters on it for each card revealed this way (subject to counter
    /// replacements, CR 702.38b). Repeat the entry for multiple amplify
    /// instances so each prompts and applies separately (CR 702.38b).
    Amplify(u8),
    /// "This permanent enters with [count] [kind] counters on it if [condition]"
    /// (CR 614.1c, CR 614.12): evaluates `condition` as the permanent enters;
    /// when it holds, places `count` counters of `kind` through counter
    /// replacements (CR 614.16), using the spell's announced `X` when entering
    /// from the stack (CR 107.3m). Appended to preserve replay identities.
    WithCountersIf {
        /// Kind of counter placed when `condition` holds.
        kind: crate::effect::CounterKind,
        /// Number of counters before replacement multipliers.
        count: Amount,
        /// Condition tested as the permanent enters.
        condition: crate::Condition,
    },
    /// "Bloodthirst N" / "Bloodthirst X" (CR 702.54a–c, CR 614.1c, CR 614.16):
    /// if an opponent was dealt damage this turn, this permanent enters with
    /// `amount` (`Amount::Fixed(n)` or `Amount::DamageDealtToOpponentsThisTurn`)
    /// +1/+1 counters on it. Repeat for multiple instances so each applies
    /// separately (CR 702.54c). Appended to preserve replay identities.
    Bloodthirst(Amount),
    /// "Devour N" / "Devour [quality] N" (CR 702.82a–c, CR 614.1c, CR 614.12):
    /// as this object enters the battlefield, you may sacrifice any number of
    /// other permanents you control matching `filter`. When `factor` is
    /// nonzero, this permanent enters with `factor * count` +1/+1 counters on
    /// it; when `factor == 0` (*Thromok the Insatiable*: "Devour X, where X is
    /// the number of creatures devoured this way"), it enters with
    /// `count * count` +1/+1 counters on it (subject to counter replacements
    /// per CR 614.16), and records `count` for [`Amount::EntrySacrifices`] and
    /// [`PtCount::EntrySacrifices`]. Appended to preserve replay identities.
    Devour {
        /// Filter on controlled permanents eligible to be devoured.
        filter: &'static Filter,
        /// +1/+1 counters per devoured permanent (`0` means `count * count`).
        factor: u8,
    },
    /// "This creature enters suspected" (CR 701.60a, CR 614.1c): gives the
    /// entering permanent the suspected designation as it enters the
    /// battlefield. Appended to preserve replay identities.
    Suspected,
    /// "Sunburst" (CR 702.44a–d, CR 614.1c, CR 614.16): if this object is
    /// entering from the stack as a resolving spell and one or more colored
    /// mana was spent to cast it, it enters with a +1/+1 counter on it for each
    /// color of mana spent to cast it if entering as a creature (ignoring Layer
    /// 4 type-changing effects), or a charge counter on it for each color of
    /// mana spent to cast it otherwise. Repeat for multiple instances
    /// (CR 702.44d). Appended to preserve replay identities.
    Sunburst,
    /// "Tribute N" (CR 702.104a–b, CR 614.1c, CR 614.16): as this creature
    /// enters the battlefield, choose an opponent; that player may have this
    /// creature enter with `N` additional +1/+1 counters on it. When they do,
    /// records `Rider::TributePaid` on the permanent so
    /// [`crate::Condition::TributeWasNotPaid`] evaluates `false`; when they
    /// decline (or no opponent exists), [`crate::Condition::TributeWasNotPaid`]
    /// evaluates `true`. Appended to preserve replay identities.
    Tribute(u16),
    /// "As this enters, choose a player" (`CR 614.12a`: *True-Name Nemesis*,
    /// *Saskia the Unyielding*, *Stuffy Doll*, *Sewer Nemesis*, *Sawhorn Nemesis*).
    /// Stores the chosen seat on the permanent where [`crate::PlayerRel::ChosenBySource`]
    /// reads it. Appended to preserve replay identities.
    ChooseAnyPlayer,
    /// "As this enters, look at an opponent's hand" (`CR 614.12a`: *Anointed
    /// Peacekeeper*, *Sorcerous Spyglass*). Prompts the controller to choose an
    /// opponent (when more than one exists) and privately inspects that player's
    /// hand before subsequent entry choices such as [`Self::ChooseCardName`].
    /// Appended to preserve replay identities.
    LookAtOpponentHand,
    /// "If it's neither day nor night, it becomes day as this permanent enters"
    /// (`CR 726.2`, `CR 614.12`: *Brimstone Vandal*, *The Celestus*, *Vadrik,
    /// Astral Archmage*). Appended to preserve replay identities.
    BecomeDayIfNeither,
    /// "As this enters, choose [mode0] or [mode1]..." (`CR 614.12`: Khans/Dragons
    /// Sieges, *Mirrodin Besieged*). Appended to preserve replay identities.
    ChooseMode(&'static [&'static str]),
    /// "As this enters, each player chooses [mode0] or [mode1]..." (`CR 614.12`:
    /// *Archangel of Strife*). Appended to preserve replay identities.
    EachPlayerChooseMode(&'static [&'static str]),
    /// "This permanent enters under the control of an opponent of your choice"
    /// (`CR 614.1c`, `CR 614.12`: *Xantcha, Sleeper Agent*, *Captive Audience*,
    /// *Pendant of Prosperity*). Appended to preserve replay identities.
    EntersUnderChosenOpponentControl,
    /// "As this enters, turn all [filter] permanents face down" (`CR 614.1c`,
    /// `CR 708.2`: *Ixidron*). Applied as the permanent enters before SBAs
    /// check `*/*` characteristic-defining P/T. Appended to preserve replay identities.
    TurnMatchingFaceDown(&'static Filter),
    /// "As this enters, choose a number between `min` and `max` at random"
    /// (`CR 614.12`; *Haktos the Unscarred*). Appended to preserve replay
    /// identities.
    ChooseNumberAtRandom {
        /// Lowest permitted choice, inclusive.
        min: u8,
        /// Highest permitted choice, inclusive.
        max: u8,
    },
    /// "As this enters, secretly choose a number between `min` and `max`"
    /// (`CR 614.12`; *Ominous Lockbox*). Stored on the permanent and hidden from
    /// other players' views until revealed. Appended to preserve replay
    /// identities.
    SecretlyChooseNumber {
        /// Lowest permitted choice, inclusive.
        min: u8,
        /// Highest permitted choice, inclusive.
        max: u8,
    },
    /// "As this enters, secretly choose an opponent" (`CR 614.12`; *Guardian
    /// Archon*, *Emissary of Grudges*, *Stalking Leonin*). Stored on the
    /// permanent and hidden from other players' views until revealed (e.g. via
    /// [`CostPart::RevealChosenPlayer`]). Appended to preserve replay identities.
    SecretlyChooseOpponent,
    /// "As this enters, choose two players" (`CR 614.12`; *Bitter Feud*, *Sower
    /// of Discord*). Stores two distinct players accessible via
    /// [`PlayerRel::ChosenBySource`] and [`PlayerRel::SecondChosenBySource`].
    /// Appended to preserve replay identities.
    ChooseTwoPlayers,
    /// "As this enters, an opponent chooses a creature type" (`CR 614.12`;
    /// *Callous Oppressor*). Prompts the controller to choose an opponent when
    /// multiple exist, then prompts that opponent to choose a creature subtype.
    /// Appended to preserve replay identities.
    OpponentChoosesCreatureType,
    /// "As this enters, note the most prevalent creature type in an opponent's
    /// library" (`CR 614.12`; *Favored Enemy*). Prompts the controller to choose
    /// an opponent when multiple exist, then records the most prevalent creature
    /// subtype in that opponent's library (prompting on ties) as the
    /// permanent's chosen subtype. Appended to preserve replay identities.
    NoteMostPrevalentCreatureTypeInOpponentLibrary,
    /// "As this permanent enters, roll `count` `sides`-sided dice. It enters
    /// with a number of `kind` counters on it equal to the total of those
    /// results" (`CR 614.1c`, `CR 614.12`, `CR 614.16`, `CR 706.7`; *Neverwinter
    /// Hydra*, *Hydradoodle*, *Jumbo Imp*, *Hammer Jammer*, *Temp of the Damned*,
    /// *Dungeon Master*). Appended to preserve replay identities.
    WithDiceRollCounters {
        /// Counter kind placed on the entering permanent.
        kind: crate::effect::CounterKind,
        /// Number of dice rolled before CR 706.6 replacement modifiers.
        count: Amount,
        /// Number of faces on each die (`4`, `6`, `20`, etc.).
        sides: u8,
    },
    // --- d2-2 (23.12.2026): appended, the discriminants above are hashed.
    /// "As this enters, [reveal, return, sacrifice, exile] cards", with what the
    /// permanent gets for them: one choice made before it enters
    /// (CR 614.12a).
    Cards(&'static EntryCards),
    /// "As this enters, mill three cards for each time it was kicked": its
    /// controller mills that many before it enters (CR 701.17a). The amount
    /// reads the spell the permanent was.
    Mill(Amount),
    /// "As this enters, discard your hand."
    DiscardHand,
    /// The second half of "as this enters, choose two colors", listed right
    /// after [`Self::ChooseColor`]: one of the other four, read by
    /// [`Trait::OfSourceSecondColor`].
    ChooseSecondColor,
    /// "As this Equipment enters, choose a [creature] it could be attached to.
    /// If you do, it enters attached to it": one of the matching permanents,
    /// if there is one (CR 301.5c).
    AttachedTo(&'static Filter),
}

impl EnterModifier {
    /// Modular N's static entry replacement (CR 702.43a): "This permanent
    /// enters with N +1/+1 counters on it" (subject to counter replacements
    /// per CR 614.16). Pair with [`KeywordSet::MODULAR`] on the face/card for
    /// modular's death trigger.
    #[must_use]
    pub const fn modular(n: u32) -> Self {
        Self::WithCounters {
            kind: crate::effect::CounterKind::P1P1,
            amount: crate::effect::Amount::Fixed(n),
        }
    }

    /// Standard `Devour N` (`filter: &Filter::CREATURE`, `factor: n`; `0` for
    /// Thromok's `Devour X`, CR 702.82a).
    #[must_use]
    pub const fn devour(n: u8) -> Self {
        Self::Devour {
            filter: &Filter::CREATURE,
            factor: n,
        }
    }

    /// Ravenous's static entry replacement (CR 702.156a): "This permanent
    /// enters with X +1/+1 counters on it." Pair with
    /// [`AbilityDef::ravenous_draw`] and [`KeywordSet::RAVENOUS`].
    #[must_use]
    pub const fn ravenous() -> Self {
        Self::WithCounters {
            kind: crate::effect::CounterKind::P1P1,
            amount: crate::effect::Amount::X,
        }
    }

    /// Graft N's static entry replacement (CR 702.58a): "This permanent enters
    /// with N +1/+1 counters on it." Pair with [`AbilityDef::graft_trigger`]
    /// and [`KeywordSet::GRAFT`].
    #[must_use]
    pub const fn graft(n: u32) -> Self {
        Self::WithCounters {
            kind: crate::effect::CounterKind::P1P1,
            amount: crate::effect::Amount::Fixed(n),
        }
    }

    /// `Tribute N` (CR 702.104a).
    #[must_use]
    pub const fn tribute(n: u16) -> Self {
        Self::Tribute(n)
    }
}

/// Simple keyword abilities as a bitset.
///
/// Parameterized keywords (equip {2}, crew N, kicker, ward {2}, …) are NOT
/// bits — their costs remain typed data. Presence markers may mirror those
/// definitions when another rule asks whether an object has that ability.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct KeywordSet(u128);

macro_rules! keywords {
    ($($name:ident = $bit:expr, $doc:literal;)*) => {
        impl KeywordSet {
            $(#[doc = $doc] pub const $name: Self = Self(1 << $bit);)*
        }
    };
}

keywords! {
    FLYING = 0, "Flying.";
    FIRST_STRIKE = 1, "First strike.";
    DOUBLE_STRIKE = 2, "Double strike.";
    DEATHTOUCH = 3, "Deathtouch.";
    HASTE = 4, "Haste.";
    HEXPROOF = 5, "Hexproof.";
    INDESTRUCTIBLE = 6, "Indestructible.";
    LIFELINK = 7, "Lifelink.";
    MENACE = 8, "Menace.";
    REACH = 9, "Reach.";
    TRAMPLE = 10, "Trample.";
    VIGILANCE = 11, "Vigilance.";
    DEFENDER = 12, "Defender.";
    FLASH = 13, "Flash.";
    SHROUD = 14, "Shroud.";
    FEAR = 15, "Fear.";
    INTIMIDATE = 16, "Intimidate.";
    SHADOW = 17, "Shadow.";
    HORSEMANSHIP = 18, "Horsemanship.";
    INFECT = 19, "Infect.";
    WITHER = 20, "Wither.";
    PERSIST = 21, "Persist.";
    UNDYING = 22, "Undying.";
    PROWESS = 23, "Prowess.";
    SKULK = 24, "Skulk.";
    FLANKING = 25, "Flanking.";
    CHANGELING = 26, "Changeling (every creature type).";
    PARTNER = 27, "Partner (generic).";
    UNBLOCKABLE = 28, "Can't be blocked.";
    UNCOUNTERABLE = 29, "Can't be countered.";
    REBOUND = 30, "Rebound.";
    PROTECTION_BLACK = 31, "Protection from black.";
    DAYBOUND = 32, "Daybound (front faces only, CR 702.145b).";
    NIGHTBOUND = 33, "Nightbound (back faces only, CR 702.145e).";
    // Not a printed keyword, and a bit for the reason `UNBLOCKABLE`
    // is one: it is text-independent, and a face that prints it and a
    // spell that grants it for a turn are then read by the same rule.
    // It is the mirror of `UNBLOCKABLE` and not its twin — CR 509.1b
    // checks a restriction on the creature that would block and an
    // evasion ability on the creature being blocked, and neither
    // sentence implies the other.
    CANT_BLOCK = 34, "Can't block.";
    STORIED = 35, "Storied (CR 702.195).";
    SPLIT_SECOND = 36, "Split second (CR 702.61).";
    ASCEND = 37, "Ascend (CR 702.131).";
    // Not a printed keyword: the mirror of `CANT_BLOCK`, for the same
    // reason. A static that grants it while a condition holds is
    // "can't attack unless …" (Wayward Swordtooth).
    CANT_ATTACK = 38, "Can't attack.";
    // Landwalk (CR 702.14) is a family and not one keyword, and the header's
    // rule is why five of its members are bits anyway: "islandwalk" names a
    // basic land type, the five basic types are a closed set (CR 205.3i),
    // and a word naming a fixed land type carries no data a bit cannot. The
    // rest of the family ("nonbasic landwalk", "legendary landwalk") names
    // a type *filter* and is not among them.
    PLAINSWALK = 39, "Plainswalk (CR 702.14c).";
    ISLANDWALK = 40, "Islandwalk (CR 702.14c).";
    SWAMPWALK = 41, "Swampwalk (CR 702.14c).";
    MOUNTAINWALK = 42, "Mountainwalk (CR 702.14c).";
    FORESTWALK = 43, "Forestwalk (CR 702.14c).";
    // Banding and not "bands with other": the second names a quality and
    // is a family, which a bit cannot carry.
    BANDING = 44, "Banding (CR 702.22).";
    DEVOID = 45, "Devoid (colorless in every zone, CR 702.114a).";
    PHASING = 46, "Phasing (CR 702.26).";
    RANGELING = 47, "Rangeling (every land type in every zone).";
    // A text-independent CDA, like the existing UNBLOCKABLE rule marker.
    ALL_NONBASIC_LAND_TYPES = 48, "Every nonbasic land type in every zone.";
    STORM = 49, "Storm (CR 702.40).";
    MAYHEM = 51, "Costless permission to play this land after discarding it this turn.";
    FREERUNNING = 50, "Has freerunning; its cost remains on `FaceDef` (CR 702.173a).";
    PROVOKE = 52, "Provoke (CR 702.39).";
    READ_AHEAD = 53, "Read ahead (CR 702.155).";
    BATTLE_CRY = 54, "Battle cry (CR 702.91).";
    DETHRONE = 55, "Dethrone (CR 702.105).";
    MELEE = 56, "Melee (CR 702.121).";
    MENTOR = 57, "Mentor (CR 702.134).";
    TRAINING = 58, "Training (CR 702.149).";
    MYRIAD = 59, "Myriad (CR 702.116).";
    EXTORT = 60, "Extort (CR 702.101).";
    ENLIST = 61, "Enlist (CR 702.154).";
    MODULAR = 62, "Modular (CR 702.43).";
    SOULBOND = 63, "Soulbond (CR 702.95).";
    INGEST = 64, "Ingest (CR 702.115).";
    RENOWN = 66, "Renown (CR 702.112).";
    EXPLOIT = 76, "Exploit (CR 702.110).";
    EVOLVE = 77, "Evolve (CR 702.100).";
    BLOODTHIRST = 78, "Bloodthirst (CR 702.54).";
    WARP = 81, "Warp (CR 702.185).";
    DEVOUR = 82, "Devour (CR 702.82).";
    SPREE = 83, "Spree (CR 702.172).";
    RETRACE = 86, "Retrace (CR 702.81).";
    RIOT = 87, "Riot (CR 702.136).";
    UNLEASH = 88, "Unleash (CR 702.98).";
    UMBRA_ARMOR = 91, "Umbra armor (CR 702.89).";
    MOBILIZE = 92, "Mobilize (CR 702.181).";
    TRANSMUTE = 96, "Transmute (CR 702.53).";
    SCAVENGE = 97, "Scavenge (CR 702.97).";
    FIREBENDING = 101, "Firebending (CR 702.189).";
    SNEAK = 107, "Sneak (CR 702.190).";
    SUNBURST = 108, "Sunburst (CR 702.44).";
    RAVENOUS = 109, "Ravenous (CR 702.156).";
    GRAFT = 110, "Graft (CR 702.58).";
    OUTLAST = 111, "Outlast (CR 702.107).";
    AFTERLIFE = 112, "Afterlife (CR 702.135).";
    AFFLICT = 113, "Afflict (CR 702.130).";
    REINFORCE = 114, "Reinforce (CR 702.77).";
    SPLICE = 116, "Splice (CR 702.47).";
    AWAKEN = 117, "Awaken (CR 702.113).";
    CONSPIRE = 118, "Conspire (CR 702.78).";
    CIPHER = 119, "Cipher (CR 702.99).";
    CHAMPION = 120, "Champion (CR 702.72).";
    TRIBUTE = 121, "Tribute (CR 702.104).";
    CONVOKE = 122, "Convoke (CR 702.51).";
    IMPROVISE = 123, "Improvise (CR 702.126).";
    DELVE = 124, "Delve (CR 702.66).";
    DEMONSTRATE = 125, "Demonstrate (CR 702.148).";
    ASSIST = 126, "Assist (CR 702.132).";
    DECAYED = 127, "Decayed (CR 702.147).";
}

impl KeywordSet {
    /// No keywords.
    pub const EMPTY: Self = Self(0);

    /// Raw bits.
    #[must_use]
    pub const fn bits(self) -> u128 {
        self.0
    }

    /// Whether the keyword is present.
    #[inline]
    #[must_use]
    pub const fn contains(self, k: Self) -> bool {
        self.0 & k.0 != 0
    }

    /// Union.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Difference (keyword removal).
    #[must_use]
    pub const fn difference(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    /// Whether no keywords are set.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The English words these keywords are printed with, in
    /// [`PRINTED_KEYWORDS`] order: a keyword as a card's keyword line spells
    /// it ("Flying", "First strike"), a rule with no keyword as the sentence
    /// a token card prints ("This creature can't block.", ending in a full
    /// stop). A bit with no printed form (Rangeling, Mayhem, …) says nothing.
    pub fn printed_words(self) -> impl Iterator<Item = &'static str> {
        PRINTED_KEYWORDS
            .iter()
            .filter(move |(k, _)| self.contains(*k))
            .map(|(_, word)| *word)
    }

    /// The keyword a printed word names, ignoring case and a closing full
    /// stop: the reverse of [`Self::printed_words`]. A token card's "This
    /// token can't block." reads as the creature's sentence it is.
    #[must_use]
    pub fn from_printed(word: &str) -> Option<Self> {
        let word = word.trim();
        let bare = |w: &str| {
            w.trim_end_matches('.')
                .to_ascii_lowercase()
                .replace("this token", "this creature")
        };
        let wanted = bare(word);
        PRINTED_KEYWORDS
            .iter()
            .find(|(_, printed)| bare(printed) == wanted)
            .map(|(k, _)| *k)
    }
}

/// Every keyword bit that has a printed English form, and that form.
///
/// Entries ending in a full stop are sentences a printed card spells out
/// (CR 509.1b's restrictions and evasion have no keyword); the rest are
/// keywords, which a keyword line joins with commas.
pub const PRINTED_KEYWORDS: &[(KeywordSet, &str)] = &[
    (KeywordSet::FLYING, "Flying"),
    (KeywordSet::FIRST_STRIKE, "First strike"),
    (KeywordSet::DOUBLE_STRIKE, "Double strike"),
    // Before lifelink, as printed cards list them ("Flying, first strike,
    // vigilance, lifelink").
    (KeywordSet::VIGILANCE, "Vigilance"),
    (KeywordSet::DEATHTOUCH, "Deathtouch"),
    (KeywordSet::DEFENDER, "Defender"),
    (KeywordSet::FLASH, "Flash"),
    (KeywordSet::HASTE, "Haste"),
    (KeywordSet::HEXPROOF, "Hexproof"),
    (KeywordSet::INDESTRUCTIBLE, "Indestructible"),
    (KeywordSet::LIFELINK, "Lifelink"),
    (KeywordSet::MENACE, "Menace"),
    (KeywordSet::REACH, "Reach"),
    (KeywordSet::TRAMPLE, "Trample"),
    (KeywordSet::SHROUD, "Shroud"),
    (KeywordSet::FEAR, "Fear"),
    (KeywordSet::INTIMIDATE, "Intimidate"),
    (KeywordSet::SHADOW, "Shadow"),
    (KeywordSet::HORSEMANSHIP, "Horsemanship"),
    (KeywordSet::INFECT, "Infect"),
    (KeywordSet::WITHER, "Wither"),
    (KeywordSet::PERSIST, "Persist"),
    (KeywordSet::UNDYING, "Undying"),
    (KeywordSet::PROWESS, "Prowess"),
    (KeywordSet::SKULK, "Skulk"),
    (KeywordSet::FLANKING, "Flanking"),
    (KeywordSet::CHANGELING, "Changeling"),
    (KeywordSet::REBOUND, "Rebound"),
    (KeywordSet::PROTECTION_BLACK, "Protection from black"),
    (KeywordSet::DAYBOUND, "Daybound"),
    (KeywordSet::NIGHTBOUND, "Nightbound"),
    (KeywordSet::SPLIT_SECOND, "Split second"),
    (KeywordSet::ASCEND, "Ascend"),
    (KeywordSet::PLAINSWALK, "Plainswalk"),
    (KeywordSet::ISLANDWALK, "Islandwalk"),
    (KeywordSet::SWAMPWALK, "Swampwalk"),
    (KeywordSet::MOUNTAINWALK, "Mountainwalk"),
    (KeywordSet::FORESTWALK, "Forestwalk"),
    (KeywordSet::BANDING, "Banding"),
    (KeywordSet::DEVOID, "Devoid"),
    (KeywordSet::PHASING, "Phasing"),
    (KeywordSet::STORM, "Storm"),
    (KeywordSet::PROVOKE, "Provoke"),
    (KeywordSet::READ_AHEAD, "Read ahead"),
    (KeywordSet::BATTLE_CRY, "Battle cry"),
    (KeywordSet::DETHRONE, "Dethrone"),
    (KeywordSet::MELEE, "Melee"),
    (KeywordSet::MENTOR, "Mentor"),
    (KeywordSet::TRAINING, "Training"),
    (KeywordSet::MYRIAD, "Myriad"),
    (KeywordSet::EXTORT, "Extort"),
    (KeywordSet::ENLIST, "Enlist"),
    (KeywordSet::MODULAR, "Modular"),
    (KeywordSet::SOULBOND, "Soulbond"),
    (KeywordSet::INGEST, "Ingest"),
    (KeywordSet::RENOWN, "Renown"),
    (KeywordSet::EXPLOIT, "Exploit"),
    (KeywordSet::EVOLVE, "Evolve"),
    (KeywordSet::BLOODTHIRST, "Bloodthirst"),
    (KeywordSet::WARP, "Warp"),
    (KeywordSet::DEVOUR, "Devour"),
    (KeywordSet::SPREE, "Spree"),
    (KeywordSet::RETRACE, "Retrace"),
    (KeywordSet::RIOT, "Riot"),
    (KeywordSet::UNLEASH, "Unleash"),
    (KeywordSet::UMBRA_ARMOR, "Umbra armor"),
    (KeywordSet::MOBILIZE, "Mobilize"),
    (KeywordSet::TRANSMUTE, "Transmute"),
    (KeywordSet::SCAVENGE, "Scavenge"),
    (KeywordSet::FIREBENDING, "Firebending"),
    (KeywordSet::FREERUNNING, "Freerunning"),
    (KeywordSet::SNEAK, "Sneak"),
    (KeywordSet::SUNBURST, "Sunburst"),
    (KeywordSet::RAVENOUS, "Ravenous"),
    (KeywordSet::GRAFT, "Graft"),
    (KeywordSet::OUTLAST, "Outlast"),
    (KeywordSet::AFTERLIFE, "Afterlife"),
    (KeywordSet::AFFLICT, "Afflict"),
    (KeywordSet::REINFORCE, "Reinforce"),
    (KeywordSet::SPLICE, "Splice"),
    (KeywordSet::AWAKEN, "Awaken"),
    (KeywordSet::CONSPIRE, "Conspire"),
    (KeywordSet::CIPHER, "Cipher"),
    (KeywordSet::CHAMPION, "Champion"),
    (KeywordSet::TRIBUTE, "Tribute"),
    (KeywordSet::CONVOKE, "Convoke"),
    (KeywordSet::IMPROVISE, "Improvise"),
    (KeywordSet::DELVE, "Delve"),
    (KeywordSet::DEMONSTRATE, "Demonstrate"),
    (KeywordSet::ASSIST, "Assist"),
    (KeywordSet::DECAYED, "Decayed"),
    (KeywordSet::UNBLOCKABLE, "This creature can't be blocked."),
    (KeywordSet::CANT_BLOCK, "This creature can't block."),
    (KeywordSet::CANT_ATTACK, "This creature can't attack."),
    (KeywordSet::UNCOUNTERABLE, "This spell can't be countered."),
];

#[cfg(test)]
mod shape_tests;

#[cfg(test)]
mod printed_keyword_tests {
    use super::{KeywordSet, PRINTED_KEYWORDS};

    /// Each printed form names one bit and reads back to it, whatever its
    /// case: a word two keywords shared would make a token's text face and
    /// the picture tool's comparison both say the wrong thing.
    #[test]
    fn every_printed_keyword_reads_back_to_its_own_bit() {
        let mut seen = KeywordSet::EMPTY;
        for (keyword, word) in PRINTED_KEYWORDS {
            assert!(!seen.contains(*keyword), "{word} names a bit twice");
            seen = seen.union(*keyword);
            assert_eq!(KeywordSet::from_printed(word), Some(*keyword), "{word}");
            assert_eq!(
                KeywordSet::from_printed(&word.to_uppercase()),
                Some(*keyword),
                "{word} in capitals"
            );
            assert_eq!(keyword.printed_words().collect::<Vec<_>>(), [*word]);
        }
        assert_eq!(KeywordSet::from_printed("Rangeling"), None);
        assert_eq!(
            KeywordSet::from_printed("This token can't block."),
            Some(KeywordSet::CANT_BLOCK)
        );
        assert_eq!(
            KeywordSet::FLYING
                .union(KeywordSet::VIGILANCE)
                .printed_words()
                .collect::<Vec<_>>(),
            ["Flying", "Vigilance"]
        );
    }
}

/// Commander eligibility, derived from oracle data at codegen time.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CommanderRule {
    /// Cannot be a commander.
    NotEligible,
    /// Eligible as a legendary creature.
    Legendary,
    /// Eligible because the oracle text says so ("can be your commander").
    ExplicitlyAllowed,
}

/// How many copies of a card one deck may hold.
///
/// A format counts copies by its own rule: four, or one where every card
/// stands alone. A card that prints a number of its own is asked first, in
/// every format, because a card's text overrides the rule it contradicts
/// (CR 101.1).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CopyLimit {
    /// The card says nothing, so the format's own number stands.
    Format,
    /// "A deck can have up to seven cards named …": this many.
    UpTo(u8),
    /// "A deck can have any number of cards named …".
    Any,
}

/// Partner-family membership (CR 702.124).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PartnerKind {
    /// No partner ability.
    None,
    /// "Partner" (pairs with any other generic Partner).
    Partner,
    /// "Partner with <name>", carrying the named card's [`CardIndex`].
    ///
    /// The printed sentence names a card by its English name and this does
    /// not, for three reasons. The ledger numbers every card there is, so
    /// `index::TOOTHY_IMAGINARY_FRIEND` resolves whether or not this repo
    /// compiles Toothy — a name would have had to survive the same trip
    /// unchecked. A misspelled name compiles and then pairs with nothing,
    /// in silence, for as long as nobody plays the pair; a misspelled
    /// constant does not compile. And a name reaches the deckbuilder as a
    /// second thing to match: a `PoolCard` already carries `index`, so
    /// "may these two lead together" is one integer compare rather than a
    /// name comparison that would have to pick between the card's whole
    /// name (`Sheoldred // The True Scriptures`, which is what the ledger
    /// stores) and its front face (`Sheoldred`, which is what the pool
    /// stores and what `Partner with` prints).
    PartnerWith(CardIndex),
    /// "Choose a Background".
    ChooseABackground,
    /// "Friends forever".
    FriendsForever,
    /// "Doctor's companion".
    DoctorsCompanion,
    /// "Partner—Survivors" (CR 702.124i: only with another of the same words,
    /// as [`Self::FriendsForever`] is). Appended to preserve definition hashes.
    Survivors,
    /// "Partner—Father & son".
    FatherAndSon,
    /// "Partner—Character select".
    CharacterSelect,
}

/// Implementation coverage of a card (shown in the deckbuilder).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Coverage {
    /// Rules-complete, tested: every printed sentence is said and the card
    /// is played in its own card test.
    Implemented,
    /// Every printed sentence was read in full by codegen (`landgen` or
    /// `scriptgen`), but no card test plays it yet. Playable, and as
    /// complete a claim as [`Coverage::Implemented`]; codegen promotes it to
    /// that once `card_tests/<type>/<dir>/<slug>.rs` exists
    /// (`docs/card-dsl.md` §"Coverage").
    Generated,
    /// Partially implemented; note describes the gap.
    Partial(&'static str),
    /// Stub only.
    Unimplemented,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ability::AbilityDef;

    const FRONT: &[AbilityDef] = &[AbilityDef::Ward { mana: 1 }];
    const BACK: &[AbilityDef] = &[AbilityDef::Ward { mana: 2 }];
    const CARD_LEVEL: &[AbilityDef] = &[AbilityDef::Ward { mana: 3 }];

    const SILENT: &[FaceDef] = &[
        FaceDef {
            name: "Front",
            ..FaceDef::DEFAULT
        },
        FaceDef {
            name: "Back",
            ..FaceDef::DEFAULT
        },
    ];

    /// The single-face convention: a card writes its abilities and keywords
    /// once, at card level, and the front face inherits them. That is what
    /// keeps 2716 card files from repeating themselves, and it only applies
    /// where the face says nothing of its own.
    #[test]
    fn a_front_face_falls_back_to_what_the_card_says() {
        let plain = CardDef {
            faces: &[FaceDef {
                name: "Plain",
                ..FaceDef::DEFAULT
            }],
            abilities: CARD_LEVEL,
            keywords: KeywordSet::FLYING,
            ..CardDef::DEFAULT
        };
        assert_eq!(plain.abilities_for_face(0), CARD_LEVEL);
        assert_eq!(plain.keywords_for_face(0), KeywordSet::FLYING);
        assert_eq!(plain.name(), "Plain");

        let speaks = CardDef {
            faces: &[FaceDef {
                name: "Speaks",
                abilities: FRONT,
                keywords: KeywordSet::TRAMPLE,
                ..FaceDef::DEFAULT
            }],
            abilities: CARD_LEVEL,
            keywords: KeywordSet::FLYING,
            ..CardDef::DEFAULT
        };
        assert_eq!(
            speaks.abilities_for_face(0),
            FRONT,
            "a face that states its own is not given the card's as well"
        );
        assert_eq!(speaks.keywords_for_face(0), KeywordSet::TRAMPLE);
    }

    /// The *absence* of that fallback on a back face is the load-bearing
    /// half. A transforming card's two faces are opposites: daybound on the
    /// front, nightbound on the back (CR 702.145a). A card whose keywords
    /// were one set for both would answer "has daybound" for the night side
    /// too, so CR 702.145g — "no permanents with daybound on the
    /// battlefield" — could never be true, and CR 702.145c would turn over a
    /// permanent that is already turned over.
    #[test]
    fn a_back_face_is_only_what_it_prints() {
        let two = CardDef {
            faces: &[
                FaceDef {
                    name: "Day",
                    abilities: FRONT,
                    keywords: KeywordSet::DAYBOUND,
                    ..FaceDef::DEFAULT
                },
                FaceDef {
                    name: "Night",
                    abilities: BACK,
                    keywords: KeywordSet::NIGHTBOUND,
                    ..FaceDef::DEFAULT
                },
            ],
            abilities: CARD_LEVEL,
            keywords: KeywordSet::FLYING,
            ..CardDef::DEFAULT
        };
        assert_eq!(two.abilities_for_face(1), BACK);
        assert_eq!(two.keywords_for_face(1), KeywordSet::NIGHTBOUND);
        assert_eq!(two.name(), "Day", "a card is named by its front face");

        // A silent back face gets nothing, where a silent front face would
        // be handed the card's own list.
        let silent = CardDef {
            faces: SILENT,
            abilities: CARD_LEVEL,
            keywords: KeywordSet::FLYING,
            ..CardDef::DEFAULT
        };
        assert_eq!(silent.abilities_for_face(0), CARD_LEVEL);
        assert!(
            silent.abilities_for_face(1).is_empty(),
            "the back face inherits nothing, not even from an empty front"
        );
        assert_eq!(silent.keywords_for_face(1), KeywordSet::EMPTY);
    }

    /// A face index past the last face answers as the last face rather than
    /// panicking. Which matters because the *caller* is usually an engine
    /// that has a permanent's face number and a card that may have been
    /// re-read since.
    #[test]
    fn a_face_that_does_not_exist_answers_as_the_last_one() {
        let two = CardDef {
            faces: SILENT,
            abilities: CARD_LEVEL,
            ..CardDef::DEFAULT
        };
        assert_eq!(two.abilities_for_face(9), two.abilities_for_face(1));
        assert_eq!(two.keywords_for_face(9), two.keywords_for_face(1));
    }

    /// `all_keywords` asks about the *card* rather than about a permanent —
    /// "does any rule read this bit" — so it is the union of every face and
    /// the card-level set, and a keyword printed on one side only is still
    /// printed on the card.
    #[test]
    fn every_keyword_the_card_prints_anywhere_is_one_of_its_keywords() {
        let two = CardDef {
            faces: &[
                FaceDef {
                    name: "Day",
                    keywords: KeywordSet::DAYBOUND,
                    ..FaceDef::DEFAULT
                },
                FaceDef {
                    name: "Night",
                    keywords: KeywordSet::NIGHTBOUND,
                    ..FaceDef::DEFAULT
                },
            ],
            keywords: KeywordSet::FLYING,
            ..CardDef::DEFAULT
        };
        let all = two.all_keywords();
        for (kw, side) in [
            (KeywordSet::DAYBOUND, "the front"),
            (KeywordSet::NIGHTBOUND, "the back"),
            (KeywordSet::FLYING, "the card itself"),
        ] {
            assert!(all.contains(kw), "a keyword printed on {side} was lost");
        }
        assert!(
            !two.keywords_for_face(0).contains(KeywordSet::NIGHTBOUND),
            "and asking one face still gets one face"
        );
    }

    /// The neutral card is the pessimistic one, and `is_implemented` is the
    /// field the deckbuilder offers cards by: a stub that claimed to be
    /// playable would be handed to a player.
    #[test]
    fn the_neutral_card_is_not_implemented_and_has_no_name() {
        assert!(!CardDef::DEFAULT.is_implemented());
        assert_eq!(
            CardDef::DEFAULT.name(),
            "<unnamed>",
            "a card with no faces still answers rather than panicking"
        );
        assert_eq!(CardDef::DEFAULT.keywords_for_face(0), KeywordSet::EMPTY);
        assert!(
            CardDef {
                coverage: Coverage::Implemented,
                ..CardDef::DEFAULT
            }
            .is_implemented()
        );
        assert!(
            !CardDef {
                coverage: Coverage::Partial("a mechanic the DSL cannot say"),
                ..CardDef::DEFAULT
            }
            .is_implemented(),
            "partial is not implemented — the deckbuilder reads this"
        );
        let generated = CardDef {
            coverage: Coverage::Generated,
            ..CardDef::DEFAULT
        };
        assert!(generated.is_fully_read() && !generated.is_implemented());
        assert!(!CardDef::DEFAULT.is_fully_read());
    }
}
