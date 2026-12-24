//! Enumerate the legal alternatives to the pinned Commander proposal without
//! selecting a new control or changing the historical sample.
use super::super::{
    CardIndex,
    swaps::{census::count, coverage},
};
use super::{Designer, Format, List, checked_edits, checked_lists};
use anyhow::{Context as _, Result, ensure};
use serde_json::json;

fn cut_slot(d: &Designer<'_>, base: &List, cut: CardIndex) -> Result<usize> {
    ensure!(
        !d.cards[&cut].land && !base.leaders.contains(&cut),
        "protected cut"
    );
    let mut slots = base.main.iter().enumerate().filter(|&(_, &id)| id == cut);
    let (slot, _) = slots.next().context("missing cut")?;
    ensure!(slots.next().is_none(), "multiple copies of cut");
    for &id in base.main.iter().chain(&base.leaders) {
        let kept = d.cards[&id];
        ensure!(
            id == cut || kept.land || !kept.named_partners.contains(&cut),
            "retained card requires cut"
        );
    }
    Ok(slot)
}

fn complete(
    mut choices: Vec<CardIndex>,
    excluded: CardIndex,
    required: CardIndex,
) -> Result<Vec<CardIndex>> {
    ensure!(
        choices.windows(2).all(|pair| pair[0] < pair[1]),
        "unordered or duplicate choices"
    );
    ensure!(
        choices.contains(&required),
        "other registered addition missing"
    );
    let Err(index) = choices.binary_search(&excluded) else {
        anyhow::bail!("excluded addition still present")
    };
    choices.insert(index, excluded);
    Ok(choices)
}

fn shared_choices(
    proposal: CardIndex,
    control: CardIndex,
    without_proposal: Vec<CardIndex>,
    without_control: Vec<CardIndex>,
) -> Result<Vec<CardIndex>> {
    let first = complete(without_proposal, proposal, control)?;
    let second = complete(without_control, control, proposal)?;
    ensure!(first == second, "structural alternatives differ");
    Ok(first)
}

#[test]
#[ignore = "requires the pinned historical Commander screen and unplayed proposal"]
fn check_training_lord_census() -> Result<()> {
    checked_lists(true, |d, report, lists| {
        ensure!(d.format == Format::Commander, "Commander only");
        let [proposal, control] = checked_edits(report, lists)?;
        let base = &lists[0];
        let cut = proposal.cut;
        let slot = cut_slot(d, base, cut)?;
        ensure!(
            d.cards[&proposal.add].mana_value == d.cards[&control.add].mana_value,
            "registered additions differ in mana value"
        );
        let choices = shared_choices(
            proposal.add,
            control.add,
            d.structural_controls(base, cut, proposal.add),
            d.structural_controls(base, cut, control.add),
        )?;
        let mut changed = base.clone();
        let mut legal = Vec::new();
        let mut refused = 0_usize;
        for &add in &choices {
            changed.main[slot] = add;
            if d.checker.check(d.format, &changed.rows(), d.now).passed() {
                legal.push(add);
            } else {
                refused += 1;
            }
        }
        ensure!(
            legal.contains(&proposal.add) && legal.contains(&control.add),
            "registered replacement failed the full deck check"
        );
        let all = count(base, cut, &legal)?;
        let coverage = coverage::report(base, slot, &legal, proposal.add)?;
        legal.retain(|&id| id != proposal.add);
        let controls = count(base, cut, &legal)?;
        let proposed = count(base, cut, &[proposal.add])?;
        ensure!(
            all.candidates == controls.candidates + proposed.candidates
                && all.candidates + refused == choices.len()
                && all.cancellations == controls.cancellations + proposed.cancellations
        );
        for (combined, alternatives, single) in [
            (&all.outgoing, &controls.outgoing, &proposed.outgoing),
            (&all.incoming, &controls.incoming, &proposed.incoming),
            (&all.total, &controls.total, &proposed.total),
        ] {
            ensure!(
                combined.less == alternatives.less + single.less
                    && combined.equal == alternatives.equal + single.equal
                    && combined.more == alternatives.more + single.more,
                "inconsistent census partition"
            );
        }
        let totals = json!({
            "structural": choices.len(), "refused": refused,
            "legal": all, "controls": controls, "proposal": proposed,
            "coverage": coverage,
        });
        println!("{totals}");
        Ok(())
    })
}

#[test]
fn census_requires_reciprocal_distinct_ordered_alternatives() -> Result<()> {
    let [a, b, c, d] = [1, 2, 3, 4].map(CardIndex::new);
    assert_eq!(
        shared_choices(a, c, vec![b, c, d], vec![a, b, d])?,
        [a, b, c, d]
    );
    assert!(shared_choices(a, c, vec![b], vec![a, b]).is_err());
    assert!(shared_choices(a, c, vec![b, c], vec![b]).is_err());
    assert!(shared_choices(a, c, vec![b, c], vec![a, d]).is_err());
    assert!(shared_choices(a, c, vec![b, c, c], vec![a, b]).is_err());
    assert!(shared_choices(a, c, vec![c, b], vec![a, b]).is_err());
    assert!(shared_choices(a, c, vec![a, b, c], vec![a, b]).is_err());
    Ok(())
}
