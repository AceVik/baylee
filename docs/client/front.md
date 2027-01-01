# The sign-in screen

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The scene, form and notices at the front door. **Normative.** **For** players and interface developers.

**In short.** Choose how to enter. The same press must work even when a status update redraws the form. Keep each field and its explanation together.

### The front door stands in a scene

The logo stands in a column centred on the page, and the stage under it is as tall
as its panel, so two panels of different heights would move everything above and
below them on the frame the tree changes. `front::glide_the_stage` holds the stage to
a height that travels between the two on the motion's own curve, and the column
glides with the passage. Under `reduce_motion` it is a cut.

The existing gateway/sign-in forms stand above a sunlit garden city, river,
bridges and mountains: a first glimpse of the future **Baylees World**. This is
background artwork, not a playable world. The approved portrait of petite,
curled-up Baylee sleeps on a separate cloud with garden birds, pigeons and flowers.
Both wordmark and icon include her. Asset provenance, exact generation calls
and photo mapping are in `art/baylee/README.md`.

Press **Control + Shift + H** during sign-in, gateway selection or in the
lobby to see the artwork unobstructed. The same shortcut or Escape returns
to the retained controls and drafts. The 320 ms fade can reverse partway
and respects reduced motion. The cover shares the current animation clock
and textures. It suppresses input to the controls beneath it.

Each scene moves (`vista::loops`, updated). Native builds embed
the first still of the world and tavern. An off-thread decoder test picks a
single video per scene. [The download worker](../../crates/baylee-client-table/src/vista/loops/download.rs)
checks each cached file against an approved SHA-256 digest and length on
every launch. The built-in catalog supplies the minimum revision. With a
provisioned media key, one small anonymous catalog request can also update
the list independently of app releases. A cached movie starts without
waiting for this check. Changes to a running scene are staged for the next
launch. On a cold start, the worker
fetches the login movie first and hands it to playback before fetching
the tavern. Cached files take priority over network requests.
The loader uses anonymous HTTPS GETs to the public
`raw.githubusercontent.com/AceVik/baylee` repository. The first release
has immutable source paths. Later scenes use content-addressed paths on
the dedicated `media-v1` branch. The client never uses a server-supplied URL.
After a failure, later retries run in the background. A stalled request
can delay the arrival screen by at most twelve seconds. Cached movies work
offline. The bundled still remains usable on a fresh offline installation.

On the initial handoff to login, the loading mark follows the laid-out
front-door emblem in logical screen coordinates. The orbit shares its
measured centre. After the rail and captions fade and the mark comes to
rest, the orbit opens to the farthest corner. Only the narrow edge blends
with the loading scene. Inside it, the login and form are already drawn
in their final colours. An absent destination mark keeps the loading mark
still. Reduced motion uses a stationary dissolve without the moving rim.
The transition uses the existing departure time and adds no startup wait.

Desktop uses 3840 × 2160 at 60 fps,
Android and iOS use 1280 × 720 at 30 fps. The `baylee-avif` decoder fills
a lock-free SPSC ring (eight desktop slots, four phone slots) and uploads
via reusable staging buffers as three 8-bit planes into three `R8` textures that
`vista.wesl` turns into colour. The first upload seeds the running and
reference textures from one staging buffer. The ring holds frame zero
until all six textures are ready. A loop plays by the scene's own clock, not by
the renderer's frames. Each scene takes eight seconds at 30, 60 or 120 fps
and decodes nothing under `reduce_motion`, at ambient `Low`, or when the window
is minimized or occluded. Menus run up to `MENU_ACTIVE_FPS` = 120 (capped to the
monitor's refresh rate when known) for `MENU_SMOOTH_SECS` = 3 s after input,
then at `MENU_FILM_FPS` = 60, the desktop loops' own rate (a faster menu drew each
picture twice: a third of the GPU's time at the front door on a 120 Hz display,
`docs/client/perf-client.md`), and after 120 s at 30 fps (visible windows never
drop below 30 fps even when unfocused). A surface shows its matching 3840 × 2160
frame-0 still until the first frame is on the GPU, then the loop comes in
over 0.6 s; an unseen loop parks at once and drops both its decoder and its ring
buffers (`0` bytes held during duels) after 4 s.

