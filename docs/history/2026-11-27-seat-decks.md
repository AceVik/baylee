# Deck checks on a local gateway, 27 November 2026

- **Tests** reach no model. A scripted chat answers fixed objects
  (`deckbuild/tests.rs`), and a stand-in Messages API answers
  `llm::deckchat`. `deck build` is played end to end against it. The facts
  are read from a stand-in gateway. Measured against a real catalog
  (27.11.2026: a local gateway in `guests` mode on a copy of the full
  catalog, its default terms of 2026-10-21 in force): a fresh guest read
  both routes without accepting them; of the 25,824 cards this build plays
  completely, 3,846 are in the Standard pool, 25,185 in Highlander's and
  25,153 in Commander's; four seeds a format each lent a deck the host's
  check passed, none passed over but one Standard seed of more than sixty
  cards.
