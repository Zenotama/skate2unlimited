"""Bake local SR1 / SR2 models and SR2 rig motions. Requires the two Blender
add-on source directories, but runs in ordinary Python without Blender."""
import argparse
import math
from pathlib import Path
from functools import lru_cache
import struct
import sys
import types
import zlib


def align(n):
    return (n + 2047) // 2048 * 2048


def archive(path, xbox=False):
    # SR1 VPP v3 per-file deflate streams omit the Adler footer. SR2 VPP
    # v4 stores extensions in a separate table and uses raw data offsets.
    order = ">" if xbox else "<"
    with path.open("rb") as f:
        f.seek(0x154)
        count, size, directory, length, _, _ = struct.unpack(order+"6I", f.read(24))
        if directory != count*28 or size != path.stat().st_size:
            raise ValueError(f"Expected the retail mesh archive: {path.name}")
        f.seek(2048)
        records = list(struct.iter_unpack(order+"7I", f.read(directory)))
        f.seek(2048 + align(directory))
        names = f.read(align(length))
        extensions = b"" if xbox else f.read(align(max(row[1] for row in records)+1))
        base = pos = f.tell()
    index = {}
    for a, b, _, offset, raw, packed, _ in records:
        name = names[a:names.index(b"\0", a)]
        if not xbox:
            name += b"."+extensions[b:extensions.index(b"\0", b)]
        index[name.decode("latin1").lower()] = (pos if xbox else base+offset, raw, packed)
        pos += align(packed) if xbox else 0

    def read(name):
        at, n, z = index[name]
        with path.open("rb") as f:
            f.seek(at)
            block = f.read(z if xbox else n)
        if xbox:
            block = zlib.decompressobj().decompress(block, n+1)
        if len(block) != n:
            raise ValueError(f"Truncated mesh data: {name}")
        return block
    return read


# IDs in the saved appearance are one-based positions. Append only.
HAIR = [
    ("htop_afro", "Afro"), ("htop_fuzzymohawk", "Mohawk"),
    ("htop_libertyspikes", "Liberty Spikes"), ("htop_dreadlocks", "Dreadlocks"),
    ("htop_flattopa", "Flat Top"), ("htop_mullet", "Mullet"),
    ("htop_shaggy", "Shaggy"), ("htop_spiky", "Spiked"),
    ("htop_ponytail", "Ponytail"), ("htop_bowlcut", "Bowl Cut"),
    ("cmhai_mafro01", "Afro"), ("cmhai_mmessy03", "Messy"),
    ("cmhai_mspiked01", "Spikes"), ("cmhai_mshcurly01", "Short Curls"),
    ("cmhai_upunk02", "Punk"), ("cmhai_mdreads01", "Dreads"),
    ("cmhai_mponytai01", "Ponytail"), ("cmhai_wbuntop01", "High Bun"),
    ("cmhai_wlongwav02", "Long Waves"), ("cmhai_wupdo01", "Updo"),
    ("htop_braided", "Braids"), ("htop_cornrows", "Cornrows"),
    ("htop_flattopb", "Flat Top II"), ("htop_flattopc", "Flat Top III"),
    ("htop_fuzzymowhawkb", "Mohawk II"), ("htop_fuzzymowhawkc", "Mohawk III"),
    ("htop_shagtop", "Shag Top"), ("htop_widowspeak", "Widow's Peak"),
    ("htop_shortclippered", "Clippers"), ("htop_samadams", "Colonial"),
    ("cmhai_mback01", "Swept Back"), ("cmhai_mcombover", "Comb Over"),
    ("cmhai_mpartedl01", "Long Part"), ("cmhai_mpartedm02", "Mid Part"),
    ("cmhai_mshcurly02", "Short Curls II"), ("cmhai_mdreads06", "Dreads II"),
    ("cmhai_wpartedl01", "Long Layers"), ("cmhai_wshort02", "Short Cut"),
    ("cmhai_wbraids01", "Braids"), ("cmhai_wlongstr02", "Straight"),
    ("cmhai_wponytai01", "High Pony"), ("cmhai_wponytai03", "Low Pony"),
]
BEARD = [
    ("hbear_bushya", "Bushy"), ("hbear_chincurtain", "Chin Curtain"),
    ("hbear_longgoat", "Long Goatee"), ("hbear_medgoat", "Goatee"),
    ("hbear_smchinpuff", "Chin Puff"), ("hmust_a", "Moustache"),
    ("cmbea_mlong01", "Long Beard"), ("cmbea_mmedium02", "Full Beard"),
    ("cmbea_mgoat01", "Goatee"), ("cmbea_mgoat11", "Pointed"),
    ("cmbea_mgoat03", "Sculpted"), ("cmbea_mlong02", "Long Beard II"),
    ("hbear_bushyb", "Bushy II"), ("hbear_bushyc", "Bushy III"),
    ("hbear_shortgoat", "Short Goatee"), ("hbear_line", "Line"),
    ("hbear_thin", "Thin"), ("hbear_thinb", "Thin II"),
    *[("hmust_"+i, "Moustache "+i.upper()) for i in "bcdefg"],
    *[("hsbur_"+i, "Sideburns "+i.upper()) for i in "abcdefg"],
    *[("cmbea_mgoat"+i, "Goatee "+i) for i in ("02", "05", "08", "16", "17")],
    *[("cmmus_mmustach"+i, "Moustache "+i) for i in ("01", "02", "03", "06", "07", "08", "17")],
]


