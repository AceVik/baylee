//! The constructors cards are written with (`Effect::draw(1)`, …), and the
//! walk over an effect's branches.

use super::{
    Amount, CounterKind, Effect, ExileUntil, Filter, ManaColor, ManaRestriction, ManaSource,
    SpendRider, TargetSpec,
};

impl Effect {
    /// "Draw a card." / "Draw three cards."
    ///
    /// # The verbs, and where they stop
    ///
    /// This and the seven below are the printed sentence as one call. The
    /// precedent is [`Effect::mana`] directly underneath: it has 219 uses in
    /// the pool against **zero** raw `AddMana` literals, so a verb that
    /// reads like the card is adopted without anybody being told to.
    ///
    /// Two rules keep that from becoming a second language.
    ///
    /// **One verb per variant, and only where the variant has one answer to
    /// give.** `Effect::SearchLibrary { filter, finds, optional }` has three
    /// fields and two of them are real choices ("you may", and whether what
    /// is found goes to hand or battlefield), so it stays a literal — a
    /// `search` / `may_search` / `search_to_hand` family is how a vocabulary
    /// turns into a phrasebook. Thirty-four cards write it out and that is
    /// the right number.
    ///
    /// **The name is the word this pool already says**, which is usually the
    /// printed one. "Draw", "scry", "destroy", "exile" are all oracle text.
    /// "Blink" is what the engine had already named a thing oracle spells
    /// out in a clause ("exile it, then return it to the battlefield"), and
    /// it is two verbs, [`Effect::blink_to_owner`] and
    /// [`Effect::blink_to_you`], because the clause ends in one of two
    /// controllers and the card names which. [`Effect::bounce`] is the same
    /// shape from the other direction: the printing says "return … to its
    /// owner's hand" and the variant says `ReturnToHand`, but the table says
    /// bounce, and so did this repository before there was a verb —
    /// Cyclonic Rift's own comment calls both of its modes a bounce and
    /// Aether Channeler's effect list is named `BOUNCE_EFFECTS`. That is the
    /// owner's decision and it is paid for: `bounce` is a word no
    /// `//! Oracle:` header carries, so a grep from the printed sentence to
    /// the code stops here and at `blink_*`.
    ///
    /// It buys nothing where the variant is not one answer.
    /// [`Effect::ReturnAllToHand`] is the overloaded half of the same card
    /// and takes a filter *and* an `opponents_only` flag, so it stays a
    /// literal under the rule above — one use, two real choices.
    ///
    /// A fixed count is the argument, because 83 of the pool's 84 draws are
    /// fixed; the one that is not (and anything with `{X}`) writes the
    /// literal, exactly as [`Effect::mana_dynamic`] sits beside
    /// [`Effect::mana`].
    #[must_use]
    pub const fn draw(cards: u32) -> Self {
        Self::DrawCards {
            amount: Amount::Fixed(cards),
        }
    }

    /// "Scry 2."
    #[must_use]
    pub const fn scry(cards: u32) -> Self {
        Self::Scry {
            amount: Amount::Fixed(cards),
        }
    }

    /// "Surveil 1."
    #[must_use]
    pub const fn surveil(cards: u32) -> Self {
        Self::Surveil {
            amount: Amount::Fixed(cards),
        }
    }

    /// "Incubate N." (CR 701.53a)
    #[must_use]
    pub const fn incubate(count: u32) -> Self {
        Self::Incubate {
            who: super::PlayerRel::You,
            count: Amount::Fixed(count),
        }
    }

    /// Mobilize N's resolution effect (CR 702.181a).
    #[must_use]
    pub const fn mobilize(count: u32) -> Self {
        Self::Mobilize(Amount::Fixed(count))
    }

    /// Endure N's resolution effect (CR 701.63a–b).
    #[must_use]
    pub const fn endure(count: u32) -> Self {
        Self::Endure(Amount::Fixed(count))
    }

    /// "Detain [that permanent / target …]." (CR 701.35a)
    #[must_use]
    pub const fn detain(target: TargetSpec) -> Self {
        Self::Detain { target }
    }

    /// "Detain target [filter]." (CR 701.35a)
    #[must_use]
    pub const fn detain_target(filter: &'static Filter) -> Self {
        Self::Detain {
            target: TargetSpec::Object(filter),
        }
    }

    /// "You gain 3 life."
    #[must_use]
    pub const fn gain_life(life: u32) -> Self {
        Self::GainLife {
            amount: Amount::Fixed(life),
        }
    }

    /// "Return target … from your graveyard to the battlefield", the
    /// ordinary reanimation sentence: under **your** control and with
    /// nothing on it.
    #[must_use]
    pub const fn reanimate(target: TargetSpec) -> Self {
        Self::GraveyardToBattlefield {
            target,
            owner_control: false,
            counters: None,
        }
    }

    /// "…return it to the battlefield under its owner's control with a
    /// `n` `kind` counter on it" — the sentence undying and persist are
    /// (CR 702.93a, CR 702.79a).
    #[must_use]
    pub const fn return_to_owner_with(target: TargetSpec, kind: CounterKind, n: u16) -> Self {
        Self::GraveyardToBattlefield {
            target,
            owner_control: true,
            counters: Some((kind, n)),
        }
    }

    /// "Destroy target …"
    #[must_use]
    pub const fn destroy(target: TargetSpec) -> Self {
        Self::Destroy {
            target,
            no_regen: false,
        }
    }

    /// "Destroy target … It can't be regenerated." (CR 701.19c)
    #[must_use]
    pub const fn destroy_no_regen(target: TargetSpec) -> Self {
        Self::Destroy {
            target,
            no_regen: true,
        }
    }

    /// "Regenerate target …" / "Regenerate this creature."
    #[must_use]
    pub const fn regenerate(target: TargetSpec) -> Self {
        Self::Regenerate { target }
    }

    /// "~ deals N damage to each …" (Surtland Frostpyre, Dragonback Assault).
    /// A counted or `{X}` amount is the literal [`Self::DealDamageEach`].
    #[must_use]
    pub const fn damage_each(amount: u32, filter: &'static Filter) -> Self {
        Self::DealDamageEach {
            amount: Amount::Fixed(amount),
            filter,
        }
    }

    /// "Destroy all …" — a wrath the survivors may regenerate from.
    #[must_use]
    pub const fn destroy_all(filter: &'static Filter) -> Self {
        Self::DestroyAll {
            filter,
            no_regen: false,
        }
    }

    /// "Destroy all … They can't be regenerated." (CR 701.19c)
    #[must_use]
    pub const fn destroy_all_no_regen(filter: &'static Filter) -> Self {
        Self::DestroyAll {
            filter,
            no_regen: true,
        }
    }

    /// "Exile target …"
    #[must_use]
    pub const fn exile(target: TargetSpec) -> Self {
        Self::Exile { target }
    }

    /// Exile each target and let another ability of the same object read
    /// the cards "exiled with" it (CR 607.2a), with no
    /// end of its own (Skyclave Apparition, Safe Haven).
    #[must_use]
    pub const fn exile_linked(target: TargetSpec) -> Self {
        Self::ExileLinked {
            target,
            until: None,
        }
    }

    /// "Exile target … until …" (CR 610.3): Werefox Bodyguard's "until this
    /// creature leaves the battlefield", Palace Jailer's "until an opponent
    /// becomes the monarch".
    #[must_use]
    pub const fn exile_until(target: TargetSpec, until: ExileUntil) -> Self {
        Self::ExileLinked {
            target,
            until: Some(until),
        }
    }

    /// "Exile target …, then return it to the battlefield under its owner's
    /// control" (Ephemerate).
    #[must_use]
    pub const fn blink_to_owner(target: TargetSpec) -> Self {
        Self::Blink {
            target,
            owner_control: true,
        }
    }

    /// "Exile target …, then return that card to the battlefield under your
    /// control" (Restoration Angel): the new object enters under the control
    /// of whoever controls the resolving spell or ability (CR 110.2a), and
    /// its owner stays who it was.
    #[must_use]
    pub const fn blink_to_you(target: TargetSpec) -> Self {
        Self::Blink {
            target,
            owner_control: false,
        }
    }

    /// "Return target … to its owner's hand."
    #[must_use]
    pub const fn bounce(target: TargetSpec) -> Self {
        Self::ReturnToHand { target }
    }

    /// A continuous effect this resolution creates, on the layer its
    /// modifier belongs to (CR 613.1).
    ///
    /// The layer is derived by [`crate::Modifier::layer`], for the reason
    /// [`crate::static_ability!`] gives: it is a function of the modifier
    /// and never a decision the card makes. Seventy-nine effects in the pool
    /// restated it, which is seventy-nine chances to write the wrong one —
    /// and `baylee_cards::lints` sweeps every last one of them.
    ///
    /// `filter` is `&Filter::This` for "the target", which is how a
    /// continuous effect says it; a filter naming a *kind* of object here is
    /// the Karn bug, and there is a lint for that too.
    #[must_use]
    pub const fn continuous(
        filter: &'static Filter,
        modifier: crate::static_ability::Modifier,
        duration: crate::static_ability::Duration,
    ) -> Self {
        Self::CreateContinuousEffect {
            layer: modifier.layer(),
            filter,
            modifier,
            duration,
        }
    }

