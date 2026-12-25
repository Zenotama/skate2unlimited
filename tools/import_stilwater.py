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
def layer(entry, data, old, beard, pattern=False):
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
            if pattern:
                result.extend((light, green))
                continue
            opacity = blue if old else green
            if old and b"dsa" not in entry.name.lower():
                opacity = 255
            if old and stride == 16 and b"feather" in entry.name.lower():
                i = entry.data_offset + stride*((sy//4)*(w//4)+sx//4)
                u, v = data[i:i+2]
                code = int.from_bytes(data[i+2:i+8], "little") >> (3*((sy % 4)*4+sx % 4)) & 7
                scale = 7 if u > v else 5
                if code < 2:
                    opacity = (u, v)[code]
                elif code > scale + 1:
                    opacity = (0, 255)[code-6]
                else:
                    opacity = ((scale+1-code)*u+(code-1)*v)//scale
            if not old and b"_dos" not in entry.name.lower():
                opacity = 255
            # Preserve the thin outer cards while keeping dense roots opaque.
            opacity = min(255, round(opacity*(1.15 if beard else 1.42)))
            result.extend((light, opacity))
    return result


# Tile the native print at each seam before packing. Wrapping only the
# endpoints of a triangle interpolates through unrelated texels.
def split(poly, axis, edge, sign):
    clipped=[]
    for i, v in enumerate(poly):
        prev=poly[i-1]
        a,b=(prev[axis]-edge)*sign,(v[axis]-edge)*sign
        if (a<0)!=(b<0):
            clipped.append(tuple(x+(y-x)*a/(a-b) for x,y in zip(prev,v)))
        if b>=0:
            clipped.append(v)
    return clipped


def tiles_for(triangle, first):
    def span(axis):
        low = math.floor(min(a[axis] for a in triangle))
        return range(low, max(low+1, math.ceil(max(a[axis] for a in triangle))))
    for x in span(first):
        for y in span(first+1):
            poly = triangle
            for axis, edge in ((first,x), (first+1,y)):
                poly = split(split(poly,axis,edge,1),axis,edge+1,-1)
            for k in range(2, len(poly)):
                yield x, y, (poly[0], poly[k-1], poly[k])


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

    source, vertices, uv, unique = vertices, [], [], {}
    def insert(vertex, tile, x, y):
        key=(tile,x,y,vertex)
        if key not in unique:
            unique[key]=len(vertices)
            vertices.append(vertex[:6])
            uv.append((round(32768*tile+64+(vertex[6]-x)*32639), round(128+(vertex[7]-y)*65279)))
        return unique[key]

    # Cards often bridge both cheeks with a single long edge. Split these
    # before projection so the interior follows the lip and brow curvature.
    def emit(tri, tile, x, y, depth=0):
        near = max(abs(v[1]) for v in tri) < .146
        if depth < 8 and (beard or (near and not hat)):
            lengths = [math.dist(tri[i][:3], tri[(i+1) % 3][:3]) for i in range(3)]
            i = lengths.index(max(lengths))
            if lengths[i] > (.008 if beard else .026):
                a, b, c = tri[i], tri[(i+1) % 3], tri[(i+2) % 3]
                mid = tuple((u+v)*.5 for u, v in zip(a, b))
                emit((a, mid, c), tile, x, y, depth+1)
                emit((mid, b, c), tile, x, y, depth+1)
                return
        faces.append(tuple(insert(v, tile, x, y) for v in tri))

    tiles = {}
    for block in part.blocks:
        mat = mesh.materials[block.material_index]
        candidates = [t.lower() for t in mat.texture_names]
        entry = next((e for e in sorted(entries, key=lambda e: b"_dos" not in e.name.lower())
                      if e.name.decode().lower() in candidates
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
            verts = []
            for i in tri:
                u, v = vb.uv_sets[0][i]
                if name == "hbear_shortgoat":
                    u = abs(u-.5)
                verts.append((*source[i],u,v))
            for x, y, triangle in tiles_for(verts, 6):
                emit(triangle, tile, x, y)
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


# The first two groups are garments. Subsequent groups are independent
# placements in the same order as WEAR in skate2-core.
BELTS = [("cmbel_"+key+"_m", label) for key, label in (
    ("usquare01", "Square"), ("urect01", "Rectangle"), ("uoval01", "Oval"),
    ("ucircle01", "Round"), ("urect06", "Rectangle VI"), ("wriveted01", "Riveted"),
    ("ucircle02", "Round II"), ("usquare02", "Large Square"), ("umaero", "Maero"),
    ("uoval02", "Oval II"), ("uoval03", "Oval III"), ("urect05", "Rectangle V"),
    ("urect02", "Rectangle II"), ("urect03", "Rectangle III"))]


def ornaments():
    yield [("chat_pimphat", "Plume"), ("chat_pimphatb", "Classic")]
    yield [("ccoat_pimpcoat_op", color) for color in ("Plum", "Ivory", "Ruby")]
    for i, site in enumerate(("earll", "earlr", "earml", "earmr", "eartl", "eartr",
                              "eyebl", "eyebr", "nosel", "nosem", "noser",
                              "lipbl", "lipbr", "liptl", "liptr", "", "")):
        items = [("p"+site+"_"+key, "SR1 "+label)
                 for key, label in (("stud", "Stud"), ("hoop", "Hoop"), ("u", "Horseshoe"))] if site else []
        side = site[-1:]
        if i < 2:
            items += [("cmpe"+side+"_u"+key, "SR2 "+label) for key, label in
                      (("diamond01", "Diamond"), ("loops01", "Loops"), ("loops02", "Double"), ("loops03", "Triple"))]
        elif i in (6, 7):
            items += [("cmpb"+side+"_u"+key, "SR2 "+label) for key, label in
                      (("balls02", "Balls"), ("diamond01", "Diamond"), ("multi01", "Multi"))]
        elif i in (8, 10):
            items += [("cmpno_u"+key+side+"01", "SR2 "+key.title()) for key in ("stud", "hoop")]
        elif i == 9:
            items += [("cmpno_uhoopm"+key, "SR2 "+label) for key,label in (("sm","Small"),("lg","Large"))]
        elif 11 <= i <= 15:
            items.append(("cmpmo_uhoop"+("lb","rb","lt","rt","mb")[i-11], "SR2 Hoop"))
        elif i == 16:
            items.append(("cmpno_ubridge01", "SR2 Bridge"))
        yield items
    yield BELTS


def garment(key, s1, s2):
    if key.startswith("cm"):
        cpu, gpu = key+".cmesh_pc", key+".g_cmesh_pc"
        a, b = s2(cpu), s2(gpu)
        mesh = core.parse_mesh(cpu, a, gpu, b)
        part = mesh.regular_parts[0]
        geo = part.geometry
        vb = core.decode_vertex_buffer(geo.vertex_buffers[0], a, b)
        indices = struct.unpack_from(f"<{geo.index_count}H",
                                     b if geo.index_storage == "gpu" else a, geo.index_offset)
    else:
        part = sr1_io.read_layout(core, key, s1(key+".cmesh_xbox2")).regular_parts[0]
        vb = part.geometry.vertex_buffers[0].sr1_decoded
        indices = part.geometry.sr1_indices
    vertices, faces = [], []
    for block in part.blocks:
        start = block.start_index
        mapping = {}
        for tri in core.strip_triangles(indices[start:start+block.index_count], block.base_vertex):
            material = min(block.material_index, 2)
            if key.startswith("chat_pimp") and material == 0:
                # A triangle must never interpolate across the crown and brim atlas tiles.
                if max(math.hypot(vb.positions[k][0], vb.positions[k][2]-.022) for k in tri) >= .132:
                    material = 2
            points = [(*vb.positions[k], *vb.uv_sets[0][k]) for k in tri]
            if not key.startswith(("cmbel_", "chat_", "ccoat_")):
                points = [(*p[:3], 0., 0.) for p in points]
            for x, y, triangle in tiles_for(points, 3):
                ids = []
                for px, py, pz, u, v in triangle:
                    vertex = (px, py, pz, min(1., max(0., u-x)), min(1., max(0., v-y)), material)
                    if vertex not in mapping:
                        mapping[vertex] = len(vertices)
                        vertices.append(vertex)
                    ids.append(mapping[vertex])
                if len(set(ids)) == 3:
                    faces.append(tuple(ids))
    assert 0 < len(vertices) <= 65000 and 0 < len(faces) <= 130000, key
    return vertices, faces


def add_clothing(data, surfaces, s1, s2, pegs, textures):
    data.extend(b"FIT2")
    for group in ornaments():
        data.extend(struct.pack("<I", len(group)))
        for key,label in group:
            vertices,faces = garment(key, s1, s2)
            data.extend(struct.pack("<48sII", label.encode(), len(vertices), len(faces)*3))
            for vertex in vertices:
                data.extend(struct.pack("<6f", *vertex))
            for face in faces:
                data.extend(struct.pack("<3I", *face))
    for name, keys in (("chat_pimphat", ("chat_pimpmain_d", "chat_pimpfeather")),
                       ("ccoat_pimpcoat_op", ("ccoat_pimpcoat_det", "ccoat_pimpfluff_d2", "ccoat_pimpcushion_p"))):
        out = v8.convert_sr1_peg_v8(s1(name+".peg_xbox2"))
        for key in keys:
            entry = next(e for e in out.parsed_pc.entries if e.name.lower()==(key+".tga").encode())
            surfaces.extend(layer(entry,out.g_peg_data,True,False))


    shading = bytearray()
    for key, _ in BELTS:
        entries = peg.parse_pc_peg(pegs(key+".peg_pc")).entries
        entry = next((e for e in entries if e.name.lower().endswith(b"_p.tga")
                      or e.name.lower().startswith(b"pat_")), None)
        surfaces.extend(layer(entry, textures(key+".g_peg_pc"), False, False, True)
                        if entry else b"\xff\0"*(256*256))


        cpu, gpu = key+".cmesh_pc", key+".g_cmesh_pc"
        mesh = core.parse_mesh(cpu, s2(cpu), gpu, s2(gpu))
        for slot in (0, 1):
            mat = mesh.materials[min(slot, len(mesh.materials)-1)]
            names = {n.lower().encode() for n in mat.texture_names if "_d" in n.lower()}
            tex = next((e for e in entries if e.name.lower() in names), None)
            if tex is None:
                raise ValueError("missing belt diffuse for "+key)
            shading.extend(layer(tex, textures(key+".g_peg_pc"), False, False)[::2])
    surfaces.extend(shading)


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
    add_clothing(data, uv_data, s1, s2, pegs, textures)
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
