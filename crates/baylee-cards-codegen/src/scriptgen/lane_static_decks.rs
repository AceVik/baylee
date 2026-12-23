//! Lane "statics": what a commander lets its deck hold (`CardDef::deck_rules`).
//!
//! `DeckRule:<what>:<parameters>`, where every parameter is one the sentence
//! says and the section is the commander's. It becomes no ability.

use super::{Params, Tx};

impl Tx<'_> {
    /// One `DeckRule:` line. `None` leaves the card refused at the line.
    pub(super) fn lane_deck_rule(&mut self, rule: &str) -> Option<()> {
        let (what, parameters) = rule.split_once(':')?;
        // The parameters carry no mode of their own, so the parser gets one.
        let (_, mut p) = Params::parse(&format!("Mode$ {what} | {parameters}"))?;
        p.drop_prose();
        if p.take("ActiveSection").as_deref() != Some("Commander") {
            return None;
        }
        let mut rules = Vec::new();
        match what {
            "ColorIdentity" => {
                match (
                    p.take("AllowedAdditionalColor").as_deref(),
                    p.take("AllowedAdditionalColorType"),
                ) {
                    (None, None) => {}
                    (Some("1"), Some(cards)) => rules.push(format!(
                        "DeckRule::OneMoreColor(&[{}])",
                        self.deck_cards(&cards)?
                    )),
                    _ => return None,
                }
                if let Some(cards) = p.take("Exempt") {
                    rules.push(format!(
                        "DeckRule::AnyIdentity(&[{}])",
                        self.deck_cards(&cards)?
                    ));
                }
            }
            "Size" if p.take("AdjustMax").as_deref() == Some("Unlimited") => {
                rules.push("DeckRule::NoMaximumSize".to_string());
            }
            _ => return None,
        }
        if rules.is_empty() || !p.exhausted() {
            return None;
        }
        self.body.deck_rules.extend(rules);
        self.body
            .notes
            .push("a deck rule of the commander".to_string());
        Some(())
    }

    /// `CardPhrase` for each phrase of a comma list.
    fn deck_cards(&mut self, raw: &str) -> Option<String> {
        let phrases: Option<Vec<String>> = raw
            .split(',')
            .map(|phrase| self.deck_card_phrase(phrase.trim()))
            .collect();
        Some(phrases?.join(", "))
    }

    fn deck_card_phrase(&mut self, phrase: &str) -> Option<String> {
        let (noun, of) = phrase
            .split_once('.')
            .map_or((phrase, None), |(noun, of)| (noun, Some(of)));
        let kind = |word: &str| {
            Some(match word {
                "Artifact" => "TypeSet::ARTIFACT",
                "Creature" => "TypeSet::CREATURE",
                "Enchantment" => "TypeSet::ENCHANTMENT",
                "Instant" => "TypeSet::INSTANT",
                "Land" => "TypeSet::LAND",
                "Planeswalker" => "TypeSet::PLANESWALKER",
                "Sorcery" => "TypeSet::SORCERY",
                _ => return None,
            })
        };
        if (noun, of) == ("Basic", Some("Land")) {
            return Some("CardPhrase::BasicLand".to_string());
        }
        let Some(types) = kind(noun) else {
            // Not a card type, so a subtype, spelled as a filter spells it.
            let filter = self.filter_expr(phrase)?;
            let subtype = filter
                .strip_prefix("Filter::HasSubtype(")?
                .strip_suffix(')')?;
            return Some(format!("CardPhrase::Subtype({subtype})"));
        };
        Some(match of {
            None => format!("CardPhrase::Types({types})"),
            Some(of) => {
                if let Some(least) = of.strip_prefix("cmcGE") {
                    let least: u8 = least.parse().ok()?;
                    format!("CardPhrase::TypesFromManaValue({types}, {least})")
                } else {
                    format!("CardPhrase::Types({types}.union({}))", kind(of)?)
                }
            }
        })
    }
}
