"""Generates all Glint app and seasonal icons using a native 2048x2048 studio-HDRI
fluted cut-crystal star renderer (Python + NumPy + Pillow).

    python scripts/icons.py

Writes:
- assets/glint.png (README mark)
- crates/glint/assets/glint.ico (Windows multi-size .ico, 16..256 px)
- crates/glint/assets/icon-{winter,spring,summer,autumn}.png (desktop seasonal window/tray icons)
- brand/favicon.ico and brand/png/app-icon-*.png
- packaging/linux/icons/{32,48,64,128,256}.png
- packaging/macos/glint.iconset/icon_*.png
- packaging/android/res/mipmap-*/ic_launcher*.png (RUNE Android)
- android/app/src/main/res/mipmap-*/ic_launcher*.png (Kotlin Native Android)

Run with `--wordmark` (requires fontTools) to also regenerate crates/glint/src/brand/wordmark.rs.
"""

import io
import math
import os
import re
import struct
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SEASONS = ("winter", "spring", "summer", "autumn")
ANDROID_DENSITIES = (
    ("mdpi", 48, 108),
    ("hdpi", 72, 162),
    ("xhdpi", 96, 216),
    ("xxhdpi", 144, 324),
    ("xxxhdpi", 192, 432),
)


def smoothstep(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def srgb_to_lin(c):
    c = np.asarray(c, dtype=np.float32)
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def lin_to_srgb(c):
    c = np.clip(c, 0.0, 1.0)
    return np.where(c <= 0.0031308, 12.92 * c, 1.055 * (c ** (1.0 / 2.4)) - 0.055)


def star4_polygon_sdf(x, y, reach=0.72, notch=0.220, tip_r=0.024, notch_r=0.036):
    px = np.maximum(np.abs(x), np.abs(y))
    py = np.minimum(np.abs(x), np.abs(y))

    r_in = reach - tip_r
    ax, ay = notch, notch
    bx, by = r_in, 0.0
    abx, aby = bx - ax, by - ay
    ab2 = abx * abx + aby * aby

    t = np.clip(((px - ax) * abx + (py - ay) * aby) / ab2, 0.0, 1.0)
    qx = ax + t * abx
    qy = ay + t * aby
    dist = np.sqrt((px - qx) ** 2 + (py - qy) ** 2)

    side = (px - ax) * (-aby) + (py - ay) * abx
    d = np.where(side >= 0.0, dist, -dist) - tip_r
    if notch_r > 0.0:
        dn = np.sqrt((px - notch * 1.15) ** 2 + (py - notch * 1.15) ** 2)
        d = d - np.exp(-((dn / (notch_r * 2.2)) ** 2)) * (notch_r * 0.16)
    return d


def sample_studio_hdri(rx, ry, rz, pal):
    rlen = np.sqrt(rx * rx + ry * ry + rz * rz) + 1e-6
    rx = rx / rlen
    ry = ry / rlen
    rz = rz / rlen

    env = np.zeros(rx.shape + (3,), dtype=np.float32) + pal["env_base"][None, None, :]
    sb1 = np.exp(-(((rx + 0.42) / 0.48) ** 2 + ((ry + 0.56) / 0.36) ** 2)) * smoothstep(-0.1, 0.35, rz)
    strip_d = rx * 0.65 - ry * 0.76 - 0.18
    sb2 = np.exp(-((strip_d / 0.12) ** 2)) * np.exp(-(((rx * 0.76 + ry * 0.65) / 0.72) ** 2)) * smoothstep(-0.2, 0.25, rz)
    sb3 = np.exp(-(((rx - 0.68) / 0.18) ** 2 + ((ry + 0.08) / 0.62) ** 2)) * smoothstep(-0.2, 0.2, rz)
    sb4 = np.exp(-(((rx - 0.40) / 0.45) ** 2 + ((ry - 0.58) / 0.34) ** 2)) * smoothstep(-0.2, 0.3, rz)
    sb5 = np.exp(-(((rx + 0.14) / 0.14) ** 2 + ((ry + 0.22) / 0.14) ** 2)) * smoothstep(0.3, 0.85, rz)
    flag = np.exp(-(((rx + 0.72) / 0.22) ** 2 + ((ry - 0.25) / 0.42) ** 2))

    env = env * (1.0 - 0.55 * flag[..., None])
    env += pal["sb_key"][None, None, :] * (sb1 * 1.45 + sb5 * 1.35)[..., None]
    env += pal["sb_strip"][None, None, :] * (sb2 * 1.15)[..., None]
    env += pal["sb_rim"][None, None, :] * (sb3 * 1.05)[..., None]
    env += pal["sb_fill"][None, None, :] * (sb4 * 0.72)[..., None]
    return env


def crystal_height_and_facets(x, y, reach=0.72, notch=0.220, tip_r=0.024):
    d = star4_polygon_sdf(x, y, reach=reach, notch=notch, tip_r=tip_r, notch_r=0.036)
    h_tent = np.clip(-d, 0.0, 1.0)

    ax = np.abs(x)
    ay = np.abs(y)
    s_ax = np.sqrt(ax * ax + 0.010 ** 2)
    s_ay = np.sqrt(ay * ay + 0.010 ** 2)
    major = np.maximum(s_ax, s_ay)
    minor = np.minimum(s_ax, s_ay)
    diff = major - minor
    s_diff = np.sqrt(diff * diff + 0.016 ** 2)
    s_major = 0.5 * (s_ax + s_ay + s_diff)
    s_minor = 0.5 * (s_ax + s_ay - s_diff)

    roof = np.clip(1.0 - (notch * s_major + (reach - notch) * s_minor) / (reach * notch), 0.0, 1.0)
    h_main = np.minimum(roof * 0.44, 0.25 + (roof - 0.57) * 0.18)
    crown_blend = smoothstep(0.52, 0.66, roof)
    h_crown = 0.235 + (roof - 0.52) * 0.16
    h_roof = h_main * (1.0 - crown_blend) + h_crown * crown_blend

    k_smin = 0.022
    h_diff = np.clip(0.5 + 0.5 * (h_tent * 1.45 - h_roof) / k_smin, 0.0, 1.0)
    height = h_tent * 1.45 * (1.0 - h_diff) + h_roof * h_diff - k_smin * h_diff * (1.0 - h_diff)
    return height, roof, d


def make_pal(bg_c, bg_e, env_base, sb_key, sb_strip, sb_rim, sb_fill, core_col, body_tint, glow1, glow2):
    def h2l(hx):
        hx = hx.lstrip("#")
        return srgb_to_lin([int(hx[i : i + 2], 16) / 255.0 for i in (0, 2, 4)])

    return {
        "bg_c": h2l(bg_c),
        "bg_e": h2l(bg_e),
        "env_base": np.array(env_base, dtype=np.float32),
        "sb_key": np.array(sb_key, dtype=np.float32),
        "sb_strip": np.array(sb_strip, dtype=np.float32),
        "sb_rim": np.array(sb_rim, dtype=np.float32),
        "sb_fill": np.array(sb_fill, dtype=np.float32),
        "core": np.array(core_col, dtype=np.float32),
        "body": np.array(body_tint, dtype=np.float32),
        "glow1": np.array(glow1, dtype=np.float32),
        "glow2": np.array(glow2, dtype=np.float32),
    }


PALETTES = {
    "base": make_pal(
        "#15161A", "#0C0D10",
        env_base=(0.045, 0.054, 0.072),
        sb_key=(1.05, 1.08, 1.14),
        sb_strip=(0.86, 0.94, 1.08),
        sb_rim=(0.72, 0.84, 1.02),
        sb_fill=(0.94, 0.86, 0.78),
        core_col=(1.00, 0.995, 1.00),
        body_tint=(0.76, 0.84, 0.96),
        glow1=(0.72, 0.82, 1.00),
        glow2=(0.34, 0.46, 0.72),
    ),
    "winter": make_pal(
        "#101620", "#080C14",
        env_base=(0.028, 0.064, 0.135),
        sb_key=(0.92, 1.06, 1.18),
        sb_strip=(0.56, 0.88, 1.15),
        sb_rim=(0.32, 0.72, 1.14),
        sb_fill=(0.64, 0.86, 1.08),
        core_col=(0.95, 0.99, 1.00),
        body_tint=(0.44, 0.76, 1.04),
        glow1=(0.38, 0.78, 1.00),
        glow2=(0.12, 0.44, 0.96),
    ),
    "spring": make_pal(
        "#101916", "#080E0D",
        env_base=(0.026, 0.088, 0.074),
        sb_key=(0.94, 1.10, 1.04),
        sb_strip=(0.58, 1.02, 0.86),
        sb_rim=(0.36, 0.88, 0.72),
        sb_fill=(0.98, 0.80, 0.90),
        core_col=(0.97, 1.00, 0.98),
        body_tint=(0.46, 0.90, 0.76),
        glow1=(0.44, 0.92, 0.76),
        glow2=(0.16, 0.64, 0.50),
    ),
    "summer": make_pal(
        "#1A1610", "#0F0C08",
        env_base=(0.095, 0.064, 0.024),
        sb_key=(1.14, 1.06, 0.88),
        sb_strip=(1.10, 0.92, 0.56),
        sb_rim=(1.04, 0.76, 0.34),
        sb_fill=(1.06, 0.86, 0.52),
        core_col=(1.00, 0.98, 0.92),
        body_tint=(1.02, 0.82, 0.46),
        glow1=(1.00, 0.80, 0.38),
        glow2=(0.86, 0.48, 0.12),
    ),
    "autumn": make_pal(
        "#1A120F", "#0F0A08",
        env_base=(0.105, 0.042, 0.022),
        sb_key=(1.12, 0.96, 0.84),
        sb_strip=(1.06, 0.72, 0.46),
        sb_rim=(0.98, 0.52, 0.28),
        sb_fill=(1.02, 0.66, 0.40),
        core_col=(1.00, 0.96, 0.90),
        body_tint=(0.98, 0.62, 0.38),
        glow1=(1.00, 0.56, 0.28),
        glow2=(0.82, 0.28, 0.10),
    ),
}


def tonemap_srgb(comp, seed=19, dither=True):
    lum = comp[..., 0] * 0.2126 + comp[..., 1] * 0.7152 + comp[..., 2] * 0.0722
    white_pt = 2.8
    lum_m = (lum * (1.0 + lum / (white_pt * white_pt))) / (1.0 + lum)
    scale = np.where(lum > 1e-6, lum_m / (lum + 1e-6), 1.0)
    out_lin = np.clip(comp * scale[..., None], 0.0, 1.0)
    srgb = lin_to_srgb(out_lin)
    if dither:
        rng = np.random.default_rng(seed)
        srgb = srgb + (rng.random(srgb.shape, dtype=np.float32) - 0.5) / 255.0
    return np.clip(srgb * 255.0 + 0.5, 0, 255).astype(np.uint8)


def render_layers(season="base", res=1024, ss=2):
    """Returns (full_rgb_im, adaptive_bg_rgb_im, adaptive_fg_rgba_im)."""
    n = res * ss
    pal = PALETTES[season]

    lin = np.linspace(-1.0, 1.0, n, dtype=np.float32)
    x, y = np.meshgrid(lin, lin)
    r = np.sqrt(x * x + y * y)
    dx_px = 2.0 / n

    vig = smoothstep(0.10, 1.40, r)
    sheen = np.exp(-(((x + 0.46) ** 2 + (y + 0.54) ** 2) / 1.20)) * 0.0042
    bg = pal["bg_c"][None, None, :] * (1.0 - vig[..., None]) + pal["bg_e"][None, None, :] * vig[..., None] + sheen[..., None]

    height, roof, d = crystal_height_and_facets(x, y, reach=0.72, notch=0.220, tip_r=0.024)
    bg_with_glow = bg

    dh_dy, dh_dx = np.gradient(height, dx_px)
    slope_k = 1.65
    fnx = -dh_dx * slope_k
    fny = -dh_dy * slope_k
    fnz = np.ones_like(fnx)
    flen = np.sqrt(fnx * fnx + fny * fny + fnz * fnz) + 1e-6
    fnx /= flen
    fny /= flen
    fnz /= flen

    reed_pitch = 0.068
    u = ((x / reed_pitch + 0.5) % 1.0) * 2.0 - 1.0
    reed_nx = u * 0.78
    reed_nz = np.sqrt(np.clip(1.0 - reed_nx * reed_nx, 0.12, 1.0))

    edge_taper = smoothstep(-0.004, -0.048, d)
    flute_tilt = 0.62 * (0.28 + 0.72 * edge_taper)
    nx = fnx + reed_nx * flute_tilt
    ny = fny
    nz = fnz * (0.72 + 0.28 * reed_nz)
    nlen = np.sqrt(nx * nx + ny * ny + nz * nz) + 1e-6
    nx /= nlen
    ny /= nlen
    nz /= nlen

    rx = 2.0 * nz * nx
    ry = 2.0 * nz * ny
    rz = 2.0 * nz * nz - 1.0

    fresnel = 0.07 + 0.93 * ((1.0 - np.clip(nz, 0.0, 1.0)) ** 3.2)
    refl_rgb = sample_studio_hdri(rx, ry, rz, pal)

    trans_rgb = np.zeros((n, n, 3), dtype=np.float32)
    iors = (1.44, 1.52, 1.62)
    for ch, ior in enumerate(iors):
        eta = 1.0 / ior
        k_sq = np.clip(1.0 - eta * eta * (1.0 - nz * nz), 0.02, 1.0)
        tx = -eta * nx
        ty = -eta * ny
        tz = -np.sqrt(k_sq)

        bx = tx * 1.45 - fnx * 0.85
        by = ty * 1.45 - fny * 0.85
        bz = -tz * 0.85 + 0.25
        internal_env = sample_studio_hdri(bx, by, bz, pal)[..., ch]

        depth = 0.12 * (0.35 + 0.65 * roof)
        sx = x + (tx / (-tz + 1e-4)) * depth
        sy = y + (ty / (-tz + 1e-4)) * depth
        sr2 = sx * sx + sy * sy
        sax = np.abs(sx)
        say = np.abs(sy)

        heart = np.exp(-sr2 / (0.145 ** 2)) * 0.82 + np.exp(-sr2 / (0.068 ** 2)) * 0.68
        spine_x = np.exp(-((say / 0.055) ** 2)) * np.exp(-((sax / 0.42) ** 2)) * 0.46
        spine_y = np.exp(-((sax / 0.055) ** 2)) * np.exp(-((say / 0.42) ** 2)) * 0.46
        inner_diamond = smoothstep(0.45, 0.82, 1.0 - (0.22 * np.maximum(sax, say) + 0.49 * np.minimum(sax, say)) / (0.71 * 0.22)) * 0.34

        body_c = pal["body"][ch]
        core_c = pal["core"][ch]
        trans_rgb[..., ch] = (
            internal_env * (0.45 + 0.55 * body_c) * 0.68
            + body_c * (inner_diamond * 0.72 + (spine_x + spine_y) * 0.45)
            + core_c * (heart * 0.85 + (spine_x + spine_y) * 0.55)
        )

    seam = smoothstep(0.68, 0.99, np.abs(u))
    flute_ao = 1.0 - 0.34 * (seam ** 1.15) * (0.30 + 0.70 * edge_taper)
    crystal_lin = (trans_rgb * (1.0 - fresnel[..., None] * 0.72) + refl_rgb * (0.24 + 0.88 * fresnel[..., None])) * flute_ao[..., None]

    gy, gx = np.gradient(d, dx_px)
    glen = np.sqrt(gx * gx + gy * gy) + 1e-6
    gx /= glen
    gy /= glen
    dot_tl = np.clip(-gx * 0.68 - gy * 0.73, 0.0, 1.0)
    dot_br = np.clip(gx * 0.68 + gy * 0.73, 0.0, 1.0)
    lip_rim = np.exp(-(((d + 0.004) / 0.0075) ** 2))
    crystal_lin += pal["sb_key"][None, None, :] * (lip_rim * (0.14 + 0.42 * (dot_tl ** 1.5) + 0.16 * (dot_br ** 2.2)))[..., None]

    mask = 1.0 - smoothstep(-dx_px * 1.3, dx_px * 1.3, d)
    drop_sh = np.exp(-((np.maximum(d - 0.008, 0.0) / 0.028) ** 1.6)) * (1.0 - mask) * 0.45
    comp_full = bg_with_glow * (1.0 - drop_sh)[..., None]
    comp_full = comp_full * (1.0 - mask[..., None]) + crystal_lin * mask[..., None]

    full_im = Image.fromarray(tonemap_srgb(comp_full, 19, dither=False), mode="RGB")
    bg_im = Image.fromarray(tonemap_srgb(bg_with_glow, 23, dither=False), mode="RGB")

    # Crisp foreground RGBA layer for Android adaptive icons (zero fuzzy glow halo)
    fg_u8 = tonemap_srgb(crystal_lin, 29, dither=False)
    fg_rgba = np.dstack([fg_u8, np.clip(mask * 255.0 + 0.5, 0, 255).astype(np.uint8)])
    fg_im = Image.fromarray(fg_rgba, mode="RGBA")

    if ss > 1:
        full_im = full_im.resize((res, res), Image.Resampling.LANCZOS)
        bg_im = bg_im.resize((res, res), Image.Resampling.LANCZOS)
        fg_im = fg_im.resize((res, res), Image.Resampling.LANCZOS)
    return full_im, bg_im, fg_im


def render_monochrome_star(res=432):
    """Pure white 4-point star silhouette inside Android's 66dp adaptive safe zone."""
    n = res * 2
    lin = np.linspace(-1.0, 1.0, n, dtype=np.float32)
    x, y = np.meshgrid(lin, lin)
    # 66/108 = 0.611 safe zone; star reach ~0.46 fits with balanced margin
    d = star4_polygon_sdf(x, y, reach=0.47, notch=0.145, tip_r=0.018, notch_r=0.025)
    px_w = 2.0 / n
    alpha = 1.0 - smoothstep(-px_w * 1.2, px_w * 1.2, d)
    rgba = np.zeros((n, n, 4), dtype=np.uint8)
    rgba[..., 0:3] = 255
    rgba[..., 3] = np.clip(alpha * 255.0 + 0.5, 0, 255).astype(np.uint8)
    return Image.fromarray(rgba, mode="RGBA").resize((res, res), Image.Resampling.LANCZOS)


def squircle_mask(size, radius_ratio=0.225):
    s = size * 2
    mask = Image.new("L", (s, s), 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, s - 1, s - 1], radius=int(round(s * radius_ratio)), fill=255)
    return mask.resize((size, size), Image.Resampling.LANCZOS)


