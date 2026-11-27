"""nlint: check UI source files against the Neomorphia grammar.

    python tools/nlint.py <path> [<path> ...]      # files or folders
    python tools/nlint.py --strict <path>          # warnings also fail

Scans .css .scss .html .slint .tsx .jsx .ts .js .vue .svelte files. Standard library only.
Exit code: 0 clean, 1 errors (or warnings with --strict).

Errors break a law outright; warnings are values that are probably off-grammar. A line can opt out of one rule with a
comment containing `nlint-ok: <rule>` and a reason, for example `/* nlint-ok: gradient (native range track fill) */`.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOKENS = json.loads((ROOT / "tokens" / "tokens.json").read_text(encoding="utf-8"))
EXTS = {".css", ".scss", ".html", ".slint", ".tsx", ".jsx", ".ts", ".js", ".vue", ".svelte"}
SKIP_DIRS = {"node_modules", ".git", "target", "dist", "build", ".next"}


def norm_hex(h):
    h = h.lower().lstrip("#")
    if len(h) in (3, 4):
        h = "".join(c * 2 for c in h)
    return "#" + h[:6]


PALETTE = {norm_hex(v["value"]) for k, v in TOKENS["color"].items() if isinstance(v, dict) and v["value"].startswith("#")}
PALETTE |= {"#ffffff", "#000000"}
SIGNAL = norm_hex(TOKENS["color"]["signal"]["value"])
RADII = {v["value"] for k, v in TOKENS["radius"].items() if isinstance(v, dict)} | {0, 2, 3, 6, 7, 9, 12}
DURATIONS = {v["value"] for k, v in TOKENS["motion"].items() if isinstance(v, dict)}
MAX_MS = TOKENS["motion"]["max"]["value"]
FADE_MS = TOKENS["motion"]["fade"]["value"]
FONTS = {TOKENS["type"]["family-ui"].lower(), TOKENS["type"]["family-mono"].lower()}
GENERIC_FONTS = {"system-ui", "sans-serif", "serif", "monospace", "ui-monospace", "ui-sans-serif", "inherit", "initial",
                 "-apple-system", "blinkmacsystemfont", "segoe ui", "material symbols outlined", "var"}

RULES = [
    # (rule, level, regex, message)
    ("gradient", "error", re.compile(r"(linear|radial|conic)-gradient\(|@linear-gradient|@radial-gradient"),
     "gradients are not part of the material (L1, grammar/03-depth.md)"),
    ("glass", "error", re.compile(r"backdrop-filter|filter:\s*blur|\bblur\(\s*[1-9]"),
     "no glass or blur (grammar/03-depth.md)"),
    ("texture", "error", re.compile(r"(grain|noise|texture)[\w-]*\.(png|jpe?g|webp)", re.I),
     "no texture tiles (grammar/10-lessons.md)"),
    ("modal", "warning", re.compile(r"\b(window\.confirm|confirm\(|alert\(|<dialog\b|role=\"alertdialog\")"),
     "no modals or confirmations for reversible actions (grammar/08-interaction.md)"),
    ("spinner", "warning", re.compile(r"\b(spinner|loading-indicator|progress-ring|Spinner)\b"),
     "no spinners (L10)"),
]

HEX = re.compile(r"#[0-9a-fA-F]{3,8}\b")
DURATION = re.compile(r"(?<![\w.-])(\d+(?:\.\d+)?)(ms|s)\b")
RADIUS = re.compile(r"border-radius\s*:\s*([^;}{]+)")
FONT_FAMILY = re.compile(r"font-family\s*:\s*([^;}{]+)")
BOX_SHADOW = re.compile(r"box-shadow\s*:\s*([^;}{]+)")
TEXT_COLOR = re.compile(r"(?<![\w-])color\s*:\s*([^;}{\"'<>]+)")


def is_token_file(p):
    return p.name in ("tokens.css", "tokens.slint") or "nlint" in p.name


def check_line(path, n, line, out):
    ok = set(re.findall(r"nlint-ok:\s*([\w-]+)", line))

    def add(rule, level, msg):
        if rule not in ok:
            out.append((level, f"{path}:{n}: [{rule}] {msg}"))

    for rule, level, rx, msg in RULES:
        if rx.search(line):
            add(rule, level, msg)

    if not is_token_file(path):
        for h in HEX.findall(line):
            if len(h) in (4, 5, 7, 9) and norm_hex(h) not in PALETTE:
                add("colour", "warning", f"{h} is not a Neomorphia colour; use a token (grammar/04-colour.md)")

    for m in TEXT_COLOR.finditer(line):
        v = m.group(1).lower()
        if "signal" in v and "on-signal" not in v or SIGNAL in v:
            add("signal-text", "error", "signal is never a text colour (L5)")

    for m in DURATION.finditer(line):
        if not re.search(r"(transition|animation|duration|animate|delay)", line, re.I):
            continue
        ms = float(m.group(1)) * (1000 if m.group(2) == "s" else 1)
        if ms > MAX_MS and ms != FADE_MS:
            add("motion", "error", f"{m.group(0)} is longer than the {MAX_MS} ms ceiling (L11)")
        elif ms not in DURATIONS and ms != 0:
            add("motion", "warning", f"{m.group(0)} is not a motion token (now/quick/base/max/fade)")

    for m in RADIUS.finditer(line):
        for px in re.findall(r"(\d+(?:\.\d+)?)px", m.group(1)):
            if float(px) not in RADII and float(px) < 999:
                add("radius", "warning", f"radius {px}px is off the family 16/8/5/4/1/round (or nested = parent - padding)")

    for m in FONT_FAMILY.finditer(line):
        fams = [f.strip().strip("'\"").lower() for f in m.group(1).split(",")]
        for f in fams:
            if f and not f.startswith(("var(", "t.")) and f not in FONTS and f not in GENERIC_FONTS:
                add("font", "warning", f"font '{f}' is not Manrope or JetBrains Mono (grammar/05-type.md)")

    for m in BOX_SHADOW.finditer(line):
        v = m.group(1).strip()
        if v in ("none", "inherit") or v.startswith("var(--nm-") and "," not in v.replace("var(--nm-", ""):
            continue
        if not is_token_file(path):
            add("shadow", "warning", "use one of the four heights: var(--nm-inset|low|lift|raised) (L3)")


def files(args):
    for a in args:
        p = Path(a)
        if p.is_file():
            yield p
        elif p.is_dir():
            for f in p.rglob("*"):
                if f.suffix in EXTS and f.is_file() and not (set(f.parts) & SKIP_DIRS):
                    yield f


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    strict = "--strict" in sys.argv
    if not args:
        print(__doc__)
        sys.exit(2)
    out = []
    count = 0
    for f in files(args):
        count += 1
        try:
            text = f.read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        for n, line in enumerate(text.splitlines(), 1):
            check_line(f, n, line, out)
    errors = [m for lvl, m in out if lvl == "error"]
    warnings = [m for lvl, m in out if lvl == "warning"]
    for m in errors:
        print("error   " + m)
    for m in warnings:
        print("warning " + m)
    print(f"nlint: {count} files, {len(errors)} errors, {len(warnings)} warnings")
    sys.exit(1 if errors or (strict and warnings) else 0)


if __name__ == "__main__":
    main()