A browser plays the same films in the same player: which film, its
approval, clock, pause and fade are `vista::loops`, and only the reel under it
is the page's own (`vista/loops/browser.rs`). The browser's `VideoDecoder` decodes
outside the wasm and off the page's main thread. Each picture is drawn from
where the decoder left it into one RGB texture (`baylee_avif::browser::paint`): the
copy `wgpu` offers takes WebKit 15 ms of the page's one thread for a 2160p
picture, the drawing 1.4 ms, and Firefox refuses it, over which `wgpu` ends the
program. The page tries the drawing once, with four pixels on a device of its
own; a browser that cannot do it keeps the stills. On the game's own device
every picture is drawn inside error scopes, and the still stands until the
device has taken the first decoded one. A refusal, then or later, leaves the
still.

## Preparing a moving background

The page fetches the film from beside itself, behind everything else it loads
(`assets/loops/<SHA-256>.<ending>`, laid out by `cargo dev web-staging` and kept
by the browser for good), or a newer one from the folder signed artwork is
published in, for the next visit (`docs/dev/media.md`). It reads at most the
approved length, and compares length and SHA-256 with the signed catalog before
a byte of the container is read, also when the film comes out of the browser's
store. It takes the 2160p60 film
where the machine decodes AV1 or HEVC in hardware; other machines (there the
browser's software decoder would take the page's own processors), phones and a
machine with 4 GB of memory or less, where the browser tells, take the 720p30
one. What a browser says of its hardware is not always so. When the pictures
are a quarter of a second late for most of three seconds
(`graphics::FilmWindow`), or the page itself cannot keep up under the full film
(`quality::FilmOnly`), the small ones take their place for the session, and a
small one that is late leaves the still. A decoder that gives no picture for
10 s of a page that ran is taken for a lost one (`graphics::FilmSilence`): it
is reopened, and after the third the still stays. A server may say nothing for
30 s at a time while a film is fetched, and is asked three times
(`media::page`). A tab hidden for 4 s gives the decoder and its pictures back. A page opens on
the still at once: a film never holds its loading screen. It fetches none, a
pair being some 33 MB, where the browser saves data or is on a mobile network
(no page learns whether a network is metered), or the system asks for less
motion. There, and where the browser decodes none of them, the stills stand and
*Settings › Graphics* says why under *Background* (`vista::Still`).

[MotionPlayer](../../crates/baylee-avif/src/motion.rs) prefers hardware
AV1, then hardware HEVC, then software AV1. If AV1 hardware fails
during playback, software can resume at the same sample from the
same file. HEVC failure leaves the still visible. Unsupported layouts
such as separate alpha use software. The adapters use VideoToolbox on Apple,
Media Foundation and D3D11 on Windows, MediaCodec on Android 10+ and
system FFmpeg (libavcodec 61–63) with VA-API or CUDA on Linux. Custom
loader or driver paths can disable the Linux adapter. Hardware decode
still involves a transfer of frame planes through host memory.

Before, the client piped 3840 × 2160 RGBA from a player's own `ffmpeg`, which
players do not have (`docs/client/perf-client.md` has both measurements).

`vista.rs` retains two full-screen `UiMaterial` surfaces for front/interior.
`shaders/vista.wesl` fits the world with cover coordinates and supplies slow
cloud haze, warm sun rays and a dark mask following the
form. The lobby shows the tavern; in the windows its home covers, that film
lies inside a larger painting (`docs/client-lobby/home.md` §"The home",
`vista::Inset`). Keep the backdrop still under the pointer. `vista::paint` writes zero into `view.xy` for every
surface, and the picture is fitted without the lean's overscan (zoom 1.0 at
rest). Both loops run at 1.0× wall-clock tempo. The existing
forms, legal footer, QR and authentication logic remain unchanged. Hub panels
leave a 180-pixel strip of sky clear for Baylee and her caption, so their hit
areas cannot cover the cloud at narrow widths or XL text size.

## Entering the scene

While the startup screen is visible, the login scene and its animation
prepare in parallel. Except in a browser the initial reveal waits up to
12 seconds from the start of loading for the first uploaded animation frame.
The window and music can already start during this time. A disabled or
unavailable animation leaves the still visible without that extra wait.
The deadline applies only to initial login, never to joining a table.

A feathered light aperture reveals the lobby after accepted authentication.
The 1.65-second flight gives a pending tavern animation up to 600 ms extra
between 20% and 35% progress, before the aperture opens. The flight keeps
moving and resumes its usual speed as soon as the tavern is ready. Rejected
credentials and offline entry never start that flight. Reduced motion uses
the existing short colour change.