# Wear options from the retail customization_items tables. SR2 uses one
# close cut for several styles. Messy and Punk have no alternate, so use
# the cropped and punk fits respectively.
HAT = [(key, label) for key, (_, label) in zip([
    "htop_flatafro", "htop_flatmoa", "htop_flatlibs", "htop_flatdreads",
    "htop_flatflata", "htop_flatmullet", "htop_flatshaggy", "htop_flatspiky",
    "htop_flatpony", "htop_flatbowl",
    "cmhai_mclipper05", "cmhai_mclipper05", "cmhai_hathair4", "cmhai_mclipper05",
    "cmhai_hathair4", "cmhai_hathair6", "cmhai_hathair10", "cmhai_hathair3",
    "cmhai_hathair10", "cmhai_hathair11",
    "htop_flatbraid", "htop_flatcorn", "htop_flatflatb", "htop_flatflatc",
    "htop_flatmob", "htop_flatmoc", "htop_flatshagtop", "htop_flatwidows",
    "htop_flatclippered", "htop_flatsam",
    "cmhai_hathair4", "cmhai_hathair5", "cmhai_hathair4", "cmhai_mclipper03",
    "cmhai_mclipper05", "cmhai_hathair7", "cmhai_hathair11", "cmhai_hathair11",
    "cmhai_hathair11", "cmhai_hathair10", "cmhai_hathair10", "cmhai_hathair10",
], HAIR, strict=True)]



