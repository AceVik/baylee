# Symbols and the Mana font

[Documentation](../README.md) › [Legal and licensing rules](../legal.md)

**What this is.** Clause 2a of the **normative** project rules.
**For** anyone choosing or drawing a symbol.

**In short.** Check the [policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy)
before adding a glyph. The owner accepted a specific risk for mana and
tap symbols. [The September review](../history/2026-09-legal.md) records
the check for identity marks.

2a. **The symbols, and the one clause this project does not satisfy.**

[The client](../../crates/baylee-client-core/src/manapip.rs) picks a
glyph from Mana. The renderer paints the disc underneath it.
The font licence covers the drawing. Wizards holds the underlying symbols.
The upstream README says "All mana, tap, and card type symbol images are
copyright Wizards of the Coast". The review checked the README, the
Mana 1.18 name table (SIL OFL 1.1) and the bundled file against
upstream. The file was identical, meeting the Reserved Font Name clause.

Wizards are specific about which symbols. The Fan Content Policy's FAQ
carries a table headed "a list of Wizards' most frequently asked about
trademarks and logos that you may not include in your Fan Content", and
the table is images rather than words, which is why reading the page
rather than remembering it matters: beside the Magic, Arena and D&D
logos it holds `MTG_PWSymbol.png` (the planeswalker symbol),
`Mana_Symbols.png` and `guild_symbols.png`. The mana symbols are on the
do-not-use list, by name, in the very policy this project claims to
follow.

So the honest statement is three tiers, not one rule:

- **Named on that list — not used.** The planeswalker symbol, the guild
  and clan and family and school watermarks, any Magic or Arena logo.
  The Mana font draws all of them (499 mapped codepoints, far more than
  mana), which makes "it is in the font we already ship" the exact
  argument that must not be allowed to decide anything.
- **Mana symbols and the tap symbol — used anyway, deliberately.** A
  client that cannot print `{T}: Add {G}` cannot show a player their own
  game. There *is* a lawful synonym — a coloured disc with a letter on it,
  which is nobody's mark, and which this client drew for a while — and the
  printed symbol is used instead, knowing that. The reason is that a mana
  cost is read at a glance and in a row, and the pictographs are what a
  player has been reading for thirty years; a rail of letters is a
  translation the reader has to perform. Comparable tools also use the
  symbols. That supplies no permission.
  This is therefore **tolerated, not permitted**, and the policy reserves
  the right "to stop or restrict your use of Wizards' IP at any time —
  for any reason or no reason". Under German law the descriptive-use
  carve-out (section 23 MarkenG) is a question for a specialist.
- **Everything else in the font — the same footing as the card text.**
  The Arena ability icons (flying, haste, hexproof, …), the card-type
  symbols, loyalty, saga, the counter marks: Wizards' graphics, and
  *not* on the trademark list. The policy permits Wizards' art and
  graphics in free fan content, which is the footing card names, oracle
  text and Scryfall's card images already stand on here. Using them in
  place of icons drawn for the purpose changes nothing categorically —
  it is one more thing on the pile clause 2 keeps free and unbranded.

Two mechanical consequences for whoever writes the next glyph. A new
codepoint is checked against that table **before** it is used, and the
check is reading the policy page, not recalling it. And the glyph
constants stay behind one door per purpose — `manapip::glyph` for the mana
symbols, `cardrail::MARK_GLYPHS` for the keyword strip's fifteen marks,
`cardcrest::GLYPHS` for the three the identity column wears — because a
scattered `'\u{e6xx}'` is a decision nobody can audit later. All three
doors are in `baylee-client-core`, which draws nothing, so the set in use
can be read without opening a renderer, and each door's doc comment
carries the date its codepoints were held against the table.
