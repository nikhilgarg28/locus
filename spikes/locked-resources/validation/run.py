"""Run real Rust tests and typed boundary probes; never reports Locus acceptance."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import re
import resource
import signal
import tempfile

root = Path(__file__).resolve().parents[1]
out = root / 'validation'
rustc = os.environ.get('RUSTC', shutil.which('rustc') or 'rustc')
cargo = os.environ.get('CARGO', shutil.which('cargo') or 'cargo')
results = {'rustc': subprocess.check_output([rustc, '-Vv'], text=True), 'commands': [], 'cases': {}}

def run(label, command):
    result = subprocess.run(command, cwd=root, text=True, capture_output=True, timeout=90)
    (out / (label + '.log')).write_text(result.stdout + result.stderr)
    results['commands'].append({'label': label, 'argv': command, 'exit': result.returncode})
    if result.returncode:
        print(result.stdout + result.stderr)
        raise SystemExit(f'{label} failed')

run('test-debug', [cargo, 'test', '--offline'])
run('test-release', [cargo, 'test', '--release', '--offline'])
with tempfile.TemporaryDirectory(prefix='locus-locked-') as tmp:
    library = str(Path(tmp) / 'liblocked_resources_spike.rlib')
    run('probe-library', [rustc, '--edition=2024', '--crate-name', 'locked_resources_spike',
                          '--crate-type=rlib', str(root / 'src/lib.rs'), '-o', library])
    cases = json.loads((out / 'cases/manifest.json').read_text())
    for name, expectation in cases.items():
        source = out / 'cases' / (name + '.rs')
        binary = str(Path(tmp) / name)
        command = [rustc, '--edition=2024', '--error-format=json', str(source),
                   '--extern', 'locked_resources_spike=' + library, '-o', binary]
        proc = subprocess.run(command, capture_output=True, text=True)
        diagnostics = [json.loads(line) for line in proc.stderr.splitlines() if line.startswith('{')]
        codes = [d['code']['code'] for d in diagnostics if d.get('code')]
        rendered = ''.join(d.get('rendered', '') or '' for d in diagnostics)
        (out / 'cases' / (name + '.stderr')).write_text(rendered.rstrip() + '\n' if rendered else '')
        wanted = expectation['expected_error']
        executed = None
        if wanted:
            ok = proc.returncode != 0 and (wanted in codes or wanted in rendered)
        else:
            ok = proc.returncode == 0
            if ok:
                execution = subprocess.run([binary], capture_output=True, text=True)
                ok = execution.returncode == 0
                executed = {'argv': [binary], 'exit': execution.returncode,
                            'stdout': execution.stdout, 'stderr': execution.stderr}
        results['cases'][name] = {'expected_error': wanted, 'actual_codes': codes,
                                 'compile_argv': command, 'compile_exit': proc.returncode,
                                 'execution': executed, 'passed': ok}
    (out / 'results.json').write_text(json.dumps(results, indent=2) + '\n')
    failures = [name for name, result in results['cases'].items() if not result['passed']]
    if failures:
        raise SystemExit('unexpected probe outcomes: ' + ', '.join(failures))
run('abort-build', [cargo, 'build', '--offline', '--bin', 'edit_abort'])
# Do not leave a core dump. The parent observes the policy boundary directly.
def no_core_dump():
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
binary = str(root / 'target/debug/edit_abort')
with tempfile.TemporaryDirectory(prefix='locus-abort-') as child_dir:
    aborted = subprocess.run([binary], cwd=child_dir, text=True, capture_output=True,
                             timeout=10, preexec_fn=no_core_dump)
(out / 'edit-abort.log').write_text(aborted.stdout + aborted.stderr)
results['abort'] = {'argv': [binary], 'exit': aborted.returncode,
                    'expected_signal': 'SIGABRT',
                    'recovery_reached': 'UNEXPECTED RECOVERY' in aborted.stderr}
assert aborted.returncode == -signal.SIGABRT, results['abort']
assert not results['abort']['recovery_reached']
(out / 'results.json').write_text(json.dumps(results, indent=2) + '\n')
counts = [sum(int(n) for n in re.findall(r'test result: ok\. (\d+) passed',
          (out / (label + '.log')).read_text())) for label in ['test-debug', 'test-release']]
print(f"Rust tests debug/release: {counts}; {len(cases)} boundary probes; abort boundary confirmed; no Locus checking")