    /// `Add {G}` / `Add {C}{C}` — a fixed amount of one named color.
    ///
    /// The unified [`Effect::AddMana`] answers three questions at once, and
    /// spelling all three out for the commonest line on a card would be a
    /// step backwards from the variant it replaced. These constructors are
    /// what card files use.
    #[must_use]
    pub const fn mana(color: ManaColor, amount: u32) -> Self {
        Self::AddMana {
            source: ManaSource::Fixed(color),
            amount: Amount::Fixed(amount),
            distribution: crate::ManaDistribution::OneColor,
            restriction: None,
        }
    }

    /// One mana from the source's current basic land types (CR 305.6).
    #[must_use]
    pub const fn intrinsic_mana() -> Self {
        Self::AddMana {
            source: ManaSource::IntrinsicBasicLandTypes,
            amount: Amount::Fixed(1),
            distribution: crate::ManaDistribution::OneColor,
            restriction: None,
        }
    }

    /// `Add {G} or {U}.` — one mana, colour chosen on resolution.
    #[must_use]
    pub const fn mana_choice(colors: &'static [ManaColor]) -> Self {
        Self::AddMana {
            source: ManaSource::Choice(colors),
            amount: Amount::Fixed(1),
            distribution: crate::ManaDistribution::OneColor,
            restriction: None,
        }
    }

    /// `Add one mana of any color.`
    #[must_use]
    pub const fn mana_of_any_color() -> Self {
        Self::mana_choice(crate::ALL_MANA_COLORS)
    }

    /// `Add one mana of the chosen color.` — the colour named as this
    /// permanent entered, through `EnterModifier::ChooseColor`.
    #[must_use]
    pub const fn mana_chosen() -> Self {
        Self::AddMana {
            source: ManaSource::Chosen,
            amount: Amount::Fixed(1),
            distribution: crate::ManaDistribution::OneColor,
            restriction: None,
        }
    }

    /// `Add {W} or one mana of the chosen color.`
    #[must_use]
    pub const fn mana_chosen_or(colors: &'static [ManaColor]) -> Self {
        Self::AddMana {
            source: ManaSource::ChosenOr(colors),
            amount: Amount::Fixed(1),
            distribution: crate::ManaDistribution::OneColor,
            restriction: None,
        }
    }

    /// `Add one mana of any color in your commander's color identity.`
    #[must_use]
    pub const fn mana_commander_identity() -> Self {
        Self::AddMana {
            source: ManaSource::CommanderIdentity,
            amount: Amount::Fixed(1),
            distribution: crate::ManaDistribution::OneColor,
            restriction: None,
        }
    }

    /// `Add {G} for each Ally you control` — one color, counted amount.
    #[must_use]
    pub const fn mana_dynamic(color: ManaColor, amount: Amount) -> Self {
        Self::AddMana {
            source: ManaSource::Fixed(color),
            amount,
            distribution: crate::ManaDistribution::OneColor,
            restriction: None,
        }
    }

    /// `Add X mana of any one color, where X is …` — one pick, counted
    /// amount.
    ///
    /// The fourth corner of the two questions the others answer between them,
    /// and it was the missing one: [`Self::mana_choice`] is a pick of one
    /// mana, [`Self::mana_dynamic`] is a counted amount of a named colour,
    /// and [`Self::mana_combination`] is a counted amount with a pick *each*.
    /// Harabaz Druid prints "any **one** color" and was written with the last
    /// of those, which the engine reads as X colour prompts (`resolve::mana`:
    /// `let (picks, per_pick) = if combination { (n, 1) } else { (1, n) };`).
    /// Widening `mana_combination` would not have fixed it, because "in any
    /// combination" is a real and different sentence — this is the shape that
    /// was not sayable.
    #[must_use]
    pub const fn mana_choice_dynamic(colors: &'static [ManaColor], amount: Amount) -> Self {
        Self::AddMana {
            source: ManaSource::Choice(colors),
            amount,
            distribution: crate::ManaDistribution::OneColor,
            restriction: None,
        }
    }

    /// `Add {W}{U} in any combination of colors.` — one pick per mana,
    /// which is what "in any combination" means and what a single choice
    /// for the whole amount does not.
    #[must_use]
    pub const fn mana_combination(colors: &'static [ManaColor], amount: Amount) -> Self {
        Self::AddMana {
            source: ManaSource::Choice(colors),
            amount,
            distribution: crate::ManaDistribution::AnyCombination,
            restriction: None,
        }
    }

    /// Add mana of different colors, choosing each available color at most once.
    #[must_use]
    pub const fn mana_different_colors(colors: &'static [ManaColor], amount: Amount) -> Self {
        Self::AddMana {
            source: ManaSource::Choice(colors),
            amount,
            distribution: crate::ManaDistribution::DifferentColors,
            restriction: None,
        }
    }

    /// Add one mana of a color among cards exiled by this source's linked ability.
    #[must_use]
    pub const fn mana_exiled_colors() -> Self {
        Self::AddMana {
            source: ManaSource::ExiledWithSource,
            amount: Amount::Fixed(1),
            distribution: crate::ManaDistribution::OneColor,
            restriction: None,
        }
    }

    /// Add a color or type that a matching land on the specified side could produce.
    #[must_use]
    pub const fn mana_from_lands(filter: &'static Filter, mine: bool, any_type: bool) -> Self {
        Self::AddMana {
            source: ManaSource::LandColor {
                filter,
                mine,
                any_type,
            },
            amount: Amount::Fixed(1),
            distribution: crate::ManaDistribution::OneColor,
            restriction: None,
        }
    }

    /// `Add one mana of any color that a land an opponent controls could
    /// produce` (Exotic Orchard, Fellwar Stone), or you control. A colour,
    /// so never colorless (CR 106.1a).
    #[must_use]
    pub const fn mana_land_color(mine: bool) -> Self {
        Self::AddMana {
            source: ManaSource::LandColor {
                filter: &Filter::Any,
                mine,
                any_type: false,
            },
            amount: Amount::Fixed(1),
            distribution: crate::ManaDistribution::OneColor,
            restriction: None,
        }
    }

    /// `Add one mana of any type that a land you control could produce`
    /// (Reflecting Pool), or an opponent's. A type, so colorless too
    /// (CR 106.1b).
    #[must_use]
    pub const fn mana_land_type(mine: bool) -> Self {
        Self::AddMana {
            source: ManaSource::LandColor {
                filter: &Filter::Any,
                mine,
                any_type: true,
            },
            amount: Amount::Fixed(1),
            distribution: crate::ManaDistribution::OneColor,
            restriction: None,
        }
    }

    /// `Spend this mana only to cast …` — the tail of a mana line, written
    /// where the card writes it (Cavern of Souls).
    ///
    /// # Panics
    /// At compile time, when applied to anything but a mana effect.
    #[must_use]
    pub const fn restricted(self, filter: &'static Filter, rider: SpendRider) -> Self {
        self.restricted_for(filter, rider, super::ManaUse::Spells)
    }

    /// Restrict mana to matching spells, activated sources, or both (CR 106.6).
    ///
    /// # Panics
    /// At compile time if this is not a mana-production effect.
    #[must_use]
    pub const fn restricted_for(
        self,
        filter: &'static Filter,
        rider: SpendRider,
        uses: super::ManaUse,
    ) -> Self {
        let Self::AddMana {
            source,
            amount,
            distribution,
            restriction,
        } = self
        else {
            panic!("restricted() describes mana, and only Effect::AddMana produces it")
        };
        Self::AddMana {
            source,
            amount,
            distribution,
            restriction: Some(ManaRestriction {
                uses,
                filter,
                ability_filter: None,
                rider,
                restricts: true,
                until_end_of_turn: matches!(
                    restriction,
                    Some(ManaRestriction {
                        until_end_of_turn: true,
                        ..
                    })
                ),
            }),
        }
    }

    /// Use a separate filter when restricted mana pays an activated ability's source.
    ///
    /// # Panics
    /// Applied before a spending restriction or to a non-mana effect.
    #[must_use]
    pub const fn for_abilities_matching(self, filter: &'static Filter) -> Self {
        let Self::AddMana {
            source,
            amount,
            distribution,
            restriction: Some(mut restriction),
        } = self
        else {
            panic!("for_abilities_matching() requires a mana restriction")
        };
        restriction.ability_filter = Some(filter);
        Self::AddMana {
            source,
            amount,
            distribution,
            restriction: Some(restriction),
        }
    }

