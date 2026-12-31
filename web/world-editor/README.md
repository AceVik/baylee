# Baylee Adventure world editor

This German-language development client runs independently of the game.
The [Rust binary](../../tools/world-editor/) embeds the UI, the project's
[portraits and landscape](../../art/baylee/world/README.md) and the
[starter world](../../crates/baylee-world-engine/content/).
A desktop browser and the binary are sufficient to edit a world. No player
account, database, running realm, JavaScript package manager or model is
required.

## Start a project

From the repository root run

```console
cargo run -p baylee-world-editor -- --file target/world-editor/my-world.bayworld
```

Open [the local editor](http://127.0.0.1:28796/). Use the exact numeric
address printed at startup. `--port 0` chooses an available port. Without
`--file`, the project path is `target/world-editor/sonnenhain.bayworld`. Keep
lasting projects outside `target`, which a clean build may remove.

* A missing file starts with a working copy of the bundled world. A file
  appears on disk only after **Speichern**. The server writes a temporary
  file in the same directory, checks the last opened revision and renames
  it into place. A stale browser tab gets a conflict. Export its draft
  before refreshing. Run only one editor server per project.
* New projects use a binary `.bayworld` package (versioned CBOR). Existing
  paths ending in `.json` retain their authoring format. To migrate, open
  a new binary workspace and import the old file, then check and save it.
  Distribute identical package bytes to every worker and coordinator.
* **Importieren** validates a `.bayworld` or JSON package and replaces the in-memory
  draft. **Speichern** still targets the path selected at startup.
  **Exportieren** downloads the validated draft without changing that file.
* **Prüfen** uses the actual [world loader](../../crates/baylee-world-engine/).
  The same check runs after edits and before import, save and export. A
  package may be at most 512 KiB. Editing can change JSON formatting.
  Validate the exact output that will run on all hosts.

Open **RPG-Balance** to compare all playable peoples at any level and
review XP, attribute points and talent points. A talent costs one point
per rank. One rank in each linked prerequisite is enough, with no minimum
character level. Each hero can learn two masteries. Each deck can spend
six focus and equip up to three distinct runes in learned sockets,
regardless of level. Changing tradition still requires level 15.
The editor reads the reference tables from the local Rust service. To tune
an enemy, select the figure. In **Begegnung**, set its level from 1 to 50
for XP scaling, override its starting life or choose an opening advantage.
In **Beute und Rückkehr**, override base victory XP or defeat life loss.
Empty fields use the enemy tier's defaults, listed under **Gegner und
Aufträge** in the reference. For an enemy using a default loot row, choose
**Beute festlegen** to reveal the individual settings.

The browser requests `application/cbor` when opening a project. A CBOR
response enables binary check, save, export and figure requests for this
session. The transport uses one bounded CBOR value per request, with named
fields, integer measurements, definite lengths and UTF-8 text. The Rust
package schema determines the field order and defaults of exported files.
Import uploads and export downloads transfer the actual file bytes.
Import returns the validated project, while check and save return digests.
JSON authoring, older servers and packages whose opening metadata would
exceed the 512 KiB packet limit use the existing JSON transport. Quest
drafts always use JSON. The preview has its own binary mesh response.

```console
cargo run -p baylee-world-editor -- --check --file target/world-editor/my-world.bayworld
```

The command prints the SHA-256 digest on success. Follow the
[deployment guide](../../docs/play/adventure.md#authoring-worlds) to use
the same bytes with the realm and its workers. Edits do not hot-reload a
live game. Preserve existing quest and speaker IDs for saved characters.

## Edit the map

The canvas is a schematic top-down view. The muted landscape, original
buildings, market and water help orient the author. The **Objekte** list
identifies editable placements, blocked areas, spawn and footpaths, even
where they overlap. Verify the final appearance in the game.

Each region has one **Regionsportal**. The blue ring marks the location
computed by the world server near the spawn. Select the ring or its entry
under **Objekte** to inspect the coordinates. Editing the start point,
blocked areas or nearby residents can change the location on validation.
Heroes can use the portal to travel to previously visited regions. The
portal and a hero's travel history are separate from authored map data.

1. Select a region in the header. The starter routes lead from **Goldauen**
   (levels 1–3) through **Schilfbruch** (4–6) and **Glutkamm** (7–10) to
   **Frosthain** (11–15), **Sonnenklamm** (16–20), **Mondblütenhain**
   (21–25) and **Sturmkrone** (26–30). From there the western road returns
   to Sternhafen's **Oberstadt**, north of **Hafenviertel**. Open **Objekte** and
   select a footpath. **Rückweg öffnen** selects the corresponding path in
   the neighbouring region. Use the same button to return. Mint arrows
   and lines show where heroes walk to the region boundary.
   The coordinates in the inspector are integer decimetres, increasing
   east and south. In version 4, Flüsterwald and the seven outdoor
   regions above span 96 m per side (−480 to 480 dm). Sonnenhain, both
   Sternhafen districts and the dungeon retain 48 m sides (−240 to 240 dm).
   Existing arrival points stay in place, while the walkable paths continue out
   to the new boundaries. Select the crossing point to adjust it separately.

   Older projects keep their regions and version, including after saving.
   Version 1 has Sonnenhain and Flüsterwald. Version 2 also has Echogewölbe.
   Version 3 adds Goldauen, Schilfbruch, Glutkamm and both city districts.
   All three older versions use −240 to 240 dm in every region. The
   repository's `sonnenhain.json` is the version 2 base. To edit the complete
   starter use a new project file. The individual regions and `*-outer.json`
   additions are build inputs. Import and export use whole worlds.
2. In **Bauen**, choose a model and click the map to place it. Edit the
   angle, position and scale in **Eigenschaften**. Hatched areas represent
   collision. Draw a rectangle or circle, or select **Sperrfläche ableiten**
   for an approximate solid footprint. Trees use a trunk-sized circle.
   Gates with an open arch and roofs leave the passage free. Each blocked
   area moves independently, and rectangular bounds stay axis-aligned.
   In the wilderness the shapes also define the landscape. For example,
   moving a rectangle in Frosthain moves a frozen pond. The same shape
   in Sturmkrone controls a section of wall. Circle centres can use the
   full map, but the maximum circle radius remains 240 dm everywhere.
   The dungeon also builds its walls and pillars from blocked areas.
3. In **Figuren**, choose a role, click **+ Setzen**, then click the map.
   Use **DE** and **EN** to edit both translations of authored text.
   Changing dialogue clears the recording key. Edit appearance, clothing,
   personality, history and patrols in the same inspector. Merchants have
   a stock list. Enemies have a tier, loot, and respawn delay. Choose
   **Verhalten** to make enemies neutral (yellow) or aggressive (red).
   Selecting an aggressive enemy shows its four-metre sight radius at
   home. Obstacles block sight in play. Use **+
   Wegpunkt auf Karte** for up to 16 stops. The path closes at home.
   Dashed lines link stops. The game calculates actual routes around walls.
4. In **Quests**, append, edit and reorder steps. Select friendly senders
   and recipients. A win can target a specific opponent or any forest
   opponent. The editor assigns IDs below 65000. The
   [content reference](../../crates/baylee-world-engine/README.md) lists
   all budgets, path clearances and movement rules.

Drag objects and gold handles. Right-drag pans, the wheel zooms and
`0` fits the map. `H` pans and `V` or Escape returns to selection.
Arrow keys move a selection by the snap interval. Delete removes a
selection. Use Command or Control with S to save, Z to undo and Shift-Z
to redo. The 50-step history includes whole imports and accepted proposals.

## Dress a cast of characters

Open **Garderobe** in the top bar for complete styles. Selecting a resident
and clicking **Charakter bearbeiten** in the inspector opens the body
controls directly. Find characters across all regions by name, number,
role, people or region. Use **Geändert** to show only edited residents.
Arrow keys move through the focused roster or category strip.
Drag to turn the figure, use the wheel to zoom and frame the head, chest
or entire body. **Original ansehen** compares the current draft with the
figure as it looked when the wardrobe opened.

Each ancestry has its own landscape and lighting. Expand **Heimat** below the name
for a short writing prompt. It stays in the editor and never enters a world
pack or a model prompt. The sun and helmet buttons switch to neutral light
and hide headwear in the preview. The face controls automatically reveal
the head. With WebGL 2, **Lebendig** animates the joints, **Geste** holds a
pose and **Ruhepose** shows the resting mesh. Reduced motion preferences
select the resting mesh by default and turn off dialog, tab and button
animations. Software rendering always uses the resting mesh. Hiding the
tab pauses idle movement until you return to the same pose.

* **Stile** offers twelve full outfits. Use **Kleidung kopieren** and
  **Einfügen** to dress several characters alike. Only garments and
  colours transfer. Each character keeps their body, people and equipment.
* **Völker** offers seven playable peoples and twenty NPC-only options.
  Kitsune, merfolk and vampires join humans, catfolk, elves and dwarves.
  Earth elementals use the humanoid rig and are reserved for NPCs.
  Kitsune use the playable face rig. The separate Fox keeps its NPC muzzle.
  The latter store a species in `costume` with `Human` as the base.
  **Körper** offers eight faces and ten hairstyles per gender for all
  playable peoples, angels, demons, dryads and satyrs. Other species have
  four variations for feathers, crests or hair. Male humans, elves,
  dwarves, merfolk, vampires and earth elementals can also choose a beard. Switching to an incompatible body
  clears the beard and resets any unavailable hairstyle. Undo restores
  the entire previous look in one step.
  **Größe** scales the selected build from 75 to 125 percent. **Körperfülle**
  adjusts width and depth from −50 to +50. A reset arrow beside either
  slider restores the unmodified build. A single drag is one undo step.
  Use the full-body camera to compare heights on a fixed floor.
  Skin, fur and scale swatches follow the selected people.
* **Gesicht** frames the head and lets you pick a base face. **Alter**
  sets the resident's age in whole years from 18 to 80. The default is
  30 years, matching older worlds. The editor omits `appearance.age`
  when the slider is at that default. For all playable peoples and for
  angels, demons, satyrs and dryads, **Kontur**,
  **Augen** and **Nase & Mund** expose four controls each. The number beside
  a group counts changed sliders. Each drag previews the game mesh and
  records a single undo step on release. Reset one slider with its
  arrow, or use **Alle Regler zurücksetzen** to keep the base face and
  restore age 30 and clear all twelve offsets. Switching to a species with a different head
  preserves the offsets for when you switch back. The optional
  `appearance.sculpt` array holds signed integers from −50 to 50, in
  order of face width, jaw width, chin length, cheekbone prominence, eye
  size, eye spacing, eye tilt, brow height, nose width, nose length, mouth
  width and lip fullness. The field is omitted when all values are zero.
* **Kleidung** controls seven independent slots. Explicit choices override
  the appearance of equipped items. **Automatisch** uses the role and
  equipment again. **Farben** changes the cloth dye and trim.

The browser sends only role, appearance, costume and equipped items to
the editor's local `/api/figure` endpoint. The game’s Rust mesh builder
provides the geometry. The browser renders it with WebGL 2 or a software
fallback, so the preview lighting can differ from the game scene.
The response is a little-endian binary mesh. The four bytes `BFM3`
precede the vertex and index counts (both unsigned 32-bit). Each 24-byte
vertex contains three float32 coordinates, three signed normalized 16-bit
normal components and three unsigned normalized 16-bit linear colour
components scaled by four on display. Triangle indices are 16-bit through
65,535 vertices and 32-bit for larger models. WebGL uploads both sections
directly from the validated response buffer. At the next four-byte boundary
two unsigned 32-bit integers give the first vertex and size of the skin
span. It contains one normalized unsigned 16-bit UV pair per vertex.
A zero pair leaves the vertex untextured. A zero-length span skips the
texture entirely. WebGL loads the shared 512 × 512 linear RGBA8 map
from `/complexion.rgba` once per page. RGB modulates albedo around 221/255
and alpha controls surface roughness. UVs follow the face through the
animation. Mipmaps and distance fading soften the detail at small sizes.

Next, two unsigned 16-bit integers give joint and frame counts. A 32-bit unsigned
cycle duration in milliseconds and one exclusive 32-bit vertex end per
joint precede a column-major 4×4 float32 transform per frame and joint.
The browser animates these transforms locally, with no per-frame requests.
The browser can also preview `BFM2` meshes without skin coordinates and
`BFM1` meshes without either trailer.

Undo and redo work across the cast within the dialog. **Figur zurücksetzen**
restores one character. **Abbrechen** discards every staged change.
**Prüfen & übernehmen** validates the package and adds all changes as one
step to the main history. Use **Speichern** to write them to disk.

## Manage equipment

Open **Gegenstände** below the library to browse all 39 item templates.
Search by name, slot or rarity. For example, **Mythisch** shows the
violet pieces, **Schatz** the seven stackable treasures and **Karte**
the four available shop cards. Tick a merchant to add stock, edit its price in gold
or untick it to remove the offer. Each merchant needs at least one item.
The enemy list shows the current reward. Selecting a different piece
replaces that reward and preserves gold, card and respawn settings.
Only wearable equipment can be a guaranteed reward. Treasures come from
the [bonus roll](../../crates/baylee-world-engine/README.md#shops-and-victory-rewards)
and card drops come from the opposing deck. Clothing worn by a
character is independent of loot.

Switch templates to stage several edits. **Prüfen & übernehmen** validates
the whole package before applying the changes in one undo step. Escape or
**Abbrechen** discards the dialog's changes. Saving remains separate.

## Build a row or a whole structure

Open **Bauen → Baureihe & Baugruppen**. Pick one of the 13 individual
parts or a gatehouse, guarded passage, market stand with supplies or
avenue. Click to move the first anchor. Drag to set direction and length.
For precise alignment edit **Start X**, **Start Z**, **Winkel** and
**Abstand**. Spacing refers to successive anchor centres in decimetres.
**Regelabstand** restores the template's suggested spacing.

The preview accepts 1–24 repetitions within the current region's budgets.
Gold marks the starting point. Green outlines show the candidate pieces.
**Sperrflächen ergänzen** adds independent collision footprints, shown in
amber. Contiguous axis-aligned wall or fence segments share one rectangle.
Check diagonal runs carefully, since their boxes follow the map axes.
Use **Änderungen anzeigen** to inspect all placements and collision bounds.
**Prüfen und bauen** validates the complete world and inserts all the pieces
as one undo step. Escape cancels the preview. The final JSON contains only
ordinary editable objects.

**KI-Bauvorschlag** is optional. Its manual prompt export describes the
region's geometry, existing scenery and positions. The editor sends nothing
to a model for construction. Paste a single JSON suggestion up to 4 KiB
and click **Vorschau laden**. This only changes the preview. For example,
the following plan creates a double row of trees along the east–west axis.

```json
{"kit":"Avenue","x":-110,"z":160,"count":6,"spacing":40,"yaw":0}
```

Only a known kit and the five numeric parameters are accepted. Collision
starts unchecked for imported plans. Review, adjust and validate the plan
as above. Saving is a separate action.

## Questwerkstatt

**Quest-KI** opens a proposal review. **Auftrag exportieren** downloads a
text prompt with the current region, the author's idea, fictional speakers,
greetings, personalities, histories and the ordered quest summaries. It
also documents the exact JSON contract for a proposal. Treat project
writing as private. Only enter fictional material, with no secrets or
personal information. The editor reads no player records.

For optional local inference, start a trusted local model service with a
loaded model. Choose one command and substitute its installed alias.
For LM Studio with [just-in-time loading](https://lmstudio.ai/docs/developer/core/ttl-and-auto-evict),
use the installed model ID as `lmstudio:publisher/model` to keep drafting
after the model has unloaded. The editor requests a 15-minute idle timeout.

```console
cargo run -p baylee-world-editor -- --model lmstudio:baylee-story
cargo run -p baylee-world-editor -- --model example:3b
```

**Lokal entwerfen** requests one to three linked steps. Enable **Profile
überarbeiten** for one or two proposed biography changes. To reduce model
load, local requests include the full cast, earlier quest titles and
the biographies of the current region and named characters. Requests use the
[shared model transport](../../crates/baylee-world-model/). It uses
LM Studio on `127.0.0.1:1234` with the `lmstudio:` prefix, or Ollama on
`127.0.0.1:11434` for a plain name. Use an offline model and verify the
service's own settings. The editor does not provision models. Its endpoint,
project and model are fixed at launch. Only one generation runs at a time,
with a two-minute deadline.

### Optional DeepSeek drafts

The editor defaults to manual review. A key alone enables nothing.
Choose a model explicitly when starting the editor. Configure the key
locally for the editor process only. Keep it out of the browser, world
pack, prompts, shell history and command arguments.

For a local Unix setup, set `BAYLEE_ADVENTURE_ENV_FILE` to the absolute
path to a private [Adventure.env](../../docs/play/adventure-stories.md#local-adventureenv-on-unix)
outside the project. It must be a regular file owned by the current user,
mode `0600`, at most 4096 bytes, with no symlink. In a private editor,
enter a single line beginning with `BAYLEE_ADVENTURE_DEEPSEEK_KEY=`
followed by the key without quotes. You can include blank lines and
`#` comment lines. An invalid file stops the selected writer from starting.
The editor never tries another source on failure.

Build the executable first. To use V4 Pro, pass the file path only to
the editor invocation.

```sh
cargo build -p baylee-world-editor
BAYLEE_ADVENTURE_ENV_FILE="$HOME/.config/baylee/adventure/Adventure.env" \
  target/debug/baylee-world-editor --model deepseek:deepseek-v4-pro
```

The other supported alias is `deepseek:deepseek-flash`. If you omit the
file path, choose one of the following sources.

* On macOS, use a generic password in Keychain with service
  `Baylee Adventure` and account `DeepSeek`. Set `BAYLEE_ADVENTURE_KEYCHAIN=1`
  for the editor process. With this setting, a missing or inaccessible
  Keychain entry stops startup. The editor will not try an environment key.
* Otherwise supply `BAYLEE_ADVENTURE_DEEPSEEK_KEY` through the process
  environment from a secret manager.

In **Quest-KI**, click **DeepSeek-Auftrag prüfen** to inspect the data
locally. The preview includes your idea, active region, cast names, IDs,
roles, selected biographies or greetings, previous quest titles and
generation settings. **Einmal an DeepSeek senden** sends that context
and the writing and output-format instructions to `api.deepseek.com`
through the local Rust service. API charges may apply. **Abbrechen** or
Escape cancels without sending. Every attempt requires a fresh confirmation.
Opening the editor, exporting a prompt and checking a proposal never contact
DeepSeek. Restart without `--model` to return to manual review.

### Review a proposal

Alternatively paste a proposal or use **Datei öffnen**. Each proposal can
append up to eight bilingual quests and replace or add up to eight
bilingual profiles for known NPCs. Arbitrary patch paths and new NPCs are
rejected. **Änderungen prüfen** constructs a separate candidate, checks
roles and references and sends the complete candidate to the Rust
validator. Inspect every change and reward. Only **In Entwurf übernehmen**
modifies the draft. Saving remains a separate action.

## Develop the web client

The TypeScript in `src/` is the source. Commit the regenerated ES modules
in `compiled/` alongside changes. This keeps Cargo builds independent of
npm. Rebuild the Rust binary after changes to the UI or starter pack.

```console
npm --prefix web/world-editor ci
npm --prefix web/world-editor run build
npm --prefix web/world-editor run check
cargo test -p baylee-world-editor
```

Use a recent Node version that runs TypeScript tests directly. The browser
suite uses Chrome when installed at its standard macOS location, otherwise
Playwright Chromium. Install the latter with
`npm --prefix web/world-editor exec -- playwright install chromium` if needed.
The default suite intercepts all web requests, exercises edits and reviews a
model fixture without accessing a server or writing a world. It checks
that a dialog can reopen immediately, focus returns to its owner and
multiple map changes within a frame produce just one paint.
The map tests cover all twelve regions, editing beyond the old boundary,
return paths, portal previews, header layout at ten display widths and restoring the
expanded world after importing versions 3 and 2.

Opt-in browser checks use a separately started binary.

* With a fresh disposable file named `portrait-qa.bayworld` and port
  28798, `npm --prefix web/world-editor exec -- playwright test --project=portrait`
  edits a face and residents in Frosthain and the harbour, rejects a package with a missing
  district and checks binary save, export, import and reload.

* With a fresh disposable file named `editor-qa.json` and port 28797,
  `npm --prefix web/world-editor run live` edits and **saves** that
  package, reads it back and compares its bytes with an export. The test
  checks the filename and requires an unsaved starter copy. The same
  run exercises every species and outfit on the live geometry endpoint,
  checks an exported costume and opens the software preview with WebGL
  disabled. The wardrobe tests only edit the browser draft.
* With the starter world, port 28796 and a configured local model,
  `npm --prefix web/world-editor run story` requests a draft, captures its
  preview and closes the dialog. The test requires the local provider label
  before requesting a draft and blocks requests to save a file.

Playwright writes screenshots to `web/world-editor/test-results/`. Each
run replaces that directory. Stop the test server with Control-C.
