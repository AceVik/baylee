# Who is answering

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Seat identities, marks and the light around a board. **Normative.** **For** players and table developers.

**In short.** A person can keep a chair while another player answers. Read the label and the rim together. Keep the roster separate from the current question.

### Who is answering for a chair

Distinguish a human, a house seat and a chair the house is **holding** because nobody is on
the other end of it. `SeatIdentity` keeps `is_ai` and `away` as two fields for
a reason worth restating — a chair held for thirty seconds must not rename
itself to the house, or it would still be saying so after the player came back
— and its own rule is that the two are never both set.

`board::SeatRole` is those three as one enum, which is the collapse and not a
convenience: a pair of bools on a `SeatPod` is a shape with a fourth state
nothing can produce and every reader has to decide what to do about.
`SeatRole::of` asks them as an ordered pair rather than matching on both, so a
roster that broke its own rule gives one of the three answers — `Away`, which
is the more urgent and the only one that can stop being true. It comes off the
**roster** and not the view, because a held chair still has its player's life,
their hand and their name, and it lives on the pod because three surfaces ask
it: the bar, the mat's rim, and the seat sheet after them.

**The role is said as a mark in the name cell, and that is arithmetic rather
than taste.** `docs/history/2026-12-30-proposals/game-log-design.md` §"The seat that stepped away" asked for
a `MUTED` role line under the name, written for a strip of seat tabs that no
longer exists. The identity plaque that replaced it is `HEADER_H` = 60 logical
pixels and its two rows already spend 56 of them, and the plaque's size is what
`Panel::Identity` is fitted to the mat's band with — so a third row is a taller
plaque is a band fit that two tests hold. A mark costs nothing instead: the
name cell is a `cell_node`, a fixed width that does not shrink, so everything
inside it spends the name's room and never the bar's. That is the caret rule
one level down.

The two states are drawn as two different things, because they are different
in kind. A chair the house plays is **named** the house, in the player's own
language — off the flag and never by matching the string, which is safe for a
plain reason: neither `LocalHost` nor the gateway has any other name for such
a chair, both write the literal `"House AI"`, so there is no host-chosen name
to hide and only an English word a German player was being shown. A chair that
is merely held keeps its player's name and wears a **clock**, which says "for
a while" without any words — the caveat the design's sentence carried. At
`Density::Mark` there is no name cell at all, and the rim is the whole answer;
that density's own contract is that framing the seat widens it back to a bar
that can talk.

Two things decide whether any of it is ever seen, and both were wrong before.
A flex item's `min-width` is `auto`, which for a `NoWrap` text resolves to the
whole string — so a name long enough to fill the cell refuses to shrink and
anything after it is pushed past the `clip_x` edge. The mark had been in this
tree since the bar was written and was invisible for exactly the names that
matter; the name now carries `min_width: 0` and the mark `flex_shrink: 0`.
That claim is asserted on the two `Node`s rather than on a measured layout,
because nothing in this repository runs `bevy_ui`'s layout in a test — every
other `ComputedNode` here is hand-written by the test that reads it.

And `BarRevision` gained the roles, because a roster is **its own payload**.
The host marks every seat's roster stale when a chair changes hands and the
fresh `GameStatic` arrives as a separate message, so a bar gated on the view's
`seq` alone is built from whichever roster was in hand and goes on saying so.
The direction that matters is the second one: a clock arriving late is a
nuisance, and a clock still there after the player has returned is the bar
telling the table something untrue. The revision is now compared and assigned
**whole** rather than field by field, which is what makes the next field
added to it a compile error instead of a gate that quietly stops watching one
of seven things.

**A ranked AI player is a fourth answer, and it is not the house's chair**
(`docs/history/2026-12-30-proposals/ai-players.md`). It plays from
a remote seat like any person, so the host's roster says `is_ai: false` and
the role stays `Present`; only Central says that the seat is an AI and what
kind. Its badge travels beside the handles in `participant_names::Roster`
(seeded from the assignment's `opponent_ai` the moment the table opens, then
confirmed by Central's list of participants, which is never believed for the
reader's own seat) and is read through `Duel::ai_badge`, never written into
the roster the game reads. An AI player is a full player with its own name, so
the seat is named by its handle as a person's is, and the badge stands beside
it. Where a person has a portrait (the plate, the players' strip, the hint, a
log line, the result sheet) it has its kind's figure (`Duel::ai_mark`,
`aibadge::glyph`: the robot for a house level, our own spark for a language
model, linked circles for Baylee AI, a chip for a kind this build does not
know), and the plate's hint adds the badge read out ("KI-Spieler: Haus-KI ·
Expert (Haus-KI)"). A sentence has no figure, so the log, the prompts and the
verdict take their names from `Duel::told_statics`, which calls it "Nova
(KI)". A badge arriving changes `roster_revision`, which the bar's revision
carries.

