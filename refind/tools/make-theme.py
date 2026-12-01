#!/usr/bin/env python3
"""Generate the Pixel Sakura rEFInd theme images (minimal style).

    python3 -I refind/tools/make-theme.py            # writes into refind/sakura/

background.png    soft blurred gradient in the sakura palette (1920x1080, RGB)
selection_big.png   144x144 frosted glass card with a soft drop shadow
selection_small.png 64x64, same card for the tool buttons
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

def _rrect_sd(fx, fy, x0, y0, x1, y1, r):
    """Signed distance from point to a rounded rectangle (negative = inside)."""
    cx = min(max(fx, x0 + r), x1 - r); cy = min(max(fy, y0 + r), y1 - r)
    dx = fx - cx; dy = fy - cy
    inside_core = x0 + r <= fx <= x1 - r or y0 + r <= fy <= y1 - r
    if x0 <= fx <= x1 and y0 <= fy <= y1 and inside_core:
        return -min(fx - x0, x1 - fx, fy - y0, y1 - fy)
    return math.hypot(dx, dy) - r

def selection(size, margin, radius, shadow_blur, shadow_dy):
    """Frosted glass card with a soft drop shadow underneath (gives depth)."""
    SLATE = (0x3d, 0x49, 0x5b)
    x0, y0 = margin, margin - shadow_dy / 2
    x1, y1 = size - margin, size - margin - shadow_dy / 2
    px = bytearray(size * size * 4)
    for y in range(size):
        for x in range(size):
            # 1) shadow: same shape shifted down, blurred edge
            sd = _rrect_sd(x + .5, y + .5, x0 + 2, y0 + shadow_dy, x1 - 2, y1 + shadow_dy, radius)
            sh = 0.0 if sd > shadow_blur else 0.28 * (1 - max(0.0, sd + shadow_blur) / (2 * shadow_blur)) ** 2
            r, g, b, a = SLATE[0], SLATE[1], SLATE[2], sh
            # 2) card: anti-aliased frosted white, with a slightly brighter 1px rim
            cov = 0; rim = 0
            for sy in range(4):
                for sx in range(4):
                    d = _rrect_sd(x + (sx + .5) / 4, y + (sy + .5) / 4, x0, y0, x1, y1, radius)
                    if d <= 0:
                        cov += 1
                        if d > -1.2: rim += 1
            if cov:
                ca = (0.82 * (cov - rim) + 0.97 * rim) / 16      # card alpha
                # top-to-bottom sheen: a touch brighter at the top
                tint = 255
                cr, cg, cb = tint, tint, tint
                # composite card over shadow
                na = ca + a * (1 - ca)
                r = (cr * ca + r * a * (1 - ca)) / na
                g = (cg * ca + g * a * (1 - ca)) / na
                b = (cb * ca + b * a * (1 - ca)) / na
                a = na
            if a > 0:
                k = (y * size + x) * 4
                px[k:k + 3] = bytes((int(r), int(g), int(b))); px[k + 3] = int(255 * min(1.0, a))
    return px

if __name__ == '__main__':
    os.makedirs(OUT, exist_ok=True)
    background()
    pngkit.write(os.path.join(OUT, 'selection_big.png'), 144, 144, selection(144, 10, 28, 9, 5))
    pngkit.write(os.path.join(OUT, 'selection_small.png'), 64, 64, selection(64, 4, 14, 4, 2))
    print('theme images written to', os.path.normpath(OUT))
