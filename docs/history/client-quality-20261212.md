# Client handoff, 12–13 December 2026

Branch `codex/table-presentation`. The reference for the [work plan](../proposals/client-quality-20261212.md) is `4083ae3c3`, after the previous phone and lobby work. The upstream base was `0db895b38`. There are 51 earlier commits between those two points. No merge or deployment was performed.

## Picking the changes

Run `git fetch origin codex/table-presentation` first. Choose one of these ranges on a clean destination with the corresponding base. Both commands omit this handoff. The first includes the plan in `af84627ab`.

| Destination already contains | Command |
| --- | --- |
| The earlier client work through `4083ae3c3` | `git cherry-pick 4083ae3c3..6030aa99e` |
| Only the upstream base `0db895b38`, and the earlier client work is wanted too | `git cherry-pick 0db895b38..6030aa99e` |

### Earlier work on the same branch

These ranges include the first 51 commits. They are consecutive checkpoints in one dependency chain. Skip this section on a branch that already contains `4083ae3c3`.

| Range | Commits | Main changes |
| --- | ---: | --- |
| `0db895b38..379a325c5` | 12 | Table HUD, choices, rank artwork, cosmetics, seat overlays |
| `379a325c5..54ea78338` | 13 | Advent, search, reports, deck import, lobby and table creation |
| `54ea78338..9814001a4` | 9 | Waiting room, seats, teams and reviewed host actions |
| `9814001a4..4083ae3c3` | 17 | Dependencies, Central SDK, chat, mobile layout, playback and keyboards |

### By topic

For selected topics the table below starts from `4083ae3c3`. Apply each row **in the order shown**, skipping any commits already present. The last column records direct patch checks on the upstream base. Supply the listed hashes as arguments to `git cherry-pick`. “Applies” means a direct patch check using a temporary Git index and full binary diffs without three-way fallback. Builds and tests cover the combined branch. A clean patch alone does not establish that an isolated subset will compile.

| Topic | Ordered commits | On `0db895b38` |
| --- | --- | --- |
| WebAssembly rank art, path handling and deferred paintings | `b1917a10d c3446bc77 5273c91ee 4d689cdbe 9f7059a0d` | Needs earlier rank and plugin changes |
| Bevy error policy and localized web recovery | `f07c3704d eb153f21c` | Applies |
| Safari single download with integrity | `9aa5656a4` after web recovery | Applies with web recovery |
| Immutable caching for Trunk hashes | `95a8268c3` | Applies separately. Changes the example Caddy config only. No server update |
| Browser input methods | `bce4ca749 49fbbb823` | Applies |
| Advent shader helpers and image worker | `7fcd86e8c 8b4827c5e` | Shader applies directly. The worker needs earlier cosmetics work. Git’s three-way merge also accepts `9ce311e16 8b4827c5e` on this base |
| Dev-Control card picking | `643ca32ba a560ae6e2 db554a983 1072e3f91` | Applies. Keep both move commits |
| English/German baseline, connection clock and concrete additional costs | `5279d3992 e86b93dae 9a6dcaa0c f27083747 3328b638f f8f0dc633 32b13d5f9` | Lazy parsing alone applies directly. Earlier lobby and chat messages are needed for the split |
| Offline hint | `97f4d358d cf4660bb6` after the languages | Use the client branch |
| Language selection from Dev-Control | `8b0172090` after the languages | Use the client branch |
| Highlander, saved variants and deck reset | `666432947 7e96e79f6 13ce290fa 8ba317a24 7af00db5b` | Applies directly. The first commit also applies alone |

### Eleven languages

This sequence of 38 patches also applies on its own to `4083ae3c3`. The interface catalogues include the clock and cost messages. For the complete set from the reference, use these commands **instead of** the English/German row above. Keep the range command separate so its excluded ancestor does not drop earlier arguments. The nine translation commits appear in the order French, Spanish, Italian, Brazilian Portuguese, Simplified Chinese, Korean, Japanese, Russian and Traditional Chinese. Regional fonts follow them. `b699e8d06` exposes the full set in the picker.

```sh
git cherry-pick 5279d3992 e86b93dae 9a6dcaa0c f27083747 77ccd1be0
git cherry-pick 3328b638f ddf96e2fb aabed94d9 f8f0dc633
git cherry-pick 5273c91ee..4a6ac1973
git cherry-pick bc899113d 13e01c1b0 03e84753f 1f406bde4 b699e8d06
git cherry-pick 3c6ec7752 32b13d5f9 97f62499b 1b4677ec1 509f80e95
git cherry-pick b13adafcd eb9efe1a8 030282cf9 f67642462 b94dc79e6 baf9ff9a1
git cherry-pick a39d6fcc3 86e916277 6030aa99e
```

