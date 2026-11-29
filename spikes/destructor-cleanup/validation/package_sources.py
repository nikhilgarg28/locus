#!/usr/bin/env python3
from pathlib import Path
import hashlib, json
ROOT=Path(__file__).resolve().parents[1]
locus=sorted((ROOT/'locus').rglob('*.lc'))
rust=sorted((ROOT/'src').rglob('*.rs'))
programs='# Target Locus programs and candidate fixtures\n\nThese are annotated, unchecked design workloads. They are not rustc inputs.\n\n'
for p in locus:
 programs+=f'## {p.relative_to(ROOT)}\n\n```locus\n{p.read_text().rstrip()}\n```\n\n'
(ROOT/'PROGRAMS.md').write_text(programs)
packet=ROOT.joinpath('SHAPE-CONTENT.md').read_text()+'\n\n'+ROOT.joinpath('REPORT.md').read_text()+'\n\n'+programs+'\n# Executable Rust experiment\n\n'
for p in rust:packet+=f'## {p.relative_to(ROOT)}\n\n```rust\n{p.read_text().rstrip()}\n```\n\n'
(ROOT/'REVIEW_PACKET.md').write_text(packet)
sources=locus+rust+sorted((ROOT/'validation').glob('*.py'))+[ROOT/'Cargo.toml',ROOT/'Cargo.lock',ROOT/'locus/Cargo.toml']
manifest={str(p.relative_to(ROOT)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sources}
(ROOT/'validation/source-manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
print(f'Packaged {len(locus)} Locus sources and {len(rust)} Rust sources; {len(manifest)} source hashes')
