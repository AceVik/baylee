# Reporting a problem

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The report form and the evidence it can attach. **Normative.** **For** players and client developers.

**In short.** Open the form with F8. Check the attachments before sending. A screenshot should show the problem underneath the form, and a local game record needs consent.

## Reporting a problem

One form, `src/report.rs` and `src/report/`, stands over the lobby and the
table alike (`GlobalZIndex(1000)`, a shade that blocks the pointer). It is
opened by `Action::Report` (F8), the table's corner button, the game menu's
row and a button beside the music controls in the lobby's gear menu and
settings. The corner button (`src/report/corner.rs`) stands in the window's
top-right corner while a table is up, playing or finished, as a root at
`GlobalZIndex(900)`: over the end screen (1) and a preview opened from it
(2), under the form. Every panel that reached that corner (the stack, the
zone dialog's band, the log, the ability sheet, the hover preview) stands
under `hud::TOP_CLEAR` instead, and no seat's place on the table reaches it
at two to eight seats down to a phone's window (`camera_tests`).

While the form is up it has every key: `ReportDesk::holds_keyboard` is the first thing the lobby's and
the table's key handlers ask, and it stays true for the frame `Esc` closes
it, so that `Esc` does not also cancel something underneath.

What it decides is in `client-core::bugreport`: the categories and the
per-device `Consent`, `Gathered::report` (a part is copied in only when its
box is ticked), `seat_log` (the seat's log written in English against a
roster already reading "You", "Player A", "Player B"), `Submission::sealed`
(20 000 characters, the `client` object fitted under 2 MB by dropping the
picture and then the oldest log lines, and `seal` last), and `outcome`, the
table of the gateway's answers (`201`, the gateway's own words for `400`, a
sentence of ours for `401`, `413`, `429`, `502`, `503` and for no answer). The
preview is the same fitted submission pretty-printed, the picture written
as its size and the text cut at 20 000 characters on screen.

The screenshot is asked for as the form opens and the form waits up to
30 frames for renderer readback before drawing itself, so the picture is of
the screen and not of the form. A timed-out request is cancelled and its late
answer ignored. PNG encoding and local-record compression run on the compute
pool; encoding does not delay drawing the form. Send waits for record
preparation and, when selected, screenshot preparation. The PNG is at most
1280 pixels wide, smaller until it is under 900 kB, and dropped if it never
is. In a browser the picture is scaled and written by the browser itself
(`report/shot/page.rs`), so the page links no encoder for it.

## Records and direct reports

