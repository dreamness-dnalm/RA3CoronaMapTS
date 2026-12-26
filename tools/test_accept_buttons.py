import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / 'skills/ra3ts/scripts/accept_buttons.py'
spec = importlib.util.spec_from_file_location('accept_buttons', SCRIPT)
buttons = importlib.util.module_from_spec(spec)
spec.loader.exec_module(buttons)


class AcceptanceTests(unittest.TestCase):
    @unittest.skipUnless(os.getenv('BUTTON_INDEX_BIN'), 'requires trusted SuperWB build and Corona 6.321')
    def test_real_mount_and_failures(self):
        binary = Path(os.environ['BUTTON_INDEX_BIN'])
        project = Path(os.environ['BUTTON_MAP_COPY'])
        root = os.environ['BUTTON_WB_ROOT']
        config = os.environ['BUTTON_CORONA_CONFIG']
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            def export(tool, mod, output):
                return subprocess.run(['dotnet', tool, project, root, mod, folder / output],
                                      capture_output=True, timeout=120)

            result = export(binary, config, 'good')
            self.assertEqual(result.returncode, 0, result.stderr)
            index = json.loads((folder / 'good/mod.json').read_text(encoding='utf8'))
            self.assertFalse(index['modWarning'])
            rows = buttons.resource_evidence(index)['buttons']
            self.assertEqual([row['status'] for row in rows], ['unknown', 'present', 'present'])
            for row in rows[1:]:
                self.assertTrue(any(source.endswith('corona_6.321.lyi') for source in row['sources']))
            self.assertTrue(any(row['id'] == 'Portrait_SovietHarvester_big' and row['kind'] == 'textures'
                                for row in index['resources']))
            missing = folder / 'missing.skudef'
            missing.write_text('add-big missing.big\n', encoding='utf8')
            failed = export(binary, missing, 'broken')
            self.assertNotEqual(failed.returncode, 0)
            self.assertIn(b'ModWarning', failed.stderr)
            self.assertFalse((folder / 'broken/mod.json').exists())
            stripped = folder / 'stripped'
            stripped.mkdir()
            for file in binary.parent.iterdir():
                if file.is_file() and file.name != 'RA3GlyphCache.dll':
                    shutil.copyfile(file, stripped / file.name)
            failed = export(stripped / binary.name, config, 'no-component')
            self.assertNotEqual(failed.returncode, 0)
            self.assertIn(b'RA3GlyphCache.dll', failed.stderr)
            self.assertFalse((folder / 'no-component/mod.json').exists())

    def test_partial_mod_never_proves_absence(self):
        index = dict(layer='mod', resources=[], completeKinds=['textures'], manifests=['HighResShadow.big'])
        for warning in ({}, {'modWarning': 'missing component'}, {'ModWarning': 'mount failed'},
                        {'modWarning': '', 'manifests': []}):
            evidence = buttons.resource_evidence(index | warning)
            self.assertEqual([row['status'] for row in evidence['buttons']], ['unknown'] * 3)

    def test_index_scope(self):
        index = dict(resources=[dict(kind='strings', id='NAME:TANK', displayName='天启坦克', source='environment'),
                                dict(kind='textures', id='Portrait_SovietMiner_big', source='WB'),
                                dict(kind='textures', id=buttons.BUTTONS[1][0], source='MOD')])
        miner, tank, menu = buttons.resource_evidence(index)['buttons']
        self.assertEqual(miner['status'], 'unknown')
        self.assertEqual(tank['sources'], ['MOD'])
        self.assertEqual(tank['stringMatches'][0]['id'], 'NAME:TANK')
        self.assertFalse(menu['stringMatches'])
        index['completeKinds'] = ['textures']
        self.assertEqual(buttons.resource_evidence(index)['buttons'][0]['status'], 'missing')

    def test_inputs(self):
        calls = list(buttons.requests(Path('.'), 'Player_2', True))
        events = [params for method, params in calls if method == 'input']
        self.assertEqual([event['frame'] for event in events], [4, 5, 6, 7, 8, 9, 10, 453, 455])
        self.assertTrue(all(event['player'] == 'Player_2' for event in events))
        self.assertNotIn('frame', dict(calls)['intervene'])

    def test_pointer(self):
        self.assertEqual(buttons.difference({'a/b~': [1]}, {'a/b~': [2]}), ('/a~1b~0/0', 1, 2))
        self.assertIsNotNone(buttons.difference({}, {'key': None}))
        self.assertIsNotNone(buttons.difference(True, 1))

    def test_peer_leak(self):
        world = dict(players={f'Player_{slot}': dict(money=800, power=0) for slot in (1, 2)},
                     ui=dict(players={'1': {}, '2': {}}))
        expected = buttons.perspectives({'4': world}, 1)
        self.assertEqual(expected, buttons.perspectives({'4': world}, 2))
        world['players']['Player_1']['money'] += 300
        actual = buttons.perspectives({'4': world}, 2)
        self.assertEqual(buttons.difference(expected, actual)[0], '/4/peer/money')

    def test_trend(self):
        self.assertEqual(buttons.trend([10, 99, 9]), dict(samplesMs=[10, 99, 9], medianMs=10,
                                                         minMs=9, maxMs=99, lastMinusFirstMs=-1))
