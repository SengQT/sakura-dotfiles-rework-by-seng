#!/usr/bin/env python3
"""Spotify-style synced lyrics, drawn inside a glass kitty panel (see sakura-music).

* All text centred. Current line: bright and bold, about a third of the way down.
* Fades: lines get fainter with distance from the current one, melt away at the
  top/bottom edges, and the old line fades out as the new one fades in.
* Title/artist too long for the panel scroll sideways (pause, scroll, pause).
* Past lines: dim, above.  Upcoming lines: soft, below.
* When the line changes the text eases upward ("push up") and the new line
  fades in.
* Lyrics: lrclib.net (free, no account). Only artist, title and length are
  sent. Cached in ~/.cache/sakura-lyrics/.
"""
import hashlib, json, os, re, shutil, signal, subprocess, sys, textwrap, threading, time
import urllib.error, urllib.parse, urllib.request

CACHE = os.path.expanduser('~/.cache/sakura-lyrics')
UA = 'sakura-lyrics/1.0'
LEAD_MS = 250
FPS = 30

def rgb(h): return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))
C_CUR, C_PAST, C_NEXT = rgb('#ffffff'), rgb('#7d8ea1'), rgb('#b7c2cf')
C_TITLE, C_ARTIST = rgb(os.environ.get('SAKURA_ACCENT') or '#f4a7b9'), rgb('#9aa7b6')   # title: the theme's accent
C_GLASS = rgb('#7b8391')          # what text fades into (the panel's glass tint)
EDGE_ROWS = 3                     # rows over which lines fade out at the top/bottom

