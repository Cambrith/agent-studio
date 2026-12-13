#!/usr/bin/env python3
"""Generate authentic screenshots, transparent mascot thumbnails, GIFs, and HD MP4 video."""

import shutil
import subprocess
import tempfile
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ASSETS_DIR = ROOT / "assets"
MASCOTS_DIR = ASSETS_DIR / "mascots"
BINARY = ROOT / "target" / "release" / "agent-studio"

BG = (11, 16, 27)         # #0B101B
SURFACE = (18, 25, 40)    # #121928
BORDER = (41, 55, 82)
BORDER_ACCENT = (56, 189, 248)
INK_SEC = (148, 163, 184)
INK_MUTED = (100, 116, 139)


def load_font(paths: list[str], size: int) -> ImageFont.FreeTypeFont:
    for p in paths:
        if Path(p).exists():
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()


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


def font_sans(size: int) -> ImageFont.FreeTypeFont:
    return load_font(
        [
            "/usr/share/fonts/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        ],
        size,
    )


def build_gif_from_dir(frames_dir: Path, out_gif: Path, duration_ms: int = 135) -> int:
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


def copy_raw_assets(shots_dir: Path) -> None:
    MASCOTS_DIR.mkdir(parents=True, exist_ok=True)
    for name in ("claude", "antigravity", "codex", "cursor", "copilot"):
        shutil.copy2(shots_dir / f"mascot_{name}.png", MASCOTS_DIR / f"{name}.png")

    shutil.copy2(shots_dir / "demo_working_waiting.png", ASSETS_DIR / "studio-active.png")
    shutil.copy2(shots_dir / "demo_anchors_all.png", ASSETS_DIR / "studio-idle.png")
    shutil.copy2(shots_dir / "demo_working_waiting.png", ASSETS_DIR / "preview-studio.png")

    for period in ("morning", "afternoon", "dusk", "night"):
        shutil.copy2(shots_dir / f"day_{period}.png", ASSETS_DIR / f"day-{period}.png")


def build_social_preview(shots_dir: Path) -> None:
    preview_src = Image.open(shots_dir / "demo_working_waiting.png").convert("RGB")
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

    pill_text = "Rust | Zero False Positives"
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

    sw_img, sh_img = preview_src.size
    fx0 = (W - sw_img) // 2
    fy0 = 228
    draw.rectangle([fx0 - 3, fy0 - 3, fx0 + sw_img + 2, fy0 + sh_img + 2], fill=(51, 65, 85), outline=BORDER_ACCENT, width=1)
    img.paste(preview_src, (fx0, fy0))

    meta = "Windows  |  macOS  |  Linux (.deb/.rpm/Arch/Gentoo)  |  BSD  |  EN / PT-BR"
    draw_centered_text(draw, W // 2, 536, meta, f_meta, INK_MUTED)

    out_png = ASSETS_DIR / "social-preview.png"
    img.save(out_png, optimize=True)
    print(f"Saved {out_png.relative_to(ROOT)} ({out_png.stat().st_size / 1024:.1f} KB, {W}x{H})")


def main() -> None:
    if not BINARY.exists():
        raise SystemExit(f"Release binary not found at {BINARY}. Run `cargo build --release --workspace` first.")

    ASSETS_DIR.mkdir(parents=True, exist_ok=True)
    # Remove legacy synthetic banner images if present
    for old_banner in ("cast-gallery.png", "showcase-states.png", "showcase-daycycle.png"):
        p = ASSETS_DIR / old_banner
        if p.exists():
            p.unlink()

    with tempfile.TemporaryDirectory() as tmp:
        tmp_path = Path(tmp)
        shots_dir = tmp_path / "shots"
        frames_dir = tmp_path / "gif_frames"
        idle_frames_dir = tmp_path / "idle_frames"

        subprocess.run([str(BINARY), "--snapshot-demo", str(shots_dir)], check=True)
        subprocess.run([str(BINARY), "--export-gif-frames", str(frames_dir)], check=True)
        subprocess.run([str(BINARY), "--export-idle-gif-frames", str(idle_frames_dir)], check=True)

        copy_raw_assets(shots_dir)
        build_gif_from_dir(frames_dir, ASSETS_DIR / "demo-studio.gif", duration_ms=135)
        build_hd_video(frames_dir, ASSETS_DIR / "demo-studio.mp4")
        build_gif_from_dir(idle_frames_dir, ASSETS_DIR / "demo-idle-routines.gif", duration_ms=140)
        build_social_preview(shots_dir)


if __name__ == "__main__":
    main()
