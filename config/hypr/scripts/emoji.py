#!/usr/bin/env python3
"""Super+. : emoji picker. Type to search by name, Enter copies it (and types it, if
wtype is installed)."""
import os
import shutil
import subprocess
import time
import unicodedata

RANGES = [
    (0x1F600, 0x1F64F),  # faces
    (0x1F90C, 0x1F9FF),  # more faces, people, animals, food
    (0x1F300, 0x1F5FF),  # nature, food, objects, symbols
    (0x1F680, 0x1F6FF),  # transport, places
    (0x1FA70, 0x1FAFF),  # newer objects
    (0x2600, 0x27BF),    # weather, hearts, stars, dingbats
]
SKIP = set(range(0x1F3FB, 0x1F400))  # skin-tone modifiers


def entries():
    seen = set()
    for lo, hi in RANGES:
        for cp in range(lo, hi + 1):
            name = unicodedata.name(chr(cp), "")
            if name and cp not in SKIP and cp not in seen:
                seen.add(cp)
                yield f"{chr(cp)}  {name.lower()}"


def main():
    if subprocess.run(["pkill", "-x", "wofi"]).returncode == 0:
        return  # was open: close it, like the app launcher
    pick = subprocess.run(
        ["wofi", "--dmenu", "-i", "--prompt", "Emoji", "--cache-file", "/dev/null"],
        input="\n".join(entries()), capture_output=True, text=True,
        cwd=os.path.expanduser("~/.config/wofi"),  # wofi resolves CSS @import from its cwd
    ).stdout.strip()
    if not pick:
        return
    emoji = pick.split("  ", 1)[0]
    subprocess.run(["wl-copy", "--", emoji])
    if shutil.which("wtype"):
        time.sleep(0.15)  # let wofi close and focus return to the window
        subprocess.run(["wtype", "--", emoji])
    else:
        subprocess.run(["notify-send", "-a", "Emoji", "-t", "1500", f"{emoji}  copied", "Paste it with Ctrl+V"])


if __name__ == "__main__":
    os.environ.setdefault("LC_ALL", "C.UTF-8")
    main()
