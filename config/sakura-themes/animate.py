#!/usr/bin/env python3
"""Turn a still wallpaper into a seamless looping GIF with a weather/light effect.

    animate.py <effect> <still.jpg> <out.gif>      effects: rain snow stars motes embers petals leaves
    animate.py --selftest

Needs python-pillow, python-numpy and ffmpeg. sakura-theme runs this the first time a theme
with EFFECT= is picked; without them the theme just uses the still picture.
Every particle moves in whole cycles of the loop (or fades out and back in), so frame N
flows into frame 0 with no jump. ffmpeg's Bayer (ordered) dither keeps the still parts
of the picture identical in every frame, so they don't shimmer.
"""
import math
import os
import random
import shutil
import subprocess
import sys
import tempfile

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

W, H = 1920, 1080


def wrap_pos(p0, v, t, span):
    return (p0 + v * t) % span


def rain(rng, T):
    drops = []
    for _ in range(650):
        k = rng.choice((2, 3))                       # screen heights per loop: whole numbers keep it seamless
        drops.append((rng.uniform(0, W), rng.uniform(0, H), k * (H + 80) / T, rng.uniform(25, 60),
                      rng.randint(80, 150), rng.choice((1, 2, 2))))

    def frame(t, d, glow):
        for x0, y0, v, ln, a, w in drops:
            y = wrap_pos(y0, v, t, H + 80) - 40
            x = (x0 - 0.18 * (y - y0)) % W                 # slight slant
            d.line([(x, y), (x - 0.18 * ln, y - ln)], fill=(200, 225, 255, a), width=w)
    return frame


def snow(rng, T):
    flakes = []
    for _ in range(420):
        k = rng.choice((1, 1, 2))
        flakes.append((rng.uniform(0, W), rng.uniform(0, H), k * (H + 20) / T, rng.uniform(1.0, 3.4),
                       rng.randint(150, 235), rng.uniform(8, 30), rng.choice((1, 2)), rng.uniform(0, 2 * math.pi)))

    def frame(t, d, glow):
        for x0, y0, v, r, a, amp, m, ph in flakes:
            y = wrap_pos(y0, v, t, H + 20) - 10
            x = (x0 + amp * math.sin(2 * math.pi * m * t / T + ph)) % W
            d.ellipse([x - r, y - r, x + r, y + r], fill=(255, 255, 255, a))
    return frame


