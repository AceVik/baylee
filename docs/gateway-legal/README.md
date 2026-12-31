# A gateway's terms of use and privacy notice

Texts for anyone who runs a Baylee gateway. German is binding, English is a
translation. Not legal advice: each operator is responsible for the terms of
their own gateway.

| file | what |
| --- | --- |
| `gateway-terms.de.md`, `gateway-terms.en.md` | default terms of use, usable as they are: they name the operator only through the gateway's legal notice |
| `gateway-privacy-template.de.md`, `gateway-privacy-template.en.md` | a privacy notice template: it states what the gateway software processes out of the box, and the operator fills in the parts in square brackets (who they are, hosting, how long they keep records, logs and backups) and adds what they do on top |
| `official/` | the official gateway's own terms, with its privacy notice as § 16: the version in force and the next draft (`official/README.md`) |

The default terms describe the software as it ships: chat with friends,
groups and at the table is end-to-end encrypted and the gateway cannot read
it, the lobby chat is public and not encrypted, every game is recorded in full and
the software deletes no record by itself, players choose per game whether
others see their hidden cards in replays.
An operator who adds a purpose (training a computer opponent, language-model
seats) says so, with its legal basis and how to object.
Since version 2026-12-09 (09.12.2026) the default terms also say that the
operator runs the gateway on their own responsibility, that whoever
develops Baylee or runs Baylee Central does not run it unless its legal
notice names them, and that rights holders turn to the operator. Since version
2026-12-23 they say that administrators can follow a running game unseen. Since
2026-12-29 they also say what administrators see of finished games, and that
deck lists and hands need the operator's switch
(`BAYLEE_ADMIN_WATCH_EVERYTHING`) and a line in the privacy notice. Since
2026-12-31 they say what a public profile shows of finished games. A gateway
serving the defaults asks its players to accept each new version.

The text uses only the Markdown subset the client renders
(`crates/baylee-client-core/src/terms.rs`): `#`/`##` headings, paragraphs,
`**bold**`, `*italic*`, lists, rules and links; no tables, no HTML.

How a gateway serves and versions its terms, and how players accept them,
is described in `docs/protocol.md` §"Terms of use (WG-1)".