@lru_cache(maxsize=64)
def layer(entry, data, old, beard):
    # Hair DSA stores opacity in blue. DOS stores opacity in green.
    w, h = entry.width, entry.height
    if entry.bitmap_format not in (400, 402):
        raise ValueError(f"Expected BC1: {entry.name}")
    stride = 8 if entry.bitmap_format == 400 else 16
    result = bytearray()
    for y in range(256):
        sy = y*h//256
        for x in range(256):
            sx = x*w//256
            a, b, selectors = struct.unpack_from("<HHI", data, entry.data_offset+
                                                 stride*((sy//4)*(w//4)+sx//4)+stride-8)
            selector = (selectors >> (2*((sy % 4)*4+sx % 4))) & 3
            def rgb(c):
                return ((c >> 11)*255//31, ((c >> 5) & 63)*255//63, (c & 31)*255//31)
            ca, cb = rgb(a), rgb(b)
            if selector < 2:
                color = ca if selector == 0 else cb
            elif a <= b and stride == 8:
                color = [(i+j)//2 if selector == 2 else 0 for i, j in zip(ca, cb)]
            else:
                color = [(i*(4-selector)+j*(selector-1))//3 for i, j in zip(ca, cb)]
            light, green, blue = color
            opacity = blue if old else green
            if old and b"dsa" not in entry.name.lower():
                opacity = 255
            result.extend((light, opacity))
    return result


def model(name, s1, s2, beard, hat, pegs, textures, uv_data):
    old = name.startswith("h")
    delta = {}
    faces = []
    if old:
        mesh = sr1_io.read_layout(core, name, s1(name+".cmesh_xbox2"))
        part = mesh.regular_parts[0]
        vb = part.geometry.vertex_buffers[0].sr1_decoded
        indices = part.geometry.sr1_indices
        out = v8.convert_sr1_peg_v8(s1(name+".peg_xbox2"))
        entries, data = out.parsed_pc.entries, out.g_peg_data
        if not beard and not hat:
            morph = sr1_io.morph_preview(core, name, s1(name+"_pc.morph_xbox2"))
            for t in morph.targets:
                if t.name_checksum == 0xB0BF3F11:
                    delta = t.position_deltas.get(0, {})
    else:
        cpu, gpu = name+".cmesh_pc", name+".g_cmesh_pc"
        a, b = s2(cpu), s2(gpu)
        mesh = core.parse_mesh(cpu, a, gpu, b)
        part = mesh.regular_parts[0]
        geo = part.geometry
        vb = core.decode_vertex_buffer(geo.vertex_buffers[0], a, b)
        indices = struct.unpack_from(f"<{geo.index_count}H",
                                     b if geo.index_storage == "gpu" else a, geo.index_offset)
        entries = peg.parse_pc_peg(pegs(name+".peg_pc")).entries
        data = textures(name+".g_peg_pc")

    # Recenter against the Skate 2 bind head. The two source rigs have
    # different neutral crown heights and forward offsets.
    vertices = []
    origin = (0, 1.62, 0.017) if old else (0, 1.696, -0.028)
    for i, p in enumerate(vb.positions):
        x, y, z = (a-b for a, b in zip(p, origin))
        if hat:
            d = (0, min(0, y)*0.75, 0)
        elif delta:
            # SR1's neutral hair is close-cropped. Center the slider at
            # half of the authored extension, keeping the scalp fixed.
            d = delta.get(i, (0, 0, 0))
            x, y, z = add((x, y, z), [v*.5 for v in d])
        else:
            k = min(1., max(0., math.sqrt(x*x+y*y+z*z)-.099)*7)
            d = [k*x, k*y, k*z]
        if not beard:
            x *= 1.025
            y += .008 if old else .002
        vertices.append((x, y, z, *d))

    uv = [(0, 0)] * len(vertices)
    tiles = {}
    for block in part.blocks:
        mat = mesh.materials[block.material_index]
        candidates = [t.lower() for t in mat.texture_names]
        entry = next((e for e in entries if e.name.decode().lower() in candidates
                      and e.width >= 64 and e.bitmap_format in (400, 402) and e.name.lower().endswith(b".tga")
                      and not e.name.lower().endswith(b"_p.tga")), None)
        if entry is None:
            continue
        if entry.name not in tiles:
            tiles[entry.name] = layer(entry, data, old, beard)
        tile = list(tiles).index(entry.name)
        assert tile < 2
        start = block.start_index
        for tri in core.strip_triangles(indices[start:start+block.index_count], block.base_vertex):
            faces.append(tri)
            for i in tri:
                u, v = vb.uv_sets[0][i]
                # The short-goat material centers its mirrored print on
                # the U seam, while the model is centered on U = 0.5.
                if name == "hbear_shortgoat":
                    u = abs(u-.5)
                uv[i] = (round(32768*tile + 64 + (u % 1)*32639), round(128 + (v % 1)*65279))
    assert faces and min(map(min, faces)) >= 0 and max(map(max, faces)) < len(vertices), name
    uv_data.extend(struct.pack("<I", len(uv)))
    for coords in uv:
        uv_data.extend(struct.pack("<HH", *coords))
    first, last = list(tiles.values())[0], list(tiles.values())[-1]
    for i in range(0, len(first), 512):
        uv_data.extend(first[i:i+512])
        uv_data.extend(last[i:i+512])
    return vertices, faces

def add(a, b):
    return tuple(x+y for x, y in zip(a, b))


def diff(a, b):
    return tuple(x-y for x, y in zip(a, b))


def unit(v):
    length = math.hypot(*v)
    return tuple(x/length for x in v)


def dot(a, b):
    return sum(x*y for x, y in zip(a, b))


def transform(m, v):
    return tuple(dot(r, v) for r in m)


def rotate(q):
    # Transpose SR2 row matrices into the Blender importer's column convention.
    x, y, z, w = unit(q)
    return ((1-2*(y*y+z*z), 2*(x*y+z*w), 2*(x*z-y*w)),
            (2*(x*y-z*w), 1-2*(x*x+z*z), 2*(y*z+x*w)),
            (2*(x*z+y*w), 2*(y*z-x*w), 1-2*(x*x+y*y)))


def bake(path, rig):
    anim = an.load_sr2_anim(path)
    if anim.joint_remap:
        raise ValueError(f"{path.name} has a different rig")
    frames = []
    for t in range(anim.end_tock+1):
        points, rotations = [], []
        for i, bone in enumerate(rig[:29]):
            track = anim.tracks[i]
            rot = rotate(an.sample_runtime_quaternion(track, t))
            p = add(bone.rel_translation, an.sample_linear_track(
                track.translations, track.translation_times, t, (0., 0., 0.)))
            if i:
                parent = rotations[bone.parent]
                p = add(points[bone.parent], transform(parent, p))
                rot = [transform(list(zip(*rot)), row) for row in parent]
            points.append(p)
            rotations.append(rot)
        x, _, z = diff(points[4], points[3])
        right = unit((x, 0, z))
        basis = (right, (0, 1, 0), (-right[2], 0, right[0]))
        pairs = [(1, 14), (18, 23), (23, 27), (3, 6), (6, 11),
                 (20, 24), (24, 28), (4, 7), (7, 12)]
        frames.append([transform(basis, unit(diff(points[j], points[i]))) for i, j in pairs])
    return frames


def build(args):
    s1 = archive(args.sr1, True)
    s2 = archive(args.sr2)
    pegs = archive(args.sr2.with_name("pegs.vpp_pc"))
    textures = archive(args.sr2.with_name("textures.vpp_pc"))
    uv_data = bytearray(b"STILUV02")
    rig = an.load_sr2_packed_rig(str(args.rig))["bones"]
    data = bytearray(b"STIL0002")
    for items in (HAIR, BEARD, HAT):
        data.extend(struct.pack("<I", len(items)))
        for name, label in items:
            vertices, faces = model(name, s1, s2, items is BEARD, items is HAT, pegs, textures, uv_data)
            title = ("SR1 " if name.startswith("h") else "SR2 ")+label
            data.extend(struct.pack("<48sII", title.encode(), len(vertices), len(faces)*3))
            for vertex in vertices:
                data.extend(struct.pack("<6f", *vertex))
            for face in faces:
                data.extend(struct.pack("<3I", *face))
            print(title, len(vertices), len(faces))
    clips = ["AUTO_"+action+side+"_Med" for action in ("Entr", "Ext") for side in "LR"]
    clips += ["PML1_BS_SD_"+kind+"_"+suffix for suffix in "ABCD" for kind in ("Comp", "Insult")]
    for name in clips:
        frames = bake(args.anims/(name+".anim_pc"), rig)
        data.extend(struct.pack("<I", len(frames)))
        for frame in frames:
            for direction in frame:
                data.extend(struct.pack("<3f", *direction))
        print(name, len(frames))
    args.output.with_suffix(".tex").write_bytes(uv_data)
    args.output.write_bytes(data)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("sr1", "sr2", "anims", "rig", "mesh-tools", "anim-tools", "output"):
        parser.add_argument("--"+key, type=Path, required=True)
    args = parser.parse_args()
    sys.path.insert(0, str(args.anim_tools))
    import sr2_anim_blender_io as an
    # Load only format modules, avoiding Blender's bpy registration hook.
    package = types.ModuleType("row_mesh")
    package.__path__ = [str(args.mesh_tools)]
    sys.modules["row_mesh"] = package
    from row_mesh import core, sr1_mesh, sr1_io
    from row_mesh.sr1_textures import sr1_peg_v8 as v8, sr2_peg_xbox2 as peg
    build(args)