def circle_mask(size):
    s = size * 2
    mask = Image.new("L", (s, s), 0)
    ImageDraw.Draw(mask).ellipse([0, 0, s - 1, s - 1], fill=255)
    return mask.resize((size, size), Image.Resampling.LANCZOS)


def make_squircle_tile(src_rgb, px, fill_ratio=0.92, shadow=False):
    """Renders a crisp RGBA squircle icon centered inside `px x px`."""
    inner = max(1, int(round(px * fill_ratio)))
    off = (px - inner) // 2
    mask = squircle_mask(inner, 0.225)
    tile = Image.new("RGBA", (inner, inner), (0, 0, 0, 0))
    tile.paste(src_rgb.resize((inner, inner), Image.Resampling.LANCZOS), (0, 0), mask)

    out = Image.new("RGBA", (px, px), (0, 0, 0, 0))
    if shadow and px >= 64:
        sh = Image.new("RGBA", (px, px), (0, 0, 0, 0))
        sh_y = off + max(1, int(round(px * 0.014)))
        sh.paste((0, 0, 0, 72), (off, sh_y), mask)
        sh = sh.filter(ImageFilter.GaussianBlur(radius=max(1.5, px * 0.022)))
        out.alpha_composite(sh)
    out.alpha_composite(tile, (off, off))
    return out