    /// `When that mana is spent to cast …` / `If that mana is spent on …` —
    /// a rider that restricts nothing (Path of Ancestry, Boseiju, Who
    /// Shelters All). The mana pays for anything; spent on a spell `filter`
    /// matches, it sets the rider off, once for each unit (CR 106.6a).
    ///
    /// # Panics
    /// At compile time, when applied to anything but a mana effect, or with
    /// [`SpendRider::None`]: a rider that does nothing says nothing.
    #[must_use]
    pub const fn when_spent(self, filter: &'static Filter, rider: SpendRider) -> Self {
        assert!(
            !matches!(rider, SpendRider::None),
            "when_spent() names what spending the mana does, and SpendRider::None does nothing"
        );
        let Self::AddMana {
            source,
            amount,
            distribution,
            restriction,
        } = self
        else {
            panic!("when_spent() describes mana, and only Effect::AddMana produces it")
        };
        Self::AddMana {
            source,
            amount,
            distribution,
            restriction: Some(ManaRestriction {
                uses: super::ManaUse::Spells,
                filter,
                ability_filter: None,
                rider,
                restricts: false,
                until_end_of_turn: matches!(
                    restriction,
                    Some(ManaRestriction {
                        until_end_of_turn: true,
                        ..
                    })
                ),
            }),
        }
    }
    /// Keep this produced mana through step and phase boundaries until cleanup.
    /// Existing spending restrictions and riders are preserved.
    ///
    /// # Panics
    /// Applied to anything except a mana-producing effect.
    #[must_use]
    pub const fn mana_until_end_of_turn(self) -> Self {
        let Self::AddMana {
            source,
            amount,
            distribution,
            restriction,
        } = self
        else {
            panic!("mana_until_end_of_turn() requires AddMana")
        };
        let mut restriction = match restriction {
            Some(value) => value,
            None => ManaRestriction {
                uses: super::ManaUse::SpellsOrAbilities,
                filter: &Filter::Any,
                ability_filter: None,
                rider: SpendRider::None,
                restricts: false,
                until_end_of_turn: false,
            },
        };
        restriction.until_end_of_turn = true;
        Self::AddMana {
            source,
            amount,
            distribution,
            restriction: Some(restriction),
        }
    }

    /// `Goad target creature.` (CR 701.15a–b).
    #[must_use]
    pub const fn goad_target() -> Self {
        Self::Goad {
            target: super::TargetSpec::Object(&Filter::CREATURE),
        }
    }

