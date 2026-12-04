use super::*;

#[test]
fn harmonize_reads_each_native_cost_including_x() {
    let spell = read(
        "Name:Ember Ledger\nManaCost:R\nTypes:Sorcery\n\
         K:Harmonize:4 R\nK:Harmonize:X R R\n\
         A:SP$ Draw | NumCards$ 1",
    );
    assert!(spell.abilities.iter().any(|a| {
        a.contains("Modifier::HarmonizeCost(mana!(\"{4}{R}\"))")
            && a.contains("zone = ZoneRef::Graveyard")
    }));
    assert!(spell.abilities.iter().any(|a| {
        a.contains("Modifier::HarmonizeCost(mana!(\"{X}{R}{R}\"))")
            && a.contains("zone = ZoneRef::Graveyard")
    }));
    assert!(spell.flashback.is_none());
}

#[test]
fn harmonize_refuses_incomplete_or_unmodeled_prices() {
    for cost in ["", "R:extra", "T"] {
        assert!(refused(&format!(
            "Name:Ember Ledger\nManaCost:R\nTypes:Sorcery\n\
             K:Harmonize:{cost}\nA:SP$ Draw | NumCards$ 1"
        )));
    }
}
