"""Opt-in loss CLI and training-only readout detachment; no model state keys."""
import math

from .loss_config import DEFAULT_AUXILIARY_WEIGHT, DEFAULT_VALUE_WEIGHT, SupervisedLossConfig


def add_options(parser):
    parser.add_argument('--loss-version',type=int,choices=(4,5),default=4)
    parser.add_argument('--loss-normalization',choices=('legacy_timestep','unroll_per_head'),default='legacy_timestep')
    parser.add_argument('--outcome-weighting-off',action='store_true')
    parser.add_argument('--detach-value-input','--detach-value',action='store_true')
    parser.add_argument('--detach-aux-input','--detach-aux',action='store_true')
    parser.add_argument('--value-weight',type=float,default=DEFAULT_VALUE_WEIGHT,
        help='Weight of the value loss (default .5); another weight needs --loss-version 5. At 0 the term is left out, '
             'so the value readout gets no gradient at all')
    parser.add_argument('--auxiliary-weight',type=float,default=DEFAULT_AUXILIARY_WEIGHT,
        help='Weight of the auxiliary loss (default .25); another weight needs --loss-version 5; 0 leaves the term out. '
             '--freeze-value-head freezes aux_head but its gradient still reaches the trunk unless this is 0 or '
             '--detach-aux-input is set')


def configuration(args, parser):
    for name in ('value_weight','auxiliary_weight'):
        if not math.isfinite(getattr(args,name)) or getattr(args,name)<0:
            parser.error('--'+name.replace('_','-')+' must be finite and nonnegative')
    if (args.value_weight,args.auxiliary_weight)!=(DEFAULT_VALUE_WEIGHT,DEFAULT_AUXILIARY_WEIGHT) and args.loss_version!=5:
        parser.error('--value-weight and --auxiliary-weight other than .5/.25 need --loss-version 5 '
                     '(loss4 keeps its canonical objective)')
    try:
        config=SupervisedLossConfig(version=args.loss_version,value_weight=args.value_weight,auxiliary_weight=args.auxiliary_weight,outcome_weighting=not args.outcome_weighting_off,
            normalization=args.loss_normalization,detach_value_input=args.detach_value_input,detach_aux_input=args.detach_aux_input)
        config.validate_execution(reference_execution=args.reference_execution, init_state=args.init_state)
    except ValueError as error:
        parser.error(str(error))
    return config


def auxiliary_readout(net, features, config):
    return net.aux_head(features.detach() if config.detach_aux_input else features)