    /// The effect lists this one runs, as at most two slices.
    ///
    /// **Ten variants carry another effect and this is the only list of
    /// them.** Before it existed there were five: two pool lints, three
    /// readers in `baylee-ai`, and a coverage probe, each with its own
    /// match and each with different holes. Every one of them descended
    /// into `Sequence` and `MayDo`; none of them descended into
    /// [`Effect::PlayerMayPayOr`] or [`Effect::PlayerMayPayCostOr`], so
    /// whatever a card hid behind "unless you pay" was invisible to all
    /// five — 35 effects in the pool as this was written — and three of the
    /// AI readers also stopped short of the five conditionals. A lint blind
    /// inside that clause reports a clean pool it never read, which is worse
    /// than a lint that fails.
    ///
    /// Two slices is the shape because [`Effect::IfKicked`] is the widest
    /// carrier, and it allocates nothing: an agent asks this per decision.
    ///
    /// The match is **exhaustive with no wildcard**, which is the whole
    /// mechanism. An eleventh carrier added to [`Effect`] does not quietly
    /// fall into a `_` and go unwalked by everything at once; it fails to
    /// compile here, in the crate that owns the enum, and the person adding
    /// it says where its branches are.
    #[must_use]
    #[allow(clippy::too_many_lines)] // every variant named once; the length is the guarantee
    pub fn branches(&self) -> (&'static [Effect], &'static [Effect]) {
        const NONE: &[Effect] = &[];
        match self {
            Effect::PlayerMayPayTogether(crate::effect::PriceTogether {
                player: _,
                cost: _,
                paid,
                unpaid,
            }) => (paid, unpaid),
            Effect::SacrificeNOrElse { filter: _, count: _, otherwise }
            | Effect::PlayerMayPayOneOfCostsOr {
                player: _,
                costs: _,
                otherwise,
            } => (NONE, otherwise),
            // **Every carrier below binds every one of its fields**, with
            // no `..` in any of these ten arms. That is the second half of
            // the guarantee, and it is deliberate: an exhaustive match over
            // *variants* says nothing about a new *field* on one of them, so
            // `IfKicked { then, .. }` would let a third branch be added and
            // go unwalked by everything at once — the very defect this
            // method closes. Fields the walk does not use are bound to `_`
            // by name, so adding one is a build error here and a decision
            // somebody makes on purpose.
            //
            // The non-carrying variants with fields do use `..`, and that
            // is the one hole left: giving `GainLife` an effect field would
            // be caught by nobody. It is left open on the measurement that such a
            // field makes the variant a carrier, which is a thing one writes
            // rather than stumbles into — where a *twelfth* branch on a
            // variant that already nests is exactly what somebody stumbles
            // into, because the arm already looks handled.
            // A reflexive ability's body is its own stack object later, but
            // it is still what this list can come to do, and every walker
            // has to read it.
            Effect::ForEachCreatureDamagedBySourceThatDiedThisTurn { effects }
            | Effect::GrantTriggeredIfAbsent { target: _, trigger: _, effects, duration: _ }
            | Effect::AnyPlayerMayPayManaOr { effects, .. }
            | Effect::AnyPlayerMayPayLifeOr { life: _, effects }
            | Effect::ChooseOne { choices: effects }
            | Effect::ChooseCardType { types: _, choices: effects }
            | Effect::ChooseOneRestricted {
                choices: effects, ..
            }
            | Effect::Sequence(effects)
            | Effect::IfCastFromGraveyard { effects }
            | Effect::MayDo { effects }
            | Effect::MayDoFor { player: _, effects }
            | Effect::WhenNextSpellCastThisTurn { filter: _, effects }
            | Effect::MayDoOnceEachTurn { effects }
            | Effect::NthResolutionThisTurn { effects }
            | Effect::Repeat { times: _, effects }
            | Effect::RepeatWhile {
                effects,
                condition: _,
            }
            | Effect::Reflexive {
                when: _,
                effects,
                target: _,
            }
            | Effect::ReflexiveTrigger { effects, .. }
            | Effect::RegisterDelayedTrigger { effects, .. }
            // What the payment buys: the list runs on a yes.
            | Effect::PlayerMayPayThen {
                player: _,
                mana: _,
                effects,
            }
            | Effect::PlayerMayPayManaThen {
                player: _,
                cost: _,
                effects,
            }
            | Effect::PlayerMayPayLifeThen {
                player: _,
                life: _,
                effects,
            }
            // What the delayed trigger will do.
            | Effect::ScheduleLinkedCounterCleanup { kind: _, effects }
            | Effect::AtNextUpkeep { effects }
            | Effect::AtNextTurnsUpkeep { effects }
            | Effect::CreateDelayedObserver { effects, .. }
            | Effect::ExtraTurnWithEndStep { effects }
            | Effect::ExtraTurnWith {
                during: _,
                end_step: effects,
            }
            | Effect::AtNextEndStepIfStillExiled { effects }
            | Effect::AtNextEndStep { effects }
            | Effect::AtNextEndStepAboutSubject { effects }
            | Effect::AtNextEndStepForCreatedTokens { effects }
            | Effect::AtNextCleanup { effects }
            | Effect::WhenTargetDiesThisTurn { effects }
            | Effect::WhenPlayerLoses { effects, .. }
            | Effect::WhenSourceDiesThisTurn { effects }
            | Effect::WhenTargetLeavesBattlefieldThisTurn { effects }
            | Effect::WhenSourceLeavesBattlefieldThisTurn { effects }
            | Effect::WhenSourceLeavesBattlefieldForCreatedTokens { effects }
            | Effect::WhenCreatedTokenLeavesBattlefield { effects }
            | Effect::WheneverTargetDealtDamageThisTurn { by: _, effects }
            | Effect::WheneverOneOrMoreDealCombatDamageToPlayerThisTurn { filter: _, effects }
            | Effect::WheneverCreatureAttacksYouOrYourPlaneswalkerUntilYourNextTurn { effects }
            | Effect::WheneverTappedForManaThisTurn {
                by: _,
                filter: _,
                effects,
            }
            | Effect::WhenTargetAttacksAndIsntBlockedThisTurn { effects }
            | Effect::ForEachMatching { filter: _, effects }
            | Effect::DestroyAllThenForEachDestroyed { filter: _, no_regen: _, effects }
            | Effect::ForEachTarget { effects }
            | Effect::WheneverCombatEventThisTurn { effects, .. }
            | Effect::AtEndOfCombat { about: _, effects }
            | Effect::AtEndOfCombatThisTurn { about: _, effects }
            | Effect::WheneverYouAttackThisTurn { effects }
            | Effect::WithSecondTarget(effects)
            | Effect::WithThirdTarget(effects)
            | Effect::WithAllTargets(effects)
            | Effect::WithRememberedObjects(effects)
            | Effect::WithEventObject(effects)
            | Effect::PayAnyNumberOfTimes {
                cost: _,
                most: _,
                then: effects,
            }
            | Effect::ForEachRemembered { filter: _, effects }
            | Effect::AnyPlayerMayPayManaAmount {
                on_payment: true,
                effects,
                ..
            }
            | Effect::AnyPlayerMayPayCost {
                on_payment: true,
                effects,
                ..
            }
            | Effect::AsPlayer { who: _, effects }
            | Effect::ForEachPlayer { players: _, effects }
            | Effect::EntersWith { filter: _, kind: _, amount: _, effects } => (effects, NONE),
            Effect::RevealTopByNameThen { otherwise_effects: then, .. }
            | Effect::IfCreaturesDiedAtLeast { n: _, then }
            | Effect::MayExileFromYourGraveyardThen {
                count: _,
                filter: _,
                then,
            }
            | Effect::AnyPlayerMaySacrificeOrTakeDamageThen {
                filter: _,
                count: _,
                damage: _,
                effects: then,
            }
            | Effect::SacrificeOneThen {
                filter: _,
                if_it_was: _,
                then,
            }
            | Effect::ChooseYoursThen { filter: _, then }
            | Effect::MayBehold { filter: _, then }
            | Effect::SacrificeSelfThen { then }
            | Effect::LookAtTopMayTake { filter: _, rest: _, then }
            | Effect::IfTargetMatches { filter: _, then }
            | Effect::IfTargetHadType { types: _, then }
            | Effect::IfEventObjectMatches { filter: _, then }
            | Effect::IfNoCountersOnSelf { kind: _, then }
            | Effect::IfNotLostLifeThisTurn { then }
            | Effect::IfResolvedTimesThisTurn { times: _, then }
            | Effect::IfActivatedThisTurnAtLeast { n: _, then }
            | Effect::IfControlGreatestCmc { filter: _, then }
            | Effect::BottomCardFromHand {
                player: _,
                filter: _,
                then,
            }
            | Effect::RepeatEach {
                domain: _,
                effects: then,
            }
            | Effect::RepeatProcess {
                effects: then,
                max_times: _,
                pre_condition: _,
                post_condition: _,
                optional: _,
                optional_before_first: _,
                per_pass_this_way: _,
            }
            | Effect::RepeatProcessFor {
                decider: _,
                effects: then,
                max_times: _,
                pre_condition: _,
                post_condition: _,
                optional_before_first: _,
                per_pass_this_way: _,
            }
            | Effect::ChooseCard {
                chooser: _,
                zone: _,
                filter: _,
                min: _,
                max: _,
                movement: _,
                then,
            }
            | Effect::PeekAndReveal {
                library: _,
                count: _,
                reveal_all: _,
                reveal_chosen: _,
                filter: _,
                min_pick: _,
                max_pick: _,
                picked: _,
                rest: _,
                if_picked: then,
            }
            | Effect::RevealFromHand {
                who: _,
                filter: _,
                min: _,
                max: _,
                if_revealed: then,
            }
            | Effect::RevealUntilThen {
                library: _,
                filter: _,
                count: _,
                max_revealed: _,
                exile_while_revealing: _,
                found: _,
                rest: _,
                then,
            }
            | Effect::RepeatEachObject {
                zone: _,
                filter: _,
                only_found: _,
                then,
            }
            | Effect::ChooseNumberEx {
                chooser: _,
                min: _,
                max: _,
                prompt: _,
                pay_cost: _,
                then,
            }
            | Effect::MoveAttachment {
                attachment: _,
                recipient_filter: _,
                must_change_recipient: _,
                optional: _,
                then_if_moved: then,
            }
            | Effect::AttachChosenThen {
                filter: _,
                to: _,
                max: _,
                optional: _,
                then_if_attached: then,
            }
            | Effect::RelocateAttachment {
                attachment: _,
                chooser: _,
                recipient_filter: _,
                must_change_recipient: _,
                optional: _,
                then_if_moved: then,
            }
            | Effect::ChooseCardConstrained {
                chooser: _,
                zone: _,
                filter: _,
                min: _,
                max: _,
                at_random: _,
                distinct_names: _,
                reveal_chosen: _,
                movement: _,
                then,
            }
            | Effect::ChooseDistinctPowersOnBattlefield {
                chooser: _,
                filter: _,
                min: _,
                max: _,
                then,
            }
            | Effect::MayPayEnergyEqualToTargetCmcThen { then }
            | Effect::CaptureMatching { filter: _, then }
            | Effect::RememberTargetsThen { then }
            | Effect::ChooseNumberAtRandom {
                min: _,
                max: _,
                then,
            }
            | Effect::RepeatEachPlayerPayUntilNone {
                kind: _,
                max_per_player: _,
                then_per_player: then,
            }
 => (then, NONE),
            Effect::PreventNextDamageWithThen { then, .. }
            | Effect::PreventNextAmountWithThen { then, .. }
            | Effect::PreventNextFromChosenSourceWithThen { then, .. } => {
                (then.instruction(), NONE)
            }
            Effect::PlayerMayPayThenElse { player: _, mana: _, paid: then, unpaid: otherwise }
            | Effect::PlayerMayPayManaAndLifeEachThenElse { paid: then, unpaid: otherwise, .. }
            | Effect::PlayerMayPayManaEachThenElse {
                paid: then,
                unpaid: otherwise,
                ..
            }
            | Effect::IfTargetMatchesElse { filter: _, then, otherwise }
            | Effect::IfKicked { then, otherwise }
            | Effect::MayDoElse { then, otherwise }
            | Effect::FlipCoin {
                won: then,
                lost: otherwise,
            }
            | Effect::FlipCoins {
                count: _,
                stop_on_loss: _,
                per_win: then,
                if_won_all: otherwise,
            }
            | Effect::FlipUntilLose {
                max_flips: _,
                per_win: then,
                after: otherwise,
            }
            | Effect::IfDieRollInRange {
                min: _,
                max: _,
                then,
                otherwise,
            }
            | Effect::RevealTop {
                player: _,
                count: _,
                filter: _,
                if_matches: then,
                otherwise,
            }
            | Effect::IfCondition {
                condition: _,
                then,
                otherwise,
            }
            | Effect::IfEventPowerAtLeast {
                n: _,
                then,
                otherwise,
            }
            | Effect::Clash {
                on_win: then,
                on_loss: otherwise,
            }
            | Effect::ChooseCardEx {
                chooser: _,
                zone: _,
                filter: _,
                min: _,
                max: _,
                reveal_chosen: _,
                movement: _,
                not_chosen_movement: _,
                then,
                for_unchosen: otherwise,
            }
            | Effect::SeparateIntoTwoPiles {
                separator: _,
                pile_chooser: _,
                zone: _,
                filter: _,
                only_found: _,
                chosen_pile: then,
                unchosen_pile: otherwise,
            }
            | Effect::SeparateFaceDownAndFaceUp {
                separator: _,
                pile_chooser: _,
                library: _,
                count: _,
                chosen_pile: then,
                unchosen_pile: otherwise,
            }
            | Effect::CaptureAffected {
                first: then,
                then: otherwise,
            }
            | Effect::ChoosePlayerEx {
                chooser: _,
                filter: _,
                random: _,
                remember: _,
                if_none: otherwise,
                then,
            }
            | Effect::SecretNumberGuess {
                min: _,
                max: _,
                track_used_on_source: _,
                guesser: _,
                on_correct: then,
                on_wrong: otherwise,
            } => (then, otherwise),
            // A single effect, not a list: the branch taken when the player
            // declines the price. `from_ref` is what makes it one shape with
            // the rest rather than a second kind of caller.
            Effect::PlayerMayPayOr {
                player: _,
                mana: _,
                effect,
            }
            | Effect::PlayerMayWaterbendOr {
                player: _,
                mana: _,
                effect,
            }
            | Effect::PlayerMayGetPoisonOr {
                player: _,
                poison: _,
                effect,
            }
            | Effect::PlayerMayPayManaOr {
                player: _,
                cost: _,
                effect,
            }
            | Effect::PlayerMayPayItsManaCostOr { player: _, effect }
            | Effect::PlayerMaySacrificeNOr {
                player: _,
                filter: _,
                count: _,
                effect,
            }
            | Effect::PlayerMaySacrificeNThen {
                player: _,
                filter: _,
                count: _,
                effect,
            }
            | Effect::PlayerMayMillOr {
                player: _,
                count: _,
                effect,
            }
            | Effect::SacrificeAndIf { effect, .. }
            | Effect::MayPayEnergyOr { effect, .. }
            | Effect::PlayerMayPayLifeOr { effect, .. }
            | Effect::PlayerMayPayCostThen { player: _, cost: _, effect }
            | Effect::PlayerMayPayCostOr {
                player: _,
                cost: _,
                effect,
            } => (core::slice::from_ref(*effect), NONE),
            Effect::GainLife { .. }
            | Effect::GainLifeFor { .. }
            | Effect::SetLifeTotal { .. }
            | Effect::RaiseLifeTotalTo { .. }
            | Effect::Exile { .. }
            | Effect::Blink { .. }
            | Effect::LookAtTopPick { .. }
            | Effect::LookAtTopPickThenReorder { .. }
            | Effect::LookAtTopExileRandom { .. }
            | Effect::PutFromHandOnTopFor { .. }
            | Effect::PutHandOnTop { .. }
            | Effect::SearchLibraryFor { .. }
            | Effect::RechooseGraveyardCard { .. }
            | Effect::ExileTop { .. }
            | Effect::RevealUntilNamed { .. }
            | Effect::RevealUntilMatching { .. }
            | Effect::LookAtTopFind { .. }
            | Effect::RevealTopFind { .. }
            | Effect::ChooseFromYourGraveyard { .. }
            | Effect::LookAtTopKeepBottomPlay { .. }
            | Effect::ChooseExiledToPlay { .. }
            | Effect::PayLifeOrPutBackDrawn { .. }
            | Effect::RevealTopAndSort { .. }
            | Effect::RevealTopAllMatching { .. }
            | Effect::RevealUntil { .. }
            | Effect::Cascade
            | Effect::MayCastTarget { .. }
            | Effect::MayCastTargetAnyMana
            | Effect::MayPutFromHandOntoBattlefieldAttachIfEquipment { .. }
            | Effect::RemoveAllCountersTarget
            | Effect::RemoveUpToCountersTarget { .. }
            | Effect::Rad { .. }
            | Effect::PlayerCounters { .. }
            | Effect::MillMayTakeOne { .. }
            | Effect::RevealAndSeparate { .. }
            | Effect::LookAtTopMayPut { .. }
            | Effect::DiscardUpToThenDraw { .. }
            | Effect::Connive { .. }
            | Effect::ConniveObject { .. }
            | Effect::BecomeUnprepared { .. }
            | Effect::PermanentsToOwners { .. }
            | Effect::ReselectAttacked { .. }
            | Effect::Airbend { .. }
            | Effect::GainControlOfSpell { .. }
            | Effect::ExchangeLifeWithSource { .. }
            | Effect::EndTheTurn
            | Effect::EndCombatPhase
            | Effect::Recruit { .. }
            | Effect::SearchLibraryOrGraveyard { .. }
            | Effect::SearchLibraryAndGraveyard { .. }
            | Effect::PutFromHandOnTop { .. }
            | Effect::ModifyTargets { .. }
            | Effect::ModifyEvent { .. }
            | Effect::EmpowerJace { .. }
            | Effect::ModifySource { .. }
            | Effect::ChooseSourceColor
            | Effect::ChooseColor
            | Effect::ChooseColors { .. }
            | Effect::ChooseSourceLandwalk { .. }
            | Effect::ChooseLandwalk { .. }
            | Effect::ChooseCreatureType { .. }
            | Effect::BecomeChosenCreatureType { .. }
            | Effect::DestroyAllOf { .. }
            | Effect::ShuffleGraveyardMatchingIntoLibrary { .. }
            | Effect::SetSourcePTFromTarget { .. }
            | Effect::SetSourceToughness { .. }
            | Effect::AddCounterSource { .. }
            | Effect::SetClassLevel(_)
            | Effect::PutFromHandOntoBattlefield { .. }
            | Effect::LoseLife { .. }
            | Effect::DrawThenDiscardDrawn { .. }
            | Effect::ExileTopFaceDownUntilYourNextEndStep
            | Effect::ExileDiscardedCardFromYourGraveyard
            | Effect::DrawCards { .. }
            | Effect::DrawCardsFor { .. }
            | Effect::DrawRevealDiscardUnless { .. }
            | Effect::ExileTargetsCreateTokens { .. }
            | Effect::DealDamageToBothTargetInstances { .. }
            | Effect::DamagePermanentAndController { .. }
            | Effect::DealDamageToAttackedBy { .. }
            | Effect::DealDamageExcessToController { .. }
            | Effect::DealDamage { .. }
            | Effect::GrantorDealsDamage { .. }
            | Effect::DealDamageWithoutPreventionOrRedirection { .. }
            | Effect::DealDamageWithoutPrevention { .. }
            | Effect::PreventNextDamageToAttached { .. }
            | Effect::Fight { .. }
            | Effect::DamageEqualToPower { .. }
            | Effect::EventObjectDealsDamageEqualToPower { .. }
            | Effect::EventObjectDealsDamage { .. }
            | Effect::EventObjectDealsDamageEach { .. }
            | Effect::SacrificeEventDealDamageToEachBlocker { .. }
            | Effect::TargetDealsDamageToController { .. }
            | Effect::DealDamageToTargetController { .. }
            | Effect::DealDamageToAttached { .. }
            | Effect::DealDamageEach { .. }
            | Effect::GrantSpecialActionUntilEndOfTurn { .. }
            | Effect::CopyResolvingSpell { .. }
            | Effect::RedirectTargetSourceDamageThisTurn { .. }
            | Effect::PreventNextDamageFromSource { .. }
            | Effect::RedirectCombatDamageToYouThisTurn { .. }
            | Effect::RedirectNextChosenSourceDamageToTarget { .. }
            | Effect::ReflectNextChosenSourceDamage
            | Effect::PreventDamageFromTargetingCausesThisTurn { .. }
            | Effect::RedirectNextDamage { .. }
            | Effect::LoseHalfLife { .. }
            | Effect::PreventNextDamage { .. }
            | Effect::AttackWithoutTappingWhileSourceUntappedThisCombat
            | Effect::PreventAllCombatDamageThisTurn
            | Effect::ChooseDamageSourcePreventAllThisTurn
            | Effect::ChooseDamageSourcePreventAllThisTurnMatching(_)
            | Effect::PreventNextFromChosenSource { .. }
            | Effect::PreventFromChosenSource { .. }
            | Effect::PreventFromChosenSourceWithLifeCondition { .. }
            | Effect::PreventNextFromMatchingSources { .. }
            | Effect::PreventAllDamageFromMatchingThisTurn { .. }
            | Effect::RedirectNextFromChosenSource { .. }
            | Effect::WishToHand { .. }
            | Effect::Learn
            | Effect::Destroy { .. }
            | Effect::DestroyTargetSlots { .. }
            | Effect::DestroyEventThenMayReattach { .. }
            | Effect::SacrificeEvent
            | Effect::SacrificeAmountOrLose { .. }
            | Effect::Poison { .. }
            | Effect::Energy { .. }
            | Effect::TapAndPayEnergyForCounters { .. }
            | Effect::Radiation
            | Effect::Proliferate
            | Effect::TimeTravel
            | Effect::BecomeDayOrNight(_)
            | Effect::Conjure(_)
            | Effect::EarthbendAmount(_)
            | Effect::EventXBecomes { .. }
            | Effect::CreateCopyOfEachRemembered
            | Effect::LoseGame
            | Effect::ReflexiveAbility { .. }
            | Effect::WinGame
            | Effect::DrawGame
            | Effect::ExchangeBlockersOfTargetAttackers
            | Effect::PlayerMayGainControl { .. }
            | Effect::ReanimateEnchanted
            | Effect::ReanimateEnchantedTapped
            | Effect::PutTargetOnBottomOfLibrary
            | Effect::PutOnBottomOfLibraryFromGraveyard { .. }
            | Effect::GrantFlashback
            | Effect::LoseLifeAtNextDrawUnlessPaidBefore { .. }
            | Effect::CantAttackDuringNextControllerTurn { .. }
            | Effect::SkipNextTurn
            | Effect::TakeExtraTurn
            | Effect::ExileSource
            | Effect::ExileSourceHaunting
            | Effect::Ascend
            | Effect::ExileSourceThenCastTransformed { .. }
            | Effect::TapTarget
            | Effect::TapEventObject
            | Effect::SuppressUntap { .. }
            | Effect::RemoveTargetFromCombat { .. }
            | Effect::LeftRightPilesRestrictBlocks
            | Effect::BlockInPilesAtRandomThisTurn
            | Effect::TargetMayBlockAttackerOfChoice
            | Effect::MustBlockSourceIfAbleThisCombat
            | Effect::MustBlockIfAble { .. }
            | Effect::Goad { .. }
            | Effect::GoadAll { .. }
            | Effect::ToggleTapTarget
            | Effect::TapAll { .. }
            | Effect::ToggleTapAll { .. }
            | Effect::TapAllOf { .. }
            | Effect::LoseUnspentMana { .. }
            | Effect::UntapAll { .. }
            | Effect::RegenerateAll { .. }
            | Effect::ExileTopMayCast { .. }
            | Effect::ExileTopToPlay { .. }
            | Effect::ExileTopWithPermission { .. }
            | Effect::ExileTopFaceDown { .. }
            | Effect::ExileWithPermission { .. }
            | Effect::GrantLinkedExilePermission { .. }
            | Effect::ExileAndCastCopies { .. }
            | Effect::UntapTarget
            | Effect::UntapSelf
            | Effect::UntapFound
            | Effect::ChooseCardName { .. }
            | Effect::GuessChosenNameInHand { .. }
            | Effect::RevealHandForGuess
            | Effect::DrawIfGuessWrong
            | Effect::RevealTopByName { .. }
            | Effect::RevealTopAllNamed { .. }
            | Effect::RevealRandomDiscardNamed { .. }
            | Effect::ChooseNumber { .. }
            | Effect::DestroyWeakest { .. }
            | Effect::ExileAndReturnAtEndStep
            | Effect::ExileAndReturnTappedAtEndStep
            | Effect::ReturnExiledGroupToOwners { .. }
            | Effect::Flickerform
            | Effect::FlickerformReturnFromRelated
            | Effect::GrantExiledThisWayPermission(_)
            | Effect::GrantRememberedExilePermission { .. }
            | Effect::GrantFoundExilePermission(_)
            | Effect::PhyrexianGrimoire { .. }
            | Effect::SearchLibraryAttachedToEvent { .. }
            | Effect::CreepingDread { .. }
            | Effect::TaintedPact
            | Effect::SecretChooseNumbers(_)
            | Effect::AccumulateChosenNumber
            | Effect::AddManaChoiceFor { .. }
            | Effect::ExileHand { .. }
            | Effect::ReturnSelfDuringNextUntap
            | Effect::OwnerPutsOnTopOrBottom { .. }
            | Effect::OwnerPutsSecondFromTopOrBottom { .. }
            | Effect::ExileIfDiesThisTurn { .. }
            | Effect::CantBeRegeneratedThisTurn { .. }
            | Effect::DamagedThisWayCantBeRegenerated
            | Effect::Discover { .. }
            | Effect::RevealTopOnePerType { .. }
            | Effect::DealDamageDivided { .. }
            | Effect::CounterTargetSpellToExile
            | Effect::CounterTargetSpell
            | Effect::DiscardAnyThenDraw
            | Effect::DiscardCount { .. }
            | Effect::DealHalfOfSpellDamage { .. }
            | Effect::MoveTargetAuraToAnother { .. }
            | Effect::ExchangeLifeTotals { .. }
            | Effect::TargetPlayersExchangeLifeTotals
            | Effect::PreventDamageDivided { .. }
            | Effect::GainControlAll { .. }
            | Effect::DestroyAurasOnTargets
            | Effect::ReturnPerBlockedDeath { .. }
            | Effect::ReturnFromGraveyardOf { .. }
            | Effect::DestroyRandom { .. }
            | Effect::RevealTopPutOntoBattlefield { .. }
            | Effect::PickEach { .. }
            | Effect::AskPlayers { .. }
            | Effect::PlayerScries { .. }
            | Effect::ShuffleSourceAndTargetsIntoOwnersLibraries
            | Effect::PlayersSearch { .. }
            | Effect::ChoosePlayerFrom { .. }
            | Effect::ChoosePlayerAtRandom { .. }
            | Effect::CantBeBlockedByPlayerThisTurn { .. }
            | Effect::CantAttackPlayer { .. }
            | Effect::ReturnAllOwnedToHand { .. }
            | Effect::DestroyAllExceptChosen { .. }
            | Effect::PutAnyFromHandOnBottom
            | Effect::ExileDamagedThisWayIfDies
            | Effect::DiscoverAmount { .. }
            | Effect::GraveyardToBattlefieldLinked { .. }
            | Effect::CounterEventAbility
            | Effect::RemoveEventObjectFromCombat { .. }
            | Effect::CounterTargetAbility
            | Effect::CounterTargetSpellOrAbility
            | Effect::TargetSourceLosesAbilities { .. }
            | Effect::DestroyCounteredAbilitySource
            | Effect::DestroyTargetedAbilitySource
            | Effect::DestroyLandsWithoutCreatureRegeneration
            | Effect::DelayedManaAtNextMain { .. }
            | Effect::ChangeTarget { .. }
            | Effect::ChooseNewTargets
            | Effect::ChangeOneTarget { .. }
            | Effect::ChooseNewTargetsOfEvent
            | Effect::ExchangeGreatestManaValue { .. }
            | Effect::ExchangeControlOrSacrifice
            | Effect::ExchangeControl
            | Effect::DestroyChosenForPlayers { .. }
            | Effect::EqualizePermanents { .. }
            | Effect::KeepOneOfEachAndSacrificeRest { .. }
            | Effect::KeepOneOfEachAndSacrificeRestMatching { .. }
            | Effect::EqualizeHands
            | Effect::DiscardForPlayers { .. }
            | Effect::DiscardAmountForPlayers { .. }
            | Effect::SacrificeAmountForPlayers { .. }
            | Effect::DiscardEachOrDraw { .. }
            | Effect::DiscardRandom { .. }
            | Effect::DiscardHand { .. }
            | Effect::RevealHandDiscard { .. }
            | Effect::LookAtTopOf { .. }
            | Effect::RevealTopIf { .. }
            | Effect::LookAtChosenHand
            | Effect::LookAtRandomFromHand { .. }
            | Effect::LookHandDiscard { .. }
            | Effect::AllGraveyardCreaturesToBattlefield
            | Effect::GraveyardAllToHand { .. }
            | Effect::YourGraveyardToBattlefield { .. }
            | Effect::Earthbend(_)
            | Effect::ReturnToBattlefieldTapped { .. }
            | Effect::TransformSource
            | Effect::TransformSourceAtNextUpkeep
            | Effect::ExileSelfReturnAsFace { .. }
            | Effect::ReturnSourceFromGraveyard { .. }
            | Effect::SacrificeFilter { .. }
            | Effect::SacrificeAll { .. }
            | Effect::RollDiePutTargetIntoLibraryBeneathTop { .. }
            | Effect::PutTargetIntoLibraryBeneathTop { .. }
            | Effect::ReturnChosenToHand { .. }
            | Effect::UntapChosen { .. }
            | Effect::DrainAllCountersIntoSelf
            | Effect::GraveyardToLibraryBottom { .. }
            | Effect::PutSelfOntoBattlefield
            | Effect::PutSourceFromHandOntoBattlefield
            | Effect::ShuffleTargetsIntoOwnersLibraries
            | Effect::ShuffleTargetsIntoYourLibrary
            | Effect::ShuffleGraveyardIntoLibrary
            | Effect::ShuffleIntoLibrary { .. }
            | Effect::ShuffleLibrary { .. }
            | Effect::BecomeTargetPrepared
            | Effect::BecomeSaddled
            | Effect::BecomePrepared
            | Effect::AttacksWhom { .. }
            | Effect::JoinAttack(_)
            | Effect::JoinBlock { .. }
            | Effect::ExileFaceDown { .. }
            | Effect::PutOnTopInAnyOrder { .. }
            | Effect::PermitDeadCard(_)
            | Effect::ReturnExiledGroupLandsTapped
            | Effect::GainLifeDoubleX
            | Effect::SearchLibrary { .. }
            | Effect::SearchLibraryBeforeShuffle { .. }
            | Effect::SearchLibraryEach { .. }
            | Effect::SearchSharedLandType
            | Effect::SearchWithManaDifference { .. }
            | Effect::EachPlayerSearchBeforeShuffle { .. }
            | Effect::Scry { .. }
            | Effect::Surveil { .. }
            | Effect::Explore { .. }
            | Effect::EventSpellEntersWithP1P1 { .. }
            | Effect::AddCombatMana { .. }
            | Effect::ScryFor { .. }
            | Effect::ExileLibraryAndShuffleHand { .. }
            | Effect::SetPTFilter { .. }
            | Effect::SetPTByCountFilter { .. }
            | Effect::Mill { .. }
            | Effect::AddManaUnlessAnyPlayerPays { .. }
            | Effect::AddMana { .. }
            | Effect::NoteActivationMana
            | Effect::AddManaFor { .. }
            | Effect::ManaForColorsAmong(_)
            | Effect::AddManaLikeEvent { .. }
            | Effect::GrantSubtype { .. }
            | Effect::AddCounter { .. }
            | Effect::DealDamageWithCappedLifeGain { .. }
            | Effect::DealDamageWithLimitedLifeGain { .. }
            | Effect::DealDamageEvenly { .. }
            | Effect::DealDamageEvenlyToFilter { .. }
            | Effect::PayManaToPreventDamage { .. }
            | Effect::SacrificeChosenByOpponent { .. }
            | Effect::TapSelf
            | Effect::AddCountersUpTo { .. }
            | Effect::MarkLandWithCounter { .. }
            | Effect::CleanLinkedCounters { .. }
            | Effect::RemoveCounterSelf { .. }
            | Effect::ChangeAttachedCounters { .. }
        | Effect::ModifyAttached { .. }
        | Effect::AddCounterFilter { .. }
            | Effect::AddCounterCreatedTokens { .. }
            | Effect::DoubleCountersFilter { .. }
            | Effect::ReturnToHand { .. }
            | Effect::ReturnAllToHand { .. }
            | Effect::PutAllInLibrary { .. }
            | Effect::ShuffleSearched
            | Effect::DestroyAllWithManaValue { .. }
        | Effect::DestroyAll { .. }
            | Effect::ExileAll { .. }
            | Effect::ExileMostVotedNotControlledByYou { .. }
            | Effect::ExileAttackingForThenMaySearchBasicLands { .. }
            | Effect::DestroyOthersNamedLike { .. }
            | Effect::ExileGraveyard { .. }
            | Effect::GraveyardToTop { .. }
            | Effect::TargetedGraveyardToTop
            | Effect::GraveyardToHand { .. }
            | Effect::GraveyardToBattlefield { .. }
            | Effect::GraveyardToBattlefieldModified { .. }
            | Effect::Assimilate { .. }
            | Effect::SuspendCard { .. }
            | Effect::ExileUntilManaValue { .. }
            | Effect::SearchAndReveal { .. }
            | Effect::CreateTokenThenCounters { .. }
            | Effect::Fabricate { .. }
            | Effect::CreateTokenThenAttachSelf { .. }
            | Effect::CommanderToHand
        | Effect::CreateTokenPtPerCount { .. }
            | Effect::CreateToken { .. }
            | Effect::CreateTokensFor { .. }
            | Effect::CantAttackYouNextTurn { .. }
            | Effect::DealDamageToMatchingTargets { .. }
            | Effect::RandomGraveyardToHand { .. }
            | Effect::MoveCounter { .. }
            | Effect::MoveCounterToEvent { .. }
            | Effect::MultiplyCounters { .. }
            | Effect::MoveCounters { .. }
            | Effect::RemoveCounters { .. }
            | Effect::ReconfigureAttach
            | Effect::DetachSource
            | Effect::CreateTokenN { .. }
        | Effect::CreateTokenModified { .. }
            | Effect::CreateTokenAttacking { .. }
            | Effect::NextSpellThisTurnHasImprovise
            | Effect::NextSpellThisTurnCostsLess(_)
            | Effect::NextDrawLooksAtTop { .. }
            | Effect::UntapChosenPayingEach { .. }
            | Effect::ExileSourceAndSacrificed
            | Effect::CreateTokenForTargetController { .. }
            | Effect::Amass { .. }
            | Effect::PutSourceOnTopOfLibrary
            | Effect::CreateTokenCopyOf { .. }
            | Effect::Populate
            | Effect::CreateTokenCopyOfEquipped { .. }
            | Effect::CreateTokenCopyOfTarget { .. }
            | Effect::CreateTokenCopiesOfGraveyard { .. }
            | Effect::CreateTokenCopyOfSource { .. }
            | Effect::CreateTokenCopyOfFirstToken
            | Effect::CopyTargetSpell { .. }
            | Effect::CopyTargetAbility
            | Effect::CopyEventSpellOrAbility
            | Effect::TargetsCopyEventSpellUntilEndOfTurn
            | Effect::CastFaceDownUsingSpentX
            | Effect::ActivateLandsAndTakeMana { .. }
            | Effect::ControlPlayerPlayCard { .. }
            | Effect::ControlPlayerNextTurn { .. }
            | Effect::BecomeCopyOfTarget { .. }
            | Effect::ChangeTextWord { .. }
            | Effect::ChangeTextWordThisTurn { .. }
            | Effect::TopOfYourGraveyard { .. }
            | Effect::CopyThisSpell { .. }
            | Effect::RemoveAllCountersSelf { .. }
            | Effect::AttachSelf { .. }
            | Effect::ReorderTopLibrary { .. }
            | Effect::TopToBottomInAnyOrder { .. }
            | Effect::ShuffleBelowTop { .. }
            | Effect::Planeswalk
            | Effect::ChaosOfRevealedPlanes { .. }
            | Effect::ReorderTopLibraryOf { .. }
            | Effect::PayLifeOrEnterTapped { .. }
            | Effect::CreateContinuousEffect { .. }
            | Effect::AddTempModifier { .. }
            | Effect::AddGlobalTempModifier { .. }
            | Effect::GainControlAllEx { .. }
            | Effect::GainControlEx { .. }
            | Effect::ChangeController { .. }
            | Effect::AllCreaturesToOwner
            | Effect::ControlRotation
            | Effect::PhaseOut { .. }
            | Effect::PhaseOutUntilSourceLeaves { .. }
            | Effect::PhaseOutFilter(_)
            | Effect::ExileLinked { .. }
            | Effect::ExileTargetsWithSource
            | Effect::ReturnLinkedToBattlefield
            | Effect::ReturnChosenLinkedToBattlefield { .. }
            | Effect::CreateTokenFromLinked { .. }
            | Effect::MayRemoveCountersSelfCreateTokens { .. }
            | Effect::MayExileTokensCreatedWithThisForCounters { .. }
            | Effect::ExileSourceWithCounters { .. }
            | Effect::ExileEventFromGraveyardWithCounters { .. }
            | Effect::ExileEventCardFromGraveyard
            | Effect::ExileAllButBottom { .. }
            | Effect::ActivateOnlyIf { .. }
            | Effect::ExileTargetsWithCounters { .. }
            | Effect::CountersInExile { .. }
            | Effect::GainSuspend { .. }
            | Effect::PlayRemembered { .. }
            | Effect::InsteadOfGraveyard { .. }
            | Effect::PutInLibrary { .. }
            | Effect::WishFromOutside { .. }
            | Effect::LinkRemembered
            | Effect::HoldRemembered(_)
            | Effect::HoldRememberedWhereFound
            | Effect::RevealTwoFromOutside { .. }
            | Effect::NameOf { .. }
            | Effect::ExileNamed { .. }
            | Effect::RemoveCountersFromChosenExile { .. }
            | Effect::MoveSourceToOwnerGraveyard
            | Effect::MoveRemembered(_)
            | Effect::GrantAboutRemembered { .. }
            | Effect::LinkPermanent { .. }
            | Effect::EachPlayerGraveyardToBattlefield { .. }
            | Effect::EachPlayerMayPutFromHandOntoBattlefieldRepeatUntilNone { .. }
            | Effect::TawnossCoffinExile
            | Effect::ReturnTawnossCoffinExile
            | Effect::TakklemaggotDeath
            | Effect::MeldWithNamed { .. }
            | Effect::MergeMutatingSpell
            | Effect::DungeonDrawThree
            | Effect::DungeonSacrificeThree
            | Effect::DungeonExileTwo
            | Effect::DungeonTax { .. }
            | Effect::VentureIntoTheDungeon
            | Effect::VentureIntoUndercity
            | Effect::DungeonThroneOfTheDeadThree
            | Effect::RevealHand { .. }
            | Effect::RevealRandomFromHand { .. }
            | Effect::DiscardRevealedThisWay
            | Effect::DiscardMatching { .. }
            | Effect::DiscardRandomMatching { .. }
            | Effect::DestroyEachUnlessAnyPlayerPaysLife { .. }
            | Effect::FlipCoinsDamageTailsRepeatUntilBothHeads { .. }
            | Effect::FlipCoinLifeExchangeRepeat { .. }
            | Effect::DiscardUpToForPlayers { .. }
            | Effect::ChangeTargetToPlayerIfTargetsYou
            | Effect::TargetDamagedCreaturesCantRegenerateThisTurn
            | Effect::ExileCreaturesDamagedByTargetIfTheyDieThisTurn
            | Effect::SwapBlockers
            | Effect::DealDamageToEachOpponentAndPlaneswalkerDamagedThisGame { .. }
            | Effect::RaidingParty
            | Effect::PreventNextDamageFromTarget { .. }
            | Effect::TargetPlayersCreaturesDontUntapNextUntap
            | Effect::CreaturesDontUntapDuringTargetPlayersNextUntap
            | Effect::AddManaAmountFor { .. }
            | Effect::ExchangeControlOfEventAndTarget
            | Effect::ExchangeControlOfSourceAndTarget
            | Effect::UnattachAllEquipmentFromTarget
            | Effect::SkipNextCombatPhase { .. }
            | Effect::SkipNext { .. }
            | Effect::ChoosePhaseToSkipThisTurn
            | Effect::FlipCoinsUntilLossOrStopCumulative
            | Effect::AttachedGainControlBy { .. }
            | Effect::RevealTopPlayerMayPutOntoBattlefield { .. }
            | Effect::RevealUntilLandDealDamage { .. }
            | Effect::SacrificeSelf
            | Effect::SacrificeGrantor
            | Effect::Hideaway(_)
            | Effect::LookAtTopExileFaceDown { .. }
            | Effect::ExileTopFaceDownLinked
            | Effect::ExileChosenFromHandWithSource(_)
            | Effect::ExileChosenFromHandWithSourceAndCast(_)
            | Effect::MayPlayLinkedExile
            | Effect::MayCopyCastLinkedExile
            | Effect::CastParadigmCopy
            | Effect::ReturnLinkedExile { .. }
            | Effect::SacrificeObject { .. }
            | Effect::AtNextUpkeepPrinted { .. }
            | Effect::PayManaOrLose { .. }
            | Effect::CreateEmblem { .. }
            | Effect::Paradigm
            | Effect::BecomeMonarch(_)
            | Effect::TakeInitiative(_)
            | Effect::IncreaseSpeed
            | Effect::OptionalBasicLandSearchFor { .. }
            | Effect::SearchLibraryOf { .. }
            | Effect::SearchLibraryUpTo { .. }
            | Effect::SearchOpponentSplits { .. }
            | Effect::RevealLibrarySearch { .. }
            | Effect::PlayersWhoCastRevealedNameThisTurnLoseLife { .. }
            | Effect::ModifyFilter { .. }
            | Effect::RemoveAllCountersFilter { .. }
            | Effect::PutTargetOnTopOfLibrary
            | Effect::PumpFilter { .. }
            | Effect::PumpFilterPerKeyword { .. }
            | Effect::ProtectionFromChosenColor { .. }
            | Effect::Regenerate { .. }
            | Effect::PumpTarget { .. }
            | Effect::PumpEventObject { .. }
            | Effect::Madness
            | Effect::MiracleTrigger
            | Effect::SuspendCountdown
            | Effect::CastSuspended
            | Effect::CastRebounding
            | Effect::PumpTargetSlot { .. }
            | Effect::TapTargetSlot(_)
            | Effect::UntapTargetSlot(_)
            | Effect::CreateTokenCopy { .. }
            | Effect::CreateTokenCopyOfDeparted { .. }
            | Effect::ChooseAndCreateTokenCopy { .. }
            | Effect::BecomeCopy { .. }
            | Effect::BecomeCopyUntilYourNextTurn { .. }
            | Effect::BecomeCopyWhile { .. }
            | Effect::CopySpellOrAbility { .. }
            | Effect::RollDice { .. }
            | Effect::RollDiceEx { .. }
            | Effect::GrantProtectionFromChosenColorUntilEot { .. }
            | Effect::PutNinjutsuOntoBattlefield
            | Effect::Myriad
            | Effect::ExertSource
            | Effect::ManifestTop { .. }
            | Effect::ManifestDread
            | Effect::TurnFaceUp { .. }
            | Effect::Bolster(_)
            | Effect::Plot { .. }
            | Effect::PlotTop { .. }
            | Effect::Backup { .. }
            | Effect::BecomeRenowned(_)
            | Effect::SolveSource
            | Effect::HarnessSource
            | Effect::PrepareAll(_)
            | Effect::SoulbondPair { .. }
            | Effect::DeliverGift(_)
            | Effect::Incubate { .. }
            | Effect::Exploit
            | Effect::ReturnCraftedTransformed
            | Effect::ExileWarped
            | Effect::Monstrosity(_)
            | Effect::Suspect { .. }
            | Effect::Unsuspect { .. }
            | Effect::RingTemptsYou
            | Effect::Firebend(_)
            | Effect::Mobilize(_)
            | Effect::Detain { .. }
            | Effect::DetainFilter { .. }
            | Effect::Endure(_)
            | Effect::AdditionalCombatPhase { .. }
            | Effect::AwakenLand { .. }
            | Effect::Cipher
            | Effect::CipherCastEncoded
            | Effect::Champion { .. }
            | Effect::ReturnChampioned
            | Effect::Vote { .. }
            | Effect::ReduceNextSpellCost { .. }
            | Effect::Play { .. }
            | Effect::CreateTokenSized { .. }
            | Effect::PutCountersDivided { .. }
            | Effect::MoveAndModify { .. }
            | Effect::PutCounterChoice { .. }
            | Effect::AnotherCounterOfEachKind { .. }
            | Effect::PutEachCounterKindFromSource { .. }
            | Effect::AttachSlot { .. }
            | Effect::SacrificeAnyNumber { .. }
            | Effect::PutOntoBattlefieldAttached { .. }
            | Effect::CreateTokenAttached { .. }
            | Effect::PutOntoBattlefieldAttacking { .. }
            | Effect::SearchLibraryDistinctNames { .. }
            | Effect::AttachChosen { .. }
            | Effect::DiscardDefined { .. }
            | Effect::PutCountersOnChosenControlled { .. }
            | Effect::Empower { .. }
            | Effect::PutAllCountersFrom { .. }
            | Effect::PutAllCountersFromIntoFound { .. }
            | Effect::DoublePT { .. }
            | Effect::ChooseBasicLandType
            | Effect::ChooseNonbasicLandType
            | Effect::BecomeChosenBasicLandType { .. }
            | Effect::CounterEventSpellOrAbility
            | Effect::CounterTargetSpellTo(_)
            | Effect::CounterAll { .. }
            | Effect::ExileAllSpells(_)
            | Effect::SacrificeAndReturnTogether
            | Effect::DelayedManaAnyColorAtNextMain
            | Effect::PutSourceOnBottomOfLibrary
            | Effect::DestroyTargetAndSameName { .. }
            | Effect::DestroyAllAttachedToTarget { .. }
            | Effect::GainControlLtbAttached { .. }
            | Effect::BecomesBlocked(_)
            | Effect::Demonstrate
            | Effect::Ripple(_)
            | Effect::ReturnDelayedExileToGraveyard
            | Effect::SacrificeDelayedObjects
            | Effect::ReturnDelayedObjectsToBattlefield { .. }
            | Effect::GrantActivatedAbilitiesWhenTargetCast { .. }
            | Effect::PlayersChooseMode(_)
            | Effect::AddCounterDamagedObject { .. }
            | Effect::ShuffleDamagedObjectIntoLibrary
            | Effect::DealDamageToEventSourceOrController { .. }
            | Effect::RedirectNextDamageTo { .. }
            | Effect::MeldPair { .. }
            | Effect::BecomeAura { .. }
            | Effect::SetDynamicPT { .. }
            | Effect::Unattach { .. }
            | Effect::AttachObject { .. }
            | Effect::MoveAllAttachments { .. }
            | Effect::AttachLtbAttachments { .. } => (NONE, NONE),
            Effect::AnyPlayerMayPayManaAmount {
                on_payment: false,
                effects,
                ..
            }
            | Effect::AnyPlayerMayPayCost {
                on_payment: false,
                effects,
                ..
            } => (NONE, effects),
            Effect::VoteObjects { if_no_votes, .. } => (NONE, if_no_votes),
            Effect::SetState { if_cant, .. } => (NONE, if_cant),
        }
    }