def make_round_tile(src_rgb, px, fill_ratio=0.94):
    inner = max(1, int(round(px * fill_ratio)))
    off = (px - inner) // 2
    mask = circle_mask(inner)
    tile = Image.new("RGBA", (inner, inner), (0, 0, 0, 0))
    tile.paste(src_rgb.resize((inner, inner), Image.Resampling.LANCZOS), (0, 0), mask)
    out = Image.new("RGBA", (px, px), (0, 0, 0, 0))
    out.alpha_composite(tile, (off, off))
    return out


def make_adaptive_fg(fg_rgba, px):
    """Places the fluted star cleanly inside Android's 66dp adaptive safe zone (scaled ~68% of 108dp)."""
    inner = int(round(px * 0.68))
    off = (px - inner) // 2
    out = Image.new("RGBA", (px, px), (0, 0, 0, 0))
    out.alpha_composite(fg_rgba.resize((inner, inner), Image.Resampling.LANCZOS), (off, off))
    return out


def bmp_frame(im):
    w, h = im.size
    r, g, b, a = im.split()
    rows = Image.merge("RGBA", (b, g, r, a)).transpose(Image.Transpose.FLIP_TOP_BOTTOM).tobytes()
    mask = b"\0" * (((w + 31) // 32) * 4 * h)
    head = struct.pack("<IiiHHIIiiII", 40, w, h * 2, 1, 32, 0, len(rows) + len(mask), 0, 0, 0, 0)
    return head + rows + mask


def build_ico(src_rgb, sizes):
    frames = []
    for px in sizes:
        fill = 0.96 if px <= 32 else 0.92
        im = make_squircle_tile(src_rgb, px, fill_ratio=fill, shadow=False)
        if px >= 256:
            buf = io.BytesIO()
            im.save(buf, "PNG", optimize=True)
            frames.append((px, buf.getvalue()))
        else:
            frames.append((px, bmp_frame(im)))
    out = struct.pack("<HHH", 0, 1, len(frames))
    at = 6 + 16 * len(frames)
    for px, data in frames:
        out += struct.pack("<BBBBHHII", px % 256, px % 256, 0, 0, 1, 32, len(data), at)
        at += len(data)
    return out + b"".join(d for _, d in frames)


def save_android_mipmap(im, mdir, stem, use_webp):
    png_path = os.path.join(mdir, f"{stem}.png")
    webp_path = os.path.join(mdir, f"{stem}.webp")
    if use_webp:
        if os.path.exists(png_path):
            os.remove(png_path)
        im.save(webp_path, format="WEBP", quality=90, method=6)
    else:
        if os.path.exists(webp_path):
            os.remove(webp_path)
        im.save(png_path, optimize=True)


def write_android_res(res_root, rendered, mono_master, use_webp=False):
    for density, legacy_px, adapt_px in ANDROID_DENSITIES:
        mdir = os.path.join(res_root, f"mipmap-{density}")
        os.makedirs(mdir, exist_ok=True)

        # Monochrome layer (Android 13+ themed icons)
        save_android_mipmap(
            mono_master.resize((adapt_px, adapt_px), Image.Resampling.LANCZOS),
            mdir,
            "ic_launcher_monochrome",
            use_webp,
        )

        # Base icon
        base_full, _base_bg, base_fg = rendered["base"]
        save_android_mipmap(make_squircle_tile(base_full, legacy_px, fill_ratio=0.92), mdir, "ic_launcher", use_webp)
        save_android_mipmap(make_round_tile(base_full, legacy_px, fill_ratio=0.94), mdir, "ic_launcher_round", use_webp)
        save_android_mipmap(make_adaptive_fg(base_fg, adapt_px), mdir, "ic_launcher_foreground", use_webp)

        # Seasonal icons
        for season in SEASONS:
            s_full, s_bg, s_fg = rendered[season]
            save_android_mipmap(make_squircle_tile(s_full, legacy_px, fill_ratio=0.92), mdir, f"ic_launcher_{season}", use_webp)
            save_android_mipmap(make_round_tile(s_full, legacy_px, fill_ratio=0.94), mdir, f"ic_launcher_{season}_round", use_webp)
            save_android_mipmap(s_bg.resize((adapt_px, adapt_px), Image.Resampling.LANCZOS), mdir, f"ic_launcher_{season}_background", use_webp)
            save_android_mipmap(make_adaptive_fg(s_fg, adapt_px), mdir, f"ic_launcher_{season}_foreground", use_webp)


def wordmark():
    from fontTools.pens.recordingPen import RecordingPen
    from fontTools.svgLib.path import parse_path

    with open(os.path.join(ROOT, "brand/svg/wordmark-ink.svg"), encoding="utf-8") as f:
        d = re.search(r' d="([^"]+)"', f.read()).group(1)
    pen = RecordingPen()
    parse_path(d, pen)
    cap, contours, at = 1400.0, [], (0.0, 0.0)
    for op, args in pen.value:
        if op == "moveTo":
            contours.append([args[0]])
        elif op == "lineTo":
            contours[-1].append(args[0])
        elif op == "qCurveTo":
            ctrl, end = list(args[:-1]), args[-1]
            ons = [((ctrl[i][0] + ctrl[i + 1][0]) / 2, (ctrl[i][1] + ctrl[i + 1][1]) / 2) for i in range(len(ctrl) - 1)] + [end]
            for c, b in zip(ctrl, ons):
                for k in range(1, 7):
                    t = k / 6
                    contours[-1].append(((1 - t) ** 2 * at[0] + 2 * (1 - t) * t * c[0] + t * t * b[0], (1 - t) ** 2 * at[1] + 2 * (1 - t) * t * c[1] + t * t * b[1]))
                at = b
            continue
        elif op == "closePath":
            continue
        at = args[-1]
    contours = [[(x / cap, y / cap) for x, y in (c[:-1] if c[0] == c[-1] else c)] for c in contours]

    def inside(p, poly):
        hit = False
        for (x0, y0), (x1, y1) in zip(poly, poly[1:] + poly[:1]):
            if (y0 > p[1]) != (y1 > p[1]) and p[0] < x0 + (p[1] - y0) * (x1 - x0) / (y1 - y0):
                hit = not hit
        return hit

    holes = [any(j != i and inside(c[0], o) for j, o in enumerate(contours)) for i, c in enumerate(contours)]
    xs = [x for c in contours for x, _ in c]
    ys = [y for c in contours for _, y in c]
    rows = lambda keep: "\n".join("    &[" + ", ".join(f"[{x:.4f}, {y:.4f}]" for x, y in c) + "]," for c, h in zip(contours, holes) if h == keep)
    return (
        "//! The word \"glint\" in Fraunces 800, as `brand/svg/wordmark-ink.svg` has it: flat outlines in cap\n"
        "//! heights, the baseline at 0 and y down. Written by `scripts/icons.py`; change it there.\n"
        "// Some coordinates come out close to well-known constants; they are only coordinates.\n#![allow(clippy::approx_constant)]\n\n"
        "/// The outlines to fill.\n#[rustfmt::skip]\npub const BODY: &[&[[f32; 2]]] = &[\n" + rows(False) + "\n];\n\n"
        "/// The counters, painted over the letters in the background's colour.\n#[rustfmt::skip]\npub const HOLES: &[&[[f32; 2]]] = &[\n" + rows(True) + "\n];\n\n"
        f"/// The word's box: left, top, right, bottom.\npub const BOX: [f32; 4] = [{min(xs):.4f}, {min(ys):.4f}, {max(xs):.4f}, {max(ys):.4f}];\n"
    )


def main():
    if "--wordmark" in sys.argv:
        with open(os.path.join(ROOT, "crates/glint/src/brand/wordmark.rs"), "w", encoding="utf-8", newline="\n") as f:
            f.write(wordmark())

    print("Rendering 2048px -> 1024px fluted cut-crystal icons (base + 4 seasons)...", flush=True)
    rendered = {}
    for key in ("base",) + SEASONS:
        print(f"  rendering {key}...", flush=True)
        rendered[key] = render_layers(key, res=1024, ss=2)

    base_full = rendered["base"][0]

    # README mark (crisp 256px squircle)
    make_squircle_tile(base_full, 256, fill_ratio=0.92, shadow=True).save(
        os.path.join(ROOT, "assets/glint.png"), optimize=True
    )

    # Windows multi-size .ico + favicon
    with open(os.path.join(ROOT, "crates/glint/assets/glint.ico"), "wb") as f:
        f.write(build_ico(base_full, [16, 20, 24, 32, 40, 48, 64, 128, 256]))
    with open(os.path.join(ROOT, "brand/favicon.ico"), "wb") as f:
        f.write(build_ico(base_full, [16, 32, 48, 64]))

    # Desktop runtime seasonal icons (window + tray, 256px squircle)
    for season in SEASONS:
        make_squircle_tile(rendered[season][0], 256, fill_ratio=0.92).save(
            os.path.join(ROOT, f"crates/glint/assets/icon-{season}.png"), optimize=True
        )

    # Brand PNG exports
    for px in (180, 512, 1024):
        make_squircle_tile(base_full, px, fill_ratio=0.92).save(
            os.path.join(ROOT, f"brand/png/app-icon-{px}.png"), optimize=True
        )
    for season in SEASONS:
        for px in (512, 1024):
            make_squircle_tile(rendered[season][0], px, fill_ratio=0.92).save(
                os.path.join(ROOT, f"brand/png/app-icon-{season}-{px}.png"), optimize=True
            )

    # Linux icons
    for px in (32, 48, 64, 128, 256):
        make_squircle_tile(base_full, px, fill_ratio=0.88).save(
            os.path.join(ROOT, f"packaging/linux/icons/{px}.png"), optimize=True
        )

    # macOS iconset (Apple HIG 82.4% inner squircle with subtle soft shadow)
    for px in (16, 32, 128, 256, 512):
        make_squircle_tile(base_full, px, fill_ratio=0.824, shadow=True).save(
            os.path.join(ROOT, f"packaging/macos/glint.iconset/icon_{px}x{px}.png"), optimize=True
        )
        make_squircle_tile(base_full, px * 2, fill_ratio=0.824, shadow=True).save(
            os.path.join(ROOT, f"packaging/macos/glint.iconset/icon_{px}x{px}@2x.png"), optimize=True
        )

    # Android RUNE + Android Kotlin Native mipmaps (crisp WebP shrinks APK res by ~1.5 MB!)
    mono_master = render_monochrome_star(432)
    write_android_res(os.path.join(ROOT, "packaging/android/res"), rendered, mono_master, use_webp=True)
    write_android_res(os.path.join(ROOT, "android/app/src/main/res"), rendered, mono_master, use_webp=True)

    print("Done! Updated all desktop, macOS, Linux, Android (RUNE + Native), seasonal, and README icons.", flush=True)


if __name__ == "__main__":
    main()
