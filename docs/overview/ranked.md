# Who decides a ranked duel?

[Documentation](../README.md) › Baylee in pictures

**What this is.** A ranked game from joining the queue to seeing a rating
change. **For** players and gateway operators who want to know who hosts,
who checks the result and what happens if a host drops out.

**In short.** Baylee Central pairs the players and keeps the score. One or
two gateways run the game. Your usual lobby stays connected. For the match
you connect to Central, which passes messages between you and the host.

```mermaid
sequenceDiagram
    accDescr: The player joins the queue and approves the hosts. Central relays play to the hosts, checks their votes in a mirrored game and sends a receipt after scoring.
    participant P as Player
    participant C as Central
    participant H as Hosts
    P->>C: Join queue
    C->>P: Hosts and terms
    P->>C: Approve
    P->>C: Register deck
    C->>H: Set up game
    loop Mirrored play
        P->>C: Answer
        C->>H: Same input
        H->>C: Each votes
        C->>P: Seat view
    end
    C->>P: Receipt
```

## Before the first hand

Choose a format and a legal deck. Central looks for an opponent and space
on verified gateways. For a mirrored game it needs two different owners
and compatible builds. A game can also start on one host.

Before Central sends a host either deck, both players must approve its
operator and terms. Each host gets a seat alias for this match and the
cards it needs to run the game. It can see both decks. Your opponent gets
only [their own view](hidden-information.md).

## What a vote means

The **primary** supplies the players' views. The **standby** plays the
same opening and the same ordered answers in another engine. Each votes on
the resulting state, whether the answer was accepted, who must act next
and any outcome. Agreement lets the game advance. Two copies of the same
engine can still share a rules mistake.

**A host goes away.** Central can pause play, promote a caught-up standby
or arrange a replacement. A new operator needs approval. Once two hosts
have agreed on the opening, Central can also let a host belonging to
neither player continue alone from a confirmed position. A player's own
host cannot finish the game by itself.

**The votes differ.** A dispute stops play and scoring. There is a narrow
exception after an agreed opening. If the official gateway disagrees with
a player's own host, Central can drop the player's host and continue on
the official one, provided its vote respects the confirmed position.

## After the last answer

Central settles the game once. It records the player and deck ratings for
both seats together with their receipts. Your receipt shows what counted.
A game abandoned for technical reasons leaves the ratings alone.

[Ranked in the lobby](../client-lobby.md#ranked-play) ·
[Transport](../accounts/native-transport-security.md) ·
[Host protocol](../protocol/ranked.md#gateway-hosted-ranked-duels)

<details>
<summary>Where each statement is checked</summary>

Baylee paths start at `crates/`. Central paths below start at
`crates/central-postgres/src/accounts/ranked/` unless a crate is named.

| Question | Where to check |
| --- | --- |
| Who gets paired and who hosts? | Central `matchmaking.rs` and `replication/routing/offers.rs`, `allocate` |
| Whose permission and which socket? | Baylee `baylee-account/src/account/ranked/relay.rs`, `allowed` and `relay_seat`. Central `replication/relay.rs` and `central-api/src/ranked/replica/relay.rs` |
| What does a host run? | Baylee `baylee-gateway/src/ranked/replicate/` and `replica_table.rs` in the parent directory |
| What do the engines agree on? | Central `central-api/src/ranked/replica.rs`, `Evidence` and `replication/journal.rs` |
| Who may continue? | Central `replication/alone.rs`, `routing.rs` and `evidence.rs`, especially `disagree` |
| What if the primary exits? | [Recovery with two private seats](../../crates/baylee-gateway/tests/e2e_central/ranked/replication.rs) |
| What changes a rating? | Central `scoring.rs`, `settle` and `replication/mod.rs` for technical abandonment |

</details>
