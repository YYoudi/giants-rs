"""Run one muted window mission probe and judge its log.

A scenario fixes the showcase mission, the supplied-input fixture variables and
the log lines that must or must not appear. The supplied-test relocation
(`GIANTS_TEST_TELEPORT`, see docs/BUILD.md) starts a probe near its subject
instead of walking the whole ordinary route. Such a run validates only the
services it reaches on the real mission ticket: never the skipped route,
sustained Windows input, campaign completion or fidelity. The scenarios without
a relocation keep the whole ordinary route and stay the acceptance of that path.

    python -m tools.mission_probe --executable <exe> --data-root <game> --output <dir> --scenario shop-fire
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

SCOPE = ('Muted window, supplied movement/look/fire/pointer commands. A relocated scenario '
         'validates only the services it reaches, never the skipped route, sustained Windows '
         'input, campaign completion or fidelity.')
PROCESS = 'giants-rs.exe'
HIGH_VILLAGE = dict(GIANTS_MISSION_REPLAY='showcase-mecc', GIANTS_SHOWCASE_WORLD='Story2',
                    GIANTS_SHOWCASE_MISSION='3')
RPG_SHOP = dict(HIGH_VILLAGE, GIANTS_MISSION_SHOP_PROBE='1', GIANTS_MISSION_WEAPON_FIRE_PROBE='1',
                GIANTS_MISSION_WEAPON_PROBE_ICON='3')
BARRACKS = dict(GIANTS_MISSION_BUILDING_PROBE='1', GIANTS_MISSION_BUILDING_CLASS='1226')
PURCHASED = ['mission_shop_pointer_probe_completed ticket=1 actual_click=true granted=true',
             'mission_shop_overlay_released']
DESTROYED = ['mission_shop_building_weapon_verified ticket=1',
             'mission_building_input_probe_finished ticket=1']
REFUSED = ['panicked at', 'mission_shop_prepare_refused', 'mission_shop_entry_refused',
           'mission_shop_overlay_refused', 'mission_weapon_equipment_refused',
           'mission_weapon_effect_refused', 'mission_projectile_draw_failed',
           'mission_building_hit_refused', 'mission_test_teleport_refused']
NEAR_SHOP = dict(GIANTS_TEST_TELEPORT='step0:near:shop:60')
SHOP_THEN_BARRACKS = dict(GIANTS_TEST_TELEPORT=
    'step0:near:shop:60;shop_closed:near:building:90;building_contacted:stand')
REPORTED = ('mission_test_teleport ', 'mission_shop_', 'mission_throw_', 'mission_reticle_', 'mission_building_',
            'mission_player_fire_finished', 'mission_player_motion_finished', 'panicked at',
            'refused')
FIRED = ['mission_shop_fire_probe_completed']
SCENARIOS = {
    'shop-fire': dict(
        summary='RPG bought through the real shop overlay, fired once, then ended by the fixture.',
        env=RPG_SHOP | NEAR_SHOP, require=PURCHASED + FIRED, forbid=REFUSED, timeout=300.),
    'key-shop-fire': dict(
        summary='As shop-fire, relocated by the supplied press of the preview key F1.',
        env=RPG_SHOP | dict(GIANTS_TEST_TELEPORT_KEY_PROBE='1'),
        require=PURCHASED + FIRED + ['trigger=Key(F1) place=Near { anchor: Shop'],
        once=['mission_test_teleport ticket='], forbid=REFUSED, timeout=300.),
    'shop-repeat': dict(
        summary='RPG bought, then the bought row clicked again through the pointer; closes afterwards.',
        env=RPG_SHOP | NEAR_SHOP | dict(GIANTS_MISSION_SHOP_REPEAT_PROBE='1'),
        require=PURCHASED + FIRED + ['mission_shop_repeat_click_supplied', 'granted=false effective='],
        twice=['mission_shop_click ticket='], forbid=REFUSED, timeout=300.),
    'shop-mg-repeat': dict(
        summary='Machine Gun bought at full ammunition, its row clicked again, then five shots.',
        env=HIGH_VILLAGE | dict(GIANTS_MISSION_SHOP_PROBE='1', GIANTS_MISSION_WEAPON_FIRE_PROBE='1',
                                GIANTS_MISSION_SHOP_REPEAT_PROBE='1',
                                GIANTS_TEST_TELEPORT='step0:near:shop:60'),
        require=PURCHASED + FIRED + ['mission_shop_repeat_click_supplied', 'granted=false effective=',
                                     'shots=5 ammo=795'],
        twice=['mission_shop_click ticket='], forbid=REFUSED, timeout=300.),
    'shop-cancel-reentry': dict(
        summary='Overlay closed with Escape before any click, entered again, then RPG bought and fired.',
        env=RPG_SHOP | dict(GIANTS_MISSION_SHOP_CANCEL_PROBE='1',
                            GIANTS_TEST_TELEPORT='step0:near:shop:60'),
        require=PURCHASED + FIRED + ['mission_shop_cancel_supplied'],
        twice=['mission_shop_overlay_mounted ticket='], forbid=REFUSED, timeout=300.),
    'reticle-stand': dict(
        summary='Crosshair observed from one stand while the fixture aims at the nearest damageable building.',
        env=HIGH_VILLAGE | BARRACKS | dict(GIANTS_TEST_TELEPORT='step0:near:building:90',
                                           GIANTS_MISSION_RETICLE_TRACE='1'),
        require=['mission_building_input_probe'], stop_on=['mission_building_input_probe'],
        linger=25., forbid=['panicked at'], timeout=200.),
    'shop-purchase': dict(
        summary='RPG purchase only; stopped by the runner once the overlay has closed.',
        env=RPG_SHOP | NEAR_SHOP, require=PURCHASED, forbid=REFUSED,
        stop_on=['mission_shop_overlay_released'], linger=6., timeout=300.),
    'shop-grenade': dict(
        summary='Grenade bought through the real shop overlay; stopped once the overlay has closed.',
        env=HIGH_VILLAGE | dict(GIANTS_MISSION_SHOP_PROBE='1', GIANTS_MISSION_WEAPON_PROBE_ICON='8',
                                GIANTS_TEST_TELEPORT='step0:near:shop:60'),
        require=PURCHASED + ['icon=8 granted=true effective=8', 'mission_shop_items ticket=1',
                             'grenade_mine_flare=[5,'],
        stop_on=['mission_shop_overlay_released'], linger=6.,
        forbid=REFUSED + ['mission_shop_click_refused'], timeout=300.),
    'shop-grenade-throw': dict(
        summary='Grenade bought, then one supplied press of the grenade binding: the request is accepted and the '
                'wind-up ends in one decided throw. No launch is acquired, so nothing leaves the inventory.',
        env=HIGH_VILLAGE | dict(GIANTS_MISSION_SHOP_PROBE='1', GIANTS_MISSION_WEAPON_PROBE_ICON='8',
                                GIANTS_MISSION_THROW_PROBE='1', GIANTS_TEST_TELEPORT='step0:near:shop:60'),
        require=PURCHASED + ['mission_shop_items ticket=1', 'grenade_mine_flare=[5,',
                             'mission_throw_press_supplied ticket=1',
                             'mission_throw_request ticket=1 step=918 icon=8 accepted=true timer=0',
                             'mission_throw_decided ticket=1 step=941 icon=8 speed=100 '
                             'launch=unacquired inventory_unchanged=true'],
        once=['mission_throw_request ticket=1', 'mission_throw_decided ticket=1'],
        stop_on=['mission_throw_decided'], linger=4.,
        forbid=REFUSED + ['mission_shop_click_refused', 'mission_throw_step_refused'], timeout=300.),
    'shop-lock': dict(
        summary='Purchase, then the bought RPG aimed at a marked barracks; ends at the first red lock.',
        env=RPG_SHOP | BARRACKS | SHOP_THEN_BARRACKS | dict(GIANTS_MISSION_RETICLE_CAPTURE='lock'),
        require=PURCHASED + ['mission_reticle_capture_observed ticket=1 state=lock '
                             'held_at_capture=true'],
        forbid=REFUSED, timeout=420.),
    'shop-destroy': dict(
        summary='Purchase, then the bought RPG destroys a marked barracks.',
        env=RPG_SHOP | BARRACKS | SHOP_THEN_BARRACKS, require=PURCHASED + DESTROYED,
        forbid=REFUSED, timeout=600.),
    'walk-destroy': dict(
        summary='Whole ordinary route on foot: start, shop, barracks. No relocation.',
        env=RPG_SHOP | BARRACKS | dict(GIANTS_MISSION_REPLAY_BUDGET='2400'),
        require=PURCHASED + DESTROYED, forbid=REFUSED + ['mission_test_teleport '], timeout=2700.),
}


def instances():
    """Process ids of running game executables; one game window runs at a time."""
    try:
        listing = subprocess.run(['tasklist', '/FO', 'CSV', '/NH'], capture_output=True,
                                 text=True, errors='replace', timeout=30,
                                 creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
    except (OSError, subprocess.TimeoutExpired):
        return []
    found = []
    for row in listing.stdout.splitlines():
        cells = row.replace('"', '').split(',')
        if len(cells) > 1 and cells[0].lower() in (PROCESS, 'giants-app.exe'):
            found.append(int(cells[1]))
    return found


def judge(log, exit_code, stopped, scenario):
    """Checks over one finished probe log. `stopped` is the runner's own end."""
    checks = {f'required: {line}': line in log for line in scenario['require']}
    checks.update({f'forbidden: {line}': line not in log for line in scenario['forbid']})
    checks.update({f'exactly once: {line}': log.count(line) == 1
                   for line in scenario.get('once', [])})
    checks.update({f'exactly twice: {line}': log.count(line) == 2
                   for line in scenario.get('twice', [])})
    if scenario.get('stop_on'):
        # The runner closes the fixture once the endpoint lines are logged. A
        # fixture that ends by itself is accepted only with exit zero and all
        # the endpoint lines present.
        checks['ended_after_endpoint'] = stopped or (
            exit_code == 0 and all(line in log for line in scenario['stop_on']))
    else:
        checks['fixture_ended_and_exited_zero'] = exit_code == 0 and not stopped
    return checks


