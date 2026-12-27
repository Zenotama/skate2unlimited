"""Blender background importer for four optional upper-body actions.

Run with -- <preload.vpp_xbox2> <output directory> <folder with sr2_anim_blender_io.py>.
Use the packed archive, since some unpackers concatenate lengths without
respecting each file's actual offset in the decompressed block.
"""
from pathlib import Path
import struct
import sys
import tempfile
import zlib

ACTIONS = ("gml1_bs_sd_taunt_a", "gml1_bs_sd_taunt_b",
           "gml1_bs_sd_taunt_c", "pml1_bs_sd_dance_d")


def extract(archive, folder):
    def aligned(n):
        return (n + 2047) & ~2047

    wanted = {name + ".anim_xbox2" for name in ACTIONS}
    wanted.update(name[:4] + ".rig_xbox2" for name in ACTIONS)
    if not 364 <= archive.stat().st_size <= 64 << 20:
        raise ValueError("Expected a retail preload archive")
    blob = archive.read_bytes()
    if blob[:8] != bytes.fromhex("51890ace00000003"):
        raise ValueError("Expected Xbox 360 VPP v3")
    flags, _, count, size, table, strings, raw, packed = struct.unpack_from(">8I", blob, 332)
    names = 2048 + aligned(table)
    start = names + aligned(strings)
    if (flags != 3 or count * 28 != table or start + packed != size
            or size != len(blob) or raw > 64 << 20):
        raise ValueError("Invalid preload directory")
    # The retail stream can omit the zlib trailer. Check the declared size.
    data = zlib.decompressobj().decompress(blob[start:], raw + 1)
    if len(data) != raw:
        raise ValueError("Incomplete preload block")
    for i in range(count):
        key, _, offset, _, length = struct.unpack_from(">5I", blob, 2048 + 28 * i)
        if key >= strings or offset + length > raw:
            raise ValueError("Invalid entry bounds")
        pos = names + key
        name = blob[pos:blob.index(b"\0", pos, names + strings)].decode("ascii").lower()
        if name in wanted:
            (folder / name).write_bytes(data[offset:offset + length])
            wanted.remove(name)
    if wanted:
        raise ValueError(f"Missing actions or rigs: {sorted(wanted)}")


def main(archive, output, addon):
    import bpy
    sys.path[:0] = [str(Path(__file__).resolve().parent), str(addon)]
    import sr2_anim_blender_io as sr
    import unlimited_gesture as exporter

    for stem in ACTIONS:
        path = output / (stem + ".s2g")
        if path.exists():
            raise FileExistsError(f"Use an empty output folder. Found {path.name}")
    scene = bpy.context.scene
    scene.render.fps = 60
    scene.render.fps_base = 1
    scale = 60 / 120  # source tocks to Blender frames
    clips = {}
    with tempfile.TemporaryDirectory() as temp:
        source = Path(temp)
        extract(archive, source)
        for stem in ACTIONS:
            rig = sr.load_sr2_packed_rig(str(source / (stem[:4] + ".rig_xbox2")))
            anim = sr.load_sr2_anim(str(source / (stem + ".anim_xbox2")))
            if anim.num_rig_bones != len(rig["bones"]):
                raise ValueError(f"Rig mismatch for {stem}")
            obj = sr.create_armature_from_sr2_packed_rig(
                bpy.context, rig, stem, 1, .01, "GAME_AXES", False)
            sr.apply_anim_to_armature(bpy.context, anim, obj, stem, scale,
                                      True, 1., "GAME_LOCAL_MATRICES")
            clips[stem] = exporter.bake(scene, obj, 1, 1 + anim.end_tock * scale)
    output.mkdir(exist_ok=True, parents=True)
    for name, data in clips.items():
        with (output / (name + ".s2g")).open("xb") as stream:
            stream.write(data)
        print(name, "samples:", int.from_bytes(data[6:8], "little"), "bones:", data[4])


if __name__ == "__main__":
    main(*map(Path, sys.argv[sys.argv.index("--") + 1:]))
