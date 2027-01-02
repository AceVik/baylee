//! Durations that end at a state change, including inside one resolution.
use super::GameState;
use crate::effects::EffectFilter;
use crate::object::Status;
use crate::zone::Zone;
use baylee_cards_dsl::Duration;
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};

impl GameState {
    /// CR 611.2b: a duration that cannot start creates no continuous effect.
    pub(crate) fn source_duration_holds(
        &self,
        duration: Duration,
        source: ObjectId,
        controller: PlayerId,
        filter: EffectFilter,
    ) -> bool {
        if duration == Duration::WhileAffectedTapped {
            let EffectFilter::ObjectIs(affected, version) = filter else {
                return false;
            };
            return self.object(affected).is_some_and(|affected| {
                affected.version == version
                    && affected.zone == Zone::Battlefield
                    && affected.status.contains(Status::TAPPED)
                    && !affected.status.contains(Status::PHASED_OUT)
            });
        }
        let (control, tapped, power_limited) = match duration {
            Duration::WhileYouControlSource => (true, false, false),
            Duration::WhileSourceTapped {
                control,
                power_limited,
            } => (control, true, power_limited),
            _ => return true,
        };
        let Some(source) = self.object(source).filter(|object| {
            object.zone == Zone::Battlefield && !object.status.contains(Status::PHASED_OUT)
        }) else {
            return false;
        };
        if (control && source.controller != controller)
            || (tapped && !source.status.contains(Status::TAPPED))
        {
            return false;
        }
        if !power_limited {
            return true;
        }
        let EffectFilter::ObjectIs(target, version) = filter else {
            return false;
        };
        self.object(target).is_some_and(|target| {
            target.version == version
                && target.zone == Zone::Battlefield
                && !target.status.contains(Status::PHASED_OUT)
                && target.characteristics().power.unwrap_or(0)
                    <= source.characteristics().power.unwrap_or(0)
        })
    }

    /// Whether `player` controls this very incarnation of a permanent.
    pub(crate) fn controls_exactly(&self, player: PlayerId, source: DamageSourceRef) -> bool {
        self.object(source.object).is_some_and(|object| {
            object.version == source.version
                && object.zone == Zone::Battlefield
                && object.controller == player
                && !object.status.contains(Status::PHASED_OUT)
        })
    }

    /// Ends the permissions to play a card "for as long as you control" a
    /// permanent. They stay ended when it comes back (CR 611.2b).
    fn expire_controlled_permissions(&mut self) {
        let ended = |state: &Self, permission: &super::PlayPermission| {
            permission
                .window
                .controlled_source()
                .is_some_and(|source| !state.controls_exactly(permission.player, source))
        };
        if self.play_permissions.iter().any(|p| ended(self, p)) {
            let mut kept = std::mem::take(&mut self.play_permissions);
            kept.retain(|permission| !ended(self, permission));
            self.play_permissions = kept;
        }
    }

    /// Every pass removes at least one effect. The caller reprojects until
    /// no duration expires; expired effects are never reinstated.
    pub(crate) fn expire_source_durations(&mut self) -> bool {
        self.expire_controlled_permissions();
        if !self.effects.may_have_source_duration() {
            return false;
        }
        let expired: Vec<_> = self
            .effects
            .iter()
            .filter(|effect| {
                effect.source.is_some_and(|source| {
                    !self.source_duration_holds(
                        effect.duration,
                        source,
                        effect.controller,
                        effect.filter,
                    )
                })
            })
            .map(|effect| effect.id)
            .collect();
        if expired.is_empty() {
            return false;
        }
        // Iteration is in monotone EffectId order, so membership is logarithmic.
        self.effects
            .remove_where(|effect| expired.binary_search(&effect.id).is_ok());
        true
    }
}
