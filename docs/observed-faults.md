# Observed faults — from live play, 2026-09-08

Reported by the project owner while playing, plus what measurement has and has
not confirmed. Nothing here is fixed. An entry is promoted out of this file
when it has a test that fails for the right reason.

The point of the file is that a fault reported from a real game is worth more
than one found by reading, and it is also the easiest kind to lose.

## Client

### 1. Card images not loading — FOUND AND FIXED

Reported: "Kartenbilder werden nicht geladen/angezeigt."

**The cause was the build, not the client.** Bevy's `WebAssetPlugin` registers
the `http` and `https` asset sources behind two separate cargo features
(`bevy_asset/src/io/web.rs`, `#[cfg(feature = "http")]`), and the workspace
enabled only `https`. The gateway's art mirror is `http://127.0.0.1:28766/art/…`
in development, so every picture a signed-in client asked for died at
`Asset Source 'AssetSourceId::Name(http)' does not exist` — 134 of them in one
launch. The card fell back to its constructed face and the library pile to a
grey slab, which is exactly what "the images are not loading" looks like.

What kept it hidden for a week is the asymmetry: `use_art_base` is only called
from the lobby's `/auth/config` callback (entry 2), so a client launched with a
`SeatTicket` never adopts the mirror, stays on the `https` CDN, and draws every
picture perfectly. The two paths disagreed, and the healthy one was the one
being measured. The measurement below is right and was taken on that path.

Fixed by enabling both features, with
`textures::a_card_picture_can_arrive_over_either_scheme` asserting the pair.
The same defect was **both** of the owner's first two reports: the card *backs*
come from the same base (`images::back_url`), which is why face-down piles were
grey. It was also the third — "I miss the glowing for playable cards" — because
the gold ring was still being drawn the whole time, around a dark rectangle on
a dark bar. With the art back, the two lands in a seven-card hand light up
again.

*The original entry, kept because the two dead hypotheses are still worth not
chasing:*

Measured instead: on the offline path (`house_duel`, no gateway) seven cards
in hand rendered with full art and printed text. The gateway's own route is
sound — `GET /art/small/front/3/a/<uuid>.jpg` answered `200 image/jpeg`, and a
cache miss made the gateway fetch from Scryfall itself.

Two hypotheses died on the way and are recorded so they are not chased again:

- The nil-UUID guard in `images::image_url` looked like the cause; its own
  comment says it exists for "a preset with no real print table". The preset
  that carries `Uuid::nil()` is behind `#[cfg(test)]` (`host.rs`), and the real
  offline preset goes through `decks::reference_print`, which uses the card
  definition's actual `scryfall_id`.
- `board.rs::a_board_resolves_end_to_end_into_fetchable_image_urls` already
  proves the model resolves a printing to a fetchable `.jpg`.

Still needed: the conditions under which the owner saw it. A gateway game, the
deck builder, and the table are three different paths.

### 2. The art base is set on one path only — FIXED (c159c60a67)

One system follows the lobby's session now (`art_follows_the_session`): the
mirror while signed in to a gateway that has one, Scryfall everywhere else,
offline play included. The mirror serves a session only, so that is meant.

`images::use_art_base` is called in exactly one place,
`baylee-client/src/lobby/http.rs`, from the `/auth/config` callback and only
when the gateway answers `art_cache: true`. Every other way into a duel —
offline play, and a client launched with a `SeatTicket` through `BAYLEE_GAME` /
`BAYLEE_SEAT_TOKEN` — leaves `ART_BASE` unset, so `art_base()` falls back to
`SCRYFALL_CDN` and the client fetches from Scryfall directly.

It works, which is why nobody noticed. It also defeats the reason the mirror
exists: `art.rs` opens by explaining that four seats at a table otherwise pull
the same pictures four times, and `docs/legal.md` §3 puts the rate limit on the
gateway for the same reason.

### 3. A fetchland puts mana in the pool instead of searching — FIXED (46247005e1)

A granted mana ability outranked the fetchland's own; the client-core test
in `interaction/tests/priority.rs` holds "the fetchland tapped for mana
instead of searching".

Reported: "Fetchland Effekt fügt irgend was in den Manapool statt mich ein
passendes Land aus der Bibliothek auswählen zu lassen."

The card is not the fault. `crates/cards/sets/2002/src/ons/flooded_strand.rs` is
an `activated!` with `CostPart::TapSelf`, `SacrificeSelf`, `PayLife(1)` and
`Effect::SearchLibrary { finds: &[Find::BATTLEFIELD] }`. There is no mana
ability on it.

So the fault is in the client's click path. The two shapes that would produce
exactly this symptom: a land treated as a mana source without reading its own
`mana_ability` flag (CR 605.1 makes a mana ability the exception, not the
rule), or a `ManaRun` owning the click. Reproducing it needs a fetchland put in
hand deliberately rather than drawn.

## Engine

### Training robustness audit, 23 October 2026 — two offer-contract gaps

Reproduced by `baylee-train fuzz`, run
`~/baylee-data/v4/checks/parallel-engine-audit`, name
`codex-r3-resource-audit-20261023`, first seed 970001, deck seed 971001,
72 generated working decks, chaos 0.2. Both remain unfixed:

- Game 127 (seed 970128): banding offers selecting two members without
  banding, then rejects the selection. The offered question has `min: 0`,
  `max: 2`, `total: None`; its `answer_fault` reports no fault. The missing
  bound belongs in the machine-readable question.
- Game 208 (seed 970209): the question offers three attackers and no count
  cap; selecting all three passes its checker, then apply rejects it as
  "too many attackers declared". An offline replay verified all 301 accepted
  inputs and reproduced the refusal without changing state. The aggregate
  `AttackRules::max_attackers` restriction is missing from the offer.

See the [training log](history/trained-ai-v4-codex-run-2026-10-22.md) for the
record/probe paths and repair boundaries. These are distinct from v4's invalid
priority-pass fallback for a number question, which was fixed and replayed.

These four came from one game and have not been investigated yet.

### 4. "Mein Mana ist verschwunden"

Floating mana lost when it should have been held. Needs the step it emptied at
— mana empties at the end of each step and phase (CR 500.5), so the question is
whether it emptied *early*.

### 5. "Beim Gegner wurde das Mana nicht enttappt"

Read as: the opponent's lands were not untapped in their untap step.

### 6. An ability whose source was exiled in response

Ondu Cleric's enter trigger was on the stack; Path to Exile exiled the Cleric;
the ability did not do what the owner expected. CR 113.7a is the rule that an
ability on the stack is independent of its source.

### 7. Path to Exile gave no life — MISATTRIBUTED, and it uncovered a real one

Reported as "hätte mir 1 LeP geben sollen (wegen Ondu Cleric, 1/1)".

Path to Exile gives no life to anybody. Its printed text is "Exile target
creature. Its controller **may search their library for a basic land card**,
put that card onto the battlefield tapped, then shuffle", and
`cards/path_to_exile.rs` implements exactly that
(`Effect::OptionalBasicLandSearchFor { player: ControllerOfTarget }`). The life
in this interaction could only have come from the Cleric's own trigger.

And that trigger resolving to nothing is **correct**. Ondu Cleric gains life
"equal to the number of Allies you control", and `CountOf` is evaluated when
the ability *resolves*. Path exiled the Cleric first, so at resolution the
count was zero. The ability did resolve; it resolved to nothing. Reported
faults 6 and 7 are one event, and the engine got it right.

What this did uncover is a genuine divergence, unrelated to the report.
The oracle text is "**you may** gain life equal to the number of Allies you
control" — the "may" is a choice the player is entitled to make, and
`cards/ondu_cleric.rs` implements an unconditional `Effect::GainLife`. There
is no optional-effect primitive in `baylee-cards-dsl` at all, and Ondu Cleric
is the only card in the pool whose text contains "you may gain". So this is
not a typo in one card: it is a hole in the DSL that one card is currently
sitting in, and `xtask validate` did not catch it because the header and the
`CardDef` agree — they are both missing the same word.

Two consequences worth separating. Gaining life is almost never something a
player wants to decline, so the *practical* cost is near zero; the cost that
matters is that the rule "a generated or hand-written `Implemented` means the
card does what it prints" is not currently true here. Either the DSL learns to
express a may-effect and the card uses it, or the card drops to
`Coverage::Partial` and says why.

### 8. The untap step reads correct — needs the exact turn

"Beim Gegner wurde das Mana nicht enttappt."

`progress.rs::untap_step` untaps permanents whose `controller` is the **active
player**, which is what CR 502 describes: a player untaps their own permanents
in their own untap step. An opponent's lands staying tapped during *your* turn
is therefore right, and only staying tapped through *their own* untap step is
a fault.

The report does not say which it was, and the two look identical on screen if
the phase rail is not being read. Needs the turn and step.

## Second play session, 2026-09-08 evening

Reported by the owner after a longer game. Grouped by where the work lands,
not by the order they were told, and nothing here is fixed yet.

### Client — frame and flow

9. **"You have priority [OK]" reads as a gate.** The prompt looks like a modal
   that must be dismissed before play can continue. It is not, and that is
   exactly the problem: an acknowledgement button on a window that grants
   rather than asks. The phase controls already show what a non-blocking
   affordance looks like.

10. **The phase rail stops at steps nothing can happen in.** Untap, upkeep,
    draw, damage and cleanup should not be default stops. Cleanup may not
    belong in the rail at all — a player gets priority there only when a
    trigger or a discard puts them there (CR 514.3a).
    *Fixed:* `STANDARD_STOPS` keeps the main phases, the two declarations and
    the end step (23373b694f).

11. **Too much confirmation.** "Tap to draw" should be one gesture: the card,
    the effect, done. The two-stage arming line is drawn in the wrong place
    for abilities whose whole cost is a tap.

12. **Hand order.** The hand must keep the order the cards were drawn in.
    *Fixed:* the model no longer sorts it by playability
    (`board/tests/openings.rs`).

### Client — zones and the board

13. **Graveyard and exile are not readable.** Both should be visible at all
    times, and clicking a pile should open that zone in the search dialog —
    sortable, searchable, scrollable. *Fixed* (1ec8fda880, b571f024a7, and
    entry 52 below).

14. **Creatures lay out badly, and tokens make it worse.** Overlaps that
    should not happen once tokens are on the table.

    *Fixed.* A card taps by turning a quarter of the way round, so it claims
    its long side of a row and not its width — and `pack_lane` packed to the
    width, so every tapped land and every attacking creature sat 0.14 units
    inside each of its neighbours on a row with seventeen units to spare.
    Tokens only made it louder: more cards, tighter pitch, the same fault.
    Every cell is `CARD_SPAN` wide now, so nothing overlaps and tapping moves
    nothing — the cell was always the right size and the card turns inside it.