The last three commits map the display language to the requested printing, extend the four regional fonts to cover catalogue type names and share fallback text across the deck editor, table and reports. The dictionary feature in `baf9ff9a1` depends on the earlier font notes. The browser's pre-client messages are in the web recovery pair. Pick that pair too for a localized loading and retry screen. The 52 Fluent fragments per language cover 4,077 interface, 349 chat, 181 server and 78 replay messages. [Translation notes](../translations.md) describe the font subsets and their coverage test. External card text, character names outside the subsets and bilingual content supplied by other services have separate coverage. The interface uses the same keys in all eleven languages. Some named tokens and the Tower's curated print pairs have only English and German data. The assistant service also has its own language contract. A native-speaker terminology pass would still be useful, especially for inflected game prompts.

## Patch verification

All 64 patches from `4083ae3c3` and all 115 from `0db895b38` replayed into the tree of `6030aa99e` (`bdf294119c9e938f07db72aa94c3c63f9769ae6e`). A third independent replay grouped the 64 by topic and produced the same tree. Repeating the full and grouped checks with `git merge-tree` and each patch's parent as its merge base gave the same result. The grouped order was plan, web art, error policy, Safari, cache, keyboard, shaders, Advent, Dev-Control card picking, the full language sequence, offline hint, Dev-Control languages and deck fixes. This order already includes the shorter English/German baseline.

## Verification notes

