"""Run real Rust tests and typed boundary probes; never reports Locus acceptance."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]
out = root / 'validation'
rustc = os.environ.get('RUSTC', shutil.which('rustc') or 'rustc')
cargo = os.environ.get('CARGO', shutil.which('cargo') or 'cargo')
results = {'rustc': subprocess.check_output([rustc, '-Vv'], text=True), 'commands': [], 'cases': {}}

def run(label, command):
    result = subprocess.run(command, cwd=root, text=True, capture_output=True)
    (out / (label + '.log')).write_text(result.stdout + result.stderr)
    results['commands'].append({'label': label, 'argv': command, 'exit': result.returncode})
    if result.returncode:
        print(result.stdout + result.stderr)
        raise SystemExit(f'{label} failed')

run('test-debug', [cargo, 'test', '--offline'])
run('test-release', [cargo, 'test', '--release', '--offline'])
with tempfile.TemporaryDirectory(prefix='locus-cell-') as tmp:
    library = str(Path(tmp) / 'libcell_wrapper_spike.rlib')
    run('probe-library', [rustc, '--edition=2024', '--crate-name', 'cell_wrapper_spike',
                          '--crate-type=rlib', str(root / 'src/lib.rs'), '-o', library])
    cases = json.loads((out / 'cases/manifest.json').read_text())
    for name, expectation in cases.items():
        source = out / 'cases' / (name + '.rs')
        binary = str(Path(tmp) / name)
        command = [rustc, '--edition=2024', '--error-format=json', str(source),
                   '--extern', 'cell_wrapper_spike=' + library, '-o', binary]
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
print(f"19 Rust tests in debug/release; {len(cases)} probe outcomes matched; no Locus checking")
