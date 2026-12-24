//! Disjoint coverage of a single extended exchange. An eligible cost
//! alone does not count as a measurement in either window.
use super::super::super::Zone;
use super::super::{BTreeSet, compare, decklimits};
use super::{
    BTreeMap, CardIndex, Changes, Effect, Exchange, Observation, Relation, Result, Scope, Windows,
    ensure, scope,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super::super::super::super) enum Group {
    CompleteOriginal,
    CompleteWithAdded,
    PartialWithAdded,
    IncompleteWithoutAdded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super::super::super::super) struct Classified {
    pub(in super::super::super::super::super) group: Group,
    pub(in super::super::super::super::super) earlier: Relation,
    pub(in super::super::super::super::super) later: Relation,
}

fn checked(id: CardIndex, observation: &Effect<Windows>) -> Result<Effect<Changes>> {
    use Observation::{Added, Original};
    Ok(match (scope(id), observation) {
        (Scope::Outside, Effect::Outside) => Effect::Outside,
        (Scope::Zero, Effect::ZeroValue) => Effect::ZeroValue,
        (Scope::Static, Effect::StaticOnly(order)) => Effect::StaticOnly(*order),
        (Scope::Original | Scope::Added, Effect::Unconfirmed) => Effect::Unconfirmed,
        (source, Effect::Measured { reserve, draws }) => {
            let ((Scope::Original, Original(earlier), Original(later))
            | (Scope::Added, Added(earlier), Added(later))) = (source, draws.earlier, draws.later)
            else {
                anyhow::bail!("inconsistent commander window origins")
            };
            Effect::Measured {
                reserve: *reserve,
                draws: Changes { earlier, later },
            }
        }
        _ => anyhow::bail!("commander observation does not match printed cost"),
    })
}

