//! Which kind of controller is in hand, as far as its pictures and its two
//! main buttons go.
//!
//! A family says what a prompt draws for a button and which side confirms. It
//! is never a maker's name: what a player reads and sees are letters, shapes
//! and positions (`docs/legal.md`, `docs/input.md`).

/// The four sets of button pictures.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default)]
pub enum PadFamily {
    /// The letters A B X Y with A below: the Xbox style.
    Letters,
    /// Cross, circle, square and triangle: the `PlayStation` style.
    Shapes,
    /// The letters A B X Y with A on the right: the Nintendo style.
    LettersRight,
    /// Four dots, the one that is meant filled: a controller nobody knows.
    #[default]
    Neutral,
}

impl PadFamily {
    /// Every family, in the order the settings offer them.
    pub const ALL: [Self; 4] = [
        Self::Letters,
        Self::Shapes,
        Self::LettersRight,
        Self::Neutral,
    ];

    /// The stable name it is stored and reported under.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Letters => "letters",
            Self::Shapes => "shapes",
            Self::LettersRight => "letters-right",
            Self::Neutral => "neutral",
        }
    }

    /// The family of a stored name, if this build knows it.
    #[must_use]
    pub fn of_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|family| family.name() == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_family_reads_back_under_its_own_name() {
        for family in PadFamily::ALL {
            assert_eq!(PadFamily::of_name(family.name()), Some(family));
        }
        assert_eq!(PadFamily::of_name("something newer"), None);
    }
}
