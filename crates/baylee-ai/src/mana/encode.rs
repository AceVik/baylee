//! The tokens of a row (`baylee_mana_net::shape2`) as they are read off a
//! seat's view: the demand token, the context and a candidate's input
//! fields. The labeler (`baylee_train::mana4`) and the runtime
//! ([`super::Engine`]) both write them with these functions.
use baylee_core::mana::{ManaCost, ManaSymbol};
use baylee_core::types::TypeSet;
use baylee_mana_net::shape2::{CLASSES, CONTEXT, DEMAND_FEATURES};
use baylee_mana_net::{net2, net3};
use baylee_view::{Phase, PlayerView};

/// `value` as a byte, 255 where it does not fit.
pub fn byte(value: impl TryInto<u8>) -> u8 {
    value.try_into().unwrap_or(u8::MAX)
}

/// A signed change as a byte: plus 128, clamped.
#[must_use]
pub fn offset(value: i32) -> u8 {
    byte((value + 128).clamp(0, 255))
}

/// A cost as eleven counts: pips W U B R G C, generic, hybrid (two-or-colour
/// included), Phyrexian, X, snow.
#[must_use]
pub fn cost_features(cost: &ManaCost) -> [u8; 11] {
    let mut out = [0_u32; 11];
    for symbol in cost.symbols() {
        match symbol {
            ManaSymbol::White => out[0] += 1,
            ManaSymbol::Blue => out[1] += 1,
            ManaSymbol::Black => out[2] += 1,
            ManaSymbol::Red => out[3] += 1,
            ManaSymbol::Green => out[4] += 1,
            ManaSymbol::Colorless => out[5] += 1,
            ManaSymbol::Generic(n) => out[6] += n,
            ManaSymbol::Hybrid(_) | ManaSymbol::TwoOrColor(_) => out[7] += 1,
            ManaSymbol::Phyrexian(_) | ManaSymbol::HybridPhyrexian(_) => out[8] += 1,
            ManaSymbol::Variable(_) => out[9] += 1,
            ManaSymbol::Snow => out[10] += 1,
            ManaSymbol::HalfGeneric | ManaSymbol::Infinite => {}
        }
    }
    out.map(byte)
}

/// One thing a payment may leave payable.
#[derive(Clone, Debug)]
pub struct Demand {
    /// 1 the spell being paid, 2 another card, 3 an ability.
    pub kind: u8,
    /// Its mana cost, where one is known.
    pub cost: Option<baylee_core::mana::ManaCost>,
    /// A card's mana value.
    pub mana_value: u32,
    /// A card's types.
    pub types: TypeSet,
    /// An ability's own class, where its permanent is one.
    pub class: Option<usize>,
    /// An ability's source: 1 a land, 2 a creature, 3 anything else; 0 for a card.
    pub source_kind: u8,
    /// An ability that costs no mana: its cost is the tap or other costs alone.
    pub tap_only: bool,
    /// Legal targets, clipped at 3. The census does not read them yet: 0.
    pub targets: u8,
}

impl Demand {
    /// The demand's token (`demand_columns` of the shard layout).
    #[must_use]
    pub fn features(&self) -> [u8; DEMAND_FEATURES] {
        let mut out = [0; DEMAND_FEATURES];
        out[0] = self.kind;
        if let Some(cost) = &self.cost {
            out[1..12].copy_from_slice(&cost_features(cost));
            out[12] = 1;
        }
        out[13] = byte(self.mana_value);
        out[14] = u8::from(self.types.contains(TypeSet::INSTANT));
        out[15] = u8::from(self.types.contains(TypeSet::CREATURE));
        out[16] = u8::from(self.types.contains(TypeSet::SORCERY));
        out[17] = self.class.map_or(0, |class| byte(class + 1));
        out[18] = self.source_kind;
        out[19] = u8::from(self.tap_only);
        out[20] = self.targets.min(3);
        out
    }
}

/// What a payment leaves, as one answer: the static function's or the walk's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fields {
    /// Bit `s`: demand slot `s` stays payable.
    pub pay: u16,
    /// Bit of the pair `a < b` of the first eight cards.
    pub pair: u32,
    /// Creatures kept.
    pub creatures: i32,
    /// Their power.
    pub power: i32,
    /// The seat's life after the taps, less before them.
    pub life: i32,
    /// Its permanents after the taps, less before them.
    pub permanents: i32,
}