def stars(rng, T):
    twinkle = [(rng.uniform(0, W), rng.uniform(0, H * 0.7), rng.uniform(0.6, 1.6), rng.choice((1, 2, 3)),
                rng.uniform(0, 2 * math.pi)) for _ in range(260)]
    meteors = []
    for i in range(3):
        start = i * T // 3 + rng.randint(0, T // 6)
        x, y = rng.uniform(W * 0.2, W * 1.0), rng.uniform(-50, H * 0.3)
        ang = math.radians(rng.uniform(140, 160))
        meteors.append((start, x, y, math.cos(ang), math.sin(ang), rng.uniform(55, 80)))

    def frame(t, d, glow):
        for x, y, r, m, ph in twinkle:
            a = int(255 * max(0.0, math.sin(2 * math.pi * m * t / T + ph)) ** 2)
            if a > 8:
                d.ellipse([x - r, y - r, x + r, y + r], fill=(255, 250, 255, a))
                glow.ellipse([x - 3 * r, y - 3 * r, x + 3 * r, y + 3 * r], fill=(200, 190, 255, a // 3))
        for start, x, y, dx, dy, speed in meteors:
            age = (t - start) % T
            if age < 9:
                hx, hy = x + dx * speed * age, y + dy * speed * age
                fade = 1 - age / 9
                for s in range(12):                       # tail: fading segments
                    a = int(230 * fade * (1 - s / 12))
                    d.line([(hx - dx * 14 * s, hy - dy * 14 * s), (hx - dx * 14 * (s + 1), hy - dy * 14 * (s + 1))],
                           fill=(255, 255, 255, a), width=2)
                glow.ellipse([hx - 8, hy - 8, hx + 8, hy + 8], fill=(220, 210, 255, int(200 * fade)))
    return frame


def drifters(rng, T, n, color, rise, size, region):
    """each lives for a whole fraction of the loop, fading in and out while drifting."""
    ps = []
    for _ in range(n):
        life = T // rng.choice((1, 2))
        ps.append((rng.uniform(0, W), rng.uniform(*region), rng.randrange(life), life,
                   rng.uniform(*rise), rng.uniform(-0.6, 0.6), rng.uniform(*size), rng.uniform(8, 25), rng.uniform(0, 6.3)))

    def frame(t, d, glow):
        for x0, y0, off, life, vy, vx, r, amp, ph in ps:
            age = (t + off) % life
            f = age / life
            a = math.sin(math.pi * f) ** 1.5
            x = x0 + vx * age + amp * math.sin(2 * math.pi * f + ph)
            y = y0 - vy * age
            d.ellipse([x - r, y - r, x + r, y + r], fill=color + (int(230 * a),))
            glow.ellipse([x - 4 * r, y - 4 * r, x + 4 * r, y + 4 * r], fill=color + (int(110 * a),))
    return frame


def falling(rng, T, n, color, size):
    ps = []
    for _ in range(n):
        life = T // rng.choice((1, 2))
        ps.append((rng.uniform(0, W), rng.uniform(-H * 0.1, H * 0.8), rng.randrange(life), life, rng.uniform(1, 3),
                   rng.uniform(-0.6, 0.6), rng.uniform(*size), rng.uniform(8, 25), rng.uniform(0, 6.3)))

    def frame(t, d, glow):
        for x0, y0, off, life, vy, vx, r, amp, ph in ps:
            age = (t + off) % life
            f = age / life
            x = x0 + vx * age + amp * math.sin(2 * math.pi * f + ph)
            y = y0 + vy * age
            rot = ph + 2 * math.pi * f
            w = r * (0.25 + 0.35 * abs(math.cos(2 * rot)))
            c, s = math.cos(rot), math.sin(rot)
            outline = [(-r, 0), (-0.3 * r, -w), (0.5 * r, -0.8 * w), (r, 0), (0.5 * r, 0.8 * w), (-0.3 * r, w)]
            d.polygon([(x + px * c - py * s, y + px * s + py * c) for px, py in outline],
                      fill=color + (int(230 * math.sin(math.pi * f) ** 0.7),))
    return frame


EFFECTS = {  # name: (frames, centiseconds per frame, builder)
    'rain':   (20, 5, rain),
    'snow':   (100, 10, snow),
    'stars':  (60, 10, stars),
    'motes':  (80, 10, lambda rng, T: drifters(rng, T, 150, (225, 255, 190), (0.4, 1.4), (2.2, 4.0), (H * 0.15, H))),
    'embers': (80, 10, lambda rng, T: drifters(rng, T, 220, (255, 160, 80), (1.0, 3.0), (2.0, 3.6), (H * 0.45, H * 1.1))),
    'petals': (80, 10, lambda rng, T: falling(rng, T, 170, (255, 190, 235), (5, 9))),
    'leaves': (80, 10, lambda rng, T: falling(rng, T, 90, (225, 110, 40), (7, 13))),
}


def render(effect, still, out, seed=7):
    T, delay, build = EFFECTS[effect]
    base = Image.open(still).convert('RGB')
    if base.size != (W, H):                               # cover-crop to 1920x1080
        s = max(W / base.width, H / base.height)
        base = base.resize((math.ceil(base.width * s), math.ceil(base.height * s)), Image.LANCZOS)
        l, t = (base.width - W) // 2, (base.height - H) // 2
        base = base.crop((l, t, l + W, t + H))
    base = np.asarray(base, dtype=np.float32)
    frame = build(random.Random(seed), T)
    tmp = tempfile.mkdtemp(prefix='sakura-anim-')
    try:
        for t in range(T):
            sharp, soft = Image.new('RGBA', (W, H)), Image.new('RGBA', (W, H))
            frame(t, ImageDraw.Draw(sharp), ImageDraw.Draw(soft))
            soft = soft.filter(ImageFilter.GaussianBlur(6))
            img = base
            for layer in (soft, sharp):                   # alpha-blend glow, then the particles
                a = np.asarray(layer, dtype=np.float32)
                al = a[..., 3:4] / 255
                img = img * (1 - al) + a[..., :3] * al
            Image.fromarray(img.clip(0, 255).astype(np.uint8)).save(os.path.join(tmp, f'f{t:03d}.png'), compress_level=1)
        fps = 100 / delay
        subprocess.run(['ffmpeg', '-v', 'error', '-y', '-framerate', str(fps), '-i', os.path.join(tmp, 'f%03d.png'),
                        '-vf', 'split[a][b];[a]palettegen=max_colors=256:stats_mode=full[p];'
                               '[b][p]paletteuse=dither=bayer:bayer_scale=3:diff_mode=rectangle',
                        '-loop', '0', out + '.part.gif'], check=True)
        os.replace(out + '.part.gif', out)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def selftest():
    # every effect draws something and loops: frame T looks like frame 0
    for name, (T, _, build) in EFFECTS.items():
        imgs = []
        for t in (0, T):
            im = Image.new('RGBA', (W, H))
            build(random.Random(1), T)(t, ImageDraw.Draw(im), ImageDraw.Draw(Image.new('RGBA', (W, H))))
            imgs.append(np.asarray(im))
        assert imgs[0][..., 3].any(), f'{name}: nothing drawn'
        assert np.abs(imgs[0].astype(int) - imgs[1]).mean() < 0.5, f'{name}: loop jumps'
    print('selftest ok')


if __name__ == '__main__':
    if sys.argv[1:] == ['--selftest']:
        selftest()
    elif len(sys.argv) == 4 and sys.argv[1] in EFFECTS:
        render(*sys.argv[1:])
    else:
        sys.exit(__doc__)