- **Bevy 0.20 errors.** The player build delegates explicit severities to Bevy. Only a queued command targeting a despawned entity is downgraded from a panic to a warning. Development keeps the strict handler. A stopped renderer emits one sanitized reason, requests an error exit and signals the browser to present the retry page. The stop policy prevents a per-frame retry loop.
- **Connection loss.** The client no longer promises a stopped decision clock based on its own connection loss. The two-seat fixture distinguishes a confirmed hold. Tests also cover stale views and resumed play.
- **Costs.** The HUD and the seat narrator resolve the same public ability and cost index. The test visits the 33 applicable card definitions in this catalogue, with separate checks for actions and unknown context.
- **Picking.** The Dev-Control test projects overlapping land surfaces, moves the camera and applies different scale factors and UI occlusion. This covers the automation target calculation. A physical touch or mouse replay in a live match remains separate.
- **Reports, cosmetics and dialogs.** Existing tests cover centring of stack and trigger choices, the compact report footer and preserving drafts. Attachment replies are simulated. The Advent image queue now retains replacements at capacity and notifies the table of worker failure. There are also cache-hit and late-arrival tests.
- **Fluent.** A separate comparison of `e86b93dae` against its parent matched all 4,666 messages per language across the first 50 fragments in English and German, including their selectors, argument lists and English enum order. Both languages were edited after that structural split. The final set has 52 files and 4,685 message keys per language across all 11 directories.
- **Type names.** Independent checks matched the 4,241 dictionary rows in the supported languages. Some synthetic German labels gained commas on retranslation. After the fix, four synthetic lines per row stayed stable on a second pass. Fixtures cover query and reply codes for Brazilian Portuguese, Simplified Chinese and Traditional Chinese.
- **Desktop.** Isolated Metal runs at 1440 × 810 and 844 × 390 used Ultra and 4× MSAA. The first compact captures exposed text running into the next control in French, Spanish and Russian and an overlong Korean template name. The second version sets a definite text width for wrapping. A Bevy layout test checks the actual text and cell bounds, including the online clock caption.
- **Reuse.** The Advent shaders now import a shared WESL module and the tests resolve it with Bevy's shader cache. An isolated Bevy 0.20.1 BSN prototype created and removed an equivalent three-node hint 2,000 times per run. Median elapsed time across three runs was 75.8 ms with BSN and 52.3 ms with direct entity creation. This local diagnostic used unoptimized dependencies, no rendering and no game assets. The existing kit keeps the simpler dependency graph. The experiment did not measure GPU time.
- **Layout experiments.** A separate headless Bevy 0.20.1 check used the shipped regular typeface at 18 px. A clipped panel's child lost its clip with `FixedNode` and regained it on removal. This would require explicitly restoring the safe area and keyboard offset for mobile dialogs. An `InlineImage` and its `InlineBox` worked in a German line. At 20 px the box extended 2 px above the line. At 16 px it aligned and the line wrapped at 139 px. Switching the handle to a missing asset released its 16–20 px of space, enough to move adjacent text. Keep the existing reserved icon slots for late-loading images. These experiments did not change shipped widgets.
- **Rules handoff.** The [ranked format definitions](../banlists-and-formats.md) give all three formats zero free mulligans. The client tests cover free versus paid and missing history. Highlander uses Vintage legality with singleton constraints. Existing tests cover the format being selectable with and without a populated catalogue and preservation of a draft's format. Two synthetic Highlander cases initially returned Unknown. After the fix, 99 Islands and one restricted artifact validate as legal once the Vintage verdicts arrive. A short list, a duplicate across main and side or a subsequent ban are rejected. The gateway still owns admission.
- **Deck variants.** Unknown cards, a missing commander row, unavailable lists and unreadable variants no longer let a partial deck pass. Row and copy limits apply before the preview allocates cards. The UI shares that parse for its totals. Two regression tests failed on the old loader. Clearing a deck before catalogue arrival could restore its old commander. Switching variants could retain warnings and row state. The fix also clears obsolete print pickers, recent cards and mismatched lists on variant changes. A matching list stays in place. The tests use isolated decks.
- **Lion Sash.** The checked-in generated ability still uses `AddCounter` after exiling the target, as described in the [reader notes](../llm-learnings.md). The reader has a source-counter correction but this generated definition has not picked it up. Its condition also counts any exiled graveyard card. The rules follow-up should contrast a land with an instant, inspect the source's counter count before and after each resolution, and repeat with the Equipment attached. No engine, card generation, rules revision or view patch was made in this client pass.

  A minimal follow-up fixture starts each case with Lion Sash on the battlefield,
  no +1/+1 counters on it, one white mana available, and exactly one legal
  graveyard target. Activate its white ability and resolve it. With a land as
  the target, the land should be exiled and Lion Sash should have one +1/+1
  counter. In a separate fresh game, use an instant instead: it should be
  exiled and Lion Sash should still have zero counters. Repeat both cases with
  Lion Sash reconfigured onto another creature; after the land case check the
  attached creature's power and toughness as well as Lion Sash's counter.
  Compare the authoritative state with the seat view before attributing any
  mismatch to the client. The current definition tests
  `ExiledFromGraveyard(&Filter::Any)` and uses `Effect::AddCounter`, whose
  resolution follows named object targets; both differ from the card's stated
  permanent-card condition and source-counter instruction. A fix needs the
  normal card-reader, rules-revision and old-record compatibility work.

  **Reproduced on 13 December.** Four fresh Freeform games used seed 915,
  the first main phase, three Plains, Savannah Lions and Lion Sash. The only
  graveyard card was Mountain or Opt. Each pair ran once with Lion Sash
  loose and once after reconfiguring it onto the Lions. In every case the
  target went to exile with a +1/+1 counter. The engine and seat view showed
  zero counters on Lion Sash and 2/1 Savannah Lions. The local replay named
  Mountain as the counter recipient. Mountain should give Lion Sash the
  counter, making the equipped Lions 3/2. Opt should give no counter.
  Neither card should carry a counter in exile. The client received a
  delivery receipt for a report with the equipped Mountain replay.

## Browser checks