In a replay the list's row says which seat was an AI's account (`who:
model` with a handle; `docs/protocol.md`), the opened tape carries it in
`Origin::ai_seats`, and the seat wears the spark, for the gateway does not
know the kind. A game recorded before 0.5.0 says nothing, except a ranked
one: there Central says whether the opponent was an AI's account
(`docs/protocol/replays.md` §"A person's own ranked games"). A friend
watching a ranked duel sees the public table and a Ranked mark. The visit
grants no seat or replay information. At a watched room `is_ai` marks its
AI chairs.

Delegated models carry the spark before their name in the room, loading
roster and table. The room uses the seat's controller. In the
game the gateway preserves the `LLM-` disclosure, and local games preserve
the translated MCP seat label. A tagged player handle does not qualify.
An MCP profile's chosen symbol stays a portrait decoration. A seat that
is away or out of play retains its status mark in the compact HUD.

#### The rim says it where the bar cannot

`Density::Mark` is 151 projected pixels of shelf and has no name cell in it, so
the mark above has nowhere to stand — and that is the density an eight-seat
ring puts every chair at, which is exactly the table where a player is most
likely to have gone. The mat's rim is the surface left. `MatParams::held` is
the flag, `Mood::held` carries it, and `SeatRole::Away` is what sets it:
`House` does not, because an AI chair was always an AI chair and there is
nothing provisional about it.

**It is a dash and not a dimmer**, and that is forced rather than chosen.
`table::zone_brightness` already spends the whole range 0.22 to 1.0 on what a
seat is *doing* — 0.22 for a seat that has lost, 0.62 for one waiting, 1.0 for
the seat being asked — so a held chair drawn quieter would land inside that
ladder and be read as a seat losing interest. `tabletop::rim_dash` is a gain
of mean **exactly** one instead: `1 + 0.55·cos(24·2π·turn)`, a whole number of
periods so the pattern closes across the seam `atan2` leaves at the mat's
right-hand edge, and a cosine rather than a square wave because a hard edge 17
pixels away aliases and crawls as the camera settles. The exactness is what
picking a cosine bought — the mean needs no tolerance argued about, and the
test is an integral rather than a threshold. Twenty-four is a length: the mats
this table draws run about 2800 screen pixels round at a duel and about 400 on
an eight-seat ring, so a dash every 117 px at the near end and every 17 at the
far one.

**The gain multiplies the whole rim signal — `border·RIM_LIGHT + running` —
and not the border alone**, which is a measurement and not a preference. Both
were built, and the second draws *nothing*. `value` is clamped at 1, and for a
seat on turn **and** being asked the undashed rim already reaches 1.98 at its
outer edge and is still at 1.16 half way in. Modelled over the rim's width at
the swell's crest, the contrast a gain on the border alone produces is
**0.000 across three quarters of it** — the crest and the trough both flatten
against the same ceiling — against 0.10 at the outer edge rising to 0.62
deeper in for the whole signal. A held chair is often exactly that chair,
because the house answers the moment it is asked. Taking the running light
down with the seat's own rim also says the right thing: a held chair's turn
and a held chair's question are the house's, so the whole rim is provisional.
The **hue** is untouched, so the mat still says which seat it is.

Two consequences of that ceiling are worth having in writing, because neither
is visible from the tests. Where the rim saturates the gain has **no crests**,
only troughs: the mark is read entirely as gaps cut into a rim that is already
at full, and the "mean exactly one" property is what the *base* rim gets —
which is all it has to be, since what that property is for is keeping the mark
out of the brightness ladder. And where there is no turn light at all — a held
seat simply waiting — the two applications are **identical**, at 0.68 contrast.
`tabletop::seat_mat` models that waiting seat. Check a seat on turn
and being asked as well, because its rim can saturate.

##### What the shader actually draws

Keep the dash visible even at the smallest seat. Its contrast is lowest
near the saturated outer edge. See the [measurements](../history/2026-12-31-client-runs.md).
`tabletop::rim_dash` is the arithmetic in
Rust and `mat.wesl` spells the same one; `camera_tests::the_shader_and_the_
generator_agree_about_the_mat` carries both constants, and
`the_mat_shader_compiles` is what stops a typo in it becoming a mat that
simply does not draw.

`held` rides on `Mood` and is not passed beside it, which is the half that
would have been easy to lose. `sync_zones` skips a seat whose `mood` and
`accent` are both unchanged, so a flag outside that struct is written once
when the mat is built and never again — a chair going to the house would keep
a solid rim until something else about the seat happened to move. That is
`BarRevision`'s finding one layer down, and it is asserted as two moods that
differ rather than taken on the reading.

`PlayerView::object` answers for the
battlefield, the stack, graveyards, exile, the command zone and `looking_at` —
and **not** the hand, which is a `Vec<HandObject>` of a different type
entirely. It is a type split rather than a forgotten zone, so it will be found
again by the next panel that asks a question about a card in hand;
`face::face_name` is the door that searches both.
