@../baylee-client/CLAUDE.md

This crate is the table half of the client: the rules above apply to it as they do to `baylee-client`, and `docs/client.md` is normative for both.
It must never name a module of `baylee-client`: what it needs of the lobby and the other screens, they tell it (`outside`), because the dependency runs from `baylee-client` to here.
