"""The Mana-AI's trainer (JAX): a small net that scores the legal payments of a cost.

The hardware path of the Mana-AI: the same code runs on a TPU, a GPU or a CPU.
Everything around it (labels, shards, evaluation, inference) is Rust:
`baylee_train::mana4`, `mana_data4`, `baylee-mana-net`.
"""