impl Exchange {
    pub(in super::super::super::super::super) fn classify_extended(
        &self,
        registered: &[CardIndex],
    ) -> Result<Classified> {
        ensure!((1..=decklimits::MAX_COMMANDERS).contains(&registered.len()));
        let ids = registered.iter().copied().collect::<BTreeSet<_>>();
        ensure!(ids.len() == registered.len() && ids.iter().eq(self.command.keys()));
        let mut cards = BTreeMap::new();
        let mut added = false;
        for (&id, observation) in &self.command {
            let effect = checked(id, observation)?;
            added |= matches!(
                observation,
                Effect::Measured {
                    draws: Windows {
                        earlier: Observation::Added(_),
                        ..
                    },
                    ..
                }
            );
            cards.insert(id, effect);
        }
        // Rebuild both windows from all identities, including any partner
        // whose smaller change was absent from the stored extrema.
        let command = Zone::read(&cards)?;
        ensure!(command == self.description.extrema.command);
        let complete = command.missing.is_empty();
        let main = &self.description.extrema.main;
        let (earlier, later) = self.classes();
        ensure!(compare(&command.earlier, &main.earlier, complete)? == earlier);
        ensure!(compare(&command.later, &main.later, complete)? == later);
        let group = match (complete, added) {
            (true, false) => Group::CompleteOriginal,
            (true, true) => Group::CompleteWithAdded,
            (false, true) => Group::PartialWithAdded,
            (false, false) => Group::IncompleteWithoutAdded,
        };
        Ok(Classified {
            group,
            earlier,
            later,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Counts, Proposal, Rule, describe_extended};
    use super::*;
    use Group::*;
    use Relation::{CommandLoss, IncompleteCommand};
    use baylee_core::generated::index::{
        AKROMA_VISION_OF_IXIDOR as AKROMA, ALENA_KESSIG_TRAPPER as ALENA, COUNTERSPELL,
        ESIOR_WARDWING_FAMILIAR as ESIOR, GLACIAN_POWERSTONE_ENGINEER as GLACIAN, ISLAND,
        KEDISS_EMBERCLAW_FAMILIAR as KEDISS, MOUNTAIN, WASTES,
    };

    fn exchange(blue: CardIndex, other: CardIndex) -> Result<Exchange> {
        let rest = Counts::from([(COUNTERSPELL, 1), (WASTES, 95)]);
        let Proposal::Choice { mut exchanges, .. } =
            describe_extended(&rest, 2, &[blue, other], Rule::Even)?
        else {
            anyhow::bail!("missing exchanges")
        };
        // For Akroma, replacing the sole Plains with an Island leaves
        // both positions short of the two white sources required.
        let removed = if other == AKROMA {
            baylee_core::generated::index::PLAINS
        } else {
            MOUNTAIN
        };
        Ok(exchanges.remove(&(removed, ISLAND)).unwrap())
    }

    #[test]
    fn count_only_paired_measurements_regardless_of_partner_order() -> Result<()> {
        for (blue, other, group, relation) in [
            (ESIOR, KEDISS, CompleteOriginal, CommandLoss),
            (ESIOR, ALENA, CompleteWithAdded, CommandLoss),
            (GLACIAN, ALENA, CompleteWithAdded, CommandLoss),
            (GLACIAN, AKROMA, PartialWithAdded, IncompleteCommand),
            (ESIOR, AKROMA, IncompleteWithoutAdded, IncompleteCommand),
        ] {
            let row = exchange(blue, other)?;
            let actual = row.classify_extended(&[blue, other])?;
            assert_eq!(actual, row.classify_extended(&[other, blue])?);
            assert_eq!(actual.group, group);
            assert_eq!((actual.earlier, actual.later), (relation, relation));
        }
        Ok(())
    }

    #[test]
    fn retain_the_order_of_two_distinct_window_classes() -> Result<()> {
        let mut row = exchange(ESIOR, ALENA)?;
        // Make the red partner neutral in the later window only.
        // The extra Island then benefits Esior and Counterspell there.
        let Effect::Measured { draws, .. } = row.command.get_mut(&ALENA).unwrap() else {
            unreachable!()
        };
        let Observation::Added(mut late) = draws.later else {
            unreachable!()
        };
        late.direction = std::cmp::Ordering::Equal;
        late.changed_hits = 0;
        draws.later = Observation::Added(late);
        let later = &mut row.description.extrema.command.later;
        later.losses.remove(&ALENA);
        later.unchanged.insert(ALENA);
        row.description.later = Relation::NoObservedMainLoss;
        let actual = row.classify_extended(&[ESIOR, ALENA])?;
        assert_eq!(
            (actual.earlier, actual.later),
            (CommandLoss, Relation::NoObservedMainLoss)
        );
        Ok(())
    }

    #[test]
    fn mismatched_origins_identities_and_relations_are_errors() -> Result<()> {
        let ids = &[ESIOR, ALENA];
        let mut row = exchange(ESIOR, ALENA)?;
        assert!(row.classify_extended(&[ESIOR, ESIOR]).is_err());
        assert!(row.classify_extended(&[ESIOR, GLACIAN]).is_err());
        let Effect::Measured { draws, .. } = row.command.get_mut(&ALENA).unwrap() else {
            unreachable!()
        };
        let Observation::Added(late) = draws.later else {
            unreachable!()
        };
        draws.later = Observation::Original(late);
        assert!(row.classify_extended(ids).is_err());
        let Effect::Measured { draws, .. } = row.command.get_mut(&ALENA).unwrap() else {
            unreachable!()
        };
        let Observation::Added(early) = draws.earlier else {
            unreachable!()
        };
        draws.earlier = Observation::Original(early);
        assert!(row.classify_extended(ids).is_err());
        let mut row = exchange(ESIOR, ALENA)?;
        row.description.later = IncompleteCommand;
        assert!(row.classify_extended(ids).is_err());
        row.description.later = CommandLoss;
        row.command.remove(&ALENA);
        assert!(row.classify_extended(ids).is_err());
        Ok(())
    }
}
