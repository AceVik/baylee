"""The pure parts of `k2_kernel.py`: the trainer log, the ETA, the K1 verdict. (The kernel itself runs on the VM; `K2_LOCAL=1 ... fit` is its dry run.)"""
import unittest

import k2_kernel as K

LOG = """[critic5] joined /w/follow/pack-0002 at step=0: 98 fit histories (now 198)
[critic5] joined /w/follow/pack-0003 at step=0: 90 fit histories (now 10000)
[critic5] step=25 epoch=1 seat_ce=0.6900 move_ce=0.0000 grad_norm=0.811 endgame_ce=0.69 elapsed_s=2500 frames_per_s=210.0 decisions_per_s=60.1
[critic5] step=50 epoch=1 seat_ce=nan move_ce=0.0000 grad_norm=1.1 elapsed_s=5000 frames_per_s=209.5 decisions_per_s=59.9
"""


class Log(unittest.TestCase):
    def test_the_last_step_and_the_histories_after_the_last_join(self):
        last, histories = K.parse_log(LOG)
        self.assertEqual((last['step'], last['elapsed_s'], last['seat_ce'], histories), (50, 5000, 'nan', 10000))
        self.assertEqual(K.parse_log('nothing'), (None, None))

    def test_the_eta_is_the_steps_left_at_the_pace_so_far(self):
        last, histories = K.parse_log(LOG)
        # 2 epochs of 10000 histories at 64 per step = 314 steps; 100 s per step so far; 264 left
        self.assertAlmostEqual(K.eta_hours(last, histories, 64, 2, 0), 264 * 100 / 3600)
        self.assertAlmostEqual(K.eta_hours(last, histories, 64, 2, 100), 50 * 100 / 3600)   # --max-steps caps the total
        self.assertIsNone(K.eta_hours(None, histories, 64, 2, 0))
        self.assertIsNone(K.eta_hours(last, None, 64, 2, 0))


class Length(unittest.TestCase):
    def test_two_epochs_then_one_then_a_cut(self):
        self.assertEqual(K.choose_length(9, 100, 20, 2, 0, False), (2, 0, '2 epochs fit'))
        self.assertEqual(K.choose_length(15, 100, 20, 2, 0, False), (1, 0, '1 epoch fits'))
        self.assertEqual(K.choose_length(30, 100, 20, 2, 0, False), (1, 720, '1 epoch cut to the steps that fit'))
        self.assertEqual(K.choose_length(30, 100, 20, 2, 500, False), (2, 500, 'env'))


class Verdict(unittest.TestCase):
    def test_the_verdict_carries_critic5s_checks_unchanged(self):
        checks = {'ev_ge_0_30': {'value': .31, 'passed': True}}
        report = {'k2': {'k1_reading': {'passed': True, 'thresholds': {'ece_per_format': .03}, 'checks': checks}},
                  'raw': {'gate1_passed': False}, 'calibrated': {'gate1_passed': True}, 'reference': 'base'}
        verdict = K.k1_verdict(report)
        self.assertEqual((verdict['passed'], verdict['checks'], verdict['old_gate1_raw'], verdict['old_gate1_calibrated']), (True, checks, False, True))
        self.assertEqual(verdict['thresholds'], {'ece_per_format': .03})


if __name__ == '__main__':
    unittest.main()
