"""Generates the Photo Developer block's twelve landscape photos procedurally.

Run from this folder: `python3 generate.py .` writes the previews here and the thumbnails in
`thumbs/`. Needs numpy and Pillow. Scenes are rendered at 1200 by 800 and saved at the block's
preview size, 960 by 640 (`PREVIEW` in `block/data.rs`), at quality 80.

Every scene is layers of sky, glow, clouds, ridges, water, trees, fog and stars, finished with
lens vignetting and sensor grain, so the frames read as photographs rather than flat vectors.
"""

import os
import sys

import numpy as np
from PIL import Image, ImageFilter

W, H = 1200, 800
PREVIEW = (960, 640)
OUT = sys.argv[1]
os.makedirs(OUT, exist_ok=True)
os.makedirs(os.path.join(OUT, "thumbs"), exist_ok=True)

Y, X = np.mgrid[0:H, 0:W].astype(np.float32)
U, V = X / W, Y / H


def c(hexcode):
    h = hexcode.lstrip("#")
    return np.array([int(h[i : i + 2], 16) / 255.0 for i in (0, 2, 4)], np.float32)


def blur(a, r):
    if a.ndim == 2:
        im = Image.fromarray(np.clip(a * 255, 0, 255).astype(np.uint8), "L")
        return np.asarray(im.filter(ImageFilter.GaussianBlur(r)), np.float32) / 255.0
    return np.stack([blur(a[..., i], r) for i in range(3)], -1)


def noise2(rng, sx, sy, octaves=5, gain=0.5):
    """fBm value noise in 0..1, with feature size sx by sy pixels at the first octave."""
    total = np.zeros((H, W), np.float32)
    amp, norm = 1.0, 0.0
    for o in range(octaves):
        gw = max(2, int(W / sx * 2**o) + 2)
        gh = max(2, int(H / sy * 2**o) + 2)
        grid = rng.random((gh, gw)).astype(np.float32)
        im = Image.fromarray((grid * 255).astype(np.uint8), "L").resize((W, H), Image.BICUBIC)
        total += amp * np.asarray(im, np.float32) / 255.0
        norm += amp
        amp *= gain
    return total / norm


def noise1(rng, n, scale, octaves=6, gain=0.5, ridged=False):
    xs = np.arange(n, dtype=np.float32)
    total = np.zeros(n, np.float32)
    amp, norm = 1.0, 0.0
    for o in range(octaves):
        k = max(2, int(n / scale * 2**o) + 3)
        pts = rng.random(k).astype(np.float32)
        t = xs / n * (k - 3) + 1
        i = np.floor(t).astype(int)
        f = t - i
        p0, p1, p2, p3 = pts[i - 1], pts[i], pts[i + 1], pts[np.minimum(i + 2, k - 1)]
        val = p1 + 0.5 * f * (p2 - p0 + f * (2 * p0 - 5 * p1 + 4 * p2 - p3 + f * (3 * (p1 - p2) + p3 - p0)))
        if ridged:
            val = 1 - np.abs(val * 2 - 1)
            val = val**2
        total += amp * val
        norm += amp
        amp *= gain
    return total / norm


def sky(stops):
    img = np.zeros((H, W, 3), np.float32)
    ys = [s[0] for s in stops]
    for ch in range(3):
        img[..., ch] = np.interp(V, ys, [c(s[1])[ch] for s in stops])
    return img


def glow(img, cx, cy, r, color, k, aspect=1.0):
    d2 = ((U - cx) * aspect) ** 2 + ((V - cy) * (H / W) ** -0 * 1.0) ** 2
    g = np.exp(-d2 / (r * r))[..., None] * k
    return img + g * c(color)


def sun(img, cx, cy, r, color):
    d = np.sqrt(((U - cx) * W) ** 2 + ((V - cy) * H) ** 2)
    m = np.clip((r - d) / 2.0, 0, 1)[..., None]
    return img * (1 - m) + c(color) * m


