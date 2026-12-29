# What the client draws, and when

[Documentation](../README.md) › Baylee in pictures

**What this is.** What happens in the program on your screen between "the
engine says something" and "you see it". **For** anybody who wants to change
the client, and for players who wonder what it is busy with.

**In short.** The client does its thinking only when something happens in the
game or when you do something. For every single picture it does as little as
possible: it moves what is still on its way, and draws.

<picture>
  <source media="(max-width: 640px) and (prefers-color-scheme: dark)" srcset="../images/diagrams/a-frame.narrow.dark.svg">
  <source media="(max-width: 640px)" srcset="../images/diagrams/a-frame.narrow.light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="../images/diagrams/a-frame.wide.dark.svg">
  <img src="../images/diagrams/a-frame.wide.light.svg" width="1040" alt="Six steps, with a Forest being played as the example. Only when something happens: 1, a new view arrives from the rules engine; 2, the client works out what it means, such as rows, piles and buttons; 3, every card gets a place to go to. For every picture: 4, each card glides a bit nearer to its place; 5, the graphics chip draws the table. When you press something: 6, the press becomes an answer to the engine, and it begins again at 1.">
</picture>

## When something happens (1 to 3)

The engine sends a new *view*: what your seat may see now. The client knows no
rules and works none out. It asks other questions: which cards lie in which row, which are so alike that they form one pile, which
buttons are needed, where each card goes when eight players sit at the table.

The result is a list of places. No card is put anywhere yet.

## For every picture (4 and 5)

A card is never set down at its new place; it glides there. It covers the same
way in the same time whether your screen shows 30 or 144 pictures a second. If
you choose *reduce motion*, it is there at once.

Then the graphics chip draws. The print of a card is shown as it is: nothing
is drawn into it. Counters, strength and marks lie on small plates of their
own.

## When you press something (6)

The client knows from the engine what you may do now, and lights up only that.
Your press becomes an answer. The engine decides, and sends the next view.
While you are still choosing, attackers for instance, the table shows your
choice as a proposal. It counts only once the engine has taken the answer.

## How often it draws

A picture costs power, warmth and fan noise, so the client draws no more than
needed:

| Situation | Pictures a second |
| --- | --- |
| At the table | what the graphics level allows: 30, 60, 120, or no limit |
| Two minutes without a press and without anything happening in the game | 30 |
| In the menus | up to 120 while you use them, then up to 60 |
| Window minimised or fully covered | none |

The first press or the next move brings the full rate back at once.

## Which part of the code does what

| Crate | Its part | Steps |
| --- | --- | --- |
| `baylee-client-core` | decides everything and draws nothing, so its tests need no window | 2, 6 |
| `baylee-client-table` | the table: places, movement, pictures, sound | 1, 3, 4, 5 |
| `baylee-client-kit` | colours, fonts and sizes that all screens share | 5 |
| `baylee-client` | everything around the table: sign-in, lobby, deck builder | none |

The window, the pictures and the input come from [Bevy](https://bevyengine.org),
a game engine written in Rust.

## Read on

- [A game, from the table to the result](a-game.md): where views come from.
- [The client](../client.md): the full rules for every part of the screen.
- [Your first hour](../dev/first-hour.md): build it and change something.

<details>
<summary>Where each statement is checked</summary>

| Statement | In the code |
| --- | --- |
| The order: read, answer, draw | `DuelSet` in `crates/baylee-client-table/src/duel_plugin.rs` |
| A new view | `Duel::receive_view` in `crates/baylee-client-table/src/duel.rs` |
| What it means | `crates/baylee-client-core/src/board.rs`, `layout/` |
| Places, then movement | `sync_scene` in `crates/baylee-client-table/src/table/scene.rs`, `glide` in `table/motion.rs` |
| How often it draws | `crates/baylee-client-core/src/graphics.rs`, `crates/baylee-client-table/src/quality.rs` |
| Nothing is drawn into a print | [the client's standing rules](../../crates/baylee-client/CLAUDE.md) |

</details>
