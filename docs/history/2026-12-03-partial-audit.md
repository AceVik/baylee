# Partial-card reader audit — 3 December 2026

This is a dated assessment of the 125 cards that were `Partial` and whose
reference scripts the baseline reader could read. The companion
[`2026-12-03-partial-audit.tsv`](2026-12-03-partial-audit.tsv) records one row
per Oracle identity: the old reason, the candidate reader's relevant behavior,
the remaining test or blocker, and the existing card definition. It is not a
current coverage manifest and does not change any card's coverage.

| Audit status | Cards | Meaning |
| --- | ---: | --- |
| `plausible` | 76 | The examined candidate appeared to address the old reason. The listed behavior tests and review are still required before any promotion. |
| `blocked` | 23 | A specific missing or incorrect behavior remains; fix and test it before reconsidering the card. |
| `review` | 26 | The candidate or a dependent seat, interaction, or rule boundary needs further investigation. |

The four audits covered ICE–VIS, WTH–STH, EXO–UDS and MMQ–PCY. The ICE–VIS
audit's `P1`, `P2` and `HOLD` map to `plausible`, `review` and `blocked`;
the other audits' `promotable`, `unsicher` and `blocked` use the same order.
Those labels are triage, not proof that the candidate passes a card's full
rules. In particular, do not promote a hand-owned card solely because a
generated candidate can be read: play the card in its own test, cover the
listed gap, and apply the independent card-review process in `docs/cards.md`.

The initial 79/21/25 tally put Undergrowth in `blocked` because the paid
branch was read as preventing noncombat damage. The damage engine applies
`Modifier::PreventDamageFromIt` only when `part.view.is_combat` is true in
`crates/baylee-engine/src/damage/candidates.rs`. The current tally moves
Undergrowth to `review` pending tests for the optional payment, red and
nonred combat damage, and noncombat damage from the same source.

Thorn Elemental moved from `plausible` to `blocked` after its generated
definition was checked against the combat engine. `unblocked_damage_owed` in
`crates/baylee-engine/src/combat/damage.rs` skips the optional assignment when
the attacked planeswalker or battle has left combat, even if a blocker
remains. Choosing to assign as though unblocked assigns zero in that case.
Declining the choice assigns damage to the remaining blocker. Rhox shares
the same engine defect. [Comprehensive Rules, CR 510.1b–c](https://media.wizards.com/2026/downloads/MagicCompRules%2020261106.txt)

Balduvian Dead moved from `plausible` to `blocked` after review of the
delayed sacrifice. The generated `SacrificeEvent` follows the token's
controller in `crates/baylee-engine/src/aura_bindings/reanimation.rs`.
The delayed ability instead instructs its own controller to sacrifice the
token. A token controlled by another player must survive that trigger.
[Comprehensive Rules, CR 701.21a](https://media.wizards.com/2026/downloads/MagicCompRules%2020261106.txt)

Shadow Guildmage moved from `plausible` to `blocked` because the generated
red ability separates the target damage and controller damage into two
events. The grouping in `crates/baylee-engine/src/resolve/life.rs` covers an
untargeted creature-and-player instruction. If the Guildmage targets its own
controller, a shield against the next damage from that source must prevent
both points. [Double Masters 2022 release notes, Firesong and Sunspeaker](https://magic.wizards.com/en/news/feature/double-masters-2022-release-notes-2022-06-24)

The 125 rows reconcile one-to-one with the baseline by name and Oracle ID;
the EXO–UDS source identified its 27 rows by name, resolved here against the
baseline IDs. There are no duplicate IDs, missing rows, or discrepancies in
the IDs provided by the other three audits. The source inventories and audits
were local working files, not copied reference scripts.

Separately, a reader comparison over the same 261 original `Partial` IDs
found 125 readable at baseline and 128 with the Wave 2 reader at `a83afb2ef`
against Forge `154fbc3cae08ba640b6d909ba9f4ccc023d0bc2b`. The original 125
remained readable; these three newly readable cards were **not** included in
the 125-card audit and require their own rule and test review:

- Haunting Apparition — `ced9130c-2865-49df-abdd-84069aa1b180`
- Hand to Hand — `bf45f579-539c-4ffe-89df-4896a394158f`
- Pallimud — `cad0f865-62e0-47ba-84ae-8e97cb52bbd1`

The reader result and every audit status are snapshots. Later changes can
invalidate them or supply a missing rule; repeat the relevant checks against
the revision being promoted. This documentation pass ran no Cargo builds or
card tests.
