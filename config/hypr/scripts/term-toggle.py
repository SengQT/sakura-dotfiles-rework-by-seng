#!/usr/bin/env python3
"""Super+` : pull your terminal over whatever you're doing, press again to put it back.

* First press: the most recently used kitty window (never the one running Claude Code)
  comes to the current workspace, maximized on top of everything, and gets focus.
  No terminal open? A new one is started.
* Second press: the terminal goes back where it came from (its workspace and size; a
  terminal this script started is tucked away in a hidden workspace for next time), and
  the window you were using before gets focus again.
"""
import json
import os
import subprocess
import time

STATE = os.path.join(os.environ.get("XDG_RUNTIME_DIR", "/tmp"), "sakura-term.json")
STASH = "special:term"  # hidden workspace for a terminal this script started


def hypr(what):
    out = subprocess.run(["hyprctl", what, "-j"], capture_output=True, text=True).stdout
    try:
        return json.loads(out)
    except ValueError:
        return None


def dispatch(expr):
    subprocess.run(["hyprctl", "dispatch", expr], capture_output=True)


def win(addr):
    return f'window = "address:{addr}"'


def lua_ws(ws):
    """Workspace for a Lua dispatcher: its number, or its name (special workspaces)."""
    return str(ws) if isinstance(ws, int) else json.dumps(ws)


def runs_claude(pid):
    """True when Claude Code runs somewhere under this kitty process."""
    todo = [pid]
    while todo:
        p = todo.pop()
        try:
            with open(f"/proc/{p}/comm") as f:
                if f.read().strip() == "claude":
                    return True
            for task in os.listdir(f"/proc/{p}/task"):
                with open(f"/proc/{p}/task/{task}/children") as f:
                    todo += [int(c) for c in f.read().split()]
        except OSError:
            pass
    return False


def set_fullscreen(addr, internal, client):
    dispatch(f"hl.dsp.window.fullscreen_state({{ internal = {internal}, client = {client}, {win(addr)} }})")


def ws_of(c):
    """A window's workspace: its number, or its name for special workspaces (no id)."""
    w = c["workspace"]
    return w["id"] if w.get("type") != "special" and w.get("id", -1) > 0 else w["name"]


def summon(term, here):
    if term["workspace"]["name"] != here["name"]:
        target = here["id"] if here.get("id", -1) > 0 else here["name"]
        dispatch(f"hl.dsp.window.move({{ workspace = {lua_ws(target)}, follow = false, {win(term['address'])} }})")
    set_fullscreen(term["address"], 1, 0)  # 1 = maximized: covers the other windows
    dispatch(f"hl.dsp.focus({{ {win(term['address'])} }})")


def main():
    clients = {c["address"]: c for c in (hypr("clients") or [])}
    here = hypr("activeworkspace") or {"id": 1, "name": "1"}
    active = hypr("activewindow") or {}

    try:
        with open(STATE) as f:
            state = json.load(f)
    except (OSError, ValueError):
        state = None

    if state and state["addr"] in clients:
        term = clients[state["addr"]]
        if term["workspace"]["name"] != here["name"]:
            summon(term, here)  # you moved on: bring it here again
            return
        # put it back
        set_fullscreen(term["address"], state["fs"], state["fsc"])
        if state["ws"] != ws_of(term):
            dispatch(f"hl.dsp.window.move({{ workspace = {lua_ws(state['ws'])}, follow = false, {win(term['address'])} }})")
        prev = clients.get(state.get("prev") or "")
        if prev and prev["address"] != term["address"]:
            dispatch(f"hl.dsp.focus({{ {win(prev['address'])} }})")
            if prev["fullscreen"] != state["prev_fs"]:
                set_fullscreen(prev["address"], state["prev_fs"], state["prev_fsc"])
        os.remove(STATE)
        return

    # pick a terminal: most recently used kitty that isn't running Claude Code
    terms = sorted(
        (c for c in clients.values() if c["class"] == "kitty" and c.get("mapped", True) and not runs_claude(c["pid"])),
        key=lambda c: c["focusHistoryID"],
    )
    if terms:
        term = terms[0]
        state = {"addr": term["address"], "ws": ws_of(term), "fs": term["fullscreen"], "fsc": term["fullscreenClient"]}
    else:
        before = set(clients)
        dispatch('hl.dsp.exec_cmd("kitty")')
        term = None
        for _ in range(60):  # wait up to 3 s for the window
            time.sleep(0.05)
            new = [c for c in (hypr("clients") or []) if c["address"] not in before and c["class"] == "kitty"]
            if new:
                term = new[0]
                break
        if not term:
            return
        state = {"addr": term["address"], "ws": STASH, "fs": 0, "fsc": 0}

    prev = clients.get(active.get("address") or "")
    state.update(prev=prev and prev["address"], prev_fs=prev["fullscreen"] if prev else 0,
                 prev_fsc=prev["fullscreenClient"] if prev else 0)
    summon(term, here)
    with open(STATE, "w") as f:
        json.dump(state, f)


if __name__ == "__main__":
    main()