    /// Whether carrying this out can create a token of its own making; what an
    /// effect holds is asked for itself.
    ///
    /// An offer to create other tokens instead is made only where this is true
    /// ([`crate::ReplacementRule::MayCreateTokensInstead`]).
    #[must_use]
    pub const fn creates_a_token(&self) -> bool {
        matches!(
            self,
            Effect::Amass { .. }
                | Effect::ChooseAndCreateTokenCopy { .. }
                | Effect::CreateCopyOfEachRemembered
                | Effect::CreateToken { .. }
                | Effect::CreateTokenAttached { .. }
                | Effect::CreateTokenAttacking { .. }
                | Effect::CreateTokenCopiesOfGraveyard { .. }
                | Effect::CreateTokenCopy { .. }
                | Effect::CreateTokenCopyOf { .. }
                | Effect::CreateTokenCopyOfDeparted { .. }
                | Effect::CreateTokenCopyOfEquipped { .. }
                | Effect::CreateTokenCopyOfFirstToken
                | Effect::CreateTokenCopyOfSource { .. }
                | Effect::CreateTokenCopyOfTarget { .. }
                | Effect::CreateTokenForTargetController { .. }
                | Effect::CreateTokenFromLinked { .. }
                | Effect::CreateTokenModified { .. }
                | Effect::CreateTokenN { .. }
                | Effect::CreateTokenPtPerCount { .. }
                | Effect::CreateTokenSized { .. }
                | Effect::CreateTokenThenAttachSelf { .. }
                | Effect::CreateTokenThenCounters { .. }
                | Effect::CreateTokensFor { .. }
                | Effect::DeliverGift(_)
                | Effect::Empower { .. }
                | Effect::EmpowerJace { .. }
                | Effect::Endure(_)
                | Effect::ExileTargetsCreateTokens { .. }
                | Effect::Fabricate { .. }
                | Effect::Incubate { .. }
                | Effect::MayRemoveCountersSelfCreateTokens { .. }
                | Effect::Mobilize(_)
                | Effect::Myriad
                | Effect::Populate
                | Effect::Recruit { .. }
        )
    }

