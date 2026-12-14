"""RL generation 1: a pilot-table net is replayed as its baked class, the KL anchor weighs each format by its own beta,
and the deep net is the net it grew from."""
import copy
import types
import unittest

import numpy as np
import torch

import deepen5
import model4 as M4
import model5 as M5
from recurrent_ppo4 import episodes as E
from recurrent_ppo4 import formats as F
from recurrent_ppo4.checkpoint import bake_pilot_class, load_policy
from recurrent_ppo4.forward import episode_prefixes
from recurrent_ppo4.optimization import behavior_divergence
from test_episode_ppo4 import CachedEpisodes
from test_encoder11_contract import POSITIONS, inputs_for
from test_encoder8_contract import FOREST

CLASSES = ["llm:gpt-6.1-terra@low", "llm:b@", "house"]


def tiny(layers=2, classes=CLASSES):
    cfg = M5.Config5(d_model=16, n_heads=4, n_layers=layers, d_ff=32, relational_revision=2, pilot_classes=list(classes),
                     entity_feat_width=M4.ENTITY_FEAT_WIDTH11, cand_feat_width=M4.CAND_FEAT_WIDTH11)
    net = M5.PlayerNet5(cfg).eval()
    net.attach_structure(FOREST)
    return net


class PilotClassReplay(unittest.TestCase):
    def test_a_net_with_a_table_is_replayed_as_the_class_the_export_baked(self):
        torch.manual_seed(5)
        net = tiny()
        with torch.no_grad():
            net.pilot_table.weight.copy_(torch.randn_like(net.pilot_table.weight))
        self.assertEqual(bake_pilot_class(net, "terra-low"), CLASSES[0])
        self.assertTrue(torch.equal(net.pilot_constant, net.pilot_table.weight[0]))
        with self.assertRaises(ValueError):
            bake_pilot_class(net, "")
        with self.assertRaises(ValueError):
            bake_pilot_class(net, "llm:nobody@high")
        plain = tiny(classes=())
        self.assertIsNone(bake_pilot_class(plain, ""))
        with self.assertRaises(ValueError):
            bake_pilot_class(plain, "terra-low")

    def test_the_baked_net_answers_as_the_class_input_does(self):
        torch.manual_seed(6)
        net = tiny()
        with torch.no_grad():
            net.pilot_table.weight.copy_(torch.randn_like(net.pilot_table.weight))
        position = __import__("json").loads(POSITIONS.read_text())["positions"][0]
        inputs = [t.contiguous() for t in inputs_for(position, 169, 53)]
        with torch.no_grad():
            wanted = net(*inputs, pilot_class=torch.zeros(1, dtype=torch.long))
            bake_pilot_class(net, "terra-low")
            got = net(*inputs)
        for a, b in zip(got, wanted):
            self.assertEqual(float((a - b).abs().max()), 0.0)


class BetaByFormat(unittest.TestCase):
    def test_the_option_names_every_format_once(self):
        self.assertEqual(F.parse_beta_by_format("standard=0.10,highlander=0.02,commander=0.02"),
                         {"standard": 0.10, "highlander": 0.02, "commander": 0.02})
        for bad in ("standard=0.1,highlander=0.02", "standard=0.1,standard=0.2,highlander=0,commander=0",
                    "constructed=0.1,highlander=0,commander=0", "standard=-1,highlander=0,commander=0", "standard"):
            with self.assertRaises(ValueError, msg=bad):
                F.parse_beta_by_format(bad)

    def test_the_format_is_the_runs_shape_so_highlander_is_not_standard(self):
        self.assertEqual(F.format_of_run("highlander/seats=2/teams=1,2"), "highlander")
        self.assertEqual(F.format_of_run("constructed/seats=2/teams=1,2"), "standard")
        self.assertEqual(F.format_of_run("commander/seats=2/teams=1,2"), "commander")
        for bad in ("unknown", "standard/seats=2", ""):
            with self.assertRaises(ValueError):
                F.format_of_run(bad)

    def test_an_eval4_run_without_a_shape_takes_its_formats_from_its_pool_manifest(self):
        import json, tempfile
        from pathlib import Path
        from recurrent_ppo4.formats import _format_of
        with tempfile.TemporaryDirectory() as tmp:
            run = Path(tmp) / 'run'
            (run / 'ready').mkdir(parents=True)
            for manifest, want in (('pool/highlander.manifest.json', 'highlander'), ('pool/constructed.manifest.json', 'standard')):
                (run / 'run.json').write_text(json.dumps({'seats': 2, 'decks_manifest': f'/x/{manifest}'}))
                self.assertEqual(_format_of('unknown', {'source_shard': str(run / 'ready' / 's.bin')}), want)
            (run / 'run.json').write_text(json.dumps({'seats': 2, 'decks_manifest': '/x/other.json'}))
            with self.assertRaises(ValueError):
                _format_of('unknown', {'source_shard': str(run / 'ready' / 's.bin')})
        self.assertEqual(_format_of('commander/seats=2/teams=ffa', None), 'commander')

    def test_a_history_without_a_format_is_an_error_and_betas_follow_the_histories(self):
        data = CachedEpisodes(M5.PlayerNet5(M5.Config5(d_model=32, n_heads=4, n_layers=1, d_ff=64, relational_revision=2,
                                                       candidate_context_revision=2)).eval())
        data.store = types.SimpleNamespace(index=np.array([(0,)] * 4, dtype=[("game", "<u4")]))
        data.store.index["game"] = [10, 10, 11, 11]
        data.segments = [np.array([i]) for i in range(4)]
        betas = {"standard": 0.1, "highlander": 0.02, "commander": 0.5}
        out, counts = F.segment_betas(data, betas, {10: "highlander", 11: "standard"})
        self.assertEqual(list(out), [0.02, 0.02, 0.1, 0.1])
        self.assertEqual(counts, {"standard": 1, "highlander": 1, "commander": 0})
        with self.assertRaises(ValueError):
            F.segment_betas(data, betas, {10: "highlander"})

    def test_the_weighted_divergence_is_the_weights_times_the_sampled_one(self):
        current, behavior = torch.tensor([0.1, -0.2, 0.3]), torch.tensor([0.0, 0.0, 0.1])
        each = [float(behavior_divergence(current[i:i + 1], behavior[i:i + 1])) for i in range(3)]
        got = float(behavior_divergence(current, behavior, torch.tensor([1., 0., .5])))
        self.assertAlmostEqual(got, each[0] + .5 * each[2], places=12)
        self.assertEqual(float(behavior_divergence(current, behavior)), sum(each))


