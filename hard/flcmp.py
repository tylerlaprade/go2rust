from collections import Counter
from pathlib import Path

names = {f"{a}/{k}": Path(f"out-{a}/{k}.txt").read_text().splitlines() for a in ("intel", "arm") for k in ("go", "ours-release", "ours-dev")}
for a, b in [("intel/go", "intel/ours-release"), ("intel/ours-release", "intel/ours-dev"), ("intel/ours-release", "arm/ours-release"), ("arm/ours-release", "arm/ours-dev"), ("intel/go", "arm/ours-release"), ("arm/go", "arm/ours-release"), ("intel/go", "arm/go")]:
    x, y = names[a], names[b]
    bad = [(p, q) for p, q in zip(x, y, strict=True) if p != q]
    print(f"{a} against {b}: {len(bad)} of {len(x)} lines differ", dict(Counter(p.split()[0] for p, _ in bad).most_common(12)))
    for p, q in bad[:4]:
        print("   ", p[:200], "|", q[:200])
