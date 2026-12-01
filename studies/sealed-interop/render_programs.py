"""Produce the reading packet; this does not parse or check any source."""
from pathlib import Path

root = Path(__file__).resolve().parent
files = [root / "provider/src/lib.lc", root / "native/src/lib.rs", root / "client/src/lib.lc"]
files += sorted((root / "cases").glob("*.lc"))
parts = ["# Annotated sealed-value interop sources\n\n"
         "Generated from the source files by render_programs.py. These are future\n"
         "Locus workloads and a native intermediary, not compiled proofs. See README.md.\n"]
for path in files:
    language = "rust" if path.suffix == ".rs" else "locus"
    parts.append(f"\n## {path.relative_to(root)}\n\n```{language}\n{path.read_text()}```\n")
(root / "PROGRAMS.md").write_text("".join(parts))
