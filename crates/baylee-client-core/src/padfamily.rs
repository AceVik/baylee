//! Which kind of controller is in hand, as far as its pictures and its two
//! main buttons go.
//!
//! A family says what a prompt draws for a button and which side confirms. It
//! is never a maker's name: what a player reads and sees are letters, shapes
//! and positions (`docs/legal.md`, `docs/client/input.md`).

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

/// The makers' numbers on the bus, from the public list of the USB ID
/// Repository (`usb.ids`, version 2025.12.13, <http://www.linux-usb.org/usb.ids>),
/// each with the pictures its own controllers wear. A number is a fact and is
/// never shown.
const VENDORS: [(u16, PadFamily); 4] = [
    // "Microsoft Corp."
    (0x045e, PadFamily::Letters),
    // "Sony Corp."
    (0x054c, PadFamily::Shapes),
    // "Nintendo Co., Ltd"
    (0x057e, PadFamily::LettersRight),
    // "Valve Software": letters, with A below.
    (0x28de, PadFamily::Letters),
];

/// Words of the names controllers report, in lower case, for the ones whose
/// maker is another or is not told at all (a browser may keep it back). The
/// first that is found decides, so the longer way of saying it stands first.
const WORDS: [(&str, PadFamily); 16] = [
    ("dualsense", PadFamily::Shapes),
    ("dualshock", PadFamily::Shapes),
    ("playstation", PadFamily::Shapes),
    ("ps3", PadFamily::Shapes),
    ("ps4", PadFamily::Shapes),
    ("ps5", PadFamily::Shapes),
    ("xbox", PadFamily::Letters),
    ("x-box", PadFamily::Letters),
    ("xinput", PadFamily::Letters),
    ("steam deck", PadFamily::Letters),
    ("steam controller", PadFamily::Letters),
    ("nintendo", PadFamily::LettersRight),
    ("switch pro", PadFamily::LettersRight),
    ("pro controller", PadFamily::LettersRight),
    ("joy-con", PadFamily::LettersRight),
    ("joycon", PadFamily::LettersRight),
];

/// The family of a controller by its maker's number, then by its name.
/// [`PadFamily::Neutral`] for one that says neither: wrong letters are worse
/// than none.
#[must_use]
pub fn recognise(vendor: Option<u16>, name: &str) -> PadFamily {
    if let Some((_, family)) = VENDORS.iter().find(|(id, _)| Some(*id) == vendor) {
        return *family;
    }
    let name = name.to_lowercase();
    WORDS
        .iter()
        .find(|(word, _)| name.contains(word))
        .map_or(PadFamily::Neutral, |(_, family)| *family)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What controllers report on the systems and in the browsers, as their
    /// drivers and the browsers' documentation spell it.
    #[test]
    fn a_controller_is_known_by_its_number_and_then_by_its_name() {
        let cases = [
            (
                Some(0x045e),
                "Microsoft Xbox Series S|X Controller",
                PadFamily::Letters,
            ),
            (Some(0x045e), "", PadFamily::Letters),
            (Some(0x054c), "Wireless Controller", PadFamily::Shapes),
            (Some(0x057e), "Pro Controller", PadFamily::LettersRight),
            (Some(0x28de), "Steam Virtual Gamepad", PadFamily::Letters),
            // Browsers that name no maker, and other makers' controllers.
            (
                None,
                "DualSense Wireless Controller (STANDARD GAMEPAD)",
                PadFamily::Shapes,
            ),
            (
                None,
                "Xbox 360 Controller (XInput STANDARD GAMEPAD)",
                PadFamily::Letters,
            ),
            (
                None,
                "Pro Controller (STANDARD GAMEPAD)",
                PadFamily::LettersRight,
            ),
            (
                Some(0x20d6),
                "PowerA Xbox Series X Controller",
                PadFamily::Letters,
            ),
            (
                Some(0x0f0d),
                "HORIPAD for Nintendo Switch",
                PadFamily::LettersRight,
            ),
            // Nobody knows these.
            (Some(0x0810), "USB Gamepad", PadFamily::Neutral),
            (None, "Wireless Controller", PadFamily::Neutral),
            (None, "", PadFamily::Neutral),
        ];
        for (vendor, name, family) in cases {
            assert_eq!(recognise(vendor, name), family, "{vendor:04x?} {name:?}");
        }
    }

    #[test]
    fn every_family_reads_back_under_its_own_name() {
        for family in PadFamily::ALL {
            assert_eq!(PadFamily::of_name(family.name()), Some(family));
        }
        assert_eq!(PadFamily::of_name("something newer"), None);
    }
}