def reported(log):
    return [line for line in log.splitlines() if line.startswith(REPORTED)]


def fixture_variables(env):
    return {k: env[k] for k in sorted(env) if k.startswith('GIANTS_')}


def run(executable, data_root, output, scenario_name, env_overrides=None, timeout=None,
        wait_idle=1800., poll=0.5):
    executable, data_root, output = (Path(p).resolve() for p in (executable, data_root, output))
    scenario = SCENARIOS[scenario_name]
    if output.is_relative_to(data_root) or data_root.is_relative_to(output):
        raise ValueError('Output must be separate from the original installation')
    if output.exists():
        raise ValueError('Refusing to overwrite probe output')
    if not (data_root/'Bin').is_dir() or not any((data_root/'Bin').glob('*.gzp')):
        raise ValueError('Data root must contain Bin/*.gzp')
    if not executable.is_file():
        raise ValueError('Executable absent')
    timeout = scenario['timeout'] if timeout is None else timeout
    # Inherited fixture variables must not turn a scenario into a different test.
    env = {k: v for k, v in os.environ.items() if not k.startswith('GIANTS_')}
    env['GIANTS_AUDIO_MUTE'] = '1'
    env.update(scenario['env'])
    env.update(env_overrides or {})
    report = dict(schema_version=1, scenario=scenario_name, summary=scenario['summary'],
                  executable_sha256=hashlib.sha256(executable.read_bytes()).hexdigest(),
                  fixture_variables=fixture_variables(env), scope=SCOPE,
                  manual_controls_verified=False, fidelity_verified=False)
    waited = time.monotonic()
    while instances() and time.monotonic() - waited < wait_idle:
        time.sleep(2.)
    output.mkdir(parents=True)
    log_path = output/'runtime.log'
    command = [str(executable), '--data-root', str(data_root), '--mecc-menu',
               '--user-data-root', str(output/'profile'), '--capture', str(output/'capture.png')]
    exit_code, stopped, failure = 'busy', False, None
    if instances():
        failure = 'another game window kept running'
    else:
        with log_path.open('xb') as log:
            process = subprocess.Popen(command, env=env, stdout=log, stderr=subprocess.STDOUT,
                                       creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
            (output/'process.json').write_text(json.dumps(dict(pid=process.pid), indent=2),
                                               encoding='utf8')
            began, endpoint = time.monotonic(), None
            while process.poll() is None:
                now = time.monotonic()
                if endpoint is None and scenario.get('stop_on'):
                    text = log_path.read_text(encoding='utf8', errors='replace')
                    if all(line in text for line in scenario['stop_on']):
                        endpoint = now + scenario['linger']
                if endpoint is not None and now >= endpoint:
                    break
                if now - began > timeout:
                    failure = 'runner timeout'
                    break
                time.sleep(poll)
            exit_code = process.poll()
            if exit_code is None:
                stopped = endpoint is not None
                process.terminate()
                try:
                    exit_code = process.wait(timeout=30.)
                except subprocess.TimeoutExpired:
                    process.kill()
                    exit_code = process.wait()
    log = log_path.read_text(encoding='utf8', errors='replace') if log_path.is_file() else ''
    checks = judge(log, exit_code, stopped, scenario)
    checks['no_runner_failure'] = failure is None
    teleported = 'mission_test_teleport ticket=' in log
    report.update(checks=checks, passed=all(checks.values()), exit_code=exit_code,
                  stopped_by_runner=stopped, runner_failure=failure, lines=reported(log),
                  teleported=teleported, ordinary_route_verified=not teleported)
    (output/'report.json').write_text(json.dumps(report, indent=2) + '\n', encoding='utf8')
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--executable', type=Path, required=True)
    parser.add_argument('--data-root', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--scenario', choices=sorted(SCENARIOS), required=True)
    parser.add_argument('--env', action='append', default=[], metavar='KEY=VALUE',
                        help='override one fixture variable')
    parser.add_argument('--timeout', type=float, help='seconds before the runner stops the probe')
    parser.add_argument('--wait-idle', type=float, default=1800.,
                        help='seconds to wait for another game window to close')
    parser.add_argument('--quiet', action='store_true', help='omit the reported log lines')
    args = parser.parse_args()
    overrides = dict(item.split('=', 1) for item in args.env)
    report = run(args.executable, args.data_root, args.output, args.scenario, overrides,
                 args.timeout, args.wait_idle)
    if args.quiet:
        report['lines'] = len(report['lines'])
    print(json.dumps(report, indent=2))
    if not report['passed']:
        raise SystemExit(1)


if __name__ == '__main__':
    main()
