# Planechase practice

Open **Play → Planechase · Practice**. Two people can pass one device between them.
There is no network request for this exercise. Back, Escape or changing the hub
tab discards the board. Reset shuffles a fresh sample.

## What to try

Use the rehearsal controls to walk through all three planes without spending
mana, affecting the next die result or changing the next roll's cost. Confirm
a walk to move the old plane to the bottom. Only the current plane is shown.

| Plane | Check on the board | Check when chaos ensues |
| --- | --- | --- |
| [Krosa](https://www.mtg.wtf/card/ohop/20/Krosa) | A1 changes from 3/3 to 5/5 and B1 from 4/4 to 6/6. | Accept or decline five mana, one per colour. Only the total matters for rolls. |
| [The Hippodrome](https://www.mtg.wtf/card/ohop/16/The-Hippodrome) | A1 becomes −2/3 and B1 becomes −1/4. | Choose either side. B1 can be destroyed. A2 at 1/6 can be targeted but survives. |
| [Panopticon](https://www.mtg.wtf/card/opca/62/Panopticon) | A walk here gives one draw. Starting here gives none. On later turns confirm the extra draw after the regular draw. | The active hand grows by one. |

Roll uses the seeded simulation in `baylee_cards::planechase`. Four faces are
blank. The other two trigger chaos or a walk. The first special action each
turn is free, followed by costs of 1, 2, 3 and so on. Only an empty main phase
allows another roll. A trigger waits for confirmation and assumes both players
pass priority. The exercise supplies six mana each main phase, counts hands
and uses four sample creatures. It omits spells, combat and responses.

## Limits and next steps

The three planes are exercise data, separate from constructed cards and the card
index. All three use existing Baylee landscapes. The client loads no card images
or scripts. See [the project guardrails](legal.md). No room option, deck
legality change, ranked result, AI prompt, replay or protocol field is added.

For real games follow [CR 901](https://magic.wizards.com/en/rules) and the
[shared deck requirements](https://magic.wizards.com/en/formats/planechase).
The shared planar deck requires distinct names and at least the smaller of 40
and ten per player. A duel needs 20. The practice pile is intentionally short.

Before enabling a room, put the planar deck and die in the authoritative engine
under a rules revision. Use the actual stack, layers, targets, coloured mana,
draw steps and planar controller, including shared team turns. Project only
public state and valid actions to clients and seats. Keep the hidden order and
random stream engine-side. Require replay, view and seat tests for those paths.
The rehearsal commands must stay local.

## Review (21.12.2026)

Independent review checked the three linked Oracle entries, the official shared
planar deck rules and the practice transitions and their tests. Krosa's bonus
applies to both seats and its mana grant is optional. The Hippodrome accepts
any surviving target and checks its power at resolution. Panopticon draws for
the active seat on arrival, at its draw step and on chaos; opening there is
not an arrival. The tests exercise these boundaries, the escalating roll
cost and the pending-action guards. Within the documented practice model,
no card-rule correction was identified. The author is running the gates.