def clouds(img, rng, top, bottom, color, shade, cover, k=1.0, sx=420, sy=90):
    n = noise2(rng, sx, sy, 6)
    m = np.clip((n - (1 - cover)) * 4, 0, 1)
    band = np.clip((V - top) / 0.04, 0, 1) * np.clip((bottom - V) / 0.08, 0, 1)
    m = m * band * k
    light = np.clip((n - (1 - cover)) * 2.5, 0, 1)
    col = c(shade) * (1 - light[..., None]) + c(color) * light[..., None]
    return img * (1 - m[..., None]) + col * m[..., None]


def ridge(img, rng, base, amp, color, haze, hazek, scale=300, ridged=False, light=(0.0, 0.0), tex=0.06,
          lit_color=None, mask_out=None):
    prof = noise1(rng, W, scale, 6 if ridged else 7, 0.45 if ridged else 0.5, ridged)
    prof = (prof - prof.min()) / (np.ptp(prof) + 1e-6)
    top = (base - amp * prof) * H
    k = np.ones(31, np.float32) / 31
    slope = np.convolve(np.gradient(np.convolve(top, k, mode="same")), k, mode="same")
    slope[:16] = slope[16]
    slope[-16:] = slope[-17]
    m = np.clip(Y - top[None, :] + 0.5, 0, 1)
    depth = np.clip((Y - top[None, :]) / (amp * H + 60), 0, 1)
    col = np.broadcast_to(c(color), (H, W, 3)).copy()
    # Slopes facing the light are brighter.
    facets = noise2(rng, 40, 140, 4)
    lit = np.clip(-slope[None, :] * light[0] + (facets - 0.5) * 1.2, -1, 1)[..., None]
    lc = c(lit_color) if lit_color else c(color) * 1.6
    col = col + (lc - c(color)) * np.clip(lit, 0, 1) * np.exp(-depth[..., None] * 2.0) * light[1]
    col = col * (1 - 0.35 * depth[..., None])
    t = noise2(rng, 60, 40, 4)
    col = col * (1 + (t[..., None] - 0.5) * tex * 4)
    col = col * (1 - hazek) + c(haze) * hazek
    if mask_out is not None:
        m = m * mask_out
    img = img * (1 - m[..., None]) + col * m[..., None]
    return img, top


def trees(img, rng, line, count, hmin, hmax, color, haze=None, hazek=0.0, spread=1.0, ground=True):
    mask = np.zeros((H, W), np.float32)
    for _ in range(count):
        x = rng.random() * W
        xi = int(np.clip(x, 0, W - 1))
        y0 = line[xi] + rng.random() * 12 * spread
        h = hmin + rng.random() * (hmax - hmin)
        w = h * (0.22 + rng.random() * 0.08)
        x0, x1 = int(max(0, x - w)), int(min(W, x + w))
        y1, y2 = int(max(0, y0 - h)), int(min(H, y0 + 4))
        if x1 <= x0 or y2 <= y1:
            continue
        yy, xx = Y[y1:y2, x0:x1], X[y1:y2, x0:x1]
        frac = np.clip((yy - (y0 - h)) / h, 0, 1)
        half = w * frac * (0.85 + 0.15 * np.sin(frac * 40 + x))
        m = np.clip(half - np.abs(xx - x) + 0.5, 0, 1)
        mask[y1:y2, x0:x1] = np.maximum(mask[y1:y2, x0:x1], m)
        # The ground under the line.
    below = np.clip(Y - line[None, :] - 6 * spread, 0, 1)
    if ground:
        mask = np.maximum(mask, below)
    col = c(color)
    if haze is not None:
        col = col * (1 - hazek) + c(haze) * hazek
    return img * (1 - mask[..., None]) + col * mask[..., None]


def fog(img, rng, y, thick, color, k):
    n = noise2(rng, 500, 60, 5)
    band = np.exp(-(((V - y) / thick) ** 2)) * (0.55 + 0.9 * n)
    m = np.clip(band * k, 0, 1)[..., None]
    return img * (1 - m) + c(color) * m


def water(img, rng, y, tint, k, ripple=3.0, dark=0.8):
    yi = int(y * H)
    out = img.copy()
    rows = np.arange(yi, H)
    src = np.clip(2 * yi - rows, 0, H - 1)
    n = noise2(rng, 200, 6, 3)
    for j, r in enumerate(rows):
        shift = ((n[r] - 0.5) * ripple * (1 + j / 40)).astype(int)
        xs = np.clip(np.arange(W) + shift, 0, W - 1)
        out[r] = img[src[j], xs] * dark
    w = out[yi:]
    tw = np.linspace(0, 1, H - yi, dtype=np.float32)[:, None, None]
    w = w * (1 - k * (0.4 + 0.6 * tw)) + c(tint) * k * (0.4 + 0.6 * tw)
    out[yi:] = w
    # A thin bright shoreline.
    out[yi : yi + 2] = out[yi : yi + 2] * 0.7
    return out


