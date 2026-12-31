# Playing on a small screen

[Documentation](../README.md) › [Client](../client.md)

**What this is.** How the shared client handles fields and a soft keyboard. **Normative.** **For** players and platform developers.

**In short.** Tap a field to type. Keep a single owner of the input while the keyboard opens, including when a browser requires an immediate focus change.

## On a phone

One binary, three shapes. The lobby lays itself out from the window width in
three frames — phone below 760 logical pixels, tablet below 1180, desktop above
— and `Metrics` is the single place every size comes from: text, headings, tap
targets, padding, gaps. Breakpoints rather than a continuous scale, because
what changes is the *shape* (one column or two, a card that fills the width or
one that floats) and shape does not interpolate. Resizing inside a frame is
left to flexbox; crossing into another one rebuilds the tree.

Nothing meant to be tapped is under 44 logical pixels on a touch frame, the
smallest target a finger hits reliably. A phone drops what it has no room for
rather than shrinking it — the gateway address goes, the deck and table panels
stack, the top bar and the table rows wrap.

**Text entry is the hard part.** A canvas never raises a soft keyboard, which
would make the sign-in form unusable on a phone and would cost desktop web its
autofill, password managers, IME and paste. `softkeys/web.rs` keeps one real,
invisible `<input>` over the page: tapping a lobby field focuses it, the
browser does the typing, and the client reads the value back and draws it
itself. Invisible, never hidden — neither `display:none` nor
`visibility:hidden` can hold focus, and focus is the whole point. The field's
`FieldKind` picks the input type, the `inputmode` and the `autocomplete` hint,
so the phone raises a text keyboard marked `username` for the sign-in name and
the password manager knows which box is which. The keyboard is not raised on arrival, only when a
field is tapped, and `Lobby::focus_epoch` counts *placements* rather than
changes so tapping the field you are already in still opens it.

Enter and Escape belong to the IME while a candidate is being chosen,
including the [composition boundary](https://developer.mozilla.org/en-US/docs/Web/API/Element/keydown_event#keydown_events_with_ime).
Outside composition the field emits one action after the current text.
Cancellation takes precedence and holding a key cannot submit the next field.

Where the platform owns the typing, the lobby's own key handling is skipped
outright — the browser's input has focus, so the canvas sees nothing, and
anything it did see would be entered twice.

## Two ways into a field

`SoftKeyboard` (`softkeys.rs`) is the only
way the text of a page or an app reaches the game:

- The lobby, the deck builder, the pile's filter and the log's search each
  *own* the `<input>` while they have it (`Owner`): they open it with a value and
  read whole texts back. None hears or closes what is another's.
- Every other field reads keys, on every platform: the report form, the chat's
  message and its one-line boxes, the question to the log's assistant and the
  rows of the filter builder. Such a field says once a frame that it has the
  caret and what it holds (`SoftKeyboard::serve`, with its `Place`); of two that
  say so the upper one is right. A page then lets a `<textarea>` type for it and
  turns every change into the keys that make it
  (`softkeys/strokes.rs`): a word an input method finished, a
  correction (the old letters back, the new word in), an emoji, a caret a phone's
  keyboard moved. The apps do the same with an editor of their system's
  ([mobile.md](../mobile/touch.md#a-phones-keyboard-in-a-field-that-reads-keys)). Limits,
  suggestions, Enter and Escape are therefore the desktop's own code. A new field
  that reads keys has to be served, or nobody can type into it in a browser or on
  a phone. While one is served the owner behind it hears
  nothing, and gets the input back afterwards.

A paste goes to a field with lines as Ctrl+V with that text on the clipboard
(`boot.js`, `baylee:paste`), so a line break in it is never an Enter that sends;
a field of one line takes it as typed, its breaks as blanks. The element is
written only when the game made something else of the text, after two frames of
silence; while an input method composes only when the words differ, and after
twenty.

**Under a finger.** A browser raises its keyboard only for a focus given while
the finger's own event is handled, and the game answers a frame later. So the
game tells the page where its fields are (`cursor.rs`, whatever shows a text
cursor and is not beneath a sheet), and the page's `touchend` gives the focus at
once when the finger lifts off one. The field with the caret is filled before
that, so what is typed before the next frame is not lost; if the game does not
take the field within half a second, the focus goes again. A tap beside every
field puts the keyboard away. One on a control does so in the lobby, where the
ring leaves the field with it; in a chat and in a game it does not: "Send" and
the suggestions keep it. A question to an assistant puts it away, so that the
answer can be read. Enter and Tab lead on to the next field with the
keyboard up, and to a control without it. A caret that comes to a field by
itself, as a new screen gives one, raises no keyboard and puts one that is up
away; a sheet over a field of the lobby does the same (only there the game tells
the page which field has the caret; any other field is followed by its place and
width). A finger that rests on a field for half a second pastes. While the
keyboard covers the page, the canvas is moved up by what the tapped field lacks,
read from the `visualViewport`; winit's coordinates are the canvas's own and do
not notice. It stands still while a finger is on it, and a keyboard closed by a
press goes when the finger lifts: otherwise the control would slide away from
under the finger. Every one of the fields does it, the lobby's too.

In the apps the finger's half is the same code (`softkeys/fields.rs`), and what
is moved is not a canvas but every root of the interface (`raise.rs`).

`cargo tools web type` holds this against Chromium with a finger, composed text
and a keyboard that covers half of 844 × 390 (`docs/dev/tools.md`).

`index.html` carries the rest: `touch-action: none` so a swipe is the game's
and not the page's, `overscroll-behavior: none` against iOS rubber-banding, no
tap highlight, and deliberately *no* `viewport-fit=cover` — the browser then
keeps the canvas inside the safe area on its own, and the client needs no notch
arithmetic it has no way to test.

The duel's own overlay is still written in fixed pixels and has not had this
pass yet.
