"""Full-model FP32 recurrent PPO with exact current-policy prefix reconstruction.

Frozen behavior probabilities and complete terminal side-utility targets are
audited before updates. Every accepted update passes a whole-collection
behavior-divergence gate; rejected updates restore weights, optimizer and RNG.
The decisions without a certified probability are measured against the frozen
source, head by head (`policy_training4.drift`), and refuse an update only with
`--uncertified-target-kl`.
"""

from __future__ import annotations

import argparse
import copy
import json
import time
from pathlib import Path

import torch

import dataset4 as D4
import model4 as M
from policy_math4 import action_logprob_and_kl
from checkpoint4 import atomic_save


def compute_reverse_gae(
    values: torch.Tensor,
    outcomes: torch.Tensor,
    step_valid: torch.Tensor,
    is_terminal: torch.Tensor,
    gamma: float,
    gae_lambda: float,
    bootstrap_value: torch.Tensor | None = None,
    bootstrap_advantage: torch.Tensor | None = None,
) -> tuple[torch.Tensor, torch.Tensor]:
    """Computes reverse-time GAE(gamma, lambda) across `[B, U]` (`P0-5`)."""
    B, U = values.shape
    device = values.device
    gae = (torch.zeros(B, device=device, dtype=torch.float32) if bootstrap_advantage is None
           else bootstrap_advantage.detach().to(device).clone())
    adv_out = torch.zeros((B, U), device=device, dtype=torch.float32)
    ret_out = torch.zeros((B, U), device=device, dtype=torch.float32)

    for t in reversed(range(U)):
        term_t = is_terminal[:, t]
        valid_t = step_valid[:, t]
        v_t = values[:, t].detach()
        r_term = outcomes[:, t]
        at_boundary = torch.ones(B, dtype=torch.bool, device=device) if t == U - 1 else ~step_valid[:, t + 1]
        needs_bootstrap = valid_t & ~term_t & at_boundary
        if needs_bootstrap.any() and bootstrap_value is None:
            raise ValueError("Nonterminal sequence boundary requires the actual next-state value")
        boot = torch.zeros(B, device=device) if bootstrap_value is None else bootstrap_value.detach().to(device)
        v_next = boot if t == U - 1 else torch.where(at_boundary, boot, values[:, t + 1].detach())
        delta = torch.where(term_t, r_term - v_t, gamma * v_next - v_t)
        updated = delta + gamma * gae_lambda * (~term_t).float() * gae
        gae = torch.where(valid_t, updated, gae)
        adv_out[:, t] = torch.where(valid_t, gae, 0.0)
        ret_out[:, t] = torch.where(valid_t, v_t + gae, 0.0)

    return adv_out, ret_out


# Collated bytes a frame on an E10 collection of 256 histories: 163 kB on average in 32-lane
# batches and 243 kB in 128-lane ones, at most 446 kB. A batch pads every frame to its longest
# menu (`cand_dsl` is most of it), so wider batches pad more; the rows a worker decodes come to
# 17 to 36 % of its batch on average, at most 82 %.
COLLATED_FRAME_BYTES = 512 * 1024


