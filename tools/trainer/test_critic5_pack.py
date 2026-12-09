"""A run on a pack is the run on its sets: `--plan-out` names the frames a run reads, `trajectory_cache4
pack-run` packs them, and `--pack` trains the same critic from them, resumes the sets' run and refuses
at its start what the plan did not cover. The opened parts are read back from their cache."""
import io
import json
import os
import shutil
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

import numpy as np
import torch

import dataset4 as D
from critic5 import crossfit, pack
from critic5.data import Mixture, Spec, open_part
from critic5.driver import main
from test_critic5_plan6 import two_layer_net, write_markers
import test_critic5_speed as speed
from test_critic_prefit4 import GAMES, write_collection
from trajectory_store4 import ABSENT, AbsentFrame, _native


def deal(game, fold):
    """A deck name that puts `game`'s deal in `fold`."""
    return next(name for name in (f'deal-{game}-{number}' for number in range(99))
                if crossfit.fold_of(crossfit.deal_key(None, [name, 'house'])) == fold)


class Pack(unittest.TestCase):
    same_critic = speed.Speed.same_critic

    @classmethod
    def setUpClass(cls):
        torch.set_num_threads(1)
        cls.directory = tempfile.TemporaryDirectory()
        root = cls.root = Path(cls.directory.name)
        sets = []
        for name, seed in (('new', 5), ('old', 6)):
            (root / name).mkdir()
            # The house answers the newest set's game 5 first: `:net` drops that history.
            data, source, _ = write_collection(root / name, two_layer_net(7), seed=seed,
                                               house_games=(5,) if name == 'new' else ())
            # Games 1 to 7 are fold A's, of which 4 is held out. Game 0, whose first segment the
            # collation pads an exhausted lane like, is fold B's: no step or measuring pass reads it.
            write_markers(data, {game: [deal(game, 'A' if 0 < game < 8 else 'B'), 'house'] for game in range(GAMES)},
                          lambda game: ['baylee', 'house'])
            sets.append(data)
        cls.sets, cls.source = sets, root / 'new' / 'critic.pt'
        shutil.copy(source, cls.source)
        # As the plan's sets: the newest keeps the net's seats and is measured, the other holds none out.
        cls.data = ['--data', f'{sets[0]}=1:4:0:net', '--data', f'{sets[1]}=1:0:1:all']
        cls.settings = ['--init', str(cls.source), '--deck-hold-out-every', '0', '--holdout-floor', '0', '--hold-by',
                        'game', '--epochs', '1', '--histories-per-step', '2', '--lanes', '2', '--unroll', '3',
                        '--loader-workers', '0', '--device', 'cpu', '--seed', '3', '--lr-lower', '1e-3', '--lr-upper',
                        '1e-3', '--lr-heads', '1e-3', '--min-cell-frames', '5', '--bootstrap-draws', '20',
                        '--torch-threads', '1', '--fold', 'A', '--before-cache', str(root / 'cache')]
        cls.full = cls.run_main('full', *cls.data, '--max-steps', '2')
        # The plan of that run, made beside its caches, and its pack.
        cls.plan = root / 'plans' / 'a.json'
        with redirect_stdout(io.StringIO()):
            cls.planned = main(cls.settings + cls.data + ['--max-steps', '2', '--plan-steps', '2', '--plan-out',
                                                          str(cls.plan)])
        cls.packed = root / 'pack'
        cls.manifest = json.loads(_native(['pack-run', '--plan', cls.plan, '--out', cls.packed]))

    @classmethod
    def tearDownClass(cls):
        cls.directory.cleanup()

    @classmethod
    def run_main(cls, name, *extra, settings=None):
        out = cls.root / name / 'critic.pt'
        printed = io.StringIO()
        with redirect_stdout(printed):
            report = main((cls.settings if settings is None else settings) + ['--out', str(out), *extra])
        return report, torch.load(out, map_location='cpu', weights_only=False), printed.getvalue()

    def on_pack(self, name, *extra):
        """A run on the pack, which names its own sets and caches."""
        settings = self.settings[:self.settings.index('--before-cache')]
        return self.run_main(name, '--pack', str(self.packed), *extra, settings=settings)

    def test_the_opened_parts_are_read_back_as_they_were_opened(self):
        # The sets themselves are opened anew by every run.
        self.assertNotIn('parts: read from', self.full[2])
        self.assertNotIn('parts: read from', self.run_main('again', *self.data, '--max-steps', '1')[2])
        saved = torch.load(self.source, map_location='cpu', weights_only=False)
        specs = [Spec(self.sets[0], 1., 4, 0, 'net'), Spec(self.sets[1], 1., 0, 1, 'all')]
        datasets = [D.TrajectoryDataset4(path, split='train', encoder_version=saved['encoder_version'], unroll_len=3,
                                         max_shards=0) for path in self.sets]
        for dataset in datasets:
            self.addCleanup(dataset.store.close)
        fresh = [open_part(spec, dataset) for spec, dataset in zip(specs, datasets)]
        self.assertEqual([part.dropped_histories for part in fresh], [1, 0])
        dropped = crossfit.drop_duplicates(fresh)
        file = self.root / 'parts' / 'kept.json'
        pack.write_parts(file, fresh, dropped)
        kept, duplicates = pack.read_parts(file, specs, datasets, False)
        self.assertEqual(duplicates, dropped)
        for left, right in zip(fresh, kept):
            for name in ('histories', 'games', 'decks', 'dropped_histories', 'seats', 'classes', 'outcomes', 'deals',
                         'deal_basis', 'formats', 'cut'):
                self.assertEqual(getattr(left, name), getattr(right, name), name)
            self.assertEqual([type(pair) for pair in left.classes], [type(pair) for pair in right.classes])
        # Other sets, or the same in another order, are other parts.
        self.assertIsNone(pack.read_parts(file, specs[::-1], datasets[::-1], False))

    def test_a_plan_names_the_frames_of_its_steps_and_measuring_passes_and_no_others(self):
        plan = json.loads(self.plan.read_text())
        self.assertEqual(plan['run']['steps'], 2)
        self.assertEqual([entry['name'] for entry in plan['sets']], ['data', 'data-2'])
        new, old = plan['sets']
        # The newest set's fit set is read whole after the fit; fold B's histories never.
        self.assertGreater(new['reads']['fit']['frames'], 0)
        self.assertLess(new['frames'], new['set_frames'])
        self.assertLess(old['frames'], old['set_frames'])
        self.assertEqual(sum(entry['frames'] for entry in plan['sets']),
                         sum(row['frames'] for row in plan['run']['reads'].values()))
        self.assertTrue(plan['run']['before_cache_packed'])
        self.assertEqual(sorted(Path(file).name.split('-')[1] for file in plan['cache']),
                         ['before', 'long', 'long', 'parts'])
        for entry, kept in zip(plan['sets'], self.manifest['sets']):
            rows = np.fromfile(self.plan.with_name(entry['rows']), dtype='<u8')
            self.assertEqual((len(rows), kept['kept']), (entry['frames'], entry['frames']))
        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            main(self.settings + self.data + ['--plan-out', str(self.plan), '--rate-out', str(self.root / 'r.npz')])

    def test_a_run_on_the_pack_is_the_run_on_the_sets(self):
        packed = self.on_pack('packed', '--max-steps', '2')
        for line in ('parts: read from', 'before: read from', 'long menus: '):
            self.assertIn(line, packed[2])
        self.assertNotIn('opened=', packed[2])
        self.same_critic(self.full, packed)
        speed.close(self, self.full[0]['gates'], packed[0]['gates'], 0.)
        self.assertEqual(self.full[0]['other_sets'].keys() - packed[0]['other_sets'].keys(), {str(self.sets[1])})
        self.assertEqual(list(self.full[0]['other_sets'].values()), list(packed[0]['other_sets'].values()))
        # All a run reports of its sets but where they lie.
        for left, right in zip(self.full[0]['sets'], packed[0]['sets']):
            self.assertEqual({key: value for key, value in left.items() if key != 'path'},
                             {key: value for key, value in right.items() if key != 'path'})
        for name in ('held_out_decks', 'pilot_offsets', 'intercepts', 'parameters', 'format_factors'):
            self.assertEqual(self.full[0][name], packed[0][name], name)
        self.assertEqual(self.full[0]['fold']['deals'], packed[0]['fold']['deals'])
        self.assertEqual(list(self.full[0]['fold']['duplicates_dropped'].values()),
                         list(packed[0]['fold']['duplicates_dropped'].values()))
        # The sets may be named, each in the plan's place; other sets are refused.
        named = self.on_pack('named', *self.data, '--max-steps', '2')
        self.same_critic(self.full, named)
        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            self.on_pack('fewer', *self.data[:2])
        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            self.on_pack('others', '--data', f'{self.root}/elsewhere=1:4:0:all', *self.data[2:])
        self.assertEqual(json.loads(_native(['pack-verify', '--dir', self.packed, '--sources']))['verified'][0]['kept'],
                         self.manifest['sets'][0]['kept'])

    def test_a_state_of_the_sets_run_continues_on_the_pack_and_the_packs_on_the_sets(self):
        state = self.root / 'state' / 'sets.resume'
        self.run_main('sets-one', *self.data, '--max-steps', '1', '--checkpoint-every', '1', '--checkpoint', str(state))
        continued = self.on_pack('pack-rest', '--max-steps', '2', '--resume', str(state))
        self.assertIn('resumed at step=1', continued[2])
        self.same_critic(self.full, continued)
        state = self.root / 'state' / 'pack.resume'
        self.on_pack('pack-one', '--max-steps', '1', '--checkpoint-every', '1', '--checkpoint', str(state))
        self.same_critic(self.full, self.run_main('sets-rest', *self.data, '--max-steps', '2', '--resume', str(state)))

    def test_a_run_the_plan_did_not_cover_is_refused_at_its_start(self):
        with redirect_stdout(io.StringIO()), self.assertRaisesRegex(
                ValueError, 'The pack lacks frames this run reads .*of its steps.*planned for fold A, seed 3 and 2 steps'):
            self.on_pack('longer', '--max-steps', '0')
        with redirect_stdout(io.StringIO()), self.assertRaisesRegex(ValueError, 'The pack lacks frames'):
            self.on_pack('other-seed', '--max-steps', '2', '--seed', '4')
        with redirect_stdout(io.StringIO()), self.assertRaisesRegex(ValueError, 'The pack lacks frames'):
            self.on_pack('other-fold', '--max-steps', '2', '--fold', 'B')
        # Settings that reach the "before" frames but not the frames read: the run goes, and says
        # why it reads the hold-outs again.
        other = self.on_pack('other-lanes', '--max-steps', '2', '--measure-lanes', '1')
        self.assertIn('settings that differ from the pack\'s plan: measure_lanes', other[2])
        # A frame the pack does not hold is no frame of zeros.
        saved = torch.load(self.source, map_location='cpu', weights_only=False)
        dataset = D.TrajectoryDataset4(self.packed / 'sets' / 'data-2', split='train',
                                       encoder_version=saved['encoder_version'], unroll_len=3, max_shards=0)
        self.addCleanup(dataset.store.close)
        self.assertTrue(dataset.store.packed)
        absent = np.flatnonzero(np.asarray(dataset.store.index['offset']) == ABSENT)
        with self.assertRaisesRegex(AbsentFrame, 'holds no frame for row'):
            dataset.store.read_raw(int(absent[0]))
        with self.assertRaisesRegex(ValueError, 'opens from the opened parts its plan kept'):
            pack.open_parts([Spec(dataset.data_dir, seats='all')], [dataset], type('A', (), dict(
                unroll=3, keep_duplicates=False)), self.root / 'nothing')


