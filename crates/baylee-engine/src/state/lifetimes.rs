//! Durations that end at a state change, including inside one resolution.
use super::GameState;
use crate::effects::{ContinuousEffect, EffectFilter};
use crate::object::{GameObject, Status};
use crate::zone::Zone;
use baylee_cards_dsl::{Duration, Filter};
use baylee_core::ids::{ObjectId, PlayerId};

impl GameState {
    /// CR 611.2b: a duration that cannot start creates no continuous effect.
    pub(crate) fn source_duration_holds(
        &self,
        duration: Duration,
        source: ObjectId,
        controller: PlayerId,
        filter: EffectFilter,
    ) -> bool {
        let (control, tapped, power_limited) = match duration {
            Duration::WhileYouControlSource => (true, false, false),
            Duration::WhileSourceTapped {
                control,
                power_limited,
            } => (control, true, power_limited),
            Duration::WhileAffected(quality) => {
                return self.affected_keeps(quality, source, controller, filter);
            }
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

    /// Whether the one permanent `filter` names is there, phased in, and matches
    /// `quality` as `source` and `controller` of the effect ask it.
    fn affected_keeps(
        &self,
        quality: &'static Filter,
        source: ObjectId,
        controller: PlayerId,
        filter: EffectFilter,
    ) -> bool {
        self.affected_permanent(filter).is_some_and(|affected| {
            crate::eval::matches(quality, self, affected, controller, source)
        })
    }

    /// The one permanent an effect was made about, while it is the object it
    /// was then and can be seen (CR 400.7, 702.26f).
    fn affected_permanent(&self, filter: EffectFilter) -> Option<&GameObject> {
        let EffectFilter::ObjectIs(id, version) = filter else {
            return None;
        };
        self.object(id).filter(|object| {
            object.version == version
                && object.zone == Zone::Battlefield
                && !object.status.contains(Status::PHASED_OUT)
        })
    }

    /// Whether nobody else has taken what `effect` was made about since
    /// ([`Duration::WhileControllerStays`]).
    fn controller_stayed(&self, effect: &ContinuousEffect) -> bool {
        self.affected_permanent(effect.filter)
            .is_some_and(|affected| affected.controlled_since <= effect.timestamp)
    }

    /// Every pass removes at least one effect. The caller reprojects until
    /// no duration expires; expired effects are never reinstated.
    pub(crate) fn expire_source_durations(&mut self) -> bool {
        if !self.effects.may_have_source_duration() {
            return false;
        }
        let expired: Vec<_> = self
            .effects
            .iter()
            .filter(|effect| {
                (effect.duration == Duration::WhileControllerStays
                    && !self.controller_stayed(effect))
                    || effect.source.is_some_and(|source| {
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

    /// `spell` has just been cast: what lasted until such a spell was is over
    /// ([`Duration::UntilSpellCast`]).
    pub(crate) fn end_with_the_cast_of(&mut self, spell: ObjectId) {
        if !self
            .effects
            .iter()
            .any(|effect| matches!(effect.duration, Duration::UntilSpellCast(_)))
        {
            return;
        }
        let Some(cast) = self.object(spell) else {
            return;
        };
        let over: Vec<_> = self
            .effects
            .iter()
            .filter(|effect| {
                matches!(effect.duration, Duration::UntilSpellCast(such)
                if crate::eval::matches(
                    such,
                    self,
                    cast,
                    effect.controller,
                    effect.source.unwrap_or(spell),
                ))
            })
            .map(|effect| effect.id)
            .collect();
        self.effects
            .remove_where(|effect| over.binary_search(&effect.id).is_ok());
    }
}
