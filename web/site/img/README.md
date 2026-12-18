# Website pictures

Three scenes are recordings of **0.4.2-beta.o1**, made on 18.12.2026:

| Scene | What it shows | Card images |
| --- | --- | --- |
| `shot-hero` | the 3D table in the ring, a four-player Commander game against three house AI chairs, turn 1: three attackers declared at one opponent, the own hand below | yes |
| `shot-table-entrance` | the five-second table entrance of the same four-seat table: the players and their decks | no |
| `shot-adventure` | Adventure: a fresh hero in the plaza of Sonnenhain with the townsfolk Lio, Mira and Arel | no |

They are stills in both sizes and formats, made as described in
§"The 0.4.2 scenes" below. The other scenes are older.

The older screenshots are recordings of Baylee **0.3.4-beta.o1** (tag
`v0.3.4-beta.o1`), made on 10.12.2026 with the client offline: no gateway,
Central or other service of ours was contacted, and the card pictures came
from Scryfall as the client fetches them by default. Each scene comes in two
sizes, 1200×703 and 640×375 (`-640`), as AVIF and as WebP.

| Scene | What it shows | Card images |
| --- | --- | --- |
| `shot-table-duel` | the 3D table, a Commander duel against the house AI, turn 2: four creatures attack, two are blocked | yes |
| `shot-table-ring` | the 3D table with four seats (three house AI chairs), an attack and its damage | yes |
| `shot-game-log` | the duel table with the game log on the right: draws, the land, the attacks and the blocks | yes |
| `shot-deck-builder` | the deck builder: a 100-card Commander deck, a pool search in the grid view and the mana curve | yes |
| `shot-lobby` | the lobby: ranked play, the Daily and Weekly challenges and two open tables | no |
| `shot-room` | a hosted room with a guest and two open AI chairs | no |
| `shot-challenges` | the Daily challenge "Crossroads" with its global ranking | no |

For the two table scenes, `<name>.avif` is a loop (animated AVIF, 12 fps;
4.4 s for the duel, 3.5 s for the ring), `<name>.webp` the still and
`<name>-still.avif` the same still as AVIF. The other scenes are stills in
both formats. The lobby, the room and the challenge ranking show the
client's end-to-end test fixture: its account, tables and player names
are synthetic, no real players.

## Card images

The card images in `shot-hero`, `shot-table-duel`, `shot-table-ring`,
`shot-game-log` and `shot-deck-builder` (every size and format, loops and
stills) are
© Wizards of the Coast, provided by [Scryfall](https://scryfall.com). They
are not covered by this repository's licence (AGPL-3.0); they are shown as
unofficial Fan Content under Wizards of the Coast's
[Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy).
The cards appear as the game draws them, only scaled uniformly: none is
dimmed, tinted, covered or clipped, nothing of ours lies on a card, and no
Universes Beyond card appears. Every place that shows these pictures
credits "Card images: Scryfall · © Wizards of the Coast" next to them,
stays free, and says that it is unofficial Fan Content: "Portions of the
materials used are property of Wizards of the Coast." (`docs/legal.md`,
"Recordings of the game show its card images"). The lobby, room,
challenge, table-entrance and Adventure screenshots show no card.

The logo, the painting and `og.jpg` are Baylee's own (`docs/legal.md` §10).

`baylee-icon-20.png` is the icon
(`crates/baylee-client/assets/brand/baylee-icon.png`) at 20×20, for forum
signatures that allow no taller image (slightlymagic.net).

## The 0.4.2 scenes

The client was built from `main` at `5924acb384` (the code of
`v0.4.2-beta.o1`; the commits after the tag change only documentation and
the release workflow) with
`cargo build --locked --profile ci-release -p baylee-client -p baylee-engine-local --features dev-control`
and driven passively through its harness, without sound, with fresh
profile directories and the harness pointer parked off every card. The
owner's 4K display was not connected; with his consent for this task the
window stood on the MacBook's built-in screen, at the older scenes' logical
size of 1440×844 with the scale factor raised to 2.4
(`BAYLEE_DEV_SCALE=2.4`), so each 3456×2026 frame has the same layout.
Each frame loses its bottom pixel row and is scaled uniformly (Lanczos) to
1200×703 and 640×375.

- `shot-hero`: an offline room (no gateway; card images from Scryfall)
  with four Commander seats, the house AI in three chairs and a position
  dealt with `BAYLEE_DEV_SEAT_BOARD` and `BAYLEE_DEV_SEAT_HAND`
  (`BAYLEE_DEV_SEED=4242`). The pool's default printing of every basic
  land and of several staples is a Universes Beyond one (Star Trek,
  Marvel), so the battlefields hold only vanilla creatures and Vintage
  Masters dual lands, and the dealt hand only spells whose default
  printing is an ordinary one; the printing of every card in the frame,
  including the one drawn, was looked up on Scryfall from the game record
  (set and security stamp). The attack goes at one opponent: with two
  defenders the combat line grows over the bottom of the own land row.
  The frame is the own priority right after the attack was declared, with
  an empty stack and no dialog open.
- `shot-table-entrance`: the same offline room, during the five-second
  entrance's countdown ("Entering in 2 s"). For this run the card-image
  host was unreachable (an HTTPS proxy on a closed loopback port), so every
  deck tile shows its crest, as for a player without a connection; with
  the host reachable the own deck's tile shows a cropped piece of its
  commander's art.
- `shot-adventure`: a local guest stack
  (`BAYLEE_TERMS_PATH=off cargo dev stack up --world --gate-profile --no-client --gateway-port 28776`,
  an Adventure realm and two zone workers on loopback), a guest named
  "Elara" and a new level-1 hero, the zone chat folded. The world's
  pictures may be shown on the website (owner, 18.12.2026, `docs/legal.md`).

AVIF: ffmpeg 9.1 with `libsvtav1` (SVT-AV1 4.3.0; preset 4, CRF 18,
yuv420p, no metadata). WebP: `cwebp -q 80 -m 6` (1.6.0).

A gallery of sleeves and playmats was not recorded. The real designs are
private artwork that only the live Baylee Central serves, so a local stack
has none of them. The client's offline appearance fixture shows example
designs cut from the world art, under made-up names, and none of them is
an item anyone can own. A real gallery is to be recorded from the live
Central.

## How the older scenes were made

The client was built from the tag with the `dev-control` harness
(`--profile ci-release`) and driven passively, without sound, in a
1440×844 window at scale 2. Each 2880×1688 frame loses its bottom pixel
row and is scaled uniformly (Lanczos). AVIF: ffmpeg with `libsvtav1`
(preset 4; stills CRF 18, loops CRF 26; yuv420p). WebP: `cwebp -q 80 -m 6`.

## Making new ones

Since 18.12.2026 a new picture with cards is dealt from the showcase decks
(`data/decks/showcase/`), whose every printing is pinned and is no Universes
Beyond card, and `cargo tools site showcase --fetch-bulk` passes before the
picture is committed. The commands for a four-player ring and a duel are in
`docs/dev/media.md` §"Pictures for publication".