def stars(img, rng, count, top=0.0, bottom=0.6, mask=None):
    s = np.zeros((H, W), np.float32)
    xs = rng.integers(0, W, count)
    ys = rng.integers(int(top * H), int(bottom * H), count)
    s[ys, xs] = rng.random(count) ** 3 * 1.6
    s = blur(s, 0.6) * 3.0 + s * 0.6
    if mask is not None:
        s = s * mask
    return img + s[..., None] * c("#f1f4ff")


def finish(img, rng, vignette=0.35, grain=0.018, warm=0.0, soft=0.6):
    img = blur(np.clip(img, 0, 1), soft)
    d2 = (U - 0.5) ** 2 + (V - 0.5) ** 2 * 0.8
    img = img * (1 - vignette * d2 * 2.2)[..., None]
    g = rng.normal(0, 1, (H, W)).astype(np.float32)
    g = blur((g * 0.25 + 0.5), 0.5) - 0.5
    img = img + g[..., None] * grain * 4
    img[..., 0] += warm
    img[..., 2] -= warm
    return np.clip(img, 0, 1)


def save(name, img):
    im = Image.fromarray((img * 255 + 0.5).astype(np.uint8), "RGB")
    im.resize(PREVIEW, Image.LANCZOS).save(
        os.path.join(OUT, name + ".jpg"), quality=80, optimize=True, progressive=False
    )
    im.resize((240, 160), Image.LANCZOS).save(
        os.path.join(OUT, "thumbs", name + ".jpg"), quality=86, optimize=True
    )
    a = np.asarray(im, np.float32) / 255.0
    lum = a @ np.array([0.2126, 0.7152, 0.0722], np.float32)
    print(name, "mean", round(float(lum.mean()), 3), "p05", round(float(np.percentile(lum, 5)), 3),
          "p95", round(float(np.percentile(lum, 95)), 3),
          "rgb", [round(float(a[..., i].mean()), 3) for i in range(3)])


def scene_sorapis(rng):
    img = sky([(0, "#2c3f6e"), (0.3, "#8a7fae"), (0.48, "#f2b8a4"), (0.56, "#fbd9b6")])
    img = glow(img, 0.62, 0.52, 0.25, "#ffd2a0", 0.35)
    img = clouds(img, rng, 0.05, 0.35, "#ffc7b8", "#7a6d98", 0.35, 0.8)
    img, t = ridge(img, rng, 0.52, 0.34, "#b98a8c", "#d9a6a6", 0.25, 220, True, (2.0, 0.9), 0.05,
                   lit_color="#ffb48f")
    img, t = ridge(img, rng, 0.6, 0.12, "#3c4a55", "#7d8aa0", 0.25, 160, False, (1.0, 0.3))
    img = trees(img, rng, t + 14, 260, 18, 46, "#162420", "#59708a", 0.12)
    img = water(img, rng, 0.66, "#1f6f73", 0.35, 4.0, 0.82)
    return finish(img, rng, 0.4)


def scene_tre_cime(rng):
    img = sky([(0, "#14233f"), (0.25, "#2f4a78"), (0.45, "#d27c5a"), (0.58, "#ffc889")])
    img = glow(img, 0.25, 0.57, 0.18, "#ffcf7a", 0.7)
    img = sun(img, 0.25, 0.555, 14, "#fff1c9")
    img, t = ridge(img, rng, 0.62, 0.45, "#5a3e3c", "#c07a64", 0.18, 120, True, (-3.0, 1.2), 0.08,
                   lit_color="#ff9a5c")
    img, t = ridge(img, rng, 0.75, 0.12, "#2a2224", "#5b4549", 0.1, 260, False, (1.0, 0.2))
    img, t = ridge(img, rng, 0.88, 0.06, "#141012", "#2b2224", 0.0, 400, False)
    return finish(img, rng, 0.45, 0.02)