    /// Every effect reachable from this one, itself included, depth first.
    ///
    /// The walk [`Self::branches`] exists for. `seen` is what a caller holds
    /// against a floor: a probe reporting nought over a pool is only news
    /// once it says how much it read to get there.
    pub fn walk(
        effects: &'static [Effect],
        seen: &mut usize,
        visit: &mut impl FnMut(&'static Effect),
    ) {
        for effect in effects {
            *seen += 1;
            visit(effect);
            if let Effect::Vote { options, .. } = effect {
                for opt in *options {
                    Self::walk(opt.effects, seen, visit);
                }
            } else if let Effect::PlayersChooseMode(choice) = effect {
                for branch in choice.branches {
                    Self::walk(branch, seen, visit);
                }
            } else if let Effect::SecretChooseNumbers(spec) = effect {
                Self::walk(spec.on_each, seen, visit);
                Self::walk(spec.on_highest, seen, visit);
                Self::walk(spec.on_lowest, seen, visit);
                Self::walk(spec.on_not_lowest, seen, visit);
                Self::walk(spec.on_matched, seen, visit);
                Self::walk(spec.on_unmatched, seen, visit);
            } else if let Effect::AddMana {
                restriction:
                    Some(super::ManaRestriction {
                        rider: super::SpendRider::Effects(on_spent),
                        ..
                    }),
                ..
            } = effect
            {
                Self::walk(on_spent, seen, visit);
            }
            let (then, otherwise) = effect.branches();
            Self::walk(then, seen, visit);
            Self::walk(otherwise, seen, visit);
        }
    }
}

impl Effect {
    /// Whether `effects` is cumulative upkeep's body as cards and the readers
    /// write it (CR 702.24a): an age counter, then a payment per age counter
    /// or the source is sacrificed. `Filter::HasCumulativeUpkeep` and mana
    /// spendable only on cumulative upkeep (`ManaUse::CumulativeUpkeep`)
    /// both ask this, so the two never disagree about which abilities count.
    #[must_use]
    pub fn is_cumulative_upkeep(effects: &[Effect]) -> bool {
        let sacrifice = |effects: &[Effect]| matches!(effects, [Effect::SacrificeSelf]);
        matches!(
            effects,
            [
                Effect::AddCounter {
                    kind: crate::counters::AGE,
                    amount: Amount::Fixed(1),
                },
                payment,
            ] if match payment {
                Effect::PlayerMayPayOr { effect, .. }
                | Effect::PlayerMayPayLifeOr { effect, .. } => {
                    matches!(effect, Effect::SacrificeSelf)
                }
                Effect::PlayerMayPayManaAndLifeEachThenElse { paid, unpaid, .. }
                | Effect::PlayerMayPayManaEachThenElse { paid, unpaid, .. } => {
                    paid.is_empty() && sacrifice(unpaid)
                }
                _ => false,
            }
        )
    }
}
