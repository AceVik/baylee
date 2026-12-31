# Moving through a zone with keys

[Documentation](../README.md) › [Controls](../keyboard-map.md)

**What this is.** Reading, picking and reordering cards. **For** players and input developers.

**In short.** Enter takes the card. Space lets you inspect it. Keep that distinction while the game waits for an answer.

## The zone dialog

While the dialog holds a question, or its search box holds the keyboard, every
key is the dialog's and none reaches the table behind it
(`input::zone_keys`). A pile that is only looked at holds nothing up: `Esc`
takes the keyboard out of the box, the dialog stays, and the keys are the
table's again. The keys below are fixed. They are no actions of the key map,
because a letter in the dialog is always the search box's: none of them is a
deed here, wherever the keyboard stands.

| In the dialog | Keys |
|---|---|
| Walk the cards; from the search box, go to the first one | `↑` `↓` (in the grid also `←` `→`), `PgUp` `PgDn`, `Home` `End`; from the box also `Enter` |
| Go from the box to the cards, to "take none", to the answer and round again | `Tab` / `⇧Tab` |
| Show the next pile alone, or the one before | `Ctrl`/`Cmd` + `PgDn` / `PgUp` |
| Take the card, or let go of it. Where one card is the whole answer, a second press sends it | `Enter` |
| Send the answer | `Ctrl`/`Cmd` + `Enter` |
| Show the card large, and away again | `Space` |
| Take the last change back (outside the box, which keeps the key) | `Ctrl`/`Cmd` + `Z` |
| Turn the order round / the order the cards lie in | `Ctrl`/`Cmd` + `R` / `Ctrl`/`Cmd` + `0` |
| Large, and back | `Ctrl`/`Cmd` + `↑`, or a double press on the head |
| The statistics beside the list | `Ctrl`/`Cmd` + `I` |
| Start comparing with the card under the cursor, add it while gathering, or remove it in the comparison | `Ctrl`/`Cmd` + `D` |
| While gathering, name the card without taking it. With two or more side by side, take the card or show it large as in the list | `Enter` to name or take, `Space` to show |
| Return to the list for another card, up to four at a desk and two on a phone | `+` |
| In two lists, cross from the edge of one to the other | `←` / `→` |
| Unfold the cards the question does not take | `Ctrl`/`Cmd` + `E` |
| The assistant beside the list, where it can be asked; its field then has the keyboard, and `Enter` in it sends the question to it | `Ctrl`/`Cmd` + `J` |
| Against the left, right or lower edge, and off it again | `Ctrl`/`Cmd` + `⇧` + `←` `→` `↓` (with words in the box, `←` `→` select there) |
| Move a card of an order that is taken up; past the end of its pile it goes on into the next | the arrows |
| A card that is carried back to where it was; until it lies somewhere no other key does anything | `Esc` |
| Out of the field → end gathering or comparing → the large card away → the card taken up put down → what stands beside the list away → the dialog aside | `Esc` |

### The sheet a question opened

**`Space` answers nothing here.** At the table it passes, in a rhythm a search
arrives in the middle of, and a press meant for the table once threw a search
away. **Taking none has no key of its own.** It is a button the keyboard goes
to with `Tab`, and where there was a card to take it asks back once. **`Esc`
never takes a choice back**: it puts the question aside with everything chosen
kept, and at the table it brings the question back
(`docs/client/zones.md` §"While a question waits").

A question whose keys these are is one `Browser::answers_here` says yes to: the
dialog was opened for a choice (`Browser::follow` is the only door that does
it), the choice is this seat's, and it has bounds. A tap on a pile is refused
while one stands, since it would hand the dialog to the pile. The sheet of the
triggers draws in the same place and has its own keys (*Confirm / pass* in the
first table, and `docs/client.md` on it).

A controller's directions go from control to control and *Accept* presses the
one they stand on; *Send* sends, *Undo* takes the last change back, and *Back*
ends a comparison first, then puts the question aside and brings it back.
