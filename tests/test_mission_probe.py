import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from tools.mission_probe import PURCHASED, SCENARIOS, judge, run


PURCHASE_LOG = ('mission_test_teleport ticket=1 step=0 trigger=Step(0) place=Near { anchor: Shop }\n'
                'mission_shop_overlay_mounted ticket=1\n'
                'mission_shop_pointer_probe_completed ticket=1 actual_click=true granted=true\n'
                'mission_shop_overlay_released ticket=Some(1)\n')
FIRED_LOG = PURCHASE_LOG + 'mission_shop_fire_probe_completed ticket=1 shots=1 ammo=24\n'


class FakeProcess:
    """Writes its log on the first poll; exits on demand or only when terminated."""
    written = ''
    exits = True
    last = None

    def __init__(self, command, **kwargs):
        self.command, self.kwargs, self.polls, self.terminated = command, kwargs, 0, False
        self.pid = 4242
        FakeProcess.last = self

    def poll(self):
        self.polls += 1
        if self.polls == 1:
            self.kwargs['stdout'].write(FakeProcess.written.encode())
            self.kwargs['stdout'].flush()
        return 0 if FakeProcess.exits and self.polls >= 2 else None

    def terminate(self):
        self.terminated = True

    def wait(self, timeout=None):
        return 1


def installation(root):
    (root/'game'/'Bin').mkdir(parents=True)
    (root/'game'/'Bin'/'test.gzp').write_bytes(b'synthetic')
    exe = root/'giants-rs.exe'
    exe.write_bytes(b'MZ synthetic')
    return exe, root/'game'


class MissionProbeTests(unittest.TestCase):
    def setUp(self):
        FakeProcess.written, FakeProcess.exits, FakeProcess.last = '', True, None

    def test_scenarios_share_one_mission_and_only_one_walks_the_whole_route(self):
        self.assertEqual(
            [name for name, scenario in SCENARIOS.items()
             if 'mission_test_teleport ' in scenario['forbid']], ['walk-destroy'])
        self.assertNotIn('GIANTS_TEST_TELEPORT', SCENARIOS['key-shop-fire']['env'])
        for name, scenario in SCENARIOS.items():
            with self.subTest(scenario=name):
                self.assertEqual(scenario['env']['GIANTS_SHOWCASE_WORLD'], 'Story2')
                self.assertNotIn('GIANTS_AUDIO_MUTE', scenario['env'])
                for line in scenario['require']:
                    self.assertNotIn(line, scenario['forbid'])

    def test_judge_requires_every_line_and_the_declared_end(self):
        fired = SCENARIOS['shop-fire']
        self.assertTrue(all(judge(FIRED_LOG, 0, False, fired).values()))
        self.assertFalse(all(judge(PURCHASE_LOG, 0, False, fired).values()))
        self.assertFalse(all(judge(FIRED_LOG, 101, False, fired).values()))
        self.assertFalse(all(judge(FIRED_LOG, 0, True, fired).values()))
        self.assertFalse(all(judge(FIRED_LOG + 'panicked at mission_replay.rs:659\n', 0, False,
                                   fired).values()))
        purchased = SCENARIOS['shop-purchase']
        self.assertTrue(all(judge(PURCHASE_LOG, 1, True, purchased).values()))
        self.assertFalse(all(judge(PURCHASE_LOG, 1, False, purchased).values()))
        keyed = SCENARIOS['key-shop-fire']
        # A press held over several frames must not relocate twice.
        keyed_log = FIRED_LOG.replace('trigger=Step(0)', 'trigger=Key(F1)')
        self.assertTrue(all(judge(keyed_log, 0, False, keyed).values()))
        self.assertFalse(all(judge(keyed_log + keyed_log[:keyed_log.index(chr(10)) + 1],
                                   0, False, keyed).values()))

    def test_relocated_purchase_is_stopped_by_the_runner_after_its_endpoint(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            exe, game = installation(root)
            FakeProcess.written, FakeProcess.exits = PURCHASE_LOG, False
            inherited = dict(os.environ, GIANTS_MISSION_REPLAY='unrelated',
                             GIANTS_TEST_TELEPORT='step0:1,2,3')
            with patch('tools.mission_probe.instances', return_value=[]), \
                    patch('tools.mission_probe.subprocess.Popen', FakeProcess), \
                    patch('tools.mission_probe.os.environ', inherited):
                report = run(exe, game, root/'probe', 'shop-purchase', wait_idle=0., poll=0.)
            env = FakeProcess.last.kwargs['env']
            self.assertTrue(report['passed'])
            self.assertTrue(report['teleported'])
            self.assertFalse(report['ordinary_route_verified'])
            self.assertTrue(report['stopped_by_runner'])
            self.assertTrue(FakeProcess.last.terminated)
            self.assertEqual(env['GIANTS_AUDIO_MUTE'], '1')
            self.assertEqual(env['GIANTS_MISSION_REPLAY'], 'showcase-mecc')
            self.assertEqual(env['GIANTS_TEST_TELEPORT'], 'step0:near:shop:60')
            self.assertNotIn('--offscreen', FakeProcess.last.command)
            self.assertEqual(report['lines'][2], PURCHASED[0])
            self.assertNotIn(str(root), json.dumps(report))

    def test_fixture_ended_scenario_needs_its_own_endpoint(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            exe, game = installation(root)
            with patch('tools.mission_probe.instances', return_value=[]), \
                    patch('tools.mission_probe.subprocess.Popen', FakeProcess):
                FakeProcess.written = FIRED_LOG
                self.assertTrue(run(exe, game, root/'ended', 'shop-fire',
                                    wait_idle=0., poll=0.)['passed'])
                self.assertFalse(FakeProcess.last.terminated)
                # A silent fixture is stopped at the timeout and does not pass.
                FakeProcess.exits = False
                self.assertFalse(run(exe, game, root/'silent', 'shop-fire',
                                     timeout=0., wait_idle=0., poll=0.)['passed'])
                self.assertTrue(FakeProcess.last.terminated)
            for name in ('ended', 'silent'):
                self.assertTrue((root/name/'report.json').is_file())

    def test_busy_machine_runs_nothing_and_reports_no_pass(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            exe, game = installation(root)
            with patch('tools.mission_probe.instances', return_value=[4242]), \
                    patch('tools.mission_probe.subprocess.Popen', FakeProcess):
                report = run(exe, game, root/'probe', 'shop-fire', wait_idle=0., poll=0.)
            self.assertFalse(report['passed'])
            self.assertEqual(report['exit_code'], 'busy')
            self.assertIsNone(FakeProcess.last)


if __name__ == '__main__':
    unittest.main()
