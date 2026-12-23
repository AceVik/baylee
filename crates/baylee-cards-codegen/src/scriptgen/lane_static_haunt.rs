//! Haunt (CR 702.55): one keyword line that stands for two or three printed
//! sentences.
//!
//! `K:Haunt:<name>` names the effect that happens "when this creature enters
//! or the creature it haunts dies", and for an instant or sorcery what the
//! spell itself does. Both are written out as the ordinary lines they are, so
//! that the readers of those lines read them; what is left of the keyword is
//! the ability that exiles the card haunting a creature.

use super::{CardScript, Tx};

const HAUNT: &str = "Haunt";

/// Writes the named effect out as lines of its own.
pub(super) fn write_out(script: &mut CardScript) {
    let Some(line) = script
        .keywords
        .iter_mut()
        .find(|line| line.starts_with("Haunt:"))
    else {
        return;
    };
    let name = line["Haunt:".len()..].trim().to_string();
    let Some(effect) = script
        .svars
        .get(&name)
        .and_then(|body| body.strip_prefix("DB$ "))
    else {
        return;
    };
    *line = HAUNT.to_string();
    let types = &script.type_line;
    let spell = types.contains("Instant") || types.contains("Sorcery");
    script.rules.push(if spell {
        ('A', format!("SP$ {effect}"))
    } else {
        (
            'T',
            format!(
                "Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield \
                 | ValidCard$ Card.Self | Execute$ {name}"
            ),
        )
    });
    script.rules.push((
        'T',
        format!(
            "Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard \
             | ValidCard$ Card.HauntedBy | TriggerZones$ Exile | Execute$ {name}"
        ),
    ));
}

impl Tx<'_> {
    /// "Haunt": as this permanent dies, or as this spell is put into a
    /// graveyard while it resolves, exile it haunting target creature.
    pub(super) fn lane_haunt(&mut self) {
        let when = if self.is_spell_card_type() {
            let filter = self.body.filter_static(
                "RESOLVED",
                "Filter::And(&[Filter::This, Filter::LastResolved])",
            );
            (
                format!(
                    "Trigger::PutIntoGraveyard {{ origin: Some(ZoneRef::Stack), \
                     filter: &{filter} }}"
                ),
                ", zone = TriggerZone::Graveyard",
            )
        } else {
            ("Trigger::Dies(&Filter::This)".to_string(), "")
        };
        self.body.abilities.push(format!(
            "triggered!({}, &[Effect::ExileSourceHaunting], \
             targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))){})",
            when.0, when.1
        ));
        self.body.notes.push("haunt".to_string());
    }
}
