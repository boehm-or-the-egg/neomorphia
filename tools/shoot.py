"""Capture the reference pages as PNGs with a headless Chromium-family browser.

    python tools/shoot.py                 # all shots into reference/shots/
    set NM_BROWSER=<path to chrome/edge/chromium>   # if auto-detection fails

Standard library only. Needs network once for the web fonts (or Manrope/JetBrains Mono installed locally).
"""
import glob
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "reference" / "shots"

# (file, page, hash, width, height, scale)
SHOTS = [
    ("screen-rest.png", "specimen.html", "#rest", 1600, 1000, 1),
    ("screen-edit.png", "specimen.html", "#edit", 1600, 1000, 1),
    ("screen-edit@2x.png", "specimen.html", "#edit", 1600, 1000, 2),
    ("parts.png", "parts.html", "", 1600, 1560, 1),
]


def browser():
    env = os.environ.get("NM_BROWSER")
    if env:
        return env
    candidates = [
        shutil.which("chrome"), shutil.which("chromium"), shutil.which("google-chrome"), shutil.which("msedge"),
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    ]
    candidates += sorted(glob.glob(os.path.expanduser(r"~/AppData/Local/ms-playwright/chromium-*/chrome-win*/chrome.exe")), reverse=True)
    candidates += sorted(glob.glob(os.path.expanduser("~/.cache/ms-playwright/chromium-*/chrome-linux*/chrome")), reverse=True)
    for c in candidates:
        if c and Path(c).exists():
            return c
    sys.exit("no Chromium-family browser found; set NM_BROWSER")


def main():
    exe = browser()
    OUT.mkdir(parents=True, exist_ok=True)
    for name, page, frag, w, h, s in SHOTS:
        url = (ROOT / "reference" / page).as_uri() + frag
        out = OUT / name
        subprocess.run([exe, "--headless=new", "--disable-gpu", "--hide-scrollbars", f"--window-size={w},{h}",
                        f"--force-device-scale-factor={s}", "--virtual-time-budget=6000", f"--screenshot={out}", url],
                       check=True, capture_output=True)
        print(f"wrote {out.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
