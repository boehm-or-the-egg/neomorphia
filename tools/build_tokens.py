"""Regenerate the token adapters from tokens/tokens.json.

    python tools/build_tokens.py          # write adapters/css/tokens.css and adapters/slint/tokens.slint
    python tools/build_tokens.py --check  # exit 1 if either file is out of date (for CI)

Standard library only.
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "tokens" / "tokens.json"
CSS = ROOT / "adapters" / "css" / "tokens.css"
SLINT = ROOT / "adapters" / "slint" / "tokens.slint"
HEADER = "GENERATED from tokens/tokens.json by tools/build_tokens.py. Do not edit by hand."


def jobs(group):
    return [(k, v) for k, v in group.items() if not k.startswith("$") and isinstance(v, dict) and "value" in v]


def rgb(light, kind):
    return light["highlight"] if kind == "highlight" else light["shade"]


def css_shadow(t, name):
    h = t["height"][name]
    parts = []
    for dx, dy, blur, kind, a in h["layers"]:
        r, g, b = rgb(t["light"], kind)
        parts.append(f"{'inset ' if h['inset'] else ''}{dx}px {dy}px {blur}px rgba({r}, {g}, {b}, {a})")
    return ", ".join(parts)


def build_css(t):
    out = [f"/* {HEADER} */", ":root {"]
    for k, v in jobs(t["color"]):
        out.append(f"  --nm-{k}: {v['value']};")
    for k in ("inset", "low", "lift", "raised"):
        out.append(f"  --nm-{k}: {css_shadow(t, k)};")
    for k, v in jobs(t["radius"]):
        out.append(f"  --nm-r-{k}: {v['value']}px;")
    for k, v in jobs(t["space"]):
        out.append(f"  --nm-{k}: {v['value']}px;")
    for k, v in jobs(t["size"]):
        unit = "" if k == "dim" else "px"
        out.append(f"  --nm-{k}: {v['value']}{unit};")
    ty = t["type"]
    out.append(f"  --nm-font-ui: \"{ty['family-ui']}\", system-ui, sans-serif;")
    out.append(f"  --nm-font-mono: \"{ty['family-mono']}\", ui-monospace, monospace;")
    for k in ("label", "value", "hero", "text"):
        s = ty[k]
        out.append(f"  --nm-fs-{k}: {s['size']}px;")
        out.append(f"  --nm-fw-{k}: {s['weight']};")
        out.append(f"  --nm-ls-{k}: {s['tracking']}px;")
    m = t["motion"]
    out.append(f"  --nm-ease: {m['easing']};")
    for k, v in jobs(m):
        out.append(f"  --nm-t-{k}: {v['value']}ms;")
    out.append("}")
    out.append("@media (prefers-reduced-motion: reduce) {")
    out.append("  :root {")
    for k, _ in jobs(m):
        out.append(f"    --nm-t-{k}: 0ms;")
    out.append("  }")
    out.append("}")
    return "\n".join(out) + "\n"


def slint_color(v):
    return v  # Slint accepts #hex and rgba() literals as written


def build_slint(t):
    o = [f"// {HEADER}", "", "// Whether decorative motion runs. Set it from the OS reduced-motion setting at start and on every change.",
         "export global Motion {", "    in property <bool> on: true;", "}", "", "export global T {"]
    for k, v in jobs(t["color"]):
        o.append(f"    out property <color> {k}: {slint_color(v['value'])};")
    for k, v in jobs(t["radius"]):
        o.append(f"    out property <length> r-{k}: {v['value']}px;")
    for k, v in jobs(t["space"]):
        o.append(f"    out property <length> {k}: {v['value']}px;")
    for k, v in jobs(t["size"]):
        if k == "dim":
            o.append(f"    out property <float> dim: {v['value']};")
        else:
            o.append(f"    out property <length> {k}: {v['value']}px;")
    ty = t["type"]
    o.append(f"    out property <string> font-ui: \"{ty['family-ui']}\";")
    o.append(f"    out property <string> font-mono: \"{ty['family-mono']}\";")
    for k in ("label", "value", "hero", "text"):
        s = ty[k]
        o.append(f"    out property <length> fs-{k}: {s['size']}px;")
        o.append(f"    out property <int> fw-{k}: {s['weight']};")
        o.append(f"    out property <length> ls-{k}: {s['tracking']}px;")
    for k, v in jobs(t["motion"]):
        if v["value"] == 0:
            o.append(f"    out property <duration> t-{k}: 0ms;")
        else:
            o.append(f"    out property <duration> t-{k}: Motion.on ? {v['value']}ms : 0ms;")
    o.append("}")
    o.append("")
    o.append("// A baked nine-slice shadow picture (adapters/rust/bake.rs): `s` = slice size, `e` = reach beyond the element (0 for inset).")
    o.append("export struct Nine {")
    o.append("    img: image,")
    o.append("    s: int,")
    o.append("    e: int,")
    o.append("}")
    o.append("")
    o.append("// Filled by the host at start-up from the baker, one picture per height and radius in use.")
    o.append("export global Shadows {")
    for name in ("island", "recede", "cell", "cell-lift", "cell-in", "control", "segment", "well", "knob"):
        o.append(f"    in-out property <Nine> {name};")
    o.append("}")
    return "\n".join(o) + "\n"


def main():
    t = json.loads(SRC.read_text(encoding="utf-8"))
    targets = {CSS: build_css(t), SLINT: build_slint(t)}
    if "--check" in sys.argv:
        stale = [p for p, s in targets.items() if not p.exists() or p.read_text(encoding="utf-8") != s]
        for p in stale:
            print(f"stale: {p.relative_to(ROOT)}")
        sys.exit(1 if stale else 0)
    for p, s in targets.items():
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(s, encoding="utf-8", newline="\n")
        print(f"wrote {p.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
