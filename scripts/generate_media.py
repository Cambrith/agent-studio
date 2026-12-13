#!/usr/bin/env python3
"""Generate reproducible screenshots, GIFs, HD MP4 video, and showcase cards for AgentStudio."""

import subprocess
import tempfile
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ASSETS_DIR = ROOT / "assets"
BINARY = ROOT / "target" / "release" / "agent-studio"

BG = (11, 16, 27)          # #0B101B
SURFACE = (18, 25, 40)     # #121928
SURFACE_2 = (23, 32, 52)   # #172034
BORDER = (41, 55, 82)
BORDER_ACCENT = (56, 189, 248)
INK = (241, 245, 249)      # #F1F5F9
INK_SEC = (148, 163, 184)  # #94A3B8
INK_MUTED = (100, 116, 139)


def load_font(paths: list[str], size: int) -> ImageFont.FreeTypeFont:
    for p in paths:
        if Path(p).exists():
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()


FONT_BOLD = load_font(
    [
        "/usr/share/fonts/jetbrains-mono/JetBrainsMono-Bold.ttf",
        "/usr/share/fonts/dejavu/DejaVuSansMono-Bold.ttf",
        "/usr/share/fonts/TTF/JetBrainsMono-Bold.ttf",
    ],
    20,
)


def font_mono_bold(size: int) -> ImageFont.FreeTypeFont:
    return load_font(
        [
            "/usr/share/fonts/jetbrains-mono/JetBrainsMono-Bold.ttf",
            "/usr/share/fonts/dejavu/DejaVuSansMono-Bold.ttf",
        ],
        size,
    )


def font_mono(size: int) -> ImageFont.FreeTypeFont:
    return load_font(
        [
            "/usr/share/fonts/jetbrains-mono/JetBrainsMono-Regular.ttf",
            "/usr/share/fonts/dejavu/DejaVuSansMono.ttf",
        ],
        size,
    )


def font_sans_bold(size: int) -> ImageFont.FreeTypeFont:
    return load_font(
        [
            "/usr/share/fonts/dejavu/DejaVuSans-Bold.ttf",
            "/usr/share/fonts/noto/NotoSans-Bold.ttf",
        ],
        size,
    )


