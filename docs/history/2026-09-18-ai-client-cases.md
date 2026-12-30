# House AI in the client, third iteration

Built the native client with `--features dev-control` from `1763eee6`, which
contains the final AI policy, and used the repository's dev-control skill on
loopback port 28796. Each case selected expert in the real offline lobby and
answered the current pending question. The subsequent engine-only rebound
fix was verified by its regressions and the [full match rerun](../ai-results/iteration-3/README.md#paired-games).

1. **Planeswalker choice.** Human battlefield: Restoration Angel; AI
   battlefield: Jace, the Mind Sculptor. Both hands: Forest. On the AI's first
   turn, Jace used −1, returning the Angel to the human hand and leaving two
   loyalty. `jace-initial.json`, `jace-pass.json` and `jace-pass.png` record the
   result with no client action error.
2. **X draw and target.** AI battlefield: five Islands; AI hand: Commander's
   Insight and Forest. Human hand: Forest. During the human's first turn,
   expert tapped all five Islands, cast Insight and drew two cards. The AI
   library fell from 99 to 97 and its hand rose from two to three after the
   spell left it. Human hand and library stayed at one and 99. The resolved
   spell appeared in the graveyard; no client action error occurred.
   `draw-initial.json`, `draw-pass.json` and `draw-pass.png` record the case.

State dumps and screenshots are in `/tmp/baylee-ai-third-live/`; screenshots
stay outside the repository because they include card art. Both client
processes started for these cases were stopped afterwards.
