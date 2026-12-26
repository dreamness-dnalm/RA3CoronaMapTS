"""Offline two-player regression for the bonus, Apocalypse and choice menu map."""
import argparse
import json
from pathlib import Path
import shutil
import statistics
import subprocess
import tempfile
import time


LOBBY = dict(version=1, seed=42, rules=dict(startingMoney=800, spawnStartingUnits=True), players=[
    dict(slot=slot, type='human', faction='Soviet', spawn=slot, alliance=slot, name=f'Human{slot}')
    for slot in (1, 2)])
BUTTONS = [('Portrait_SovietMiner', '+300经济'), ('Portrait_SovietAntiVehicleVehicleTech3', '天启坦克'),
           ('Portrait_SovietHighTechStructure', '作弊模式')]


def requests(folder, player, replay):
    yield 'load', dict(path=str(folder / 'build/manifest.json'), lobby=LOBBY)
    previous = 0
    for frame, index in [(3, 0), (4, 1), (5, 1), (6, 2), (7, 3), (8, 2), (9, 3), (10, 3),
                         (453, 1), (454, 0), (455, 1)]:
        if index:
            event = dict(player=player, index=index, frame=frame, kind='topClick')
            if frame in (8, 10):
                event.update(kind='dialog', id=1001)
            yield 'input', event
        yield 'step', dict(frames=frame - previous)
        previous = frame
    if replay:
        path = f'/players/{player}/money'
        yield 'recording', {}
        yield 'seek', dict(frame=3)
        yield 'breakpoints', dict(frames=[], conditions=[dict(path=path, op='gt', value=800)], pauseOnError=True)
        yield 'step', dict(frames=7)
        yield 'breakpoints', dict(frames=[], conditions=[], pauseOnError=False)
        yield 'seek', dict(frame=10)
        yield 'trace', dict(kind='input', **{'from': 4, 'to': 4})
        yield 'exportScenario', dict(paths=[path])
        yield 'intervene', dict(kind='topClick', index=2, player=player)
        yield 'recording', {}
        yield 'reset', {}
        yield 'recording', {}


def run(command, folder, data=None):
    result = subprocess.run(command, cwd=folder, input=data, capture_output=True, timeout=90)
    if result.returncode:
        raise RuntimeError((result.stderr or result.stdout).decode(errors='replace')[-1500:])
    return result.stdout


def session(vm, folder, player, replay):
    calls = list(requests(folder, player, replay))
    data = ''.join(json.dumps(dict(jsonrpc='2.0', id=number, method=method, params=params)) + '\n'
                   for number, (method, params) in enumerate(calls))
    start = time.perf_counter()
    raw = run([vm, 'serve', '--scenario', 'scenario.json'], folder, data.encode())
    elapsed = (time.perf_counter() - start) * 1000
    rows = []
    for number, (line, (method, params)) in enumerate(zip(raw.splitlines(), calls, strict=True)):
        reply = json.loads(line)
        if reply.get('id') != number or 'error' in reply:
            raise RuntimeError(f'{method}: {str(reply)[:500]}')
        rows.append((method, params, reply['result']))
    return rows, elapsed


def check(condition, evidence):
    if not condition:
        raise ValueError(evidence)


def difference(left, right, path=''):
    if type(left) != type(right):
        return path, left, right
    if isinstance(left, dict):
        for key in sorted(left.keys() | right.keys()):
            child = path + '/' + key.replace('~', '~0').replace('/', '~1')
            if key not in left or key not in right:
                return child, left.get(key, '<missing>'), right.get(key, '<missing>')
            diff = difference(left[key], right[key], child)
            if diff:
                return diff
    elif isinstance(left, list):
        return difference(dict(enumerate_strings(left)), dict(enumerate_strings(right)), path)
    elif left != right:
        return path, left, right


def enumerate_strings(items):
    return ((str(index), item) for index, item in enumerate(items))


