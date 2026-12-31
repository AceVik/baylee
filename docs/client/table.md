# Glass, mats and the turn dial

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The playing surface beneath the cards. **Normative.** **For** players and graphics developers.

**In short.** Find your own mat and follow the dial to the active seat. Leave space for the cards and their marks when a mat changes shape.

## Table presentation

The **bar** belongs to a seat. The **ledge** joins the hand and question.
The **drawer** opens above it. The **tray** holds a question put aside.
Distinguish the shelf of the mat (`MAT_MARGIN + MAT_LEDGE`) from the shelf
above the hand (`hud/ledge.rs`). See [the dictionary](../dictionary.md).

[Sky light](sky.md) also grades the glass. [Planechase](planechase.md)
can put a landscape under it. The lobby has its own backdrop.

`felt.wesl` draws polished smoked glass over a slab of midnight mineral that
channels are cut into, with water and molten rock standing in their beds
(`glass_at`). The cut has depth to the eye and costs no second pass: the
eye's ray is marched through the channel's own profile (`cut_hit`, six steps
and a secant), so a bank that faces the viewer is seen and one that faces
away hides behind its lip; the banks are shaded by one painted light
(`CUT_LIGHT`), lit from below by what runs in the bed, and the lip that faces
the light carries one pale line. Away from a channel the slab is its top and
none of this runs. Where the channels are stands still for as long as the
table keeps its shape, so it is worked out once beside the frame and read as a
picture (`client-core::feltwarp`, `feltcut`); until it is there the shader
works it out. What flows is grained by the client's one picture of noise
(`tilenoise`). At effects `Low` (`Effects::carved`, `FeltParams::flat`)
the march, the water's caustics and the finer half of every current are left
out and the channels are drawn as from straight above at every angle: `Low` is
where a software rasteriser
starts, and `Medium` and `High` keep the carved table
(`docs/client/perf-client.md` §"The flat path at effects Low").
Water ripples and caustics travel faster than the molten
crust, each at **one** speed for the whole bed (a speed that differs across
it, multiplied by the time, shears the pattern without end: after ten minutes
every pixel of water was another cell). The crust is two octaves of noise and
no more, because a seam is a thin band cut out of it and every further
octave folds that band into a stipple; caustics and seams leave with the
pixels that could draw them (`fine`). Where water and rock meet, the rock
cools to black glass. Fixed banks keep the motion legible as flow. Two scales of domain-warped cellular seams form
connected trunks and fine capillaries, with spatially blended water and lava.
The pattern is vascular rather than spaced along golden-section curves. A
client-only OS-random seed chooses domain offset, orientation, and scale once
per duel; card updates, resizing, and reconnects keep that surface stable.
Everything stays in the existing opaque pass. This is a
stylised glass material, without screen-space refraction or a render target.
Table corners use 6.5% of the short axis. Wide duels use a 0.62 camera lean
and tighter framing; smaller windows and multiplayer rings retain the original
camera. Broad duel mats gain up to 1.1 world units of depth; their aspect
compensates for camera foreshortening so the extra space reaches the card lanes.
Hover lifts were lowered to keep picking stable at the steeper angle.

## The table itself

### Materials and light

The current treatment is **midnight mineral cloth, aged champagne metal and
five-colour inlay**, replacing the casino-green material described in the
historical rationale below. The slab and play lanes retain their measured
footprints: a material redesign must not silently move the cards, pile
hitboxes or projected seat shelves.

