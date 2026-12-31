# The shelf above your hand

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The tools, mana and menu around an answer. **Normative.** **For** players and interface developers.

**In short.** Read the middle for the question. The controls on the ends keep their places while the answer changes. Point at an icon for its name.

## The shelf's strips, its icons and its menu

Use the left end to sort your hand and the right end to open zones, log,
chat or menu. The [players’ strip](players.md) starts at the left too.
Read each seat’s pool beside its mat and any amount still to pay on
the [payment row](payment.md). Reserve the ends of the shelf even when
a question changes. This keeps the answer under the pointer.

## The shelf’s icons

The sort buttons are
an icon each (`ledge::tools`), 28 px and 6 px apart like the doors at the
other end. The [two pass switches](../keyboard-map/turn.md#the-shelfs-two-switches)
and the [hidden Traitor’s switch](game-types.md) share that style.
One builder draws them all, the burger, the
log, the zones and the chat among them (`ledge::icons::icon_button`), with a
mark of 14 px: at 12 the digits of the mana order and the letters of the name
order ran together at one pixel to the point. The stack's switch has two
marks, which stand in the middle of their button together. A button has one
of four looks: quiet, open (the door's
panel is up), on (lit ground, a candle ring twice as wide, the candle mark)
and held. The order the hand is in is *on*. In a window under 1400 px and
under a finger one sort button stands for the order the hand is in, and a
press goes to the next.

What the word said is the tooltip's (`icons::tip`): the name with its key as
the player bound it, and under it a sentence. The same words are the button's
`AccessibilityNode`. A finger is told of no key.

The ends therefore cost the same in every language, and what they cost is
arithmetic: `tools::reserved` and `tray::Doors::reserved`, which counts only
the doors that stand. Under 1400 px the question gained 58 px, over it 106
(`the_question_has_more_room_than_it_had`), and `ledge/tests/fit_tests.rs`
lays the whole shelf out from 640 × 360 to 4K in every language. Under a
finger the switches and the sort button are a finger wide, their face stays
28 px, and `icons::Reach` takes the rest of the height below them, under the
hand's cards. The doors and the burger beside them share what the widest
pay row leaves (`tray::Doors::sized`): on a phone they are as wide as the
switches, with the chat's or the Tower's door each is less, all alike, and
none is ever under its 28 px square. A press reaches as far below them as
below the switches;
the question's tray stands on the window's middle and slides
off it only where an end is in the way (`controls::Room`). A pointer's
question that is too long for one line between the ends is written on two
(`arrange`'s last rung, `buttons::TWO_LINE_PT`): on one it ran on, and took
its answers under the doors.

**The tooltip** (`hud::hint`, `Hint`) is one bubble for the whole table. It
comes after 0.4 s of rest, and at once along a row where one was just up. It
stands over its control, else under it, else beside it, never on it and never
out of the window's safe area (`hint::place`, measured, in the frame it is
shown). It keeps up with a control that says something else (a switch that was
pressed) and with one the shelf drew anew, and goes when a press was its
answer. Its two texts wrap at 320 px each: the limit stands on the lines and not on
the bubble, which was laid out a line too short while it stood there. The
focus a key moved shows it too; the focus a click leaves does not
(`InputFocusVisible`). A finger gets the shell's panel on a hold
(`TouchHelp`), which presses nothing.

## Opening and dismissing the menu

The menu button is a `BUTTON_H` square on the right. Use the same
width in every language, including after a player arms a concession.
Keep the panel under `HudRoot`. Arming a concession rebuilds the shelf,
so a child of that shelf could move between the two presses.

`grow_the_menu` anchors the panel at its bottom right
(`motion::from_bottom_right`). It opens from 0.88 scale in 160 ms with
a small overshoot and closes in 100 ms. Reduced motion skips the travel.
`sync_menu` sets `MenuZoom.closing`. Hide the panel on the last frame
so the fold can finish. At 322 px wide the panel has 16 px on either
side, 8 px above and below, and 5 px between rows.

Show the same build as the lobby (`baylee_build::short()`). Test the
longest form including prerelease, build number and dirty suffix so a
release cannot push the label out of the panel.

`Esc` closes a preview before the menu and the menu before a zone
dialog. A press anywhere outside puts the menu away (`close_the_menu_on_a_press_outside_it`).
That system spares the panel's lineage *and* the burger, and the burger is
why it needs a list at all: a press and a click land on different frames, so
the press would shut the panel and `menu_click` would re-open it a frame
later, leaving a button that looked busy and did nothing.

A rebuild test must follow the panel by entity. Counting one panel
after the rebuild would miss a replacement half way through a fold.

The zone button’s icon is an archive box and deliberately not the layer-group a
seat bar draws for a library: two identical icons on one screen meaning two
things is worse than a less obvious one meaning its own, and what this dialog
shows is the cards a game has put *away* — graveyards, exile, the command
zone, the stack. The head's button draws a window's bottom rule rather than
the `-` the drawer's stepper spends on arithmetic. Both codepoints were read
out of the shipped icon font's own cmap and rasterised before they were
written down.

### Dock extension and discard feedback

The occasional drawer uses the ledge rail’s mineral material,
champagne tooling and ivory text, with an open foot joining the rail. Its
material handle is separate because its measured dimensions differ. Forced
hand-size discard keeps a live selected/required count in that extension;
selected hand cards carry checkmarks and the confirmation names the number
of cards to discard instead of saying “OK”.