def scene_larch_fog(rng):
    img = sky([(0, "#c9c3b3"), (0.5, "#e2d8c0"), (1, "#d8cdb1")])
    img = glow(img, 0.7, 0.2, 0.4, "#fff2cf", 0.35)
    line = np.full(W, 0.42 * H)
    img = trees(img, rng, line, 120, 60, 140, "#a7956f", "#ddd3bb", 0.65, 1.0)
    img = fog(img, rng, 0.42, 0.08, "#e6dcc6", 0.8)
    line = np.full(W, 0.62 * H)
    img = trees(img, rng, line, 90, 120, 240, "#8a6a34", "#d6cbb0", 0.35, 1.5)
    img = fog(img, rng, 0.63, 0.06, "#e1d6be", 0.55)
    line = np.full(W, 0.9 * H)
    img = trees(img, rng, line, 35, 300, 560, "#4d3a1d", "#b9a37d", 0.05, 2.0)
    return finish(img, rng, 0.3, 0.016, 0.0, 0.8)


def scene_seceda(rng):
    img = sky([(0, "#2d6db5"), (0.35, "#6aa6dd"), (0.5, "#bcd8ee")])
    img = clouds(img, rng, 0.03, 0.42, "#ffffff", "#9fb3c8", 0.42, 1.0, 300, 110)
    img, t = ridge(img, rng, 0.5, 0.28, "#8d8f96", "#a9c2da", 0.35, 180, True, (2.0, 0.8), 0.07,
                   lit_color="#e8e3d8")
    img, t = ridge(img, rng, 0.62, 0.2, "#5f8f3c", "#9fbfd4", 0.1, 500, False, (2.5, 0.6), 0.1,
                   lit_color="#a8cf5a")
    img, t = ridge(img, rng, 0.84, 0.16, "#4b7a2a", "#6a8f50", 0.0, 700, False, (2.0, 0.5), 0.12,
                   lit_color="#9fc955")
    return finish(img, rng, 0.25, 0.014, 0.0)


def scene_blue_hour(rng):
    img = sky([(0, "#0b1530"), (0.35, "#22396b"), (0.55, "#5c6f9e"), (0.62, "#a58aa3")])
    img, t = ridge(img, rng, 0.56, 0.3, "#27304c", "#4b5b84", 0.3, 160, True, (1.5, 0.4), 0.05,
                   lit_color="#6f7fae")
    img, t = ridge(img, rng, 0.72, 0.12, "#121a2c", "#2a3656", 0.15, 300, False)
    # Village lights along the valley floor.
    mask = np.zeros((H, W), np.float32)
    for _ in range(140):
        x = int(rng.normal(0.55, 0.16) * W)
        if not 0 <= x < W:
            continue
        y = int(t[x] + 10 + rng.random() * 60)
        if 0 <= y < H:
            mask[y, x] = 0.6 + rng.random() * 0.8
    lights = blur(mask, 1.2) * 6 + blur(mask, 6) * 8
    img = img + lights[..., None] * c("#ffb35c")
    img = stars(img, rng, 220, 0.0, 0.35)
    return finish(img, rng, 0.45, 0.03, 0.0, 0.5)


def scene_milky_way(rng):
    img = sky([(0, "#04060d"), (0.5, "#0b1222"), (0.7, "#1a2236")])
    band = np.exp(-(((V - (0.9 - U * 0.9)) / 0.12) ** 2))
    n = noise2(rng, 90, 90, 6)
    dust = np.clip(n * 1.6 - 0.45, 0, 1)
    img = img + (band * dust * 0.45)[..., None] * c("#c8b8d8")
    img = img + (band * 0.08)[..., None] * c("#6f5e8a")
    img = stars(img, rng, 2600, 0.0, 0.8, None)
    img = stars(img, rng, 1800, 0.0, 0.8, band * 1.2)
    img = glow(img, 0.15, 0.75, 0.3, "#ff9b4a", 0.18)
    img, t = ridge(img, rng, 0.74, 0.32, "#07090c", "#121722", 0.15, 110, True)
    img, t = ridge(img, rng, 0.9, 0.08, "#030405", "#08090c", 0.0, 300)
    return finish(img, rng, 0.5, 0.035, 0.0, 0.4)