def verify(rows, slot, replay):
    actor, peer = f'Player_{slot}', f'Player_{3-slot}'
    worlds, events, callbacks = {}, [], []
    for method, params, result in rows:
        if method == 'recording':
            break
        if method == 'input':
            events.append(params)
            continue
        frame, world = result['frame'], result['world']
        worlds[str(frame)] = world
        players = world['players']
        ui = world['ui']['players']
        for number in (1, 2):
            name = f'Player_{number}'
            check(players[name]['type'] == 'human' and players[name]['slot'] == number, name)
            if frame == 3:
                for index, (icon, title) in enumerate(BUTTONS, 1):
                    button = ui[str(number)]['buttons'][str(index)]
                    check((button['icon'], button['tooltip'], button['visible'], button['enabled']) ==
                          (icon, title, 1, 1), (name, index, button))
        mine, other = ui[str(slot)], ui[str(3-slot)]
        check(other['buttons']['1']['enabled'] == 1 and not other['dialog'].get('id'), (frame, peer, other))
        money = 800 + 300 * (frame >= 4) + 50000 * (frame >= 10) + 300 * (frame >= 455)
        for name, balance, power in [(actor, money, 9000 if frame >= 8 else 0), (peer, 800, 0)]:
            check((players[name]['money'], players[name]['power']) == (balance, power), (frame, name, players[name]))
        tanks = [(unit['owner'], unit.get('waypoint')) for unit in world['unitsById'].values()
                 if unit.get('thing') == 'SovietAntiVehicleVehicleTech3']
        check(tanks == ([(actor, actor + '_Start')] if frame >= 6 else []), (frame, tanks))
        if frame >= 3:
            button = mine['buttons']['1']
            ready = frame in (3, 454)
            check(button['enabled'] == int(ready) and button.get('timerVisible', 0) == int(not ready), (frame, button))
        dialog = mine['dialog']
        if frame in (7, 9):
            check(dialog['id'] == 1001 and dialog['text'] == '作弊模式' and
                  [dialog['options'][key] for key in ('2', '3')] == ['9000电力', '50000经济'], dialog)
        else:
            check(not dialog.get('id'), (frame, dialog))
        logs = result.get('logs', [])
        check(not any(row.get('severity') == 'error' for row in logs), (frame, 'VM error'))
        if events and events[-1]['frame'] == frame:
            event = events[-1]
            rejected = frame in (5, 453)
            inputs = [row for row in logs if row['kind'] == 'input' and row['frame'] == frame]
            check(len(inputs) == 1 and inputs[0]['name'] == ('disabled' if rejected else 'accepted') and
                  inputs[0]['data']['player'] == actor and inputs[0]['data']['index'] == event['index'], (frame, inputs))
            prefix = 'dialog' if event['kind'] == 'dialog' else 'click'
            message = f"<pos:BTN>{prefix} player={actor} index={event['index']}"
            hits = [row for row in logs if row['frame'] == frame and row['name'] == 'DEBUG_STRING'
                    and message in row['data']['1']]
            check(len(hits) == int(not rejected), (frame, message, hits))
            if hits:
                callbacks.append(frame)
    check(list(worlds) == '0 3 4 5 6 7 8 9 10 453 454 455'.split(), list(worlds))
    if replay:
        recorded, back, _, paused, _, seek, trace, scenario, _, branch, reset, cleared = [row[2] for row in rows[-12:]]
        check(recorded['events'] == events and 'changes' in recorded, recorded)
        check(paused['paused'] and paused['pauseReason'] == 'condition' and paused['frame'] == 4, 'breakpoint')
        for snapshot, frame in [(back, '3'), (paused, '4'), (seek, '10'), (reset, '0')]:
            diff = difference(worlds[frame], snapshot['world'])
            check(not diff, (frame, diff))
        check(not trace['truncated'] and [row['frame'] for row in trace['rows']] == [4], trace)
        check(scenario['assertions'][0]['equals'] == 51100, scenario['assertions'])
        check(branch['events'] == events[:7] + [dict(player=actor, kind='topClick', index=2, frame=11)], branch)
        check(cleared == dict(events=[], changes=[]), cleared)
    return worlds, callbacks


