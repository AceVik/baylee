# Website pictures

The screenshots are recordings of Baylee **0.3.4-beta.o1** (tag
`v0.3.4-beta.o1`), made on 10.12.2026 with the client offline: no gateway,
Central or other service of ours was contacted, and the card pictures came
from Scryfall as the client fetches them by default. Each scene comes in two
sizes, 1200×703 and 640×375 (`-640`), as AVIF and as WebP.
The five scenes of the slightlymagic.net introduction (`table-duel`,
`table-ring`, `game-log`, `deck-builder`, `lobby`) also come at 800×468
(`-800`, AVIF only, loops included), scaled from the 1200 AVIF, because
the forum crops pictures wider than its text column and cannot scale them.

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

The card images in `shot-table-duel`, `shot-table-ring`, `shot-game-log`
and `shot-deck-builder` (every size and format, loops and stills) are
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
"Recordings of the game show its card images"). The lobby, room and
challenge screenshots show no card.

The logo, the painting and `og.jpg` are Baylee's own (`docs/legal.md` §10).

`baylee-icon-20.png` and `baylee-logo-20.png` are the icon
(`crates/baylee-client/assets/brand/baylee-icon.png`) and the lettering of
the logo (`baylee-logo.png` there) at 20 px high, for forum signatures that
allow no taller image (slightlymagic.net).

## How they were made

The client was built from the tag with the `dev-control` harness
(`--profile ci-release`) and driven passively, without sound, in a
1440×844 window at scale 2. Each 2880×1688 frame loses its bottom pixel
row and is scaled uniformly (Lanczos). AVIF: ffmpeg with `libsvtav1`
(preset 4; stills CRF 18, loops CRF 26; yuv420p). WebP: `cwebp -q 80 -m 6`.
