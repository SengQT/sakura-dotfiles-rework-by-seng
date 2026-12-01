#!/usr/bin/env python3
"""Generate the Pixel Sakura rEFInd theme images (minimal style).

    python3 -I refind/tools/make-theme.py            # writes into refind/sakura/

background.png    soft blurred gradient in the sakura palette (1920x1080, RGB)
selection_big.png   144x144 soft frosted glow behind the selected icon
selection_small.png 64x64, same idea
"""
import math, os, random, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import pngkit

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sakura')
PINK = (0xf4, 0xa7, 0xb9)

def background(W=1920, H=1080):
    base = (0xee, 0xef, 0xf1)
    #        cx    cy   radius colour               strength
    blobs = [(0.88, 0.08, 0.55, (0xf4, 0xb8, 0xc8), 0.80),  # sakura haze, top right
             (0.18, 0.18, 0.38, (0xf6, 0xc9, 0xb8), 0.45),  # coral sun glow, top left
             (0.05, 0.95, 0.60, (0x8f, 0x93, 0xb5), 0.85),  # branch lavender, bottom left
             (0.97, 0.97, 0.50, (0x7f, 0x92, 0xa6), 0.75),  # steel slate, bottom right
             (0.55, 0.38, 0.42, (0xfb, 0xfb, 0xf8), 0.75)]  # bright mist, centre
    # compute on a small grid, then bilinear-upscale (fast and perfectly smooth)
    gw, gh = 241, 136
    grid = []
    for gy in range(gh):
        v = gy / (gh - 1)
        row = []
        for gx in range(gw):
            u = gx / (gw - 1)
            c = list(base)
            for cx, cy, rad, col, st in blobs:
                t = st * math.exp(-((u - cx) ** 2 + ((v - cy) * 0.5625) ** 2) / (rad * rad * 0.5))
                for i in range(3):
                    c[i] += (col[i] - c[i]) * t
            row.append(c)
        grid.append(row)
    random.seed(7)
    px = bytearray(W * H * 4)
    for y in range(H):
        fy = y / (H - 1) * (gh - 1); y0 = min(int(fy), gh - 2); ty = fy - y0
        r0, r1 = grid[y0], grid[y0 + 1]
        for x in range(W):
            fx = x / (W - 1) * (gw - 1); x0 = min(int(fx), gw - 2); tx = fx - x0
            a, b, c, d = r0[x0], r0[x0 + 1], r1[x0], r1[x0 + 1]
            k = (y * W + x) * 4
            n = random.random() - 0.5            # dither: no colour banding
            for i in range(3):
                top = a[i] + (b[i] - a[i]) * tx
                bot = c[i] + (d[i] - c[i]) * tx
                px[k + i] = max(0, min(255, int(top + (bot - top) * ty + n)))
            px[k + 3] = 255
    pngkit.write(os.path.join(OUT, 'background.png'), W, H, px, rgb=True)

def selection(size, inner=0.30, outer=0.50, peak=0.78):
    """Soft frosted glow: white centre fading to a faint sakura rim, no hard edges."""
    px = bytearray(size * size * 4)
    c = (size - 1) / 2
    for y in range(size):
        for x in range(size):
            d = math.hypot(x - c, y - c) / size          # 0 at centre, 0.5 at edge midpoints
            if d >= outer:
                continue
            if d <= inner:
                t = 1.0
            else:                                       # smoothstep fade inner -> outer
                u = (d - inner) / (outer - inner); t = 1 - u * u * (3 - 2 * u)
            mix = min(1.0, d / outer) ** 2              # tint toward sakura near the rim
            col = [int(255 + (PINK[i] - 255) * mix * 0.6) for i in range(3)]
            k = (y * size + x) * 4
            px[k:k + 3] = bytes(col); px[k + 3] = int(255 * peak * t)
    return px

if __name__ == '__main__':
    os.makedirs(OUT, exist_ok=True)
    background()
    pngkit.write(os.path.join(OUT, 'selection_big.png'), 144, 144, selection(144))
    pngkit.write(os.path.join(OUT, 'selection_small.png'), 64, 64, selection(64))
    print('theme images written to', os.path.normpath(OUT))