`felt.wesl` adds a restrained mineral vein, brushed rail, twin engraved
circuits, inset colour segments and tooling around the firewheel.
The inlay colours stay in fixed positions; only their illumination moves.
The phase lamp remains a separate semantic light. `mat.wesl` adds recessed
corner shoulders and terminates lane rules short of the frame, and draws the
field as a shallow tray of smoked glass let into the table (`TRAY_*`): it
keeps back three tenths of the cloth's light over the whole field, so a
channel under a card is quieter than one beside the mat, and the table's
edge throws a shadow into it on the side the light comes from. That side is
read on the screen (`dpdx`/`dpdy` of the mat's distance field), not in the
mat's own space, so a seat drawn turned round is shaded like every other.
The shade is folded with the mat's light into one straight-alpha colour and
fades with the seat (`accent.w`). Both resolve
fine details against the pixel footprint rather than assuming a resolution.

The sky is graded independently (`sky.md` §"The sky behind the table").
Daylight also raises the mineral table’s exposure; the existing night grade is
preserved. The sky shares the table's cool shadows and warm accents, but
**there is no full-screen colour filter on card art**.
The unlit card pipeline and the existing day/night preference are unchanged.
All decorative shader clocks use the existing motion multiplier, so reduced
motion retains the material without the travel or shimmer.

The CPU generators remain references for base colours, lane boundaries,
contrast and texture—not pixel-identical renderings of the shader's added
metalwork. Shared constants are still checked by the client camera tests.

The ledge and seat furniture share `FrontalMaterial`: recessed
mineral-leather ground, thin champagne tooling and fixed five-colour inlays.
Eleven persistent handles cover the dock, its upward info extension and eight seats; the virtual clock and
reduced-motion preference govern decorative movement. Split seat bars place
a 220px identity/life plaque beside the timeline and zone/turn status, with
an honest 871×48px minimum footprint and unchanged compact fallbacks. The
library uses an original resident sleeve with matching geometric inlays;
opening a pile follows the existing motion targets, as a hand of at most
four cards (`layout::FAN_MAX`).

At an authenticated participant's table, accepted equipment can replace the
resident sleeve and add a print under each seat's lane markings. The image
catalogue notifies the table as soon as an equipped texture finishes loading.
Every hidden card with the same visible owner uses the same texture and
finish, including library slabs, concealed permanents and spells. A control change keeps the
owner's sleeve. Turning a single-faced card over in the preview shows its
owner's sleeve. A double-faced card still reveals its authorized second face.
Text mode keeps the available public rules text on concealed battlefield objects.
Spectators, replays and seats with unavailable artwork use the resident
materials. Leaving a table releases its image handles.

The inventory, deck editor and table share the same finish calculation.
Special artwork has a warm travelling reflection near the edges. Finale
artwork adds a narrow silver-blue border and a second reflection. Reduced
motion holds both reflections still. Neither finish changes card geometry,
hit targets or lane contrast. The client receives the finish alongside
authorized artwork from the server.

An artist composes a playmat for one seat in a duel. Image coordinates
start at the top left as seen from the owner's chair. The top faces the
table centre. The name and life shelf takes about 22% of the mesh depth
outside the pictured battlefield. The native renderer measures the remaining
pane after the current arrangement, hand drawer and command strip have
determined the seat's dimensions. Image pixels stay square in that plane.
On a 1920×1080 Ring with UI scale 1, a duel seat has about 4.86:1 of
paintable space with its command strip, or 5.08:1 when that space is reclaimed.
On a 390×844 canvas these values are about 2.36:1 and 2.62:1.

With no framing metadata, a centered, uniform crop fills the entire field.
An optional focus positions the print within the seat and an optional
safe rectangle limits the crop. When a wide or narrow seat cannot fill its
pane without cutting the protected region, the edges blend into a dimmed
full-field crop from the same frame. The campaign artist can supply up to eight alternate compositions keyed by total
seats, own team size including the owner, and number of sides. In a 3v2
game, the trio uses (5, 3, 2) and the pair uses (5, 2, 2). Each unteamed
seat counts as a side. Every unmatched arrangement inherits the duel
composition. Visiting a seat or folding another seat out of view preserves
the match roster. Inventory and deck previews show the entire original image.

Under the cards, everything is generated rather than shipped:
`baylee-client-core/src/tabletop.rs` computes the felt and a
seat's mat into plain RGBA8 buffers. Three reasons, and the first is the one
that decided it: `docs/legal.md` §2 rules out WotC assets, and a fantasy
table wants exactly the kind of ornament that is easiest to borrow by
accident — arithmetic borrows nothing. It also ships no bytes (a 1024² felt
is a megabyte and a half the wasm build does not have to carry), and being
pure functions over a pixel buffer it is all testable in the renderer-free
crate, with no GPU anywhere.

The noise is a hashed value-noise fbm with fixed seeds — no `rand`, no clock
— so every player at a table sees the same grain in the same place, which
starts to matter the moment anyone screenshots anything.

## A zone for each seat

A shared battlefield with no divisions is a pile;
each seat now plays on its own mat, sized from its `SeatSlot` and rotated to
face it, with three bands across it for the three lanes so an opponent's rows
can be read without counting cards. The rim carries the seat's colour: the
viewing seat is gilt, matching the firewheel's rings, so "mine" is the one
edge a player never has to look for; the others take the colours of the pie
in ring order, which makes a four-way game four distinguishable places rather
than three anonymous opponents.

That rim is also the cheapest place to answer the two questions asked on
every priority pass. A seat's `Mood` is `local` plus a `Standing` — lost,
holding priority, active, waiting — and brightness follows it: the seat
everyone is waiting for is the brightest thing on the felt, and a seat that
has lost fades most of the way out, because its permanents are gone and its
zone should stop competing for attention. `Standing` is an ordered enum
rather than three booleans on purpose: holding priority and being the active
seat are true together nine times out of ten, and drawing both would mean
adding two brightnesses and hoping.

Being the local seat is a *lift* on that scale and never a rank, which is a
change the rim fix forced. While the tint was the accent scaled by the mood,
the scale could run past 1.0 harmlessly — an accent's linear channels are all
well under 1, so a local seat holding priority multiplied out to 0.749. With
the accent in the texture the tint is neutral, the number multiplies white,
and 1.0 is a ceiling: the old 1.311 and 1.0925 would have clipped to the same
flat white and drawn "holding everyone up" exactly like "taking my turn".
`zone_brightness` is bounded at 1.0 now, and three tests hold the shape — no
mood asks for more light than white, a dimmer standing is drawn dimmer, and a
standing always outranks being the local seat, so my own idle mat can never
outshine the opponent everyone is waiting for.

In the middle of the table the colour wheel burns. It is five flames in the
arrangement every player already has in their head — white at the top and
clockwise from there — so it is orientation as much as ornament, and it
stands on the one patch of felt no seat ever plays on. Around it,
`tabletop::hearth` paints a pool of lamplight with a ring of faint arcs
and tick marks inlaid in it — one texture, because they are one thing to look
at, and because a table with nothing between the seat mats reads as an
infinite green plane however good the grain is. The pool is candlelight and
the inlay is gilt; a test asserts neither ever goes cold, since a blue light
over a green table makes colour identity a guess.

### The centre inlay

Five faceted enamel stones replace the procedural flames. They sit in the
existing engraved compass and retain the eased mana-source strengths from
`baylee_client_core::firewheel`. A slow glint and a small coloured light pool
give them depth without moving their silhouettes. Black uses muted amethyst.
The shader no longer evaluates layered erosion noise per stone; ring wear
is also bounded to the centre instead of sampled across the entire table.

Day/night transitions move the sun and the moon and carry the table's
lighting, dust and soft shafts through the same eased exposure
(`sky.md` §"The sky behind the table"). The two speeds remain: slow ambient
changes, faster rules-driven changes. Reduce motion freezes decorative
animation; atmosphere Off removes the air pass.

### Two costs every generated surface pays

A redesign that was shown live and turned down — a granite slab with runes
breathing on `globals.time` — measured two things that outlive the look it
was measuring. Neither is visible from the arithmetic, and both apply to any
surface this client computes rather than loads:

- **Texture size is paid on the main thread, at every duel start.** The
  buffer is built where the frame is, so it is not a memory decision: a
  2048 × 1200 slab froze a debug build for ten seconds before the first card
  was drawn. The felt and the mats are the sizes they are because of that.
- **A grain whose period falls under about four pixels is aliasing, not
  stone.** Noise frequency and texture size are therefore one decision and
  not two — raising a surface's detail without growing its buffer buys
  shimmer at exactly the angle this table is seen from.

The rest of that branch is either landed or unwanted. What was structural in
it arrived by other routes — the slab cut from `TableLayout::extent` rather
than a fixed sheet, the layout built against the canvas the table is *seen*
through, and the pod depth taken from what three lanes of cards need — and
what is left is the look itself, which was the part that was turned down. The
code is at the tag `archive/table-redesign-wip` if it is ever wanted back.