def scene_funes(rng):
    img = sky([(0, "#4f86c2"), (0.4, "#9cc2e2"), (0.48, "#dfe7ea")])
    img = clouds(img, rng, 0.05, 0.3, "#fdf6ec", "#b7c3cf", 0.3, 0.9)
    img, t = ridge(img, rng, 0.45, 0.25, "#a69d9a", "#c8d4e0", 0.35, 120, True, (2.0, 0.7), 0.05,
                   lit_color="#f1e3d0")
    img, t = ridge(img, rng, 0.55, 0.06, "#2f4a2a", "#7b8f8e", 0.15, 300)
    img = trees(img, rng, t + 4, 220, 14, 34, "#203a22", "#8099a0", 0.1)
    img, t = ridge(img, rng, 0.72, 0.15, "#7f7a3a", "#a8a88a", 0.0, 500, False, (3.0, 0.7), 0.2,
                   lit_color="#c9a85a")
    img = trees(img, rng, t + 30, 40, 40, 90, "#8a4a22", None, 0.0, 0.8, False)
    img, t = ridge(img, rng, 0.9, 0.1, "#7d6a2f", "#9c8a50", 0.0, 600, False, (2.0, 0.6), 0.14,
                   lit_color="#c7a04d")
    return finish(img, rng, 0.3, 0.016, 0.01)


def scene_marmolada(rng):
    img = sky([(0, "#7fb2e6"), (0.3, "#b7d6f2"), (0.45, "#e9f2fa")])
    img = glow(img, 0.8, 0.08, 0.3, "#ffffff", 0.4)
    img, t = ridge(img, rng, 0.5, 0.32, "#9aa6b6", "#c9d8e8", 0.15, 170, True, (2.5, 1.0), 0.05,
                   lit_color="#ffffff")
    img, t = ridge(img, rng, 0.7, 0.18, "#b4bfcc", "#dfe8f2", 0.05, 260, False, (2.0, 0.9), 0.04,
                   lit_color="#ffffff")
    img, t = ridge(img, rng, 0.86, 0.1, "#c4ceda", "#d6dfe8", 0.0, 400, False, (2.0, 0.8), 0.04,
                   lit_color="#ffffff")
    return finish(img, rng, 0.12, 0.012, -0.005, 0.7)


def scene_storm(rng):
    img = sky([(0, "#1d2126"), (0.3, "#3a4048"), (0.55, "#6e6f6c")])
    img = clouds(img, rng, 0.0, 0.5, "#8b8f93", "#22262c", 0.6, 1.0, 380, 140)
    rays = np.clip(np.sin(U * 40 + V * 6) * 0.5 + 0.5, 0, 1) ** 6
    rays = rays * np.clip((V - 0.2) / 0.3, 0, 1) * np.clip((0.75 - V) / 0.2, 0, 1)
    rays = rays * np.exp(-((U - 0.6) / 0.15) ** 2)
    img = img + (blur(rays.astype(np.float32), 6) * 0.25)[..., None] * c("#f6e8c8")
    img, t = ridge(img, rng, 0.62, 0.12, "#3b4630", "#575e58", 0.25, 400, False, (2.0, 0.5), 0.1,
                   lit_color="#7d8f4a")
    spot = np.exp(-(((U - 0.62) / 0.16) ** 2 + ((V - 0.72) / 0.1) ** 2))
    img, t2 = ridge(img, rng, 0.8, 0.12, "#4c5a2c", "#5c6450", 0.0, 600, False, (2.0, 0.5), 0.14,
                    lit_color="#a7b85a")
    img = img + (spot * 0.22)[..., None] * c("#f0dc90")
    return finish(img, rng, 0.45, 0.022, 0.0)


def scene_braies(rng):
    img = sky([(0, "#3577c4"), (0.3, "#7fb1e3"), (0.42, "#cfe2f1")])
    img = clouds(img, rng, 0.02, 0.2, "#ffffff", "#bfcfe0", 0.25, 0.7)
    img, t = ridge(img, rng, 0.45, 0.32, "#9d968c", "#bfd1e1", 0.25, 140, True, (2.0, 0.6), 0.06,
                   lit_color="#efe6d6")
    img, t = ridge(img, rng, 0.52, 0.1, "#2c4630", "#6f8a8a", 0.15, 300)
    img = trees(img, rng, t + 8, 300, 20, 56, "#1b3420", "#5f7c80", 0.08)
    img = water(img, rng, 0.58, "#1c8a7a", 0.5, 2.0, 0.85)
    return finish(img, rng, 0.3, 0.014)


