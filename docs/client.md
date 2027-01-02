# What the client draws

[Documentation](README.md) › Playing and building Baylee

**What this is.** The **normative** reference for the screen and its controls.
**For** players looking for a particular action and developers changing it.

**In short.** You see the game from your seat. The lit cards and buttons show
what you can do. You can try out an attack, move blockers or correct a payment
before you send it. The table shows the result when your host answers.

## From the front door to a game
[Sign in or play offline](client-lobby.md). Open **Play**, pick a table or
[make one](client-lobby/create.md). Its picture shows how the players sit.
In the [waiting room](client/room.md), choose your deck and check the rules.
The [opening hands](client/opening.md) appear once the table is ready.

| At the table | Where to look |
| --- | --- |
| Whose turn is it? | Follow the [dial](client/camera.md) to a seat. Its [bar](client/bar.md) shows the steps and its [clock](client/clock.md) shows the time left. |
| What just happened? | Read the [stack](client/stack.md) from the top or go back through the [log](client/log.md). A [reveal](client/reveals.md) can wait for you. |
| What can I do? | Look above your hand. The [question](client/questions.md) and its answers stay together. Open the [zone dialog](client/zones.md) to search or order cards. |
| Can I move this? | [Drag a card](client/drag.md) or use its controls. The [key map](keyboard-map.md) includes the controller and the mouse. |
| Why does this table look different? | See [game types](client/game-types.md), [Planechase](client/planechase.md), [dice and coins](client/dice.md) and [arrangements](client/arrangements.md). |
| Who is here? | Open a [player card or book](client-lobby/profile.md), check [contacts](client/contacts.md) or open [chat](client/chat.md). The [bell](client/notices.md) keeps news while you play. |
| Did the game end? | The [result](client/result.md) explains who won. You can read the last log or watch a [replay](client/replay.md). |

## Changing the client

Start with [a frame in pictures](overview/a-frame.md) and the
[reference by subject](client/README.md). The desktop and browser ship.
[Android](mobile.md) is a test release. iOS is experimental.

```mermaid
flowchart TD
    accDescr: The host sends a seat view. The client lays out the table and draws it. Local edits change the draft. Sending an answer asks the host for the next view.
    H(Game host) -->|Seat view| B(Lay out the board)
    B --> D(Draw the table)
    D -->|Edit| L(Change the draft)
    L --> D
    D -->|Send| H
```

The host supplies a filtered [view](client/view.md). Keep private facts
out of it. The client cannot hide a fact from someone who already received
it. A local draft belongs to the question that made it possible.

| Code under `crates/` | Responsibility |
| --- | --- |
| `baylee-view` | What a seat may receive |
| `baylee-client-core` | Board, layout, drafts and choices without a window |
| `baylee-client-kit` | Shared controls and input conventions |
| `baylee-client-table` | Draw the table and route input to it |
| `baylee-client` | Run the application, connect the lobby and install the table |
| `baylee-client-world`, `baylee-client-world-ui` | Adventure scenes and controls |
| `baylee-client-android`, `baylee-client-e2e`, `baylee-client-mcp` | Android entry point, end-to-end harness and development tools |

Keep the dependency pointing from the application to the table. Pass outside
state through the table's interface so that it can also run embedded.

## One client on every platform
Share the feature path on desktop, browser and Android. A change behind
a build condition can compile on one platform while breaking another.

- Ask about availability at run time. Refuse an unavailable action before
  starting a thread, process or clock, even if a caller forgot to check.
- Keep secrets out of the game module on the web. The account worker on
  [Baylee’s own page](client/browser.md#baylees-own-page) has a different
  job from a gateway page. The two dependency tests in
  [page_tests.rs](../crates/baylee-tools/src/platform/page_tests.rs) keep
  the key out of the game and the game out of the worker.
- Put a necessary difference behind one interface, as for soft keyboards,
  transport and storage. Say why on the line directly above it.

  ```rust
  // PLATFORM(browser): a page has no second process.
  // PLATFORM-TODO(browser): name the gap and what would close it.
  ```

  `PLATFORM` marks a difference the platform needs, `PLATFORM-TODO` one that is
  missing or doubled for now, for whoever works there next. In the parentheses
  stand one or more of `browser`, `android`, `ios` and `mobile`. One marker
  serves a pair (`#[cfg(a)]` … `#[cfg(not(a))]`) and a row of neighbours with the
  same condition.

`cargo tools platform list` shows the sites counted per crate. Imports,
manifest target tables, lint allowances, second halves of pairs and tests
are excluded. Review new sites even if the total stays level. The test
`the_platforms_only_grow_together` checks both totals and unmarked sites
against `platform/ceilings.toml`. Record reductions with
`cargo tools platform lower`, also after merging two reductions. A rise
above main needs a fresh `raised` reason. New crates start at zero. The
command reports when it has no main for comparison.

## The interface's own words
[Interface translation and printed words](client/words.md)

## Friends and chat
[Chat window](client/chat.md) · [Contacts](client/contacts.md) · [Calls](client/calls.md)

### Profile pictures
[Pictures in chat](client/chat.md#profile-pictures) · [Public profiles](client-lobby/profile.md)

## The Ring
[The bearer and the four levels](client/questions.md#the-ring)

## Dungeons
[Rooms and paths](client/questions.md#dungeons)

## Which ability is on the stack
[Find the right face and sentence](client/sentences.md)

## One payment draft
[Correct taps and pay](client/payment.md)

### Colour or 2 life
[Choose how to pay a symbol](client/payment.md#colour-or-2-life)

## The players' strip, and the bar's right end
[Player tabs](client/players.md) · [The hand's shelf](client/ledge.md)

### Two lines, and a plate at the mat's end
[What belongs on the plate](client/players.md#two-lines-and-a-plate-at-the-mats-end)

### The question's sheet, and its fold
[Minimise or reopen a question](client/questions.md)

## The cache fills itself
[Background downloads](client/images.md#the-cache-fills-itself)

## Playing another player's turn
[Control and resources](client/control.md)

## The turn goes round at a pace a person can follow
[Turn timing](client/steps.md#the-turn-goes-round-at-a-pace-a-person-can-follow)

## The rim says it where the bar cannot
[Seat lights](client/roles.md#the-rim-says-it-where-the-bar-cannot)

## Paying a window: staged, then sent whole
[Payment windows](client/payment.md#paying-a-window-staged-then-sent-whole)

## A payment window, and the sentence it did not have
[Reading a price](client/payment.md#a-payment-window-and-the-sentence-it-did-not-have)

## What the banner may claim, and why it cannot count
[Connection loss](client/hosts.md#what-the-banner-may-claim-and-why-it-cannot-count)

## What a browser leaves out
[Gateway pages and the account worker](client/browser.md)