def loader_workers(requested, cores, lanes, unroll, shm, available):
    """Forked collation workers: `requested`, or with -1 the cores less two, as many as fit even if
    every batch is as large as the largest seen; else none.

    With one batch ahead a worker, a worker holds one batch at a time: building it (its rows, then
    the padded batch), handing it over (the batch and its copy in /dev/shm) or waiting with it in
    /dev/shm; the parent holds up to two. So /dev/shm (`shm` bytes) holds a batch per worker and two
    more, in 0.8 of it (a full tmpfs ends a worker by SIGBUS); memory holds each worker's own pages
    and two batches, and the parent's two, in 0.8 of `available`."""
    if requested >= 0:
        return requested
    from training4.memory_budget import WORKER_BASE
    batch = lanes * unroll * COLLATED_FRAME_BYTES
    by_shm = int(.8 * shm // batch) - 2
    by_memory = int((.8 * available - 2 * batch) // (WORKER_BASE + 2 * batch))
    return max(0, min(cores - 2, by_shm, by_memory))


def host_budget():
    """(bytes of /dev/shm this user may hold, bytes of memory available now); 0 where unknown."""
    from training4.memory_budget import memory_limit, shm_limit
    try:
        shm = shm_limit()[0]
    except ValueError:
        shm = 0
    available = next((int(line.split()[1]) * 1024 for line in Path('/proc/meminfo').read_text().splitlines()
                      if line.startswith('MemAvailable:')), 0)
    return shm, min(available, memory_limit()[0])


def print_cache_key(args,source,source_hash,audit_lanes):
    """{"key", "inputs"} of this run's pass cache, from the checkpoints' digests and the admitted
    collection; no model is built (`--print-cache-key`, the kernel's pull before the fit)."""
    from .checkpoint import native_source_digest
    from . import passcache
    from policy_training4.admission import select_learner_histories
    critic_hash=None
    if args.critic_checkpoint:
        critic_path=Path(args.critic_checkpoint).expanduser()
        if critic_path.is_dir():critic_path=critic_path/'net.pt'
        critic_hash=native_source_digest(critic_path)
    why=passcache.cacheable(args)
    if why:
        return dict(key=None,why=why)
    dataset=D4.TrajectoryDataset4(Path(args.rollout_data).expanduser(),split='train',
                                 encoder_version=source['encoder_version'],unroll_len=args.unroll,max_shards=0)
    try:
        select_learner_histories(dataset,args.admission,source_hash)
        inputs=passcache.cache_inputs(args,dataset,source_hash,critic_hash,audit_lanes)
    finally:
        dataset.store.close()
    return dict(key=passcache.cache_key(inputs),inputs=inputs)


def main() -> None:
    """`_main`; a stop request (SIGTERM) that reached a safe point exits with `preempt.EXIT_PREEMPTED`
    after the state of the last finished step is saved."""
    import sys
    from . import preempt
    try:
        _main()
    except preempt.Preempted as stop:
        import signal
        signal.signal(signal.SIGTERM,signal.SIG_IGN)   # saved: a second request changes nothing
        print(f'[preempted] {stop}: what was done is saved (checkpoint or pass cache); rerun with --resume last.pt if it exists',flush=True)
        sys.exit(preempt.EXIT_PREEMPTED)


def _main() -> None:
    import os
    from contextlib import ExitStack
    from .checkpoint import load_policy,training_payload,restore_training,native_source_digest,native_verify_admission
    from .checkpoint import validate_resume_probability,FULL_PPO_CONTRACT_VERSION,BEHAVIOR_PROBABILITY_REFERENCES
    from .forward import episode_prefixes
    from .optimization import transactional_update,collection_divergence,source_readouts
    from policy_training4.drift import Drift,CONTRACT as DRIFT_CONTRACT
    from .supervised import supervised_loss
    from policy_training4.targets import prepare_policy_targets,BEHAVIOR_DENOMINATORS
    from policy_training4.breakdown import AdvantageBreakdown
    ap=argparse.ArgumentParser(description='FP32 full-model recurrent PPO with current-policy burn-in and collection-wide KL rollback')
    ap.add_argument('--init',required=True)
    ap.add_argument('--rollout-data','--rollout',dest='rollout_data',required=True)
    ap.add_argument('--admission',required=True,help='Rust-certified collection admission JSON bound to source and dataset')
    ap.add_argument('--out',required=True)
    ap.add_argument('--resume',default='')
    ap.add_argument('--new-columns-lr',type=float,default=None,metavar='LR',
                    help='Encoder11 only: its own AdamW group, at this rate, for exactly the input columns Encoder 11 added '
                    '(entity_proj.0 and cand_proj.0 beyond the Encoder 10 widths); default: the rate of --lr. '
                    'Logs their L2 norm at start and end')
    ap.add_argument('--audit-only',action='store_true')
    ap.add_argument('--gradient-probe',action='store_true',
                    help='Like --audit-only, then the PPO policy gradient of each half of the learner histories '
                    'at the source weights (--batch-size lanes): their cosine, and the norms of the policy and '
                    'value gradients over all parameters and the trunk alone (recurrent_ppo4.probe); no update')
    ap.add_argument('--advantage-breakdown',action='store_true',
                    help='With --audit-only or --gradient-probe: the audit\'s decisions by prompt kind and chosen '
                    'action variant, certified and not, with their advantage and chosen probability; Priority '
                    'split by whether the menu offered a mana ability (policy_training4.breakdown)')
    ap.add_argument('--behavior-denominator',choices=BEHAVIOR_DENOMINATORS,default=None,
                    help='PPO denominator: the recorded executed-action probability (default) or, for '
                    'exploration records (eval4 --explore-rules), their behaviour mixture; such data names one')
    ap.add_argument('--anchor-data',default='')
    ap.add_argument('--anchor-mix-weight',type=float,default=.25)
    ap.add_argument('--batch-size',type=int,default=4)
    ap.add_argument('--unroll','--unroll-len',dest='unroll',type=int,default=32)
    ap.add_argument('--thinking-steps',type=int,default=2)
    ap.add_argument('--epochs',type=int,default=1)
    ap.add_argument('--max-steps',type=int,default=32)
    ap.add_argument('--max-shards',type=int,default=0)
    ap.add_argument('--lr',type=float,default=2e-5)
    ap.add_argument('--target-kl',type=float,default=.02)
    ap.add_argument('--uncertified-target-kl',type=float,default=None,
                    help='Refuse an update, and the publication, whose decisions without a probability (attackers, '
                    'blockers, payments, aliased menus) drifted from the source by more than this mean KL in any '
                    'head; without it the drift is measured and reported')
    ap.add_argument('--clip-eps',type=float,default=.2)
    ap.add_argument('--beta-kl',type=float,default=.02,help='Sampled behavior-divergence regularizer')
    ap.add_argument('--beta-kl-by-format',default='',metavar='standard=B,highlander=B,commander=B',
                    help='With --episode-batch: the sampled behavior-divergence weight of each decision is its '
                    'history\'s format\'s (the format of the source run\'s --shape, `recurrent_ppo4.formats`), not '
                    'the one --beta-kl. In a generation whose collection policy is the source this KL to the '
                    'collection is the KL anchor to the source')
    ap.add_argument('--pilot-class',default='',
                    help='A policy with a pilot table is replayed as this class (a class name or terra-low), the '
                    'row the export baked into the net that collected: the viewing seat\'s token gets that row as a constant')
    ap.add_argument('--gamma',type=float,default=1.)
    ap.add_argument('--gae-lambda',type=float,default=1.,
                    help='GAE lambda of the advantages (gamma stays 1). Below 1 only with --critic-checkpoint and '
                    '--critic-gate-report: the critic\'s values are then bootstrapped')
    ap.add_argument('--critic-gate-report',default='',metavar='PATH',
                    help='The gate report `train_critic5 --report` wrote for --critic-checkpoint; its drift gate '
                    'must have passed (required for --gae-lambda below 1)')
    ap.add_argument('--episode-batch',type=int,default=0,
                    help='Whole-episode steps (recurrent_ppo4.episodes): each optimizer step accumulates the gradient '
                    'of this many complete learner histories, run in --batch-size lanes; 0 keeps segment updates')
    ap.add_argument('--audit-every',type=int,default=1,
                    help='With --episode-batch: the whole-collection behavior gate runs after every this many steps and '
                    'at the end of each epoch; a failed gate restores the last audited weights, optimizer and RNG and stops')
    ap.add_argument('--tf32-steps',action='store_true',
                    help='With --episode-batch on CUDA: the optimizer steps run their matmuls in TF32; every replay, '
                    'source readout and gate stays FP32')
    ap.add_argument('--audit-batch-size',type=int,default=0,
                    help='Lanes of every full-collection pass: the probability replay, the source readouts and each '
                    'behavior gate; 0 runs them in --batch-size lanes. A history keeps its lane, so the count sets '
                    'the speed of a pass (one kernel launch serves more histories), not what it measures')
    ap.add_argument('--critic-prefit-steps',type=int,default=0,
                    help='Before the advantages: this many AdamW steps on the value head alone (seat_value_head; '
                    'trunk and policy frozen and checked bitwise) with PPO\'s value loss, on --critic-prefit-data '
                    'or, with --critic-prefit-same-data, on the admitted histories; games 7 mod 8 held out. '
                    '0 keeps the source head (recurrent_ppo4.critic)')
    ap.add_argument('--critic-prefit-data',default='',
                    help='An older collection (same encoder and rules) whose net-played histories the head is '
                    'fitted on; this collection is then the hold-out it never saw')
    ap.add_argument('--critic-prefit-same-data',action='store_true',
                    help='Fit the head on this collection\'s own games instead: the baseline has then seen the '
                    'outcomes of the advantages it supplies and pulls them toward zero (Fable plan 3); '
                    'keep the reported fit-to-hold-out gap within 2 %%')
    ap.add_argument('--critic-prefit-lr',type=float,default=1e-4)
    ap.add_argument('--critic-prefit-batch',type=int,default=4096,help='Frames per pre-fit step')
    ap.add_argument('--critic-prefit-stride',type=int,default=8,
                    help='The pre-fit records every this-many-th frame of a history (about 25 kB each at d_model 640)')
    ap.add_argument('--critic-checkpoint',default='',
                    help='A separately trained value network (full checkpoint, same encoder and rules as the data) '
                    'whose value is the advantages\' baseline instead of the policy\'s own head; the policy '
                    'checkpoint still acts, is replayed and gated. With --critic-prefit-steps its head is pre-fit')
    ap.add_argument('--critic-same-collection',action='store_true',
                    help='Let --critic-checkpoint be a critic whose train_critic5 report lists this collection among '
                    'its training data: its values have then seen these outcomes and pull the advantages toward '
                    'zero. Recorded in the contract')
    ap.add_argument('--value-trunk-grad',choices=('on','off'),default='on',
                    help='off: the value loss trains seat_value_head alone; the trunk, thinking block, recurrent '
                    'cell and h_norm learn from the policy loss only (the head reads its input detached)')
    ap.add_argument('--loader-workers',type=int,default=-1,
                    help='Forked DataLoader workers that encode and collate the rows of every full-collection pass '
                    'and step ahead of the model (same batches, bitwise the same run); -1: the cores less two, '
                    'as many as half of /dev/shm and of the available memory hold (`loader_workers`); '
                    '0: this process. Each holds at most one batch in /dev/shm')
    ap.add_argument('--collation',choices=('python','native'),default='python',
                    help='native: the Rust service (trajectory_cache4 collate) decodes, pads and writes every batch '
                    'of the full-collection passes and episode steps on --collation-threads threads, one batch '
                    'ahead of the model, bit for bit the batches of the Python path; python: the forked '
                    '--loader-workers (kept selectable for one release)')
    ap.add_argument('--collation-threads',type=int,default=-1,
                    help='With --collation native: threads of the service; -1: the cores less two, at least one')
    ap.add_argument('--checkpoint-every',type=int,default=10,metavar='N',
                    help='With --episode-batch: besides each gate and epoch end, write last.pt every N steps with '
                    'the steps since the gate and the gated state a failed gate restores, so a resume continues at '
                    'the exact group and gate schedule (0: at gates only). Not part of the experiment contract')
    ap.add_argument('--keep-checkpoints',type=int,choices=(1,2),default=2,
                    help='last.pt, and with 2 the one before it as last.prev.pt')
    ap.add_argument('--max-quarantine-fraction',type=float,default=.005,
                    help='With --episode-batch: a group whose data fails or whose loss is non-finite is skipped and '
                    'counted; more than this share of the run\'s groups stops the run with an error')
    ap.add_argument('--nonfinite-patience',type=int,default=3,
                    help='With --episode-batch: this many consecutive non-finite groups roll back once to the last good '
                    'checkpoint; as many again after it stop the run with an error')
    ap.add_argument('--cache-dir',default='',metavar='DIR',
                    help='Content-addressed cache of the policy-targets pre-pass and the source readouts '
                    '(recurrent_ppo4.passcache): DIR/<key>/ is loaded when its key matches and a sample of its '
                    'histories replays within tolerance, else (re)computed there, in chunks a stopped run resumes')
    ap.add_argument('--cache-verify-histories',type=int,default=8,
                    help='Histories replayed to verify a loaded cache or a resumed pass')
    ap.add_argument('--cache-flush-seconds',type=float,default=300.,
                    help='A pass writes its finished batches to the cache at least this often')
    ap.add_argument('--cache-import',default='',metavar='DIR',
                    help='A finished pre-pass of the trainer before the cache (MANIFEST.json and the memmaps, raw or '
                    '.zst, as colab:rl/cache/g1-503c56ac0a/): written into --cache-dir as this run\'s pre-pass when its '
                    'manifest names this run\'s inputs, then verified like any loaded cache')
    ap.add_argument('--collation-ahead',type=int,default=2,
                    help='With --collation native: batches requested ahead of the one the model reads')
    ap.add_argument('--print-cache-key',action='store_true',
                    help='Print {"key": ...} of the cache this run would read or write and exit (no model is run)')
    ap.add_argument('--seed',type=int,default=31431)
    ap.add_argument('--device',choices=('cpu','cuda'),default='cpu')
    args=ap.parse_args()
    if args.checkpoint_every<0 or args.nonfinite_patience<1 or not 0<=args.max_quarantine_fraction<1:
        ap.error('Invalid --checkpoint-every, --nonfinite-patience or --max-quarantine-fraction')
    if (min(args.batch_size,args.unroll,args.epochs,args.max_steps)<1 or args.lr<=0
            or not 0<args.clip_eps<1 or args.target_kl<=0 or args.beta_kl<0 or args.anchor_mix_weight<0
            or (args.new_columns_lr is not None and not args.new_columns_lr>0)):
        ap.error('Invalid PPO settings')
    if args.episode_batch<0 or args.audit_every<1:
        ap.error('--episode-batch must be non-negative and --audit-every positive')
    if args.loader_workers<-1:
        ap.error('--loader-workers must be -1 (automatic) or more')
    if args.collation_threads<-1 or args.collation_threads==0:
        ap.error('--collation-threads must be -1 (automatic) or positive')
    if args.advantage_breakdown and not (args.audit_only or args.gradient_probe):
        ap.error('--advantage-breakdown reports an audit: use it with --audit-only or --gradient-probe')
    if args.audit_batch_size<0:
        ap.error('--audit-batch-size must be non-negative')
    audit_lanes=args.audit_batch_size or args.batch_size
    if args.audit_every>1 and not args.episode_batch:
        ap.error('--audit-every needs --episode-batch: segment updates are gated one by one')
    if args.beta_kl_by_format and not args.episode_batch:
        ap.error('--beta-kl-by-format belongs to --episode-batch')
    if args.beta_kl_by_format:
        from .formats import parse_beta_by_format
        try:
            beta_by_format=parse_beta_by_format(args.beta_kl_by_format)
        except ValueError as error:
            ap.error(str(error))
    if args.episode_batch and args.anchor_data:
        ap.error('--episode-batch takes no supervised anchor')
    if args.tf32_steps and (not args.episode_batch or args.device!='cuda'):
        ap.error('--tf32-steps belongs to --episode-batch on CUDA')
    if args.uncertified_target_kl is not None and not 0<args.uncertified_target_kl<float('inf'):
        ap.error('--uncertified-target-kl must be positive and finite')
    if (args.critic_prefit_steps<0 or not 0<args.critic_prefit_lr<float('inf')
            or args.critic_prefit_batch<1 or args.critic_prefit_stride<1):
        ap.error('Invalid critic pre-fit settings')
    if bool(args.critic_prefit_steps)!=(bool(args.critic_prefit_data)+args.critic_prefit_same_data==1):
        ap.error('--critic-prefit-steps needs exactly one of --critic-prefit-data DIR (an older collection) '
                 'and --critic-prefit-same-data, and they need it')
    if args.critic_same_collection and not args.critic_checkpoint:
        ap.error('--critic-same-collection belongs to --critic-checkpoint')
    if args.thinking_steps!=2 or args.max_shards or args.gamma!=1:
        ap.error('Full-model pilot requires fixed K2, all shards and gamma=1')
    if not 0<args.gae_lambda<=1:
        ap.error('--gae-lambda must be in (0, 1]')
    if args.gae_lambda<1 and not (args.critic_checkpoint and args.critic_gate_report):
        ap.error('--gae-lambda below 1 needs --critic-checkpoint and --critic-gate-report (a critic whose drift '
                 'gate passed); without them the targets are complete terminal returns, lambda=1')
    if args.critic_gate_report and args.gae_lambda==1:
        ap.error('--critic-gate-report belongs to --gae-lambda below 1')
    resume_saved = None
    if not args.print_cache_key:
        from . import preempt
        preempt.install()
    if args.resume:
        resume_saved = torch.load(Path(args.resume).expanduser(),map_location='cpu',weights_only=False)
        validate_resume_probability(resume_saved)
    os.environ.setdefault('CUBLAS_WORKSPACE_CONFIG',':4096:8')
    torch.use_deterministic_algorithms(True)
    cores=len(os.sched_getaffinity(0))
    # Every core this process may run on, unless the operator caps it with OMP_NUM_THREADS.
    torch.set_num_threads(int(os.environ.get('OMP_NUM_THREADS') or cores))
    shm,available=host_budget()
    native=0
    if args.collation=='native':
        # One process writes every batch: no forked workers, nothing but the batches ahead in /dev/shm.
        native=args.collation_threads if args.collation_threads>0 else max(1,cores-2)
        workers=0
    else:
        workers=loader_workers(args.loader_workers,cores,max(audit_lanes,args.batch_size),args.unroll,shm,available)
    print(f'[loader] cores={cores} collation={args.collation} collation_threads={native} collation_workers={workers} '
          f'shm_gib={shm/2**30:.1f} available_gib={available/2**30:.1f}',flush=True)
    torch.manual_seed(args.seed)
    import random
    import numpy as np
    random.seed(args.seed);np.random.seed(args.seed)
    device=torch.device(args.device)
    source_path=Path(args.init).expanduser()
    if source_path.is_dir():source_path=source_path/'net.pt'
    source_hash=native_source_digest(source_path)
    source=torch.load(source_path,map_location='cpu',weights_only=False)
    if args.print_cache_key:
        print(json.dumps(print_cache_key(args,source,source_hash,audit_lanes)),flush=True)
        return
    net=load_policy(source,device,args.pilot_class)
    # Forward values are unchanged; only the value loss's gradient stops at the head's input.
    net.detach_value_input=args.value_trunk_grad=='off'
    critic=critic_hash=None
    if args.critic_checkpoint:
        critic_path=Path(args.critic_checkpoint).expanduser()
        if critic_path.is_dir():critic_path=critic_path/'net.pt'
        critic_hash=native_source_digest(critic_path)
        if args.critic_gate_report:
            from .critic_gate import read_gate_report
            try:
                gate=read_gate_report(args.critic_gate_report,critic_hash,need_probe=not (args.gradient_probe or args.audit_only))
            except ValueError as error:
                ap.error(str(error))
        critic_saved=torch.load(critic_path,map_location='cpu',weights_only=False)
        critic=load_policy(critic_saved,device)
        critic_encoder=critic_saved['encoder_version']
        # The collections a train_critic5 critic was fitted on (`critic5.sets` with trained histories).
        critic_trained_on={entry['fingerprint'] for entry in critic_saved.get('critic5',{}).get('sets',())
                           if entry['splits']['train']['histories']}
        del critic_saved
    native_verify_admission(Path(args.rollout_data).expanduser(),source_path,Path(args.admission).expanduser())
    with ExitStack() as resources:
        dataset=D4.TrajectoryDataset4(Path(args.rollout_data).expanduser(),split='train',
                                     encoder_version=source['encoder_version'],unroll_len=args.unroll,max_shards=0)
        resources.callback(dataset.store.close)
        # Every full-collection pass and step reads its rows through these workers or the native
        # service; same batches.
        dataset.collate_workers=workers
        dataset.native_collation=native
        dataset.native_ahead=args.collation_ahead
        if dataset.structure.digest!=net.rules.digest:
            raise ValueError('Rollout and policy rule catalogs differ')
        from policy_training4.admission import select_learner_histories, check_audit
        if critic is not None and (critic.rules.digest!=dataset.structure.digest
                                   or critic_encoder!=dataset.encoder_version):
            raise ValueError('Critic and rollout encoder or rule catalog differ')
        if critic is not None and (dataset.fingerprint in critic_trained_on)!=args.critic_same_collection:
            raise ValueError('The critic checkpoint was trained on this collection: its values have seen these '
                             'outcomes; read it here only with --critic-same-collection'
                             if not args.critic_same_collection else
                             '--critic-same-collection, but the critic checkpoint was not trained on this collection')
        admission=select_learner_histories(dataset,args.admission,source_hash)
        prefit=None
        if args.critic_prefit_steps:
            from .critic import critic_prefit, net_histories
            fit_data=None
            if args.critic_prefit_data:
                fit_data=D4.TrajectoryDataset4(Path(args.critic_prefit_data).expanduser(),split='train',
                                              encoder_version=dataset.encoder_version,unroll_len=args.unroll,
                                              max_shards=0)
                resources.callback(fit_data.store.close)
                if fit_data.structure.digest!=dataset.structure.digest:
                    raise ValueError('Critic pre-fit data and rollout rule catalogs differ')
                if fit_data.fingerprint==dataset.fingerprint:
                    raise ValueError('Critic pre-fit data is this collection; fitting on it needs --critic-prefit-same-data')
                fit_data.collate_workers=workers
                fit_data.native_collation=native
                net_histories(fit_data)
            prefit=critic_prefit(critic or net,dataset,device,audit_lanes,args.critic_prefit_steps,
                                 args.critic_prefit_lr,args.critic_prefit_batch,args.critic_prefit_stride,args.seed,
                                 fit_data=fit_data)
            fit_data=None
        from . import passcache
        cache=None
        if args.cache_dir:
            why=passcache.cacheable(args)
            if why:
                print(f'[cache] off: {why}',flush=True)
            else:
                cache=passcache.PassCache(args.cache_dir,passcache.cache_inputs(args,dataset,source_hash,critic_hash,audit_lanes),
                                          args.cache_flush_seconds)
                print('[cache] '+json.dumps(dict(key=cache.key,directory=str(cache.directory),
                      targets='complete' if cache.targets.done else f'{len(cache.targets.chunks())} chunks',
                      source='complete' if cache.source.done else f'{len(cache.source.chunks())} chunks'),sort_keys=True),flush=True)
                if args.cache_import and not cache.targets.done:
                    from policy_training4.targets import _learner_histories,probability_contract
                    def scan():
                        kinds={}
                        chosen=_learner_histories(dataset,probability_contract(dataset.meta),kinds)
                        return [list(map(int,h)) for h in chosen],{str(k):v for k,v in kinds.items()}
                    cache.targets.discard()
                    started=time.monotonic()
                    passcache.import_legacy(args.cache_import,cache.targets,dataset,cache.inputs,source_hash,critic_hash,scan,
                                            Path(args.admission).expanduser())
                    print(f'[cache] imported {args.cache_import} in {time.monotonic()-started:.1f} s',flush=True)
        targets_kwargs=dict(denominator=args.behavior_denominator,gae_lambda=args.gae_lambda)
        admitted=list(dataset.trajectories)
        verified=None
        for attempt in (0,1):
            started=time.monotonic()
            try:
                audit=prepare_policy_targets(net,dataset,device,batch_size=audit_lanes,board_chunk=0,critic=critic,thinking_steps=2,
                                             breakdown=AdvantageBreakdown(dataset) if args.advantage_breakdown else None,
                                             journal=None if cache is None else cache.targets,behavior_memory=False,
                                             max_quarantine_fraction=args.max_quarantine_fraction,**targets_kwargs)
                seconds=time.monotonic()-started
                if cache is not None and cache.targets.loaded:
                    sample=passcache.sample_histories(dataset,args.cache_verify_histories)
                    verified,report=passcache.verify_targets(net,critic,dataset,audit,device,audit_lanes,sample,**targets_kwargs)
                    resources.callback(verified._policy_targets_directory.cleanup)
                    print('[cache] targets verified '+json.dumps(dict(report,load_seconds=round(seconds,1),
                          verify_seconds=round(time.monotonic()-started-seconds,1),
                          compute_seconds=passcache.timing(cache,'targets')),sort_keys=True),flush=True)
                elif cache is not None:
                    passcache.timing(cache,'targets',seconds)
                    print(f'[cache] targets computed in {seconds:.1f} s',flush=True)
                break
            except passcache.CacheMismatch as error:
                if attempt or cache is None:
                    raise
                if hasattr(dataset,'ppo_cache'):
                    dataset._policy_targets_directory.cleanup()
                    del dataset.ppo_cache,dataset._policy_targets_directory
                dataset.trajectories=admitted
                cache.reject(error)
        resources.callback(dataset._policy_targets_directory.cleanup)
        check_audit(admission,audit)
        critic=None  # its values are in the target cache
        if prefit is not None:
            prefit['advantage_std_before_normalization']['fitted']=audit['advantage_std_before_normalization']
            audit['critic_prefit']=prefit
            print('[critic-prefit] '+json.dumps(prefit,sort_keys=True),flush=True)
        # Every policy likelihood is replayed before the first optimizer update.
        if args.audit_only or args.gradient_probe:
            report=dict(admission=admission,probability_replay=audit)
            if args.gradient_probe:
                from .episodes import step_matmul
                from .probe import gradient_probe
                with step_matmul(args.tf32_steps):
                    report['gradient_probe']=gradient_probe(net,dataset,episode_prefixes(dataset),device,
                                                            args.batch_size,args.clip_eps,args.beta_kl)
            print(json.dumps(report,sort_keys=True),flush=True)
            return
        prefixes=episode_prefixes(dataset)
        if args.beta_kl_by_format:
            from .formats import segment_betas
            args.beta_segments,format_histories=segment_betas(dataset,beta_by_format)
            print('[beta-kl-by-format] '+json.dumps(dict(beta=beta_by_format,histories=format_histories),sort_keys=True),flush=True)
        # The frozen source at the decisions without a probability (attackers, blockers, numbers,
        # payments, aliased menus): every update is measured against it.
        for attempt in (0,1):
            started=time.monotonic()
            source_rows=source_readouts(net,dataset,prefixes,device,audit_lanes,journal=None if cache is None else cache.source)
            seconds=time.monotonic()-started
            if cache is None:
                break
            if not cache.source.loaded:
                passcache.timing(cache,'source',seconds)
                print(f'[cache] source readouts computed in {seconds:.1f} s',flush=True)
                break
            try:
                if verified is None:
                    # The targets were computed here: the sample reads them as they are.
                    verified=passcache.sub_dataset(dataset,passcache.sample_histories(dataset,args.cache_verify_histories))
                    verified.ppo_cache=dataset.ppo_cache
                report=passcache.verify_source(net,verified,source_rows.rows,device,audit_lanes)
                print('[cache] source verified '+json.dumps(dict(report,load_seconds=round(seconds,1),
                      verify_seconds=round(time.monotonic()-started-seconds,1),
                      compute_seconds=passcache.timing(cache,'source')),sort_keys=True),flush=True)
                break
            except passcache.CacheMismatch as error:
                if attempt:
                    raise
                print('[cache] '+json.dumps(dict(source_rejected=str(error)[:400])),flush=True)
                cache.source.discard()
        segments=[idx for tr in dataset.trajectories for idx in tr]
        anchor_dataset=anchor_prefixes=None
        if args.anchor_data and args.anchor_mix_weight:
            anchor_dataset=D4.TrajectoryDataset4(Path(args.anchor_data).expanduser(),split='train',
                                                encoder_version=source['encoder_version'],unroll_len=args.unroll,max_shards=0)
            resources.callback(anchor_dataset.store.close)
            if anchor_dataset.structure.digest!=net.rules.digest:
                raise ValueError('Supervised anchor rule catalog differs')
            if anchor_dataset.meta.get('behavior_mixture') is not None:
                raise ValueError('Exploration records are no supervised anchor: outcomes are their only labels')
            anchor_prefixes=episode_prefixes(anchor_dataset)
        from .passcache import dataset_identity
        contract=dict(version=FULL_PPO_CONTRACT_VERSION,
                      behavior_probability_reference=BEHAVIOR_PROBABILITY_REFERENCES[audit['behavior_denominator']],
                      collection_audit='current_policy_streaming_v1',
                      source_checkpoint_sha256=source_hash,dataset_fingerprint=dataset.fingerprint,
                      dataset_identity=dataset_identity(dataset),admission=admission,encoder_version=source['encoder_version'],
                      target=('complete terminal side outcome; gamma=lambda=1' if args.gae_lambda==1 else
                              f'terminal side outcome returns; advantages GAE(gamma=1, lambda={args.gae_lambda}) over the critic'),
                      precision='float32',
                      memory='current_policy_complete_episode_prefix_detached_at_unroll_boundary',
                      deterministic_algorithms=True,activation_checkpointing=True,torch_version=str(torch.__version__),
                      device=str(device),batch_size=args.batch_size,unroll=args.unroll,seed=args.seed,
                      lr=args.lr,target_kl=args.target_kl,clip_eps=args.clip_eps,beta_kl=args.beta_kl,
                      anchor_dataset_fingerprint=None if anchor_dataset is None else anchor_dataset.fingerprint,
                      anchor_mix_weight=args.anchor_mix_weight,epochs=args.epochs)
        if args.episode_batch:
            # Only a run in whole-episode steps names them: a segment run keeps its earlier contract.
            contract['update_unit']=dict(kind='whole_episode_groups_v1',games=args.episode_batch,
                                         lanes=args.batch_size,audit_every=args.audit_every)
            if args.tf32_steps:
                contract['update_unit']['step_matmul']='tf32'
        if args.audit_batch_size:
            # Only a run that sets them names them, so earlier contracts stay as they were.
            contract['audit_lanes']=audit_lanes
        if args.critic_prefit_steps:
            # Only a run that fits the baseline names it, like the critic it reads.
            contract['critic_prefit']=dict(kind=prefit['kind'],steps=args.critic_prefit_steps,lr=args.critic_prefit_lr,
                                           batch=args.critic_prefit_batch,frame_stride=args.critic_prefit_stride,
                                           hold_out=prefit['hold_out'],
                                           data=prefit['fit_data_fingerprint'] or prefit['data'])
        if critic_hash is not None:
            contract['critic_checkpoint_sha256']=critic_hash
        if args.gae_lambda<1:
            contract['gae_lambda']=args.gae_lambda
            contract['critic_gate_report']=gate
        if args.critic_same_collection:
            # Only a run that reads a critic fitted on its own collection names it.
            contract['critic_same_collection']=True
        if args.value_trunk_grad=='off':
            # Only a run that cuts the value gradient names it.
            contract['value_trunk_grad']='off'
        if args.uncertified_target_kl is not None:
            # Only a run that refuses on it names it: one that measures is the experiment it was.
            contract['uncertified_drift']=dict(contract=DRIFT_CONTRACT,limit=args.uncertified_target_kl)
        from training4.new_columns import with_new_columns,log_new_columns
        groups,attach_new_columns=with_new_columns(net,[dict(params=list(net.parameters()))],args.new_columns_lr,0.)
        optimizer=torch.optim.AdamW(groups,lr=args.lr,weight_decay=0)
        attach_new_columns(optimizer)
        if args.new_columns_lr is not None:log_new_columns('full-ppo',net,'start')
        source_optimizer=copy.deepcopy(optimizer.state_dict())
        progress=dict(epoch=0,next_batch=0,attempts=0,accepted=0,updates=[],terminal=False)
        out=Path(args.out).expanduser()
        if args.resume:
            progress=restore_training(resume_saved,net,optimizer,contract,device)
        elif out.exists():
            raise FileExistsError('Preserving existing full-PPO output; use --resume or a new directory')
        out.mkdir(parents=True,exist_ok=True)
        window=None if resume_saved is None else resume_saved.get('episode_window')
        resume_saved=None   # its tensors are in the net, the optimizer and `window` now
        def save(window=None):
            from .checkpoint import publish_checkpoint
            from . import preempt
            with preempt.critical():
                payload=training_payload(net,optimizer,source,contract,progress)
                if window is not None:
                    payload['episode_window']=window
                publish_checkpoint(payload,out,args.keep_checkpoints)
        stopped=bool(progress['terminal'])
        if args.episode_batch and not stopped:
            from .episodes import episode_steps
            # A step's update cosine measures the trunk from the --init weights, a resume included.
            episode_steps(net,optimizer,dataset,prefixes,device,args,progress,source_rows,save,
                          initial=source['state_dict'],resume=window)
            window=None
            stopped=True
        for epoch in range(progress['epoch'],args.epochs):
            if stopped:break
            generator=torch.Generator().manual_seed(args.seed+epoch)
            order=torch.randperm(len(segments),generator=generator).tolist()
            groups=[tuple(segments[i] for i in order[start:start+args.batch_size])
                    for start in range(0,len(order),args.batch_size)]
            start_batch=progress['next_batch'] if epoch==progress['epoch'] else 0
            for batch_index in range(start_batch,len(groups)):
                if progress['attempts']>=args.max_steps:
                    stopped=True;break
                extra=None
                if anchor_dataset is not None:
                    anchor_ids=list(anchor_prefixes)
                    start=(progress['attempts']*args.batch_size)%len(anchor_ids)
                    indices=tuple(anchor_ids[start:start+args.batch_size])
                    extra=lambda:args.anchor_mix_weight*supervised_loss(net,anchor_dataset,indices,anchor_prefixes,device)
                record=transactional_update(net,optimizer,dataset,groups[batch_index],prefixes,device,
                                            args.target_kl,args.clip_eps,audit_lanes,args.beta_kl,extra,
                                            source=source_rows,drift_limit=args.uncertified_target_kl)
                progress['attempts']+=1
                progress['accepted']+=int(record['accepted'])
                progress['epoch']=epoch;progress['next_batch']=batch_index+1
                progress['updates'].append(dict(epoch=epoch,batch=batch_index,**record))
                print('[full-ppo-step] '+json.dumps(progress['updates'][-1],sort_keys=True),flush=True)
                if not record['accepted']:
                    progress['terminal']=True;stopped=True
                save()
                if stopped:break
            if stopped:break
            progress['epoch']=epoch+1;progress['next_batch']=0
            save()
        gated=progress.get('last_gate') if args.episode_batch else None
        if gated is not None and gated['attempts']==progress['attempts']:
            # The last episode gate measured these very weights over the whole collection, with
            # the same divergence and drift: it is the final gate, not repeated.
            final_kl=gated['collection_behavior_kl']
            progress['final_uncertified_drift']=gated['uncertified_drift']
            refused=gated['refused']
            progress['final_gate_measurement']='last_episode_gate'
        else:
            drift=Drift(source_rows)
            try:
                final_kl=collection_divergence(net,dataset,prefixes,device,audit_lanes,drift)
            except FloatingPointError:
                final_kl=float("inf")
            progress['final_uncertified_drift']=drift.report()
            refused=drift.refused(args.uncertified_target_kl)
        if not np.isfinite(final_kl) or final_kl>args.target_kl or refused:
            net.load_state_dict(source['state_dict'],strict=True)
            optimizer.load_state_dict(source_optimizer)
            progress.update(accepted=0,terminal=True,final_gate='rejected_published_unchanged_source')
        else:
            progress['final_gate']='accepted'
        progress['final_collection_behavior_kl']=final_kl if np.isfinite(final_kl) else None
        native_verify_admission(Path(args.rollout_data).expanduser(),source_path,Path(args.admission).expanduser())
        save()
        atomic_save(training_payload(net,optimizer,source,contract,progress),out/'net.pt')
        gates=[update for update in progress['updates'] if 'collection_behavior_kl' in update]
        from .checkpoint import write_json_atomic
        # What the kernel reads instead of the log (a resumed VM's log has no earlier gate lines).
        write_json_atomic(out/'result.json',dict(
            final_gate=progress['final_gate'],last_gate_accepted=bool(gates and gates[-1].get('accepted')),
            last_gate=gates[-1] if gates else None,attempts=progress['attempts'],accepted=progress['accepted'],
            terminal=progress['terminal'],final_collection_behavior_kl=progress['final_collection_behavior_kl'],
            health=progress.get('health')))
        if args.new_columns_lr is not None:log_new_columns('full-ppo',net,'end')
        print(json.dumps(dict(output=str(out),audit=audit,progress=progress),sort_keys=True),flush=True)


if __name__=='__main__':
    main()
