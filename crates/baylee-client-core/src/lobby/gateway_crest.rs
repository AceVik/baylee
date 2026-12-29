//! The crest a gateway is known by.
//!
//! The official gateway bears Baylee's own mark. Every other one gets arms of
//! its own, put together from its address: a shield, how the field is parted,
//! two tinctures, a metal and what stands on it. The address and not the name
//! it gives itself, for two reasons. The address is known before the gateway
//! answers and while it does not, so the crest is the same in every place and
//! at every hour; and a stranger who calls their gateway by another one's
//! name gets other arms all the same.
//!
//! What is drawn from it is the client's (`lobby/gateway/crest.wesl`). Nothing
//! here comes from outside: a gateway sends no picture.

use super::gateway_list::is_official;

/// How many shapes of shield there are.
pub const SHIELDS: u8 = 3;
/// In how many ways a field is parted.
pub const FIELDS: u8 = 9;
/// How many things may stand on it.
pub const CHARGES: u8 = 12;

/// A colour, as sRGB bytes.
pub type Tint = [u8; 3];

/// The field's two tinctures: deep enough that a metal stands out on either,
/// far enough apart in hue and in lightness that two of them side by side
/// are told apart, by an eye that sees no red and green as well.
pub const TINCTURES: [[Tint; 2]; 10] = [
    [[28, 62, 122], [66, 118, 186]], // azure
    [[122, 26, 34], [186, 68, 58]],  // gules
    [[24, 84, 56], [84, 142, 84]],   // vert
    [[76, 36, 104], [138, 88, 164]], // purpure
    [[34, 34, 40], [92, 92, 102]],   // sable
    [[138, 76, 20], [198, 130, 50]], // tenny
    [[16, 88, 98], [64, 152, 158]],  // the sea
    [[112, 30, 74], [182, 84, 124]], // murrey
    [[28, 62, 122], [186, 68, 58]],  // azure and gules
    [[34, 34, 40], [24, 116, 104]],  // sable and the sea
];

/// What the charge and the rim are made of.
pub const METALS: [Tint; 3] = [
    [236, 196, 108], // gold
    [222, 224, 228], // silver
    [214, 142, 92],  // copper
];

/// A gateway's crest.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum Crest {
    /// Baylee's mark, for the official gateway alone.
    Baylee,
    /// Arms made from an address.
    Arms(Arms),
}

/// The parts of a crest, each a place in its own list.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct Arms {
    /// The shield's shape, below [`SHIELDS`].
    pub shield: u8,
    /// How the field is parted, below [`FIELDS`].
    pub field: u8,
    /// What stands on it, below [`CHARGES`].
    pub charge: u8,
    /// Its two tinctures, a place in [`TINCTURES`].
    pub tincture: u8,
    /// Its metal, a place in [`METALS`].
    pub metal: u8,
}

impl Crest {
    /// The crest of the gateway at `url`.
    #[must_use]
    pub fn of(url: &str) -> Self {
        if is_official(url) {
            return Self::Baylee;
        }
        // Scheme and case are no part of who a gateway is; the port and the
        // path are, because two gateways may share a host.
        let url = url.trim().trim_end_matches('/');
        let place = url.split_once("://").map_or(url, |(_, rest)| rest);
        let mut state = place.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte.to_ascii_lowercase())).wrapping_mul(0x0100_0000_01b3)
        });
        let mut pick = |of: usize| {
            // SplitMix64: every part of the crest from bits of its own.
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^= z >> 31;
            u8::try_from(z % of as u64).unwrap_or(0)
        };
        Self::Arms(Arms {
            charge: pick(usize::from(CHARGES)),
            tincture: pick(TINCTURES.len()),
            field: pick(usize::from(FIELDS)),
            shield: pick(usize::from(SHIELDS)),
            metal: pick(METALS.len()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::gateway_list::PINNED;
    use super::*;

    #[test]
    fn only_the_official_gateway_bears_baylee_s_mark() {
        assert_eq!(Crest::of(PINNED), Crest::Baylee);
        assert_eq!(Crest::of(&format!("{PINNED}/")), Crest::Baylee);
        for other in [
            "http://baylee.acevik.de",
            "https://baylee.acevik.de.example",
            "https://sanctuary.example",
            "",
        ] {
            assert_ne!(Crest::of(other), Crest::Baylee, "{other}");
        }
    }

    /// The same address is the same crest however it is written, and another
    /// port or path is another gateway.
    #[test]
    fn a_crest_belongs_to_an_address() {
        let crest = Crest::of("https://play.example/base");
        for same in ["https://PLAY.example/base/", "http://play.example/base"] {
            assert_eq!(Crest::of(same), crest, "{same}");
        }
        for other in ["https://play.example", "https://play.example:8443/base"] {
            assert_ne!(Crest::of(other), crest, "{other}");
        }
    }

    /// Every part is one that is drawn, every one that is drawn comes up, and
    /// two dozen gateways hardly ever share a crest.
    #[test]
    fn the_parts_are_spread_over_everything_there_is() {
        let mut seen = [const { std::collections::BTreeSet::new() }; 5];
        let mut all = std::collections::BTreeSet::new();
        for n in 0..600 {
            let Crest::Arms(arms) = Crest::of(&format!("https://gateway-{n}.example")) else {
                panic!("not the official one");
            };
            for (seen, part) in seen.iter_mut().zip([
                arms.shield,
                arms.field,
                arms.charge,
                arms.tincture,
                arms.metal,
            ]) {
                seen.insert(part);
            }
            if n < 24 {
                all.insert(arms);
            }
        }
        let sizes = seen.map(|parts| parts.len());
        assert_eq!(
            sizes,
            [
                usize::from(SHIELDS),
                usize::from(FIELDS),
                usize::from(CHARGES),
                TINCTURES.len(),
                METALS.len()
            ]
        );
        assert_eq!(all.len(), 24);
    }

    /// A metal reads on every tincture: at least three to one.
    #[test]
    fn a_charge_stands_out_on_its_field() {
        let light = |tint: Tint| {
            let [r, g, b] = tint.map(|c| {
                let c = f64::from(c) / 255.0;
                if c <= 0.040_45 {
                    c / 12.92
                } else {
                    ((c + 0.055) / 1.055).powf(2.4)
                }
            });
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        for metal in METALS {
            for pair in TINCTURES {
                let ratio = (light(metal) + 0.05) / (light(pair[0]) + 0.05);
                assert!(ratio >= 3.0, "{metal:?} on {:?}: {ratio:.2}", pair[0]);
            }
        }
    }
}