def scene_stream(rng):
    img = np.broadcast_to(c("#141a14"), (H, W, 3)).copy()
    n = noise2(rng, 80, 120, 6)
    img = img * (0.6 + n[..., None] * 0.9)
    for x0 in rng.random(14):
        xs = x0 * W
        w = 14 + rng.random() * 40
        m = np.clip(w - np.abs(X - xs - np.sin(V * 9 + x0 * 10) * 6) + 0.5, 0, 1) * np.clip((0.75 - V) / 0.05, 0, 1)
        img = img * (1 - m[..., None]) + (c("#2a2318") * (0.6 + 0.4 * n[..., None])) * m[..., None]
    path = 0.5 + 0.18 * np.sin(V * 5.0) * (V)
    width = 0.03 + V * 0.18
    stream = np.clip((width - np.abs(U - path)) * W / 8, 0, 1) * np.clip((V - 0.32) / 0.05, 0, 1)
    silk = noise2(rng, 400, 12, 4)
    wcol = c("#cfd8d4") * (0.55 + 0.6 * silk[..., None])
    img = img * (1 - stream[..., None]) + wcol * stream[..., None]
    img = img + (blur(stream, 14) * 0.1)[..., None] * c("#9fb3a8")
    rocks = noise2(rng, 30, 20, 3)
    rmask = np.clip((rocks - 0.7) * 8, 0, 1) * stream
    img = img * (1 - rmask[..., None]) + c("#2b2c26")[None, None] * rmask[..., None]
    img = img * 0.62
    return finish(img, rng, 0.55, 0.03, 0.0, 0.8)


def scene_lagazuoi(rng):
    img = sky([(0, "#2a1d40"), (0.25, "#7a3550"), (0.42, "#e2683f"), (0.5, "#ffb063")])
    img = glow(img, 0.5, 0.5, 0.2, "#ffcc7a", 0.8)
    img = sun(img, 0.5, 0.49, 22, "#fff0c2")
    img = clouds(img, rng, 0.08, 0.32, "#ff9d6b", "#4a2a4c", 0.3, 0.85, 500, 40)
    img, t = ridge(img, rng, 0.5, 0.08, "#4a2e45", "#b05a5a", 0.4, 200, True)
    # A sea of cloud below the peaks.
    sea = noise2(rng, 260, 50, 5)
    sm = np.clip((V - 0.52) / 0.02, 0, 1)
    seacol = c("#c86a5a") * (0.55 + 0.7 * sea[..., None]) + np.exp(-((U - 0.5) / 0.15) ** 2)[..., None] * 0.2 * c("#ffcf8a")
    img = img * (1 - sm[..., None]) + seacol * sm[..., None]
    img, t = ridge(img, rng, 0.82, 0.22, "#1d1218", "#4a2a35", 0.05, 160, True, (-2.0, 0.6), 0.06,
                   lit_color="#a0452e")
    img, t = ridge(img, rng, 0.96, 0.06, "#0d080a", "#1d1015", 0.0, 400)
    return finish(img, rng, 0.45, 0.02)


SCENES = [
    ("sorapis", scene_sorapis, 11),
    ("tre-cime", scene_tre_cime, 23),
    ("larch-fog", scene_larch_fog, 5),
    ("seceda", scene_seceda, 41),
    ("blue-hour", scene_blue_hour, 7),
    ("milky-way", scene_milky_way, 3),
    ("val-di-funes", scene_funes, 17),
    ("marmolada", scene_marmolada, 29),
    ("storm", scene_storm, 31),
    ("braies", scene_braies, 13),
    ("stream", scene_stream, 19),
    ("lagazuoi", scene_lagazuoi, 37),
]

only = sys.argv[2:] or None
for name, fn, seed in SCENES:
    if only and name not in only:
        continue
    save(name, fn(np.random.default_rng(seed)))