class EpisodeAnchor(unittest.TestCase):
    def setUp(self):
        torch.set_num_threads(1)
        torch.manual_seed(814)
        self.device = torch.device("cpu")
        self.net = M5.PlayerNet5(M5.Config5(d_model=32, n_heads=4, n_layers=1, d_ff=64, relational_revision=2,
                                            candidate_context_revision=2)).eval()
        self.data = CachedEpisodes(self.net)
        for row in self.data.rows:                       # the policy moved away from what collected: a KL to anchor
            row["behavior_lp"] = row["behavior_lp"] + .3
        self.prefixes = episode_prefixes(self.data)

    def step(self, **kw):
        net = copy.deepcopy(self.net)
        optimizer = torch.optim.SGD(net.parameters(), lr=0.)
        record = E.episode_step(net, optimizer, self.data, [(0, 1), (2, 3)], self.prefixes, self.device, 2, **kw)
        return record, [p.grad.clone() if p.grad is not None else None for p in net.parameters()]

    def test_one_beta_for_every_segment_is_the_scalar_beta(self):
        scalar, grads = self.step(beta_kl=.37)
        weighted, wgrads = self.step(beta_kl=9., beta=np.full(4, .37))
        self.assertGreater(scalar["behavior_regularizer"], 0)
        self.assertAlmostEqual(.37 * scalar["behavior_regularizer"], weighted["behavior_regularizer"], places=9)   # the weighted one is the anchor term itself
        self.assertAlmostEqual(scalar["loss"], weighted["loss"], places=9)
        for a, b in zip(grads, wgrads):
            if a is not None:
                torch.testing.assert_close(a, b)

    def test_each_history_weighs_its_own_format(self):
        whole, _ = self.step(beta_kl=1.)
        first_only, _ = self.step(beta=np.array([1., 1., 0., 0.]))
        second_only, _ = self.step(beta=np.array([0., 0., 1., 1.]))
        none, _ = self.step(beta=np.zeros(4))
        self.assertEqual(none["behavior_regularizer"], 0.0)
        self.assertAlmostEqual(first_only["behavior_regularizer"] + second_only["behavior_regularizer"],
                               whole["behavior_regularizer"], places=9)
        self.assertGreater(first_only["behavior_regularizer"], 0)
        self.assertGreater(second_only["behavior_regularizer"], 0)


class DeepNetIsTheNetItGrewFrom(unittest.TestCase):
    def test_identity_growth_with_a_pilot_class_gives_the_same_answers(self):
        torch.manual_seed(9)
        source = tiny(2)
        with torch.no_grad():
            for p in source.parameters():
                p.add_(torch.randn_like(p) * .05)
        deep, report = deepen5.deepen_net5(source, 3)
        deep.eval()
        self.assertEqual(report["target_layers"], 3)
        bake_pilot_class(source, "terra-low")
        bake_pilot_class(deep, "terra-low")
        position = __import__("json").loads(POSITIONS.read_text())["positions"][0]
        inputs = [t.contiguous() for t in inputs_for(position, 169, 53)]
        with torch.no_grad():
            want, got = source(*inputs), deep(*inputs)
        self.assertLess(max(float((a - b).abs().max()) for a, b in zip(want, got)), 1e-5)


if __name__ == "__main__":
    unittest.main()
