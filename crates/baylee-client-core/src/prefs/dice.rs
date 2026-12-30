//! How a player's own dice look, and how much of a show a throw is.

/// What the player's dice are made of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiceMaterial {
    /// Clear crystal.
    #[default]
    Rock,
    /// Blue crystal.
    Sapphire,
    /// Green crystal.
    Emerald,
    /// Red crystal.
    Ruby,
    /// Violet crystal.
    Amethyst,
    /// Golden crystal.
    Topaz,
    /// Grey brown crystal.
    Smoke,
    /// Crystal in every colour at once.
    Rainbow,
    /// Pale resin with dark figures.
    Ivory,
    /// Dark resin with pale figures.
    Onyx,
}

impl DiceMaterial {
    /// Every one, in the order they are offered in.
    pub const ALL: [Self; 10] = [
        Self::Rock,
        Self::Sapphire,
        Self::Emerald,
        Self::Ruby,
        Self::Amethyst,
        Self::Topaz,
        Self::Smoke,
        Self::Rainbow,
        Self::Ivory,
        Self::Onyx,
    ];
}

/// What the player's coin is made of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoinMaterial {
    /// Struck in gold.
    #[default]
    Gold,
    /// Struck in silver.
    Silver,
    /// Struck in copper.
    Copper,
    /// Of whatever the dice are.
    Dice,
}

impl CoinMaterial {
    /// Every one, in the order they are offered in.
    pub const ALL: [Self; 4] = [Self::Gold, Self::Silver, Self::Copper, Self::Dice];
}

/// How a throw is shown. What it came to is in the log either way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiceThrows {
    /// Thrown, and left on the table for a moment.
    #[default]
    On,
    /// The last tumble only, and gone sooner.
    Short,
    /// Not shown.
    Off,
}

impl DiceThrows {
    /// Every one, from most to least.
    pub const ALL: [Self; 3] = [Self::On, Self::Short, Self::Off];
}

/// The three choices together: one key of the account's preferences.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct DicePrefs {
    /// What the player's dice are made of. Nobody else sees the choice: the
    /// others' dice are in the colours of their seats.
    pub material: DiceMaterial,
    /// What the player's coin is made of.
    pub coin: CoinMaterial,
    /// How throws are shown, everybody's.
    pub throws: DiceThrows,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs::Preferences;

    #[test]
    fn an_older_account_throws_clear_crystal_and_a_gold_coin() {
        let prefs = Preferences::from_json(r#"{"reduce_motion":true}"#);
        assert_eq!(prefs.dice, DicePrefs::default());
        // A colour from a later client costs the dice, never the rest.
        let later = r#"{"reduce_motion":true,"dice":{"material":"opal","throws":"off"}}"#;
        let prefs = Preferences::from_json(later);
        assert!(prefs.reduce_motion);
        assert_eq!(prefs.dice, DicePrefs::default());
    }

    #[test]
    fn every_choice_survives_the_account() {
        for material in DiceMaterial::ALL {
            for coin in CoinMaterial::ALL {
                for throws in DiceThrows::ALL {
                    let dice = DicePrefs {
                        material,
                        coin,
                        throws,
                    };
                    let prefs = Preferences {
                        dice,
                        ..Preferences::default()
                    };
                    let text = serde_json::to_string(&prefs).unwrap();
                    assert_eq!(Preferences::from_json(&text).dice, dice, "{text}");
                }
            }
        }
    }
}
