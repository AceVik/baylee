# Revealed cards and the Seen notebook

[Documentation](../README.md) › [Client](../client.md)

**What this is.** What you may read again after a reveal. **Normative.** **For** players and developers.

**In short.** Read the sheet at your own pace. Fold it or put it away and reopen Seen from the eye beside a player. A remembered card may have left a hand without anyone seeing which card moved.

### Another seat's reveal is held up

A reveal shows a card to every player (CR 701.20a). The log names that
card even if the next view has it face down in a library. A look, a search
and a private draw do not do that. The client never asks for a card or
sends an answer to open, read or close this sheet.

**What comes in.** `poll_host` gives the same tail and view to
`Reveals::take` and the game log. Only a new `Revealed` line can raise a
sheet. It must name another seat and a `Known` card or registry token.
A card already on this seat's question (`looking_at`) needs no second
picture. A tail from line zero and its continuations at the same view
sequence rebuild the notebook silently. Seeking in a replay starts again
from the chosen perspective's log.

A public hand or library origin can travel on the line. A following move
of the very object in the same tail gives the route. A public source
identified by the host for a search or a revealed draw is a preview link.
Announcing a cast or an ability alone cannot identify the effect resolving
when a card is shown. Leave a missing fact out.
The turn and phase are those of the reveal, even if it waits until later.

**What stays.** One seat's cards with the same cause in one frame share
a page. A repeat
in that turn counts on the same page when the cause and cards agree.
Without a named cause the same objects must have been shown. The oldest
of more than six waiting pages leaves the queue. The page being read
never times out. Previous and next also reach pages put away this turn.
Done, the cross, Escape or a downward swipe put away one page. Done with
all puts away the queue. The minus leaves a pill with a picture. The
three dots choose large, small or notebook only, separately for teammates
and other seats. The device saves those preferences.

The paper, header, chips and figures come from the zone dialog. One card
has its printed name, mana, type, rules and earlier sighting beside it.
For a fixed cost the public count of lands and untapped lands stands next
to the printed mana symbols. Colours, other sources, extra costs and timing
can change whether the spell is legal. No line predicts a play. Up to six
cards stand in a row. A shared route is said once. From seven on, type
groups and a column of figures accompany a list or pictures. Press a type
in the figures to see only those cards. Press it again for the whole page.
The figures still count the whole page. The view switches stand beside the
title. The phone keeps Done below the facts or the figures. A question
other than priority or an open zone browser takes the space back.
The page, its scroll position and
its folded state survive the interruption. The result suppresses
reveals and leaves the notebook accessible.

**Seen.** The notebook is local to this game and perspective. Open it
from the sheet, the eye at a plate, a reveal in the log or the finished
log's caption. Hover over the eye or hold a finger there for small cards.
The arrow in the notebook changes seats. Each seat has a hand and a list
of the cards seen from its deck. The hand switch shows only cards certain
to be there. The eye in the sheet includes uncertain sightings. The total
is given when the opening hand and library counts establish it. This
player's page shows what was
publicly known about this hand. A rule showing a hand supplies that hand
directly. A private disclosure does not.

Count copies by card identity. Two shown together are two. A public play,
discard or move accounts for one copy, even under a different handle.
An unseen departure makes the remaining sightings uncertain. An empty
hand strikes them all. Public zones in the view settle where the cards
are now, including resolutions with no separate movement line. A pin
keeps a small print beside its player until it is released or seen
elsewhere. Four can stand at once.

**Drawing.** `hud::revealed` keeps its own root through overlay rebuilds.
A card travels for 260 ms, starting 45 ms after the preceding one until
the 700 ms limit. A known destination can receive the dismissed card in
180 ms. Reduced motion uses a fade. The last frame restores the layout's
transform and retires the motion. There is no veil over the table.
See [the keyboard map](../keyboard-map.md) for the controls.
`POST /reveal` in a development client stages a local scene. It accepts a
seat number or name in `player`, visible names in `cards` and `cause`,
and zone names in `origin` and `destination`. It changes neither the game
nor the log.