15. **Tokens render ugly.** They should carry pictures the way other clients
    do.

    *Fixed for the tokens the registry defines.* A token has no printing, so
    the board model asked for no image at all and the renderer fell back to
    drawing the card's own face — which is what a flat coloured rectangle
    with a name across it was. An `ImageKey` now names a `Print` **or** a
    `Token`, the id being the one the engine already stamps on the object,
    and each of the fourteen `TokenDef`s carries the Scryfall id of a printed
    token card. Chosen one at a time rather than by search, because the
    picture carries the token's printed text: the Angel is the Shadows over
    Innistrad 4/4 with flying and *not* one of the many 4/4 Angels with
    flying and vigilance, and the Army is the Lord of the Rings Orc Army,
    since no card prints a bare "Army".

    Still bare: a **copy** token. It is a copy of a card rather than of a
    registry token, so it carries no token id and there is nothing to look
    up. That is entry 16 below, not this one.

    *Reopened by the owner, 17.11.2026* ("many tokens have no matching image,
    and in the Alt format they are also rendered too poorly"): the 223 tokens
    a reader generated carried no picture at all, and their text face had no
    keywords, said "Rules text unavailable" for Treasure, Clue and Blood, and
    did not say it was a token. *Partly fixed:* 60 generated tokens now wear
    an exactly matching printed token card (`docs/client.md` §"Where a
    token's picture comes from"); the other 163 keep the text face, which now
    reads "Token …", lists the keywords and gives every card token's
    sentence but Brisela's and Jace's. Open: the 163 (102 have no printing of
    that name in the deck archive, 13 have abilities of their own, the rest
    differ in a characteristic; a full Scryfall token feed would find more),
    and an original portrait for `TOWER_SEEDLING`.

    The gateway's mirror needed no change to serve them: `/art` is keyed on a
    well-formed id and the two shards derived from it, never on membership of
    a print table, so a token id it has never seen is fetched and cached like
    a printing. Worth writing down rather than assuming — a route that *did*
    check the table would have 404ed every token on the lobby path while
    working perfectly under `dev-table`, which fetches straight from the CDN
    (entry 2), so the fault would have been invisible to every test made here.

16. **A copy has no provenance.** A permanent that entered as a copy of
    something else says nowhere what it copied, and the copy's own abilities
    were not offered ("tap: draw a card" on a copy that has it).

    *Half fixed: it is drawn as the thing it copied now.* `card` is the
    cardboard and `name` is the projection, so the two disagree on exactly
    the permanents that are copying something — that disagreement is the
    test, `ImageSource::Card` is the key it produces, and
    `baylee-client-table/src/cardart.rs` is the registry lookup that turns a
    projected name back into a card. A Clone wearing Llanowar Elves is a
    Llanowar Elves on the table, and a copy token that had no picture at all
    has one. The *exact printing* copied is the one thing that would need a
    view change, and it is worth nothing: a printing is not a characteristic
    (CR 109.3) and so is not copiable (CR 707.2).
    The abilities clause is the engine half of this entry and is not what
    the drawing touched.

    *And the provenance the entry is named for is drawn now* — two offset
    cards in the top-left corner, `board::Provenance::Copy`. It is a mark on
    the card rather than a protocol change because the original never left:
    `PublicObject::card` is still the Clone — and that original is reachable
    now: hovering a copy stands its own card, captioned, at the foot of the
    preview (`board::original_of`, `hud::hand::underneath_place`). The ask
    was "a symbol-sized card beside it, hoverable into the card preview",
    and *beside it* still has two readings nothing here has chosen between:
    beside the permanent **on the felt** is a second card entity placed
    through `sync_scene` and a hover path that previews an `ImageKey` rather
    than an `ObjectId` — scene and HUD work; **on** the card face is a second
    texture binding on `CardMaterial` and both card shaders, a material
    change. Beside the *preview* is the third reading, is what is drawn, and
    commits to neither.

    *And a copy of a token is a copy too, which it was not.* Both the mark and
    the art were found by handing the **projected** name to a lookup that knew
    only cards, so a permanent copying a *token* — a Clone on a Soldier —
    answered `Printed`: no card is printed "Soldier", the art fell back to the
    Clone's own picture, and the table showed a Clone with "Soldier" under it.
    The seam is widened rather than doubled: `board::Registry` carries the
    lookups and `board::Wears` is what they answer, `Card(index, face)` or
    `Token(id)`, so one judgement covers a copy of either and the picture
    comes out of whichever table named it. The second lookup is
    `tokenart::name` and it is not symmetry — the card arm compares indices,
    which is sound only because no two cards in the pool are printed alike,
    and two *tokens* are: a chit is compared by the name its own id carries or
    the 2/2 Shapeshifter would be judged a copy of the 1/1 and drawn as it.
    What stays: a copy of *either* Shapeshifter is drawn as the 1/1, because a
    projected name is the whole of what a copy carries.

17. **Copy tokens are indistinguishable from the real card.** A token needs a
    mark that says token.

    *Fixed.* A filled disc in the same top-left slot — round against the copy
    mark's rectilinear two cards, which is what still separates the pair at
    the distance where neither glyph resolves. `board::provenance_of` answers
    both with one value of three, and that is what makes them exclusive: a
    token a copy effect made is a **token**, because the chit is the whole
    truth about it and there is no original to go and look at.

    Fixing it turned up a second fault in the same field. `CardGroup` had
    `is_token: bool`, computed as `card.is_none()` and read by nothing — and
    `card` is also `None` for a face-down permanent a seat may not look at,
    so every opponent's morph was a token in the model. It answers
    `Provenance::Printed` now and wears no mark. What it *should* wear is a
    card back, which nothing here draws: no file in `baylee-client` or
    `baylee-client-core` reads `ObjectStatus::is_face_down` at all.

18. **A creature entering as a copy from another card's effect** arrives on
    the stack with no explanation of why.

19. **The first land played vanished, reappeared and vanished again** — while
    still being counted. A rendering or lane-packing fault, not a rules one.

    *Fixed, and it was the lane packing.* Identical permanents collapsed into
    a counted card on every board rather than only on a full one, so the
    second Forest swallowed the first; tapping one for mana split them apart
    again, the summary key carrying the tap; untapping put them back together.
    Nothing was ever miscounted, which is exactly why the count stayed right
    while the card was gone. The collapse is gated on the row actually running
    out of space now. Its one visible cost is at the threshold: playing the
    fourteenth land on a duel's row snaps thirteen cards into one stack in a
    single frame, which `Motion` glides — and a board sitting *at* thirteen
    flips between the two every time a token dies and comes back, which is
    the version a player will actually notice.

    Since #210 the gate holds for cards only. Tokens merge from two on any
    row, and a merged card says `×N`, so a token splitting off when it taps
    is the count changing in front of the player rather than a card
    vanishing — which is what the owner asked for.

    The gate made `pod_width` load-bearing, and it was wrong: one number for
    the whole table, read off the *first opponent's* row. That is only ever
    right on a table nobody has focused, where seats divide the ring evenly.
    Focusing an opponent widens that seat and shrinks the others — measured
    at two seats: 14.70 units for the local pod against 23.71 for the focused
    one — so the local board was being gated against a row half again its
    size, and at three seats or more every unfocused pod was gated against
    whichever seat happened to sit at ring index 1. `BoardModel::from_view`
    takes a width *per seat* now.

    Since #263 the gate is gone, and the width per seat with it: identical
    cards pile from two on any row (the owner, 25.09). The fault was a card
    vanishing with nothing to say where; a pile now says `×N` and shows its
    slabs, and a tapped Forest splitting off is the count changing in front
    of the player.

20. **Target selection needs a real design.** Attacking and every other
    "choose a target" step.

    *Built* (e75533d614 and after; a seat is a pick since). `docs/proposals/redesign-proposal.md` §10 is the design
    and §10.7 the six commits it lands in. One model carries all of it: a
    pick is a pair — a thing, and what it is pointed at — so an attacker
    against a defender, a blocker against an attacker and a target against
    its spell differ only in *who supplies the second half*, which is a fact
    the engine already gives us in each case. What the engine offers is lit
    with the perimeter light, which is free precisely while a question stands
    (`legal_actions()` is `None` outside priority, so nothing is activatable
    then); what it does not offer is drawn exactly as it always is, because a
    felt that darkens under every spell says the same thing twice. `Space` is
    the one send at every count and `Esc` takes back one pick.

21. **Reanimation works but does not flow.**

### Engine and cards

22. **Equip does nothing.**

23. **"Spend mana as though it were mana of any colour" has no effect.**

24. **A card with Waterbend 6 is broken outright** — it asked for 99 targets,
    cost 5 mana, could not be given targets, answered "invalid targets or
    costs", and left the game unplayable from that point. The worst of the
    lot: it ends the game, not just the interaction.

    *Three separate faults, all fixed, and a UX point open.* Waterbend is an
    optional additional cost paid convoke-style, so the cast asks "waterbend
    {6}?" and then "tap what you like to help pay"; taking the first and
    declining the second leaves `{7}{U}{U}` against five lands, which the
    engine has to refuse.

    - **Fixed.** The refusal walked the priority round on to the *next seat*
      — `advance_cast_wizard` resumed through `run_until_choice`, and to
      `priority_round` a holder who is no longer being asked has taken their
      turn. CR 601.2h reverses the whole casting, priority included. That is
      the whole of "unplayable": `EngineServer::refused` re-sends the
      refusing seat's snapshot, and `Session::snapshot` puts the choice in
      front of the seat being *awaited*, so the caster got a table with no
      question on it while the seat that held the question was never pumped.
    - **Fixed.** "99 targets" was literal: the convoke stage published
      `Pending::ChooseTargets` with `max: 99` as a sentinel. It carries a
      `TargetPrompt` now, is bounded by what is on the table, and reads "tap
      creatures or artifacts to help pay". Delve had the same two faults and
      got the same two fixes.
    - **Fixed (#229).** `spirit_water_revival.rs` declared plain
      `convoke: true`, so the tapping was offered on the un-waterbent
      `{1}{U}{U}` cast as well, and paid its `{1}`. It is `waterbend = true`
      now: taps are asked only once the waterbend is paid, and pay its `{6}`
      and nothing else (CR 701.67b).
    - **Open, UX.** The kicker is offered as a yes/no with no indication that
      answering yes cannot be paid. A player should not be able to walk into
      a refusal the client could see coming.

25. **Manual taps must stay possible** alongside the auto-tap that already
    works well.

## Third pass, 2026-09-08 — from the screenshots

Two faults seen in a four-player table photographed for a friend. Both are
about the table itself rather than the rules, and both are fixed.

26. **Cards on the battlefield z-fight.** *Fixed.* Not precision: the two
    quads were at *exactly* the same height. Every card on a lane was placed
    with a lift of `0.0`, so a fanned row — which is overlap by definition —
    left the depth test deciding per pixel, on the last bit of an
    interpolated float, and it decided differently as the camera moved. The
    covered card's art came through the one on top in bands. A row now rises
    by `LANE_RISE` from its first card to its last, shared out over however
    many cards are on it so a long lane cannot ramp; the whole rise is
    smaller than the gap a card already floats above the felt, and the order
    it imposes is the one a fan wants anyway — each card over the one before
    it.

    Why a four-player table is where it showed: a lane fans as soon as it
    holds more than it has room for, and that was about *six* permanents at
    four seats, because of entry 27.

27. **A seat's board is too narrow at four players.** *Fixed.* The ring was
    sized by inverting the arc formula for `MIN_POD_WIDTH` — a closed form
    for a quantity no seat is ever handed. What a seat actually gets is
    `pod_half_width`: the tighter of that arc and the true distance to its
    nearest neighbour (the ring is an *ellipse*, and the seats on the flanks
    sit far closer than a circle of the same mean radius puts them), less a
    pile strip on each side. So the solve aimed at 10.0 and delivered 6.10 at
    four seats, 4.01 at five and 3.31 at six — four cards on a row whose
    constant promises seven, and five seats came out narrower than six.

    The ring is now solved by bisection over `pod_half_width` itself, which
    is the property that was missing: the search asks the same function the
    width is read from. Measured at the duel HUD's aspect, four seats go from
    6.10 to the full 10.00 and five from 4.01 to 7.86. Two ceilings bound it
    (`MAX_RING_X`, `MAX_RING_Y`), because past them `CameraRig::home` runs
    into `MAX_DISTANCE` and the near mats slide under the hand bar — which
    the old layout was already doing at five, six and eight seats on a
    portrait canvas. Crowded tables stop there and fan, which is what fanning
    is for.

    *Open, and new:* on a canvas taller than it is wide the ceiling now binds
    from three seats up, and a pod there comes out about two units — a fifth
    of the promise. It is not a regression (the old layout clamped the camera
    at exactly `MAX_DISTANCE` in the same cases, which is the failure the
    ceilings exist to stop), but a portrait table is a fanned table, and the
    answer for it is probably a different arrangement of seats rather than a
    bigger ring.

    Entry 29 then took five seats the rest of the way, to the full 10.00, and
    moved the portrait bound out with it: at aspect 0.60 a table of three now
    gets 9.8 where it got 2.0, and four gets 7.9. Five and more still fan.

28. **Every seat but the near and far ones had its board back to front.**
    *Fixed.* At four players, seat 1 sat at `(12.53, 0)` with its creature
    lane at `(14.17, 0)` — *further* from the middle than the seat itself —
    and its lands at `(10.88, 0)`, facing the channel. Its library stood on
    its left hand. The whole board was mirrored, and combat happened behind
    the player's back.

    The ring placed a seat at `(rx·sin θ, −ry·cos θ)`, which walks
    anticlockwise from the near edge, while every frame built out of
    `facing` — `away = (sin f, cos f)` in `lane_center`, `side = (cos f,
    −sin f)` in `pile_center` — is a *clockwise* rotation. The two agree
    exactly where `sin θ = 0`, which is to say at the near seat and the seat
    opposite: a duel is right, and nothing else is. The one test on lane
    order asked the local seat of a two-player table.

    The centre formula is negated now, which fixes the frame and the seating
    order together: the next player in turn order sits on the **left**, as
    the module doc always said and as Magic's clockwise turn order means at a
    real table. `seats_are_ordered_clockwise_in_turn_order` used to assert
    the opposite; `lanes_stack_from_the_table_centre_towards_the_seat` now
    asks every seat of every table from two to eight, at two aspects.

29. **The flanks of the ellipse were far tighter than the rest of the ring.**
    *Fixed.* Sides were spaced by the angle that parameterises the ellipse,
    not by distance along it, and on a wide ring those are nothing like the
    same thing: at six seats on a 19.9 × 11.2 ring the two flank seats sat
    11.2 apart while the near seat had 18.1 to its neighbour. Every seat then
    got the tightest pair's answer — 4.8 units, three cards — including the
    seats with room to spare.

    Two changes, and they only work together. `sides_on` now walks the ring
    and places sides at equal *distances* (a 256-step polyline; the perimeter
    of an ellipse has no closed form), and each side's angle is the ellipse's
    inward normal rather than the parameter angle, so a mat is square to the
    table it is drawn on. And `side_half_widths` answers per side, from a
    separating-axis bound against the neighbours that side actually has,
    instead of one number for the whole table.

    Measured at the duel HUD's aspect: four seats 10.0 → 12.0, five 7.9 →
    12.0, six 4.8 → 9.9, eight 2.0–2.7 → 6.4.
    `no_two_seats_play_on_the_same_table` is the guard: a separating-axis test
    over every pair of footprints at every seat count, four aspects and with
    an opponent focused, which the old width rule — a bound on the distance
    between two *centres*, which says nothing about two rectangles turned to
    face different seats — failed from three seats up on a portrait canvas.

    The floor is the one place mats may still meet: a board is never narrower
    than one card, and a table crowded past that overlaps rather than drawing
    a mat a card does not fit on. The answer there is to seat fewer players.

30. **The bound was measured along the wrong line, and the boards paid for
    it twice.** *Fixed.* Two rectangles miss each other as soon as *some*
    line separates them, and for two rectangles four candidates suffice —
    each one's lane axis and each one's depth axis. What entry 29 left behind
    tried exactly one line, the one joining the two middles, which is sound
    and far too careful: at four seats it held every board to 10.0 when the
    near board could have been 13.7 without coming within a unit and a half
    of the seat on its left, whose mat lies *across* the table and takes up
    `half_depth` of the width rather than its own. The ring then grew to buy
    back width that was already there — 12.70 × 6.05 where 10.55 × 4.98 would
    have done, and four units of camera distance with it.

    With the right axes, four seats at the duel HUD's aspect: 10.0 units at
    23.7 of camera distance where it was 10.0 at 27.4. That headroom is what
    `MIN_POD_WIDTH` then spent, 10 → 12: eight cards a row for everybody up
    to five seats, 42% of the framed span against 38%, for two units of
    distance. Thirteen was measured too and refused — five seats is the table
    the camera has least room for, and it would have left it at 45.8 of a
    `MAX_DISTANCE` of 46.

    One board for the whole table, too. Widths had briefly been per side,
    each side taking what its own neighbours allowed; a table where one
    player's ground is wider than another's is a table where the wider ground
    is the one being played on. What is per seat now is only the focus, and
    it borrows from the other opponents rather than from the local seat,
    which used to drop from 10.0 to 8.5 at four seats every time a player
    looked at somebody else.

31. **Every card in the preview was drawn at half width.** *Fixed.* Entry 28's
    sibling: shift turning any card over meant the preview always builds both
    faces, and the two of them sat in the frame's flow as two items in a row
    one card wide — so taffy shrank each to half of it. `Visibility::Hidden`
    does not give a node's place back; only `Display::None` does, and a face
    that left the layout would resize the frame halfway through the turn. Both
    faces are absolutely positioned now, one on top of the other.

32. **A two-headed table came out twice the shape it asked for.** *Fixed.*
    The ring is sized so the whole span is the shape of the canvas — that is
    what `ring_for` is — and it measured the span as one board per side. A
    side of two reaches twice as far along itself, so the table was twice as
    wide as it asked to be: the camera fitted it by width, all four boards
    sat in the top half of the window, and the bottom half was bare felt.
    The busiest side's party divides the width now, and the team test asserts
    the span's shape as well as the seating.

33. **The shot framed the box around the table, not the table.** *Fixed.*
    Seats sit on a ring, so the corners of the rectangle around them are bare
    felt — at three seats the two that matter are a good four units outside
    anything anybody plays on — and the camera fitted those. It filled 86% of
    the width it was given and 81% of the height, binding on neither, which
    is a camera that could have come in and did not. Every card at the table
    was drawn smaller for felt nobody uses.

    `TableLayout::corners` is `extent` at the other tightness, and the
    horizontal fit asks each corner about its own depth — a mat at the near
    edge needs more room than the same mat across the table. Every pair of
    corners gives one division and the widest wins, so it is still arithmetic
    rather than a search. Measured at the duel HUD's aspect: three seats
    30.7 → 27.8 units of camera distance, five 44.1 → 41.1, eight 41.3 →
    39.2, and the width now fills 95–97%.

    And the table is **centred** in the band on both axes. The far edge used
    to be pinned under the tab strip with every spare unit opening up in
    front of the local seat: on a duel that was a fifth of the window of bare
    felt below the mats and the whole table riding high. A table too big for
    `MAX_DISTANCE` still pins the far edge, because a mat behind the tab strip
    is one nobody can see and a mat under the hand bar is one the player can
    pull into view.

34. **The table was framed to the last pixel, and looked cropped.** *Fixed.*
    Entry 33 made the fit exact and then spent all of it: `AIR` was 0.6 units,
    the shot pressed the outermost mats against the band on every side, and a
    photograph of it reads as a picture somebody cropped too tightly however
    correct the arithmetic is. Worse, 0.6 barely clears `ZONE_MARGIN` — a
    seat reports the box its *cards* stand in and its mat is drawn 0.55 wider
    than that, so the printed border of the near mat had 0.05 units of slack
    against the hand bar and nothing else did.

    `AIR` is 2.0 now: the mat's border, then felt. That is also about where
    `GLOW_SPREAD` fades out, so the halo under the seat being waited on stays
    in frame with the mat it belongs to. Five seats go from 41.5 to 44.2 units
    of camera distance, which is why `MAX_DISTANCE` went 46 → 64 — a limit
    sitting just above the furthest table does not stop that shot, it silently
    crops it, and it was capping how far a player could pull back besides.
    `a_seats_printed_border_is_inside_the_band_too` is the new assertion, over
    three window shapes; the tightness test now measures the framed hull
    rather than the bare table and is bounded on both sides, because "could
    have come in" and "pushed out until the table is a coaster" are different
    failures and only one of them was ever checked.

35. **A permanent's preview opened in the middle of the screen, and the stack
    had none at all.** *Fixed.* The hover preview was written for the hand,
    where a card has a place in the HUD's own layout and the bubble points at
    it. Everything else — a permanent on the felt, the top card of a pile, a
    card in the command zone — anchored at `None`, which meant the centre of
    the window: a panel three hundred pixels wide opening a foot away from the
    card it describes, over the middle of the table, on every hover. The stack
    panel was worse. It draws its cards an inch across, which is enough to
    recognise a spell and nowhere near enough to read one, and the whole panel
    was `Pickable::IGNORE` — so the one place where "what is about to happen,
    and to what" has to be read in a hurry could not be read at all.

    `Duel::hovered_at` carries the pointer position out of the `Over` event
    that set the hover, and `PreviewAt` says which of the three placements a
    card gets: the hand keeps its bubble and its caret, the keyboard cursor
    (which names a card without standing anywhere) keeps the middle, and
    everything the pointer found stands beside the pointer. `preview_place` is
    the arithmetic — beside, never under, flipping to whichever side it fits,
    clear of the tab strip, the phase rail and the hand bar — and it is a pure
    function with four tests, because the alternative is reading it off a
    photograph. Stack entries and their targets now carry `HandCardVisual`,
    which is what `pointer_hover` looks for.

36. **A mixed table halved its ring for the sake of one side.** *Fixed.*
    Entry 32 gave `ring_for` the size of the busiest side, because a side of
    two reaches twice as far along itself as a side of one and a two-headed
    table without that came out twice the shape it asked for. On a table where
    *every* side is a pair that is right. On a mixed one — `--teams 1,1,2` is
    a two-on-one, `1,1,2,2,0` is two pairs and a player on their own — it took
    the worst side and applied it to the whole ellipse. A two-on-one on a
    square canvas came out on a ring 2.5 by 11.2, a sliver, and handed every
    seat 9.9 units of board where the promise is 12; four seats as a pair and
    two singles came out on the same sliver and collapsed to the one-card
    floor, 2.0 units, where the mats then overlapped each other.

    It is the *average* side now — the whole table's demand spread over the
    sides it has. A uniform team table is unchanged, because there the average
    and the worst are the same number; the mixed tables go 9.9 → 12.0 and
    2.0 → 12.0, at no cost in camera distance. A side that asks for more than
    its share takes a longer stretch of its own side, which is what the
    compartments have always done. `a_mixed_table_still_hands_out_one_board`
    walks four seatings at two aspects and asks the thing the seating is for:
    one board, the same for everybody, partners sharing a side and nobody
    overlapping.

37. **The mouse drove the table like a map, and the camera could not tilt.**
    *Fixed.* Left-drag slid the table around and only the right button turned
    it, which is the wrong way round for a thing you are looking *at* rather
    than travelling over, and is not what a player arrives expecting from any
    other 3D scene. It is the orbit convention now: left-drag turns and tilts,
    right- or middle-drag moves, the wheel still zooms.

    Tilt did not exist at all. `CAMERA_LEAN` was a constant everywhere,
    including in the transform, so the one thing a player could not change
    about the shot was the one a photographer changes first. `CameraRig::lean`
    carries it, bounded at both ends and for two different reasons: a card is
    a slab with a wall around its edge and a contact shadow under it and reads
    as a decal from straight overhead (`MIN_LEAN`, about 10° off plan), and
    there is nothing drawn behind the table for a flat camera to find
    (`MAX_LEAN`, about 55°). `CameraRig::home` still solves at `CAMERA_LEAN`
    and says so — a tilted shot is one the player has taken over, and
    `frame_table` has stopped writing to the rig by then.

38. **A three-player free-for-all sat down as a 2v1.** *Fixed.* The ring is
    shaped to the canvas, and equal distances along a 12.0 × 5.7 ellipse put
    the two opponents at 150° and 210° — side by side across the top of the
    table with their inner corners nearly touching, which is exactly the
    silhouette two allies draw when they really are sharing a side. Three
    seats each playing for themselves read as a team game, and the only way to
    tell was the life totals.

    A free-for-all is offered a **circle** now, and takes it if it can still
    seat everybody at the standard board and the camera can afford to stand
    where it puts them (`ROUND_COST`, 1.3). At three seats that is 0°, 120°
    and 240°, boards still 12.0 wide, and 22.3 units of reach against 17.9 —
    every card about a quarter smaller, which is what a table that reads as a
    table is worth. At four the arrangement was already a diamond and a circle
    would cost four fifths; at five and six the circle runs past `MAX_RING_Y`
    before it has handed anybody a board. Those all keep the canvas shape, and
    `a_bigger_free_for_all_stays_shaped_to_the_canvas` checks they were
    refused for that reason rather than by accident, by walking the circles
    itself and pricing them.

    The channel poured between the boards follows the ring, so it came out of
    this too: a flat lens 29 units across with two tilted mats slicing into it
    read as a pit in the middle of the table, and on the round ring it is the
    hollow the three boards are set around.

39. **The player's own board was drawn a fifth wider than everybody else's.**
    *Fixed.* Every seat is laid out on exactly the same 12.0 units — there is
    a test — and at a three-player free-for-all they were drawn 450, 381 and
    378 pixels wide. A lean is paid for by the seat furthest from the camera
    and collected by the seat nearest it, and the nearest seat is always the
    player's own, so the one board a player compares every other board against
    was the odd one out. A format is not something to read off the life
    totals, and a table where your own half looks bigger than your opponents'
    is the same mistake entry 38 was.

    Two terms make it up and the lean drives both: a board turned away from
    the camera keeps `√(¼ + ¾cos²)` of its width whatever the distance, and
    the near seat stands `lean · cos · radius` closer to the eye than the ring
    does while the far ones stand half that further away. The second shrinks
    as the lens lengthens, so the fix is both halves at once — `CAMERA_LEAN`
    0.40 → 0.24 and `FOV` 0.7 → 0.42, the same table framed the same way from
    twice as far off through half the angle. 18.9% → 6.3%, and it is the
    player's own board that comes back to the size of the opponents' rather
    than theirs that grow. `MIN_DISTANCE` and `MAX_DISTANCE` are distances
    through that same lens and moved with it.

    `every_seat_is_drawn_a_board_of_the_same_width` is the bound, and it is a
    bound rather than an equality: the last few per cent is the foreshortening
    above, and the only lean that spends it is zero — a table of decals.

40. **"I never draw lands."** *Measured, and the shuffle was not the
    culprit.* `GameRng::shuffle` is a textbook Fisher–Yates over a seeded
    ChaCha8 stream with Lemire's unbiased `below`, and the seed is 64 bits of
    OS randomness per game (`auth::new_game_seed` for a table, `fresh_seed`
    for an offline duel) — but the only thing asserted about any of it was
    that it is *deterministic*, which a broken shuffle is too. Both of the
    classic wrong loops (`1..len` instead of `(1..len).rev()`, `below(len)`
    instead of `below(i + 1)`) pass that test and leave the deck biased.

    `a_shuffle_puts_every_card_everywhere` is the property that was missing:
    60 000 deals of a 60-card deck, chi-square over where the top card lands,
    bounded on both sides — under 120 because a right algorithm passes it and
    the two wrong ones fail by thousands, over 20 because a stream too even
    for 60 000 random deals is not a random stream either.

    What was actually wrong was the **deck**. `Allytifact` — the deck
    `dev-table` and the client's offline duel both deal — held 31 lands in 99
    cards, 31.3%, where a hundred-card singleton deck normally runs 36–38%.
    That is 2.19 lands in an opening seven, and a landless hand one game in
    fourteen, however well it is shuffled. Nine basics in and eight of the
    deck's eleven clone effects out to the sideboard leaves 39 lands in 99
    cards, 39.4%, which is where a five-colour deck with this much fixing
    belongs; the opening seven now holds 2.76.
    `an_opening_hand_holds_what_the_deck_holds` writes the arithmetic down so
    the next person to feel unlucky can tell the two causes apart.

    The cards leave by the **sideboard** rather than by deletion, because this
    file is also the coverage proof — "both decks fully implemented" is its
    first line — and a card cut out of it stops being named anywhere. Eight
    clones is the one cut that costs no *mechanic*: Phyrexian Metamorph, Helm
    of the Host, Storm of Saruman and Reflections of Littjara stay, so every
    copy path in the pool is still dealt.

    One real limit came out of it: the gateway caps **every** card at four
    copies, basic lands included, and `the_starter_deck_is_one_the_gateway_
    will_accept` enforces the same. Deck-construction rules exempt basics, so
    a deck that wants twelve Islands cannot be saved today. Not fixed here —
    the basics added stop at four. *Fixed since:* a deck may hold any number
    of a basic land (`basic_land` in the pool's rows, and the builder's
    steppers read it).

41. **The question you must answer was the smallest thing on screen.** *Fixed.*
    The prompt bar sat in the bottom-right corner in 88%-black at 13 px — the
    corner furthest from the two things a player is already looking at, their
    own board and the hand under it — and the zone browser was a five-card
    panel pinned to the top-left, over the seat tabs.

    Both are **sheets** now: `tabletop::parchment`, generated the way the felt
    is, centred where the thing they describe is. The prompt slip stands over
    the near edge of the player's own board, so the question and the cards
    that answer it are one place to look; the browser is a sheet laid in the
    middle of the felt, eight cards across, which is the gesture of putting a
    stack of cards down on a table. Felt is the ground, parchment is a sheet
    you read, brass draws the lines and gold belongs to the local seat — one
    material per job, which is what makes a panel say what kind of thing it
    is before a word on it is read.

    Two things came with it. A sheet is **opaque**, where the panels it
    replaces were 88% black over the table — a question read through whatever
    card happened to lie under it. And a browser row now **previews on
    hover**: the tray draws cards 74 px across, enough to pick one out and
    nowhere near enough to read one, so a library search was a wall of
    thumbnails to be recognised by picture alone. `preview_anchor` answers any
    object the view can resolve, which covers a graveyard card that is not the
    top one, an exile pile, and the cards the engine is *showing* this seat.

42. **The table was a plank with a river in it.** *Replaced.* Two complaints
    in one sentence — "the table is not nice, try a rough material and more of
    a casino-mat green", and "give it some height, not just a flat 1 px plane"
    — and the second is the one that says what was really wrong: the slab was
    a `Rectangle`, a mathematical plane with a picture on it, so no camera
    angle in the range the player can dial found an edge to it.

    It is a **slab** now, in the same sense a card is: `rounded_slab_mesh`
    builds both, a rounded top face with a wall around its edge, and the table
    passes `(0.0, -TABLE_THICKNESS)` where a card passes
    `(CARD_THICKNESS, 0.0)` — the body hangs below the plane everything else
    on the stage is placed against, which is the half that would have broken
    the board silently. Nothing lights this stage, so the wall reads as a wall
    only because `APRON` is a *darker colour* than the rail above it. That is
    an assertion, not a taste: `the_baize_is_cool_mineral_under_warm_metal`
    fails if it stops being true.

    The surface is midnight mineral cloth inside an aged champagne rail — it
    was casino baize until the September 2026 redesign, and the epoxy river
    was gone with the timber it ran through before that. What the river
    carried is kept: the phase lamp — `phase_light` graded by the step,
    energy to the fourth so combat blooms while a main phase stays a quiet
    line — runs round the **rail** now, entering at the active seat's own
    edge. The rail is the only surface at this table no card is ever laid
    on, which is the property the resin channel was chosen for in the first
    place.

    And the slab does not reach the edges of the window. The camera frames the
    layout plus `AIR` and the slab is cut to the layout plus `SLAB_MARGIN`, so
    there is a band of something-else all the way round, which is what entry
    43 needed. `the_table_stops_before_the_window_does` measures exactly that,
    against the window and not against itself.

    **The corner and the rail were then both too much**, and the owner said
    so: "the table should have less border corner and the table border is way
    too thick". `table_corner` was `span.min_element() * 0.42` — a racetrack,
    chosen back when the *corners* were the only place a sky could show
    through, and made pointless the moment `AIR` opened a band round the whole
    slab. It is `* 0.16` now, which is a table's corner rather than an oval's
    end. `RAIL_WIDTH` went 2.0 → 1.6 → 0.9 over the same two passes: the rail
    is padded leather round a playing surface, and at 1.6 it was reading as
    the frame of a painting. `a_table_has_a_corner_and_not_a_chamfer` bounds
    the corner from both sides — under 0.08 of the short span it is a bevel,
    over 0.28 it is a racetrack again — and checks that the arc still sags
    clear of its own chord by more than the rail is wide, because a rail that
    follows a straight line round the bend is a chamfer whatever the radius
    says.

43. **"Day and night, with clouds and a sun, then stars and a crescent moon —
    both with animated shaders and glow."** *Built, and it needed the table to
    move over first.* There was nowhere to draw it: the slab was cut wider
    than the camera's frame, so the felt reached every edge of the window and
    a backdrop would have been a layer nobody could ever see. Entry 42's
    racetrack gives up the corners, and `AIR` went from 2.0 to 3.5 so there is
    a band all the way round as well. That costs about nine per cent of a
    card's drawn width, and it is the whole price of the feature.

    The sky is **one quad parented to the camera**, painted in screen space.
    Not a `Skybox` (that wants a cubemap), not a UI node (UI draws over the 3D
    table), and emphatically not a plane in the world: this camera looks
    *down*, so a sky placed in the scene would be under the table. Screen
    space is also what lets the sun and the moon be put in the two upper
    corners, which is where the visible sky actually is.

    Day is a gradient with two drifting cloud decks — the upper one thinner
    and faster, so there is a depth to it — lit on the side the sun is on by
    sampling the same field a little way towards it. Night is stars as discs
    on a jittered grid, twinkling in *brightness* rather than size (a star
    that changes size crawls), with a crescent taken out of a disc by a second
    disc and a halo that belongs to the whole body. Dawn and dusk add a warm
    band low in the frame, scaled by `SkyPhase::glow` — its own number, not
    something derived from `day`, because a sky that reddened in proportion to
    how much night was in it would be reddest at midnight.

    *Drawn anew on 29.12.2026; the paragraphs above describe the first one.*
    What stands behind the table now, and what it costs, is
    `docs/client.md` §"The sky behind the table". Two sentences below no longer
    hold: the game's own day and night overrules the hour, and the hour is the
    player's, not UTC, because `wallclock` asks the device for its zone.

    Two things it deliberately is not. It is **not** Magic's day/night
    designation (CR 732): no card in the pool is daybound or nightbound,
    `baylee-view` carries no such state, and a client inventing one would put
    a rules claim on the table the engine never made. And the hour it follows
    is **UTC**, not the player's zone — a timezone database is a large
    dependency for one number and a browser will not hand one out — so a
    player at the ends of the world sees a sky up to half a day out, which is
    what `Day` and `Night` are for. Measured live, both ways: the sky strip
    moves 22/16/8 per channel over two seconds while the felt beside it moves
    0/1/1, and with `reduce_motion` on the two frames are byte-identical.

44. **"The table and the battlefield lines are unsharp."** *Drawn instead of
    stretched.* A seat's mat was a 512 × 256 image laid over a board about
    thirteen units wide, which at this camera is four texels to the physical
    pixel: every edge on it — the rim, the lane seams, the corners — was a
    soft ramp four or five pixels across, and no filtering setting fixes that,
    because a stretched image has no idea how large it is being drawn.

    `matmat.rs` and `shaders/mat.wesl` draw it. A signed distance with
    `fwidth` gives an edge one pixel wide from any distance, and three of the
    owner's complaints turn out to be the same change:

    - **Sharpness.** The rim is now an antialiased edge rather than a
      resampled one.
    - **"The battlefield lines field should have less border radius."** The
      corner is `tabletop::MAT_CORNER`, a length in **table units**. It could
      not have been asked for before: `seat_mat` took a fraction of the
      shorter side of a texture, so the only way to know how round a mat came
      out was to work back through the image's size — 6% of 256 texels over a
      6.05-unit-deep board is about 0.37 units. It is 0.18 now.
    - **"Make the battlefield lines border glow for the current player."** A
      short comet travels the rim of the active seat's mat, once every 3.6
      seconds. A *travelling* light rather than a border that brightens and
      dims together, because a pulsing outline is the shape every interface
      uses for something is wrong, and this says only "it is your turn" — a
      thing that is true for most of a game and has to be able to sit there
      without nagging. It could not have been a texture at all without
      regenerating an image every frame.

    It is driven by `Mood::on_turn`, which had to be added: `Standing` is a
    *rank* and collapses the two questions, so a seat holding priority reads
    as `Priority` whether or not the turn is theirs. Brightness answers "who
    is everybody waiting for" and the rim light answers "whose turn is it",
    and on any turn where an opponent responds to something those have
    different answers — a light driven off the rank would leave the active
    seat and follow the response.

    `seat_mat` stays as the arithmetic's readable form and its test bench:
    every number both it and the shader use is a `tabletop::MAT_*` constant,
    and `the_shader_and_the_generator_agree_about_the_mat` fails if the two
    drift. One meaning did change with the move — the mood's brightness now
    scales the mat's **alpha** rather than a white tint, so a seat that has
    lost fades into the felt instead of drawing a dark rim over it, which is
    the reading `zone_brightness`'s own doc already claimed.

    Measured live: over one second the active seat's mat moves 84/70/63 per
    channel while the opponent's — same shader, same material, `on_turn` at
    zero — moves 3/2/2 and the bare felt moves 2/2/1.

45. **"Both need atmo lights on table — night moon blue, day sunny."** *Done
    as a tint, not a lamp.* The stage carries no light source at all and may
    not: scene lighting on card art would make colour identity unreadable,
    which is the one thing this table is not allowed to do. So
    `sky::table_light` hands the felt shader a multiplier on the table's own
    colour, and `under_sky` applies it to the cloth, the rail and the apron
    and to nothing else. A multiply rather than a mix towards a colour,
    because a warm sky over a cool cloth has to be able to lift the red end
    without touching the green — a mix drags every channel towards the light's
    hue and turns the cloth grey at both ends of the day. The phase lamp is
    exempt: it is light the *table* emits and carries a meaning, and a wash
    that went blue after sunset would be saying something untrue about the
    turn.

    Measured, both ways, on the same patch of bare felt: `(23.8, 65.8, 43.3)`
    by day against `(19.6, 59.9, 45.1)` by night — warmer and brighter under a
    sun, cooler and darker under a moon.

    **The switch between them is one movement, not two.** `sync_sky` eases the
    phase and both the sky and the table read the eased number on the same
    frame, so nothing has to be told a transition is happening. `FADE_RATE`
    went from 2.5 to 0.55, which turns a second-and-a-half smear into about
    six seconds: caught at startup with the sky pinned to `Night`, the sky's
    blue channel walks 113 → 84 → 69 → 63 → 59 → 58 while the felt walks with
    it, 22.2 → 19.6 in the red. And `DRIFT` went from 0.0065 to 0.025, because
    a cloud deck chosen so that a player reading a card never catches it
    moving had succeeded completely — the sky now moves 8/5/2 per pixel over
    three seconds while the felt beside it moves 0/0/0.

    That measurement is also what found the fade's one wrong audience.
    `hang_sky` seeded the sky at full day and left `sync_sky` to ease it
    towards the truth, so the six seconds were being spent on *every launch
    after dark* — a player opening the game at eleven at night watched a
    sunset nobody had asked for, which reads as a picture correcting itself
    rather than as weather. The sky is hung at the hour it is now, and the
    rate is what it was chosen for: a change the player makes.

    Measured at 22:00 UTC, screenshotting from the moment the table first
    draws: the sky reads `(14.5, 15.6, 29.5)` on the earliest frame there is
    one — frame 31, half a second after launch — and has not moved a tenth of
    a channel a hundred frames later. The counter-test is the same patch with
    `sky` pinned to `day`: `(100.1, 152.9, 208.9)`, seven times the blue.
    That is what the first half-second used to be.

46. **"Es gibt noch dieses ausklappbare 2D battlefield — das soll komplett
    weg."** *Removed.* `OwnBoardOverlay` drew the local seat's battlefield a
    second time, flat, in the same half of the screen the camera already
    frames that board in. Two drawings of one board is two hover states, two
    glow registers and two click paths to keep in step — and this one kept a
    power nothing else on screen has, which is covering the game: it is the
    panel entry 42's black screen turned out to be. Gone with it: the knob,
    the slide animation, the `X` action, `Duel::overlay_open`/`overlay_t` and
    the redraw-gate field. `hud/overlay.rs` keeps its name and its job, the
    retained HUD tree.

    Removing an action is what made `Keymap`'s reader tolerant, and that is
    the part worth keeping. `Keymap` is `#[serde(transparent)]` over a map
    keyed by `Action`, so a stored blob still naming `toggle-overlay` was
    refused **whole** — and `Preferences::from_json` answers a refusal with
    the defaults, so one retired row would have silently reset every key
    every player had ever bound. An unknown name is dropped and the rest of
    the map kept now, which is the same bargain `#[serde(default)]` already
    makes for every other field, and it holds in both directions of an
    upgrade. `the_shipped_keymap_is_still_recognised` reads a literal blob
    that names `toggle-overlay`, so the day the reader stops being tolerant
    is the day that test goes red.

47. **"Packe die vertikale Phasenleiste horizontal nach oben unter die
    players Leiste."** *Done, and it changed more than the position.* A turn
    is a **sequence**; a column of twelve buttons made the eye read it as a
    list of settings. Laid out left to right under the seats — two rows,
    opponents' turns above your own, the turn number at the left where the
    eye starts — the rail is the shape of the thing it describes, and the
    step the game is in travels along it. Every button is the same width
    (`flex_grow`, `flex_basis: 0`), because they are twelve equal parts of
    one turn and a rail that sized them by their labels would be claiming
    the draw step is smaller than declare-attackers.

    Four of the request's five clauses are drawn rather than said:

    - **The elevation shadow.** `hud::elevation_shadow(down)` casts it, and
      takes a direction because the hand bar wants the mirror of it — one
      function rather than two constants, since both strips stand at the same
      height over the same felt and hand-written pairs drift the first time
      either is tuned.
    - **The transition.** The HUD tree is rebuilt whenever anything in
      `HudRevision` changes, and a step change is one of those — so the
      button that is current was *born* current and the one before it no
      longer exists. `PhaseNow.lit` therefore starts at zero on a fresh
      entity and is eased to one by `light_the_current_step`, which makes a
      value that only ever climbs the whole of the animation. It writes the
      border and the light and leaves the background alone, because `Feel`
      owns that one and two systems writing one component is a fight the
      schedule decides. The system is *run* in a test, not merely declared.
    - **Hover, focus and press.** `ambience::Feel` already did this for every
      button in the lobby, driven by `PickingInteraction`, and the duel had
      none of it. A live rail button now carries one; the keyboard focus
      keeps its accent border.
    - **The dead phases.** This is the one that had to go in the *model*.
      `RailRow::grants_priority` is false for untap and nothing else — "No
      player receives priority during the untap step, so no spells can be
      cast or resolve and no abilities can be activated or resolve" (CR
      502.4) — and `PhaseOrders::toggle` refuses it, `is_skipped` answers
      true whatever the stored table says, and `move_selection` steps over
      it. A rail that only *drew* it unclickable would still turn it green
      under a preset, a keyboard, or a blob stored by a client that had the
      button.

    **Cleanup is deliberately not dead**, which is a narrowing of what was
    asked for and worth saying out loud. Priority there is rare rather than
    impossible: an ability that triggers during the cleanup step gives the
    active player priority and they may cast spells (CR 514.3, 514.3a).
    Declining a window the rules grant and declining one nobody can use are
    different things, and only the second is the client's to decide on a
    player's behalf. Cleanup is red by default instead, which is a preference
    and can be changed. That closes the second half of entry 10.

    The two arrow buttons at the rail's foot are gone, and the fast-forward
    came back where the request said it should: `PromptAction::SkipTurn`
    stands beside Pass on the prompt slip. "Pass this window" and "pass every
    window until my next turn" are the same decision at two sizes, and a
    player who has just been offered the first should not have to look in a
    corner for the second.

    Everything anchored to the tab strip moved down with it — the zone chips,
    the browser's centring frame, the stack panel, the preview's band, and
    `Canvas::hud`, which is the one that matters: the camera frames the table
    against what the HUD covers, so a rail the framing did not know about
    would be a mat drawn underneath it. `Canvas.right` is zero now and stays
    as a field, because the next panel to take a side needs somewhere to say
    so.

48. **The table: more angle, a narrower edge, and that edge turned inside
    out.** *Done.* Four requests in one paragraph, and they pull in different
    directions, so the trades are written down rather than split between a
    constant and a screenshot.

    - **"Neige den Kamera Winkel noch etwas mehr."** `CAMERA_LEAN` 0.27 →
      0.36, and this one costs something. A lean is paid for by the seat
      furthest from the camera and collected by the nearest, which is always
      the player's own; the widest board on an eight-seat ring goes from 6.3%
      to 10.6% wider than the narrowest, and
      `every_seat_is_drawn_a_board_of_the_same_width`'s bound moved 1.08 →
      1.12 to allow exactly that. It is the third time this angle has been
      asked for after being told what it trades against, which is a decision;
      the bound is the measurement plus a hair, and it still fails the shot it
      was written for (18.9%). The lens was tried as a way out and buys
      nothing: 0.34 at a `FOV` of 0.36 spreads the same 8.2% as 0.33 at 0.42,
      because the larger of the two error terms is foreshortening and no lens
      shortens that.
    - **"Border schmal und den Border Radius noch etwas weniger."**
      `RAIL_WIDTH` 0.9 → 0.55, `table_corner` 0.16 → 0.11 of the short side.
      The sag check in `a_table_has_a_corner_and_not_a_chamfer` still holds:
      an 0.84 sag across a 0.55 rail.
    - **"Drehe es um ... wie ein Altar."** The felt fell into `FELT_DEEP`
      over 1.8 units as it reached the rail and the rail crowned in its own
      middle — between them, a surface sunk inside a frame, which is a tray.
      An altar is the other way round: the top is the highest thing there is
      and its edge is rounded over and away. So the cloth now keeps a crest of
      light *at* its boundary (`ROLL`, `ROLL_LIGHT`) and the rail falls from
      `RAIL_LIP` at the inner edge to `RAIL_HIDE` at the outer one on a
      quarter circle's cosine rather than a ramp — a linear fall reads as a
      chamfer cut at forty-five degrees.
    - **"Der Tisch braucht vielleicht ein Spotlight."** `under_lamp`: an
      elliptical pool that **darkens the ends** rather than lifting the
      middle. That direction is forced — the cloth is already as bright as
      `the_felt_is_dark_enough_to_read_cards_against` allows from both sides,
      so a lamp that lifted the centre would be a table competing with its
      own cards. Elliptical because the slab is much wider than it is deep and
      a round pool would light the near and far seats while leaving the two at
      the ends in the dark. A multiply on the table's own colour, like
      `under_sky`, and for the same reason: there is no light in this scene
      and there cannot be one.

    **"Die Battlefield Linien rand animation ist zu schnell, sie soll wie ein
    Atemfluss wirken und auch glühen."** The rim light was a short comet at
    3.6 seconds a lap. It is three terms now: `TURN_BASE`, the light the whole
    rim of the active seat carries all the time — which is the difference
    between travelling and *glowing*; a swell that goes round once every 11
    seconds covering more than half the rim at a time; and a breath the rim
    takes together every 7. Two periods with no common multiple worth
    noticing, so the rim never repeats a pose, which is what makes slow
    movement read as alive rather than as a loop. `TURN_REACH` 0.45 → 0.85
    spreads it across three times the width of border, which is the other half
    of "glühen": the same light in one pixel is an outline.

    Measured live over eight seconds, on the same table: the active seat's rim
    swings `4.31 / 3.64 / 2.90` per channel, while the opponent's rim — same
    shader, same material, `on_turn` at zero — moves `0.00 / 0.00 / 0.00` and
    so does the bare felt between them.

49. **The prompt slip: a strange background, an unreadable aside, and buttons
    that huddled in the middle.** *Fixed.* Six requests in one sentence, and
    the first of them was a real defect rather than a taste.

    **"Es sieht (der Hintergrund) noch seltsam aus."** `sheet()` was inserted
    on the slip *itself*, and bevy paints a node's `ImageNode` over its
    **content box**. The slip has `padding: axes(22, 13)`, so the parchment
    was drawn in the middle with a ring of flat `palette::PARCHMENT` around
    it — twenty-two pixels wide at the sides, thirteen top and bottom — and
    the sheet's own rounded corners cut *inside* the slip's. Two concentric
    rounded rectangles in two colours, which is exactly what "strange" looks
    like when nobody has a word for it. `hud::sheet_surface` is the fix: the
    parchment is an absolutely-positioned first child, which is measured
    against its parent's *padding* box — precisely the missing ring — and is
    `Pickable::IGNORE` so a surface never takes a click. The zone browser had
    the same defect with a sixteen-pixel ring and is fixed with it.

    Measured rather than argued: eleven samples across the old padding band
    now span ten levels of grain (224…214), where a flat fill gives one value
    at every x.

    **Text.** Italic, a faint warm `TextShadow`, a little of the sheet through
    the ink (`SLIP_INK` at α 0.94, `SLIP_SOFT` at 0.92), and bracketed asides
    in a grey that has had the warmth drained out of it — an aside is a
    different *kind* of sentence, a key to press or a count the board already
    shows, and grey says so where another shade of brown would only say
    "further away". The split is `client_core::prose::bracketed`, in the model
    with a test, and an **unclosed** bracket greys nothing: one stray
    character must not drain the rest of a line.

    Italic needed a second font file. `Inter.ttf` is variable on `opsz` and
    `wght` and nothing else, and `TextFont` carries a face and a size — no
    style, no synthetic oblique — so a slant this client cannot ask for is a
    slant it has to ship. `Inter-Italic[opsz,wght].ttf`, the same family under
    the same OFL entry `NOTICE` already names.

    **Buttons.** The row spans the sheet and every answer takes an equal part
    of it (`flex_grow: 1`, `flex_basis: 0` — grow alone divides only the slack
    left after the labels, so three answers with three different words still
    come out three different widths). Each carries `soft_shadow()` and the
    `ambience::Feel` every other button in the client has. The unlead answers
    are filled in `SLIP_GHOST` rather than `Color::NONE`, because a drop
    shadow under a surface that is not there renders as a dark rounded hole.

50. **A button went dead under the word it is named after.** *Fixed, and it
    was never the slip's bug alone.* `Feel` animates whatever the pointer is
    over, and a `Text` is a `Node`: a label inside a button is a pickable
    child sitting in front of it, so the hover stopped at the letters. The
    lobby's `button` and `chip` had always marked their labels
    `Pickable::IGNORE`; the phase rail and the prompt slip had not, so both
    lit up in their padding and went dead across the middle.

    Found by measurement and it would not have been found any other way — the
    first diff was over the *word* and moved 0/0/0, which reads exactly like
    "the animation was never wired". Hovering the same button's padding moved
    155/156/148. With the labels ignored, the pointer on the word moves
    140/141/134 and the neighbouring answer 2/0/1.

51. **Every mat was drawn at the size the table had on its first frame.**
    *Fixed.* A seat's zone is geometry — a mesh cut to the mat's width, a
    glow quad under it, pile places at fixed points beside it — and none of
    it is a uniform that can be rewritten, so `sync_zones` only ever built it
    once. The layout is legitimately rebuilt more than once, though: the
    first one is laid out against a *guessed* canvas aspect
    (`canvas_aspect.unwrap_or(16.0 / 9.0)`, because the canvas is not known
    until the HUD has been laid out), and focusing a seat widens it and
    shrinks the rest. So the cards moved to the new layout and the mats,
    glows and pile places stayed at the old one.

    Traced rather than guessed, by printing both positions from the two
    systems that draw them: the local seat's `half_extent.x` was **9.864**
    when its zone was built and **12.841** when its commander was placed —
    the commander stood two and a half card widths outside the mat it belongs
    to, level with a pile place that was drawn somewhere else entirely. It
    had been invisible because the only things that ever sat on a pile in a
    fresh duel were the wells themselves, which were wrong *together*.

    `Zone` carries the `SeatSlot` it was built for now, and a seat that has
    moved or resized is torn down and built again.

52. **The zones beside a mat: five slots, a mark in each, and a deck that
    has a thickness.** *Done.*

    - The command zone is drawn as one place per commander. `PileKind`
      gains `Command2`, matched to the second commander by `ObjectId` —
      which survives the moves that make a card a new object (CR 400.7), so
      a partner that dies, goes home and comes back down lands on the slot
      it left. A seat with one commander is drawn one slot and a seat with
      none is drawn no command zone at all; nothing reflows around a hidden
      one, because commanders are fixed before the first turn (CR 903.3) and
      a player should learn once where their graveyard is.
    - Exile moved up beside the graveyard, so the right-hand column reads
      draw → die → gone with distance from the hand. It is level with the
      creature row, which the old doc forbade: that row is where attackers
      step *forward*, along the seat's `away`, while a pile stands
      `PILE_REACH` out **sideways** on bare table. The guard was against a
      pile touching the row, and at 1.45 units clear it does not.
    - Every well carries its zone's mark — three leaves, a headstone, a
      barred ring, a crown — as arithmetic in the texture rather than a glyph
      out of a font, because the table is 3D and has no text on it
      (`docs/legal.md` §2). It is covered the moment a card lies on the pile,
      which is the whole design: the mark is the empty state and the card is
      the answer to it.
    - A pile is drawn as the deck it is: as tall as it has cards, capped at
      thirty, built from at most fourteen slabs so the block stays solid
      however many are in it, with a contact shadow that widens as it grows.
    - **And the top card of a graveyard is face up again.** The backing slabs
      used to be drawn *above* the card they belonged to, offset diagonally
      by a fifth of a card, so the last card into a graveyard was covered by
      a fan of card backs. They hang below it now, as children of the card so
      they follow every glide and are despawned with it — as loose entities
      they were never despawned at all, and every card that had ever lain on
      a graveyard left its slabs standing there for the rest of the game.
    - The hand bar's flat copy of the command zone is gone. It was the only
      zone that existed twice, in two sizes, in two renderers, with the 3D
      slot sitting empty underneath the copy.

53. **Summoning sickness was half a rule, measured on the wrong clock.**
    *Fixed.* CR 302.6 has two sentences and only the second one — "a
    creature can't attack" — was ever implemented. The first is about `{T}`
    and `{Q}` in an activation cost, and nothing checked it: a mana creature
    cast on turn three made mana on turn three, and the engine *offered* it,
    so this was not a client drawing an affordance that would be refused.
    The offer and the acceptance agreed with each other and both were wrong.

    Underneath it, `turn_start_timestamp` was one number for the whole game,
    stamped at the beginning of *every* turn. The rule says "continuously
    since **their** most recent turn began", so a creature cast on your turn
    is still summoning sick right through the opponent's — with one shared
    clock it woke as soon as anybody untapped. Combat could not see that,
    because attackers are declared on your own turn, where the two readings
    agree; it only became reachable once an activated ability was gated on
    the same predicate. The stamp lives on `Player` now, and the comparison
    against it is strict, because what it holds is the last stamp issued
    *before* the turn began rather than the first one issued during it.

    The third part is what the projection said. `combat::summoning_sick`
    tested haste and the clock and left the *type* to its callers, so the
    view reported it for every permanent that entered this turn — a land
    played this turn came back `true`. Both client readers masked it back
    off with a `CREATURE` test of their own, so nothing was drawn wrong, but
    the fact a client was handed was not the fact the rule is about. The
    type test is inside the predicate now, where both sentences of the rule
    put it, and a Vehicle answers to it the moment it is crewed because the
    type comes off the projected characteristics. The client keeps its mask:
    the shape of the view did not change, so no `VIEW_VERSION` bump refuses
    a host built before this, and one bit compare is what stops such a host
    putting a whole opening board to sleep.

    *Fixed 2026-10-11:* `CostPart::UntapSelf` now requires the permanent to
    be tapped (CR 107.6). The regression also covers a stun replacement:
    removing the counter pays the cost while leaving the permanent tapped
    (CR 118.11), without falsely emitting an untap event.

    *And the drawing.* The half of the request that was not the rule: a
    summoning-sick creature was drawn with a uniform four-percent luminance
    breath, which is nothing on art whose own luminance already varies by
    forty points — a player could not tell a sleeping creature from one with
    dark art. It is a white balance and a blanket now: the face goes cold
    under a moon, a soft veil lies heavier at the foot of the card than at
    the head, and its upper hem rises and falls on a five-second breath —
    a moving *edge*, which is caught where a brightness pulse of the same
    size is not. Measured on a live duel: the sick permanent moves 7/6/3
    levels across half a breath while every other permanent on the table and
    the prompt slip are byte-identical, and its hover preview — the same
    arithmetic in the UI shader — moves 21/21/20.

54. **"Fetchländer erzwingen es nicht, dass das gefatchte Land getappt rein
    kommt. Bitte bei allen Fetchländern korrigieren."** *Fixed — in the other
    direction, and the report was right about the family being wrong.*

    A fetchland does not put its land in tapped. That is what the life
    payment buys: Polluted Delta costs {T}, 1 life and the land itself and
    puts an untapped dual on the table, while Evolving Wilds costs nothing
    but the land and puts a basic in tapped. Applying the report as written
    would have broken the six fetchlands that were right in order to match
    the four that were not.

    Because four of the ten were wrong, and in the direction that makes the
    report make sense. `marsh_flats`, `misty_rainforest`, `polluted_delta`
    and `scalding_tarn` searched with `Find::BATTLEFIELD_TAPPED`;
    `arid_mesa`, `bloodstained_mire`, `flooded_strand`, `verdant_catacombs`,
    `windswept_heath` and `wooded_foothills` searched with
    `Find::BATTLEFIELD`. The acceptance decks — and the decks in the
    gateway's store — hold both halves at once, so one game shows a
    fetchland tapping the land it finds and the next shows one that does not,
    which is exactly the observation. All four are `Find::BATTLEFIELD` now,
    and the pool dump moves four `tapped: true` to `tapped: false` and
    nothing else.

    Each of those four carried a header quoting the printed "put it onto the
    battlefield" *and* a comment saying "Untapped is the whole difference
    between a fetchland and Evolving Wilds; `Find::BATTLEFIELD` says so".
    Only the code disagreed, and nothing compared the two. The engine test
    was worse than absent: `fetchland_searches_island_or_swamp_tapped`
    asserted `Status::TAPPED` on the fetched Island, so the pool's own suite
    held the bug in place. It is
    `a_fetchland_puts_its_land_in_untapped` now and asserts the opposite.

    *The half of the report that is a real question, closed by measurement.*
    A search puts the card onto the battlefield itself rather than through
    the land-play path, so a fetched **tapland** honouring its own "enters
    tapped" is not something a card file can promise. It does:
    `apply_enter_modifiers` scans the journal for zone changes rather than
    for how a permanent arrived. `a_fetched_tapland_still_enters_tapped`
    fetches an Irrigated Farmland with a Polluted Delta and reads the status
    back, so that is now a test rather than a reading of the code.

    A **shockland** is the same question with a seam in it, and it is the one
    reading of the report that would still have been a live bug.
    `EnterModifier::Tapped` writes a status and returns; `TappedOrPayLife` is
    the only arm that publishes a `Pending` and returns *mid-scan*, so it has
    to survive being raised while a search is finishing resolving — `apply`
    publishes the priority pending and `apply_enter_modifiers` overrides it a
    line later. If that override lost, a Hallowed Fountain fetched with a
    Delta would arrive untapped with no question asked, which is precisely
    "das gefatchte Land kommt nicht getappt rein". It does not lose:
    `a_fetched_shockland_still_asks_the_question` drives the fetch, reads the
    `PayLifeOrEnterTapped` prompt back off `pending`, declines it, and finds
    the Fountain tapped and the life total untouched. Both halves, because a
    question that is asked and then ignored is the same bug one step later.

    *And the check that would have caught it.* `xtask validate` compares the
    header against the `CardDef` — it just had nothing to say about this
    word. It does now: every `finds:` list is read against the printed
    "onto the battlefield tapped", and only a *put* counts, so a land whose
    own text taps it as it enters is not mistaken for one that taps what it
    finds. Re-introducing the bug in one card fails the command by name.

55. **"Entferne die aktuelle Zonendarstellung und ersetze sie komplett durch
    die neue. Repariere das schließen Icon … Mach diesen Dialog resizeable und
    verschiebbar."** *Done, in four parts.*

    *The old display was a second renderer for three zones.* A strip of pile
    chips sat above the board drawing the local seat's graveyard, exile and
    command zone as counts that opened the browser. Those three piles now
    stand on the felt with their real top card lying on them (entry 52), a
    pile's top card is a `Placement` like any other, and `input.rs`'s
    `open_pile` already turned a tap on one into `Browser::open_at`. So the
    strip was deleted and the pile *is* the button — which is what the chips
    themselves said the mat corners should have been all along, and could not
    be at the time only because the counts they replaced were `TextSpan`s
    inside one text entity with no layout node to click.

    `open_pile` was wired and nothing had ever clicked it, which is the shape
    of the `client-input-gap` lesson, so the deletion needed a witness rather
    than a reading. `a_tap_on_a_pile_opens_it` goes through `activate_card` —
    the function the pointer calls — and fails by name when that last branch
    is removed; `a_tap_on_a_library_opens_nothing` holds CR 401.2. Live, a tap
    on the opponent's command-zone card opens the sheet on
    `Command · House AI (1)`.

    *One thing the chips did that the felt cannot.* Cards in `looking_at` are
    *shown* to a seat without being asked about — a reveal, a turned-over top
    card — and they live in no zone the table draws. `Browser::follow` only
    runs when a **choice** arrives, so before this the "Zones" chip was the
    only way to see them. `Browser::saw_reveal` opens the sheet on them,
    edge-triggered on the *ids*: per-frame would make the panel impossible to
    close, and a length comparison would merge "one reveal ends, another
    begins" into no opening at all.

    *The close icon.* Measured in the live shot it was a 26.5 × 21.5 pill
    with a 6.5 px cross adrift inside it, `Color::NONE` behind it, and no
    `Feel` — a stray mark on the sheet rather than a control. It is 24 × 24
    now with a 13 px glyph, a `SLIP_GHOST` fill (not `NONE`: a fill-less node
    under a drop shadow renders as a hole) and a `Feel`, which the tabs, the
    sort key, the direction arrow and the filter box also gained. They were
    the only buttons in the client that did not answer the pointer.

    *Bigger, shadowed, translucent, with grey brackets — which already
    existed.* All four were built for the prompt slip in milestone 5, and a
    second treatment of the same parchment is how two halves of one interface
    start disagreeing. `slip_line` split into `slip_text(.., italic)`: the
    slant is the slip's own voice (a question being asked), everything else
    belongs to the sheet. The browser passes `false` and gets the rest.
    Sizes went 13 → 16 for the title and 10/11 → 12 for the controls, and the
    bracketed run the treatment greys is new — every zone tab now says how
    many cards are in it, which is the one thing the deleted chips carried
    that nothing else did. `BRASS` also came off the sheet as *text*: it is
    1.9:1 on parchment, which is why the current tab read fainter than the
    ones beside it.

    *Draggable, resizable, remembered.* `browser::Placement` is a rectangle
    inside the band between the phase rail and the hand bar, in logical
    pixels — the grid inside is cards at a fixed size, so a sheet that scaled
    with the window would show a different number of columns on every screen.
    It lives in `baylee-client-core` because all of it is arithmetic, and
    arithmetic with a window in front of it is arithmetic nobody tests.
    `fit` shrinks before it moves and never writes itself back. The geometry
    is in `ClientSettings` (the owner said *clientseitig*) and not
    `Preferences`, which travels with the account.

    Two mechanics worth not re-deriving. The drag is a `Pointer<Press>` plus a
    per-frame cursor read rather than `Pointer<Drag>`, because the duel HUD is
    a retained tree rebuilt on every snapshot and hover — a chain bound to the
    header entity dies when that entity is despawned mid-gesture. And the
    geometry stays out of `HudRevision`, or a rebuild would run per pixel.
    `HudRevision` *did* gain the window size, which nothing in it followed
    before: a HUD built for one size stayed that way through a resize, latent
    everywhere the overlay reads `windows`.

    *And a defect the test found in itself.* `/pointer` presses and releases
    in one call, so a drag cannot be proved through `dev-control`;
    `input::dragging` proves it headlessly on the sheet's `Node`. Its release
    then wrote the developer's real `~/.config/baylee/client-settings.json`,
    moving the sheet in their own client by the delta the test had invented.
    `ClientSettings::save` is a no-op under `cfg(test)` now — the in-memory
    write is what a test has business asserting, and the encoding is proved by
    `settings_round_trip_through_json` without touching a file.

56. **"Gehe noch Mal über die UI und schau, dass sie gleichmäßig und
    ordentlich aussieht."** *Done. Four defects, and every one of them was
    something the eye reads before it reads any single panel.*

    *Four left edges down one side of one screen.* The tab bar held its tabs
    8 logical pixels from the window's edge, the phase rail under it held its
    steps 10, and the mana chip and the prompt slip stood 12. Vertically the
    chip cleared the hand bar by 10 and the slip beside it by 12. Each was
    defensible alone; together they read as carelessness, because a shared
    margin is a decision and four near-misses are an accident. `hud::EDGE`
    and `hud::ABOVE_HAND` are the two numbers now, and every one of those
    panels measures from them.

    *A state-dependent border moved the row it was in.* `bevy_ui` **adds** a
    border to an auto-sized node's box, so the seat tab's rim — one pixel at
    rest, two when active or focused — made the tab whose turn it was two
    pixels taller and wider than its neighbours, and the whole strip shifted
    sideways every time the turn passed. The rim is two pixels always and
    says what it has to say in colour: `ACTIVE` for the turn, the seat's own
    identity colour for the focus, that colour at 40% alpha at rest. Which
    also gave `is_focused` a channel of its own — it had been carried by that
    width and by nothing else.

    *The tab bar did not state its height, so a tab that grew grew under the
    rail.* Measured on the running client: the active tab's gold bottom
    border read (72, 55, 31) where its top read (214, 163, 79), the same gold
    seen through the rail's 88% black. `hand::TAB_H` states it now — 56, with
    no slack in it: 2 + 2 of border, 4 + 4 of padding and two line boxes of
    16.8 and 13.2 with 2 between them come to 44, and the strip's own 6 above
    and below make exactly 56. After: (203, 154, 74) against (214, 163, 79),
    the difference being the tab's own shadow.

    *Which the pass then walked straight into.* Fixing the caret's column
    meant reading the tab's height off the screen, and the arithmetic that
    reproduced it said there was no room in the strip at all — so anything
    that adds a **third** line to a tab overflows it silently. Exactly one
    thing does: the commander-damage track (CR 903.10a), which is drawn only
    once a commander has connected, so no ordinary game shows it. Forced on
    and measured: the tab stood 58.5 tall, its top border cut off by the
    window's edge and its bottom border drawn over the phase rail. It sits
    beside the life total now, where it costs width instead — the cheaper of
    the two on a strip that states its height and not its width, and where a
    second life total belongs anyway. Not free either: the bar neither wraps
    nor clips, so eight seats all carrying a track widen every tab by about
    ninety pixels. `nothing_new_is_stacked_into_a_seat_tab` counts the calls
    that stack a row into a tab and expects two; the layout that would prove
    it directly exists only inside a running renderer.

    *And every node of the track is `Pickable::IGNORE` now,* which on the
    life line is load-bearing and not tidiness: anything pickable in front of
    a control stops `PickingInteraction` at itself, so `Feel` would have gone
    dead across the whole track — the label finding a third time, invisible
    in an ordinary game for exactly the reason the overflow was.

    *And the one the pass was not looking for.* `HudRevision` never compared
    `chosen_index`, so the answer chooser's brass highlight followed the
    pointer — which rebuilds the tree — and not the keyboard, which does not.
    It is a field now, and `every_field_of_the_revision_is_both_compared_and_
    assigned` reads `HudRevision`'s field names out of `hud.rs` and checks
    each against both halves of `overlay.rs`, so the next field cannot be
    forgotten the same way.

    *Two smaller rules that came out of it.* `Feel` owns `BackgroundColor`
    from `base` every frame, so a fill it does not know about survives one
    frame — every control that changes fill with state needs that state in
    the revision. And the fill under a control that is *off* is
    `palette::SLIP_GHOST`, never `Color::NONE`: on a node carrying a drop
    shadow that is not "no fill" but a hole with the shadow showing through.

    *The trade taken knowingly.* The priority caret is drawn whatever
    happens and merely goes `Color::NONE`, because a caret that appeared and
    vanished shoved every seat beside it. Inline that indented the name by
    the caret's own advance and left the counts under it hanging seventeen
    pixels to its left — two lines of one tab that no longer shared an edge.
    It stands in its own column now, which costs nothing vertically (the
    marker is shorter than the stack beside it) and fixes the edge.

57. **"Implementiere den Tag/Nacht Zyklus mit Mechanik in die Engine.
    Implementiere auch einige dazugehörige Karten."** *Done — and on the way
    it found a 9/7 Demon that anybody could cast for {0}.*

    The designation is CR 732: one game-level `Option<DayNight>` that starts
    as neither and, once set, never returns to neither. The check is the
    untap step's *second* turn-based action (CR 502.2), and it reads the turn
    that just ended — day becomes night when that player cast no spells,
    night becomes day when they cast two or more, one spell holds either way
    in both directions. That reading is why `GameState::previous_turn` had to
    exist: `PerTurn::reset()` runs at the top of `begin_turn` and the active
    player swaps in the same breath, so the top of `begin_turn` is the single
    instant at which both the seat that just played and its spell count are
    still true. `the_check_reads_the_turn_that_just_ended_and_not_this_one`
    is what fails if that snapshot moves a line.

    *Daybound and nightbound had to become per-face keywords first.* CR
    702.145g says "no permanents with daybound", and 702.145c fires on a
    front face; a card-level keyword makes the first unsatisfiable and the
    second fire on a permanent that has already transformed. `FaceDef` owns
    `keywords` now, with face 0 inheriting the card's when it states none —
    so all 1360 other cards keep writing one line. The delta that a pool dump
    would have shown is one card: **Twining Twins** put its flying and
    vigilance at card level, and its Adventure back, Swift Spiral, is an
    Instant. It had been casting a flying, vigilant instant. The test that
    was written to catch the family caught it instead, and is narrowed to
    what it can actually assert —
    `daybound_and_nightbound_are_printed_on_the_face_that_has_them`.

    *The free spell.* `cast_wizard.rs` offers every non-front face as a cast
    *mode*, skipping only lands and `!castable_from_hand` — and a transformed
    back prints no mana cost, so it was offered for `{0}`. Nothing in a
    `CardDef` says which layout a card was printed in (CR 712.2 vs. 712.4a),
    so `castable_from_hand` is the whole difference, and every card in the
    pool had left it at the default. It had never fired only because every
    transforming DFC there had a *land* back. Three did not: Westvale
    Abbey's Ormendahl, Profane Prince (9/7), Hostile Hostel's Creeping Inn
    (3/7) and Balamb Garden, Airborne. All three are stubs, so the fix is in
    the generator rather than in the files — `stubgen::render_face` writes
    the refusal for any back face that prints no cost and is not a land,
    which is the rule that tells the two layouts apart: an MDFC's back, a
    disturb back and an adventure all print one.
    `a_back_face_with_no_printed_cost_is_never_castable_from_the_hand` reads
    it back out of the compiled pool. The first version of that test read
    *nightbound* instead, which would have guarded the five new werewolves
    and let the next Delver of Secrets straight through.

    *Two layout defects, both found by photographing the running client and
    neither by reading the code.* The rail's head now says which turn it is
    and what the game is, and the designation block was first laid out as a
    column: measured 30.5 logical tall beside the turn number's 19.5, on a
    strip where the two sit side by side. Both are Rows of a stated
    `HEAD_H = 22.0` now, the turn block carrying a transparent 1px border so
    it is measured the same way, and both read logical 73.0–92.5 after.
    Then night: the pill was `PANEL` on a `PANEL` rail and measured (13, 15,
    21) against (12, 14, 20) — a pill by day and a bare floating glyph by
    night. Both fills are `PANEL_LIT`; what changes with the designation is
    the sun in `PARCHMENT` against the moon in `INK`.

58. **"Machine-owned; fix the reader" — and the three lands that had been
    milling the wrong player.** `codegen` had only ever written a file that
    was missing or still carried `// GENERATED STUB`, so a card one of the
    readers wrote *in full* was hand-owned from the moment it existed. That
    is backwards for the thing it was protecting: `landgen` and `scriptgen`
    each wrote hundreds of cards, so a rule that read a sentence wrongly got
    every card printing that sentence wrong — and the file in front of you is
    one of them. Patching it leaves the other ninety-nine broken and teaches
    the reader nothing.

    A card a reader wrote is machine-owned now: it carries
    `// IMPLEMENTED — generated by xtask codegen` and `codegen` rewrites
    it on every run, so the only edit that survives is the one in the rule,
    which corrects every card that rule reached at once. `xtask adopt --name`
    is the deliberate way out, for a card that genuinely needs something the
    reader cannot say; it strips the marker and the file is a person's from
    then on. `validate` reports the split, 212 hand-owned against 364
    machine-owned, because that ratio is what says how much of the pool is a
    testable rule rather than a transcription.

    *What the first run found.* 62 of the 364 machine-owned files had drifted
    from what their reader produces today, and the drift had been invisible
    for exactly as long as the files were untouchable. Fifty-nine were a
    stale summary on the marker line. Three were rules: **Duskmantle, House
    of Shadow**, **Nephalia Drownyard** and **Orzhova, the Church of Deals**
    each print "target player mills…" / "target player loses 1 life", each
    offered `TargetSpec::AnyPlayer` — and each then applied the effect to
    `PlayerRel::You`. Three lands that asked which opponent to mill and
    milled their controller instead. The reader had already been corrected:
    `scriptgen` wrote all three in `6bd876d`, and nine commits later the same
    day `457647f` taught it that an effect handed a target says
    `PlayerRel::Chosen` rather than `You`. By then the three files existed,
    which under the old rule made them hand-owned, so the correction reached
    every card written after it and none written before.

    The lesson is the ownership rule itself, and it is the reverse of the
    usual instinct: a generated file that cannot be regenerated is not
    protected, it is *stranded* — cut off from every fix its generator will
    ever receive, with nothing reporting that it has fallen behind.

59. **"Das Flackern der Karten und anderer Sachen auf dem Feld bleibt" — the
    report had a second cause, and it moved nothing.** *Fixed.* Entry 35 and
    `db252ca` found a real defect behind the same sentence (a pickable preview
    panel opening onto the pointer that opened it) and closed the report with
    it. The owner played again and the flickering was still there.

    The second cause was `card_ui.wesl`. Every card in the hand, the preview,
    the stack and the tray carried a metallic coat driven by `globals.time` on
    a continuous six-second loop, so the whole hand bar changed a little on
    every frame with nothing hovered, nothing moving and nobody's turn. What
    named it was a 24-by-16 grid of mean absolute pixel difference over two
    frames of a still table: 18–30 per cell across the hand bar, 0 across the
    felt. A repositioning bug moves cards, and the cards had not moved — which
    is why "I think it has something to do with the rerendering, repositioning
    of cards" pointed at the wrong half of the client, and why reading the
    glide and the hover for a second session would not have found it either.

    `crates/baylee-client-table/src/sheen.rs` is the fix and it is also what the
    owner asked for on its own merits: the sweep is one-shot, bottom-right to
    top-left, on a card that is *new* — drawn, played, or opened in the
    preview — and quicker for each card in a burst, retiring itself when the
    band is over. The material stays metallic; only the motion is spent. The
    same grid on a still table now reads a maximum of 2.4 and 0–2 across the
    hand, the residue being the amber activatable border the owner asked to
    keep.

    Two lessons, both about the measurement rather than the shader. A fix
    measured against the fault it *found* still has to be measured against the
    sentence that was **reported**; entry 35's grid was never taken, so the
    hand's own churn sat in plain sight through two sessions and was once
    written off as the ambient sky. And a `/screenshot` round trip costs about
    2.4 s in a debug build, so a sub-second animation cannot be photographed at
    its own speed at all: the sweep had to be slowed to twelve seconds to be
    seen, and the first attempt to read it diffed two *adjacent* frames that
    had landed on the same phase and reported 2.8 where the widest pair of the
    same run reported 78.7.

60. **A mana pool was never emptied, in any step, ever.** *Fixed.*
    `ManaPool::empty_at_step_end` was written for CR 106.4, carried the rule
    in its own doc comment, and had exactly one caller in the workspace: its
    own unit test. Nothing in the engine called it. Mana therefore floated
    across steps, phases and whole turns — a Forest tapped in the first main
    phase was still paying for things in the opponent's end step three turns
    later — which is a whole category of illegal play rather than a card
    behaving oddly.

    It was found by measuring, not by reading. A test about which face of an
    adventure is offered kept being answered by the *previous* turn's mana,
    and the print that proved it was `pool=ManaPool { plain: [0, 2, 0, 0, 0,
    0] }` at the start of turn 3 with nothing tapped in it. The grep came
    after: one caller, and it was the unit test.

    The fix is one loop at the top of `advance_step`, which is the only place
    a step or phase ever changes. It is before the match rather than after,
    because the turn-based actions in those arms belong to the step being
    *entered* — the draw of CR 504.1 happens in the draw step, and mana made
    in the upkeep must not pay for anything after it.

    The blast radius is the interesting part, and every bit of it was a test
    that had quietly been living on banked mana:

    - Eleven engine tests drove a turn with a loop that tapped every land the
      moment one was offered. The first offer is in the *upkeep*, so they now
      spent the whole board there and reached the main phase with nothing.
      All of them tap in a main phase now.
    - `mdfc_tests` gave Sheoldred four swamps for a `{3}{B}{B}` creature. It
      only ever worked because two turns of four swamps is eight mana.
    - A miracle (CR 702.94) was offered at the instant of the draw, which is
      before anybody holds priority, so with an empty pool it was a question
      nobody could ever say yes to. The reveal is a triggered ability and the
      cast happens when it resolves, so the offer now comes after the
      priority round — the only place this engine lets a player float mana,
      because a cost is paid from the pool and CR 601.2g is compressed away.
    - The client's `duel_flow` suite stopped reaching `ChooseCards`,
      `ChooseTargets` and `YesNo` at all. Its greedy loop guarded tapping to
      its own main phase and then reached the same lands through
      `LegalActions::abilities`, where a mana ability is also listed: it
      tapped out in the upkeep every turn. Three questions of coverage were
      resting on mana no rule allows to still be there.

    The lesson is the one about dead code that is not dead: a method whose
    only caller is its own unit test is a rule the codebase *describes* and
    does not *apply*, and it reads as implemented from every direction —
    the name, the doc comment, the passing test. Grep for callers, not for
    the rule.

## Fourth pass, 2026-09-10 — found while making a card-less ability say so

### 30. Ward never fires — FIXED, and the cause written here was wrong

`AbilityDef::Ward { mana }` is read by `trigger.rs` and the whole path
exists: three synthetic effect lists, a scan that looks for a `SpellCast` or
`AbilityTriggered` event, and a `PlayerMayPayOr` that counters the spell if
the tax is declined. It fires for nothing. Measured on Twining Twins
(ward {1}), targeted by an opponent's Path to Exile: the Path resolves with
no question asked, and the same is true of a token copy of it.

**The timing diagnosis that stood here was wrong**, and it is worth keeping
the correction visible: it read that the scan's window opens before the
spell has targets, because `SpellCast` is journalled when the cast begins.
`cast_wizard` writes `obj.targets` and records `SpellCast` *after* it
(`cast_wizard.rs` ~977, then ~1046), so the scan sees exactly what it is
looking for. A probe in `trigger.rs` on the failing case printed the window
entry `SpellCast { object: ObjectId(123#0), player: PlayerId(1) }` with
`targets_this=true`, and then the `AbilityTriggered` the scan queues. The
trigger is collected, goes on the stack above the spell, and is resolved.

It dies in resolution, one line lower down. `Effect::PlayerMayPayOr` asked
`eval::players` which seat owes the tax; ward says `PlayerRel::
ControllerOfTarget` — the caster — and `eval::players` answered `vec![]` for
it, because that relation and `Chosen` need the resolution's own context and
only `resolve::players_of` has it. The `.first().copied()?` then returned out
of the effect entirely: no question, and not even the
`CounterTargetSpellOrAbility` fallback that a declined tax runs.
`players_of`'s own doc comment already named the trap — it is how Abraded
Bluffs shipped as a land that deals no damage — and **ten** sites were
reaching past it.

**The same seam, four more victims**, found by sweeping the pool for both
relations rather than for ward:

- **Path to Exile** — `OptionalBasicLandSearchFor { ControllerOfTarget }`.
  Entry 7 above read this card's ramp half off its source and said it
  implements exactly what it prints. It does, and it did nothing.
- **Bojuka Bog** — `ExileGraveyard { Chosen }`: a land that costs a land drop
  and exiles no graveyard.
- **Jace, the Mind Sculptor −12** — `ExileLibraryAndShuffleHand { Chosen }`.
- **Ertai Resurrected**'s two halves — `DrawCardsFor { ControllerOfTarget }`,
  which fault 34 hides: a `ModalTriggered` is never collected at all, so the
  draws are not reachable to be wrong yet.

Fixed by routing all ten sites through `players_of`, and by changing
`eval::players` to return `Option<Vec<PlayerId>>` — `None` for the two
context relations. The `Option` is the half that matters. `vec![]` reads
exactly like "no seats matched", so a new caller swallows the trap without
noticing; a `None` cannot be consumed without a visible decision, which is
the same convention-into-a-build-failure idiom the card tests use. **One**
caller legitimately has no resolution to ask — `eval::graveyard_options`,
which enumerates legality *before* one exists — and now says so in a
sentence instead of by accident. This paragraph said "two" until the
callers were counted: `eval::players` has four, and the other three
(`resolve::players_of` and two in `team_tests`) `expect` a relation the
state can answer. A claim about how many places may do something is exactly
the kind this file has been wrong about before.

Three tests, one per victim the pool can reach today:
`keyword_tests::ward_taxes_the_opponent_who_targeted_it`,
`card_tests::path_to_exile_offers_the_ramp_to_the_creatures_controller` and
`card_tests::bojuka_bog_exiles_only_the_graveyard_it_targeted`. Each asserts
the **seat** and not merely that a question was asked, because offering
Path's search to the caster would be just as wrong and would pass a test
that only counted a `ChooseCards`. Each was mutated by reverting its own
site alone: each failed, and only that one.

Two more were added afterwards, and the reason is worth stating: the ward
test proved the tax was **asked** and returned there, and everything past
that point — `resume_tax_choice`, the pool debit, the
counter-the-spell fallback — was code that had never executed in a game,
because until this fix nothing reached it.
`keyword_tests::ward_declined_counters_the_spell_that_targeted_it` answers
no and finds Path in its owner's graveyard with the creature still on the
battlefield (CR 702.21a is "countered unless paid", not "fizzles");
`ward_paid_lets_the_spell_through_and_costs_the_mana` answers yes, finds
the pool one lighter, and then has to decline Path's basic-land search on
the way through — which is the ramp half of this same entry proving itself
alive. Mutants: `actually_paid = true` kills the first,
`actually_paid = false` the second.

Prowess is the same branch and is *not* the same fault — it reads the
`SpellCast` event alone and needs nothing from the spell's targets. It is
also reachable, and is now played rather than read: **Sokka, Tenacious
Tactician** prints menace and prowess, gives both to every other Ally his
controller has, and makes an Ally token on each noncreature spell, so one
board proves the card-less half of the synthetic-trigger fix by playing
it — `token_tests::a_token_grows_on_the_prowess_it_was_lent`, where the
first Brainstorm makes the token and the second is the spell its borrowed
prowess answers. With the old guard back in place the token stays 1/1.

(The first draft of this entry said the pool had no implemented prowess
creature. It was grepped for the printed word `Prowess` under `cards/`
rather than for `KeywordSet::PROWESS`, which is how a keyword is spelled
where it counts — the pool-wide-claim lesson, once more.)

The fault that found this one is still worth recording as a pair: the change
that surfaced it made the card-less half of an ability handle honest, which
is what let a copy of a warded creature be *queued* a trigger at all. That it
then fired for nobody was a second fault underneath the first, and it turned
out to be the larger of the two.

## Fifth pass, 2026-09-10 — from the owner's UX report

### 31. Suspend was offered before it could be paid for — FIXED

Reported as *"Suspend works different. The text says: Rather then cast this
spell from your hand, PAY x and exile …, so first tap and pay mana, then
suspend."* — which is exactly what the card says and exactly what the engine
half of it did not ask.

`abilities.rs`'s hand-zone scan offers cycling and suspend. Every activation
branch there goes through `can_afford` before it pushes; the suspend branch
was `AbilityDef::Suspend { .. } if sorcery_timing`, matching on the turn and
on nothing else. `actions.rs` **does** charge the cost — `mana_pay::pay`,
answering `cannot pay the suspend cost` when the pool is short — so the offer
and the answer disagreed: a card with suspend was listed as suspendable off
an empty pool and refused on the click. Suspend's first ability is an
activated one with a cost (CR 702.62a), so it belongs to the same rule as its
siblings, and `can_afford`'s mana half is now `can_pay_mana`, called by both.
`offer_tests::a_suspend_card_is_offered_only_once_its_cost_is_on_the_table`
holds it; with the old guard back the first assertion fails.

The report's parenthesis — *"(There are other suspension costs not only
mana)"* — is true of Magic and is **not fixed**, because it is a DSL
limitation rather than a defect in this pool. `AbilityDef::Suspend { counters:
u8, cost: ManaCost }` (`baylee-cards-dsl/src/ability.rs`) can say only mana,
and the pool prints exactly two suspend cards — Ancestral Vision
(`sorceries/mv_0/ancestral_vision.rs`, Suspend 4—`{U}`) and Profane Tutor
(`.../profane_tutor.rs`, Suspend 2—`{1}{B}`) — both of them mana-only. So
nothing in the pool as it stands is misrepresented. A suspend cost with a
`CostPart` in it wants `cost: Cost` here and `pay_cost` on the apply path,
which is the change to make when a card that needs it arrives.

### 32. A card with no mana cost was castable for nothing — FIXED

Found while wiring entry 31's client half, on the same card. Ancestral Vision
prints **no** mana cost, which CR 202.1b says is not the same thing as a cost
of `{0}`: a card with no mana cost cannot be cast unless something gives it an
alternative cost or lets it be cast without paying one. Every affordability
probe in `casting.rs` asks only whether the pool covers the cost, and a pool
covers a blank cost trivially — so a card whose entire text is a suspend
ability and "target player draws three cards" sat in `legal.castable` from the
hand of anybody who reached their own main phase, for free, and the suspend
ability was the *worse* of the two things to click.

`ManaCost` had the distinction all along and nothing read it: Ornithopter's
`{0}` is one `Generic(0)` symbol, a blank is no symbols at all, and
`to_string` has always written them as `"{0}"` and `""`.
`casting::has_a_printed_cost` is that question, asked by `can_cast` and by
`cast_wizard::cast_options` — the two probes that must agree — and asked of
the **printed** cost, because `with_less_generic` rebuilds a cost symbol by
symbol and does not write back a `Generic(0)`, so `{0}` reduced by nothing
comes out blank. That trap cost one debugging pass: guarding `normal_cost`
instead of `c.mana_cost` made Mox Opal uncastable.

The pool half is the same class as entry 31's DSL note and was live rather
than theoretical: `face!`'s default cost is the *blank* one, and **Mox Opal**
and **Pact of Negation** both print `{0}` and both omitted the field, so both
were sitting in the blank set. They now say `mana_cost = mana!("{0}")`.
Codegen has always emitted the distinction correctly — these two are
hand-written files. `offer_tests::a_face_with_no_mana_cost_has_another_way_
out_of_the_hand` is the guard: a face may print no cost only if the card
suspends or the face has an alternative cost, so the next hand-written `{0}`
card that forgets the field fails the build instead of becoming quietly
uncastable.

The client mirrors the rule in `reachable` for the reason it mirrors the
timing one: a blank cost is payable by an empty pool, so a suspend-only card
was lit indigo with a plan of no taps at all, and the click armed a run that
finished at once and asked the engine to cast a card it will never offer.

Noted here and fixed later: `progress.rs` cited rule 702.61 for the suspend
countdown while `actions.rs` cited 702.62 for the suspend cost, and one of the
two had to be wrong. Suspend is CR 702.62, so the countdown was the wrong
half; it was corrected with the rest of the tree's citations.

The two numbers above are written without their `CR` on purpose. They are a
record of what a file *used* to say, and `xtask cr-check` reads every `CR`
followed by a rule-shaped number as a claim about the rules — which this
sentence is not making. A log that quotes an old wrong citation in the
citing spelling is a finding the tool can never clear.

### 33. The self-play harness was calling finished games loops — FIXED

Found because an engine change (entry 32, which lands next) tripped the
acceptance soak's floor: two of the four games no longer finished. The change
was correct and the floor was right to fire — but the games it was firing on
were not looping.

`play_report`'s own repeat detector keys on `snapshot_hash` plus turn, step
and the open question, and halted on the **second** sighting of a key. One
repetition is not a loop. A question that interposes itself between the last
pass of a priority round and the end of the step reopens that round with the
game in exactly the state it was in when the round began, and `snapshot_hash`
covers the rules state and not the engine's queue of offers waiting to be
made — so the two rounds hash alike. A **declined miracle** is that shape, and
it is the commonest one there is.

Measured, not argued: an instrumented replay of seed 42 printed the same hash
at actions 110–114 and the step advancing at 115, in a game that is won on
turn 7. Seed 7 was the same and is won on turn 56 — it had been halting at
turn 13 since before this pass, which is why the floor stood at three of four
rather than four.

The detector now halts on the third sighting, which costs a genuine loop a few
more samples and nothing else, and the floor is four of four: a floor under
the measured value is exactly what let two games sit unexamined.

## Sixth pass, 2026-09-10 — found while building a deck to photograph a copy

### 34. A modal triggered ability never triggers — FIXED

Found by accident. A scratch deck for the copy-of-a-token proof opened with
Aether Channeler, whose ETB is "choose one — Bird token / bounce a nonland
permanent / draw a card". It was cast, it resolved, and **nothing happened**:
no token, no card drawn, no permanent returned, no mode asked, an empty stack,
and `last_error` reporting no refusal. Every channel a fault normally arrives
through was silent, which is what makes it worth an entry — a player reads
that as the card doing nothing, and there is nothing to report.

The cause is in `crates/baylee-engine/src/trigger.rs`, and it is the shape the
`activated-conditional-is-a-forgotten-twin` lesson describes. `collect` is the
only place a `PendingTrigger` is made, and both of its loops open with

```rust
let AbilityDef::Triggered { trigger, once_per_turn, .. } = ability else {
    continue;
};
```

so an `AbilityDef::ModalTriggered` is skipped in silence. It never becomes a
pending trigger, never reaches the stack, and is therefore never asked about.
The far half of the path is already built — `progress.rs` reads
`ModalTriggered` in three places to offer the modes and to resolve the chosen
one — so what is missing is the collection arm, not the mechanism.

Five cards in the pool carry one, and all five are marked `Implemented`:
Aether Channeler, Charming Prince, Ertai Resurrected, Inspirit Flagship Vessel
and Primaris Eliminator. That is the part to fix first — a card the
deckbuilder offers as playable whose printed ability cannot fire is worse than
a stub, because a stub says so.

Both open questions are answered by **CR 603.3c**, which turns out to carry
three sentences and not one. The mode *is* chosen as the ability is put on the
stack, which is exactly where `collect_triggers` asks it. A mode that cannot
be chosen legally — "due to an inability to choose legal targets, for example"
— may not be offered at all, and if that leaves no mode, the ability is
removed from the stack. And `trigger_count` and `once_per_turn` needed nothing
of their own, because of the shape the fix takes.

That shape is the fix's whole point: **the answer is written back onto the
queued trigger, not stacked where it is given.** `PendingTrigger` gains
`chosen_mode`, the modal question only asks while it is empty, and the engine
comes round to `collect_triggers` again with a mode already picked — so the
trigger takes the same path every other trigger takes. That path is what asks
for targets, and it reads the `TargetReq` off the **mode** rather than the
ability, because that is where a modal trigger keeps it. The old handler
pushed straight to the stack with `SmallVec::new()`, which is why Aether
Channeler's bounce would have returned nothing even once the ability fired.
Coming round also means `once_per_turn` is recorded by the shared tail and
`trigger_count` applies from the collection loop, without a second copy of
either.

The `once_per_turn` half of that wants one qualification, because it is only
three quarters true and was before this change as well. The untargeted tail
records the fire, and so does the `EventObject` branch; the *targeted* path
does not — it returns to ask the question, and neither it nor the
`PlanKind::Trigger` handler that answers it ever writes `ability_fires`, so a
once-a-turn trigger that targets by any other spec would fire on every event
it saw. Nothing in the pool is that shape: Jin-Gitaxias, Progress Tyrant is
the only `once_per_turn = true` there is, and both of its abilities target
`EventObject`. A line the targeted path is owed, then, rather than a fault
anyone can reach.

Both collection loops now ask `trigger::triggered_parts`, which reads
`Triggered` and `ModalTriggered` alike — one function so the pair cannot drift
apart again, which is the whole of the
`activated-conditional-is-a-forgotten-twin` lesson.

Two more faults fell out of the same seam, both of them the reason the far
half looked finished:

- **Two `take`s in a row is one condition and two takes.** The
  `ChooseCastMode` handler opened with
  `if let Some(PlanKind::PlayLandFace{..}) = self.pending_plan.take()`, which
  consumes the plan *whatever it holds*, so the modal-trigger branch beneath
  it could only ever see `None`. It is one `take` and one `match` now.
- **`obj.mode_index.map_or(0, …)` at resolution.** A modal trigger that
  reached the stack without a mode resolved its **first** mode in silence,
  which is the same failure shape as the one this entry is about. Both reads
  are `expect`s, and every push site carries the mode through
  `Engine::set_top_mode`.

Six tests, in `card_tests`: the question is asked with every legal mode on
it; the untargeted mode resolves (one Bird with flying); the targeted mode
asks for *its* target and the creature goes back to its owner's hand; a mode
with no legal target is not offered; Ertai Resurrected's destroy mode, which
is the only place in the pool where
`Effect::DrawCardsFor { who: PlayerRel::ControllerOfTarget }` can run at all;
and Panharmonicon beside Aether Channeler, which asks `ChooseCastMode`
**twice** and takes a different answer each time — the mode is a property of
the trigger *instance*, so the `trigger_count` arm and the write-back are
proved in one shot. Three mutants were run: skipping `ModalTriggered` in
`triggered_parts` kills all six, offering every mode regardless of legality
kills two, and dropping the mode's own target requirement kills two. The
sixth test is the one no narrow mutant isolates — only the first reaches it —
which is what a test of a *path* rather than of a predicate looks like.

Two claims in all of this belong to the pool rather than to the rule, and are
worth pinning down before they read as tested. The third sentence of CR
603.3c — no mode can be chosen, so the ability is removed from the stack — is
**unreachable today**: all five cards carry a mode that needs no target or
takes up to one (Inspirit Flagship Vessel's two are both `up_to_one`, Ertai's
third is an empty `mode!(&[])`), so the option list can never come back empty.
The branch is written and is not exercised, because no card can exercise it.
And Ertai's counter mode is the one mode whose *target* path nothing tests:
`TargetSpec::SpellOrAbility` does enumerate the stack (`eval.rs`), so that
mode is filtered out for the honest reason rather than for want of an arm, but
proving it takes a spell held on the stack while Ertai flashes in, and the
destroy-mode test proves `DrawCardsFor` instead.

The mode filtering is load-bearing in a way that is easy to miss, and the
Ertai test found it by failing: with an empty stack Ertai's counter mode is
not offered, so **the position answered is not the mode number**. The answer
handler maps position through `options[index].kind` and refuses an index the
list does not hold, which is a bounds check the wizard path has always had and
this one never did — an out-of-range answer reached the resolution `expect`
and panicked the game.

## Seventh pass, 2026-09-11 — from the owner's play session

### 35. A triggered ability fired once for a whole batch of events — FIXED

Reported from a live game: Aang and Katara made six Ally tokens, which was
right, and then "four of them disappeared and only one of the two was handled
correctly — haste and 2× +1/+1; the other should have got it too."

Two different things, and only one of them is a rules defect.

The tokens did not disappear. Five of the six were identical 1/1 Allies and
the client draws identical permanents as one pile (`CardGroup`), so a board of
six read as two. That is a legibility problem in the client — the pile does
not say how many it holds — and it is on the UX backlog, not here.

The rules defect is why one token differed from the other five. Wartime
Protestors says "whenever another Ally you control enters, put a +1/+1 counter
on that creature and it gains haste until end of turn", and the ability fired
**once** for six simultaneous arrivals. `trigger::collect_for_objects` scanned
the new journal entries for each ability and then did this:

```rust
for entry in events {
    if matches(trigger, &entry.event, state, permanent, obj.controller) {
        …push `times` triggers…
        break; // one trigger per event per ability — next event
    }
}
```

The comment describes the intended rule correctly and the `break` implements a
different one: it leaves the *event* loop, so the ability fires at most once
per collection window however many matching events that window holds. The
first Ally to arrive was answered and the other five entered unnoticed.

Panharmonicon was not involved and was not wrong: `trigger_count` doubled the
one trigger that did fire, which is exactly the 2× +1/+1 that was reported.

Four copies of the same `break` were there — the emblem scan, prowess, granted
triggered abilities and the ordinary one. All four are gone.

**What made the old shape look defensible**, and the check that had to come
before removing it: an ability worded "whenever **one or more** … " does fire
once for a whole batch. Storm the Vault is the only card in the pool whose
printed text is worded that way, it is an unimplemented stub, and `scriptgen`'s
trigger table reads exactly four corpus modes (`ChangesZone`, `Phase`,
`Attacks`, `Taps`) and refuses the batch ones outright, so no machine-owned
card encodes batch semantics either. Nothing was relying on the accident. When
Storm the Vault is written it wants a `Trigger` variant of its own, not this
line back.

Also fixed by the same change, and worth naming because neither had ever been
seen to be wrong: Ondu Cleric's rally gained life once for a batch of Allies
instead of once per Ally, and prowess counted one spell per window rather than
every noncreature spell cast in it.

The test is `a_rally_trigger_fires_once_for_every_ally_that_entered`, and its
assertion is a **count** in both directions: each of the three tokens carries
exactly one +1/+1 counter. Zero fails the old code; anything above one would
fail the other way this loop can be written wrong, which is firing per
permanent *and* per event and giving N² triggers for N tokens.

### 36. A permanent that changed zones kept what it remembered — FIXED

Reported in the same session: "flicker a tapped creature makes it enter
tapped", and then "I flickered a land and it came back tapped as well".

CR 400.7 makes an object that changes zones a new object with no memory of its
previous existence, and `GameState::move_object` — the one door every zone
change goes through — cleared the layer cache and the copiable base and
nothing else. The tapped bit, the marked damage, the deathtouch flag, the
counters and what the permanent was attached to all rode into the exile zone
and back out again.

So this is not a flicker fault. Aminatou's −1 and Ephemerate were how it was
noticed; a creature bounced and recast, and anything reanimated out of a
graveyard, had the same hole.

The reset is in `move_object`, conditioned on `from_zone == Zone::Battlefield`
rather than on the arrival. That direction is load-bearing: several effects
write these fields *before* the move, and `SearchDest::Battlefield` is the
clearest — it taps the land it fetched and then moves it onto the battlefield,
so a reset on the way in would undo the half of "put it onto the battlefield
tapped" that does the work. "Enters tapped" as a printed characteristic is
applied by `apply_enter_modifiers` afterwards and is untouched either way.

`riders` deliberately stay: a card exiled from the battlefield is linked to
whatever exiled it (Skyclave Apparition reads its own exiled card's mana value
from one), which is among the exceptions CR 400.7 is written around. So do the
spell-shaped fields — `x_value`, `kicked`, `targets` — which a permanent
resolving off the stack still needs and which no permanent ever writes.

`sba::put_into_graveyard` had been clearing damage and the deathtouch flag by
hand, which was one caller doing what every permanent leaving the battlefield
needs. Those two lines are gone, so the two cannot drift.

Before clearing `counters` and `attached_to` there: every dies- and
leaves-the-battlefield trigger in the pool was read, because `matches` and
every dies-effect read the object *after* the move and there is no LKI
snapshot. All four (Solemn Simulacrum, Soulherder, Skyclave Apparition,
Reveillark) read the graveyard, the exile rider or nothing at all — none reads
the dead object's counters, tapped-ness, attachment or projected power. A card
that did would be an LKI fault of its own, not a reason to leave this.

That scan read *triggers*, which is one of the two shapes a stale read takes.
The other is an effect list that moves an object and then reads it inside a
single resolution, and sweeping `Amount`'s object-reading variants against the
pool found two of those — both already wrong before this change, and both
entry 38.

The test is `a_blinked_permanent_comes_back_untapped`: a land tapped the only
way a player can tap it — by using it — then Aminatou's −1, then the land is
untapped.

### 37. A blinked permanent is the same object — RECORDED

`Effect::Blink` moves the permanent to exile and back **under its own
`ObjectId`**, so everything that names an object by id survives a flicker. The
`version` field is documented as "bumped on every zone change (CR 400.7)" and
`move_object` does bump it, but nothing in the engine ever compares it — it
reaches only the snapshot hash.

What that predicts, none of it checked yet: a removal spell targeting a
creature still resolves on it after the creature is blinked in response, where
it should be countered for having no legal target; an `EffectFilter::ObjectIs`
pump written for the old permanent still applies to the new one; and an
Equipment stays attached across the blink (fault 36 clears the blinked
permanent's own `attached_to`, which is the other side of the same wire).

A blinked **Aura** is the visible half of that, and fault 36 changed which way
it is wrong. Before, the Aura came back still pointing at its old host and
looked attached; now `attached_to` is cleared on the way out, it returns
attached to nothing, and `run_attachment_sbas` puts it straight into its
owner's graveyard (CR 704.5m). The rules answer is neither: CR 303.4f gives an
Aura entering the battlefield by any means other than resolving as an Aura
spell a *choice* of what it enchants, and the engine has no question for that
choice. So this is an unsupported interaction rather than a regression, and it
is unsupported in the direction that at least tells the player something
happened. The pool has three Auras (Journey to Eternity, Strength of the
Harvest, Glasswing Grace) and Aminatou is the one card in it that can blink a
permanent that is not a creature, so the exposure is small and the fix belongs
with the rest of 37 rather than ahead of it.

The fix shape is a new object rather than a moved one — the same thing
`create_token_copies` already does with a set of copiable values — or, much
cheaper, a `version` comparison at the two or three places that resolve a
stored `ObjectId` back into a target. One test proves it either way: Path to
Exile on Llanowar Elves, blink in response, the Elves are still on the
battlefield and Path was countered.

### 38. An effect that reads an object it just moved reads the printed card — FIXED

Found by the sweep entry 36 asks for, and **older than 36**: the cause is a
line `move_object` has had all along.

CR 608.2h: an effect that needs information about an object which is no longer
in the zone it was expected to be in uses that object's *last known
information*. This engine kept no such snapshot. `Amount::TargetPower` is
documented as "the power of the first target (last known characteristics)" and
was evaluated as `state.object(target).characteristics().power` — and
`characteristics()` is the layer cache if it is valid and the printed `base` if
it is not. `move_object` clears that cache (CR 400.7, and the comment above the
line says why: a creature that died under an anthem must not sit in the
graveyard still pumped), and `refresh_characteristics` revisits only the
battlefield and the projectable stack, so an object in exile never gets one
back. Counters reach power through the projection too (`invalidate_projections`
is what a counter write calls), so this is not the half fault 36 changed: the
counters rode along on the object before that fix and were not read then
either.

Two cards in the pool exile a creature and then read its power in the same
effect list:

- **Swords to Plowshares** — `Effect::Exile` then
  `GainLifeFor { amount: Amount::TargetPower }`.
- **Solitude** — the same pair on its enters-the-battlefield trigger.

Both gained the creature's **printed** power. A 1/1 Llanowar Elves with three
+1/+1 counters is a 4/4 and gained its controller 1 life; under a lord it was
the same. The two amounts that look like this and are not affected:
`Amount::SourcePower` already documents reading zero for a source that has
left, and `Amount::TargetCmc` (Reanimate) reads a mana cost, which is printed
and which no layer in this pool touches.

The snapshot is taken **per resolution**, not per object, and that is the
difference between this and the fix shape the entry first proposed. A snapshot
hung off the object would have no way to say *when* it was still current: 608.2g
is not "the last time this object moved", it is "the zone the effect expected
it in", and a resolution expects its targets where they were when it started.
So `Resolution` carries `target_lki` — one `TargetLki { id, version, chars }`
per target, filled by `resolve::run` on its first pass and only its first, since
`run` is re-entered after every suspended player choice and a second fill would
measure from the wrong moment.

The **discriminator is the fix**, and the snapshot is only what it reads.
`version` is written in exactly one place in the whole engine,
`GameState::move_object`, so "this object's version differs from the one this
resolution started with" *is* "this object is no longer in the zone the effect
expected". Reading the snapshot unconditionally would be the same bug pointing
the other way: an effect list that changes a permanent and then reads it, still
on the battlefield, would get the value from before its own change. Inspirit
Flagship Vessel is that shape — station a creature, tap it, then take its power
in charge counters.

`Amount::TargetCmc` was left out at first, on the reading that its one reader,
Reanimate, has a creature card in a graveyard as its target and wants the
printed mana value. It reads the snapshot too since 31.10.2026
(`resolve::target_mana_value`, shared with Mana Drain). It had 27 readers by
then, and the card's raw `x_value` it read counted X on the battlefield, where
X is 0 (CR 202.3e): Divine Offering on a Chalice of the Void cast for one gained
two life. Reanimate is right through the snapshot as well: the card it expected
in the graveyard has moved, so it is read as it was there, and a Clone
reanimated as a copy of Serra Angel costs its controller four life, not five
(`reanimate_takes_the_mana_value_the_card_had_in_the_graveyard`).

Three tests, all in `card_tests`, all built on one helper that casts an Umara
Raptor so its own rally trigger makes it a 2/2 — a target whose projected power
and whose printed power disagree, which is the whole requirement:

- Swords to Plowshares exiles it: 2 life, not 1.
- Solitude's enters trigger exiles it: 2 life, not 1 — a *trigger* resolving
  rather than a spell, which is the second path to the same `Amount` and the
  reason the sweep named two cards.
- Inspirit Flagship Vessel stations it: 2 charge counters, the live branch.

Two mutants and one honest gap. Never reading the snapshot kills the first two
(21 life where 22 is right — exactly the printed 1). Returning nothing from the
live arm kills the third and neither of the others, so the two branches are
separated rather than merely both written. The gap: reading the snapshot
**unconditionally** passes all 349 tests, because the three cards above are
every reader of `Amount::TargetPower` in the pool and a tap changes no power.
The live branch is exercised and is not *distinguished*, and no card can
distinguish it today.

One boundary this does not move. The snapshot is taken when the resolution
begins, so a target that left its zone *before* that — between the spell being
put on the stack and its resolution — is still read as printed. That is a
different 608.2g case and it wants a snapshot taken at a different moment. The
rule that would hide it is CR 608.2b — a spell or ability whose targets are all
illegal as it begins to resolve doesn't resolve at all — and this engine does
**not** perform that check: nothing between `resolve_stack_top` and
`resolve::run` re-reads target legality, and `608.2b` appears nowhere in
`crates/baylee-engine`. What has kept it quiet instead is that every effect
which touches a target looks the object up and does nothing when it is gone, so
the one visible symptom would be an `Amount` reading zero rather than a spell
resolving that should have been countered. Recorded as entry 40.

### 39. Primaris Eliminator's second mode debuffs the whole board — FIXED

Found while making entry 34's modal triggers fire, which is what made this
card's text reachable in the first place.

The printing says "Hyperfrag Round — Creatures target player controls get
-2/-2 until end of turn." The card said:

```rust
mode!(DEBUFF_EFFECTS)                        // no targets
Effect::PumpFilter { filter: &Filter::CREATURE, … }
```

No target, and a filter matching every creature on the battlefield —
including the caster's own, and including Primaris Eliminator itself. A 3/2
choosing its own second mode killed itself and everything it was standing
beside.

Two things were missing and they are one sentence of the card. The target was
already sayable: `TargetSpec::AnyPlayer` is the choice, `PlayerRel::Chosen`
reads it back, and the trigger path has offered `player_options` beside its
object ones since triggers could target at all. The **set** was not — `Filter`
has `ControlledByYou` and `ControlledByOpponent` and nothing meaning "the
player this spell chose", so the DSL could not say "creatures that player
controls".

It stays unsayable *as a filter*, and that is the fix rather than a gap left
open. A filter is evaluated against an object and is told two things, `you`
and `this` — the ability's controller and its source — and a seat a spell
chose is neither, any more than a player is an object with characteristics to
match (the argument `TargetSpec::AnyTarget` already makes). So the seat rides
on the **effect**: `Effect::PumpFilter` takes `controlled_by: Option<PlayerRel>`
beside its filter, `None` being "all creatures" and `Some(Chosen)` being "that
player's", and `resolve::bound_now` narrows the set it binds (entry 44) to
those seats. A relation that names nobody — a trigger whose target is gone —
shrinks nothing at all, which is the whole sentence declining rather than half
of it landing.

The test is `primaris_eliminators_hyperfrag_shrinks_only_the_player_it_named`,
and it asserts all three ways of being wrong: the named seat's creature dies,
the caster's does not, and the Eliminator is still standing. The mutant drops
`controlled_by` on the floor, and the assertion it fails is the entry's own
sentence — a 3/2 killing itself with its own second mode.

This was a **card** fault and not an engine one, which is why it only became
visible when entry 34 made the mode reachable: until then the trigger carrying
it was never collected.

### 40. A spell whose targets have all gone still resolves — FIXED

Found while writing entry 38's boundary, and it is the reason that boundary is
reachable at all.

CR 608.2b: as a spell or ability begins to resolve, its targets are checked
once more, and if every one of them is illegal the spell or ability doesn't
resolve — none of its effects happen, and it is put into its owner's graveyard.
Nothing in `crates/baylee-engine` does this. `resolve_stack_top` reads the
object, builds a `Resolution` and calls `resolve::run`; no step between them
re-reads target legality, and the string `608.2b` appears in no file. The
*trigger* half of the rule is there — `progress.rs`'s trigger queue drops a
trigger that can find no legal target — but that is CR 603.3d at collection
time, a different check at a different moment, and it says nothing about a
target that was legal when the trigger went on the stack and is not when it
resolves.

What has kept it quiet is that every effect looks its target up and does
nothing when the object is gone, so a bolt aimed at a creature that died in
response does nothing either way. Three things it is nonetheless wrong about,
in rising order of how visible they are:

- **A partly-illegal spell.** 608.2b counters only when *all* targets are
  illegal; a spell with two targets, one gone, resolves and affects the other.
  This engine gets that case right by accident, so the fix must not be
  "skip the resolution when any target is missing".
- **Effects that read rather than touch.** Entry 38's `Amount::TargetPower` is
  exactly this: with 608.2b in place, a Swords whose creature left in response
  would never reach the life gain. Without it, the amount is read — which is
  why entry 38's snapshot boundary is a real case and not a hypothetical one.
- **The journal.** `GameEvent::StackObjectResolved` is recorded for a spell
  that should not have resolved, so anything counting resolutions — a future
  storm count, a "whenever you cast" ledger, a replay — counts one too many.

The fix has a shape but wants care about *which* legality. "Illegal" in 608.2b
is the target's own legality against the spell's `TargetReq`, re-evaluated now
(shroud gained, type changed, protection, or simply gone), not merely
`state.object(id).is_none()` — and the check runs before any cost, any
replacement and any effect. It belongs in `resolve_stack_top`, beside the
`targeted` read that is already there, and it needs `res.targeted` to tell a
spell that printed the word "target" from one that never did.

**Closed (#116), and by a person walking into it rather than by this entry.**
The owner cast Heroic Intervention in answer to an opponent's Banishing
Stroke and lost the creature anyway — the same rule, found in a game a year
after it was written down here. `Engine::target_legality` asks it now, in
`resolve_stack_top` and above the spell/ability split, because an Aura is a
targeted *permanent* spell and a check inside either branch would miss one of
them. It asks with `eval::target_options` and `eval::target_player_options` —
the very enumerations that offered the targets — so an offer and a re-check
cannot disagree.

Two of the three readings above turned out right and worth keeping. The
partly-illegal case is handled rather than accidental: the legal subset is
written back once, before the `Resolution`s are built, which is safe here
because a `TargetReq` carries **one** spec and nothing reads `targets` by
index. The journal is right for the same reason CR 603.4's arm is —
`StackObjectDidNotResolve`, never `SpellCountered`, because nothing countered
this.

What is **not** closed is the rule's own example. "For every instance of the
word 'target'" wants two separate instances, which this DSL cannot spell:
Plague Spores' "destroy target nonblack creature and destroy target land" is
one `TargetReq` short of being expressible, so that half waits on the DSL and
not on the engine. And a target blinked in response still reads as legal,
because `GameObject::targets` holds a bare `ObjectId` where `object.rs`'s own
header prescribes `(ObjectId, version)` — that is #117, and it is this defect
one layer over.


### 41. A trigger that found no target ate the trigger behind it — FIXED

Found while writing entry 40, in the one branch of `collect_triggers` that had
never been reached by a test.

The loop peeks (`trigger_queue.front().cloned()`) and each path pops what it
took. The ordinary tail pops the entry and *then* asks a synthetic trigger —
a granted triggered ability, the only kind whose target requirement does not
live on a printed ability index — for its own target. That branch read

```rust
if options.is_empty() {
    self.trigger_queue.pop_front(); // fizzles (no legal target)
    continue;
}
```

and the entry it is talking about had already been popped four lines above. So
the second pop took the **next** trigger in the queue: removed from the game
without being put on the stack, without being asked about, and without
anything recording that it happened.

Reaching it takes a granted trigger that targets, and the pool has exactly one:
Wizard Class at level 3, "whenever you draw a card, put a +1/+1 counter on
target creature you control". A Class is an enchantment, so its controller can
hold it while controlling no creature at all — and then every draw queues a
trigger with no legal target, which is the fizzle branch. Anything queued
behind it on that same draw is what gets eaten. Across the table, Sheoldred,
the Apocalypse triggers on the same event ("whenever an opponent draws a card,
they lose 2 life"), and APNAP puts the active player's trigger in front of
hers, so the life loss simply did not happen:
`a_trigger_that_finds_no_target_takes_only_itself_off_the_queue` asserts 18
against the 16 that is right, and fails by exactly the 2 life Sheoldred was
never allowed to take.

**The same pop is in the answer path, and that is the half a player reaches.**
`PlanKind::SyntheticTriggerTarget` in `actions.rs` opens with
`self.trigger_queue.pop_front()` too — copied, reasonably enough, from
`PlanKind::Trigger` four arms above it, where it is *right*: the ordinary
targeted path publishes its question and returns before `collect_triggers`
reaches the pop at the end of its loop body, so nothing has taken that entry
yet. The synthetic path is asked after it. So a Wizard Class controller with a
creature to point at was asked for the target, answered it, got the counter —
and the trigger behind it disappeared just the same.
`answering_a_granted_triggers_target_takes_only_itself_off_the_queue` is that
one, and it asserts both halves: Sheoldred still takes her 2 life, and the
Elves still get their counter.

The fix is the deletion of two lines, one at each site. What it leaves behind
is a comment saying which pop owns the entry, because the shape that made this
invisible is the peek-then-pop-in-several-places loop, not the rule
(CR 603.3d) it implements — the rule was right everywhere. Two mutants, one
line each: restoring either pop fails exactly its own test and no other, so
the two sites are separated rather than covered by one scenario twice.

One thing the second test showed on the way and is **not** this fault. Wizard
Class's own level-up draws two cards and Sheoldred took 2 life, not 4:
`GameState::draw_cards` records one `CardsDrawn { count }` for the whole draw
and `trigger::matches` reads the event, not the count. That is entry 35's
defect surviving in the one place its fix could not see — a batch that is a
*field* rather than a list of events — and it is entry 42.


### 42. "Draw two cards" fires a draw-watcher once — FIXED

Entry 35's defect, surviving where its fix could not reach.

35 removed a `break` that let an ability fire once for a whole *list* of
matching events. This is the other kind of batch: `GameState::draw_cards`
moves the cards one at a time and then records a single
`GameEvent::CardsDrawn { player, count }` for the lot. `trigger::matches`
takes `(&Trigger, &GameEvent)` and answers yes or no; `collect_for_objects`
pushed `trigger_count(…)` triggers for each matching event, and
`trigger_count` counts Panharmonicon-style multipliers and nothing else. The
`count` field was read by no trigger path at all.

So Sheoldred, the Apocalypse took 2 life from a Divination where 4 is right —
a player draws cards one at a time, and "draw two cards" is two draws, not one
draw of two.

Seen from the test that found it: Wizard Class's own level-up draws two cards,
and Sheoldred across the table took 2.

Two fix shapes, and the choice is not obvious.

- **Record one event per card.** `draw_cards` already has the loop; the event
  would become `CardsDrawn { player, count: 1 }` per card, or lose its count
  field entirely. Everything downstream then reads a list of draws, which is
  what the rules describe, and entry 35's fix covers this case with no new
  code. The cost is the journal shape: a seven-card opening hand becomes seven
  entries, and anything that reads `count` — `DrawsExceptFirst`, the view, a
  replay — reads differently.
- **Multiply at collection.** `collect_for_objects` would read `count` off the
  event and push that many. Cheaper and contained, but it puts the knowledge
  "this event means n happenings" in the collector, where the next batched
  event will have to put it again.

The first is the one that matches what the rules say happened; the second is
the one that changes no journal.

**The second was taken, and the journal is why.** A seven-card opening hand
as seven entries is not the cost that decided it —
`engine::claim_tests`'s sweep is. It holds a card's printed sentence against
the journal's own number (*"Draw two cards"* against a `CardsDrawn` reading 2),
and its deliberate mutant is that very count written `+ 1`. Splitting the
event turns every draw-two card in the pool into a claim of 2 against a
journal of 1 and 1, which would have to be answered by teaching the sweep to
add up consecutive entries — a comparison that agrees with itself more easily
than the one that is there now.

So `trigger::repeats(&GameEvent) -> u32` says how many times what an entry
records actually happened: 1 for everything, `count` for `CardsDrawn`. It is
multiplied with `trigger_count` at each of the three collection sites that ask
`matches` — the two are different questions and stay separate names, one being
Panharmonicon asking how often an ability triggers for one happening and the
other being how many happenings there were. `.max(1)` is belt and braces
rather than a live case — `draw_cards` records inside `if !drawn.is_empty()`
— and it is there because a zero would fail *silently in the suppressing
direction*, eating a trigger that matched.

The opening hand is the arrangement that would make this visible and cannot:
seven cards are one `CardsDrawn { count: 7 }`, but `Engine::new` sets
`trigger_scan_seq` to `state.journal.last_seq()` **after** `from_preset`, so
setup's draws are already behind the scan and no trigger is ever collected
for them. A mulligan redraw *is* inside the scan, so a draw-watcher already
on the battlefield would now see seven draws instead of one — reachable only
from a preset with a `starting_battlefield`, which nothing but a test builds:
the gateway names the field nowhere, so a dev ticket cannot ask for one.

The test is `a_two_card_draw_fires_a_draw_watcher_twice`: Wizard Class levels
itself up, draws two, and Sheoldred takes 4 — a count in both directions the
way entry 35's is, since 2 is the old bug and 6 would be firing per card and
per event both. The mutant is `repeats` returning 1 for `CardsDrawn`, and it
fails that test and no other.

One thing this does **not** fix, recorded rather than left to be discovered
again: `Trigger::DrawsExceptFirst` (Orcish Bowmasters) asks whether
`state.per_turn.draws` has passed one, which is a count of *cards this turn*
read at collection time rather than a question about the draw in front of it.
A batch now fires it `count` times, which is right whenever the whole batch is
past the first draw and wrong for the one arrangement where a batch straddles
it — a draw step whose own draw is inside a multi-card event. No card in the
pool draws that way today.

**Closed on 2026-09-29, with a case this missed:** a card drawn in the
opponent's upkeep made the draw step's own card the turn's second, so it fired
although it is the step's first. `draw_cards` now writes the fact down at the
draw: `CardsDrawn::first_in_draw_step`, from `per_turn.drew_in_draw_step`, and
the turn-based draw is made with the step already `Draw` (CR 504.1). `hits`
subtracts that one card from the entry's count, which also settles the
straddling batch. The tests are `an_upkeep_draw_leaves_the_draw_steps_first_card_the_first`
(it fails on the old code: 2 triggers, not 1),
`a_draw_says_whether_it_is_the_first_of_its_players_draw_step` and
`the_draw_step_exception_skips_one_card_of_an_entry_and_no_more`.


### 43. A permanent that arrives is never projected against what is already there — FIXED

Found while writing entry 44's test, which passed against the engine it was
written to fail against — the two faults hide each other, and the one that
does the hiding is this one.

`GameState::refresh_characteristics` is guarded by one integer compare:

```rust
if self.characteristics_generation == self.effects.generation {
    return;
}
```

That generation counts **effects**, and a permanent entering the battlefield
adds none. So the pass took its early exit, and the newcomer kept the cache
`move_object` had just cleared — which reads as the printed card, because
`GameObject::characteristics` falls back to `base`. A Sol Ring cast onto a
board with a Darksteel Forge on it had no indestructible. A creature cast
under an anthem stood there at its printed power. Nothing announced any of
it: the permanent looks right, it is simply the card rather than the card in
this game.

The cache's own doc comment says what was supposed to happen — *"Anything
that writes a counter, or puts a new permanent on the battlefield, calls
this"* — and `invalidate_projections` has seven callers, none of them the
zone change. Counters got it (an amass token dying to its own 0/0 is
recorded in that comment), a copy-on-enter got it, tokens got it. The
ordinary arrival, which is how almost every permanent gets there, did not.

The fix is in `move_object`, where the projected set actually changes:

```rust
if matches!(from_zone, Zone::Battlefield | Zone::Stack)
    || matches!(to.zone(), Zone::Battlefield | Zone::Stack)
{
    self.invalidate_projections();
}
```

Both directions, because a projection may **count the board**:
`Modifier::ModifyPTPerCount` is "+1/+1 for each artifact you control", so a
permanent leaving changes what a permanent that stayed projects to. Only
those two zones, which is exactly the set the refresh pass revisits — a card
drawn changes no projection unless a cross-zone effect is registered, and
that pass walks every zone when one is.

The test is `a_permanent_that_enters_under_a_static_grant_is_projected_
against_it`: the Forge starts on the battlefield, so its static was
registered before the game began and the generation has been still ever
since; the Sol Ring is cast, and the assertion is that it has
indestructible. The mutant is the `if` above disabled, and it fails that
test and no other.

Two things recorded rather than claimed. The **departure** half has no test:
the only projection in the pool that reads the board's contents is the
Construct token's `ModifyPTPerCount`, and reaching one takes an Urza's Saga
through three chapters. And the refresh still cannot see *anything else* a
filter reads — `Filter::Attacking` is the sharp one, because combat
declarations change no effect and no zone — which is the same class of
staleness one level down, and is why the generation compare deserves a
second look when something else turns up wrong here.

### 44. A board-wide debuff kept shrinking creatures that arrived later — FIXED

CR 611.2c: a continuous effect created by the resolution of a spell or
ability that modifies characteristics or changes control affects the set of
objects it found when it began, and that set does not change afterwards. A
static ability is the opposite — an anthem lifts a creature that enters ten
turns later, because the ability keeps applying for as long as its source is
on the battlefield.

The engine made no distinction. `resolve::counters`' `PumpFilter` and
`SetPTFilter` and `resolve`'s `CreateContinuousEffect` all registered
`EffectFilter::Dsl(filter)` — a live question, asked again on every
projection. So Toxic Deluge's "all creatures get -X/-X until end of turn"
went on shrinking the board for the rest of the turn: a creature cast one
priority later entered as a 0/0 and was swept up by the next state-based
check, killed by a spell that had finished resolving before it existed.
Venser's `-1` and Elspeth's flying grant are the same shape one keyword
over.

`resolve::bound_now` is the answer: it reads the filter **once**, at the
moment the effect begins, and registers one effect per object it named — the
shape `Effect::PumpTarget` already used for a spell with two targets, since
an `EffectFilter` names exactly one object. Two things it declines to lock,
and both are the rule rather than caution:

- **A modifier that changes no characteristic.** `effects::locks_its_set` is
  exhaustive over `Modifier` for the reason `layers::could_change_match` is:
  the quiet direction is "keeps matching for ever". Teferi's
  `SorceriesHaveFlash` and Reliquary Tower's `NoMaxHandSize` are about their
  controller's hand and spells, and a set of objects fixed at resolution
  would mean something else entirely; a prevention shield is the same. The
  effect's `Layer` cannot answer this — every variant of `Layer` names a
  characteristic layer, including the ones these modifiers ride in.
- **A filter that reaches past the battlefield.** Enumerating it means
  walking every zone the filter could mean, and narrowing it to the
  battlefield would silently drop the rest. Those stay dynamic, which is
  what they were.

The test is `a_creature_cast_after_a_mass_debuff_is_not_shrunk_by_it`, and
it asserts both halves, because either alone passes under a mistake: the
opponent's Llanowar Elves was on the battlefield when the Deluge resolved
and dies, and the one cast afterwards stands at 1/1. The mutant is
`bound_now` returning the dynamic filter unconditionally.

That mutant **survived** until entry 43 was fixed, which is the useful part
of this pair. The newly cast creature was 1/1 either way — not because the
Deluge spared it, but because nothing had projected it at all; a fresh
`layers::recompute` beside the cached one said 0/0, and that disagreement is
what found 43. A mutant that survives is worth reading twice: the first
reading is "the test is weak", and the second is that something else is
already wrong.

## Eighth pass, 2026-09-11 — from the owner's play report

Six rules bugs reported from one live game, and five faults behind them —
two of the reports are one fault seen twice, which is entry 46. Four are
fixed here; the first was already fixed by entry 43 the same morning and is
written down because the report is the evidence that it was real, and
because a bug reported and silently already-gone is the one that comes
back.

### 45. Maskwood Nexus did not make a creature spell an Ally — FIXED BY 43

Reported as: with Maskwood Nexus and Reflections of Littjara out and Ally
named, casting Jin-Gitaxias did not copy the spell, though General Tazri
behaved correctly.

It is entry 43 wearing a different hat. Maskwood Nexus' grant ("each creature
you control and each creature card you own that isn't on the battlefield is
every creature type") is a static ability, so its effect is dynamic and
reaches a spell that arrives afterwards — but *reaching* it and *projecting*
it are two things, and a spell put on the stack never invalidated the
projection cache. Littjara's trigger then asked a Jin-Gitaxias whose
characteristics had been computed before the Nexus could be consulted, was
told it is a Phyrexian and nothing else, and declined to copy. The explanation that fits the
working half is that Tazri was already on the battlefield when the Nexus
arrived: the arrival of the *Nexus* is itself a zone change, so it
invalidated the cache and everything already down was projected against it.

`the_nexus_makes_a_spell_the_chosen_type_for_littjara` is the regression
test, and it is a test about the report rather than about the fix: it passes
on `87597237` and fails with that commit's `move_object` invalidation
removed. What it holds is the arm, and the reason the arm names the stack at
all: a spell arriving there is a zone change like any other, and it is the
one nobody was thinking about when the arm was written.

### 46. Populate could be declined, and fired with nothing to copy — FIXED

Reported as: Nesting Dovehawk sometimes triggers at the attack phase and then
resolves doing nothing, which started when Elspeth, Storm Slayer joined the
board.

Populate is a **choice** and it is mandatory (CR 701.36: "choose a creature
token you control and create a token that's a copy of that creature token").
The card said `min: 0` — "up to one target" — which is two wrong answers at
once. With a copyable token on the battlefield the trigger could be answered
with the empty list and resolve into nothing; with no token at all the
`offered == 0` branch in `progress.rs` stacked it anyway, so the player
watched a trigger go on the stack and do nothing there too. Elspeth is the
reason it was noticed rather than a party to it: she is what put tokens on
the board, so the trigger started mattering.

The client is the other half of why a player met it. `Interaction::can_confirm`
is true with nothing selected whenever `min` is 0 — that is its own test,
`an_up_to_choice_can_be_confirmed_with_nothing_selected` — so a confirm
pressed on the populate prompt sent the empty list. That is also the whole of
the report's other Dovehawk item, "it does not grow on the token its own
populate made": nothing was created, so nothing entered.

`min: 1` is the closer of the two approximations a target-only DSL allows,
and the card says so: populate is mandatory, so the empty answer must be
refused, and a Dovehawk with nothing to copy is better dropped by the target
path's CR 603.3d than left resolving into nothing. What it still cannot say
is a creature token of your own with shroud, which populate may copy and a
target may not.

Two tests, because each passes under half a mistake:
`the_dovehawks_populate_cannot_be_declined` asserts the question comes back
with `min: 1` and that the empty answer is refused, and
`a_populate_with_nothing_to_copy_never_reaches_the_stack` walks a Dovehawk
with no tokens into combat and asserts the stack stayed empty the whole way.
The mutant is `min: 0`, and it fails both.

### 47. Halimar Excavator milled whoever the engine picked — FIXED

Reported as: the ETB always mills the opponent, but the controller has to
*target* a player and may name themselves.

The card read `target: PlayerRel::Opponent` with no `targets` requirement at
all, so "target player mills X cards" was a sentence with the word target in
it and no target in the game: heads-up it picked the one opponent, at a
multiplayer table it picked whichever the relation resolved first, and the
controller could never mill themselves. `PlayerRel::Chosen` plus
`TargetReq::one(TargetSpec::AnyPlayer)` is the whole fix — the same pair
entry 39 needed — and it carries the three things the report asks for at
once: every player is offered including the caster, hexproof is filtered out
by `eval::target_player_options`, and `min: 1` makes it mandatory, so a
controller with no legal opponent must point it at themselves.

`halimar_excavator_mills_the_player_it_targeted` chooses the caster's own
seat, which is the choice the old code could not express.

### 48. A tutor put the card on top and then shuffled it back in — FIXED

Reported as: Mystical Tutor did not leave the card on top.

`AwaitingOp::SearchLibrary` shuffled after placing. Mystical Tutor prints the
order — "search your library for an instant or sorcery card, reveal it, then
shuffle and put that card on top" — so the shuffle happens while the card is
still out of the library, and doing it afterwards folded the found card back
into a random position. Every tutor-to-top in the pool had it.

The fix is one statement moved above the placement loop. For a find that
leaves the library entirely (Cultivate's battlefield and hand) the order is
unobservable, which is why nothing else changed and why nothing else caught
it. `a_tutor_to_the_top_leaves_its_card_on_top` names the card it searched
for and reads the top of the library back.

### 49. A stationed Spacecraft became a creature with no body — FIXED

Reported as: Inspirit, Flagship Vessel goes to the graveyard when charged,
instead of arriving as a creature.

A Spacecraft prints power and toughness it may not use until it is stationed
to 8 or more, exactly as a Vehicle prints them and may not use them until it
crews (CR 301.7). The face carried neither, so the moment the eighth charge
counter turned it into an artifact creature it was a creature with no power
and no toughness, and the next state-based check put it into the graveyard.

`lints::pt_fault` is the half that matters more than the card. It knew about
Vehicles and had one direction of the test — numbers without a creature type
are allowed on a Vehicle — and no direction at all for the reverse, so a
Spacecraft printing a body and carrying none passed. It now reads a
`printed_body` list of both subtypes and fails a face in that list with no
numbers, which is the shape of the fault rather than the instance of it.
`a_stationed_spacecraft_becomes_the_creature_it_prints` stations the Vessel
to 8 and asserts it is standing there as a 5/5.

## Ninth pass, 2026-09-11 — the loyalty plate, from the same report

### 50. A planeswalker was drawn at the loyalty it was printed with — FIXED

Reported as: the planeswalker loyalty drawing shows only base loyalty.

`Characteristics::loyalty` is the number on the card and it never moves. CR
306.5c says the loyalty of a planeswalker on the battlefield is the number of
loyalty counters on it — which is what CR 306.5b's intrinsic replacement puts
there as it enters, what a loyalty ability spends, what combat damage takes
off (CR 306.8) and what the state-based check reads when it puts one at zero
into a graveyard. Every part of the engine agreed; `view.rs` sent the printed
number instead, so the plate the client draws stood at the starting loyalty
for the whole game — it ticked up, was attacked down, died, and the number
under the gilt rim never changed.

`loyalty_now` is the whole fix and its shape is the interesting half: the
object's **kind** decides. A permanent answers with its counters, and a card
in a hand, a library or a graveyard answers with the printed number, because
there are no counters on it and the printed number is what a graveyard panel
should show. A face that prints no loyalty stays `None` either way — that
field says "this is a planeswalker's plate", and a permanent carrying loyalty
counters without being one is `CounterEntry` business.

`a_planeswalker_is_projected_at_the_loyalty_it_has` asserts three, because
the printed number would answer the same 4 for all of them: a walker that
ticked to 6, one attacked down to 1, and a card in a graveyard at its printed
4. The mutant is the field sending `printed` again.

`VIEW_VERSION` stays at 16. The struct did not change — the same field
carries a better number — and a client built against 16 renders it without
knowing anything happened, which is exactly the case the version is *not*
for.

## Tenth pass, 2026-09-11 — found while proving the hand's click animation

### 51. A tap that spans a HUD rebuild activates nothing — FIXED

`42fc634` fixed the *drawing* of this: a card left holding a press now lifts
itself when no click arrives. What it did not fix was the half underneath —
the tap did not happen at all.

Bevy raises `Pointer<Click>` only when the press and the release land on the
same **entity**, and the hand row is rebuilt on every hover change and on every
arriving view. A finger that is down while any of that happens is released over
a node born after the press, and `input::pointer` — which read
`Pointer<Click>` and nothing else — never heard about it. The player tapped a
card and the card did nothing.

Measured live (`dev-control`, an offline duel holding a `DiscardChoice`;
pointer coordinates logical, screenshots physical at scale 2). Card 1's top
edge: **1785** at rest, **1791** with the finger down (six physical pixels =
three logical = `Touch::SINK`), **1791** with the pointer moved onto card 3 and
back while still held — two rebuilds, the whole frame differing by a mean of
14.4 per channel because the hover preview swapped — and **1785** after the
release. `interaction.selected` was 1 before the press and 1 after it: the
discard selection never moved, so nothing was activated.

The rebuild is not exotic. A view arrives on every engine message, so a tap
that outlives one of those was swallowed; and the same shape reached a press
that drifts from a card's art onto its text, because the art, the text and the
rail are separate pickable children and that is two entities again.

`Touched::let_go` was already exactly "the finger came off the card it was on
and no click was handled" — `touch::settle` read it to lift the card and
nothing read it to send the tap. `Touched::swallowed_tap` is that reading, and
it happens at the **end of `input::pointer`**, after the loop that spends the
frame's clicks: the card goes through `activate_card` and then
`touch::answer`, which is the same pair of calls the click branch makes, so a
swallowed tap arms what a heard one arms and plays what a heard one plays.

*After* the loop and not before it is the whole of the ordering, and the guess
written down here was the wrong half. The flag is raised by **every** release
over the card the finger is on, the ordinary ones included; it is the click
that takes it down again as it answers. Read first, every tap is sent twice —
a land played and played again, a deed armed and then fired. That is
`input::tests::a_tap_the_tree_heard_is_sent_once`, and moving the block above
the loop is what makes it fail, with two `PlayLand`s in the outbox.

Four tests, because the counter-halves are what make the first one mean
anything: a tap across a rebuild plays the land; a press that drifts from a
card's art to its text plays it too (the second half of this entry, and it
needs no rebuild at all — it rides on the same `find_in_lineage` walk a click
does); a tap the tree *did* hear is sent once; a press let go over a
**different** card sends nothing. Each fails on its own mutant — the reading
removed, the reading moved above the loop, `release_over` raising the flag for
any release, and `swallowed_tap` ignoring the flag.

Proved live on the fixed binary, with the fault's own gesture and its
counter-half. The same offline duel, held at a `DiscardChoice` with
`interaction.selected` at **0**: the finger put down on Crib Swap, dragged
onto Mox Opal and back — two hover changes, so the row is rebuilt twice under
it and the release cannot land on the entity the press did — and let go.
`selected` **1**. Then the counter-half, down on the Forest beside it and up
over Command Tower three cards away: `selected` **1** before and **1** after,
because a release over a different card still asks for nothing. Both re-taken
after `100c211` on a binary rebuilt `--features dev-control` — `cargo test`
overwrites that one — where Nesting Dovehawk went 0 → 1 across the same two
rebuilds.

The first attempt at that gesture measured nothing, and it is entry 39's trap
again rather than a coincidence: `POST /pointer {"hold":true}` fell through to
the bare-move branch and answered `{"ok":true,"clicked":false}` — a `200` that
reads like a press that happened, on the one route whose whole purpose is
photographing what lives between a press and a release. The card came up
unselected, which is indistinguishable from the fault still being there.
`devctl::button_deed` makes `hold` and `release` imply the press they are a
stage of now (`100c211`), so that spelling cannot lie again.

`touch::settle` keeps its own lift, and it is a backstop now rather than the
only answer: it is this module's promise that a card never stays sunk, held
for a schedule that draws the hand without running the input path — which is
what `touch`'s own tests are.

## Eleventh pass, 2026-09-11 — found while teaching `/state` to say where things are

### 52. A yes/no question can only be answered with the pointer — WITHDRAWN, not a fault

Kept rather than deleted, because the entry was wrong in the way an entry here
can most easily be wrong: every observation in it was real and the conclusion
drawn from them was not.

What it claimed: that `PromptAction::Yes` and `No` are reachable only from
`input::pointer`, that no action in the keymap fires either, and that the
keyboard therefore does nothing at all while the engine holds a
`Pending::YesNo`. Measured live at the time: `Space`, `Enter`, `N`, `Y` and
`Digit1` sent at a shockland's `PayLifeOrEnterTapped`, with `pending`
unchanged after all five and `last_error` null.

What is actually there: `Action::AnswerYes` and `Action::AnswerNo` exist,
`Keymap::standard` binds them to `Y` and `N`, and `input::answer_the_question`
resolves both through `Interaction::answer_yes_no` — the same function the
pointer's branch calls. The grep that found "exactly one place" was for
`PromptAction::Yes`, which is the *button's* name for the answer and is not
what a key path mentions.

Three of the five keys did nothing because they are supposed to: a `YesNo`
offers no `Interaction::confirm`, so `Space` has nothing to send, `Enter` is
"the card under the cursor, else pass" with neither available, and `Digit1` is
bound to no action in the standard map. The other two never arrived. The
harness spells a letter the way a stored keymap spells it — `KeyY`, not `Y` —
and `POST /key {"name":"Y"}` answers `200` with `{"error":"unknown key: Y"}`,
which is exactly the trap `.claude/skills/dev-control/SKILL.md` already warned
about in writing: *read the answer; a refused request is a 200 with an error
in it.*

What now holds the real claim:

- `input::tests::a_question_is_answered_from_the_keyboard` presses `KeyY`,
  `KeyN`, `KeyK` and `KeyB` at the real `keyboard` system and reads the
  outbox — a generic yes/no, the shockland's `PayLifeOrEnterTapped`, and both
  halves of the mulligan the entry named as "the same branch".
- Live: a fresh offline duel was driven from turn 1 to turn 57 and on, every
  question answered by key alone — mulligan, priority, discard, attackers,
  blockers — with nothing ever left standing.
- `devctl::harness_alias` now accepts `Y` for `KeyY` and `1` for `Digit1`, so
  the spelling that produced this entry cannot produce another one.

The one thing worth keeping from it: `/state.buttons` was built to get past
this question and is useful anyway — a pointer harness needs button positions
whatever the keyboard can do. Its *justification* in `docs/client.md` and in
the skill has been corrected along with this.

## Twelfth pass, 2026-09-11 — found while writing the eleventh pass down

### 53. `host::house_duel` is dead code, and its doc promises it cannot drift — FIXED

`crates/baylee-client/src/host.rs` builds a solo duel against the house AI and
says of it: *"Everything the standalone binary needs for offline play, and the
same thing the lobby's 'play the house' button installs — so the two cannot
drift."* Nothing calls it. The workspace mentions the name exactly twice: the
definition, and a comment in `lobby/systems.rs` that already knows better —
*"reads like the other half of this and is not: nothing calls it, and the
preset it builds is not this one."*

Two comments in one crate, contradicting each other, and the second is right.
Offline play goes through `lobby::offline`: the start button builds and
validates a preset, `Offline::take_started` hands it over, and `dev-control`
splices `deal_the_dev_board` into it there. `house_duel` builds something else
— `demo_duel(acceptance_text(), fresh_seed())`, the fixed Allytifact-against-
Victory duel that offline play *was* before it became a lobby.

It is not merely uncalled, it is not in the program. `nm` on today's
`target/debug/baylee-client` finds **0** symbols for `house_duel` and **0**
for `demo_duel`, against **23** for `deal_the_dev_board` beside it. That is
also how it was found (`97cef26`): `strings` reported a newly added
environment variable missing from a binary that had just been rebuilt, because
the splice had been written into the function that reads like the door and is
not one.

What makes this an entry rather than a `git rm` is the third thing holding it
up: `host::tests::the_demo_duel_that_the_binary_launches_actually_builds`. The
binary launches no such duel. It is a green test whose *name* is the doc's
claim, guarding a path no player reaches — the same shape that kept the combat
path broken for weeks (`Interaction::toggle` wrote to `selected` while
`confirm` read `pairs`) and the shape `cardrail.rs`'s own note about
`badge_at` is written to avoid.

Deleting it is a decision about whether a one-tap house duel comes back: the
standalone binary has no offline front door of its own any more, and if it
should have one, `house_duel` is what it would call. Until that is settled the
doc promises a caller that does not exist and the test name says it does, and
both are cheap to correct without deciding anything.

**Fixed:** `host::house_duel` and `host::demo_duel` are gated behind
`#[cfg(test)] pub(crate)` in `crates/baylee-client/src/host.rs`, their doc
comments describe them accurately as standalone test fixtures while live local
duels go through `lobby::offline`, the test is renamed
`demo_duel_builds_and_deals_a_two_seat_acceptance_preset`, and the stale warning
in `crates/baylee-client/src/lobby/systems.rs` is removed.

## Thirteenth pass, 2026-09-11 — from the owner's play report, the client half

### 54. Printed symbols were drawn as the letters they are written with — FIXED

Reported as: `{T}` and the mana symbols must be real symbols everywhere,
including the ability text on the fallback card view; and "Tap for WUBRG" is
ugly — say "Tap for any color" where it is any, and real pips otherwise.

Two faults in one string, and the second is the one that explains the first.
Every label this client builds is a `String`, and `manaui` could draw a
*cost* (`spawn_cost`, a row of discs from a `ManaCost`) but had nothing that
could draw a **sentence** with symbols in it. So `cost_label` wrote the
literal `{T}` and it reached the screen as three characters; `mana_label`
went the other way and wrote bare letters, which is where "Tap for WUBRG"
came from — five letters standing for five discs, in an interface that draws
discs everywhere else.

`manapip::segments` is the missing half and it lives in the crate with no
GPU: a line in, prose and `Pip`s out, with a brace run the table cannot read
kept **as prose with its braces**, because `{Energy}` on screen says more
than a hole does. `manaui::spawn_rich` is the renderer for it, and it now
draws the ability buttons, the armed row and the fallback card face's rules
text. The tap symbol needed a glyph, which is the part that was not
guesswork: the font's `post` table is version 3.0 and carries no glyph names,
so the candidate codepoints were rasterised out of the shipped `mana.ttf` and
read — `\u{e61a}` is the clockwise arrow, `\u{e61b}` the anticlockwise one,
and `\u{e61c}` the older tilted T.

"Tap for any color" is `mana_choice`, and it is three shapes rather than two:
one colour keeps its symbol and repeats it for a source that makes more than
one, a short choice keeps its symbols and gets a conjunction (`{U} or {B}`),
and all five become the words the card itself prints. Five discs in a row is
not "any colour" — it is arithmetic a player has to do.

Tests on both sides of the split. `a_line_is_split_into_its_prose_and_its_
symbols` and `an_unreadable_brace_run_stays_prose_with_its_braces` hold the
model; `a_mana_choice_is_written_as_symbols_until_it_is_every_colour` holds
all three shapes in both languages; and `spawn_rich` is **run** in an `App`
(`a_rich_line_becomes_prose_and_discs_and_nothing_pickable`), because written
and never called is a shape this client has shipped before — the same test
asserts every child carries `Pickable::IGNORE`, since a label left pickable
sits in front of the button it labels.

61. **"Kaum berühre ich mit der Maus was, drehe ich den Tisch etwas."**
    *Fixed.* Three defects under one report, and only the first of them was
    the one the owner could see.

    **The duel had no scrolling at all.** `Overflow::scroll_y` only *clips*:
    Bevy moves the content when `ScrollPosition` changes and nothing changes
    it on its own, and the lobby was the only screen that had ever written
    one (`lobby::systems`). So the zone browser's card grid carried an
    overflow, a comment about `Pointer<Scroll>`, and no way to reach the
    second row of a library — and the wheel fell through to
    `input::camera_controls`, which zoomed the table. That is the report
    exactly: *"oft möchte ich eigentlich nur irgendwo was scrollen, auf
    einmal verschiebe ich den Zoom"*. `hud::scrolls` is the missing system.

    **The left button orbited, and it is also the button that plays cards.**
    Every click that travelled a pixel turned the table a little. The fix is
    not a dead zone: yaw and tilt are gone as controls outright, which
    entry 37 above put in and this takes back out. That is not a reversal of
    37's finding — tilt really did not exist and `CAMERA_LEAN` really was
    nailed into the transform — but of where it put the control. A lean is a
    measured trade between a card reading as an object and the far seat's
    cards shrinking, a few degrees wide either way; a yaw only makes "which
    side am I sitting on" ambiguous, now that every seat's bar is drawn
    upright on its own mat. Neither is something a hand aims, and both were
    on the one button that must never mean two things.

    **And the half nobody could see.** `table::frame_table` followed its own
    framing only while the rig still *equalled* the shot it had computed, so
    a single stray pixel of left-drag switched the automatic framing off for
    the rest of the session: the table never re-framed on a resize, on a
    seat joining, on anything. The rig's equality was standing in for a fact
    nobody had written down, and `Duel::camera_held` is that fact said out
    loud — set by every camera gesture, cleared by `navigate_home`, by a
    change in seat count and by a rig that is still `default()`.

    Which gesture belongs to a panel is decided by the **node under the
    pointer** and never by a rectangle. It was a rectangle — the bottom of
    the window, the hand bar's height plus twenty — so every other panel was
    the camera's by construction and a moved hand bar would have been wrong
    in silence. A wheel that lands on anything with a `ComputedNode` is the
    interface's, scrolling or not, and a list at its end **swallows** it
    rather than chaining: "this list has no more rows" must not become "the
    table is now zoomed". `camera_controls` and `hud::scrolls` read that off
    the same `Pointer<Scroll>` stream rather than through a flag one sets and
    the other clears, so neither has to run first.

## Fourteenth pass, 2026-09-16 — found while implementing the card pool

Both of these are **open**, and both are queued behind the current card batch
and its tests at the owner's word. They are written down here rather than
carried in a head because the first is the largest single reason the pool
gives for a card being only partly there, and the second is wrong in a way
nothing on screen would ever say.

### 55. A cost that asks which permanent to sacrifice is payable by nobody — CONFIRMED

`CostPart::Sacrifice(&Filter)` and `CostPart::Discard(&Filter)` can be written
by a card, and there is no path in the engine that pays either of them.

Three readers, all agreeing, none of them the one that should have:

- `abilities::choice_cost_unpayable` (`crates/baylee-engine/src/engine/abilities.rs:32`)
  matches exactly those two, and `can_afford` refuses the whole cost on it
  (`:551`). So an activated ability carrying one is never offered.
- The casting wizard's alternative-cost payment names both in its
  *already skipped* arm (`crates/baylee-engine/src/engine/cast_wizard.rs:912`),
  and so does the mandatory-additional-cost payment (`:959`) — which, as its
  own comment says, has no `can_afford` in front of it at all and would cast
  straight past them.
- `paid_as_an_alternative_cost` (`:110`) and
  `paid_as_a_mandatory_additional_cost` (`:127`) list what those two arms *do*
  pay: life and an exile from hand. Neither list has ever held a choice cost.

`choice_cost_unpayable`'s doc says what it is waiting for — *"the day an
activation can ask a player which card to discard, this answers `false` and
every reader relaxes at once"* — so the refusal is honest. What it costs is
counted: **five** cards in the pool carry such a cost, and the five
`Coverage::Partial` reasons they give are the largest single group among the
29 the pool has — four say *"a sacrifice cost cannot be chosen during an
activation"* (Ashnod's Altar, Viscera Seer, Recurring Nightmare, Krark-Clan
Ironworks) and one says it of a discard (Survival of the Fittest). The second
group is two.

What makes this an entry rather than a missing subsystem is that the
machinery is already in the tree, and on the wrong side of a wall. **Convoke
already asks a question while a cost is being paid**: `WizardStage::Convoke`
(`cast_wizard.rs:706`, `:721`) raises a bounded selection over permanents
through the ordinary pending taxonomy, labelled `TargetPrompt::Convoke` (`:741`)
so it does not read as targeting (CR 702.51). An activation has no wizard, and
that is the whole of the difference. This is the shape `Effect::PumpTarget`
had — `PumpFilter`, `EffectFilter::ObjectIs` and the layer machinery were all
present and the DSL simply could not *say* the thing — so the work to look for
first is the staged activation, not a new cost system.

### 56. Aminatou's rotation turns a table of four into a table of two — CONFIRMED

`Effect::ControlRotation` (`crates/baylee-engine/src/resolve/mod.rs:1515`)
moves every nonland permanent to `PlayerId::new(1 - obj.controller.get())`.
That is a swap between seats 0 and 1, and it is the right answer at exactly
one table size. At three seats it hands seat 2's board to seat 1 — `1 - 2`
underflows the seat index — and at four it leaves two players untouched while
two trade. The comment above it says so (*"heads-up"*), which makes it a known
narrowing rather than a mistake; what makes it a fault is that nothing says so
anywhere a player or a build could see it.

The printed line is a direction, not a swap: *"Choose left or right. Each
player gains control of all nonland permanents other than Aminatou controlled
by the next player in the chosen direction."* One direction is chosen once and
applies to every seat, which is why asking the controller *which of your two
neighbours* answers the whole question — pick your left neighbour and every
player gains from their own left neighbour. At two seats both neighbours are
the same player and the question has one answer, which is what makes today's
code right there and is also the reason a duel need not be asked.

And the card claims more than it does.
`crates/cards/sets/2018/src/c18/aminatou_the_fateshifter.rs`
carries `coverage = Coverage::Implemented` under its own header comment
reading `// PARTIAL — +1 and −1 implemented; −6 needs directional multiplayer
control rotation`. The two contradict each other and the header is the one
telling the truth, so the deckbuilder offers the card as rules-complete.

The cost of the honest shape is measured rather than guessed:
`Pending::ChoosePlayer` carries no prompt field, so the question would arrive
at a client as a bare *"choose a player"*. Giving it one — the same move
`TargetPrompt` already is for `ChooseTargets`, and for the same stated reason —
touches 45 mentions across 19 files, the client and the house AI among them,
so it is a full-gate change and not a rules-gate one.

### 57. Every basic land in the pool offers its mana twice — CONFIRMED, harmless to the plan and visible to the player

CR 305.6 gives a land with a basic land subtype the intrinsic ability
`{T}: Add {G}` and prints nothing on the card. Ten of the pool's twelve basic
land cards spell that ability out anyway as `abilities = &[mana_ability!(…)]`
— the five basics and their five snow counterparts; Wastes and Snow-Covered
Wastes have no basic land subtype and are correct as they stand. The
convention is not confined to basics: Taiga does the same, and so does every
dual, which is why this is a pool-wide reading rather than ten files.

The consequence is in the offer. `abilities.rs` pushes the land into
`legal.mana_abilities` because `casting::can_activate_mana` answers for the
subtype, and the same land's printed ability into `legal.abilities` as
`(land, 0)` — two entries for one permanent, both making one green mana.
`manasources::offers` faithfully turns that into two `Offer`s, one
`Tap::Intrinsic` and one `Tap::Ability(0)`.

**The mana planner does not double-count**, and that was the open question.
`manaplan::pours` is a colour-wise union over a permanent's offers rather than
a list of its abilities — *"a permanent taps once"* — and its tie-break
prefers the intrinsic shortcut, so a Forest comes to exactly one green pip.
The arithmetic is right.

What is not right is the sheet the player reads. `abilities::pour_out` keeps
every offer the header did **not** stand for as a written row, deliberately
and for a good reason: a second way to tap the same permanent is not
interchangeable with the first. Here the two are interchangeable, so a Forest
draws one green pip **and** a written `{T}: Add {G}` beneath it — a question
with two answers that do the same thing. That reasoning is what makes this a
fault in the *cards* rather than in `pour_out`: the row is correct about what
the engine offered, and the engine was offering a duplicate.

Two shapes close it, and they are not equivalent. Deleting the printed
`mana_ability!` from the ten cards is the smaller change and leaves the pool
inconsistent with every dual beside them. Teaching `can_activate_mana` to
withhold the CR 305.6 shortcut where the card prints the same ability itself
is one place instead of ten and reaches the duals too, and it is the one that
needs a test per branch, because the shortcut is what the client's
`Tap::Intrinsic` is built on and a land that lost it would stop pouring
without anything failing.

Not yet measured: whether the house AI's mana counting has the same union, or
counts `mana_abilities` and `abilities` separately.

## Fifteenth pass, 2026-09-18 — from the owner's ability-sheet report

### 58. The ability sheet cannot open for a Class or a Leveler, and no counter but ±1/±1 is drawn anywhere — FIXED (c0a2eb4101, 132b17e2b7)

The Class level and every counter kind are named on the table and in the
card's label (`hud/chosen_type.rs`, with its tests); a Class levels up from
its own designation. The single option still activates on the click that
found it, which is meant.

Reported: *"Denk daran den Dialog auch für Classes und Levels zu erweitern."*

There is no dialog to extend, and that is structural rather than an omission.
`hud::sheet::sync_ability_sheet` opens on
`.filter(|(_, options)| options.len() > 1)` — one option activates on the
click that found it, which is the rule that keeps a fetchland at two taps
instead of three. A Class prints one level-up per level and each carries
`Condition::CountersOnSelfExactly(CounterKind::Level, n)`, so **exactly one
of them is ever legal**; a Leveler prints one `Level up {cost}` and nothing
else. Neither can ever reach two options, so the sheet is unreachable for
every Class and every Leveler there is — not merely for the ones in this
pool.

Measured at a live table, `BAYLEE_DEV_SEAT_BOARD="0:Wizard Class;0:Island;
0:Island;0:Island"`: three Islands tapped, the level-up armed and fired, and
the view then carries `counters: [{"kind":"Level","count":1}]`. A screenshot
of the card at that moment carries **no level mark of any kind** — only the
Scryfall printing, which draws all three level bands the same because a
static picture cannot say which one is live. No before/after diff is claimed
here and none was taken; the two shots on hand differ in hover and arming,
so they are not a comparable pair. The claim rests on the code, which is the
stronger half: `counter_swing` `continue`s past every kind that is not
`Plus`/`Minus`, and nothing else in the client reads `counters` at all.

**The second half is bigger than the first.** Nothing in the client reads
`PublicObject::counters` except `cardplate::counter_swing` and `cue`, and
both of them fold `Plus`/`Minus` and `continue` past everything else. So
`Charge`, `Time`, `Level`, `Lifelink`, `Loyalty`-on-a-non-planeswalker and
`Custom` are drawn nowhere and named nowhere. Two places say otherwise in
writing — `cardplate::counter_swing`'s doc comment and
`crates/baylee-client/CLAUDE.md` — both claiming *"they are still named in
full by the card's badge tooltip"*. There is no such tooltip:
`cardrail`'s own header says the hover tooltip it was written for is
*"nothing calls it yet"*. The chips were traded away for the swing, which
was right, and the half of the trade that was supposed to pay for them was
never built. Both sentences are corrected in the commit that adds this
entry; the fault they were hiding is this one.

The population is what makes the routes hard to choose between. This pool has
two Classes (`wizard_class` implemented, `druid_class` a stub), one Leveler
(`hexdrinker`, a stub, so the deckbuilder does not offer it), and **21**
`CounterKind::Charge` sites across twelve cards — so the counter half is
seven times the level half and rising, while the level half is the one the
owner asked about.

Three routes, none of them free:

- **The sheet opens for a lone arm-then-act option.** Closest to the words of
  the report and the only one that puts a level *in the dialog*. It costs a
  third click on every fetchland and every single-ability permanent, which
  reverses a rule the client was built on.
- **The level goes on the card.** The plate is the natural home and its two
  kind bits are full (`NONE`/`FIGHT`/`LOYALTY`/`LORE`), and a Leveler is a
  creature whose plate is already its power and toughness — so this is a
  third kind bit plus a packed number, or a new row on `cardcrest`, whose
  rows are deliberately fixed and whose glyph set is deliberately closed.
- **The level goes under the hover preview**, beside `hud::slip`, which today
  fires only for a stack entry. Cheapest by far, keeps the promise the two
  corrected sentences made, and is the only one of the three that scales to
  charge counters without a second design.

The Mana font supplies what the owner remembered: `E9C7`/`E9C8` are the
Leveler frame's `LEVEL` band, and `E9F9`–`EA01` are numbered banners 1–9,
which is the same mark a saga chapter wants. All of them are §2a tier three —
read against the Fan Content Policy's table on 18.09.2026, fifteen images,
none of these among them — so they are usable, behind a fourth glyph door
with that date on it. A **fifth** door is not needed for the level and the
chapter separately: they are one mark asked twice.

The review of PR #439 corrected the underlying distinction. A permanent has
its own Class level designation, defaulting to one (CR 717.2b, 717.2d).
A creature with Level Up uses level counters. The public view carries the
designation separately, so a permanent can display both values.

### 59. A blinked creature came back still pumped — FIXED

Found while scoping the "doesn't untap during your next untap step" work
(#72) and not part of it: the honest-stub rule asks whether a claimed
reference key has a *rule* behind it, and asking that about
`ExileOnMoved$ Battlefield` walked into a live bug two `Coverage::Implemented`
cards could reach on their own.

Ondu Cleric (1/3), Giant Growth, Ephemerate, played through `Duel`:

```
base=Some(1)  pumped=Some(4)  after_blink=Some(4)
```

CR 400.7 makes what returns a new object, so the pump is not on it. The
engine kept applying it.

**One site, and the model was already written down.** `object.rs`'s module
header says an `ObjectId` is stable for a whole game, that `move_object`
bumps `version` instead, and that *"effects and targets that must track
identity record `(ObjectId, version)`"*. Five sites already did —
`resolve/mod.rs:385` and `:543` for CR 608.2h last-known information,
`progress.rs:2515`, `:2634` and `:3019`. `EffectFilter::ObjectIs` held an id
alone and was the one identity-tracking site that never adopted the model its
own module header promises.

**The obvious rule would not have closed it**, which is the part worth
keeping. The natural fix is to drop the effect when its object leaves the
battlefield, and there is already a sweep that looks like that
(`progress.rs:1331`, `:3488`). It closes nothing here: the sweep computes
`gone` from the zones **as they stand** when `sync_static_effects` runs, and
`Effect::Blink` exiles and returns inside one `exec_immediate`, so by the
time anything syncs the object is back on the battlefield and was never in
`gone`. A poll cannot see an event that began and ended between two of its
samples. A version compare is evaluated at *read* time and does not need the
departure to have been observed at all — it survives the counter-example that
kills the sweep, which is a better reason to choose it than that it works.

`version` is written at exactly one site in the workspace — `state.rs:1360`,
inside `move_object` — so the compare cannot fire for any reason but a zone
change. That is asserted rather than trusted: the fix's second test pumps a
creature that stays put and asks after every step of the turn, because a
compare that fired on anything else would quietly cancel every created effect
in the pool and would be far worse than the bug it closes.

Two neighbours came along, both of them copies of the predicate rather than
new code. `combat::prevent_from` and `prevent_to` each carried their own id
compare — the last two of the copies `effects::applies_to` was written to
replace — and now ask `EffectFilter::names`.

**What this does not close**, because it is the same defect one layer over:
`GameObject::targets` holds a bare `ObjectId` too, so a creature blinked in
response to a spell that targets it is still a legal target when CR 608.2b's
re-check (#116) asks. The header names that half as well — "effects **and
targets**" — and it wants its own pass: the target list is read at 73 sites
in the engine and converted once in `baylee-gamehost`'s view, where the
effect filter was nine sites and two readers.

### 60. Restoration Angel handed a stolen creature back to its owner — FIXED

Reported from play: Restoration Angel ("…then return that card to the
battlefield under your control") on a creature the owner controlled and an
opponent owned. The creature came back under the opponent's control.

`Effect::Blink` had no field for who gets the card, and its resolver set every
returned card's controller to its owner, citing CR 610.3c. That rule is about a
card returned by a second one-shot effect after an "until" event, and an
immediate blink is not one. What returns is a new object (CR 400.7), so the
steal no longer reaches it, and it enters under the player the sentence names
(CR 110.2a). The first half of the fault is in `docs/llm-learnings.md`: an
earlier pass recorded "blink family returns under OWNER's control" as a rules
fix.

**Fixed as the DSL, not as a rule.** `Blink { target, owner_control }` takes
the field `GraveyardToBattlefield` already had, spelled with two verbs:
`blink_to_owner` for Ephemerate, Soulherder and Emiel, and `blink_to_you` for
Restoration Angel, Aminatou's −1 and Sword of Hearth and Home. The last two
were right only because their targets must be owned by you. Only control
changes: the Elves Restoration Angel keeps still belong to seat 1, die into
seat 1's graveyard, are not "a permanent you own" to Aminatou, and leave the
game with seat 1 (CR 108.3, 400.3, 800.4a). A blink "under your control" for a
player who has left leaves the card in exile (CR 800.4b), as reanimation does.
The tests are `resolve::zones::arrival_control_tests` and the card tests for
Restoration Angel and Ephemerate. The rule tests and the Angel's failed on the
old resolver.

**Three arrivals wrote no controller at all**, and the blink made that
reachable. A card that is put onto the battlefield without `set_controller`
keeps the default it last had there, and `blink_to_you` now leaves that
default with a player who is not the owner. The three are fixed where the card
arrives, and each has a test that failed first:

- `ReturnLinkedToBattlefield` (Endless Sands, Safe Haven: "under its owner's
  control") now uses the owner. Before, a kept creature exiled by Endless
  Sands came back to the player who had kept it.
- The monarch release in `GameState::set_monarch` (Palace Jailer, CR 610.3c)
  now uses the owner.
- `put_found` (Coiling Oracle: "put it onto the battlefield") now uses the
  revealing player (CR 110.2a).

**The sweep.** These are every effect that puts an object onto the
battlefield, checked against the printed text of the pool cards that use
them:

| Effect | Engine's controller | Verdict |
|---|---|---|
| `Blink` | the field | fixed (above) |
| `GraveyardToBattlefield` (`reanimate`, `return_to_owner_with`) | the field | matches: every reanimation spell ("your" or silent), Kenrith's and Enduring Vitality's "owner's", undying and persist |
| `AllGraveyardCreaturesToBattlefield` | you | matches (The True Scriptures III) |
| `ExileAndReturnAtEndStep` (delayed return) | owner | matches Eerie Interlude and Twining Twins. Venser +2 and Charming Prince print "your", and are right only because the target must be owned by you |
| `ReturnLinkedToBattlefield`, monarch release | owner | fixed (above) |
| `ExileSelfReturnAsFace` | owner | fixed in 62 |
| `SearchLibrary*` to battlefield, `PutFromHandOntoBattlefield` | the receiver / you | matches, Bribery included |
| `RevealTopAndSort` (`put_found`) | the revealer | fixed (above) |
| token creation and token copies | you, or the target's controller / the linked card's owner where printed | matches |
| earthbend (CR 701.66a "under your control") | nothing to judge | no engine path yet: Badgermole Cub and Ba Sing Se leave the return NOT SUPPORTED |

No reader emits any of these from a card script with a control parameter.
`scriptgen` has no Graveyard→Battlefield or exile-and-return pair and refuses
`GainControl$`, so no machine-owned card needed a reader fix.

**Commander (CR 903.9): nothing to fix.** CR 903.9b replaces a move to a hand
or a library, and exile is neither. CR 903.9a is a state-based action, and a
blink exiles and returns inside one resolution, so no check sees the
commander in exile (`commander_tests::a_blinked_commander_returns_…` pins it).

**Found and not fixed:**

- `ExileSelfReturnAsFace` always returns under the owner. That is right for
  Sheoldred's `{4}{B}` and the three Ojer dies triggers ("its owner's"). It is
  wrong on a stolen permanent for Golden Guardian, Conqueror's Galleon,
  Journey to Eternity's self-return, Fable of the Mirror-Breaker III and
  Welcome to … III ("under your control"), for The True Scriptures III's
  silent "return it to the battlefield" (CR 110.2a), and for the "transform
  this" cards it stands in for, since a transform keeps its controller. Golden
  Guardian stolen with Song-Mad Treachery shows it. The fix is the same field,
  but it touches 26 hand-owned cards, and `c42/cards-library` is rewriting
  Fable, so it waits for its own branch. Fixed in 62, which also corrects the
  Golden Guardian and Conqueror's Galleon part.
- Werefox Bodyguard (`Implemented`) never returns what it exiles "until this
  creature leaves the battlefield": nothing returns a linked card when its
  host leaves. Fixed in 61.
- `set_monarch` releases every linked exile, not only Palace Jailer's. That
  includes Skyclave Apparition's permanent one, and it tests "not the host's
  controller" rather than "an opponent". Fixed in 61.
- Crib Swap's `CreateTokenForTargetController` reads `controller` off the
  exiled card. The stale value is the right last-known controller until a
  cross-zone effect re-projects exile. Fixed in 61, with its sibling
  `PlayerRel::ControllerOfTarget`.

### 61. An exile "until" something happens never ended, or ended for the wrong card — FIXED

Three faults from entry 60's sweep, and one cause behind the first two:
`Effect::ExileLinked` said nothing about how long the card stays exiled.

**Werefox Bodyguard kept its prisoner for good.** "Exile up to one other
target non-Fox creature until this creature leaves the battlefield" was
written as a plain linked exile, and nothing returns a linked card when its
host leaves. The card was green and wrong: the card tests only looked at the
exile.

**`set_monarch` ended every linked exile.** Palace Jailer's "until an
opponent becomes the monarch" was read at the crown, but without a way to
tell the Jailer's exile from any other, it released every card linked to a
host whose controller was not the new monarch. Skyclave Apparition's
permanent exile walked out with the Jailer's. It also asked "not the host's
controller" instead of "an opponent of the player who exiled": a stolen
Jailer kept its prisoner when the thief was crowned, and a Jailer that had
left the arena never released anything.

The fix is one field and one way back. `ExileLinked { target, until:
Option<ExileUntil> }`, spelled `Effect::exile_linked` and
`Effect::exile_until` (`docs/card-dsl.md`). The rider records the end as
`LinkUntil` (two bytes, so `GameObject` stays in its footprint budget): the
host leaving, or an opponent of the exiling ability's controller becoming the
monarch. Every return goes through `GameState::return_linked`, under the
card's owner's control (CR 610.3c): `ReturnLinkedToBattlefield`,
`set_monarch`, and the host leaving. The return is the second one-shot effect
of CR 610.3, not a trigger, so it is done at the event:
`GameState::move_object` returns what a departing permanent held before it
returns, and `sba::eliminate_player` does the same for a host that leaves the
game without a move (CR 800.4a). At resolution an exile "until the source
leaves" does nothing when the source has already left, including when it
left while the ability waited and came back as a new object (CR 610.3a,
610.3b). The stack object records that departure in `source_power_lki`.

**"Its controller" read a card in exile.** Crib Swap ("Exile target
creature. Its controller creates …") and every card whose second sentence is
`PlayerRel::ControllerOfTarget` (Swords to Plowshares, Path to Exile,
Solitude, Assassin's Trophy and more) read `controller` off the target after
the first sentence had moved it. Nothing controls a card in exile. The field
held whatever the last refresh left, and a refresh that reaches every zone
(any effect whose filter names another zone, such as Past in Flames) settles
it to the card's default. After a steal, that default is the player it was
stolen from. Both now read `GameState::last_known_controller`, the
controller the object had as it last existed on the battlefield (CR 608.2h),
which `PlayerRel::ControllerOfEvent` already read inline.

**The link outlived the exile.** A card keeps its riders through every
move, and the link was one of them. A card cast out of Safe Haven's exile
and later exiled by Swords to Plowshares was still "exiled with" Safe Haven,
and came back when Safe Haven was sacrificed. A card that leaves exile is a
new object with no relation to the exile it left (CR 400.7).
`GameState::move_object` now drops `Rider::Linked` as a card leaves exile
(not on a move from exile to exile).

**The crown stayed with a player who had left.** Nothing implemented
CR 726.4, so the monarch kept the designation after leaving the game. No
creature could take it with combat damage (CR 726.2) from a player who was no
longer there, and Palace Jailer's prisoner stayed exiled until some other
card made an opponent the monarch.
`sba::eliminate_player` now passes the crown as the monarch leaves
(`GameState::monarch_leaves`): to the active player, or, when the leaver is
the active player, to the next player in turn order still in the game, and
to nobody when nobody is left. It goes through `set_monarch`, so the
Jailer's exile ends if the heir is an opponent of the player who exiled.

Not done (both fixed in 63): CR 610.3b for Palace Jailer. If an opponent becomes the monarch
between the trigger and its resolution, the creature is still exiled. Nothing
records that the crown moved in between. And players who lose in the same
state-based check leave one after the other (`sba::run` walks the seats), so
the crown can pass through a player who is about to leave on its way to the
heir. At a table with teams, a Jailer's exile can end on that passage when it
would not have at the heir.

**Everything else a card was in exile outlived the exile too.** The link was
one of eight riders that say what a card is in exile, and none of them was
dropped as the card left. Their readers ask "in exile, with this rider", which
a card exiled again by something else passes. Twining Twins cast as Swift
Spiral, cast from exile, and later exiled by Swords to Plowshares was castable
from exile every turn after (CR 716.3d gives the permission "for as long as
that card remains exiled"). A suspended card that was cast, resolved, and was
exiled from the graveyard by Bojuka Bog kept its suspend mark and no time
counter, and the upkeep countdown cast it for free again. Before widening the
rule, every reader was checked: none of `Suspend`, `Rebound`, `Foretold`,
`Plotted`, `Adventure`, `PlayableFromExileFor` or `ExiledWith` is read
anywhere but in exile (`Rebound`, `Foretold` and `Plotted` are read nowhere
at all; the rebound re-cast is a delayed trigger keyed on the card's version).
`Rider::ends_as_it_leaves_exile` names all eight, with the five that are about
the stack or the battlefield on the other side, and `move_object` drops the
eight as the card leaves exile.

Tests, each failing on the old behaviour: `card_tests::creatures::`
`werefox_bodyguard_holds_a_creature_until_it_leaves_the_battlefield`,
`werefox_bodyguard_gone_before_its_trigger_resolves_exiles_nothing` and
`palace_jailer_frees_its_prisoner_when_an_opponent_is_crowned_and_skyclave_keeps_its_own`.
Seven rule tests in `resolve::zones::arrival_control_tests`: the host dies,
is blinked or leaves the game; the host has left, or was blinked, before the
exile; only the monarch's exile ends; a stolen Jailer still waits. Two more:
`resolve::tokens::tests::its_controller_is_the_one_the_creature_had_on_the_battlefield`
and `resolve::controller_of_target_tests::its_controller_is_the_one_it_had_on_the_battlefield`.
The follow-ups, each failing on the old behaviour:
`card_tests::lands::a_card_cast_out_of_safe_havens_exile_and_exiled_again_stays_exiled`,
`resolve::zones::arrival_control_tests::a_card_that_left_exile_is_no_longer_exiled_with_its_old_host`
and `a_card_that_left_exile_does_not_come_back_as_its_old_host_leaves`;
`card_tests::creatures::a_monarch_who_leaves_crowns_the_active_player_and_frees_the_jailers_prisoner`
(three seats) and `sba::tests::the_crown_passes_as_the_monarch_leaves_the_game`
(four seats). For the other riders:
`cast_face_tests::a_card_cast_off_its_adventure_and_exiled_again_is_not_castable_from_exile`,
`card_tests::sorceries::a_suspended_card_that_resolved_and_was_exiled_again_is_not_cast_again`
and `resolve::zones::arrival_control_tests::what_a_card_was_in_exile_ends_as_it_leaves_exile`.
`cast_face_tests::the_adventure_is_not_offered_again_from_the_exile_it_was_cast_into`
held the stale rider as its premise and now holds that it is gone.

### 62. A permanent that exiled itself and came back went home to its owner — FIXED

Found in entry 60's sweep. `Effect::ExileSelfReturnAsFace { face }` set the
controller of every card it returned to the card's owner. Sheoldred's
`{4}{B}` and the Ojers' dies triggers print "under its owner's control" and
were right. Fable of the Mirror-Breaker III, Welcome to … III and Journey to
Eternity print "under your control", so a stolen Fable went home at
chapter III. The True Scriptures III prints "return it to the battlefield
(front face up)" and names nobody: the card enters under the player the
effect instructs (CR 110.2a), the chapter ability's controller (CR 603.3a).

**Fixed as the DSL, the way entry 60 fixed the blink.** The effect takes
`owner_control`, the field `Blink` and `GraveyardToBattlefield` have. The
resolver writes the controller as the card's default before it arrives, since
the card that comes back is a new object (CR 400.7), and it returns nothing
under a player who has left the game (CR 800.4b). Only control is chosen: the
owner never changes (CR 108.3).

Each of the 15 uses on 13 cards was set from its own printed sentence:

| Card | Sentence | `owner_control` |
|---|---|---|
| Sheoldred `{4}{B}`, Ojer Axonil and Ojer Pakpatiq dies | "… under its owner's control" | `true` |
| Fable of the Mirror-Breaker III, Welcome to … III, Journey to Eternity | "… under your control" | `false` |
| The True Scriptures III | names nobody (CR 110.2a, 603.3a) | `false` |
| Dowsing Dagger, Thaumatic Compass, Twists and Turns, Growing Rites of Itlimoc, Storm the Vault, Vance's Blasting Cannons (triggers); Temple of Cyclical Time, Temple of Cultivation (activations) | "transform this …" | `false` |

The last row is the stand-in for a transform (#206). A transform keeps the
permanent and its controller (CR 712.15), and the ability's controller is that
controller when the ability triggered (CR 603.3a) or the activator
(CR 602.2a). So `false` names the right player at the moment of return, where
`true` would hand a stolen permanent back at once. It is still not a
transform. The control effect over the old object ends with it, so a
permanent stolen "until end of turn" stays with the thief after that turn,
where a transformed one would go back. `Effect::TransformSource` now turns a
permanent over in place, so these eight can become real transforms. That is
a separate change, since it also keeps counters, attachments and every other
effect on the permanent.

**The eight became transforms on 2026-09-30.** Each is `Effect::TransformSource`
now, and three rules came with it. An ability of the permanent that tries to
transform it after it has transformed since the ability was put on the stack
is ignored (CR 701.27g): the ability carries the face it was printed on, and
Twists and Turns triggered twice by two lands at once turned over and back
without it (`twists_and_turns_triggered_twice_at_once_transforms_once`). The
face that turns away takes its statics and replacement effects with it
(`GameState::transform`, CR 604.2): Dowsing Dagger's "equipped creature gets
+2/+1" went on applying from Lost Vale. And a permanent that is no Aura,
Equipment or Fortification becomes unattached (CR 704.5p), which Lost Vale
needs. A Temple stolen until end of turn and turned into its god goes home
when the turn ends
(`card_tests::creatures::a_temple_stolen_until_end_of_turn_goes_home_as_the_god_it_became`).
Each card's test now compares the object's version before and after
(`card_tests::identity`), since an exile and a return keeps the arena handle
and only the version says it is a new object (CR 400.7).

Entry 60 says Golden Guardian stolen with Song-Mad Treachery shows the fault.
It could not have. Neither Golden Guardian nor Conqueror's Galleon
constructs this effect: both are `Partial`, with the return NOT SUPPORTED.
When they are built, both print "under your control". No card reader
(`scriptgen`, `landgen`, `lines.rs`, `manaread`) emits the effect, so no
machine-owned card changed.

The tests:

- `resolve::zones::arrival_control_tests` has three rule tests. A stolen
  permanent that returns itself under your control stays with the thief,
  one that returns under its owner's control goes home, and a return under
  your control for a player who has left stays in exile.
- `card_tests::enchantments::a_stolen_fable_returns_under_the_thiefs_control`
  checks the trigger path (CR 603.3a).
- `card_tests::creatures::a_stolen_temple_of_cyclical_time_turns_back_into_the_god_under_the_thief`
  checked the activation path (CR 602.2a). Since the Temple transforms, it
  checks that the steal goes on holding the god (CR 712.15).
- The first rule test and both card tests failed on the old resolver.
- `lints::every_self_return_comes_back_under_the_control_its_sentence_prints`
  holds each use's field to its printed sentence, with its count pinned
  (15 then, 7 once the stand-ins were transforms). A printed ability with no
  known sentence fails it, and so does one whose sentence prints no return.

The other cards' own tests play them on a board where owner and controller
are one seat, so a controller assertion there would pass on the old code.
The lint is what checks their field.

### 63. The crown moved without a word, and passed through players on their way out — FIXED

Owner, 08.10.2026: "the monarch mechanic does not work properly", at
multiplayer tables. The rules side was checked against CR 726 at a table of
four (`engine::monarch_table_tests`): only the monarch draws, once, at their
own end step; combat damage to the monarch takes the crown and damage to
anybody else does not; two creatures trigger twice; first strike takes it in
the first step and the second step finds no monarch to hit; a monarch who
leaves crowns the active player, or the next player still in the game. All
of that held. What did not:

- **Nobody was told.** `GameState::set_monarch` changed a field and journaled
  nothing, so the game log had no line for it and the client drew nothing
  (`PlayerView::monarch` was in every view, and no client code read it).
  A card drawn at an end step, and a creature coming back from exile, were
  all a table saw. `GameEvent::BecameMonarch` is journaled when the crown
  moves, and only then; the log tells every seat `LogEvent::BecameMonarch`
  (view version 55), in English and German.
- **CR 610.3b for Palace Jailer** (the "not done" of 61). An opponent crowned
  while the exile trigger waited on the stack: the creature was exiled anyway,
  until some later crowning. The exile now reads the journal: an opponent's
  `BecameMonarch` after the ability's `AbilityTriggered` means the card does
  not move.
- **Players who lose together left one at a time** (the other "not done" of
  61). `sba::run` eliminated each loser before checking the next, so the
  crown passed to a loser still waiting to be eliminated and on from them:
  two crownings, one of a player on their way out. Every loss is now found
  first, and `monarch_leaves` skips everybody leaving in the same check.
- **The house AI never attacked for the crown.** `HeuristicAgent::pick_defender`
  read life and boards, never `view.monarch`, so at a table of house seats the
  crown never moved. It now goes for the monarch under every profile.
- The doc comment on `GameState::monarch` cited the wrong rule (718).

Tests, each red with its fix injected away:
`card_tests::creatures::mv_4::palace_jailer::palace_jailer_exiles_nothing_once_an_opponent_was_crowned_in_response`,
`sba::tests::players_who_lose_together_pass_the_crown_over_each_other`,
`baylee-ai attacks_tests::every_politics_goes_for_the_monarch`. The log line
(`gamehost view::tests::log::every_seat_sees_the_monarch_and_is_told_when_the_crown_moves`,
`engine::monarch_table_tests::becoming_the_monarch_is_journaled_once_per_change`)
did not compile before the event existed. Also
`palace_jailer_keeps_its_prisoner_when_a_teammate_is_crowned` (green before:
it pins the "opponent" reading at a table of teams).

Not done: a client indicator (a crown) for `PlayerView::monarch` belongs to
the client lane (#14, #205). The pool has two monarch cards, Palace Jailer and
Throne of the High City; the DSL has no "if you're the monarch" condition and
no "whenever you become the monarch" trigger, because no pool card prints
either. The journal event is what such a trigger would read.

### 64. A painland's colour was out of the planner's reach, and City of Brass stopped the cast it paid for — FIXED

Owner, 08.10.2026: "whenever the player casts something and this land gets
tapped, the cast is interrupted and the mana is auto-tapped" (painlands,
City of Brass, Talismans, Ancient Tomb). Measured by clicking the card in
`baylee-client/tests/mana/pain.rs` against a real `LocalHost`. Two failures
with two signatures, and the engine is clean in both
(`card_tests::lands::pain::adarkar_wastes::a_plains_and_adarkar_wastes_cast_a_white_and_blue_creature`:
the coloured line resolves at once, CR 605.3b, nothing stacks):

- **`CardCostsUnavailable`: the colour was out of reach.** A Plains and
  Adarkar Wastes could not pay `{W}{U}`. One entry per permanent kept the
  free `{C}` and threw the coloured tap away (the 18 faces whose priced mode
  is a colour, of the 25 `manasources` named). The house AI never saw the
  coloured tap at all: `mana_shape` refuses an ability with a second
  sentence (#170), so it could not tap a painland, a Talisman, Ancient Tomb
  or Trenzalore Clocktower for anything. **Fixed:** `manaplan::Source::dear`
  keeps a permanent's priced one-mana mode beside its free one
  (`manaplan::keep_one_per_permanent`, shared by the client and the AI), and
  `manaplan::plan` reaches for it only when nothing plans without it, and
  then only for a pip the free mode cannot pay. Every board that planned
  before plans the same taps. The AI reads sources through
  `mana_with_riders`, with the rider as a price, as the client does.
- **`PlanSpellRefused`: a trigger stopped the cast.** City of Brass' damage
  is a triggered ability. This client floats the mana first and casts
  second, so the trigger goes on the stack the next time a player would
  receive priority (CR 603.3), which is between the tap and the cast, and a
  creature or sorcery is no longer castable; the run stops with the lands
  tapped and the mana floating. Any painland does the same once something on
  the board triggers on damage or life loss. **Mitigated:** a tap that sets
  off the permanent's own trigger is priced, so a clean land pays first
  (`city_of_brass_is_passed_over_when_a_clean_land_makes_the_colour`).
  Where the City is the only source of a colour, the cast now pays inside
  itself (below; `pain::city_of_brass_as_the_only_colour_pays_for_a_creature_cast_first`).

The rules answer to the second is to tap inside the cast (CR 601.2g), where
a trigger waits until the spell has been cast (CR 601.2i). The engine half
exists for a commanded cast: `cast_options`' `defer_mana` and the payment
window `cast_or_make_miracle_mana` opens. Generalised (`defer_mana` when the
seat has a mana source, the window whenever the pool cannot pay), it is
inert until a client casts first; the client half is `ManaRun`'s
`RunEnd::Cast` in `baylee-client/src/lib.rs` casting first, surviving the
wizard's questions and paying the window from `owed` as `pay_owed` does.
The house AI floats first and is unaffected.

Tests, red before: `pain::white_and_blue_from_a_plains_and_a_painland_casts_the_spell`
(`CardCostsUnavailable`), `manasources::tests::a_painland_is_tapped_for_its_colour_only_when_the_colour_needs_it`,
`city_of_brass_is_priced_by_its_own_tap_trigger`,
`baylee-ai payment_tests::the_ai_taps_a_painland_for_its_colour_only_when_the_colour_needs_it`;
`gamehost ai_decisions::a_mana_land_that_also_counts_pays_for_the_spell` was
the pinned #170 limitation and now asserts the cast.

**The second half, fixed the same day** (owner: into beta.6). The client
casts first and pays inside the cast (CR 601.2g). The engine offers it as
`LegalActions::payable` (`casting::can_cast_paying_later`, every rule of
`can_cast` but the pool), takes `CastSpell` for such a card
(`priority_fault`), runs the wizard with `CastWizard::pay_in_window`, which
`cast_options` reads as deferred mana and `makes_mana_after_choices` folds
into the window `cast_or_make_miracle_mana` opens; triggers wait through the
window (`advance_payment_window`) and go on the stack above the spell. A
window passed short reverses the cast and the player keeps priority
(CR 734.2: `finish_miracle_payment` now calls `after_action` for such a
cast; it handed priority on before). The client is `ManaRun::cast_first`.
`pain::city_of_brass_as_the_only_colour_still_stops_a_creature_cast` became
`city_of_brass_as_the_only_colour_pays_for_a_creature_cast_first`. New:
`engine::pay_in_cast_tests` (four tests),
`pain::a_painland_beside_a_damage_trigger_pays_for_a_creature_cast_first`
(Living Artifact on a Sol Ring), and the Khalni Ambush cast-mode test now
follows the cast through its targets and window.


## Seen while recording the beta.8b pictures, 2026-10-22

Seen by the agent that recorded the README and website loops, on a local test
stack (passive, silent client at 1600×900); not yet reproduced on purpose.

- **The "Lock chat" pill sits over the hand** at a table on a gateway with chat. Fixed 30.10.2026: unlocked, nothing floats (the composer carries the lock); locked, **Unlock chat** stands under the arrangement pill (`docs/client.md` §"Friends and chat").
- **The "Ring" pill stays over the lobby's logo** after leaving a table. Fixed b430943d5b: the arrangement switcher is taken down with the table (`arrangement::teardown`).
- **A lobby notice covers the room's title** while a table is being arranged.


## Found while reviewing the Argon card pool, 2026-10-23

### 65. The mana sweep ignores “adds” when selecting faces — CONFIRMED coverage gap

`engine::land_mana_tests::adds_mana` recognizes `add ` but not `adds `.
The compiled Oracle table contains 13 affected lines, on 11 nonland
permanents and two instants/sorceries. The nonland faces are Gauntlet of
Might, Mana Flare, Wild Growth, Chaos Moon, Winter's Night, Eladamri's
Vineyard, Overgrowth, Fertile Ground, Vernal Bloom, Tangleroot and Wolfwillow
Haven; the spells are High Tide and Bubbling Muck. These faces can be absent
from `other_permanent_faces` even though their text describes mana production.
The two independently counted sides of the current sweep share this reader,
so agreement between their totals does not establish coverage of these lines.

This is a test coverage finding, not evidence of incorrect game resolution.
Eladamri's Vineyard has its own passing played-card regression. Fertile
Ground is held back. Closing the sweep gap requires recognizing the additional
verb form and supplying legal attachments for the affected land Auras before
measuring the expanded population; widening a busy/skip allowance would not
establish that coverage. The October 23 population adjustment retains the
existing reader boundary and explicitly documents it beside the exact pins.


### 66. Target preflight has nine exact history/X/source gaps — KNOWN coverage gap

The client cannot prove target availability for Detonate, Fatal Blow,
Fire and Brimstone, Glyph of Delusion, Interdict, Kaervek's Purge, Rust,
Spell Blast and Stir the Grave in every view. These filters need unannounced
X, this turn's damage/attack/block history, or authoritative activated-ability
kind and source incarnation. `PlayerView` does not carry those facts for this
preflight. Marked damage can be zero after regeneration, current combat is not
all combat this turn, and printed source identity does not describe a copied
or granted stack ability's exact provenance.

`targeting` therefore keeps the conservative unknown answer and lets the
engine decide the cast. It never invents a legal target. An existing creature
with zero marked damage is still unknown for Fatal Blow, while a genuinely
empty creature population can still prove Fatal Blow and Kaervek's Purge
unplayable. Fire and Brimstone remains unknown with empty current combat.
The population test now pins all nine identities and the exact ability count,
replacing the previous coarse ceiling; adding, removing or duplicating an
unread member must be reviewed. Closing a gap requires a sufficient public
projection or a proof that does not substitute current state for history.

## Found while reviewing the fixes for the reports of 30.10, 2026-10-31

### 67. Mana Drain's mana skips the stack — FIXED

Mana Drain's "at the beginning of your next main phase, add …" is a delayed
triggered ability (CR 603.7) that is not a mana ability (CR 605.1b), so it
should go on the stack and be answerable, but `DelayedAction::AddMana`
(`engine/progress/delayed.rs`) puts the mana straight into the pool before
anyone gets priority.

**Fixed:** `DelayedAction::AddMana` now records `source` and `source_version`
(CR 603.7e) and queues onto the stack in `queue_due_delayed_triggers` /
`process_delayed` (`crates/baylee-engine/src/engine/progress/delayed.rs`) as a
synthetic triggered ability rather than a mana ability (CR 605.1b), depositing
the `{C}` only when the ability resolves
(`mana_drain_delayed_ability_uses_the_stack_and_can_be_countered`).

### 68. The planners count no mana from Extraplanar Lens — FIXED

Reported by a language-model seat, 4.11.2026: a spell the Lens's doubling pays
for is not reached. `apply_triggered_mana_bonus` reads the Lens's
`AddManaLikeEvent` already, and stops at its trigger's filter,
`SameNameAsLinkedExile`: which card the Lens exiled is engine state
(`linked_exile_cards`) no `PlayerView` carries, so the filter answers `None`.
Under-counting is the safe side, and the land still makes its bonus when
tapped. Closing it needs the view to name a permanent's linked exile.

**Fixed** (protocol 47): `PublicObject::linked_exile` projects face-up exiled
cards linked to a face-up permanent (`eval::public_linked_exile_cards`, hiding
face-down cards and face-down hosts per CR 406.3 / CR 708.2); `baylee_ai::filter`
evaluates `SameNameAsLinkedExile` and `SharesColorWithExiledWithSource` for
both AI and client mana planning
(`extraplanar_lens_doubles_mana_for_lands_sharing_the_exiled_land_s_name`), and
both the client HUD (`chosen_type.rs`) and LLM narrator (`narrator/board.rs`)
display linked exiled cards.

## Reported by the owner, 2026-11-11: what the game offers to pay for

"Bei dem Anbieten was aktuell mit Mana bezahlt werden muss kann auch
nachgebessert werden … Mana das z.B. nur für bestimmte Kreaturtypen genutzt
werden kann, sowie Flashback etc. wird gerne Mal nicht angeboten."

The second half is fixed: a card cast from a graveyard or from exile is priced
at the way the engine names for it (`LegalActions::cast_ways`), and an
Adventure in hand is offered at its own price (`docs/client.md` §"A card in a
pile is reached for too"). The first half is entry 69, fixed with protocol 43.

And from a language-model seat's report the same day: the planner read every
`{2/C}` of a cost one way, all one coloured mana or all two generic, never a
mix, so Temur Tawnyback's `{2/G}{2/U}{2/R}` beside an Island, Obelisk of Bant
and three Plains was never offered. Each is read on its own now (CR 107.4e,
`manaplan::twobrid_readings`).

### 69. Restricted mana is planned one tap at a time, never once it floats, and never in a payment window — FIXED

The engine offers the spells: `payable` asks no mana, and `castable` merges
the restricted mana a spell may spend once it floats
(`casting::spendable_pool`, CR 106.6). The planners do not reach them:

- The client's `reachable` plans at most one restricted tap
  (`manasources::with_one_restricted`) and counts no restricted mana that
  floats. Two Ancient Ziggurats never light Grizzly Bears, two Pillars of the
  Paruns never Watchwolf, two Eldrazi Temples and four Wastes never Eldrazi
  Devastator; a Ziggurat's mana floating beside a Forest, or Cavern of Souls'
  green floating beside a Forest and a Mountain, light nothing.
- The client's payment window (`Duel::payment_inputs`) plans with
  unrestricted sources only. Cavern of Souls naming Elf lights Elvish
  Archdruid beside a Forest and a Mountain, the click casts it, and its
  window cannot be planned (`CardCostsUnavailable`).
- The seat's `baylee_ai::plan_for_spell` taps as many restricted sources as
  it takes but counts none floating; the house (`spend_on`, frozen in
  `sharp-2026-11`) one per plan, none floating.

The view says how much restricted mana floats, by colour, and never what it
may pay for, and what a source's mana may pay for is read off the view
(`HeuristicAgent::admits`), which judges an Adventure as its creature. The
negative half holds (`crates/baylee-client/tests/mana/routes.rs`: no such mana
is offered for a spell it may not pay for); closing the positive half needs
the engine to state, per offered cast and activation, which restricted mana
abilities and how much floating restricted mana it may spend.

**Fixed** (protocol 43): the offer states it, for the asked seat's own sources
and pool (`LegalActions::restricted_taps`, `restricted_floating`, by `Spend`;
`engine/restricted_offer.rs`, with the payment's own reader
`casting::provenance_allows`, asked once per class of sources alike), a
window's offer included (`Engine::window_priority`). One planner reads it,
`baylee_ai::spend::plan_for`, for the client's reach and payment window, the
seat and BayleeAI's menu: every restricted tap it names is a source, the
restricted mana floating it names is mana. The house keeps its reading
(`sharp-2026-11`). `tests/mana/routes.rs` plays every board above to the
stack; `engine::restricted_offer_tests` holds the statement.
### 70. The house never taps for a card it may cast from exile, or for a disturb face — FIXED for the house from generation 10

Found with fault 69, 11.11.2026. The house plans its casts over its hand, its
commanders and the graveyard cards the view prices (`own_casts`:
`PublicObject::flashback`, which is a flashback, an escape or a graveyard
permission). A card the engine offers from exile once its mana is made (an
Adventure's creature, CR 716.3d; a foretold card, CR 702.143a; a play
permission's card) and a disturb face in the graveyard (CR 702.146a) are cast
only when their mana already floats (`LegalActions::castable`), never tapped
for. The engine names each such way and its price (`LegalActions::cast_ways`),
so the reading is there; the house is frozen as `sharp-2026-11`, so the change
goes behind a profile field the reference does not set.

**Fixed** for the house from generation 10 (`AIProfile::FULL_CASTS`): every card
the offer names from a graveyard or an exile zone is planned at each way
`LegalActions::cast_ways` prices (`tests/ai_full_casts.rs`: a foretold
Doomskar, a disturbed Malevolent Hermit, an adventuring Brazen Borrower).

### 71. A back face cast from a graveyard is timed by its front's types in the client — FIXED

Found with fault 69, 11.11.2026. The client's reach asks
`timing::allows(view, o.types, …)` of a graveyard or exiled card, and those are
the types of the face the view shows, the front. A face cast in its place has
its own timing (CR 601.3e; `casting::face_timing_allows` on the engine's side):
a disturb face that is an instant behind a creature front would be withheld
outside a main phase. No disturb card in the pool has one, and the engine's
`payable` has already asked the right face, so it under-offers and never
over-offers.

**Fixed:** `pile_card_reachable` (`crates/baylee-client-table/src/reach.rs`) checks
each `LegalActions::cast_ways` offer on a graveyard or exiled card against that
way's own face timing, target check (`provably_targetless_from` excluding the
card itself per CR 601.2a / CR 115.5), and mana plan (CR 601.3e), falling back
to the visible front face only when `cast_ways` names no route
(`graveyard_and_exile_cast_ways_check_the_offered_face_for_timing_and_targets`,
`a_flashback_card_as_the_only_graveyard_card_is_not_reachable`).

### 72. The house plans no Phyrexian mana with life — FIXED for the house from generation 10

From Carbon's reports, 11.11.2026 (`hc-expert-a` game 10, question 176, and
five more): Dismember at 20 life beside lands that make no black was never
offered. The planners read `{B/P}` as black only (`manaplan::plan`), and life
was the player's decision (`manaplan::plan_with_life`), which the client
asked and the seat, BayleeAI's menu and the house did not. The engine accepts
the cast. The seat and the menu now plan through `baylee_ai::plan_for_spell`,
which pays a Phyrexian symbol with 2 life where no mana pays it and the seat
keeps at least 1 life (CR 107.4f, 119.4). The house's casting path
(`policy::spend_on`) is left as it is, frozen in `sharp-2026-11` and live,
since it changes play; it adopts this behind a profile generation.

**Fixed** for the house from generation 10 (`AIProfile::FULL_CASTS`): it plans
through `baylee_ai::spend` with life down to six, and answers the question
whether to pay a symbol with life no where the mana it made pays it
(`tests/ai_full_casts.rs`: Dismember beside two Mountains, and beside a
Mountain and two Swamps).

### 73. The house pays a Port with a Port, counts one counter of a Repository, and converts nothing beside floating restricted mana — FIXED for the house from generation 10

From Carbon's reports, 11.11.2026 (chunks b and c; `ladder/triage-hc-expert-bc`
in the campaign's data). Three readings the shared planner
(`baylee_ai::spend`: the client, the seat, BayleeAI's menu) no longer has and
the house still does, because its path is frozen in `sharp-2026-11`, pinned
by generation, and changes play:

- **A second Rishadan Port.** `policy::plan_for_activation` pays one Port's
  `{1}` with the other Port whenever the lands beside it make colours the hand
  wants (`manaplan::prioritize` values a paid ability only as a tie-break), so
  a house that would use both Ports uses one. The shared path leaves a
  permanent whose own tapping ability waits for mana untapped where the rest
  pays both (`spend::keepers`, `spend::plan_keeping`).
- **Druids' Repository.** `policy::sources` reads a mana ability paid by
  removing its own counters, with no tap, as one mana however many counters
  there are. The shared path reads it once per activation the counters pay
  (`spend::repeat_counter_sources`).
- **A conversion beside restricted mana.** `manaplan::plan` plans no paid mana
  ability (Study Hall, a filter land) while any restricted mana floats
  (`manaplan/convert.rs`). The shared path earmarks the restricted mana the
  engine names for one payment (`manaplan::plan_earmarked`): it pays the cost
  and never a converter's `{1}`, and the rest is left alone.

Each is one call away for the house's next generation, behind a profile field
the reference does not set.

**Fixed** for the house from generation 10 (`AIProfile::FULL_CASTS`, 12.11.2026):
its casts, its payment windows and the mana it makes for an ability are
planned through `baylee_ai::spend` (`policy/full_casts.rs`); the frozen
reference and every earlier generation keep their reading.
The three readings are the shared planner's and held by its tests
(`spend.rs`, `paystage/tests.rs`); `baylee-gamehost` `tests/ai_full_casts.rs`
plays the house through the engine's statement (two Ancient Ziggurats into a
Grizzly Bears).

### 74. The house never suspends — KNOWN, for the house's next generation

From Carbon's reports, 12.11.2026 (self-play block 3, attempt 30, seat 1,
q322: Ancestral Vision beside ten untapped Islands, and no suspend offered).
The engine offered `suspendable` only once the suspend cost floated (fault
31) and named no suspend still to be paid for, so no seat that taps first
could suspend. Protocol 44 names one (`LegalActions::unpaid_suspend`), and the
language-model seat, BayleeAI's menu and the client now tap for it and suspend
(`baylee_ai::suspend_plans`, `client::mana_run::suspend_mana_for`). The house
(`HeuristicAgent`, `policy`) answers `PlayerAction::Suspend` nowhere: it
neither suspends a card whose cost floats nor taps for one, so Ancestral
Vision and Profane Tutor, the pool's two suspend cards, stay in hand. Its
path is frozen in `sharp-2026-11`, pinned by generation, and changes play, so
the reading goes behind a profile field the reference does not set: suspend
from `suspendable` and from `unpaid_suspend` through the same planner, as the
seat does.

### 75. The house taps the land with the scarce colour where floating mana and plain lands pay — KNOWN, for the house's next generation

From Carbon's block 4 reports, 12.11.2026 (segment 2, attempt 4, seat 1,
q247). `{3}{U}{G}` owed over a floating `{U}{G}`, beside four Forests and an
Island, with Double Major (`{G}{U}`) in hand: the language-model seat was
offered one plan, two Forests and the Island, which left no blue. The matching
reaches for floating mana first, pip by pip, and Kuhn's augmenting path frees
a unit by moving the pip that holds it on to the next unit in its order,
whatever that unit is worth, so the floating blue and green paid generic mana
and `{U}` moved onto the Island (CR 601.2g, 601.2h).

`manaplan::plan` now follows the matching with `spare`: the dearest tapped
permanent is traded for the cheapest untapped one ranked below it (clean
before priced, then `Source::preserve`, then fewer colours) wherever the rest
still pays, spending no less of the floating mana. The client, the seat,
BayleeAI's menu and everything through `baylee_ai::spend` plan that way; the
seat's payment window also lists the plan that leaves other mana up
(`narrator/menu/payment.rs`).

The house's path is frozen in `sharp-2026-11` and pinned by generation, and
it taps one step at a time and plans again, so it meets floating mana before
nearly every cast it taps for. Every `manaplan::plan` call of `baylee_ai`'s
`policy`, `granted`, `activate/payment` and `worth/permissions` is now
`manaplan::plan_frozen`, which is the matching without the trade: the same
answer to whether a cost is paid, and the taps it made when it was frozen.
The house's next generation moves to `manaplan::plan` behind a profile field
the reference does not set (`policy::spend_on`, `pay_owed`,
`activation_plan`).

From generation 10 (`AIProfile::FULL_CASTS`) the house's taps for a cast, a
payment window and an ability's mana are planned through `baylee_ai::spend`,
which is `manaplan::plan` with the trade (`policy/full_casts.rs`,
`baylee_ai::plan_for_activation`). What it still reads frozen is the X and
kicker it aims for and whether a cast is viable at all (`aim`,
`granted::viable_cast`), which ask only whether a cost is paid.

## Found while fixing Carbon's block 5 reports, 2026-11-12

Fade Away's two faults (the nonactive player asked first, a creature
sacrificed for another skipped) are fixed in the engine
(`docs/engine-internals.md` §"For each permanent, its controller"). Two
neighbours of the fix were seen and are left for a round of their own.

### 76. "Each player sacrifices …" asks in seat order and sacrifices one player at a time — FIXED

`Effect::SacrificeFilter` with `who: EachPlayer` (Innocent Blood, Tremble,
Simplify, Abyssal Gatekeeper, Hurloon Shaman and the other edicts over every
player) asks the players in seat order (`eval::players`), not APNAP, and
sacrifices each pick before the next player is asked
(`resolve/resume.rs`, `AwaitingOp::SacrificeFilter`). CR 101.4 has the
active player choose first, then each other player in turn order, and then
the sacrifices happen at once. Two things move: on seat 1's turn seat 0
picks first, and a permanent that sees others die (a leaves-the-battlefield
ability looks back in time, CR 603.10a) misses a sacrifice made after its
own. `DestroyChosenForPlayers` and `ReturnChosenToHand`, which share the
shape (`resolve/chosen.rs`), do the same. The fix is the count's: choose in
APNAP order, hold, then `sacrifice_together`; it changes play wherever an
edict meets a turn of seat 1 or a death trigger, so it needs its own
boundary.

**Fixed:** `Effect::SacrificeFilter`, `Effect::DestroyChosenForPlayers`, and
`Effect::ReturnChosenToHand` now sort `players` in APNAP order via
`chosen::order_apnap` (`crates/baylee-engine/src/resolve/chosen.rs`, `zones.rs`),
hold each player's battlefield choice in
`AwaitingOp::{SacrificeFilter, DestroyChosen, ReturnChosen}` while subsequent
players choose (`resume.rs`, `awaiting.rs`), and execute all held choices
simultaneously via `sacrifice_together`, `sba::destroy_all`, or pre-snapshotted
`move_object_with_departure` once `next_asked` finishes (CR 101.4, CR 603.10a;
`chosen_tests.rs`).

### 77. A later player is not shown what an earlier player chose to sacrifice — FIXED

CR 101.4b: a player knows the choices the earlier players made. Fade Away's
held picks stay on the battlefield until the last player has chosen, and
nothing in a view or the log names them, so the next player decides without
seeing them; the Dungeon's tax choices (`resolve/dungeon/tax.rs`) are held
the same way. It takes information away and leaks none. Closing it needs a
public record of a held pick (an event the log and the view read) or a mark
on the held permanent in the view.

**Fixed** (protocol 47): Sequential APNAP simultaneous-action choices
(`ForEachCounted`, `DungeonTax`, `Equalize`, `KeepOneOfEach`, `DiscardChain`,
and multi-player `SacrificeFilter` / `DestroyChosen` / `ReturnChosen`) expose
`Engine::held_choices` (`PlayerView::held_choices`, `SpectatorView::held_choices`)
and `LogEvent::CardsChosen` across EN/DE gamelog, client HUD/board
(`Individual::Chosen`), AI features (`PermanentGroupKey7`, `SeatKnowledge4`),
and LLM narrator (`narrator/board.rs`), naming public permanents (CR 101.4b)
while withholding hidden hand card identities until simultaneous discard
(CR 101.4d; `view::tests::announced`, `chosen_tests.rs`).

## Found while fixing Carbon's block 6 reports, 2026-11-12

### 78. The house keeps no colour for an ability on its board — KNOWN, for the house's next generation

From Carbon's block 6 reports (segment 2, attempt 57, seat 1, q262):
Sabertooth Nishoba (`{4}{W}{G}`) in hand, seven lands and Thornscape
Apprentice on the battlefield, whose "`{R}`, `{T}`" only the Mountain pays.
The seat's one plan tapped the Mountain and left a Forest standing, because
`manaplan::prioritize` valued a land by the colours of the cards in hand
alone (CR 601.2g, 601.2h). The client and the seat now hand it the mana costs
of the abilities the engine lists as waiting only for mana as well
(`baylee_ai::board_claims`, mana abilities aside), through
`baylee_ai::mana_sources` and `plan_for_spell`.

The house ranks by its hand alone in every generation (`policy::sources`,
`offers`, `full_casts::mana_sources`, and `baylee_ai::plan_for_activation`,
which generation 10 shares with the seat), so its pins stand. The house's
next generation can pass the board's claims behind a profile field
(`policy::sources_keeping`). Activations the seat plans
(`plan_for_activation`) rank by the hand too, for the same reason.

### 79. A split card was its left half off the stack — FIXED in the engine (the split boundary)

From Carbon's block 6 reports (attempts 58, 62 and 71): after Ice was cast,
the graveyard said "Fire" and the seat was told Fire's text alone. The
display was the visible half; the rules were the other. The engine gave a
split card its left half's characteristics in every zone, so Fire // Ice in a
hand, a library, a graveyard or exile was a red card of mana value 2, where
CR 709.4b makes it blue and red with mana value 4: Force of Will could not
exile it as a blue card, and a mana value check counted 2.

`Characteristics::of_card` now combines both halves of a split card whose
halves are instants and sorceries (`CardDef::is_split_spell_card`, held
against every printing's layout by `sides::tests`); a cast half is that half
alone on the stack (CR 709.3b), and every probe of a normal cast asks the left
half (`casting::split_front`). The object keeps the left half's name (CR
709.4a gives the card two); the host and the seat show both ("Fire // Ice",
both halves' text). `docs/engine-internals.md` §"A split card is both of its
halves". Every split card's base is in the snapshot hash, so a record with
one in any deck written before this (the split boundary, 7c879ff33) opens
with another hash: `convert4` refuses it by name (`convert4::split_boundary`,
`docs/trained-ai.md`: 3,960 records of `~/baylee-data/v6` replayed exactly
before and do not after).

### 80. A Room is its left half off the battlefield and the stack — FIXED

CR 709.4 gives every split card its halves combined in every zone but the
stack, and a Room is a split card (CR 709.5 adds what it is on the
battlefield). Off the battlefield the engine still reads a Room as its left
half: Walk-In Closet // Forgotten Cellar in a hand is a green card of mana
value 3, where both halves make it 8 (`{2}{G}` and `{3}{G}{G}`). It is left
out of entry 79 on purpose: Walk-In Closet is in Weltenbaum, which plays
tables 5 and 6 of the frozen reference's and the generation pins'
(`reference_profile.rs`, `generation_pins.rs`), and the house reads a hand
card's mana value. The fix is `CardDef::is_split_spell_card` widened to the
Rooms (`GameState::set_doors` keeps the battlefield; `original_base` is then
the whole card), in a change of its own that re-records those pins and says
why.

**Fixed:** `CardDef::is_split_spell_card` builds two-face split characteristics
for Rooms off the battlefield and stack (`GameObject::from_card_def`, CR 709.4),
`GameState::set_doors` preserves the combined `original_base` while projecting
unlocked doors on the battlefield (CR 709.5), `view::split_name` leaves fully
locked battlefield Rooms blank-named, and `generation-6.json` is re-recorded for
Weltenbaum's `Walk-In Closet // Forgotten Cellar` (`a_room_combines_both_halves_off_the_battlefield_and_stack`).

### 81. A chosen card type, a second basic land type and a chosen number are shown nowhere — FIXED

Ward Sliver's chosen colour is now on its line (Carbon b6, attempt 63,
q252), with a chosen opponent beside the chosen type and name the seat
already printed. The engine also keeps a card type chosen as a permanent
enters (Serra's Emissary: protection from it, `Rider::ChosenCardType`), a
second chosen basic land type and a chosen number, and the view carries none
of them, so neither the seat nor the client can show them. Each wants a
`PublicObject` field.

**Fixed** (protocol 47): `PublicObject` projects `second_chosen_subtype`,
`chosen_card_type`, and `chosen_number` (hidden while face-down per CR 708.2),
evaluated in `baylee_ai::filter` (`OfSourceChosenCardType`,
`OfSourceChosenColor`), grouped distinctly in `PermanentGroupKey7` / `BoardKey`,
and rendered on the client HUD/stack and LLM narrator
(`chosen_card_type_second_subtype_number_and_linked_exile_are_labelled`).

## Found while fixing Carbon's block 7 reports, 2026-11-12

The seat's two faults are fixed. Its X question counts a restricted mana
ability whose restriction admits the spell (segment 3, attempt 22, q214:
Invoke the Firemind beside Vodalian Arcanist was asked X "from 0 to 2" where
3 is paid; CR 106.6, 601.2b), read off the view
(`baylee_ai::mana_sources_in_view_for`). An attack or block with nothing to
declare is declared while a plan runs, where it used to stop the plan
(attempt 8, q207; `wake::WakeFilter::judge`). The same X reading is left in
two other places.

### 82. The house aims an X with its unrestricted mana alone — KNOWN, for the house's next generation

The house sizes an X spell's X over its unrestricted sources and floats the
whole price before the cast (`policy::aim`, given the plain taps by
`spend_on` and by generation 10's `spend_on_full` alike), and answers the X
question from the floating pool through `manaplan::plan_frozen`, which
counts no restricted mana (`HeuristicAgent::largest_x`). Beside Vodalian
Arcanist it aims Invoke the Firemind at the X its lands pay, one short. Its
path is frozen in `sharp-2026-11` and pinned by generation, and the X it
aims changes play, so the reading goes behind a profile field the reference
does not set: aim over the sources `baylee_ai::spend` adds for the cast (the
engine's statement, `LegalActions::restricted_taps`), and answer X from the
pool with the restricted mana floating that the engine names for it
(`restricted_floating`).

### 83. The client's and the seat's X caps — FIXED

`Duel::x_cap` (`manasources::spend_inputs`) and `baylee-seat`'s `payable_x`
(`Narrator::last_priority` -> `LegalActions::restricted_floating_for`) now both
bound X using only the restricted taps and floating mana the engine allows for
that spell, while `Assist::x_colors` enforces color-restricted `{X}` costs
(`Consume Spirit`, `Cryptic Trilobite`, `Endless One` style restrictions) and
`Narrator::chosen_way` includes raised costs (`Buyback`, `Kicker`,
`Multikicked`, `Replicated`).

## Found while reading the generation-17 house's games, 2026-11-12

Carbon and Astra read the generation-17 `expert`'s games on train decks
(`docs/proposals/house-ai-strength.md` §9). What they found in the house is
answered by its generations 24 to 31, built as 18 to 25 and renumbered when
main had taken those (`docs/house-ai.md` §"The frozen reference"); two
things are the engine's.

### 84. A spell's or an ability's discard is asked as a plain choice — KNOWN

`resolve/discard.rs` (`next_in_chain`) asks the player who discards with
`ChoicePrompt::Generic`, where the cleanup's discard is `Pending::Discard`
and a rummage is `ChoicePrompt::Discard`. A seat cannot tell the question
from any other "choose so many of these". The house answered it
with the first cards of its hand, the oldest (Broadside Barrage's loot took
the second Barrage and kept the eighth Mountain); from generation 27
(`HAND_DISCARDS`, 21 when this was written) it reads the effect that asks
(`policy::forced_discard`). The prompt itself is the engine's to change, at
a boundary: it moves what a record's question says.

### 85. A fork is refused wherever something public names a hidden card — KNOWN

`simulation/redeal.rs` refuses the fork (`ReferencedHiddenCard("an
object")`) while any public object refers to a card the deal would retire:
795 of the 15,979 questions the generation-17 `expert` and `sharp` would
have searched in 192 train games (5 %), against 23 for the pending miracle
check. Those questions get the level's own answer. A reference that no rule
reads once its card has changed zones (CR 400.7) could be dropped in the
fork instead; that moves which positions the generation-7 search pin
searches, so it needs a fork that knows its searcher's generation.

## Found while writing Arcane Denial, Mindbreak Trap and Inga and Esika, 2026-12-17

### 86. Which floating mana of one colour pays is not the player's choice — KNOWN

The player pays the total cost (CR 601.2h), and with mana already floating
which units of it pay is theirs to choose. The engine spends restricted units
first and then the ordinary ones in the order they entered the pool
(`casting/payment.rs`, `debit_tracked_units`), and the payment offer's classes
(`mana_provenance::ProvenanceClass`) do not tell creature mana or Treasure
mana apart from a land's of the same colour. Since
`Filter::ManaFromSpentAtLeast` (Inga and Esika's "if three or more mana from
creatures was spent") reads which units paid, a player holding one red from a
Mountain and three from creatures who pays {3}{R} with all four floating gets
the draw; one holding five who pays four gets it only if the creature units
came first. Inga and Esika's own mana is restricted to creature spells and so
is spent first; Llanowar Elves' is not. Mana made for the cast (CR 601.2g),
the usual case, is spent whole. The fix gives the offer a class per source
kind where a filter on the stack or the battlefield reads it; it moves which
units a recorded payment spends, so it belongs to a rules revision.

### 87. Two of Arcane Denial's questions read alike — KNOWN

In the client the trigger-order dialog shows Arcane Denial's two delayed
triggers with the same card text (only the one with a remembered player
carries "About …"), and the countered spell's controller is asked "Choose a
number (0–2)" without being told it counts cards to draw
(`ChoicePrompt::Choice`). Both answer correctly; a prompt that names the
draw is the engine's to add, as a new `ChoicePrompt` at the end, and the
seats read it like `Choice`.

## Found while playing the cards that were held back, 2026-12-22

### 88. "Whenever an equipped (enchanted) creature dies" never triggers — FIXED

`Filter::Equipped` and `Filter::Enchanted` (`crates/baylee-engine/src/eval.rs`)
read what is attached now. State-based actions unattach the Equipment and bury
the Aura before the triggers of the death are collected, so a dead creature is
never "equipped" (CR 603.10a). Played with *Stone Haven Outfitter*: a creature
wearing Bonesplitter dies and no card is drawn. *Koll, the Forgemaster* and
*Gunner Conscript* print the same question on their dies trigger, and *Rhuk,
Hexgold Nabber* is held back for it. `Filter::AttachedToBySource` in the same
file looks back into `ltb_attachments`; these two needed the same fallback. They
have it from rules revision 6 on (`eval/last_known.rs`, tests in
`mechanics_tests/last_known.rs`).

### 89. Sigarda, Champion of Light orders cards that go down at random — FIXED

Her coven trigger puts the rest "on the bottom of your library in a random
order", and her definition had `LookAtTopFind { …, random: false }`: the
player ordered them. The reference script leaves the words out, so the card
is written by hand now, for games from rules revision 6 on, and so is
*Sarkhan's Dragonfire*, which prints the same words.

### 90. A legacy copy shows the sentences of the current definition — KNOWN

In a game below the revision that changed the order of a card's abilities, an
ability can be shown with another one's sentence (Shadow Guildmage's {R} ping
reads as its {U} ability below revision 6), because `ability_line` looks a
sentence up by card and index and knows no revision; only the display is
wrong.

## Found while building "exile that card", 2026-12-22

### 91. A creature that died as a copy is copied as its own card — FIXED

"Create a token that's a copy of that creature" about a creature that died is a
copy of it as it last existed (CR 603.10a, 707.2). Measured with made-up cards:
a 3/3 Mimic that `Effect::BecomeCopy` had made a 2/2 Bear died, and "whenever a
creature you control dies, create a token that's a copy of it" made a 3/3
Mimic. The likely cause, read and not proven: the copy effect ends with the
permanent, its snapshot of copiable values is dropped in the same sweep
(`sources.rs`, `copy_snapshots.retain`), and `copiable_abilities::copy_snapshot`
then finds only the departed object's own base. It should touch every card that
copies the event's object after a death (`Effect::CreateTokenCopy` of
`TargetSpec::EventObject`; Chronozoa, Genestealer Patriarch, Ratadrabik,
Vaultborn Tyrant among them) and only when the creature was a copy.

Nightmare Shepherd and Brenard, Ginger Sculptor need one thing more: they exile
the card first, and the event's object is the card in exile from there on.

`Effect::CreateTokenCopyOfDeparted` mended both: it copies the creature as it left,
and the cards above are written with it. Measured on 29.12.2026 at rules revisions 7
and 8 with a Mimic that had become a copy for good and one until end of turn: the
token is the copy, with its abilities (`mechanics_tests/granted_last_words.rs`).

## Found while repairing the haste of token copies, 2026-12-23

### 92. The sacrifice of a copy at the next end step does not use the stack — KNOWN

"Create a token that's a copy of … Sacrifice it at the beginning of the next
end step" is a delayed triggered ability (CR 603.7) and goes on the stack like
any other (CR 603.3), where players can respond to it and Stifle can counter
it. `CopyCleanup::SacrificeAtNextEndStep` and `SacrificeAtEndOfCombat` register
`DelayedAction::Sacrifice` instead (`resolve/tokens/copy_tokens.rs`,
`schedule_cleanup`), which `engine/progress/delayed.rs` carries out on the
spot, before anybody has priority. Measured: with Stifle ready in the end step,
the stack is empty and the token is gone. The exile form is right: it registers
`DelayedAction::TriggerAbout`, which is the shape to follow.

The same action is registered in three more places: twice in
`resolve/tokens.rs`, for `sacrifice_at_next_end_step: true`, and once in
`engine/disguise.rs`, for encore (`create_encore_token`, CR 702.141a).

- The copy form: Blastoneuron; Cabaretti Confluence; Calamity, Galloping
  Inferno; Chrome Dome; Determined Iteration; Devastating Onslaught; Feldon of
  the Third Path; Gray and Adira, Forever Joined; Jaxis, the Troublemaker;
  Loki, the Deceiver; Mishra, Eminent One; Molten Duplication; Orthion, Hero
  of Lavabrink; Redoubled Stormsinger; Saheeli, Radiant Creator; Saheeli, the
  Sun's Brilliance; Sandstorm Crasher; Sun-Blessed Guardian; Tasha Yar, Out of
  Time; Tempestra, Dame of Games; The Fire Crystal; The Jolly Balloon Man;
  Venser, Fervent Forger.
- The copy form only below rules revision 6, in their old definitions:
  Chandra, Flameshaper; Electroduplicate; Minion Reflector. They print the
  sacrifice as an ability of the token, and from revision 6 the token has it.
- `sacrifice_at_next_end_step: true`: Dalkovan Encampment; Fable of the Mirror
  Breaker; Fire Navy Trebuchet; Kiki-Jiki, Mirror Breaker; War Effort.
- At the end of combat: Phantom Steed.
- Encore: Amphin Mutineer; Angel of Indemnity; Belonging; Briarblade Adept;
  Broodmate Tyrant; Coastline Marauders; Elvish Dreadlord; Exquisite
  Huntmaster; Fin-Clade Fugitives; Impulsive Pilferer; Impulsivity;
  Jubilation; Kangee's Lieutenant; Kinsbaile Courier; Lamentation; Mist
  Dancer; Phyrexian Triniform; Rakshasa Debaser; Soul of Eternity;
  Spellbinding Soprano; Subterfuge; Trove Tracker; and every card Wire
  Surgeons gives encore.

The repair changes how recorded games play, so it belongs to a rules revision.

## Found while reviewing the third bundle's cards, 2026-12-23

### 93. A team's two heads halve its life one after the other — KNOWN

"Each player loses half their life, rounded up" (Scourge of the Skyclaves,
kicked) is written as one instruction repeated for each player. In Two-Headed
Giant both amounts are worked out once, from the life total the team has then
(CR 608.2h, 810.9a); the repetition takes the second head's half from what the
first one left. A team at 30 goes to 7 where the rules say 0. Every other
format is right.

## Found in the review of The Holodeck, 2026-12-23

Both by reading, neither played.

### 94. A play allowed once a turn is allowed again when its source loses the ability and has it back — KNOWN

`per_turn.graveyard_allowances_used` keys the use on `(player, effect.id)`, and
a static that lapses and is registered again gets a new id: Exploration
Broodship falls under eight counters and reaches them again, or an ability is
lost and restored, within the one turn. The key would have to name the
permanent and its ability. It is part of the state hash, so that belongs to a
rules revision.

### 95. "Loses life for the first time each turn" counts the first source's damage alone — KNOWN, without effect today

Damage several sources deal at once is one loss of life (`damage_events::life_lost`,
from rules revision 6), and `Trigger::LosesLife` reads all of it as its amount.
`Trigger::LifeFirstTimeEachTurn { loses: true }` triggers once, as it should, but
its amount is the first source's. Vengeful Warchief, Valgavoth, Harrower of Souls
and Intermediate Chirography, the cards of the pool with that trigger, read no
amount; the first card that does needs the same reading.

## Found while fixing Covetous Elegy, 2026-12-24

### 96. "Each player … a card" is chosen and moved player by player — KNOWN

By reading, not played. All choose in turn order, and then everything moves at
once (CR 101.4). Mindleech Ghoul, Yarok's Fenlurker, Nicol Bolas, God-Pharaoh and
Mind Swords (exile from hand), Ill-Gotten Gains (from the graveyard to the hand),
Watchers of the Dead and Rags (each opponent chooses) are read as
`RepeatEach { [ChooseCardEx { movement … }] }`: the first player's cards are gone
before the second is asked, who sees what they were. The DSL has the right form,
the choices as `first` of an `Effect::CaptureAffected` and one move behind them
(`MoveRemembered`; `SacrificeAll` and `DestroyAll` for a rest since rules revision
7, `rest_at_once` in the reader). It takes the reader, a rules revision and a
legacy copy per card.

A watcher that leaves with the others is not part of it: every departure of one
resolution is one batch to the triggers (CR 603.10a), in both forms.

## Found while playing Clavileño, First of the Blessed, 2026-12-29

### 97. An ability a creature was given for good is gone before its death is seen — FIXED

"It gains "When this creature dies, …"", with no end to the grant, never triggered.
`forget_effects_on_moved_objects` (`engine/progress/lifetimes.rs`, run with the
statics) drops an effect that lasts as long as the game (`Duration::Indefinitely`)
as soon as the object it names has moved, and that is before `collect_triggers`
reads the move. It was one of a kind: whatever ended a grant with the departure
itself ended the look back at it (CR 603.10a). The same held for perpetual grants,
for "for as long as it has a counter", for a permanent whose condition the departure
ended (Relic Vial and the last Cleric), for a creature that outlived the permanent
that gave the ability, for a soulbond pair and for "triggers an additional time".
"Until end of turn", and what an Aura or Equipment gives that leaves with its
creature, were right.

From rules revision 8 on an ended grant is kept until the triggers are collected,
with the last event it stood for (`trigger/ended_grants.rs`, tests in
`mechanics_tests/granted_last_words.rs`). One instruction of a resolution is one
event, and what is granted is asked again before each. So who dies after the giver, by
the next words of the same ability, had nothing of it, and an ability that is lost or a
condition that changes hands ends there although the journal has no entry for it. What it still cannot tell:

- An ability that both of a soulbond pair have about *other* creatures is not kept for
  the one that stays.
- A creature dies, and by the next words of the same ability the permanent that gave
  it the ability phases out: the creature's death is not seen, because what a
  phased-out permanent says is set aside and not kept.
- "For as long as this remains tapped" (or "as you control this") ends by one part of
  a cost and the creature is the next part: it still counts as given. Whether a
  card in the pool pays so has not been counted.
- A permanent that stays is asked as it is when the triggers are collected. A creature
  that saw another die and then, by the next words, lost its own abilities does not
  trigger, whether they were printed on it or given.
- A condition stops and holds again within one resolution, and a creature dies in
  between: it counts as if the condition had held all along.
- One instruction moves a permanent off the battlefield, what enters in its place asks
  something or has more to do, and the same instruction then moves another: the
  triggers are collected in between (`Engine::continue_entry_queue`), and the second
  is not asked what the first had given it. No instruction that does so was found.

## Found while holding every target against its own words, 2026-12-29

### 98. Zoraline's attack trigger shows the sentence of her Bats — KNOWN

`generated_lines` gives the third ability of *Zoraline, Cosmos Caller* ("Whenever
Zoraline enters or attacks, you may pay …", played as one trigger for each) the line
"Whenever a Bat you control attacks, you gain 1 life.": both are attack triggers, and
the first line that names one is taken. The stack shows a wrong sentence, the game
plays the right one. `whose_targets` found it and names it in `KNOWN`. Whether more
cards print two attack triggers in that order has not been counted.

## Accepted with Planechase, 2026-12-30

### 99. In Two-Headed Giant a plane's triggered ability speaks of one head — KNOWN

By design of the first set, not played yet. CR 901.12c: "any ability of that plane
or phenomenon that refers to 'you' applies to both members of the planar
controller's team." Who may roll the planar die and what a plane's static ability
says follow that. A plane's triggered ability is controlled by one head, the
planar controller (CR 901.12b), and its "you" is that head alone. To be mended
with the second set of planes.
