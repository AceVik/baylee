# Commander PPO on the laptop, December 3, 2026

The Commander pilot started from the eight-update control checkpoint. All 32 training games passed native admission, with 2,020 recorded action probabilities. The trainer replayed those probabilities and accepted eight PPO updates covering 295 action decisions in the sampled minibatches.

| Strict K2 comparison | Candidate wins | Control wins | Aborted |
| --- | ---: | ---: | ---: |
| Commander, first seed set | 55 | 49 | 24 |
| Commander, second seed set | 51 | 47 | 30 |
| Commander, evenly weighted deck pairings | 51 | 49 | 12 |
| Standard transfer | 32 | 32 | 0 |

Across the Commander runs, the candidate won both seats six times and the control won both seats zero times. The runs tested the same eight reserved deck lists under three seed sets. The evenly weighted run covered all 56 directed pairings between distinct decks. The 66 aborts limit the comparison. Most were at attack declarations, numeric choices, coupled block declarations or repeated priority.

The comparisons used the strict research decoder with the tactical layer disabled. The live Ranked seat uses the existing account, tactical policy and expert fallback. The Commander comparisons used the eight-update research control. A paired strength comparison against the original assisted live model remains open.

| Checkpoint | SHA-256 |
| --- | --- |
| Eight-update control | `90065dc5150f4660f8d09b2777929d57a9ec9f113a066e39962684f5c94d4f01` |
| Commander PPO | `d67bfbbf49460fc82f0f021eb73474315726188e1326f568b177a806535e54f4` |

The verified checkpoints, manifests and evaluation reports are in the laptop's handover workspace. The live model uses the K0 and K2 graphs from the verified FP32 export.
