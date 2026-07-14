#!/usr/bin/env python3
import argparse
import json
import shlex
import subprocess
from pathlib import Path
from PIL import Image


AUDIO_BITRATE = "128k"
TEXT_READING_WORDS_PER_SECOND = 2.8
BASE_MIN_SCENE_SECONDS = 4.0


def run(command: list[str]) -> None:
    subprocess.run(command, check=True)


def probe_duration_seconds(audio_path: Path) -> float:
    result = subprocess.run(
        [
            "ffprobe",
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            str(audio_path),
        ],
        check=True,
        capture_output=True,
        text=True,
    )
    return float(result.stdout.strip())


def count_words(text: str) -> int:
    return len([word for word in text.split() if word])


def estimate_min_scene_seconds(scene: dict, image_path: Path) -> float:
    words = count_words(scene.get("text", ""))
    min_seconds = max(BASE_MIN_SCENE_SECONDS, words / TEXT_READING_WORDS_PER_SECOND)

    with Image.open(image_path) as image:
        width, height = image.size

    aspect_ratio = height / max(width, 1)

    # Portrait-like rendered code cards need a little extra hold time so viewers can scan.
    if aspect_ratio > 0.75:
        min_seconds += 1.5 + min(3.0, (aspect_ratio - 0.75) * 1.5)

    # Long narration text usually implies denser explanatory content worth holding slightly longer.
    if words > 25:
        min_seconds += min(3.0, (words - 25) / 15.0)

    return min_seconds


def build_scene_clip(scene: dict, clips_dir: Path, fps: int, skip_existing: bool = False) -> Path:
    scene_id = scene["id"]
    image_path = Path(scene["image_path"])
    audio_path = Path(scene["audio_path"])
    clip_path = clips_dir / f"{scene_id}.mp4"

    if skip_existing and clip_path.exists():
        return clip_path

    narrated_duration = probe_duration_seconds(audio_path) + float(scene.get("tail_seconds", 0.5))
    duration = max(narrated_duration, estimate_min_scene_seconds(scene, image_path))

    print(f"Building clip {scene_id} -> {clip_path} (Duration: {duration:.3f}s, Narrated: {narrated_duration:.3f}s)")

    run(
        [
            "ffmpeg",
            "-y",
            "-loop",
            "1",
            "-framerate",
            str(fps),
            "-i",
            str(image_path),
            "-i",
            str(audio_path),
            "-vf",
            "scale=1920:1080:force_original_aspect_ratio=decrease,pad=1920:1080:(ow-iw)/2:(oh-ih)/2:color=0x121216,format=yuv420p",
            "-c:v",
            "libx264",
            "-preset",
            "medium",
            "-tune",
            "stillimage",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-b:a",
            AUDIO_BITRATE,
            "-shortest",
            "-t",
            f"{duration:.3f}",
            str(clip_path),
        ]
    )
    return clip_path


def main() -> None:
    parser = argparse.ArgumentParser(description="Build a narrated slide video from an enriched generated manifest.")
    parser.add_argument("--manifest", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--fps", type=int, default=24)
    parser.add_argument("--skip-existing", action="store_true")
    args = parser.parse_args()

    manifest = json.loads(args.manifest.read_text(encoding="utf-8"))
    work_root = args.output.parent.parent / "_scene_build"
    clips_dir = work_root / f"clips_{args.output.stem}"
    clips_dir.mkdir(parents=True, exist_ok=True)

    clip_paths = [build_scene_clip(scene, clips_dir, args.fps, args.skip_existing) for scene in manifest.get("scenes", [])]

    concat_file = work_root / f"clips_{args.output.stem}.txt"
    concat_lines = [f"file {shlex.quote(str(path.resolve()))}" for path in clip_paths]
    concat_file.write_text("\n".join(concat_lines) + "\n", encoding="utf-8")

    args.output.parent.mkdir(parents=True, exist_ok=True)
    
    print(f"Concatenating scene clips into final video: {args.output}")
    run(
        [
            "ffmpeg",
            "-y",
            "-f",
            "concat",
            "-safe",
            "0",
            "-i",
            str(concat_file),
            "-c:v",
            "copy",
            "-af",
            "aresample=async=1:first_pts=0",
            "-c:a",
            "aac",
            "-b:a",
            AUDIO_BITRATE,
            "-movflags",
            "+faststart",
            str(args.output),
        ]
    )
    print("Concatenation complete!")


if __name__ == "__main__":
    main()
