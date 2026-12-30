# Adventure life and ancestry tuning

Historical design sketch for PvE, 16 December 2026. The implemented
[progression and life rules](../../adventure.md#building-your-character)
supersede the numbers and recovery model below.

The character keeps current life between encounters. A fresh hero starts
at maximum life. Freeze current life, maximum life, regeneration and gear
when the realm reserves the party. Each seat starts at its own current
life. The world cap applies only when returning from the table.

## Example for playtesting

Assume a maximum of 12, entry life of 9, regeneration of 2 and a defeat
cost of 3. The last two numbers are tuning proposals.

| Result | Life at the table | Life in the world |
| --- | ---: | ---: |
| Victory with damage | 5 | 7 |
| Victory with no net loss | 9 | 11 |
| Victory after gaining life | 18 | 12 |
| Defeat by damage or an alternate win condition | any | 6 |
| Defeat after entering with 3 | any | 0, then respawn |

On victory add regeneration to remaining life and cap at the maximum.
On defeat subtract the fixed penalty from entry life, with a floor of
zero and no regeneration. Proposed recovery at zero is the last safe
shrine at full life. Offer free rest in town so retreat remains viable.
For a draw, propose preserving the final life up to the cap, with a
minimum of one and no regeneration. Roll back technical aborts. A
disconnect alone never decides the result.

## Guardrails

* The host currently reports only a team outcome. It would also need to
  report authenticated final life per seat. For a party victory, decide
  how eliminated members recover before introducing multiplayer penalties.
* Settle once per encounter and character in the reward transaction.
  Never depend on a client report. Restore pre-migration characters at
  full life. Keep earlier records and replays readable.
* Equipping an item can raise the cap. Raising the cap gives no healing.
  Lowering it clamps current life. A swap cycle cannot restore lost life.
* Keep ranked games independent. Give all playable peoples the same
  parameters. Tune durability and opening consistency separately from
  exploration, loot choices and personal merchant discounts. Check each
  ancestry across starter decks and party sizes before settling on values.
* Test alternate losses, life above the cap, negative final life, party
  elimination, duplicate results, disconnects and gear swapping.
