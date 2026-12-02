"""Tensor update boundary shared by ordinary and frozen-trunk training."""
import torch

from .optimizer_groups import apply_relational_warmup


def policy_update_gate(args):
    """Record the sparse supervision gate in the checkpoint identity."""
    if not (args.train_policy_head_only and not args.distill_bundle
            and args.think_loss is None and args.thinking_revision == 1):
        return {}
    if args.train_pair_scalar_heads:
        return {"policy_update_gate": "weighted_heads_v1"}
    return {"candidate_update_gate": "weighted_choices_v1"}


def has_policy_supervision(batch, *, include_pair_scalar=False):
    """Whether the CPU batch has a weighted decision for a trainable policy head."""
    eligible = batch["step_valid"] & batch["is_decision"] & (batch["loss_weight"] > 0)
    head = batch["head"]
    mask = batch["cand_mask"]
    choices = (head == 0) & (mask.sum(dim=-1) > 1)
    subsets = (head == 1) & (mask & (batch["cand_free_mask"] > 0)).any(dim=-1)
    supervised = choices | subsets
    if include_pair_scalar:
        free_pairs = batch["pair_mask"] & (batch["pair_free_mask"] > 0)
        supervised = supervised | ((head == 2) & free_pairs.any(dim=-1)) | (head == 3)
    return bool((eligible & supervised).any())


def update_parameters(loss, net, optimizer, checkpoint_writer, schedule, update_number, profile=None):
    """Consume a loss only when it reaches trainable parameters.

    Passive recurrent observations still advance memory in the caller. With a
    frozen trunk they have no trainable loss; Adam, weight decay, and the update
    schedule must all stay unchanged. The caller clears gradients each batch.
    `profile` (opt-in) only stamps phase boundaries.
    """
    if not torch.isfinite(loss):
        raise FloatingPointError("Non-finite training loss")
    if profile is not None:
        profile.mark("finite_check")
    if not loss.requires_grad:
        return False
    loss.backward()
    if profile is not None:
        profile.mark("backward")
    torch.nn.utils.clip_grad_norm_(net.parameters(), 1.0, error_if_nonfinite=True)
    if profile is not None:
        profile.mark("clip")
    checkpoint_writer.before_mutation()
    apply_relational_warmup(optimizer, schedule, update_number)
    optimizer.step()
    if profile is not None:
        profile.mark("optimizer")
    return True
