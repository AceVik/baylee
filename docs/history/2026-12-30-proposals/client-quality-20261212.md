# Client quality pass, 12 December 2026

The reference client is `4083ae3c3`, Bevy 0.20.1. Compare changes against
that build and then against the most recent good checkpoint on the same
machine. The first deliverables are reliable recovery, correct choices and
a working browser build. Visual changes follow the checks they need.

## Execution order

| Pass | First work | Evidence needed to move on |
| --- | --- | --- |
| A | Restore the WebAssembly build, package and open the local release | Compile result, first usable frame or the precise next blocker, initial transfer size |
| B | Verify connection and clock messages, then targeting | Deterministic two-seat fixture, exact object and clock assertions |
| C | Finish the remaining issue checks and keyboard coverage | A result for each scenario and before/after captures for changed interactions |
| D | Share shader functions, try one UI composition and split Fluent resources | Independent parity checks and a measured decision for each experiment |
| E | Polish the lobby and stack, repeat the browser and device tests | Visual review, performance comparison and list of deferred work |

Use the numbered sections below as work notes. While the browser release
builds, prepare the seat fixtures and inspect existing tests. Run one Cargo
gate at a time. If an issue turns out to need another project, keep the
smallest failing case and continue the independent work. Reserve the last
pass for verification before starting another large feature.

## Scope and dependencies

- Work locally with fixtures, isolated profiles, test services and recorded
  states. Do not start a live ranked game, submit reports from tests, edit
  Central triage, or deploy. Keep private data out of fixtures and Git.
- The parallel mana project owns source selection, planning, inference,
  payment state and its controls. Leave those files, model assets and
  dependencies alone. Coordinate before touching shared presentation code.
  Supply synthetic cases for preserving the only source of a follow-up
  colour and for casting at an alternative cost. Preview and commit should
  agree on the same draft. Check that the client can still build for wasm
  with the agreed fallback when the native model is unavailable.
- A rule, authority or protocol discrepancy gets a reproducer and a separate
  handoff. Keep the client's decisions limited to its seat view. A choice
  with incomplete context must stay honest about what is known.

## 1. Establish evidence and address failures

This queue contains hypotheses from earlier builds. Reproduce each on the
current branch before treating it as an open defect. Track outcomes as
reproduced, fixed and retested, already covered, or blocked with a reason.
Keep the link between a private report and its synthetic test out of Git.

| Order | Scenario | Acceptance check |
| --- | --- | --- |
| 1 | Only one seat loses the host, both lose it, or a stale view arrives after reconnect | Local loss, confirmed pause, disputed match and final result have distinct messages. Never claim a clock is paused from local loss alone. Recover or show the next safe action. Reject stale updates and never resubmit a decision twice. |
| 2 | Target a land beside another land while the viewport changes | The visual hit, touch hit, pointer hit and Dev-Control target agree on the object. Repeat at fractional display scales, with a stack and after a camera move. |
| 3 | Order three simultaneous triggers or choose a stack target with the side panel open | The panel stays centred in the safe viewport from its first visible frame. Exercise both panel states and compact layouts. Check the existing centring fixes first. |
| 4 | Choose between two additional costs | Show both concrete choices in German and English when the public source and cost index identify them. Verify both actions and fallback. Check the existing seat description logic before adding another parser. |
| 5 | Restore a singleton deck after catalogue load and show a long implementation warning | Test format legality separately from card coverage. The warnings and primary action stay readable and reachable for long translations and repeated card names. |
| 6 | Open report attachments, scroll to the end and submit to a stub | Success remains visible above the fold. A failed submission preserves the draft and allows retry. Verify the existing footer change before editing. |
| 7 | Equip a mat and enter the table before the image arrives | Verify the existing refresh path on late success, cache hit, resource failure and a subsequent deck change. |
| 8 | Check opening mulligan guidance and a missing counter after exile | Cross-check the guide with the authoritative format definition. Compare model and rendered counter in a fixture and route any rules defect separately. |

Start with `baylee-client-table/src/net.rs`, `net/replica.rs` and
`baylee-client-core/src/interaction/headline.rs`. Capture an initial hold
without a view and a disconnect after an acknowledged view separately.
Simulate time in tests. A user should never have to wait out a real clock.

## 2. Browser and input

**First blocker at the reference commit.** `cargo dev gate wasm` exits 101
with 19 E0433 diagnostics in `baylee-client-table`. Its `lib.rs` excludes
`rank_art` from wasm, while the duel plugin, cosmetics and HUD still use
it. Check module visibility and plugin registration together. Keep shared
rank metadata and table presentation available without pulling every
native gallery painting into the initial download. Measure the actual
bundle and verify a populated seat and a seat without a rank. The failed
check has not yet reached every downstream crate.

1. Establish the compile baseline with `cargo dev gate wasm`. Build the
   real client from `crates/baylee-client` with
   `trunk build index.html --release --locked --public-url /play/`.
   Check the served path, CSP, MIME types, hashed assets, fonts, cards and
   audio activation. Keep compiler, packaging and actual rendering results
   separate. Use the existing `play_caddy` tests.
