#!/usr/bin/env python3
"""Desktop-clock music pill for waybar (custom/music): synced lyrics + cava bars.

* Visible only while a media player reports "Playing" (playerctl); hidden otherwise.
* Lyrics: synced LRC from lrclib.net (free, no account). Only artist, title and
  length are sent. Results are cached in ~/.cache/sakura-lyrics/.
  No synced lyrics -> shows "♪ Artist — Title".
* Bars: cava (raw ASCII output, settings in ~/.config/waybar/cava.conf). Without
  cava installed, the pill shows lyrics only.
Prints one JSON object per update for waybar ("return-type": "json").
"""
import hashlib, html, json, os, re, shutil, subprocess, sys, threading, time
import urllib.parse, urllib.request

CAVA_CONF = os.path.expanduser('~/.config/waybar/cava.conf')
CACHE = os.path.expanduser('~/.cache/sakura-lyrics')
BARS = '▁▂▃▄▅▆▇█'
MAX_LINE = 64
LEAD_MS = 250          # show a line slightly early so it doesn't feel late
UA = 'sakura-lyrics/1.0'

lock = threading.Lock()
state = {'playing': False, 'line': '', 'bars': BARS[0] * 32}
lyrics = {'key': None, 'lines': []}   # lines: [(ms, text)]


# ---------------------------------------------------------------- lyrics
def parse_lrc(lrc):
    out = []
    for raw in lrc.splitlines():
        stamps = re.findall(r'\[(\d+):(\d+(?:\.\d+)?)\]', raw)
        text = re.sub(r'\[[^\]]*\]', '', raw).strip()
        for m, s in stamps:
            out.append((int((int(m) * 60 + float(s)) * 1000), text))
    return sorted(out)

def http_json(url):
    req = urllib.request.Request(url, headers={'User-Agent': UA})
    with urllib.request.urlopen(req, timeout=6) as r:
        return json.load(r)

def fetch_lyrics(artist, title, length_s):
    os.makedirs(CACHE, exist_ok=True)
    key = hashlib.sha1(f'{artist}\n{title}\n{length_s}'.encode()).hexdigest()
    path = os.path.join(CACHE, key + '.lrc')
    if os.path.exists(path):
        return parse_lrc(open(path, encoding='utf-8').read())
    lrc = ''
    q = {'artist_name': artist, 'track_name': title}
    if length_s:
        q['duration'] = str(length_s)
    try:
        lrc = http_json('https://lrclib.net/api/get?' + urllib.parse.urlencode(q)).get('syncedLyrics') or ''
    except Exception:
        pass
    if not lrc:
        try:
            res = http_json('https://lrclib.net/api/search?' + urllib.parse.urlencode(
                {'q': f'{artist} {title}'.strip()}))
            for item in res:
                if item.get('syncedLyrics'):
                    lrc = item['syncedLyrics']; break
        except Exception:
            return []          # network problem: don't cache, try again next time
    with open(path, 'w', encoding='utf-8') as f:
        f.write(lrc)           # cache even "no lyrics" (empty file)
    return parse_lrc(lrc)

def load_lyrics_async(key, artist, title, length_s):
    lines = fetch_lyrics(artist, title, length_s)
    with lock:
        if lyrics['key'] == key:
            lyrics['lines'] = lines


# ---------------------------------------------------------------- player
FMT = '{{status}}\t{{artist}}\t{{title}}\t{{mpris:length}}\t{{position}}'

def poll_player():
    while True:
        try:
            out = subprocess.run(['playerctl', 'metadata', '--format', FMT],
                                 capture_output=True, text=True, timeout=2).stdout.strip()
        except Exception:
            out = ''
        parts = out.split('\t')
        if len(parts) == 5 and parts[0] == 'Playing':
            status, artist, title, length, pos = parts
            length_s = int(length) // 1_000_000 if length.isdigit() else 0
            pos_ms = int(pos) // 1000 if pos.isdigit() else 0
            key = (artist, title)
            with lock:
                if lyrics['key'] != key:
                    lyrics['key'] = key; lyrics['lines'] = []
                    if title:
                        threading.Thread(target=load_lyrics_async,
                                         args=(key, artist, title, length_s), daemon=True).start()
                lines = lyrics['lines']
            line = ''
            if lines:
                for ms, text in lines:
                    if ms <= pos_ms + LEAD_MS:
                        line = text
                    else:
                        break
                line = line or '♪'
            else:
                line = f'♪  {artist} — {title}' if artist else f'♪  {title}'
            if len(line) > MAX_LINE:
                line = line[:MAX_LINE - 1] + '…'
            with lock:
                state['playing'] = True; state['line'] = line
        else:
            with lock:
                state['playing'] = False
        emit()
        time.sleep(0.25)


# ---------------------------------------------------------------- output
last = None
out_lock = threading.Lock()

def emit():
    global last
    with lock:
        playing, line, bars = state['playing'], state['line'], state['bars']
    if not playing:
        obj = {'text': '', 'class': 'idle'}
    else:
        text = f'<span foreground="#e6e9ee">{html.escape(line)}</span>'
        if shutil.which('cava'):
            text += ('   <span font_family="JetBrainsMono Nerd Font Mono" foreground="#f4a7b9">'
                     f'{bars}</span>')
        obj = {'text': text, 'class': 'playing'}
    s = json.dumps(obj, ensure_ascii=False)
    with out_lock:
        if s != last:
            last = s
            sys.stdout.write(s + '\n'); sys.stdout.flush()

def run_cava():
    if not shutil.which('cava'):
        return
    proc = subprocess.Popen(['cava', '-p', CAVA_CONF], stdout=subprocess.PIPE,
                            stderr=subprocess.DEVNULL, text=True, bufsize=1)
    for raw in proc.stdout:
        levels = [int(v) for v in raw.strip().strip(';').split(';') if v.isdigit()]
        if not levels:
            continue
        with lock:
            state['bars'] = ''.join(BARS[min(v, 7)] for v in levels)
            playing = state['playing']
        if playing:
            emit()

if __name__ == '__main__':
    threading.Thread(target=run_cava, daemon=True).start()
    try:
        poll_player()
    except (BrokenPipeError, KeyboardInterrupt):
        pass