/// The context of a situation, read off the seat's own view. `format` is the
/// game's format as the record names it (`FormatId` as a number); the view
/// does not carry it.
#[must_use]
pub fn context(
    view: &PlayerView,
    format: u8,
    classes: usize,
    demands: usize,
    candidates: usize,
) -> [u8; CONTEXT] {
    let actor = view.decision_player.unwrap_or(view.seat);
    let own = view.seat(actor);
    let pool = own.map_or_default(|seat| seat.mana_pool);
    let mut out = [0; CONTEXT];
    out[0] = match view.phase {
        Phase::Beginning => 0,
        Phase::FirstMain => 1,
        Phase::Combat => 2,
        Phase::SecondMain => 3,
        Phase::Ending => 4,
    };
    out[1] = u8::from(view.is_active(actor));
    out[2] = byte(view.seats.len());
    out[3] = byte(view.turn);
    out[4] = byte(own.map_or(0, |seat| seat.life.max(0)));
    out[5] = byte(
        view.seats
            .iter()
            .filter(|seat| seat.player != actor)
            .map(|seat| seat.life.max(0))
            .min()
            .unwrap_or(0),
    );
    out[6] = byte(view.hand.len());
    out[7] = byte(view.stack.len());
    for (slot, floating) in out[8..14].iter_mut().zip([
        pool.white,
        pool.blue,
        pool.black,
        pool.red,
        pool.green,
        pool.colorless,
    ]) {
        *slot = byte(floating);
    }
    out[14] = byte(classes);
    out[15] = byte(demands);
    out[16] = byte(candidates);
    out[17] = format;
    out[18] = byte(view.step as u8);
    out[19] = byte(own.map_or(0, |seat| seat.library_count));
    // Creatures that can attack the seat: every opposing creature, except
    // that on the opponent's own turn one that is tapped or summoning sick
    // cannot. And the seat's own untapped creatures, its blockers.
    let creature = |object: &baylee_view::PublicObject| {
        object.types.contains(TypeSet::CREATURE)
            && !object
                .status
                .contains(baylee_view::ObjectStatus::PHASED_OUT)
    };
    let power = |object: &baylee_view::PublicObject| {
        u32::from(object.power.unwrap_or(0).max(0).unsigned_abs())
    };
    let (mut attackers, mut attack_power, mut blockers, mut block_power) =
        (0_u32, 0_u32, 0_u32, 0_u32);
    for object in view.battlefield.iter().filter(|object| creature(object)) {
        let tapped = object.status.contains(baylee_view::ObjectStatus::TAPPED);
        if object.controller == actor {
            if !tapped {
                blockers += 1;
                block_power += power(object);
            }
        } else if view.is_active(actor) || !(tapped || object.summoning_sick) {
            attackers += 1;
            attack_power += power(object);
        }
    }
    out[20] = byte(attackers);
    out[21] = byte(attack_power);
    out[22] = byte(blockers);
    out[23] = byte(block_power);
    out
}

/// A candidate as the net reads it: the taps per class, how many of them are
/// priced, whether it is the planner's own, and the static answer. The clamps
/// are the row's (`baylee_train::mana4::Candidate::bytes` writes the same
/// bytes from the same values).
#[must_use]
pub fn candidate_input(
    used: &[u16],
    priced: u16,
    planner: bool,
    statik: &Fields,
) -> net2::Candidate {
    let mut out = net2::Candidate {
        used: [0; CLASSES],
        taps: byte(used.iter().map(|&used| u32::from(used)).sum::<u32>()),
        priced: byte(priced),
        planner,
        pay: statik.pay,
        pair: statik.pair,
        creatures: byte(statik.creatures.max(0)),
        power: byte(statik.power.max(0)),
        life: offset(statik.life),
        permanents: offset(statik.permanents),
    };
    for (slot, &used) in out.used.iter_mut().zip(used) {
        *slot = byte(used);
    }
    out
}

/// A candidate as a v3 net reads it at the table (the **serve** inputs): the v2
/// candidate with the pay bits the static function answers once the spell has
/// resolved (`statik_after.pay`, from `StaticInput::new_after`), the static mana
/// left (`static_left`, [`super::static_left`] of the class amounts after), and
/// riders and mana later 0: neither has a static reading yet (see
/// `shape3::serve_inputs`, which reads the same bytes off a census row).
#[must_use]
pub fn candidate_input3(
    used: &[u16],
    priced: u16,
    planner: bool,
    statik: &Fields,
    statik_after: &Fields,
    static_left: i32,
) -> net3::Candidate {
    let v2 = candidate_input(used, priced, planner, statik);
    net3::Candidate {
        used: v2.used,
        taps: v2.taps,
        priced: v2.priced,
        planner: v2.planner,
        pay: statik_after.pay,
        pair: v2.pair,
        creatures: v2.creatures,
        power: v2.power,
        life: v2.life,
        permanents: v2.permanents,
        left: byte(static_left.max(0)),
        riders: 0,
        future: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_v3_candidate_is_the_v2_one_with_the_pay_bits_after_and_the_mana_left() {
        let before = Fields {
            pay: 0b10,
            pair: 3,
            creatures: 2,
            ..Fields::default()
        };
        let after = Fields {
            pay: 0b110,
            ..before
        };
        let v2 = candidate_input(&[1, 2], 1, true, &before);
        let v3 = candidate_input3(&[1, 2], 1, true, &before, &after, 7);
        assert_eq!((v3.pay, v3.left, v3.riders, v3.future), (0b110, 7, 0, 0));
        assert_eq!(
            (v3.taps, v3.priced, v3.pair, v3.creatures),
            (v2.taps, v2.priced, v2.pair, v2.creatures)
        );
        assert!(v3.planner && v3.used == v2.used);
        // A negative estimate is no mana.
        assert_eq!(candidate_input3(&[], 0, false, &before, &after, -3).left, 0);
    }

    #[test]
    fn a_cost_counts_its_symbols() {
        let cost: ManaCost = "{2}{U}{U}".parse().unwrap();
        assert_eq!(cost_features(&cost), [0, 2, 0, 0, 0, 0, 2, 0, 0, 0, 0]);
    }
}