`lobby::memorial` draws the approved cloud as an accessible button. Its portrait
UVs remain fixed; warm contour light and botanical engraving respond to hover
and keyboard focus without a pointer ornament or enlarged hit geometry. The
shader uses the shared virtual clock; its material stays unchanged at rest.
Measured cloud geometry survives shell rebuilds.

Click/Enter opens a parchment remembrance book: the family's approved story,
37 paragraphs in eight chapters, in German and English. Faustina italic ink
sits over stationary paper fibres. On wide screens the scrolling chapter
stands to the left of a fixed gallery. Narrow screens stack the gallery above
the chapter in one scrollable viewport. Chapter controls and Close remain
visible at XL text size. The ten photographs preserve the reading position,
including a scrollbar drag. Preview-only shaders crop around per-photo anchors, round the
corners and add a subtle vignette. Selecting the preview opens its uncropped,
full-resolution photograph. Zoom is bounded from fit to 400%, with bounded drag,
wheel, explicit buttons and Fit. Full copies are loaded on demand and contain no
capture/location metadata. Originals are not retouched. No album request uses a network.

Left/Right turns photos; over the chapter row it selects chapters instead.
Alt+Left/Right changes chapters without wrapping. PageUp/PageDown scroll the
text; Home/End and Up/Down scroll when the reading column has focus. In the
viewer, +/− zoom and 0 fits. Escape closes the viewer first and restores the
preview focus, then closes the book and restores the cloud. Initial focus enters
the modal; sign-in fields cannot reclaim it. The family-approved chapter-six
wording says the tumour grew larger and wept increasingly, without rupture imagery.

A finite leaf animation retains its origin, old scroll and progress through
rapid reversals. The modal, photo frame and reading viewport stay mounted while
turning pages. Each image stays visible until its replacement loads, and the
lightbox fits the incoming image before layout. Reduced motion immediately
settles the paper and the modal entrance. The approved cloud decorates
the book header without inheriting hover from behind the modal.

`VistaArt` keeps the world, cloud and title logo resident for the startup curtain.
A missing image uses the existing asset failure path. Ambient low quality and
`reduce_motion` freeze the sky, cloud and breathing; focus feedback remains static.
No offscreen buffer, per-frame entity spawning or card-art sampling is involved.
The city is a generated raster with shader layers, not geometrically modelled.

### The front door's faces, on the kit

The account card shows **one face at a time** (`lobby/front/faces.rs`;
`client-core::lobby::Face`): **sign in** (username, password, Sign in, then
Create account and Play as guest under a rule), **create an account**
(username and display name, the password twice, Create account) and **play
as a guest** (a display name, Play as guest); a guest this device keeps
plays at once from the sign-in face ("Continue as Guest#0013"). `‹ Back` and
Esc go back a face, and from the sign-in face back to the gateway picker.
The faces ride the existing carousel (the guest's is the create face's other
side) and the passage.

Who may make an account is the gateway's `registration`, which the client
reads from `GET /auth/config`: `open` or `off`, read by
`Registration::read`. A gateway from
before the word sends only `registration_enabled`, and that flag also
decides for a word this client does not know. An older gateway's `invite`,
from the time a key was needed, is such a word: the client offers what the
flag and the gateway's other fields say, sends no key with a new account or
guest, and says a refusal from that gateway as the gateway's own sentence
(`a_gateway_s_own_sentence_is_said_as_the_gateway_s`).