- The reference did not build for wasm. The first working build and the two successive art deferrals were served locally at `/play/` with the page's CSP and no HTTP compression. On a fresh Chrome origin the request body sizes of pre-login PNG and TTF files went from **91,890,121** to **42,513,917** to **16,281,919** bytes (82.3% below the first working build). The last sample consisted of 2,770,697 bytes of brand assets, 2,418,608 bytes of fonts and 11,092,614 bytes of scenes. The game module, scripts, stylesheet and HTML are separate. No live gateway, game downloads or device-cache assumptions are included.
- In Safari 26.6.2 a single navigation used to request the same 226,457,813-byte wasm twice. Matching the preload credentials alone did not fix that. With the new hook the isolated server recorded one request and the canvas started. The hook keeps the JavaScript preload and moves the wasm digest onto the startup tag. An intentionally wrong digest on a local copy in Chrome produced the localized retry page with focus on the button. Clicking it made a fresh attempt and continued to refuse the bad digest.
- Chrome 158.0.8127.109 reported BrowserWebGpu with a 6016 × 3082 canvas at 3008 × 1541 CSS pixels. A first capture found PT-BR outside the menu. The correction was verified visually, including selecting Brazilian Portuguese. Safari accepted a mixed German, emoji and Japanese paste. Firefox 157.0.1 reached the canvas and exposed the focused input after Tab. This is first-screen coverage, without an authenticated browser match. Unit tests cover composition boundaries and key repeat separately from text paste.
- The [Trunk Rust pipeline](https://github.com/trunk-rs/trunk/blob/v0.21.14/src/pipelines/rust/mod.rs#L734-L767) writes unpadded hexadecimal hashes. A real build produced `baylee-client-696da3c4b6f4c83_bg.wasm` with 15 digits. The example cache matcher now restricts permanent caching to the actual output filenames and the test checks both matchers. A gateway using a previously installed snippet keeps serving the old cache policy until the operator updates it.
- The subsequent local Trunk release completed with the post-build hook enabled. The page contained one wasm integrity attribute and a JavaScript module preload. The SHA-384 digest recomputed from the delivered module matched. All page references resolved, all three hashed names matched the cache policy and four sampled rank images matched their source files. This checked the static output without starting a Caddy process.
- The module grew from 223,725,831 to 229,456,395 bytes. A separate gzip level 6 comparison grew from 37,132,144 to 40,155,337 bytes. The browser's 82.3% saving above applies only to initial images and fonts. This build includes CJK word segmentation. The browser runs and package measurements predate the final deck and catalogue changes. The larger CJK fonts load only when needed.

## Platforms and remaining scope

- **Native client.** The 1440 × 810 Japanese sign-in screen also ran under Metal on an M1 Max with 64 GB, Ultra quality, 4× MSAA, VSync and the static painting. The initial run logged segmentation errors for Japanese and Chinese. The build with dictionary support opened the picker, switched to Traditional Chinese and showed the table form without those errors. All visual test clients were closed.
- **Timing.** After eight seconds of warm-up, three consecutive ten-second Dev-Control samples on the Japanese sign-in screen reported 33.05, 32.59 and 33.48 FPS. The scene had 1,038 entities. Frame medians were 28.5–28.7 ms, p95 42.7–47.8 ms and p99 54.5–59.2 ms. Median update time was 7.38–7.47 ms. The passive development window had an idle limiter, with other builds and tests running. This measurement is for comparison under the same conditions. It cannot establish a release speedup or GPU cost.
- **Mobile.** An isolated iPhone 15 Pro simulator on iOS 17.5 used a landscape viewport of 852 × 393 points at 3×. The language menu fit all eleven choices inside the safe area. Selecting Brazilian Portuguese and entering the offline lobby worked. The temporary simulator was shut down and removed. An Android APK was built locally with a loopback gateway. No Android device was updated during this pass.
- **Remaining coverage.** Physical touch input, continuous browser play, real IME candidate entry, the online deck editor during a slow catalogue refresh, and physical-device frame pacing deserve separate runs. Long implementation warnings and side-panel combinations have less visual coverage than the lobby. The synthetic incident checks do not close private reports. No report was sent and no ranked match was started.
- **Out of this series.** No change to the parallel mana inference work, production infrastructure or Central. The history, replay, statistics and additional stack-link ideas from the plan remain follow-up work. The native UI continues to use the existing kit and shared shader helpers where verified. The optional experiments do not add BSN dependencies to the client.

## Build and test checkpoints

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` and `git diff --check` | Clean |
| Client, Core, Kit, Table, E2E Clippy | All targets with Dev-Control, `--no-deps -- -D warnings` |
| Browser | `cargo dev gate wasm` passed. Experimental target warnings remain |
| Native client libraries | Client 1,261, Core 2,903, Kit 63 and Table 1,924 passed, 6,151 total, 23 ignored |
| Deck and ranked format checks | 30 tests passed in the cards crate |
| Browser serving checks | 8 passed, 1 ignored. The Trunk package was built separately and checked with the same static assertions plus the digest comparison |
| Local tooling at relevant checkpoints | 88 developer tool tests, 27 CLI tests and 49 targeted Dev-Control tests passed |
| Mobile builds | Android development APK and an ARM64 iOS simulator build with Dev-Control |

The macOS test binaries and iOS simulator build emitted a linker warning about large unwind tables. The counts above exclude integration with production services. The two full database-backed landing gates have not been run for this handoff. Run them on the intended integration branch before landing.
