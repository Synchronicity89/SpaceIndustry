#!/usr/bin/env python3
import argparse
import asyncio
import json
from pathlib import Path
import edge_tts


def offset_to_ms(value: int) -> int:
    return int(value / 10000)


def scene_output_paths(scene_id: str, audio_dir: Path, timing_dir: Path) -> tuple[Path, Path]:
    return audio_dir / f"{scene_id}.mp3", timing_dir / f"{scene_id}.json"


async def render_scene(scene: dict, voice: str, audio_dir: Path, timing_dir: Path) -> tuple[str, str]:
    scene_id = scene["id"]
    audio_path, timing_path = scene_output_paths(scene_id, audio_dir, timing_dir)
    communicate = edge_tts.Communicate(scene["text"], voice=scene.get("voice", voice))
    word_boundaries: list[dict] = []

    with audio_path.open("wb") as audio_file:
        async for chunk in communicate.stream():
            if chunk["type"] == "audio":
                audio_file.write(chunk["data"])
            elif chunk["type"] == "WordBoundary":
                word_boundaries.append(
                    {
                        "text": chunk.get("text", ""),
                        "offset_ms": offset_to_ms(chunk.get("offset", 0)),
                        "duration_ms": offset_to_ms(chunk.get("duration", 0)),
                    }
                )

    timing_path.write_text(json.dumps({"scene_id": scene_id, "words": word_boundaries}, indent=2), encoding="utf-8")
    return str(audio_path), str(timing_path)


async def main_async() -> None:
    parser = argparse.ArgumentParser(description="Generate narration MP3 files and word timing JSON from a manifest.")
    parser.add_argument("--manifest", type=Path, required=True)
    parser.add_argument("--output-manifest", type=Path, required=True)
    parser.add_argument("--skip-existing", action="store_true")
    args = parser.parse_args()

    manifest = json.loads(args.manifest.read_text(encoding="utf-8"))
    output_root = args.output_manifest.parent
    audio_dir = output_root / "audio"
    timing_dir = output_root / "timing"
    audio_dir.mkdir(parents=True, exist_ok=True)
    timing_dir.mkdir(parents=True, exist_ok=True)

    voice = manifest.get("voice", "en-US-AndrewMultilingualNeural")
    enriched_scenes = []

    for scene in manifest.get("scenes", []):
        scene_id = scene["id"]
        audio_path_obj, timing_path_obj = scene_output_paths(scene_id, audio_dir, timing_dir)
        if args.skip_existing and audio_path_obj.exists() and timing_path_obj.exists():
            audio_path, timing_path = str(audio_path_obj), str(timing_path_obj)
        else:
            print(f"Narrating scene {scene_id}...")
            audio_path, timing_path = await render_scene(scene, voice, audio_dir, timing_dir)
        
        enriched_scene = dict(scene)
        enriched_scene["audio_path"] = audio_path
        enriched_scene["timing_path"] = timing_path
        enriched_scenes.append(enriched_scene)

    enriched_manifest = dict(manifest)
    enriched_manifest["scenes"] = enriched_scenes
    args.output_manifest.parent.mkdir(parents=True, exist_ok=True)
    args.output_manifest.write_text(json.dumps(enriched_manifest, indent=2), encoding="utf-8")


def main() -> None:
    asyncio.run(main_async())


if __name__ == "__main__":
    main()
