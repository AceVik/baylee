# Early paper Partial follow-up

The scope is the first eleven `review` rows, from Giant Albatross through
Relentless Assault, of the December 3 paper Partial audit. The pinned prints
and Oracle IDs matched the existing card definitions. All eleven were
readable against Forge `154fbc3cae08ba640b6d909ba9f4ccc023d0bc2b`.

The three cards below remain hand-owned Partials outside the targeted
`--complete-partial` selection.

| Card and pinned printing | Rule gap |
| --- | --- |
| Giant Albatross, HML 27a. Oracle `8b59cacb-46ff-4400-a7f6-b258c81a9b14`, print `bce05870-74d3-43f1-92d0-dc1744c0138d`. | A surviving creature deals lethal damage to the Albatross. Its controller casts Shallow Grave in response to its death trigger and then pays the trigger's mana cost. The trigger must still ask the damaging creature's controller to pay life. The damage filter reads the Albatross now on the battlefield, which is a new object (CR 400.7, 603.10a). |
| Bestial Fury, ME1 88. Oracle `dfc08963-132f-4ebf-9384-15d17d1098f7`, print `e4820e94-0dd8-42c1-b606-331442b76111`. | Fog Patch makes the enchanted attacker blocked without declaring a blocker. The Aura must trigger (CR 509.3c). The generated ability listens for `BecameBlocker`, while Fog Patch emits `AttackerBlocked`. |
| Foreshadow, VIS 33. Oracle `4caa97df-1f6c-4806-bf14-e589cc1badb5`, print `d54c51de-bfac-4198-a7c4-37b4db74e525`. | With Leyline of the Void controlled by the Foreshadow caster, a named card milled from the opponent's library goes to face-up exile. Foreshadow can still identify it and draw immediately (CR 701.17c). `ThisWay::Milled` only counts library-to-graveyard moves. |

[Magic Comprehensive Rules](https://media.wizards.com/2026/downloads/MagicCompRules%2020261106.txt)
