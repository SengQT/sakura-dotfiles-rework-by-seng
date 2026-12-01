#!/usr/bin/env python3
"""Spotify-style synced lyrics, drawn inside a glass kitty panel (see music.sh).

* All text centred. Current line: bright and bold, about a third of the way down.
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
C_TITLE, C_ARTIST = rgb('#f4a7b9'), rgb('#9aa7b6')

def fg(c): return f'\x1b[38;2;{c[0]};{c[1]};{c[2]}m'
def mix(a, b, t): return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))
def centre(text, cols): return ' ' * max(0, (cols - len(text)) // 2) + text

# ------------------------------------------------------------------ lyrics
def parse_lrc(lrc):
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

def clean_title(t):
    """Strip YouTube-style noise: '| ...', #tags, (Official Video), [Lyrics], feat. ..."""
    t = t.split('|')[0]
    t = re.sub(r'#\S+', '', t)
    t = re.sub(r'[\(\[][^\)\]]*[\)\]]', '', t)
    t = re.sub(r'\b(official|lyrics?|audio|video|mv|hd|4k|cover)\b.*$', '', t, flags=re.I)
    t = re.sub(r'\s+(ft\.?|feat\.?|featuring)\s.*$', '', t, flags=re.I)
    return re.sub(r'\s+', ' ', t).strip(' -–—')

def candidates(artist, title):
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
    path = os.path.join(CACHE, hashlib.sha1(f'{artist}\n{title}\n{length_s}'.encode()).hexdigest() + '.lrc')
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
     'key': None, 'lines': None, 'loading': False}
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
                    S.update(key=key, artist=artist, title=title, lines=None, loading=True)
                    length_s = int(length) // 1_000_000 if length.isdigit() else 0
                    threading.Thread(target=load, args=(key, artist, title, length_s), daemon=True).start()
                S['pos_ms'] = int(pos) // 1000 if pos.isdigit() else 0
                S['pos_at'] = time.monotonic()
                S['playing'] = True
            else:
                S['playing'] = False
        time.sleep(0.2)

# ------------------------------------------------------------------ drawing
def blocks_for(lines, width):
    """Wrap each lyric line; returns list of (first_row, [rows]) with 1 blank row between lines."""
    out, row = [], 0
    for _, text in lines:
        wrapped = textwrap.wrap(text, width) or ['']
        out.append((row, wrapped))
        row += len(wrapped) + 1
    return out

def main():
    sys.stdout.write('\x1b[?25l\x1b[?7l\x1b[2J')   # hide cursor, no auto-wrap, clear
    threading.Thread(target=poll, daemon=True).start()
    disp = 0.0            # displayed scroll offset (rows), eases toward target
    cur_idx, changed_at = -2, 0.0
    last_frame = None
    while True:
        cols, rows = shutil.get_terminal_size((60, 16))
        with lock:
            title, artist, lines, loading = S['title'], S['artist'], S['lines'], S['loading']
            pos = S['pos_ms'] + (int((time.monotonic() - S['pos_at']) * 1000) if S['playing'] else 0)
        screen = [''] * rows
        head = f'{fg(C_TITLE)}\x1b[1m' + centre(f'♪ {title[:cols - 3]}', cols) + '\x1b[22m'
        screen[0] = head
        if artist:
            screen[1] = fg(C_ARTIST) + centre(artist[:cols], cols)
        top = 3                                  # first row of the lyrics area
        area = rows - top
        if lines:
            idx = -1
            for i, (ms, _) in enumerate(lines):
                if ms <= pos + LEAD_MS: idx = i
                else: break
            if idx != cur_idx:
                cur_idx, changed_at = idx, time.monotonic()
            blocks = blocks_for(lines, cols)
            anchor = max(1, area // 3)           # current line sits a third of the way down
            target = (blocks[idx][0] if idx >= 0 else 0) - anchor
            disp += (target - disp) * 0.30       # ease: the push-up effect
            if abs(target - disp) < 0.05: disp = target
            off = round(disp)
            fade = min(1.0, (time.monotonic() - changed_at) / 0.25)
            for i, (r0, wrapped) in enumerate(blocks):
                if i == idx:
                    col, bold = mix(C_NEXT, C_CUR, fade), True
                elif i < idx:
                    col, bold = C_PAST, False
                else:
                    col, bold = C_NEXT, False
                for j, text in enumerate(wrapped):
                    y = top + r0 + j - off
                    if top <= y < rows:
                        screen[y] = fg(col) + ('\x1b[1m' if bold else '') + centre(text, cols) + '\x1b[22m'
        else:
            msg = 'Loading lyrics…' if (loading or lines is None) else 'No synced lyrics for this song'
            screen[top + max(0, area // 3)] = fg(C_ARTIST) + centre(msg, cols)
        frame = '\x1b[H' + '\r\n'.join('\x1b[2K' + s + '\x1b[0m' for s in screen)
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
