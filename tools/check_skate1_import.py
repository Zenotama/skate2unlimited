"""Exercise a fresh English Skate 1 disc import and a Free Skate city switch.

Run against the release output with no legacy Skate 1 packs. Supply a new
scratch directory for the logs, copied profile, stream index and captures.
"""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("exe", "skate2_iso", "skate1_iso", "skater_profile", "scratch"):
        parser.add_argument(arg, type=Path)
    args = parser.parse_args()
    exe = args.exe.resolve(strict=True)
    stock = args.skate2_iso.resolve(strict=True)
    source = args.skate1_iso.resolve(strict=True)
    profile = args.skater_profile.resolve(strict=True)
    work = args.scratch.resolve()
    for name in ("Skate 1 San Vanelona.big", "skate1_cac.big"):
        if (exe.parent / "custom" / name).exists():
            parser.error("Use a build directory without the old city or wardrobe")
    work.mkdir()
    save = work / "save"
    save.mkdir()
    shutil.copyfile(profile, save / "SKATER.P")
    config = save / "config.json"
    config.write_text(json.dumps({"game_root": str(stock), "changelog_seen": "0.3.7"}))
    env = {k: v for k, v in os.environ.items() if not k.startswith(("SKATE1_", "SKATE2_", "SKATE3_"))}
    env.update(SKATE2_GAME_ROOT=str(stock), SKATE2_AUDIO_DUMP="NUL",
               SKATE2_SAVE_ROOT=str(save), SKATE2_DIAGNOSTIC_PROFILE_NAME="Tester")

    def run(name, *command, reject=False):
        log = work / (name + ".log")
        print(name, flush=True)
        start = time.monotonic()
        with log.open("wb") as output:
            process = subprocess.run(
                [exe, *command], cwd=exe.parent, env=env, timeout=1800,
                stdout=output, stderr=subprocess.STDOUT,
                creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
            )
        print(f"{name} took {time.monotonic() - start:.2f} s", flush=True)
        if (process.returncode == 0) == reject:
            raise RuntimeError(f"Unexpected exit {process.returncode}, see {log}")
        return log.read_text(encoding="utf-8", errors="replace")

    def require(text, message):
        if message not in text:
            raise RuntimeError(f"Missing {message!r} in {work}")

    city = "Skate 1 native San Van: 34 destinations"
    cold = run("link", "--import-skate1", source)
    require(cold, city)
    linked = config.read_bytes()
    if not source.samefile(json.loads(linked)["skate1_data"]):
        raise RuntimeError("Disc link was not saved")
    wrong = run("wrong", "--import-skate1", stock, reject=True)
    require(wrong, "not a Skate 1 game folder")
    if linked != config.read_bytes():
        raise RuntimeError("An invalid disc changed the saved link")

    def index_time():
        if any((save / "cache").glob("skate1*")):
            raise RuntimeError("Unexpected Skate 1 archive conversion")
        index = (save / "skate1_index.bin").stat()
        if not index.st_size:
            raise RuntimeError("Empty native stream index")
        return index.st_mtime_ns

    before = index_time()
    warm = run("relink", "--import-skate1", source)
    require(warm, city)
    if before != index_time():
        raise RuntimeError("Relink did not reuse the stream index")

    # Load the school from native Free Skate. No Skate 3 link should be
    # necessary to register more than 2,048 collections in the stream catalog.
    env.update(
        SKATE2_DIAGNOSTIC_SKATE3_SPOT_TICK="2250",
        SKATE2_DIAGNOSTIC_SKATE3_SPOT="z_school",
        SKATE2_DIAGNOSTIC_BACKGROUND_WINDOW="primary",
        SKATE2_DIAGNOSTIC_FRAME_RATE_CAP="90",
        SKATE2_DIAGNOSTIC_VSYNC="0",
        SKATE2_DIAGNOSTIC_CAPTURE_FROM="37",
        SKATE2_DIAGNOSTIC_CAPTURE_COUNT="6",
        SKATE2_DIAGNOSTIC_CAPTURE_EVERY="2.0",
        SKATE2_TRACE_SKATE1_CITY="1",
    )
    game = run("city", "--live-skating", "--live-controls-demo", "main-menu-freeskate",
               "--live-completions", "650", "--live-capture", work / "city.png")
    for expected in ("skate 1 data:", "teleport to z_school at 2250: true"):
        require(game, expected)
    if index_time() != before or "Skate 1 clothing" in game or "Skate 1 import " in cold + warm:
        raise RuntimeError("Unexpected archive import, clothing mount or index rebuild")
    print(f"Native link, rejection, relink and city travel passed. Inspect captures in {work}")


if __name__ == "__main__":
    main()
