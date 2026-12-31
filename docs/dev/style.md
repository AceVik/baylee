# Writing documentation

[Documentation](../README.md) › Working here

**What this is.** The rules for every page in `docs/`. **For** whoever writes
or changes a page, person or AI agent.

**In short.** A page begins by saying what it is, for whom, and the short
version. It describes how things are, not how they came to be. A word means
one thing. Facts come from the code. Look at your page as a picture before you
push it.

Many older pages do not follow this yet. Bring a page closer to it when you
change it.

## How a page begins

Every page opens the same way, so a reader knows within ten seconds whether to
stay:

```markdown
# Title, as a reader would say it

[Documentation](../README.md) › Section

**What this is.** One or two sentences. **Normative**, if it is. **For** whom.

**In short.** At most five sentences: what a reader who stops here must know.
```

## What a page says

- **How it is, not how it came.** No dates, no "since #123", no "used to". A
  change of behaviour goes into the page as the new behaviour. Its story goes
  into the commit, or into `docs/history/` when it is worth keeping.
- **A decision keeps its reason, not its stamp.** Write "five minutes, so a
  phone call does not lose a match", not who decided it and when.
- **Facts come from the code.** Before you write a number, a name or a limit,
  open the code that holds it. A value that changes often is named by its
  constant, not repeated.
- **One home per subject.** Say a thing once and link to it. An overview may
  repeat one sentence of what it links to, never a table.
- **Plain words.** Short sentences, active verbs, the common word. A word the
  reader cannot know yet is explained where it first stands. Say *you* to
  players and operators.
- **A word means one thing.** [The dictionary](../dictionary.md) decides. A
  new word is added there in the same change.
- **The product is Baylee.** Magic: The Gathering is named only to say what
  Baylee plays. Pages for players do not name the outside collection of card
  scripts.
- **Nothing that helps an attacker of a running server**, no player's name, no
  secret, no other company's art.

## How long a page may be

| Kind of page | Lines at most |
| --- | --- |
| Front door, start page of a folder | 150 |
| Overview ("Baylee in pictures") | 150, and one diagram |
| Guide for players or operators | 350 |
| Reference page | 600 |
| One section | 120 |

A page that outgrows its limit is split by subject.

## Tables and lists

A phone shows about 35 characters a line. A table has two columns, three when
every cell is a few words. Anything wider is a list of bold terms.

## Diagrams

A diagram earns its place when it replaces three paragraphs. There are two
kinds.

**Mermaid, in the text**, for everything that changes with the code: message
sequences, states, small flows. GitHub draws it, and it is reviewed with the
text. Keep it narrow: a sequence has at most three participants and fifteen
steps, a flowchart runs top-down with at most three boxes side by side. Use
no colours of your own; they do not follow the reader's theme.

**A drawn picture**, where layout carries the meaning and the subject changes
rarely. Its sources are `docs/images/diagrams/<name>.wide.svg.in` and
`<name>.narrow.svg.in`: the narrow one is drawn anew for a phone, 400 pixels
wide, and is not the wide one made small. `cargo tools art diagrams` puts the
colours of `palette.toml` into both and writes a dark and a light picture of
each; a test fails when one is out of date. The page picks one of the four
with `<picture>`, as [The whole system](../overview/system.md) does.

Both kinds use the same marks:

| Mark | Means |
| --- | --- |
| rounded box | a running program, or one step in a picture of steps |
| hexagon | the rules engine |
| cylinder | stored data |
| dashed frame | one operator's machines |
| solid arrow | connects to, or leads to |
| dotted arrow | starts, or begins again |
| steel blue | on the player's device |
| teal | at a gateway |
| gold | at Baylee Central |
| violet | runs the rules |

A picture has an `alt` text that says in full sentences what it shows.

## Pointing at a page from code

Write the path and, where it helps, the section's exact title:
`docs/protocol/rules-revision.md §"Rules revision"`. When you move or rename
a page or a section, find every place that names it
(`rg 'docs/protocol/rules-revision\.md'`) and change it in the same commit.