**One input per line.** Keep the named action and the link to the
other form below the fields. Put status and compatibility marks together
on the left of the gateway tile with equal padding on both sides.
The card is
720 × the text step wide on a desktop (it was 600), and the create and
guest faces stand every field on its own line, the caption above its box,
on every class but a phone, whose form still sets two to a row so it ends
above the keyboard. A second face's head wraps rather than cuts:
`‹ Back` and the title on one line, the gateway's chip at the right end of
it, or on a line of its own when the three do not fit. A front door taller
than its window scrolls, and a bar overlaid at its right edge says so
(`scrollbars::attach_overlay`, `OnlyWhenNeeded`, so showing it never shifts the
centred column sideways).
Every list that runs over has one, at its right edge where the client's
other bars stand: Play's deck picker (Change deck) is a sheet whose body is
a `Scrollable` with its bar (`surfaces::sheet_box_listed`). Keep the room scrollbar below the header.
A chair uses the same deck sheet as Play and Ranked (`docs/client-lobby/teams.md` §"Several decks
for an AI").

## One click is one press
A press on a button while a field held the caret moved the kit's focus
onto the button, which parked the caret, which rebuilt the face before the
button came up; bevy's `Click` goes only to the entity pressed, so the
first click was lost. The same happens wherever a panel is drawn anew while a
button is down: news of the room under its open menu, an unread line on the
chat's tabs, a toast. The lobby alone has some hundred such places, so none
of them is asked to wait for the pointer. One rule holds for all
(`ui_button::redrawn`): **a control is what it does, not the entity that
draws it.** What a press began on is remembered by the control's own action
component, and a release over a control with the equal component is a click
on that one: a real `PointerClick`, raised once, so every reader hears it
(the lobby's `clicks`, `ui_button::Clicks`, observers). A release beside it,
or over a control that by now does something else, is no click. A click bevy
sends to the entity that is gone is told apart from a click on nothing
(`Clicked::stale`), so it closes no menu. An action joins by deriving
`PartialEq`: `ui_button::Clicks<T>` registers what it reads, and a reader of
its own says `ui_button::know::<T>(world)`. The table's own questions are
not registered on purpose: a *Pass* drawn anew between press and release
answers another question than the one that was pressed.

The first press of a finger after a mouse is the other half: it changes
`InputClass`, by which controls are measured, and so redrew the very tray it
was on. The class changes only once nothing is down any more
(`kit::hands::follow_the_input`), so no reader has to hold it back itself.

**Keys.** Each face is built from its `TabOrder` (`lobby/front/keys.rs`)
and walked by the kit's walker. The fields stay the lobby's own editor (a
`TextBuffer` with its caret, masking, paste and the browser's `<input>`);
their boxes carry a `Stop` and a `LobbyField`, and the bridge keeps the two
notions of focus one: focus walked onto a field takes the caret there,
focus on a control **parks** the caret (`Lobby::park_caret`; a letter typed
goes nowhere), and the lobby placing its caret moves the kit's focus. Enter
on a focused control is its press through the same door a click takes
(`clicks::run`); the lobby's keyboard reads its keys before the walker, so
an Enter that opens a face is not also that face's submit. A stop the
rebuilt tree draws anew keeps the focus (`shellkit::focus::Remembered`),
including after `bevy_input_focus` clears the focus of a despawned entity.

**Around the card**, on mist plates (no text on the painting without one):
the tagline, the **text row** (the languages as one radio group, the music,
Settings, Play offline, About; a phone stands it as a column beside the
card), under it **this client's build** on a line of its own (`door::
version_line`; the whole build on Wide and Vast, the version below), and the **colophon**: on Wide and Vast the Fan Content notice
word for word and Scryfall's credit set as a short centred paragraph
(`door::full`, about two lines of the notice at 1920), with two **corner
tiles** (`door::corner_tiles`), each one control
stacked the same way — its QR code, its label, its address — whose press
anywhere opens the address in the system browser (kit hover and press,
the hand; `source::address_of` is the one hook both go through): top left
the source offer ("Source code (AGPL-3.0)" over the address), top right
the community's Discord ("Community on Discord" over
`source::DISCORD_URL`). Only the Discord tile beckons: a one-second glow
of the accent (`BoxShadow`, `door::beckon`) about four seconds after the
door stands and every 24 s after, writing nothing between pulses and
nothing at all under `reduce_motion`; on the smaller
classes the one-line colophon, whose notice and Source open the **About**
sheet (every colophon sentence in full, the licence, the source as text,
link and code, the third-party licences). See [the required notices](../history/2026-10-01-legal.md#the-front-doors-notices-wp1-2026-10-07).
Caps Lock is inferred from a letter's
case against Shift and said under the password being typed.

**Donations at the front door** (`front::donate`; [donation rules](../history/2026-11-legal.md#donations--18-november-2026)): at the top left
of the sign-in screen, mirroring the corner cluster at the top right (where the public
ladder's trophy now stands, out of the community's row), a button in the
cluster's style with a rose heart. It draws the eye by light and colour only:
the kit's sheen on its face and the heart's colour breathing every 2.4 s
(`donate::beat`, a colour write only, still under `reduce_motion`); it never
changes its size or place. Once Central has said a figure (`PublicFunding`,
read without an account by `baylee_account::funding_read` when the door
stands and every ten minutes, on a thread of its own), a mist plate under it
holds the month's bar and "184 € of 800 € a month"; before that there is no
bar of nothing. Its press opens a glass sheet (`door::glass_head`, the
community dialog's head): the goal and how much of it is covered as one bar
with a part per platform, who is counted and which platform is not yet, what
the money pays for, the three places to give side by side with their codes
and buttons (`client_core::funding::Platform`, the addresses of
`.github/FUNDING.yml`), and that a donation buys nothing and is not
tax-deductible. No donor is named; the Fan Content notice is not part of it.

**The kit answers the pointer**. Every control the
kit draws lightens and lifts under a hover and gives and darkens under a
press, over about 120 ms (`ambience::feel`; a face behind its hit area,
`Pickable::IGNORE`, answers its hit area's interaction); a ghost, a tab and
an unchosen segment rise out of nothing to `tokens::HOVER`. A toggle's
knob slides and its track eases from `TRACK_OFF` to the accent over about
180 ms, from where the toggle under the same stop last stood
(`controls::ToggleShown`), so the rebuild a press makes does not end the
motion. A primary button wears a quiet light from its top edge and, while
hovered, a soft band sweeping across it (`shellkit::sheen`,
`kit_sheen.wesl`, uniforms only): at rest the shader reads no clock and the
material is written only while the pointer's warmth changes. The pointer
is a hand over everything a click acts on and over everything that shows
something when it is pointed at (a person, a card's name, a tooltip, a card
at the table; owner, 01.01.2027), a text bar over a field, a double arrow over
an edge that can be pulled, the arrow over a control that is off (`cursor`,
over the words of `shellkit::pointer`). `reduce_motion` changes every state at once and holds the sheen's
band still. A key cap stands `controls::cap_gap` (10 × the step, never
under 8 px) after its label. The settings search is a lobby field
(`Field::SettingsSearch`) with the username's caret, selection and keys.

## Accepting the terms

**The terms sheet** (WG-1; `client-core::terms`, `lobby/front/terms.rs`):
modal over whatever the sign-in led to, its own `TabOrder` (text,
Decline, Later, Accept). It is the kit's dialog (`surfaces::dialog`, the
head band with its badge, title and version line, no close) with the text
as a scroller of its own in the body, and a foot of its own
(`front::terms::foot`): Decline stands apart on the left, Later and the
primary together on the right, each as wide as its words, never the kit's
equal shares, which cut a label of 38 characters at its face. The dialog is wide enough for all three German answers to stand
on one row on desktop; where a narrower viewport is too short, `WrapReverse`
keeps the primary on the upper line and puts Decline under the ways on. **Later** signs an account out with nothing
accepted (replacing the 14.10 rule of no such button); a
guest has none. On a gateway's terms with a session at Central it leaves that
gateway alone, and says so ("Later (leave this gateway)"). A Baylee account's Decline deletes only its data on this
gateway ("Delete my data on this gateway", no password), and Baylee Central's
own terms offer accept and later only. Under a gateway's terms the sheet adds
the client's own chat note inside the text to read. Accept waits until the end of the text has
been in view (scroll, `End`, `Space`/`PageDown`, or a text that fits); Enter
in the text accepts once it may. **Escape never signs out or accepts**: it
returns focus to the text, or to Retry after a failed fetch.
**Decline and delete account** ("Ablehnen
und Account löschen"; for a Baylee account "Delete my data on this gateway"),
drawn while the text is up (not on a sheet still loading or failed), opens
the account deletion's own confirmation (#292, `confirm::draw_deletion`) over
the sheet: the password again for a local account, nothing for a guest or a
Baylee account, the same `DELETE /account`, the same limiter. That confirmation holds the keyboard (its box, Enter, Esc as
Cancel, Tab); no stop of the sheet keeps focus under it, and cancelled,
focus is back on Decline. Deleted, the session ends and the front door
shows. The text is asked for in the
interface's language (`GET /terms?lang=`, `terms::url`), and asked again
when the language is switched while the sheet is up (`Terms::relang`,
`front::terms::follow_the_language`): the text on it stays until the new
one comes, an answer to the language left behind is dropped, and the new
text is read to its end again. `docs/protocol/accounts.md` §"Terms of use"
has the wire.
