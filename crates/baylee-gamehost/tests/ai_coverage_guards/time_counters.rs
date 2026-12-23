#[allow(clippy::wildcard_imports)] // shared integration fixture vocabulary
use super::*;

/// **The tripwire fired on 20.09.2026 and this is what is left of it.**
///
/// It used to assert a zero. The counter-clock rows of #73 were answered by
/// two `baylee-ai` unit tests and by no game, because no card in this pool
/// could be *made* to put a lore or a time counter anywhere: both clocks
/// were advanced by the engine itself (`progress.rs`), never by an effect a
/// player activates. Its own message said what the day a card arrived would
/// owe — the same decision reachable in a real game, and that game as a
/// test.
///
/// Trenzalore Clocktower is that card: `{T}: Add {U}. Put a time counter on
/// Trenzalore Clocktower.` **#166 was opened on the prediction that
/// `clock_score` would score it backwards, and that prediction is wrong.**
/// The `Time` arm is written for suspend, and it says so before it reads
/// anything: it asks whether the card underneath prints `Suspend` and
/// answers 0 when it does not, which is the same refusal it already gives
/// vanishing. `a_time_counter_is_not_a_delay_on_a_card_that_is_not_counting_down`
/// pins it with the deciding shape — the Clocktower carrying **three**
/// counters against a suspended card's **four**, so a rule reading the count
/// alone would take the Clocktower and this one does not.
///
/// It is not reached at all, either. The counter is inside the mana ability
/// and has no target, so `targets` — the only caller of `clock_score` — is
/// never consulted about it. Both halves had to be measured, because either
/// one alone would have been the wrong reason.
///
/// **So the list stays, and deleting it is no longer part of closing #166.**
/// The ticket said to delete it once the game was written, on the premise
/// that this card made the decision reachable; it does not, and a tripwire
/// that had not yet caught a targeted lore or time counter still had a job.
/// Keldon Warcaller now exercises that decision with one required target.
/// The Clocktower game
/// (`a_mana_land_that_also_counts_pays_for_the_spell` in
/// `ai_decisions/mana.rs`) proves that the planner taps this land
/// and casts the spell despite the mana ability's counter rider (#170).
///
/// The zero is a **pinned list** now, the same shape as
/// `LANDS_THAT_WOULD_COUNT_THEMSELVES`: it names what is reachable, it is
/// red the day a second card joins, and it carries the ticket. Relaxing it
/// is not on the table, and neither is adding a name to the list without
/// reading, for that name, the two questions asked above — does anything
/// target it, and what does the arm answer.
///
/// Time Bomb joined on 14.10.2026. Its upkeep puts a time counter on
/// itself without targeting, and its sacrifice damages each creature and
/// player without targeting. It prints no `Suspend`, so `clock_score` would
/// answer 0 for it as well. `time_bomb_counts_its_own_upkeeps_and_uses_sacrificed_source_counters_for_damage`
/// plays both abilities, including the departed source's counter count.
/// `the_ai_declines_time_bombs_unread_sweep_even_with_mana_and_enemy_creatures`
/// pins the actual AI limitation: the offered counter-dependent sweep is
/// unread, even with mana floating. This arrival does not close #166 or
/// make a targeted clock effect reachable.
///
/// Seven untargeted clock arrivals joined through generated cards:
/// - `As Foretold`: self-only upkeep time counter + once-per-turn `{0}`
///   alternative cast permission; no target and no `Suspend`.
/// - `Infinite Hourglass`: self-only upkeep time counter, global power boost,
///   any-player `{3}` upkeep removal; no target and no `Suspend`/`Saga` chapter.
/// - `Kes, Evolving Telepath`: self-only end-step time counter + draw; no target.
/// - `Lavacore Elemental`: vanishing + self-only combat-damage trigger; no target.
/// - `Myth Realized`: self-only noncreature-cast trigger and `{2}{W}` activation
///   placing a lore counter on itself; no target and not a Saga.
/// - `Scroll of the Masters`: self-only spell-cast lore counter + targeted
///   creature pump (the target is the creature, never `clock_score`); not a Saga.
/// - `Soultether Golem`: vanishing + self-only creature-ETB trigger; no target.
///
/// - `Cursed Recording`: self-only instant/sorcery-cast time counter; no target.
/// - `Wilfred Mott`: self-only upkeep time counter + untargeted library peek; no target.
/// - `The Moment`: self-only upkeep time counter; its targeted ability phases
///   a creature out and its sweep reads the counters. No `Suspend`.
/// - `Maelstrom Djinn`: two time counters on itself as it is turned face up,
///   with vanishing granted beside them; no target and no `Suspend`.
///
/// - `Curse of the Cabal`, `Pardic Dragon`: suspended, each counts on itself in
///   exile when another player says so; no target.
///
/// Covered in `ai_decisions/time_counters.rs`:
/// `infinite_hourglass_counts_upkeep_pumps_all_creatures_and_allows_upkeep_removal`
/// and `self_only_time_and_lore_counter_arrivals_never_target_clock_score`.
/// `Chong and Lily, Nomads` offers an optional set of own Saga targets on
/// attack; `chong_and_lily_choose_multiple_nonfinal_sagas` plays that mode
/// through the AI and checks the neutral final chapter and illegal targets.
/// `Clash of the Eikons` puts a lore counter on one target Saga of its
/// controller's; `clash_of_the_eikons_advances_a_saga_short_of_its_last_chapter`
/// has the AI answer that target.
/// `Satsuki, the Living Lore` puts a lore counter on each Saga its controller
/// has, with no target, so `clock_score` is not asked and the agent leaves
/// the ability alone:
/// `the_ai_leaves_satsukis_unread_lore_counters_alone_and_they_reach_own_sagas_only`.
///
/// `suspended_cards_that_count_on_themselves_ask_a_player_and_no_target` plays
/// the two suspended ones: the agent declines what another controller offers.
///
/// The two assertions above the list are what make it mean something.
/// `signed` proves the walk reaches real `AddCounter` effects at all — the
/// pool is full of +1/+1 — and `seen` is the population it read, so a walker
/// blinded by a refactor fails here instead of reporting a quiet nought.
#[test]
fn only_the_named_cards_put_a_lore_or_time_counter_on_anything() {
    // Named by the card that puts them, so another arrival is a name in a
    // failure message and not a number to bump.
    const REACHABLE_CLOCKS: &[&str] = &[
        "As Foretold",
        "Chong and Lily, Nomads",
        "Clash of the Eikons",
        "Curse of the Cabal",
        "Cursed Recording",
        "Hourglass of the Lost",
        "Infinite Hourglass",
        "Keldon Warcaller",
        "Kes, Evolving Telepath",
        "Lavacore Elemental",
        "Maelstrom Djinn",
        "Mind Unbound",
        "Myth Realized",
        "Pardic Dragon",
        "Satsuki, the Living Lore",
        "Scroll of the Masters",
        "Soultether Golem",
        "The Moment",
        "Time Bomb",
        "Trenzalore Clocktower",
        "Wilfred Mott",
    ];
    let mut seen = 0;
    let mut kinds = Vec::new();
    for def in baylee_cards::all() {
        for effects in abilities(def).flat_map(ability_effects) {
            counters_put(effects, &mut seen, &mut kinds);
        }
    }
    let mut clocks: Vec<&str> = Vec::new();
    for def in baylee_cards::all() {
        for effects in abilities(def).flat_map(ability_effects) {
            let mut here = 0;
            let mut mine = Vec::new();
            counters_put(effects, &mut here, &mut mine);
            if mine
                .iter()
                .any(|kind| matches!(kind, CounterKind::Lore | CounterKind::Time))
            {
                clocks.push(def.faces[0].name);
            }
        }
    }
    clocks.sort_unstable();
    clocks.dedup();
    let signed = kinds
        .iter()
        .filter(|kind| matches!(kind, CounterKind::Plus { .. } | CounterKind::Minus { .. }))
        .count();

    // 2731 on 19.09.2026. The floor is the population and not the number,
    // so a card added or removed is not news and a walker that stopped
    // descending is.
    assert!(
        seen > 2_000,
        "the effect walk visited {seen} effects, which is too few to have \
         read this pool: the nesting shapes it follows have gone stale"
    );
    assert!(
        signed > 0,
        "the walk found no +1/+1 or -1/-1 counter in the whole pool, so it \
         is not reaching `AddCounter` at all and the zero below is empty"
    );
    assert_eq!(
        clocks, REACHABLE_CLOCKS,
        "the set of pool cards that put a lore or time counter on something \
         has changed. Check whether its counter effect targets and whether \
         `tactics::clock_score` reads it as a clock, then write its real \
         AI/game regression before extending this list (#166)."
    );
}
