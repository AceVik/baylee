# How the house plays

[Documentation](README.md) › Players

**What this is.** A guide to the built-in computer player and the rules
for changing it. **For** players choosing a level and developers working
on decisions, hosting or replay.

**In short.** The house scores legal choices from its seat's view.
Higher levels plan further ahead. Only Seer gets extra hidden information.
A saved profile also names the generation of the policy, so a change to
today's levels need not change an old opponent.

## Profiles

Choose a level by what you want the house to consider. The
[profile definitions](../crates/baylee-core/src/preset.rs) give the exact
settings. The default profile is Steady.

### Levels

| Level | How it chooses |
| --- | --- |
| Novice | Keeps every opening hand and spends mana freely. |
| Casual | Looks for early plays and the right colours. Still varies its choices widely. |
| Steady | Also keeps mana open for a counter or a combat trick. |
| Sharp | Plans mana for abilities and searches whole attacks and blocks, including several blockers on one attacker. |
| Expert | Also estimates the return attack and the life it would leave. |
| Seer (unfair) | Plays like Expert with opponents' decklists and hands and the next three cards of each library. |

## Following a decision

1. [What a seat knows](house-ai/seats.md) explains the fair view, team
   permissions, special tables and opponents frozen for a challenge.
2. [Playing cards](house-ai/playing.md) covers mana, payments, timing and
   the order of triggers.
3. [Choosing an answer](house-ai/decisions.md) follows modes, targets,
   abilities, combat and the last check against the engine's question.
4. [Search](house-ai/search.md) explains how the house compares possible
   futures and how the host limits the work.
5. [Generations](house-ai/generations.md) explains how to change the policy
   without changing the frozen reference used to measure it.

## Decision benchmarks

Use the [benchmark log](history/2026-12-30-house-ai.md#decision-benchmarks)
to compare runs on similar boards. The [search measurements](history/2026-12-30-house-ai.md#what-the-houses-search-costs)
include the host load and the number of tables.

## Fair by default, and the one level that peeks

[What each level may see](house-ai/seats.md#fair-by-default-and-the-one-level-that-peeks).

## The seated house

[How the house takes a seat](house-ai/seats.md#the-seated-house).

## Foresight

[How the house searches ahead](house-ai/search.md#foresight).

### Foresight at a host

[Limits on work and concurrent searches](house-ai/search.md#foresight-at-a-host).

## The frozen reference

[Compare a change with a fixed opponent](house-ai/generations.md#the-frozen-reference).
