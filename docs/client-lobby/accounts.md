# Choosing a gateway and a collection

[Documentation](../README.md) › [Lobby](../client-lobby.md)

**What this is.** Which account owns a deck and where you can use it. **Normative.** **For** players and account developers.

**In short.** Choose the gateway for the game. Keep the account, its saved collection and the destination of a submitted deck distinct.

## Accounts and decks

A save derives a portrait from the resolved deck. A commander takes
precedence over a signature card. The same assessment estimates a game
plan from main-deck spells and leaves ambiguous lists unlabelled. Format
legality is separate. The private cache is tied to the deck revision,
algorithm and rules data. A cosmetic edit can reuse an unchanged list.
The shelf and the pickers read the cached portrait and keep space for the
image and credit while loading. Search covers artist, signature card and
the localized strategy as well as the deck name.

The book's shelf and the Play, room and Ranked pickers share a
deck medal and matching division border. They use the signed-in account's
recorded rating for the format and the cards of the listed revision, which is
how Central tells ratings apart. A new sleeve, mat or name keeps it, a changed
card loses it. A rating confirmed in this session (up to 128) stays for the
session. After 15 minutes the lobby asks again in the background, one read at
a time, with the card pool it already sent, and the old value stays until the
answer. A confirmed match result replaces only the rating of the played cards.
A receipt that cannot be tied to a deck of this client (a match of another
device) has every rating of the format asked again. A revision saved on
another device shows no rating until the client has read its cards. Browsing
the collection never sends a deck that was not asked for.
The local trophy still measures games with that deck. Estimates in Ranked
carry an ≈ and leave the league decoration empty, as do unplaced decks.

On touch, tapping a card's name or picture in the deck editor opens the
card window. In the import review, tapping a known card or a search result
opens its print and Oracle text. Back, the cross and Escape return to the
same list or search, including any pending name replacement. Only the
explicit add and replacement controls take a result by touch. Scrolling
through cards does not open a floating preview under the finger.

The host can also inspect a permanent in the starting-position search.
Done on a touch keyboard dismisses it without choosing the first hit.
Tapping a result opens the same reader and keeps the query. The two
plus buttons add a copy, with the second opening the edition and finish
chooser for that copy. The reader does not alter the seat or an open deck.

Use the [shared glass](../client/shell.md#one-glass-for-every-container).
Decorative children ignore picking. Native/browser text editing, selection, paste and IME continue
through the existing text-buffer and soft-keyboard paths.

A native client starts at Baylee Central's sign-in, and its *Continue without an
account* opens the locally stored gateway list, which *Sign in with an account*
leaves again (`docs/central-login.md`). Adding an HTTP(S) address does
not select it; selecting one enables sign-in and probes its registration policy.
No account request can be submitted before selection, including by keyboard.
Gateway changes discard the previous account state and art-mirror configuration.
HTTP replies carry a session generation so responses from a departed gateway or
account cannot populate the new screen. Addresses are device settings, never
account preferences; tokens and passwords are not stored with them.

### The choice of the gateway

One card a gateway (`lobby/gateway/card.rs`), all of one size, two beside each
other and three rows in sight before the list scrolls. A window too narrow for
two (`Frame::Compact`) has one column, and so has a phone whose cards would be
narrower than their words, which is a small one or the largest text
(`gateway/grid.rs::columns`). On a phone the title and the search stay, the
cards scroll in the room between them and the legal line, and the way to
another gateway scrolls with them. The panel is 800 wide where a form is 720
(`front::Widths`); the stage goes from one to the other with the panels.

- **The crest** is Baylee's mark for the official gateway and drawn from the
  address for every other one: shield, field, charge and colours are a hash of
  it (`client_core::lobby::gateway_crest`), so the same gateway has the same
  crest everywhere and no picture is ever fetched. `gateway/crest.wesl` draws
  it; one that does not answer is grey.
- **What a card says:** the name in a line of its own, with the seal of the
  official gateway or the mark of one in the player's own network (read off
  the address alone, `gateway_list::is_local`); under it players, tables and
  games with their meaning in tooltips, *Ranked* where `/info` says it lets
  Baylee Central's accounts in (a cup, in words in its tooltip and in the
  card's menu), and four bars for the connection. Why a card stands in front
  (*Default*, *Last used*) is a tab on its upper edge. The bars come from
  the time the `/info` answer took anyway: nothing is asked for them. Their
  tooltip has the milliseconds, the crest's the address.
- **What stands in the way** takes the numbers' place in two short lines, how
  it is and what to do about it: newer than this client (and where its update
  is), older, silent. A phone's card has one line and says what to do. A
  warning stands on the crest. The version, both lines and the counts in words
  are in the card's menu, because a finger has no tooltips.
- **The order** (`gateway_list::arrange`): the default, the one used last, the
  official one, then by players and connection; one whose version does not fit
  behind those, one that does not answer at the end. The list keeps its order
  while someone points at a card, stands on one with the keyboard or has its
  menu open (`state::settle`): no card moves away under a press.
- **A card's menu** (three dots, right click, a resting finger, the context
  key): copy the address, make it the default or no longer, remove it, which
  asks once. The default is a setting of this device
  (`ClientSettings::default_gateway`); nothing goes there by itself. The ring
  goes back to the card, wherever that stands then. What the menu says over its
  items can be long: where the window is too low for it, it scrolls
  (`menus::draw_headed`).
- **Adding** is the last card, or a button under the list where the row is
  full. It opens a panel with the field (on a phone in the list's place),
  which stands open by itself where nothing is saved. Its button is grey while
  the field is empty. The search is there from `gateway_list::SEARCH_FROM`
  gateways on. Saving one ends it, so what was just saved is seen.
- **Keyboard and controller:** the cards are one stop of the front door's tab
  order. Left and right go card by card, up and down row by row
  (`gateway/keys.rs`), Enter goes in, the next Tab is the dots of that card.
  A controller goes by what lies where. A browser's keyboard on a touch screen
  has Enter's meaning on its action key (`keyboard::submit_gateway`); on Android
  and iOS that key puts the keyboard away, as in every field of the client.
- **Motion** (`gateway/motion.rs`): the cards come in one after the other in
  under 0.3 s, a card glides to a new place, the bars grow when the answer is
  there. Nothing repeats, and with reduced motion nothing of it runs. A list
  at rest is not gone over until a card comes, goes or changes places.
- **The header's menu** shows the chosen gateway and the next few of the
  account's other ones (five, three on a phone) as small cards of the same make
  (`card::small`); a press on one goes there, *Switch gateway* to all of them.
  A guest is asked first, because it ends there, and a yes goes on to
  the gateway that was pressed.
  What else it does stands side by side at its foot. It shows the two version
  numbers, and the whole builds in their tooltip. While it says that the
  gateway does not answer, no toast says it too (`menu_says_it`).

Every state by hand, in the harness and with nothing asked of any address:
`/seed {"gateways":[{"url":"official","players":12,"ranked":true,"millis":40},
{"name":"Mondhain","last":true},{"says":"silent"}],"gateways_open":"menu"}`
(`gateway/staged.rs`; `says` is `asking`, `silent`, `old`, `new` or `ancient`,
`gateways_open` is `menu`, `add` or, in the lobby, `header`). It answers with an
error where somebody is signed in, whose list and session are not a fixture's,
and nothing of it is written to the settings file.