def perspectives(worlds, slot):
    result = {}
    for frame, world in worlds.items():
        result[frame] = {}
        for role, number in [('actor', slot), ('peer', 3-slot)]:
            player = world['players'][f'Player_{number}']
            result[frame][role] = dict(money=player['money'], power=player['power'],
                                       ui=world['ui']['players'][str(number)])
    return result


def trend(samples):
    return dict(samplesMs=samples, medianMs=statistics.median(samples), minMs=min(samples), maxMs=max(samples),
                lastMinusFirstMs=round(samples[-1] - samples[0], 2))


def resource_evidence(index):
    rows = index['resources']
    warning = index.get('modWarning') or index.get('ModWarning')
    verified = not warning and (index.get('layer') != 'mod' or
                                ('modWarning' in index and bool(index.get('manifests'))))
    result = []
    for icon, title in BUTTONS:
        sources = sorted({row['source'] for row in rows if row['kind'] == 'textures' and row['id'] == icon})
        labels = [row for row in rows if row['kind'] == 'strings' and
                  (row['id'] == title or row.get('displayName') == title)]
        status = 'unknown'
        if sources and not warning:
            status = 'present'
        elif verified and 'textures' in index.get('completeKinds', []):
            status = 'missing'
        result.append(dict(icon=icon, status=status, sources=sources, tooltip=title,
                           tooltipSource='src/main.ts literal', stringMatches=labels))
    return dict(layer=index.get('layer'), config=index.get('config'), manifests=index.get('manifests'),
                modWarning=warning, buttons=result)


def accept(args):
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        shutil.copytree(args.map / 'ra3ts/src', folder / 'src')
        shutil.copyfile(args.map / 'waypoints.json', folder / 'waypoints.json')
        points = json.loads((folder / 'waypoints.json').read_text(encoding='utf-8-sig'))['waypoints']
        (folder / 'scenario.json').write_text(json.dumps({'waypoints': [
            {key: point[key] for key in ('name', 'x', 'y', 'z') if key in point} for point in points]}), encoding='utf8')
        run([args.ra3ts, 'build', 'src/main.ts', 'build'], folder)
        report = dict(icons=BUTTONS, resourceEvidence='unknown', replay=args.replay, views={})
        if args.index:
            report['resourceEvidence'] = {str(path): resource_evidence(json.loads(path.read_text(encoding='utf-8-sig')))
                                          for path in args.index}
        reference = None
        for slot in (1, 2):
            samples, baseline = [], None
            actor = f'Player_{slot}'
            for attempt in range(args.runs):
                rows, elapsed = session(args.vm, folder, actor, args.replay)
                worlds, callbacks = verify(rows, slot, args.replay)
                if baseline is not None:
                    diff = difference(baseline, worlds)
                    check(not diff, (actor, attempt + 1, diff))
                baseline = worlds
                samples.append(round(elapsed, 2))
            view = perspectives(worlds, slot)
            if reference is not None:
                diff = difference(reference, view)
                check(not diff, ('perspective', diff))
            reference = view
            report['views'][actor] = dict(callbackFrames=callbacks, timing=trend(samples),
                                          checkpoints=len(worlds), finalMoney=worlds['455']['players'][actor]['money'])
        return report


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for option in ('map', 'ra3ts', 'vm'):
        parser.add_argument('--' + option, type=Path, required=True)
    parser.add_argument('--replay', action='store_true')
    parser.add_argument('--index', action='append', type=Path, help='SuperWB resource index JSON, repeat per layer')
    parser.add_argument('--runs', type=int, default=3)
    options = parser.parse_args()
    if options.runs < 2:
        parser.error('--runs must be at least 2')
    try:
        options.ra3ts = options.ra3ts.resolve(strict=True)
        options.vm = options.vm.resolve(strict=True)
        print(json.dumps(accept(options), ensure_ascii=False))
    except (OSError, ValueError, RuntimeError, KeyError, IndexError, TypeError, subprocess.TimeoutExpired) as error:
        raise SystemExit(json.dumps(dict(error=str(error)[:1500], resourceEvidence='unknown')))
