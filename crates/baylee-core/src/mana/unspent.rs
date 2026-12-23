//! Losing unspent mana where an effect lets some of it stay or makes it
//! another type instead (CR 106.4, 500.5, 614.1a).

use super::{ManaColor, ManaFlags, ManaPool, RestrictedMana};

impl ManaPool {
    /// Unspent mana of one type, or of every type, whatever it may be spent
    /// on.
    #[must_use]
    pub fn unspent(&self, color: Option<ManaColor>) -> u64 {
        let Some(color) = color else {
            return self.total();
        };
        let restricted = self.restricted.iter().filter(|r| r.color == color);
        u64::from(self.available(color)) + restricted.map(|r| u64::from(r.amount)).sum::<u64>()
    }

    /// The player would lose their unspent mana. Mana of a type in `stays`
    /// is not lost, and neither is mana that keeps itself
    /// ([`ManaFlags::NO_EMPTY`]) as a step or phase ends (`step_ends`). What
    /// would be lost becomes `becomes` instead, if that is a type: the same
    /// mana from the same source, with what it may be spent on and what
    /// spending it does.
    pub fn lose_unspent(&mut self, step_ends: bool, stays: [bool; 6], becomes: Option<ManaColor>) {
        let kept = |unit: &RestrictedMana| {
            stays[unit.color.index()] || (step_ends && unit.flags.contains(ManaFlags::NO_EMPTY))
        };
        // `plain` and `snow` count the mana with riders too.
        let mut held = [0_u32; 6];
        let mut held_snow = [0_u32; 6];
        for unit in self.ridden.iter().filter(|unit| kept(unit)) {
            held[unit.color.index()] += u32::from(unit.amount);
            if unit.flags.contains(ManaFlags::SNOW) {
                held_snow[unit.color.index()] += u32::from(unit.amount);
            }
        }
        let (mut moved, mut moved_snow) = (0_u32, 0_u32);
        for color in (0..6).filter(|&color| !stays[color]) {
            moved = moved.saturating_add(self.plain[color] - held[color]);
            moved_snow = moved_snow.saturating_add(self.snow[color] - held_snow[color]);
            self.plain[color] = held[color];
            self.snow[color] = held_snow[color];
        }
        if let Some(to) = becomes {
            let to_index = to.index();
            self.plain[to_index] = self.plain[to_index].saturating_add(moved);
            self.snow[to_index] = self.snow[to_index].saturating_add(moved_snow);
            for unit in self.ridden.iter_mut().chain(&mut self.restricted) {
                if !kept(unit) {
                    unit.color = to;
                }
            }
        } else {
            self.ridden.retain(&kept);
            self.restricted.retain(&kept);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mana::RestrictionId;

    const RED: usize = ManaColor::Red.index();

    fn unit(color: ManaColor, amount: u16, flags: ManaFlags) -> RestrictedMana {
        RestrictedMana {
            color,
            amount,
            flags,
            restriction: RestrictionId(7),
        }
    }

    fn pool() -> ManaPool {
        let mut pool = ManaPool::new();
        pool.add(ManaColor::Red, 2);
        pool.add_snow(ManaColor::Green, 1);
        pool.restricted
            .push(unit(ManaColor::Blue, 3, ManaFlags::NONE));
        pool.ridden
            .push(unit(ManaColor::Green, 1, ManaFlags::NO_EMPTY));
        pool.plain[ManaColor::Green.index()] += 1;
        pool
    }

    #[test]
    fn nothing_in_the_way_is_the_ordinary_loss() {
        let (mut lost, mut emptied) = (pool(), pool());
        lost.lose_unspent(true, [false; 6], None);
        emptied.empty_at_step_end();
        assert_eq!(lost, emptied);
        let mut lost = pool();
        lost.lose_unspent(false, [false; 6], None);
        assert_eq!(lost, ManaPool::new());
    }

    #[test]
    fn mana_of_one_type_stays() {
        let mut pool = pool();
        let mut stays = [false; 6];
        stays[RED] = true;
        pool.lose_unspent(true, stays, None);
        assert_eq!(pool.unspent(Some(ManaColor::Red)), 2);
        assert_eq!(pool.unspent(Some(ManaColor::Green)), 1, "it keeps itself");
        assert_eq!(pool.unspent(None), 3);
        assert_eq!(pool.snow_total(), 0);
    }

    #[test]
    fn what_would_be_lost_becomes_another_type() {
        let mut pool = pool();
        let mut stays = [false; 6];
        stays[RED] = true;
        pool.lose_unspent(true, stays, Some(ManaColor::Colorless));
        assert_eq!(pool.unspent(Some(ManaColor::Red)), 2);
        assert_eq!(pool.unspent(Some(ManaColor::Green)), 1);
        assert_eq!(pool.available(ManaColor::Colorless), 1);
        assert_eq!(pool.snow_total(), 1, "from the same source");
        assert_eq!(
            pool.restricted,
            [unit(ManaColor::Colorless, 3, ManaFlags::NONE)],
            "with the same restriction"
        );
        let before = pool.clone();
        pool.lose_unspent(true, stays, Some(ManaColor::Colorless));
        assert_eq!(pool, before, "colorless mana becomes colorless");
    }
}
