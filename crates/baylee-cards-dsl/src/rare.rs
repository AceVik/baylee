//! The parts of a face that few cards print, kept beside the face.
//!
//! A cost is 112 bytes, and a face can print some thirty kinds of it that
//! are not its mana cost. Inside [`FaceDef`] they made every face 3.7 kB, of
//! which a plain card fills none: 113 of the 152 MB the pool's tables took,
//! in every engine process and, twice over, in the browser's memory. About
//! one face in thirty prints any, so the face holds a reference to them, and
//! all the others share [`NOTHING`].
//!
//! A reader need not know: `face.flashback` finds the field through `Deref`,
//! and `face!(flashback = …)` sorts it here by itself. A new field belongs
//! here when it is wide (a cost, a [`TargetReq`](crate::TargetReq)) and few
//! cards print it. It then takes an arm in `__face!` too, which
//! `every_rare_part_is_sorted_by_the_face_macro` asks for.

use crate::cost::{Cost, CostReduction};
use crate::{BeholdOrPay, Emerge, Escape, FaceDef, ManaCost, ModesInstead, Prototype, TargetReq};

/// What few faces print, each `None` where the face does not.
#[derive(Clone, Copy, PartialEq, Eq, Debug, crate::Parts)]
pub struct FaceRare {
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
    pub buyback: Option<Cost>,
    /// Replaces the first target requirement when kicker is paid. Such
    /// spells offer ordinary and kicked casts with their complete prices.
    pub kicked_targets: Option<TargetReq>,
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
    /// cost uses [`ManaCost::ZERO`] here and [`FaceDef::flashback_parts`] below.
    pub flashback: Option<ManaCost>,
    /// Beam me up: graveyard alternative mana cost plus returning a creature.
    /// The spell is exiled whenever it leaves the stack after paying this cost.
    pub beam_me_up: Option<ManaCost>,
    /// A conditional cost reduction printed on the card.
    pub cost_reduction: Option<CostReduction>,
    /// Dash (CR 702.109a): the card may be cast for this cost rather than
    /// its mana cost; if it was, the permanent it becomes has haste and
    /// returns to its owner's hand at the beginning of the next end step.
    /// Mana only, as every printed dash cost is.
    pub dash: Option<ManaCost>,
    /// Blitz (CR 702.152a): the card may be cast for this cost rather than
    /// its mana cost; if it was, the permanent it becomes has haste,
    /// "When this permanent dies, draw a card", and is sacrificed at the
    /// beginning of the next end step.
    pub blitz: Option<Cost>,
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
    /// Bestow cost to cast this card as an Aura enchantment with enchant creature (CR 702.103).
    pub bestow: Option<Cost>,
    /// Mutate cost to cast this creature spell merging with a non-Human creature you own (CR 702.140).
    pub mutate: Option<ManaCost>,
    /// Entwine cost to choose all modes of this modal spell (CR 702.42).
    pub entwine: Option<Cost>,
    /// How many modes are chosen instead of the printed count while a
    /// condition holds.
    pub modes_instead: Option<ModesInstead>,
    /// Madness (CR 702.35): discard this card into exile instead, then its
    /// owner may cast it for this cost as that triggered ability resolves.
    pub madness: Option<Cost>,
    /// Emerge (CR 702.119a–b): alternative cost sacrificing a matching
    /// permanent and reducing generic mana by its mana value.
    pub emerge: Option<Emerge>,
    /// Squad (CR 702.157a–b): optional repeatable additional cost; when this
    /// creature enters, create a token copy of it for each time paid.
    pub squad: Option<Cost>,
    /// Offspring (CR 702.175a–b): optional additional cost; when this permanent
    /// enters, create a 1/1 token copy of it if paid.
    pub offspring: Option<Cost>,
    /// Plot (CR 702.170a–f): sorcery-speed special action from hand paying this
    /// cost to exile the card face up as plotted; on any later turn its owner
    /// may cast it from exile as a sorcery without paying its mana cost.
    pub plot: Option<ManaCost>,
    /// Impending N—[cost] (CR 702.176a): alternative cost `(N, cost)`; when
    /// paid, enters with `N` time counters, is not a creature while it has a
    /// time counter on it, and removes a time counter at the beginning of each
    /// of your end steps.
    pub impending: Option<(u8, ManaCost)>,
    /// Warp (CR 702.185a–b): alternative cost to cast this card from your hand;
    /// if its warp cost was paid, exile the permanent this spell becomes at the
    /// beginning of the next end step, and its owner may cast it from exile on
    /// a later turn.
    pub warp: Option<Cost>,
    /// Mayhem [cost] (`CR 702.187a`): alternative cost to cast this card from
    /// its owner's graveyard if that player discarded this exact graveyard
    /// incarnation this turn. Timing rules still apply, and the spell is not
    /// exiled when it leaves the stack.
    pub mayhem: Option<ManaCost>,
    /// Non-kicker optional additional spell cost (`"As an additional cost to
    /// cast this spell, you may [cost]"`, CR 118.8b). Distinct from
    /// [`FaceDef::additional_costs`] so paying it sets
    /// [`crate::Condition::OptionalCostPaid`] without kicking the spell or
    /// triggering kicker synergies.
    pub optional_cost: Option<Cost>,
}

