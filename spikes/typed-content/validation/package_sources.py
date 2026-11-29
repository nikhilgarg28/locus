#!/usr/bin/env python3
from pathlib import Path
import json,hashlib
ROOT=Path(__file__).resolve().parents[1]
files=sorted((ROOT/'locus').rglob('*.lc'))
body='# Annotated target Locus workload\n\nCandidate sources; not compiled or kernel-checked.\n\n'
for p in files:body+=f'## {p.relative_to(ROOT)}\n\n```locus\n{p.read_text().rstrip()}\n```\n\n'
(ROOT/'PROGRAMS.md').write_text(body.rstrip()+'\n')
sources=files+sorted((ROOT/'src').rglob('*.rs'))+sorted((ROOT/'validation').glob('*.py'))+[ROOT/'Cargo.toml',ROOT/'Cargo.lock',ROOT/'locus/Cargo.toml']
(ROOT/'validation/source-manifest.json').write_text(json.dumps({str(p.relative_to(ROOT)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sources},indent=2)+'\n')
print(f'Packaged {len(files)} Locus files; {len(sources)} source hashes')