def fg(c): return f'\x1b[38;2;{c[0]};{c[1]};{c[2]}m'
def mix(a, b, t): return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))
def centre(text: str, cols: int) -> str: return ' ' * max(0, (cols - len(text)) // 2) + text

MARQUEE_PAUSE = 2.0      # seconds to rest at the start and at the end
MARQUEE_SPEED = 8.0      # characters per second
def marquee(text: str, cols: int, elapsed: float) -> str:
    """Text that fits is returned as-is; longer text rests, scrolls to its end, rests, repeats.
    `elapsed` = seconds since the text was first shown."""
    over = len(text) - cols
    if over <= 0:
        return text
    scroll = over / MARQUEE_SPEED
    t = elapsed % (MARQUEE_PAUSE * 2 + scroll)
    off = 0 if t < MARQUEE_PAUSE else min(over, int((t - MARQUEE_PAUSE) * MARQUEE_SPEED))
    return text[off:off + cols]

# ------------------------------------------------------------------ lyrics
def parse_lrc(lrc: str) -> list:
    out = []
    for raw in lrc.splitlines():
        stamps = re.findall(r'\[(\d+):(\d+(?:\.\d+)?)\]', raw)
        text = re.sub(r'\[[^\]]*\]', '', raw).strip()
        for m, s in stamps:
            out.append((int((int(m) * 60 + float(s)) * 1000), text or '♪'))
    return sorted(out)

def http_json(url):
    req = urllib.request.Request(url, headers={'User-Agent': UA})
    with urllib.request.urlopen(req, timeout=6) as r:
        return json.load(r)

def clean_title(t: str) -> str:
    """Strip YouTube-style noise: '| ...', #tags, (Official Video), [Lyrics], feat. ..."""
    t = t.split('|')[0]
    t = re.sub(r'#\S+', '', t)
    t = re.sub(r'[\(\[][^\)\]]*[\)\]]', '', t)
    t = re.sub(r'\b(official|lyrics?|audio|video|mv|hd|4k|cover)\b.*$', '', t, flags=re.I)
    t = re.sub(r'\s+(ft\.?|feat\.?|featuring)\s.*$', '', t, flags=re.I)
    return re.sub(r'\s+', ' ', t).strip(' -–—')

def candidates(artist: str, title: str) -> tuple:
    """(artist, title) pairs to try, most likely first."""
    out = [(artist, title)]
    ct = clean_title(title)
    if ct and ct != title:
        out.append((artist, ct))
    for sep in (' - ', ' – ', ' — '):
        if sep in ct:
            a, b = [x.strip() for x in ct.split(sep, 1)]
            out += [(a, b), (b, a)]
            break
    seen, uniq = set(), []
    for c in out:
        if c[1] and c not in seen:
            seen.add(c); uniq.append(c)
    return uniq, ct or title

def fetch_lyrics(artist, title, length_s):
    """Returns list of (ms, text); [] = no synced lyrics; None = network error."""
    os.makedirs(CACHE, exist_ok=True)
    path = os.path.join(CACHE, cache_key(artist, title, length_s) + '.lrc')
    if os.path.exists(path):
        return parse_lrc(open(path, encoding='utf-8').read())
    lrc, net_ok = '', False
    pairs, query = candidates(artist, title)
    for a, t in pairs:                       # 1) exact lookups
        q = {'artist_name': a, 'track_name': t}
        if length_s:
            q['duration'] = str(length_s)
        try:
            lrc = http_json('https://lrclib.net/api/get?' + urllib.parse.urlencode(q)).get('syncedLyrics') or ''
            net_ok = True
        except urllib.error.HTTPError:
            net_ok = True                    # 404 = not found, network is fine
        except Exception:
            pass
        if lrc:
            break
    if not lrc:                              # 2) fuzzy search, prefer matching length
        try:
            res = http_json('https://lrclib.net/api/search?' + urllib.parse.urlencode({'q': query}))
            net_ok = True
            synced = [r for r in res if r.get('syncedLyrics')]
            if length_s:
                synced.sort(key=lambda r: abs((r.get('duration') or 0) - length_s))
            if synced and (not length_s or abs((synced[0].get('duration') or 0) - length_s) <= 15):
                lrc = synced[0]['syncedLyrics']
        except Exception:
            pass
    if not net_ok:
        return None                          # offline: don't cache, retry next time
    with open(path, 'w', encoding='utf-8') as f:
        f.write(lrc)
    return parse_lrc(lrc)

# ------------------------------------------------------------------ state
lock = threading.Lock()
S = {'artist': '', 'title': '', 'pos_ms': 0, 'pos_at': time.monotonic(), 'playing': False,
     'key': None, 'lines': None, 'loading': False, 'offset': 0, 'offset_path': None, 'note': None}
NUDGE = os.path.join(os.environ.get('XDG_RUNTIME_DIR') or CACHE, 'sakura-lyrics.nudge')
NOTE_SECS = 2.5          # how long a sync message replaces the artist line

def cache_key(artist, title, length_s):
    return hashlib.sha1(f'{artist}\n{title}\n{length_s}'.encode()).hexdigest()

def read_offset(path):
    try: return int(open(path).read().strip())
    except (OSError, ValueError): return 0

def apply_nudges(offset, text):
    """`sakura-music nudge` lines: +500 / -500 add (lyrics sooner/later), 0 resets. Kept within ±60 s."""
    for l in text.split():
        try: d = int(l)
        except ValueError: continue
        offset = 0 if d == 0 else max(-60_000, min(60_000, offset + d))
    return offset

def take_nudges():
    """Apply pending nudges to the current song and save its offset (same file as sakura-lyrics)."""
    taken = NUDGE + '.taken'
    try: os.rename(NUDGE, taken)
    except OSError: return
    text = open(taken).read(); os.remove(taken)
    with lock:
        if S['key'] is None: return
        S['offset'] = off = apply_nudges(S['offset'], text)
        if S['offset_path']:
            if off: open(S['offset_path'], 'w').write(str(off))
            elif os.path.exists(S['offset_path']): os.remove(S['offset_path'])
        how = 'reset' if off == 0 else f"{abs(off) / 1000:.1f}s {'sooner' if off > 0 else 'later'}"
        S['note'] = (f'lyrics sync: {how}', time.monotonic())
FMT = '{{status}}\t{{artist}}\t{{title}}\t{{mpris:length}}\t{{position}}'

def load(key, artist, title, length_s):
    lines = fetch_lyrics(artist, title, length_s)
    with lock:
        if S['key'] == key:
            S['lines'] = lines if lines is not None else []
            S['loading'] = False

def poll():
    while True:
        try:
            out = subprocess.run(['playerctl', '-a', 'metadata', '--format', FMT],
                                 capture_output=True, text=True, timeout=2).stdout
        except Exception:
            out = ''
        rows = [r.split('\t') for r in out.splitlines() if r.count('\t') == 4]
        row = next((r for r in rows if r[0] == 'Playing'), None)
        with lock:
            if row:
                _, artist, title, length, pos = row
                key = (artist, title)
                if key != S['key']:
                    length_s = int(length) // 1_000_000 if length.isdigit() else 0
                    offset_path = os.path.join(CACHE, cache_key(artist, title, length_s) + '.offset')
                    S.update(key=key, artist=artist, title=title, lines=None, loading=True,
                             offset=read_offset(offset_path), offset_path=offset_path)
                    threading.Thread(target=load, args=(key, artist, title, length_s), daemon=True).start()
                S['pos_ms'] = int(pos) // 1000 if pos.isdigit() else 0
                S['pos_at'] = time.monotonic()
                S['playing'] = True
            else:
                S['playing'] = False
        time.sleep(0.2)

# ------------------------------------------------------------------ drawing
def blocks_for(lines: list, width: int) -> list:
    """Wrap each lyric line; returns list of (first_row, [rows]) with 1 blank row between lines."""
    out, row = [], 0
    for _, text in lines:
        wrapped = textwrap.wrap(text, width) or ['']
        out.append((row, wrapped))
        row += len(wrapped) + 1
    return out

def current_index(lines: list, pos: int) -> int:
    """Index of the line being sung at `pos` ms (-1 before the first line)."""
    idx = -1
    for i, (ms, _) in enumerate(lines):
        if ms <= pos + LEAD_MS: idx = i
        else: break
    return idx

def scroll_target(lines: list, idx: int, cols: int, rows: int) -> int:
    """Scroll offset (rows) that puts line `idx` a third of the way down the lyrics area."""
    blocks = blocks_for(lines, cols)
    anchor = max(1, (rows - 3) // 3)
    return (blocks[idx][0] if idx >= 0 else 0) - anchor

def ease(disp: float, target: int) -> float:
    """One animation step of the push-up scroll."""
    disp += (target - disp) * 0.30
    if abs(target - disp) < 0.05: disp = target
    return disp

def render(cols: int, rows: int, title: str, artist: str, lines: list | None, loading: bool,
           idx: int, prev_idx: int, disp: float, fade_elapsed: float, marquee_elapsed: float) -> str:
    """One whole frame (ANSI text) for the given state. Pure: no clock, no I/O."""
    screen = [''] * rows
    head = f'{fg(C_TITLE)}\x1b[1m' + centre(marquee(f'♪ {title}', cols, marquee_elapsed), cols) + '\x1b[22m'
    screen[0] = head
    if artist:
        screen[1] = fg(C_ARTIST) + centre(marquee(artist, cols, marquee_elapsed), cols)
    top = 3                                  # first row of the lyrics area
    area = rows - top
    if lines:
        blocks = blocks_for(lines, cols)
        off = round(disp)
        fade = min(1.0, fade_elapsed / 0.35)
        fade = fade * fade * (3 - 2 * fade)          # smoothstep
        for i, (r0, wrapped) in enumerate(blocks):
            d = i - idx
            # 1) base colour + transition: new line fades in, previous line fades out
            if i == idx:
                col, bold = mix(C_NEXT, C_CUR, fade), True
            elif i == prev_idx and fade < 1:
                col, bold = mix(C_CUR, C_PAST, fade), False
            elif i < idx:
                col, bold = C_PAST, False
            else:
                col, bold = C_NEXT, False
            # 2) distance fade: further from the current line = fainter
            if d != 0:
                strength = (0.85 if d > 0 else 0.80) - 0.17 * (abs(d) - 1)
                col = mix(C_GLASS, col, max(0.18, strength))
            for j, text in enumerate(wrapped):
                y = top + r0 + j - off
                if top <= y < rows:
                    # 3) edge fade: melt away near the top and bottom of the area
                    edge = min((y - top + 1) / EDGE_ROWS, (rows - y) / EDGE_ROWS, 1.0)
                    c = mix(C_GLASS, col, max(0.0, edge))
                    screen[y] = fg(c) + ('\x1b[1m' if bold else '') + centre(text, cols) + '\x1b[22m'
    else:
        msg = 'Loading lyrics…' if (loading or lines is None) else 'No synced lyrics for this song'
        screen[top + max(0, area // 3)] = fg(C_ARTIST) + centre(msg, cols)
    return '\x1b[H' + '\r\n'.join('\x1b[2K' + s + '\x1b[0m' for s in screen)

def main():
    sys.stdout.write('\x1b[?25l\x1b[?7l\x1b[2J')   # hide cursor, no auto-wrap, clear
    threading.Thread(target=poll, daemon=True).start()
    disp = 0.0            # displayed scroll offset (rows), eases toward target
    cur_idx, prev_idx, changed_at = -2, -2, 0.0
    track_shown, track_since = None, time.monotonic()
    last_frame = None
    while True:
        cols, rows = shutil.get_terminal_size((60, 16))
        take_nudges()
        with lock:
            title, artist, lines, loading = S['title'], S['artist'], S['lines'], S['loading']
            pos = S['pos_ms'] + (int((time.monotonic() - S['pos_at']) * 1000) if S['playing'] else 0) + S['offset']
            note = S['note'] and time.monotonic() - S['note'][1] < NOTE_SECS and S['note'][0]
        if (title, artist) != track_shown:
            track_shown, track_since = (title, artist), time.monotonic()
        if lines:
            idx = current_index(lines, pos)
            if idx != cur_idx:
                prev_idx, cur_idx, changed_at = cur_idx, idx, time.monotonic()
            disp = ease(disp, scroll_target(lines, idx, cols, rows))
        now = time.monotonic()
        frame = render(cols, rows, title, note or artist, lines, loading,
                       cur_idx, prev_idx, disp, now - changed_at, now - track_since)
        if frame != last_frame:
            sys.stdout.write(frame); sys.stdout.flush(); last_frame = frame
        time.sleep(1 / FPS)

if __name__ == '__main__':
    signal.signal(signal.SIGHUP, lambda *a: sys.exit(0))
    try:
        main()
    except (KeyboardInterrupt, BrokenPipeError):
        pass
    finally:
        sys.stdout.write('\x1b[?25h\x1b[?7h\x1b[0m')
