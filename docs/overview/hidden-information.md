# Hidden information

[Documentation](../README.md) › Baylee in pictures

**What this is.** Which cards your device is told about during a game, and why
no program on it can look at the others. **For** players who wonder whether
somebody can cheat, and for anybody who changes what a player is sent.

**In short.** Only the rules engine knows every card. It sends each player a
*view* of their own. In a view, your opponent's hand and every library are
numbers. The cards are not sent and then covered: they are not sent.

<picture>
  <source media="(max-width: 640px) and (prefers-color-scheme: dark)" srcset="../images/diagrams/hidden-information.narrow.dark.svg">
  <source media="(max-width: 640px)" srcset="../images/diagrams/hidden-information.narrow.light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="../images/diagrams/hidden-information.wide.dark.svg">
  <img src="../images/diagrams/hidden-information.wide.light.svg" width="1040" alt="The rules engine knows every card: Anna's hand Forest, Shock and Opt, Ben's hand Swamp and Duress, and both libraries in their order. From this it makes two views. Anna is sent her three cards by name and that Ben holds 2 cards. Ben is sent his two cards by name and that Anna holds 3 cards. Both are sent only the number of cards in each library.">
</picture>

## Why this is safe

A program on your computer belongs to you. You can change it, and so can
somebody who wants to cheat. A client that was sent an opponent's hand and
asked not to show it would show it sooner or later. So Baylee does not trust
the client with the secret at all:

- **There is no place for it.** The view that leaves the engine has no field
  for an opponent's hand or for the order of a library, so nobody can fill one
  in by mistake. The cases named below have fields of their own.
- **Each view is made for one seat.** Later messages say only what changed
  since that seat's last view, and are worked out from that seat's views alone.
- **The gateway does not look.** It passes the messages on unopened.
- **Each promise has a test.** A change that lets a hidden card out makes a
  test fail.

## What you do see

| In the game | In your view |
| --- | --- |
| Your own hand | by name |
| Battlefield, stack, graveyards | by name, for everybody |
| Cards somebody *reveals* | by name, for everybody, while they are revealed |
| Cards you may look at, as when you search your library | by name, for you alone |
| A card lying face down | that it is there; its name only if you may look at it |
| Other hands, every library | how many cards |

To load pictures, your client also gets a list of the printings in your own
deck. A card from another deck joins that list only when you have seen it.
Otherwise the list would give an opponent's deck away.

## Who sees more

There are few cases, and all are meant:

- **Your team-mate**, if you show them your hand. You can take that back.
- **A player who controls you.** Some cards let a player play your turn. The
  rules then show them your hand.
- **Later, a replay.** After an online game you decide whether others may see
  your hidden cards in its replay.
- **The unfair house AI.** The house AI sees what its seat sees. One level
  does not, and says so in its name: *Seer (unfair)*.
- **An administrator who watches a game**, on gateways whose operator has
  switched that on. This goes a way of its own, apart from every view, and
  whoever has watched like that may not take a seat at that table.

Spectators are not on this list. They see what everybody sees: no hand, no
library.

Whoever runs a gateway runs the engine too. A person with full control of
that machine could look into it. So play on a gateway you trust.

## Read on

- [A game, from the table to the result](a-game.md): when views are sent.
- [Architecture](../architecture.md): the rules for whoever changes a view.
- [What is kept about you](../privacy.md): records, replays, and for how long.

<details>
<summary>Where each statement is checked</summary>

| Statement | In the code |
| --- | --- |
| What a view holds | `PlayerView` in `crates/baylee-view/src/player_view.rs` |
| Hands and libraries are numbers | `crates/baylee-gamehost/src/view/tests/hidden.rs` |
| Revealed cards, and only while revealed | `tests/revealed.rs` and `tests/library_top.rs`, same folder |
| Face-down cards | `tests/face_down_piles.rs` |
| The list of pictures | `tests/printings.rs`, `GameStatic.prints` |
| A team-mate's hand | `tests/shared_hand.rs` |
| A player who controls you | `tests/controlled.rs` |
| Spectators | `tests/spectator.rs` |
| The administrator's own type and channel | `crates/baylee-view/src/administrator.rs`, `crates/baylee-gateway/src/routes/watch/hidden.rs` |
| The unfair house AI | [house-ai.md](../house-ai.md), "Fair by default, and the one level that peeks" |
| A later message is made from the seat's own views | `ViewSender` in `crates/baylee-view/src/patch/` |

</details>
