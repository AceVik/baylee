# README pictures

[Documentation](../../README.md) › Pictures

**What this is.** An index of the client screenshots in the two READMEs.
**For** anyone replacing a picture or checking its credits.

**In short.** The table uses the same picture in both languages. For the
other screens choose the file with `.de` for German. All are WebP files.
The table measures 1200×703 pixels and the others 1600×900.

| File | What it shows | Card images |
| --- | --- | --- |
| `table.webp` | the 3D table in a four-player Commander game; the same picture as `web/site/img/shot-hero.webp` (release 0.4.4, 20.12.2026) | yes |
| `lobby.webp`, `lobby.de.webp` | the lobby | no |
| `play.webp`, `play.de.webp` | the step behind *Play*: table, draft, against the house, LAN party | no |
| `book.webp`, `book.de.webp` | the profile's book, opened at the awards | no |

The card images in `table.webp` are © Wizards of the Coast, provided by
[Scryfall](https://scryfall.com). They are not covered by this repository's
licence (AGPL-3.0); they are shown as unofficial Fan Content under Wizards of
the Coast's
[Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy),
as the game draws them and only scaled, and no Universes Beyond card appears
among them. What is staged in the picture, and how its cards were checked, is
in [web/site/img/README.md](../../../web/site/img/README.md). Every place that
shows it credits "Card images: Scryfall · © Wizards of the Coast" beside it.

The other six were taken on 24.12.2026 with a `dev-control` client of the
branch that became 0.5.1 (`claude/book-chapters`), offline at 1920×1080, with
`BAYLEE_DEV_NOW` on a day in November so that no holiday look is in them. The
player, the ranks and the awards are the harness's fixture (`POST /seed`);
nobody holds them. The cards in the painting are painted ones of our own.

A new picture with cards is dealt from the showcase decks
(`data/decks/showcase/`, every printing pinned and none Universes Beyond),
and `cargo tools site showcase --fetch-bulk` passes before it is committed
(`docs/dev/media.md` §"Pictures for publication").
