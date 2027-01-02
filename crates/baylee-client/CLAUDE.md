# Client rules

[What the client draws](../../docs/client.md) and its [subject index](../../docs/client/README.md)
are normative. Read the page for the surface you change. Cite a section with
the page that owns it. These rules also apply to the table and client core.

## Boundaries and frames

- Put decisions that need no window in `baylee-client-core`. Share controls,
  fonts, metrics and motion through `baylee-client-kit`. The table owns the
  HUD, table input, host adapters and rendering. The app installs the table
  and supplies outside state through `outside`. Never import the app from the
  table. Keep test support and dev-control out of shipped builds.
- Parse desktop arguments in `src/started/arguments.rs` before opening a
  window. Reject unknown arguments. See [launch](../../docs/client/start.md).
- Measure a fixed scene before changing frame or shader costs. Use `/perf`,
  `/hide`, `/allocs` and `/changed` as described in [measurement](../../docs/client/perf-client.md)
  and [the harness](../../docs/dev/e2e.md). Compare before writing Bevy state.
  Keep idle UI and materials unchanged. Use the shader clock for animation.
- Let `graphics.rs` and `quality.rs` pace the device. Respect the preset,
  monitor, film and focus. Menus allow up to 120 fps, then at most 60 after
  3 s. After 120 s idle use 30 for menus and the rest limit for the table.
  Keep the visible cap at least 30 even unfocused. Pause hidden windows.