@unittest.skipUnless(os.environ.get('CRITIC5_REAL_PACK'), 'CRITIC5_REAL_PACK names a pack of real sets')
class RealPack(unittest.TestCase):
    def test_batches_of_a_packed_set_are_the_batches_of_its_set(self):
        """Lane batches of histories the pack holds, collated from the packed set and from the set
        it was taken from (CRITIC5_REAL_SET names it in the pack; its source must still lie there)."""
        directory = Path(os.environ['CRITIC5_REAL_PACK'])
        plan = pack.read_pack(directory)
        entry = next(entry for entry in plan['sets'] if entry['name'] == os.environ.get('CRITIC5_REAL_SET', entry['name']))
        # The plan's first set comes first, as in a run: its first segment is the lanes' template.
        entries = [plan['sets'][0]] + [entry] * (entry is not plan['sets'][0])
        saved = torch.load(os.environ['CRITIC5_REAL_INIT'], map_location='cpu', weights_only=False)
        mixtures = []
        for root in (None, directory / 'sets'):
            parts = []
            for chosen in entries:
                path = Path(chosen['path']) if root is None else root / chosen['name']
                dataset = D.TrajectoryDataset4(path, split='train', encoder_version=saved['encoder_version'],
                                               unroll_len=32, max_shards=0)
                self.addCleanup(dataset.store.close)
                histories = [list(history) for history in dataset.trajectories]
                parts.append(type('P', (), dict(spec=Spec(path, seats='all'), dataset=dataset, histories=histories,
                                                splits=['train'] * len(histories))))
            mixture = Mixture(parts)
            self.addCleanup(mixture.close)
            mixture.threads = 4
            mixtures.append(mixture)
        full, packed = mixtures
        self.assertEqual([part.dataset.fingerprint for part in full.parts],
                         [part.dataset.fingerprint for part in packed.parts])
        last = len(entries) - 1
        dataset = packed.parts[last].dataset
        offsets = np.asarray(dataset.store.index['offset'])
        held = [history for history in packed.histories(last)
                if all((offsets[dataset.segments[segment - packed.offsets[last]]] != ABSENT).all() for segment in history)]
        self.assertTrue(held)
        chosen = held[::max(1, len(held) // int(os.environ.get('CRITIC5_REAL_HISTORIES', '64')))]
        from recurrent_ppo4.episodes import lane_schedule
        schedule = list(lane_schedule(chosen, 8))
        frames = 0
        for (lanes, left), (same, right) in zip(full.batches(schedule), packed.batches(schedule)):
            self.assertEqual((lanes, list(left), list(left.rows)), (same, list(right), list(right.rows)))
            for name in left:
                self.assertTrue(torch.equal(left[name], right[name]), name)
            for name in left.rows:
                self.assertTrue(torch.equal(left.rows[name], right.rows[name]), name)
            frames += sum(packed.segment_frames(segment) for segment in lanes if segment >= 0)
        print(f'[real pack] {entry["name"]}: histories={len(chosen)} of {len(held)} held, batches={len(schedule)} '
              f'frames={frames} identical')


if __name__ == '__main__':
    unittest.main()
