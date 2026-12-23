//! Protection has a single keyword bit (black). The other colours live
//! in typed static abilities. Read only unconditional clauses with a public
//! recipient. Never infer effects from card names, Oracle prose, a hidden
//! face, or the absence of a targeting offer.

use super::{Shells, Ward};
use baylee_cards_dsl::{
    AbilityDef, Filter, KeywordSet, Modifier, ProtectionBy, Trigger, TriggerZone, ZoneRef,
};
use baylee_client_core::board::{CardGroup, Lookup};
use baylee_core::color::{Color, ColorSet};
use baylee_core::ids::ObjectId;
use baylee_core::types::TypeSet;
use baylee_view::{PlayerView, PublicObject};
use std::collections::HashMap;

/// Public ward and protection bands, shared by the table and preview.
#[derive(Default)]
pub struct Protections(HashMap<ObjectId, Ward>);

/// The low five palette bits are WUBRG. The sixth is a non-colour quality.
const NEUTRAL: u8 = 1 << 5;

/// Ward {N}, Ward with non-mana costs (such as life) and Ward—Waterbend
/// have distinct typed representations. They all describe a targeting tax,
/// even if an effect currently suppresses triggers. They never imply hexproof.
fn printed_band(source: &PublicObject, ability: &AbilityDef) -> Option<(Filter, Ward)> {
    let tax = Ward(Ward::TARGET_TAX);
    match ability {
        AbilityDef::Ward { .. }
        | AbilityDef::WardWaterbend { .. }
        | AbilityDef::Triggered {
            trigger: Trigger::Ward,
            zone: TriggerZone::Battlefield,
            condition: None,
            ..
        } => Some((Filter::This, tax)),
        AbilityDef::Static(rule)
            if rule.source_zone == ZoneRef::Battlefield && rule.condition.is_none() =>
        {
            let band = match rule.modifier {
                Modifier::ProtectionFrom(Filter::HasColor(colours)) => {
                    Ward::protection(palette(source, *colours))
                }
                Modifier::ProtectionBy(ProtectionBy::Keeping {
                    from: Filter::HasColor(colours),
                    ..
                }) => Ward::protection(palette(source, *colours)),
                Modifier::ProtectionFrom(_) | Modifier::ProtectionBy(_) => {
                    Ward::protection(NEUTRAL)
                }
                Modifier::GrantTriggered {
                    trigger: Trigger::Ward,
                    ..
                } => tax,
                _ => return None,
            };
            Some((rule.filter, band))
        }
        _ => None,
    }
}

impl Protections {
    /// Only the arrival of a snapshot reads printed abilities.
    pub(crate) fn read(&mut self, view: &PlayerView) {
        self.0.clear();
        let mut lookup = None;
        for source in &view.battlefield {
            if source.status.is_phased_out() {
                continue;
            }
            if source.keywords & KeywordSet::PROTECTION_BLACK.bits() != 0 {
                self.0.entry(source.id).or_default().0 |= Ward::protection(Color::Black.bit()).0;
            }
            if source.status.is_face_down() || source.status.has_no_abilities() {
                continue;
            }
            for ability in crate::manasources::printed_abilities(source) {
                let Some((filter, band)) = printed_band(source, ability) else {
                    continue;
                };
                let recipient = match filter {
                    Filter::This => source.id,
                    Filter::AttachedToBySource => {
                        let Some(id) = source.attached_to else {
                            continue;
                        };
                        id
                    }
                    Filter::And(parts)
                        if parts.len() == 2
                            && parts.contains(&Filter::CREATURE)
                            && parts.contains(&Filter::AttachedToBySource) =>
                    {
                        let Some(id) = source.attached_to else {
                            continue;
                        };
                        let objects = lookup.get_or_insert_with(|| Lookup::new(view));
                        if !objects
                            .object(id)
                            .is_some_and(|host| host.types.contains(TypeSet::CREATURE))
                        {
                            continue;
                        }
                        id
                    }
                    _ => continue,
                };
                self.0.entry(recipient).or_default().0 |= band.0;
            }
        }
    }

