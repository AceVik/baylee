# Reading a pile

[Documentation](../README.md) › [Client](../client.md)

**What this is.** How a group shows its size and its choices. **Normative.** **For** players and table developers.

**In short.** The number beside a pile tells you how many cards it represents. A choice can still distinguish members of that pile.

## Grouping and the token summary

Identical permanents draw as one card with a **count badge** at its
top-right corner, `×N` (#261; `cardplate::count_word` and `badge_rect`,
`badgemat.rs`, `badge.wesl` and `badge_ui.wesl`, drawn by
`card_common.wesl`'s `count_badge`). Draw the figures 0.12 card
widths tall, over their own drop shadow (`BADGE_DROP`, down and a little
right, `BADGE_BLUR`) and **no plate behind them**; one quad per merged card,
a child of the card, not pickable and not a `CardShadow`; one material per
distinct count and place on the table. The `×` is load-bearing: a bare `12`
in a corner reads as twelve generic mana.

**It stands at the card's top-right corner, in one of two places**
(`cardplate::BadgePlace`, per seat: `SeatSlot::badge_place`, from the felt
the seat's rows leave above their cards):

- **Over the card** (`Above`), where the rows leave `BADGE_RISE` (0.17) of
  felt above their cards: a duel's leave 0.19. Its body ends at the card's
  right edge and grows left with its digits, and the lowest of its shadow
  stands `BADGE_AIR` (0.01) over the card's top edge, so no card of its row
  reaches it however far the row fans, and a merged card fans like any
  other. It stays upright when its card taps (`table::Upright`;
  `keep_upright` lays it again on every frame of the turn): tapping
  moves nothing in a row, and a badge turned with its card would stand
  beside it, over the next card in a fan. Like the plate, it reads upright
  to the one looking: seen from its card's far side, its count is drawn a
  half turn round its box's middle (`BadgeParams::turned`,
  `PLATE_TURNED`'s reason), and its shadow still falls where it fell.
- **Beside the card** (`Beside`), at a ring table, whose rows stand 0.019
  apart and so cannot show "higher". Its left end stands on the print's own
  black border (`BADGE_LEFT`, so the shadow's left end is at the border's
  0.045), its top 0.008 under the card's top edge, and it grows **right**
  with its digits, off the card. It turns with a tapped card, lying under
  the tapped card's right end, in the lane's own air on that side
  (`a_tapped_card_s_badge_stays_off_the_next_row`).

- **It lies on no other card's print**. Over the card
  that is where it stands. Beside it, the gap after a merged card (and
  after a host, for its attachment mark, `rows.md` §"A card lies under its
  host") is held at `layout::HELD_PITCH`, a card's span, whatever the rest of
  the row fans to: the room a tapped card after it and the badge's reach need
  (`CARD_SPAN / 2 + CARD_WIDTH / 2 + BADGE_REACH`, 1.394 of 1.397, a
  constant assertion; `the_badge_reaches_as_far_as_its_quad` holds
  `BADGE_REACH` and `BADGE_RISE` to the quads). The gap before it fans with
  the row. A row that still does not fit scrolls (`rows.md` §"A row that does
  not fit scrolls"). Until 25.09 a fanned row laid the badge, then at the
  top-left, on the card before it, where its cost is.
- `no_badge_lies_on_another_cards_print` holds it. It lays every badge,
  spawned as the scene spawns it, against every other drawn card on the
  table, the print being the whole card. It runs at a duel and a ring of
  eight, so at both places, and counts that both occur. Rows are 2 to 72
  cards in all three lanes, every third card merged, reaching the tightest
  fan and rows that scroll. Each row is scrolled to its start, three cards
  in and past its end. Cards are untapped, all tapped or every other one
  tapped, and one run stages a merged creature forward of its row.
  `a_badge_over_its_card_stays_upright_as_the_card_taps` holds the upright
  one at rest and a quarter, half and nine tenths of the way round.
- It grows to `×99` (`BADGE_W`) and no further; three digits are set smaller
  to fit (`badge_cap`).
- It lies at the strip's height, half a row step over its card's face and a
  step under the next card's (`a_badge_lies_on_its_card_and_under_the_next_one`).
- Nothing of it reaches past the print's border onto the art
  (`nothing_of_the_badge_reaches_past_the_printed_border`).

Until #210 the count was the job of a function (`table::stack_badge`) that
nothing called: 54 Goblins drew as one Goblin, the slab under the card was
the only cue, and a pile's depth is capped. A pile never wears a count
(`Placement::badge` is zero for it); its size is the deck under it and the
seat bar's number. The hover preview wears the same badge, because it is the
table card held up larger and the count is the one thing its art cannot say:
a UI node hanging off the card's turning frame rather than off the face,
whose node clips to the card, so it turns with the front and hides at the
quarter turn. It stands over the card (`badgemat::PREVIEW`), as on a duel's
felt. The panel is placed as though it were the badge's reach taller, so a
preview opened at the window's top edge keeps its count on the screen, and
the bubble's clip lets it out as far
(`a_preview_keeps_its_count_badge_on_the_screen`). `BoardModel::group` is
how it and `/state` find the card a pointer is on.

## Showing depth and choosing members

**A merged card is a stack** (#261: "wie ein Stapel gerendert"). It stands
on its deck: the top card at the deck's height (`stack_rise`) and the cards
under it as slabs, children of the card built by `table::sync_stack`. A slab
is a card with no print — nothing under the top card carries an image — and
the slabs alternate between the back and a lighter edge (`SLAB_EDGE_COLOR`,
twenty-odd display levels over the back), so the layers stripe.

- **A merged permanent** steps its slabs out **to the left**, each
  `layout::PILE_JOG` (0.08 card widths) past the one above it, and shows **at most five** of them
  (`PILE_SLABS`, at most five). The count badge says
  how many there are. Left in the seat's own frame, tapped or not: a tapped
  card is turned a quarter about its face, so its slabs are laid again along
  its own −y when it taps (`table::pile_slab_transform`,
  `a_pile_steps_out_to_the_left_five_cards_at_most`,
  `a_pile_lays_its_cards_again_when_it_taps`). The row keeps the room they
  take (`layout::pile_reach`; `rows.md` §"A row stands in sections").
- **A zone pile** (library, graveyard, exile) keeps one slab per card up to
  fourteen (`stack_layers`), jogged right and left in turn and further out
  the deeper it lies, from half of `PILE_JOG` to all of it
  (`table::slab_transform`, `slab_color`).

The slabs wore the top card's identity paper while the frame had a paper to
wear, and at 0.012 a card that paper was all that showed; with the frame
gone, twenty Forests read as one Forest on a dark block until #298 widened
the jog and striped the edges (`a_pile_shows_its_layers`). In a fan a pile
lies over its neighbour as its card does: a slab has no print, only an edge.
The library stays backs all the way down, face down (CR 401.2;
`a_library_is_backs_all_the_way_down`), except for an explicitly revealed top.
That face can be previewed; the library still cannot be browsed. A changed top
stays hidden through a land's entry decisions, including a shockland's life
payment (CR 401.5).

The deck follows the count. `sync_stack` rebuilds the slabs and the
contact shadow when the count changes, and nothing when it does not — rebuilt
rather than moved, because `ground_the_shadows` remembers a flier's resting
shadow by entity. Until #274 the deck was built once, when the card was
spawned: a group of Treasures growing from two to twelve under the same top
card kept one slab under a card that had risen to stand on eleven
(`the_deck_follows_the_count`).

**Identical permanents pile from two, on any row**, cards and tokens alike
(`board::group_objects`, eight Forests and three
Llanowar Elves on a roomy board are a `×8` and a `×3`, not eleven cards in a
line). It used to wait for a row to fan, because a second Forest swallowing
the first without a count was `docs/dev/observed-faults.md` 19; the badge
and the slabs now say what that card did not.

Three guards keep the merge honest:

- objects merge only when every visible difference matches
  (`PublicObject::summary_key`): name, card or token, controller and owner,
  status (tapped, face down, …), the projected types, colours and keywords,
  P/T and the printed P/T under it, damage, loyalty, counters, Class level, what is
  attached, summoning sickness and any granted mana. So a pile splits by
  state: summoning-sick, tapped and neither are three piles, and a Soldier
  with lifelink stands beside the plain ones
  (`sick_tapped_and_ready_are_three_piles`). `a_counter_is_never_merged_away`
  holds every member of every pile to its top card's counters, damage, P/T
  and status, and goes red with counters taken out of the key;
- objects with individual identity never merge, however identical they look —
  attacking or blocking (sent), enchanted, equipped, or targeted by the stack;
- a face-down permanent never merges: two morphs look alike to the table and
  are not alike to their controller.

**In a choice, a merged card is a pool**. What the answer being built
proposes for a permanent — declared at a defender, blocking an attacker,
picked as a target, or a permanent the mana plan on offer would tap
(`board::Proposal`, from `crate::proposals`) — is part of what it is merged
on, so the proposal splits the card the way a sent declaration does (five
Forests paying `{G}` are a lit `×1` beside a dark `×4`,
`the_lit_lands_are_the_ones_the_plan_names`): three of twelve Soldiers declared at a seat are a `×3`
stepping forward beside a `×9`, two sent at a planeswalker a card of their
own again. `table::track_proposals` rebuilds the board the frame the answer
changes, whichever door changed it. A click on a merged card is
`Interaction::toggle_group`: on the undeclared card it adds the next member,
on a declared one it takes the newest back. It draws past each card's first
member (`pool_order`), because a card is drawn as its first member and
taking from the back handed the declared card a new one on every click —
measured on thirty Elves as 31, then 30, then 29, a card replaced each time.
Now both cards stay the entities they were. The first split re-centres the
row once (one card becoming two moved the `×29` from x 864 to 828 on a
duel's row), so the second click lands where the card now is, and every
later one where the second did. A declared card draws one arrow, from its
first member (`combatlines::wanted_lines` finds no card for the others);
its badge says how many it carries. `⇧`-click and `⇧E`
(`Action::ActivateGroup`, `input::activate` with `whole`) take the whole card:
`toggle_all` adds members until the choice refuses one (a full answer, a
blocker the focus cannot take), and on a card with nothing left to add it
takes them all back. Until #210 a click toggled the drawn member only, so
the second click on twelve Soldiers took back the first and the whole card
stepped forward for a declaration of one. Sent attackers still stand one
card each; merging them by defender is its own change, because blocking two
of a merged five needs a focus that walks to the next unblocked member.