**A game hosted here, and a client signed in nowhere.** `LocalHost` plays
through `Session::new_recorded`, so a game against the house is recorded
as a hosted engine records one; the host takes the session's lines after
every step (`DuelHost::local_record`, `None` for a networked host) and
`crate::records::LiveRecord` appends each step's lines at once to
`records/` beside the settings, one gzip member per step (members one
after another are one gzip stream, as the engine's record pieces are), so
a crash, which a release build answers with an abort and no `Drop`, loses
at most the step it happened in. At the game's end or when the host is
dropped the file is rewritten as one member, and the oldest past
`bugreport::retention` (20 games, 64 MiB) are deleted. The writer holds an
advisory lock on its file; at start `records::recover` cuts a file a crash
tore in the middle of an append back to its whole lines
(`bugreport::read_back`), removes one with nothing past its header, and
leaves alone a file another running client holds. The crash courier does
not carry the record: a record leaves only with a report it was ticked
for. A page keeps its records in the same names and bounds in its browser's
store (`records/page.rs`; `browser.md` §"In the browser", "What the page keeps"). `gather` packs the record once per opening (`LocalRecord::pack`:
gzip and base64 then, never per keystroke) and the form offers it in a box
ticked at every opening (`ReportForm::opened`; every
box starts ticked and the player takes out what should stay home; a record
always goes through the confirmation), with "Never offer…"
beside it (`RecordConsent::Never`, the one standing answer). The record
never rides under a game id, and `seal` reads its own lines
(`seal_record`), which the gzip would hide. `report::route` picks the
road: the gateway signed in to, else the report address the settings
(`report_url`, `""` = off) or the build (`BAYLEE_REPORT_PUBLIC_URL`, the
official gateway in a release) name, else the feedback service the settings
(`feedback_url`) or the build (`BAYLEE_FEEDBACK_PUBLIC_URL`) name
(`bugreport::report_address`, held to `bugreport::feedback_service`'s rules:
`https`, or `http` to this machine), else none: the form then says it needs a gateway and has no
Send. A direct report goes under `report_device`, a random id made with
the first (`kept_device_id`, `getrandom`), fitted to the service's 1 MiB
(`Submission::sealed_direct`). Direct reports, account-linked bugs and
reports carrying a record first show a confirmation (`form::confirmation`, from
`ReportForm::parts`: where it goes, the words, each ticked part, the
record in the danger colour, the device id); keys do not edit the words
under it, `Esc` goes back, and only "Send now" sends
(`docs/feedback/service.md` §"Straight from a client").

A manual Bug filed through the official gateway while signed in with
an active Central account has a separate account notice. The form shows
the notice below the destination and repeats it at the top of the required
review. Only the reviewed submission sends `bughunter_request_id`, a UUIDv7
outside the diagnostic `client` object. The preview shows the same field.
The client sends no account identifier in the report. The gateway determines
the account from the authenticated session. A change of login invalidates
the review. A failed or ambiguous response keeps the draft's ID for retry
in that session. A valid receipt retires the ID. Guests, direct reports,
other gateways, other topics and automatic crash reports keep the previous
envelope.

Central decides the cutoff for the account counter. New eligible reports
count once from 1 January 2027 at 00:00 in Berlin (31 December 2026 at
23:00 UTC). An earlier submission cannot gain credit by a later retry.
See [reports and crash reports](../privacy.md#reports-and-crash-reports-309-310-314).

Crashes: `report::install_panic_hook`, called by `standalone::run` right
after the store opens, writes `crash-report.json` and chains the previous
hook. It reads a static (`SIGNED_IN_AT`) and nothing from the world. At
start `crash_step` reads the file against `CrashConsent`: ask once, send,
or discard. A send waits for a session at `CrashFile::sends_to`'s gateway
and is tried once per start.

**The text box wraps, and its caret is a bar of its own.** Until then
it was one text node with `▏` spliced in at the caret: neither shipped face
has that glyph, so no caret was drawn, and the node would not shrink below its
widest line, so the text ran out of the box to the right. Now the box
(`form::text_box`) is a paragraph as wide as the box that breaks lines
(`LineBreak::WordOrCharacter`), as three spans (before the selection, the
selection, after it; the last ends in one space nobody sees), with the caret
as an absolute node beside it. The box grows from four lines to ten and
then scrolls (`Overflow::scroll_y`); where it was scrolled is carried across the
rebuild every keystroke makes (`ReportDesk::box_scroll`), and so is whether
the sheet's own scrollbar stood (`ReportDesk::panel_bar`, read by
`scrollbars::BarWasUp`): rebuilt without it, a form taller than its window
laid its rows out a bar's gutter wider for the keystroke's frame and then
jumped back (feedback 01a23646). After layout,
`form::place_the_caret` reads the spans' laid-out runs and asks
`client-core::caretspot` where the caret stands. The answer is the start of the
first run after it, except before a line break: a blank line lays out no run,
so there the caret ends the text before it, or starts the line that text's own
breaks open (`Seam`). Then `caretspot::follow` scrolls the box just far enough
to keep the caret in it. The caret blinks at the lobby's rate and holds still
under `reduce_motion` (`lobby::caret_lit`). The box has no Up/Down: the buffer
moves by character, word and line end only, as it did before.

### The report as one sheet

The form keeps one sheet: the kind (Bug, Improvement, Feedback,
Other), the text, then the attachments behind one disclosure —
**Attachments ▾** with "n of m" beside it, ticked of those this report
has — open until a player closes it, and then closed on this device's
next report too (`ClientSettings.report_attachments_closed`). The count
is redrawn in place with a tick, like the ticks themselves, so a tick
never rebuilds the form. Signed in, a line says where it goes ("Goes to
<gateway> with your session"). "Show what is sent" previews the body,
with image and recording data represented by their sizes.

Category and description have their own headings on larger displays.
The attachment count stays visible while packing runs. A spinner marks
preparation and delivery. A direct submission or a local record first
offers Review with a bounded excerpt and the destination. A status card
above the category shows the outcome. Both sending and receiving a reply
return the sheet to the top once. A valid receipt clears the draft and
offers a button to copy its ID. A refusal or a malformed receipt keeps
the draft. Closing during delivery keeps the same request locked across
reopens. A reply received in the background gets a five-second notice
without the report text, ID or server response. Reopening shows the details.
Reduced motion leaves both indicators and transitions still.

### The report sheet on the kit, and its references

The form in `report/form.rs` uses `shellkit::surfaces::sheet_box_with(Medium)` over the scrim at
`GlobalZIndex(1000)`, the kind a segmented control, the text field
(`report/field.rs`: six lines growing to twelve, two to four on a phone),
one small line under it (`n / 20000 characters · # a card · @ a player`),
the route line, the Attachments disclosure with its attachment boxes (a choice before
sending, not a consent; `docs/privacy.md`), and a
sticky footer: **What is sent** (the body, with the "Always sent" sentence
it replaced in the form), **Copy as text** where a report can go nowhere,
Close and Send (disabled with its reason). The confirmation replaces the
body in the same sheet and gains one line, "2 card references · 1 player
name". It is the one kit sheet sized at the fixed step (`TextSize::L`, the
lobby's `Metrics::of` values) rather than the text step, because it stands
over the table too. Focus starts in the text (`report::REPORT` and
`REPORT_CONFIRM`). A click on a
control leaves typing in the text, Tab moves the ring and then Enter and
Space are the control's (`report::keys`, the kit's `Activated`); a press is
answered by one observer on every entity (`keys::pressed`). Named section
rects stand on the sheet, the disclosure, the record's row and the route
line (`ReportAnchor`; `/state.report.anchors`).

**References.** A run `#` + a letter (or `@` + a character) with the caret
at its end, read off the text after each change and never off a key,
offers suggestions (`client-core::bugreport::refs::trigger`, `best`):
under a pointer a popover under the caret, under a finger a row of chips
under the field. `↑ ↓` move, `Enter` or `Tab` take (`[Name] ` over the
run), `Esc` puts them away and leaves what was typed; the next `Esc` closes
the sheet with the draft kept. At a table `#` offers only the seat's own
view through `PlayerView::identities`, the walk the print table is built
from, never a shared or controlled hand and never a face-down card, its
controller's own included (`refs::zone_of`; the hidden-information test is
`baylee-gamehost`'s `view/tests/report_refs.rs`); away from a table the
compiled pool, loaded on the first `#`, the deck's cards first in the
builder (`report::refs::fill_the_pool`). `@` offers the other seats by
their roster name, or in a room the room's players as the room shows them
(`Name#tag`). A finished reference is a span of the paragraph — a card's
in the accent carrying a `ReportLink`, a player's bold — and hovering a
card's span (a finger holds it 400 ms) shows its printing beside the
pointer (`report::refs::show_the_preview`, at `GlobalZIndex(1002)`: the
table's own preview stands under the sheet). On Send the brackets that
name a candidate become `client.refs` (`docs/feedback/moderation.md`
§"References in the text").