    /// A pile only shows a palette shared by all its members. Word changes
    /// can distinguish otherwise identical permanents.
    pub(crate) fn shells(&self, group: &CardGroup) -> Shells {
        let mut shells = Shells::of(group);
        if !group.status.is_phased_out()
            && let Some(band) = self.0.get(&group.representative)
            && group
                .members
                .iter()
                .all(|id| *id == group.representative || self.0.get(id) == Some(band))
        {
            shells.ward.0 |= band.0;
        }
        shells
    }
}

/// Each substitution maps the original printed word directly to its
/// current value. Applying them in sequence could rewrite a colour twice.
fn palette(source: &PublicObject, colours: ColorSet) -> u8 {
    if source.word_changes.is_empty() {
        return colours.bits();
    }
    let mut mask = 0;
    for colour in Color::ALL {
        if colours.contains(colour) {
            let current = source
                .word_changes
                .iter()
                .find(|word| !word.basic_land_type && word.from == colour as u8)
                .and_then(|word| Color::ALL.get(usize::from(word.to)));
            mask |= current.copied().unwrap_or(colour).bit();
        }
    }
    mask
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::test_support::ViewBuilder;
    use baylee_view::{ObjectStatus, WordChange};

    #[test]
    fn colours_follow_public_rules_text_including_replacements_and_ability_loss() {
        let mut crusader = crate::registry_printed(1, 0, "Mirran Crusader");
        let id = crusader.id;
        let mut protections = Protections::default();
        let mut read = |object| {
            protections.read(&ViewBuilder::new(2).with_battlefield(0, [object]).build());
            protections.0.get(&id).copied()
        };
        assert_eq!(
            read(crusader.clone()),
            Some(Ward::protection(Color::Black.bit() | Color::Green.bit()))
        );
        crusader.word_changes.push(WordChange {
            basic_land_type: false,
            from: Color::Green as u8,
            to: Color::Red as u8,
        });
        assert_eq!(
            read(crusader.clone()),
            Some(Ward::protection(Color::Black.bit() | Color::Red.bit()))
        );
        for status in [
            ObjectStatus::NO_ABILITIES,
            ObjectStatus::FACE_DOWN,
            ObjectStatus::PHASED_OUT,
        ] {
            crusader.status = status;
            assert_eq!(read(crusader.clone()), None);
        }
    }

    #[test]
    fn the_projection_can_protect_a_body_with_no_printed_ability() {
        let mut body = crate::registry_printed(1, 0, "Grizzly Bears");
        body.keywords = KeywordSet::PROTECTION_BLACK.bits();
        let id = body.id;
        let mut protections = Protections::default();
        protections.read(&ViewBuilder::new(2).with_battlefield(0, [body]).build());
        assert_eq!(
            protections.0.get(&id),
            Some(&Ward::protection(Color::Black.bit()))
        );
    }

    #[test]
    fn mana_life_waterbend_and_aura_granted_ward_share_one_band() {
        for name in [
            "Tolarian Terror",
            "Sedgemoor Witch",
            "The Unagi of Kyoshi Island",
        ] {
            let mut protections = Protections::default();
            let mut body = crate::registry_printed(1, 0, name);
            let id = body.id;
            protections.read(
                &ViewBuilder::new(2)
                    .with_battlefield(0, [body.clone()])
                    .build(),
            );
            assert_eq!(
                protections.0.get(&id),
                Some(&Ward(Ward::TARGET_TAX)),
                "{name}"
            );
            body.status = ObjectStatus::NO_ABILITIES;
            protections.read(&ViewBuilder::new(2).with_battlefield(0, [body]).build());
            assert!(protections.0.is_empty());
        }
        let body = crate::registry_printed(1, 0, "Grizzly Bears");
        let mut aura = crate::registry_printed(2, 0, "Sheltered by Ghosts");
        let id = body.id;
        aura.attached_to = Some(id);
        let mut protections = Protections::default();
        protections.read(
            &ViewBuilder::new(2)
                .with_battlefield(0, [body, aura])
                .build(),
        );
        assert_eq!(protections.0.len(), 1);
        assert_eq!(protections.0.get(&id), Some(&Ward(Ward::TARGET_TAX)));
    }
}