2. Run the same short path on the locally installed Chrome, Safari and
   Firefox. Record version and WebGPU adapter availability. Verify first
   draw, lobby, deck preview, dialog, resize, zoom, background tab and
   resume. Check the existing unsupported-device message and recovery from
   a failed asset load. Decide on any additional renderer only after this
   compatibility matrix. No weakening CSP or browser protections.
3. Give chat, report composition and deck input a common focus contract.
   One active editor owns composition, paste, selection and dismissal.
   Check multiline text, emoji, German characters, field switching and
   closing a dialog while typing. A tap inside the top dialog must never
   activate the table below. Preserve drafts and avoid accidental sends.
4. Compare cold and warm starts, bytes actually transferred, time until a
   usable lobby, p50/p95/p99 frame times, memory after repeated navigation,
   idle cost and resume spikes. Use three matched runs with a fixed scene,
   resolution, graphics settings and warm-up. Measure separately from image
   capture. Where counters are unavailable, record that limitation.

## 3. Bevy 0.20 and reuse

Use the [Bevy 0.20 changes](https://bevy.org/news/bevy-0-20/) and the
locked source as references. Isolate each experiment in a small commit.

- **WESL.** The client already has 44 WESL sources. Follow the existing
  `noise`, `shell_common` and `card_common` imports. Start with rounded
  rectangles and integer hashing in the two Advent shaders. Preserve their
  different coordinate offsets (4096 and 8192). The gallery's separate
  `finish.wgsl` is also embedded as a WESL module. Preserve both consumers.
  Validate actual import resolution, native
  and WebGPU output, and paused reference images. Keep bindings and colour
  spaces stable. Check material counts and GPU time before claiming a win.
- **BSN.** Pilot an in-Rust `bsn!` scene for a small static group such as
  the icon, title and explanation of an empty state. Compare with the
  existing kit for feature cost, wasm size, rebuild cost, focus and picking.
  Use the existing Rust state for behaviour. Keep the simpler version if
  the extra dependency does not pay for itself.
- **Overlay placement.** Prototype `FixedNode` where parent clipping or
  transforms currently force manual repositioning. Test safe edges, keyboard
  lift, z-order, pointer blocking and reduced motion. A viewport-relative
  element needs its own safe-area policy.
- **Typography.** Try `InlineImage` and `InlineBox` for text with icons,
  checking line breaks, baseline and accessible names. Keep the existing
  theme and input semantics. Use seeded schedule randomization only in
  diagnostic builds to reproduce ordering-dependent UI failures.

Treat every imported deck, URL, assistant suggestion and report as untrusted
input. Preserve the existing review step and origin restrictions, bound work
on large inputs, and test malformed and cancelled imports with local data.
Check that private card data and credentials stay out of logs, captures and
browser storage. Use only public information for stack links and previews.

## 4. Fluent and file boundaries

The English and German interface tables each have 4,058 messages. Preserve
the four existing enum APIs, the English documentation, argument order,
plural selectors, fallback and any observable enum ordering. First add
support for deterministic fragments in `baylee-client-core/build.rs`.
Test missing, duplicated, misplaced and malformed entries, including
language-specific arguments. Compare a before/after manifest of IDs,
arguments and rendered samples. Split source files in a separate commit and
update the local documentation and any tools that read them.

Start with one paired domain in both languages. Continue by ownership
such as navigation, sign-in, lobby, ranked, table setup, deck editor, import,
decisions, settings, feedback, Tower and rewards. Use the same relative
paths in each language. Keep short coherent tables intact. Consolidate only
messages with the same meaning and translation contract. A Rust migration
should move parsed entries with their comments and multiline values.

Split large modules as they are touched. First move the file to its module
directory without behaviour changes, then extract by responsibility and
move tests beside the code. Start with a used part of `controls.rs`,
`surfaces.rs`, `lobby/decks.rs` or `social/drawer.rs`. Prefer one concept per
file. Avoid large unrelated renames during the parallel integration.

## 5. Visible improvements and checkpoints

Use the repaired components in one real flow at a time. First remove empty
chrome from the offline lobby and keep the tavern visible behind a compact
readable hint. Then improve stack source and target links, status cues,
animation and touch details. Follow with the game history, deck statistics,
replay and optional effects as separate features. Keep card art unlit,
honour reduced motion and provide equivalent non-hover interactions.

For each change, keep one short record with the scenario, expected result,
before and after evidence, tests, remaining risk and commit. Reuse fixtures
and compiled binaries. Run relevant Rust tests first, then inspect the
rendered flow, adjust and repeat. Check 1280 × 720, a larger desktop,
a compact landscape phone and a cutout or foldable as appropriate. Start
only one simulator at a time and verify shutdown. Use isolated local data.
Rebuild browser and mobile targets at relevant checkpoints. Run formatting,
Clippy and the [required gates](../../dev/commands.md) before landing. Keep
branch checkpoints small and recoverable. If time is short, finish the
current fix with evidence and report the remaining queue explicitly.