def font_sans(size: int) -> ImageFont.FreeTypeFont:
    return load_font(
        [
            "/usr/share/fonts/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        ],
        size,
    )


def build_gif_from_dir(frames_dir: Path, out_gif: Path, duration_ms: int = 125) -> int:
    frame_paths = sorted(frames_dir.glob("frame_*.png"))
    if not frame_paths:
        raise RuntimeError(f"No frames found in {frames_dir}")

    palette_frames = []
    for p in frame_paths:
        src = Image.open(p).convert("RGBA")
        framed = Image.new("RGB", (src.width + 4, src.height + 4), (30, 41, 59))
        framed.paste(src.convert("RGB"), (2, 2))
        quantized = framed.quantize(
            colors=128, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE
        )
        palette_frames.append(quantized)

    palette_frames[0].save(
        out_gif,
        save_all=True,
        append_images=palette_frames[1:],
        duration=duration_ms,
        loop=0,
        optimize=True,
        disposal=2,
    )
    print(f"Saved {out_gif.relative_to(ROOT)} ({out_gif.stat().st_size / 1024:.1f} KB, {len(palette_frames)} frames)")
    return len(palette_frames)


def build_hd_video(frames_dir: Path, out_mp4: Path) -> None:
    cmd = [
        "ffmpeg",
        "-y",
        "-framerate",
        "8",
        "-i",
        str(frames_dir / "frame_%03d.png"),
        "-vf",
        "scale=1056:408:flags=neighbor,pad=1056:416:0:4:#0b101b",
        "-c:v",
        "libx264",
        "-pix_fmt",
        "yuv420p",
        "-crf",
        "18",
        "-movflags",
        "+faststart",
        str(out_mp4),
    ]
    res = subprocess.run(cmd, capture_output=True, text=True)
    if res.returncode != 0:
        raise RuntimeError(f"ffmpeg failed:\n{res.stderr}\n{res.stdout}")
    print(f"Saved {out_mp4.relative_to(ROOT)} ({out_mp4.stat().st_size / 1024:.1f} KB, 1056x416 MP4)")


def draw_centered_text(draw: ImageDraw.ImageDraw, x_center: int, y: int, text: str, font, fill) -> None:
    box = draw.textbbox((0, 0), text, font=font)
    w = box[2] - box[0]
    draw.text((x_center - w // 2, y), text, font=font, fill=fill)


def build_cast_gallery(shots_dir: Path) -> None:
    w, h = 1100, 320
    img = Image.new("RGB", (w, h), BG)
    draw = ImageDraw.Draw(img)
    draw.rounded_rectangle([8, 8, w - 9, h - 9], radius=16, fill=SURFACE, outline=BORDER, width=2)

    draw_centered_text(
        draw,
        w // 2,
        24,
        "5 Reserved Desks · Custom Spritesheets & Organic Idle Routines",
        font_sans_bold(19),
        INK,
    )

    cards = [
        ("claude", "Desk 1", "Claude", "#d97757", "Trot · Warm", "Sketch / Sip / Ponder"),
        ("antigravity", "Desk 2", "Antigravity", "#38bdf8", "Zero-G · Float", "Hover / Orbit / Stargaze"),
        ("codex", "Desk 3", "Codex", "#4ade80", "Float · CRT", "Compile / Scan / Nap"),
        ("cursor", "Desk 4", "Cursor", "#cbd5e1", "Dash · Prism", "DashPace / LaserScan"),
        ("copilot", "Desk 5", "Copilot", "#f6f8fa", "Bounce · Mono", "RadarPing / Cheer / Dance"),
    ]

    pad_x = 28
    gap = 16
    card_w = (w - 2 * pad_x - gap * 4) // 5  # 196 px each
    card_y0, card_y1 = 68, h - 24

    f_badge = font_mono_bold(12)
    f_name = font_sans_bold(17)
    f_style = font_mono(12)
    f_acts = font_sans(12)

    for idx, (cid, desk_lbl, name, accent_hex, style_lbl, acts_lbl) in enumerate(cards):
        x0 = pad_x + idx * (card_w + gap)
        x1 = x0 + card_w
        cx = (x0 + x1) // 2

        draw.rounded_rectangle([x0, card_y0, x1, card_y1], radius=12, fill=SURFACE_2, outline=BORDER, width=1)

        # Top desk pill
        pill_w, pill_h = 68, 22
        draw.rounded_rectangle(
            [cx - pill_w // 2, card_y0 + 12, cx + pill_w // 2, card_y0 + 12 + pill_h],
            radius=6,
            fill=(15, 23, 42),
            outline=accent_hex,
            width=1,
        )
        draw_centered_text(draw, cx, card_y0 + 16, desk_lbl, f_badge, accent_hex)

        # Authentic 6x sprite portrait (96x108)
        sprite = Image.open(shots_dir / f"mascot_{cid}.png").convert("RGBA")
        sx = cx - sprite.width // 2
        sy = card_y0 + 40
        img.paste(sprite, (sx, sy), sprite)

        # Agent Name + Movement Style + Signature Actions
        draw_centered_text(draw, cx, card_y0 + 154, name, f_name, INK)
        draw_centered_text(draw, cx, card_y0 + 178, style_lbl, f_style, accent_hex)
        draw_centered_text(draw, cx, card_y0 + 199, acts_lbl, f_acts, INK_SEC)

    out = ASSETS_DIR / "cast-gallery.png"
    img.save(out, optimize=True)
    print(f"Saved {out.relative_to(ROOT)} ({out.stat().st_size / 1024:.1f} KB, {w}x{h})")


def build_states_showcase(shots_dir: Path) -> None:
    w, h = 1040, 476
    img = Image.new("RGB", (w, h), BG)
    draw = ImageDraw.Draw(img)
    draw.rounded_rectangle([8, 8, w - 9, h - 9], radius=16, fill=SURFACE, outline=BORDER, width=2)

    f_title = font_sans_bold(18)
    f_sub = font_sans(13)

    # Exact 3x integer scaling (176x68 * 3 = 528x204) on the right, clean 410px text column on the left
    p1 = Image.open(shots_dir / "demo_working_waiting.png").convert("RGB").resize((528, 204), Image.Resampling.NEAREST)
    p2 = Image.open(shots_dir / "demo_anchors_all.png").convert("RGB").resize((528, 204), Image.Resampling.NEAREST)

    sx = 478
    draw.text((34, 46), "1 · Active Turn Telemetry", font=f_title, fill=INK)
    draw.text(
        (34, 78),
        "Fixed desks mirror real local signals:\nEdit (green), Wait (amber pip), Run (teal),\nThink (purple), and Read (blue).",
        font=f_sub,
        fill=INK_SEC,
        spacing=6,
    )
    draw.rectangle([sx - 2, 22, sx + 530, 22 + 208], fill=(30, 41, 59), outline=BORDER_ACCENT, width=1)
    img.paste(p1, (sx, 24))

    draw.line([(28, 240), (w - 28, 240)], fill=BORDER, width=1)

    draw.text((34, 274), "2 · Unique Idle Choreography", font=f_title, fill=INK)
    draw.text(
        (34, 306),
        "Claude sips espresso, Antigravity hovers in\nZero-G, Codex compiles green code, Cursor\nlaser-scans, and Copilot cheers at Desk 5.",
        font=f_sub,
        fill=INK_SEC,
        spacing=6,
    )
    draw.rectangle([sx - 2, 252, sx + 530, 252 + 208], fill=(30, 41, 59), outline=BORDER, width=1)
    img.paste(p2, (sx, 254))

    out = ASSETS_DIR / "showcase-states.png"
    img.save(out, optimize=True)
    print(f"Saved {out.relative_to(ROOT)} ({out.stat().st_size / 1024:.1f} KB, {w}x{h})")


def build_daycycle_showcase(shots_dir: Path) -> None:
    w, h = 1040, 252
    img = Image.new("RGB", (w, h), BG)
    draw = ImageDraw.Draw(img)
    draw.rounded_rectangle([8, 8, w - 9, h - 9], radius=16, fill=SURFACE, outline=BORDER, width=2)

    draw_centered_text(
        draw,
        w // 2,
        20,
        "Time-of-Day Studio Lighting · Automatic Local Clock Sync",
        font_sans_bold(17),
        INK,
    )

    periods = [
        ("day_morning.png", "Morning (06:00–11:59)", "#7dd3fc"),
        ("day_afternoon.png", "Afternoon (12:00–16:59)", "#60a5fa"),
        ("day_dusk.png", "Dusk (17:00–19:59)", "#fb923c"),
        ("day_night.png", "Night (20:00–05:59)", "#93c5fd"),
    ]

    pad_x = 26
    gap = 16
    card_w = (w - 2 * pad_x - gap * 3) // 4  # 235 px
    pw, ph = 220, 85
    f_lbl = font_mono_bold(12)

    for idx, (fname, label, col) in enumerate(periods):
        x0 = pad_x + idx * (card_w + gap)
        x1 = x0 + card_w
        cx = (x0 + x1) // 2
        draw.rounded_rectangle([x0, 56, x1, h - 20], radius=10, fill=SURFACE_2, outline=BORDER, width=1)
        shot = Image.open(shots_dir / fname).convert("RGB").resize((pw, ph), Image.Resampling.NEAREST)
        img.paste(shot, (cx - pw // 2, 72))
        draw_centered_text(draw, cx, 174, label, f_lbl, col)

    out = ASSETS_DIR / "showcase-daycycle.png"
    img.save(out, optimize=True)
    print(f"Saved {out.relative_to(ROOT)} ({out.stat().st_size / 1024:.1f} KB, {w}x{h})")


def build_social_and_preview(shots_dir: Path) -> None:
    preview_src = Image.open(shots_dir / "demo_working_waiting.png").convert("RGB")
    preview_src.save(ASSETS_DIR / "preview-studio.png", optimize=True)

    W, H = 1280, 640
    img = Image.new("RGB", (W, H), BG)
    draw = ImageDraw.Draw(img)
    draw.rounded_rectangle([40, 40, W - 40, H - 40], radius=16, fill=SURFACE, outline=BORDER, width=2)

    f_title = font_mono_bold(52)
    f_sub = font_sans(23)
    f_tag = font_mono_bold(18)
    f_meta = font_mono(17)

    title = "AgentStudio"
    bbox = draw.textbbox((0, 0), title, font=f_title)
    tw = bbox[2] - bbox[0]

    pill_text = "Rust · Zero False Positives"
    pbox = draw.textbbox((0, 0), pill_text, font=f_tag)
    pw = (pbox[2] - pbox[0]) + 28
    ph = 34

    gap = 20
    start_x = (W - (tw + gap + pw)) // 2
    title_y = 84

    draw.text((start_x, title_y), title, font=f_title, fill=(248, 250, 252))
    px0 = start_x + tw + gap
    py0 = title_y + 15
    draw.rounded_rectangle([px0, py0, px0 + pw, py0 + ph], radius=8, fill=(14, 116, 144), outline=BORDER_ACCENT, width=1)
    draw.text((px0 + 14, py0 + 6), pill_text, font=f_tag, fill=(224, 242, 254))

    subtitle = "Cross-platform pixel-art studio for monitoring local AI coding agents"
    draw_centered_text(draw, W // 2, 162, subtitle, f_sub, INK_SEC)

    sw_img, sh_img = preview_src.size  # 704x272
    fx0 = (W - sw_img) // 2
    fy0 = 228
    draw.rectangle([fx0 - 3, fy0 - 3, fx0 + sw_img + 2, fy0 + sh_img + 2], fill=(51, 65, 85), outline=BORDER_ACCENT, width=1)
    img.paste(preview_src, (fx0, fy0))

    meta = "Linux (.deb/.rpm/AppImage/Arch/Gentoo)  ·  macOS  ·  Windows  ·  BSD  ·  EN / PT-BR"
    draw_centered_text(draw, W // 2, 536, meta, f_meta, INK_MUTED)

    out_png = ASSETS_DIR / "social-preview.png"
    img.save(out_png, optimize=True)
    print(f"Saved {out_png.relative_to(ROOT)} ({out_png.stat().st_size / 1024:.1f} KB, {W}x{H})")


def main() -> None:
    if not BINARY.exists():
        raise SystemExit(f"Release binary not found at {BINARY}. Run `cargo build --release --workspace` first.")

    ASSETS_DIR.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        tmp_path = Path(tmp)
        shots_dir = tmp_path / "shots"
        frames_dir = tmp_path / "gif_frames"
        idle_frames_dir = tmp_path / "idle_frames"

        subprocess.run([str(BINARY), "--snapshot-demo", str(shots_dir)], check=True)
        subprocess.run([str(BINARY), "--export-gif-frames", str(frames_dir)], check=True)
        subprocess.run([str(BINARY), "--export-idle-gif-frames", str(idle_frames_dir)], check=True)

        build_gif_from_dir(frames_dir, ASSETS_DIR / "demo-studio.gif", duration_ms=125)
        build_hd_video(frames_dir, ASSETS_DIR / "demo-studio.mp4")
        build_gif_from_dir(idle_frames_dir, ASSETS_DIR / "demo-idle-routines.gif", duration_ms=130)

        build_cast_gallery(shots_dir)
        build_states_showcase(shots_dir)
        build_daycycle_showcase(shots_dir)
        build_social_and_preview(shots_dir)


if __name__ == "__main__":
    main()
