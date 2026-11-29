#!/usr/bin/env python3
"""Produce an exact, annotated source packet for independent review."""
import hashlib, json
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
sources=sorted((ROOT/"locus/src").glob("*.lc"))
parts=["# Candidate Locus programs: generic permissions and resources\n",
       "These are exploratory source files, not compiler-checked programs. "
       "See REPORT.md for primitive assumptions, open gates, and measured results. "
       "Proof holes are obligations, not successful proofs.\n"]
for p in sources:
    parts.append(f"## {p.relative_to(ROOT)}\n\n```locus\n{p.read_text()}```\n")
(ROOT/"PROGRAMS.md").write_text("\n".join(parts))
files=sources+sorted((ROOT/"src").glob("*.rs"))+[ROOT/"validation/algebra.py",ROOT/"validation/compile_cases.py",ROOT/"validation/shared_validation.py"]
manifest=[{"path":str(p.relative_to(ROOT)),"sha256":hashlib.sha256(p.read_bytes()).hexdigest()} for p in files]
(ROOT/"validation/source-manifest.json").write_text(json.dumps(manifest,indent=2)+"\n")
packet=[(ROOT/"REPORT.md").read_text(),(ROOT/"REVIEW_FOLLOWUP.md").read_text(),"\n# Annotated candidate Locus source\n",(ROOT/"PROGRAMS.md").read_text(),"\n# Executable Rust source\n"]
for p in sorted((ROOT/"src").glob("*.rs")):
    packet.append(f"## {p.relative_to(ROOT)}\n\n```rust\n{p.read_text()}```\n")
(ROOT/"REVIEW_PACKET.md").write_text("\n".join(packet))
print(f"packaged {len(sources)} Locus modules and {len(list((ROOT/'src').glob('*.rs')))} Rust modules")