- Preload UI images. Order dressing before layout and picking, measure after
  layout and hide overlays until measured. Keep modal surfaces pickable and
  block tooltips underneath. A redraw between press and release preserves
  the action. See [press handling](../../docs/client/front.md#one-click-is-one-press).

## Hosts and recovery

- Poll `DuelHost` without blocking. Local games are untimed. Use an engine
  process on desktop and the embedded adapter in the browser and on mobile.
  Native launches can take a `SeatTicket`. The browser enters through the lobby.
- Follow `link()`. Redial on `Down`, wait on `Connecting` and let Central
  recover `RankedHold`. Both `Refused` and `Closed` are final. Resume input
  only on a fresh view. Report exhausted retries as `Unreachable`. A refused
  action keeps the player at the table.
- Use `Retry::exhausted`. Back off from 0.5 s to 15 s, with at least 12
  attempts. For a finite window wait `max(window, 300 s) + 300 s`. A missing
  table or four refused tickets leaves just the window. Change the banner
  at 8 s or the window, whichever comes first. Never claim a handover.
  Keep unknown and unlimited windows distinct. Say sign-in ended only if
  every attempt was refused. See [hosts](../../docs/client/hosts.md).
- Keep secrets out of `resume.json`. Use the relaunch pipe, reclaim a hosted
  chair and pass a kept local record through `host::install_resumed`. Check
  its hash before showing the game. Keep update progress out of menu rebuilds.
  See [restart](../../docs/client/restart.md) and [updates](../../docs/client/update.md).
- A [replay](../../docs/client/replay.md) jump clears derived state and the
  log, places the scene immediately and plays no cue.

## Lobby and decks

- Use the gateway's game types, compatible modes and seat bounds. An
  immediate AI game orders its engine at creation. A [room](../../docs/client/room.md)
  can open and admit players without decks. It orders an engine on Start.
  Players choose their own decks. The host can choose for unclaimed or AI
  chairs and makes the one shared choice in Same deck. Other humans press
  Ready. The host presses Start. Recheck readiness after changes.
- Show public handles. Keep gateway tags separate from verified account
  identities for social features and portraits. List waiting games first,
  then newest, breaking ties by ID. Track the player's seats across pages.
- Size both shell and table. `Frame::classify` uses raw height below 500 for
  Phone, then effective widths below 760, 1180 and 2560 for Compact, Narrow
  and Wide, then Vast. `Metrics::of` is width only.
- Build from every real card. One that no game takes yet wears the red mark
  (`shellkit::waiting`, `docs/client/decks.md` §"Cards nobody can play yet"). Separate save errors from legality advice.
  Preserve sideboards and print choices. Keep one save in flight and replace
  the waiting save with the latest edit. Group history by visit. Give drag
  actions buttons and keys. See [decks](../../docs/client/decks.md) and
  [editing](../../docs/client/editor.md).
- Prioritise requested [pictures](../../docs/client/images.md). Respect memory
  budgets and pauses. Run background fill only on eligible desktops.
  Draw mana through `manapip` and the kit's `manaui`.

## Drawing the table

- Keep the table unlit with `Tonemapping::Linear`. Adventure has its own
  camera. `table::sync_scene` sets motion targets and `table::glide` moves
  the pieces. Project with the current lens. A visit moves the camera.
- Generate [table materials](../../docs/client/table.md) without sprites or
  textures except for approved playmats and sleeves with their media, and
  the landscapes and passages of Planechase worlds. Keep shader calculations
  and CPU comparisons together. Include the combat band in the mat height.
- Size the central dial with `dial::scale_for`. Read the local hour through
  `wallclock`. Sky transitions take 6 s for preferences and 1.2 s for rules
  day or night. Reduced motion switches immediately. At three seats in a
  free-for-all, compare round and shaped fits under `ROUND_COST` for automatic
  layout. Honour explicit [arrangements](../../docs/client/arrangements.md).
- Keep at least two thirds of each upright card visible, then scroll the
  [row](../../docs/client/rows.md). Keep attachments with their host. Light
  offers on the felt. Keep lasting borders off prints. Allow only the approved
  finish, passing light and temporary states on the card material.
- The label strip follows the art seam. Append marks in GPU and atlas order
  and include them in `ObjectSummaryKey`. The chip shows net counter power
  and toughness. Name other counters in hints or labels. Charge has a battery
  mark and lore can take the plate.
- Keep plates beside the printed box, on the visible part of their own card
  in a fan or upright below a tapped card. Omit a plate that cannot fit.
  Keep counts outside the print unless the battlefield figures fall below
  10 interface pixels. Then use only that card's upper right corner within
  [the image limits](../../docs/legal/images.md). See [marks](../../docs/client/marks.md).
- Keep the seat plate and steps aligned, centre the emblems and leave room
  for clocks and touch details. Use compact phone layouts. `Shelf::presentation`
  probes density. Use `attached::spawn` except for the tiny Mark fallback.
  Emperor stays attached. Track all [bar](../../docs/client/bar.md) inputs
  in `BarRevision`. Update clock readings separately.

## Choosing and reading

- Answer only current `LegalActions`. Recheck before sending. Use `Duel::actor`
  for a controlled player's resources and keep `view.seat` for this chair.
  Pair [combat](../../docs/client/combat.md) through `attack::aim` and shared
  assignments. Draw lines from live transforms. Dice show the logged result.
- One ability may fire, arm or edit a payment. For several, show the
  [sheet](../../docs/client/abilities.md) beside the card with cost, printed
  sentence and key. Never invent a sentence. Use the rules face and line
  for [stack text](../../docs/client/sentences.md). Keep full text readable.
- The ordinary [planner](../../docs/client/mana.md) avoids life. Only
  `plan_with_life` and its earmarked variant may propose the fewest two-life
  substitutions when mana fails. Respect explicit choices and restrictions.
  Use one [draft](../../docs/client/payment.md) for arming and payment windows.
  A tap edit spends nothing. Confirm only the price shown. Ask again for
  increases, keep a refused draft and send a window's payment together.
- Put floating mana by the plate and the cost on the pay row. Reserve 150 px
  in the roster from width 1000. Keep the two account switches and the hidden
  Traitor's per-game reveal stop. Hold the offer while a finger decides.
- `ledge::tray` opens `hud::tray`. Back, Escape or an outside press closes a
  look or folds a question. Reopen it once in the last ten seconds. Decline
  and submit through the guard. Put-away travels to the button, an answer
  closes in place. Animate placement, keep the tray's own veil and offer
  controls for dragging. See [zones](../../docs/client/zones.md).
- Link only identified log cards. Rebuild Seen silently from history.
  Queue up to six [reveals](../../docs/client/reveals.md) of known cards or
  registry tokens without duplicating questions. Preserve the fold and
  reading position across a question. Respect each side's size and notebook
  choices. Done, cross, Escape or a down swipe dismisses one. Done with all
  clears the queue. Never time them out.

## Media, input and words

- Sign-in shows the sunlit garden city and leads to the tavern. Keep approved
  native stills, the browser decoder and reduced motion. Check loops against
  the signed catalog, length and digest. Follow the [media runbook](../../docs/dev/media.md).
- Use one recorded [soundtrack](../../docs/client/sound.md) with scene and
  seasonal lists. The browser fetches recordings after input. Keep the shared
  effects cache, source and edit list, counted cues, volume and background mute.
- Use Alegreya Sans for the interface and Faustina for card text. Pass nominal
  sizes (scales 1.32 and 1.21). Remeasure when fonts change.
- Resolve actions through table `keys.rs`, shell character chords, contextual
  shortcuts and controller `padmap`/`pad.rs`. Respect text focus. Controller
  Accept must never silently pass priority. In `src/settingsui/` separate
  account bindings and automation from device preferences and per-game stops.
- Keep seat profiles local. Send a new key to `baylee-seat key set` on stdin
  and never read it back. Pair agents over [MCP](../../docs/client/client-mcp.md).
- Add Fluent messages in every `baylee-client-core/locales/<lang>/` and append
  IDs to the matching order file. `build.rs` generates the enums. Run
  `every_language_says_every_phrase_with_the_same_arguments`. Use `Refusal::Said`
  for local phrases and `server_message` for `Verbatim`. Translate known errors
  and preserve unfamiliar diagnostics. See [words](../../docs/client/words.md).

## Tests

Exercise wire data through `poll_host` or `receive_view`, `receive_choice` and
`rebuild_board`. Test systems together and check a second idle frame. Project
camera corners forwards, check meshes and bound brightness both ways. Test
visible controls end to end across window sizes and text steps.
