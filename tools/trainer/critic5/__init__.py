"""A whole network fitted as the PPO critic (`recurrent_ppo4 --critic-checkpoint`).

`--critic-prefit-steps` fits only `seat_value_head` on a frozen trunk. Here the trunk learns too:
the critic is a separate network, read only for its value, so its policy heads stay off and never
change. It reads every frame exactly as `prepare_policy_targets(critic=...)` will: its own memory
from zero at each history, a net decision at its recorded thinking depth (K2 in PPO collections),
any other decision at one step (`fit.frame_k`).

Data: several datasets (`--data DIR=WEIGHT:HOLD:DOMAIN[:SEATS]`, value_head6's sets), each with a
loss weight and a domain. A domain other than 0 gets an intercept on the value's logit in training
only, so the saved head stays calibrated for domain 0, the on-policy collections. Their histories
are the net's (`net`: the first answer by the net or the house is the net's) or all (`all`, for
sets where an agent or language model plays the seat).

Hold-outs: a game that seated a held-out deck in either seat (`seated_decks` of convert4's ready
markers) is the deck hold-out of its set, whatever its id; another game whose id is 0 modulo HOLD
is the game hold-out. Neither is trained on. The first `--data` is the newest on-policy collection:
the critic is measured on its hold-outs, and its own trained games give the fit side of the gap
(`metrics`, with Fable plan 3's step A thresholds).

The checkpoint written is the init's identity and rule structure with the trained `state_dict` and
the report (`critic5`): `load_policy`, and so `--critic-checkpoint`, reads it.

Fable plan 6 additions (`pilots`, `head`, `crossfit`, `rates`, `search`, `metrics`):

- Logit offsets per history by pilot class (own seat and opponents; `baylee` takes none, so domain 0
  stays calibrated), for the value and the move value, beside the per-dataset intercept.
- The loss is the cross-entropy of the seat win distribution (`PlayerNet4.seat_values`), not MSE on the
  side value, and a zero-initialised advantage head per candidate (`q = v.detach() + adv`) trains at
  covered decisions (`--no-advantage-head` turns it off; `--search-advantage` adds the pairwise term).
- `--critic-train-layers 9-12` trains the V1 tower only; per-group learning rates otherwise.
- `--fold A|B` splits by deal and drops byte-identical games first; `--rate-out` (or `--rate-only`)
  writes the other fold's per-frame V and Q (`rates.py` documents the file) for `train5
  --bc-advantage-weights`.
- `--report` carries the gates (`metrics.py`): STEP_A, the decision-frame, calibration-cell, prior,
  drift and teacher-rank gates, with `checkpoint_sha256` for `recurrent_ppo4 --critic-gate-report`.
The checkpoint's `state_dict` is unchanged (`load_policy` reads it strictly); the heads sit under
`critic5_heads`.
"""