impl FaceRare {
    /// None of them.
    pub const NONE: Self = Self {
        prototype: None,
        disguise: None,
        replicate: None,
        multikicker: None,
        buyback: None,
        kicked_targets: None,
        foretell: None,
        miracle: None,
        flashback: None,
        beam_me_up: None,
        cost_reduction: None,
        dash: None,
        blitz: None,
        escape: None,
        freerunning: None,
        behold_or_pay: None,
        morph: None,
        megamorph: None,
        bestow: None,
        mutate: None,
        entwine: None,
        modes_instead: None,
        madness: None,
        emerge: None,
        squad: None,
        offspring: None,
        plot: None,
        impending: None,
        warp: None,
        mayhem: None,
        optional_cost: None,
    };
}

/// What the faces that print none of it share.
///
/// A `static` and not a constant: a constant behind a reference is written
/// out again by every crate and every codegen unit that names it, which for
/// the pool's crates was 45 MB of zeros.
pub static NOTHING: FaceRare = FaceRare::NONE;

impl core::ops::Deref for FaceDef {
    type Target = FaceRare;

    fn deref(&self) -> &FaceRare {
        self.rare
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::face;

    /// A face that prints nothing rare holds the shared address, so it costs
    /// the pool one reference. One that prints some keeps the rest of it.
    #[test]
    fn a_face_without_rare_parts_shares_the_empty_ones() {
        static PLAIN: FaceDef = face!(name = "Plain", power = Some(1));
        static MORPH: FaceDef = face!(
            name = "Morph",
            morph = Some(ManaCost::parse("{3}")),
            power = Some(2),
        );
        assert!(core::ptr::eq(PLAIN.rare, &raw const NOTHING));
        assert!(core::ptr::eq(FaceDef::DEFAULT.rare, &raw const NOTHING));
        assert_eq!(PLAIN.power, Some(1));
        assert_eq!(MORPH.morph, Some(ManaCost::parse("{3}")));
        assert_eq!(MORPH.flashback, None);
        assert_eq!((MORPH.name, MORPH.power), ("Morph", Some(2)));
    }

    /// What a face costs, thirty thousand times over: every engine process
    /// holds the pool, and the browser holds it twice. A field that breaks
    /// this belongs in [`FaceRare`] if it is wide and few cards print it.
    #[test]
    fn a_face_stays_small() {
        assert!(
            size_of::<FaceDef>() <= 352,
            "a face is {} bytes",
            size_of::<FaceDef>()
        );
    }

    /// `__face!` has to know the name of every rare part: one it does not
    /// know it takes for a field of the face, which then does not compile.
    /// This names them all without `..`, so a new one fails here until it is
    /// written below, and below until it has its arm.
    #[test]
    fn every_rare_part_is_sorted_by_the_face_macro() {
        let FaceRare {
            prototype: _,
            disguise: _,
            replicate: _,
            multikicker: _,
            buyback: _,
            kicked_targets: _,
            foretell: _,
            miracle: _,
            flashback: _,
            beam_me_up: _,
            cost_reduction: _,
            dash: _,
            blitz: _,
            escape: _,
            freerunning: _,
            behold_or_pay: _,
            morph: _,
            megamorph: _,
            bestow: _,
            mutate: _,
            entwine: _,
            modes_instead: _,
            madness: _,
            emerge: _,
            squad: _,
            offspring: _,
            plot: _,
            impending: _,
            warp: _,
            mayhem: _,
            optional_cost: _,
        } = face!(
            prototype = None,
            disguise = None,
            replicate = None,
            multikicker = None,
            buyback = None,
            kicked_targets = None,
            foretell = None,
            miracle = None,
            flashback = None,
            beam_me_up = None,
            cost_reduction = None,
            dash = None,
            blitz = None,
            escape = None,
            freerunning = None,
            behold_or_pay = None,
            morph = None,
            megamorph = None,
            bestow = None,
            mutate = None,
            entwine = None,
            modes_instead = None,
            madness = None,
            emerge = None,
            squad = None,
            offspring = None,
            plot = None,
            impending = None,
            warp = None,
            mayhem = None,
            optional_cost = None,
        )
        .rare;
    }
}
