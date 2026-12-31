# Following a moving card

[Documentation](../README.md) › [Client](../client.md)

**What this is.** How cards arrive, leave and change places. **Normative.** **For** players and animation developers.

**In short.** A card should travel from the place you saw it leave. Without an observed route, a disappearing object cannot tell you where a private card went.

## Motion

Nothing on the table is positioned directly. `sync_scene` writes a `Motion`
target and `glide` moves the card towards it, so every source of movement — a
lane repacking, a tap, a hover, a card entering play — arrives through one
door and animates without knowing it is being animated. It also cannot
desynchronise from the board model: there is nothing to keep in step, because
the target is recomputed from the model every frame.

The interpolation is exponential (`1 - e^(-rate·dt)`) rather than a fixed
duration, for two reasons. It is frame-rate independent, where the naive
`lerp(0.2)` per frame makes the whole table twice as fast on a better machine.
And the thing being animated is a *correction*: a card whose lane repacked by
half a millimetre and a card that just entered the battlefield are the same
code path, and the first must not take as long as the second.

A card appears above its mark and drops onto it. Direction-agnostic on
purpose — a card could fly in from its owner's hand, and at four seats around
a ring that means four directions and a card that crosses two other players'
boards to get home.

### Where a card came from, and where it went

The question that makes any of this possible is one a view does not answer
directly: a creature that died and a creature that was exiled both simply stop
being in `view.battlefield`, and nothing about the battlefield alone tells them
apart.

`baylee-client-core/src/zones.rs` is where the difference is read. An object
keeps its `ObjectId` across a zone change — the engine bumps a version and
clears the projection (CR 400.7) but does not renumber the handle — so two
consecutive views name the same card in two different lists, and the
difference between them *is* the event. `zones::Tracker` remembers where
everything was and answers each new view with the moves that touched the
battlefield, in object order: by id and never by discovery, because discovery
is a `HashMap` walk and two clients watching the same game would build
different scenes from it. A view it has already read answers with nothing,
which is what stops a renderer running at sixty frames a second from
reporting the same death until the next question is asked.

What it cannot answer, it says so about. A card put on the bottom of a
library, or bounced to an opponent's hand, is in a zone this seat sees as a
*count*: there is no object to find, so the move is reported as going nowhere
and the table draws the neutral exit. The alternative — watching that seat's
hand count go up in the same view — is a guess that reads exactly like a fact,
and one wrong frame of it would show a card flying to a hand it never reached.
Answering it properly means the view saying where a card went, which is a
change to the engine's side of the wire and is not this branch's to make.

**A `Place` carries its seat, and that is not decoration.** A graveyard is a
pile standing beside a particular chair, so `Place::Graveyard(PlayerId)` is
what lets a renderer answer the only question it actually has: where on the
table to send the card. Told merely "a graveyard", it would know every fact
about the move except that one.

**Most permanents that leave the battlefield are never despawned at all**, and
this is the fact to hold on to before reading anything else here. A pile's top
card *is* a placement — `placements()` pushes one for each pile whose top is an
object — so a creature that dies stays in `SceneIndex::cards` under the same
`ObjectId` and *glides* off its lane and onto the graveyard through the
update-in-place branch, inheriting the material cache, the hover lift and the
arming glow along with it. The stale branch below is reached only by a card
going somewhere with no pile drawn for it, or by a card that reached a pile and
is not its top.

So the exits are three, and which one is taken is decided by the destination's
pile first. A card bound for a pile this table draws glides *to that pile* and
slides `PILE_TUCK` under the card standing on it — the same point the top card
is gliding to on the same frame. That is the whole reason `pile_stand` exists:
two creatures dying together must not be treated differently for the accident
of which of them sorts on top, and a version that sank the second one through
the felt at its own lane would do exactly that. A bounce is the entrance run
backwards, higher and smaller, because the hand bar is an overlay and there is
no place on the felt to send it to. And a card this seat cannot follow shrinks
in place, turning nowhere and going nowhere, so it reads as neither of the
other two. A pile place whose stand cannot be resolved — a layout that has not
arrived — falls back to that same neutral exit rather than inventing a
destination.

Coming back is the exit reversed: a card returning from a pile starts *on* that
pile, at full size, because it is the card coming back and not a card being
made. This is the branch a *buried* card takes; one that was its pile's top was
already on the table and glides home through the update-in-place branch, from
the same point — which is why the two are one call to `pile_stand`. Every other
arrival is the one this table has always drawn: a creature cast from hand
arrives from the *stack*, a token arrives from nowhere at all, and both of them
belong dropping onto their mark.

A card that does leave is not despawned at once; it loses `CardVisual`, leaves
`SceneIndex::cards` and is marked `Departing`. Losing the component is what
matters — it is the thing every reader finds a permanent by, so a hover, a
preview and a combat line all stop following something on its way out of the
game — while the entity itself stays for `EXIT_LIFE` and glides to its exit
pose through the same one door as everything else. `retire` counts it down
rather than asking `glide` whether it has arrived, because one exit ends at a
scale of nearly zero and one ends behind another card: "has it arrived" is the
wrong question for a card whose destination is nowhere.

**A stale id with no move behind it is despawned on the spot**, as it always
was, and that arm is load-bearing. It is the graveyard's old top card, covered
by the one that landed on it this frame, or a group that re-keyed when its
lowest-id member went — nothing about the table changed where either stands, so
an exit played for one of them would be a card visibly sliding out from under a
pile it never left.

