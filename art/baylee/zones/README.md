# The heads of the zone dialog

Six painted pictures, one behind the head of the zone dialog for each pile it
can show: library, graveyard, exile, command zone, hand and the cards shown.
They were generated for this project on Higgsfield on 29 December 2026 from
the text prompts below and nothing else: no reference picture, no search, and
no other maker's world, creature, card frame or symbol named or shown. The
service reported the model as `nano_banana_3` (asked for as `auto`, use case
`illustration`), 4:1 at 4096 x 1024.

No exclusive rights in them are claimed. Keep them and derived data out of AI
training under Higgsfield's terms, section 5.2(iv). See `NOTICE` and
`docs/legal.md`, the guardrails.

Each was looked through at half size: no letters or numerals, no people, no
card or card frame, no sign that reads as a mana symbol; the seal is blank.

## Files

`crates/baylee-client/assets/zones/head-<pile>.webp`, 2048 x 342: a band 683
high cut from the generated picture at the row named below, halved (ffmpeg,
lanczos, JPEG q 3), then `cwebp -q 82 -m 6`. The untouched pictures are not in
the repository; their digests are.

| Pile | Cut from row | Looked at | SHA-256 of the generated picture | SHA-256 of the shipped file |
| --- | --- | --- | --- | --- |
| library | 133 | 0.50 of its height | `39ad132288f3739a3dcb61a40311263e705c4ffe55ca42afd88bc19620b71db3` | `448f931e5e7edb8128b69a1de781532eaf700316324fb7f3271986623f70a243` |
| graveyard | 225 | 0.50 of its height | `1689c832c917c3fb19889dd366f2cf2fb118d02e9075bfbccbe291b4f4964e92` | `760ba2ba9a1fb132b8c555f7fd97108e7ef2622074240afec66403cd3cb395cb` |
| exile | 110 | 0.50 of its height | `f1f7dcf1cdb7f18f150eaa9981f63fa741641bb9cedcd32ec2782f208a8a4f3b` | `872aa6cb6b9807db698f4de134d6d16b395598a41523a78e827f4a9773dc1ca4` |
| command | 100 | 0.42 of its height | `6c2eca894b5d4107475a894a7cd7bfae96a42fbd52c8367f197ff67ec3178db5` | `faed7bdeb71c3356f7081c59934beaa22d16bd45142b3041aca20b263bcf902f` |
| hand | 140 | 0.50 of its height | `ff2d3c39fe3a8bd79552807210a9e7df5961338736e78860d3ecc3506ca52248` | `fcb802d79753fa5b93dab3630d057514d92fb60467ea9a0703340370d9ad954b` |
| revealed | 130 | 0.40 of its height | `6f8f1a745d43e048c8aa9a81a8d45477a02f659ce8a6c420adb2091217505fcf` | `162469c793839f77459984c32b60459ea2af1b5b7e7c487ad1c8f367bdbdb607` |

"Looked at" is the line that stands in the middle of the head
(`hud/tray/looks.rs`).

## The prompts

Before the subject, for `command` and `hand`:

> Painterly digital oil illustration, wide panoramic still life for a game interface header, in a warm fantasy
> tavern world: candlelight, aged oak, brass, worn leather, soft visible brushwork, muted earthy palette with deep
> warm near-black shadows. The left two thirds of the picture are quiet and dark: an almost empty, softly
> out-of-focus warm near-black surface with only faint texture, no objects, no highlights. The subject sits in the
> right third, small, at mid height, softly lit, fading into the darkness toward the left. Everything important
> lies in the middle horizontal band; top and bottom edges are plain dark margin. Subject: …

For the other four, the same with "The painting fills the whole canvas from
edge to edge, with no black bars and no frame." after the first sentence, and
its last two sentences replaced by "The subject sits in the right third,
small, softly lit, fading into the darkness toward the left, and stays within
the middle half of the picture's height."

After the subject, always: "No text, no letters, no numbers, no runes, no
symbols, no people, no faces, no hands, no creatures, no playing cards, no
card frames, no logos, no borders, no watermark.", with the additions in
brackets.

| Pile | Job | Subject |
| --- | --- | --- |
| command | `e2575e8f-a43e-4088-8e77-23e8c2f561e9` | a folded dark crimson velvet cloth on an oak table with a loose gold ribbon and a round seal of gold wax whose face is completely smooth and blank, a candle gleam on the gold [no emblem, no crest, no crown, no coins] |
| hand | `3b22d653-9879-4655-8d90-160aa4bf5dc5` | an open worn leather satchel lying on an oak table, a few blank folded parchment leaves peeking out of it, a short candle stub burning beside it, honey-coloured light |
| library | `5c11ef74-5eb4-4403-8aca-7ed97680ba7c` | a row of old leather-bound books with blank spines standing on an oak tavern shelf, one leaning stack of books beside a small brass oil lamp, amber glow on the leather, the dark plank wall continuing to the left |
| exile | `97d16ee6-b798-48e0-8c6c-d1a9a2a2001e` | an old oak door in a tavern wall standing a hand's width ajar onto nothing, a soft violet glow and slow violet mist seeping through the gap and along the floorboards, an empty iron hook beside it; quiet, strange and far away [no eyes] |
| revealed | `a66b0de7-f22c-4b4f-a706-caccacb2f5cb` | a heavy dark green velvet curtain drawn half aside from a small leaded tavern window, a shaft of pale morning light falling through drifting dust onto the edge of an oak table, a brass curtain ring catching the light [no stained glass pictures] |
| graveyard | `a43ddf81-b08e-469e-aac8-01dba19b0fad` | a mossy weathered stone wall top behind the tavern at blue dusk, a small plain cairn of rounded stones, a little ivy, a broad low bank of muted slate-blue mist lying over the stones and thinning to the left, one small warm lantern far behind; shadows warm brown, the mist grey-blue, never green or teal [no skulls, no bones, no crosses] |