One case is drawn thin and is worth knowing about. `SceneIndex::cards` is
keyed by a group's *representative*, so four Islands are one entity: an Island
that leaves is not a departure at all, it is the count going from four to
three. And if the one that leaves happens to be the representative — the
lowest id, since `group_objects` sorts by name and then id — the group re-keys
to the next member, so one card plays the exit and another is spawned in its
place. Neither is wrong on screen; a mass token death is where it reads
thinnest.

## Changing faces in transit

**A move that both ends of are visible is a door**, and the card is dressed in
it on the way through. `zones::Passage` is the taxonomy — bounce, exiled,
flickered, destroyed, returned — read off a `Move` by `Move::passage()`, which
is `None` for an ordinary arrival and `None` again for either end the seat
cannot see, so the paragraph above about counts holds unchanged: no door is
invented for a card whose destination is a number. Three of the five are
departures (`Passage::is_departure`) and two are the same doors opening the
other way, which is the point of naming them in pairs. Exile and flicker are
one ring drawn at `mix(REACH, 0, phase)` and `mix(0, REACH, phase)`; a
screenshot of each at the two phases that should mirror came back byte for
byte identical, which is the only proof worth having that a reversal is one
figure run twice and not two figures that happen to look alike.

The wiring is split by where the card is at the moment it needs dressing, and
there is no third option. An **arrival** is still in the board model, so
`Sheen::usher` stamps the door on to the sweep `Sheen::observe` started on that
same frame. A **departure** is already gone — it has left `SceneIndex::cards`,
lost `CardVisual` and will never be handed a `CardLook` again — so
`table::dress_the_exit` writes the door on to the material the card is already
wearing, on the one frame that is possible. Both go through `cardmat::wear`,
which is where `reduce_motion` is answered once instead of at each end.

That split is what makes one ordering edge load-bearing: a view's batch of
moves exists exactly once, and `watch_for_arrivals` has to stamp it before
`sync_scene` drains it. Read in the other order the tracker answers the second
reader with nothing, because that view has already been read, and every
arrival door stops being drawn with no error anywhere.
`schedule_order_tests` asserts the edge for that reason, with a counter-test,
because nothing else in the suite would notice it going.

The three constants in `card_common.wesl` are worth their doc comments,
because all three were first written wrong in the same direction — too much of
everything. `DOOR_WIDTH` at 11 spread the band over the whole card and read as
a permanent turned amber rather than as something crossing it; `DOOR_GLOSS` at
0.85 saturated every channel it touched; `DOOR_REACH` at 1.15 kept the ring
off the card for the first third of its phase, so the exile door began by
doing nothing. 40 / 0.60 / 0.95 is what a forced door through hot shader
reload looked right at, and the ring carries `DOOR_WIDTH * 2.0` of its own
because a circle crosses a pixel twice where a line crosses it once.

The camera follows its rig the same way, but faster: a drag that lags behind
the pointer feels broken where a card that snaps feels cheap. Yaw interpolates
the short way around, or focusing the seat on your left would spin the table
three-quarters of the way to reach it. `ShownRig` is a second copy rather than
smoothing `CameraRig` in place, because the rig is *input* and everything that
writes it wants to be able to say "there".

Both outlive a table and the camera does not: each table spawns its own at a
fixed pose. So a new table forgets the last one's rig, shot and pose
(`forget_the_last_table`, on entering `Opening`) and opens with a cut, and
`apply_camera_rig` writes a camera spawned since the last frame even when the
rig has not moved. Without both, a second table framed exactly as the first
ended (same window, same seats, a networked seat whose view arrives after the
window was measured) kept its spawn pose for the whole game while
`/state.camera` reported the right rig; `/state.camera.eye` is the camera's
real position, beside `shown_eye` (the beta.6 review's broken zoom).

`Preferences::reduce_motion` turns all of it off, and it travels with the
account for the same reason the keys do: a player who cannot read a moving
board cannot read one on any machine.

It reaches the *shaders* through the material, as `CardParams::motion` — the
clock every animated term on a card is multiplied by, zero when the player
has asked for stillness. One number rather than a second pipeline, because a
board of three hundred permanents cannot afford a variant and because two
drawings of the same card drift apart the first time either is edited. The
discipline that makes one number enough is that **zero has to leave each term
somewhere it could have been**: a still card is the moving card held still,
not a different picture. A pure `a + b·sin(t·ω)` gives the strongest version
of that for free — phase zero *is* the mean — which is the armed ring. Where the term also carries
a *spatial* phase the freeze is a real frame rather than the average, and that
is still what is wanted: indestructible steel rests with its catch-light
at a fixed height (`sin(t·0.8 + uv.y·3.0)`), and a rail mark rests at whatever
its own slot offset gives it (`t·BEAT + k·0.22`). Both are the moving picture
stopped, which is the whole claim. The three that need more are the
travelling offer light (a stopped chase is a
parked hot spot, so it degrades to the ring it averages to), the will-tap
pulse (its phase offset puts zero near the bottom of the swing, so the
oscillation is scaled rather than the clock) and the hand's foil, whose
stand-in for the view angle is brightest at zero and would freeze a hand of
foils at their most garish.

The setting is not part of `CardLook`. That is the cache key, and a key
carrying a global preference holds both answers at once and evicts neither;
the caches keep the setting beside themselves and rewrite what they hold
**in place** when it changes, so the cards on the felt catch up on the frame
the switch moves rather than whenever something next redraws them.
