struct SnowFrame {
    clip: mat4x4<f32>,
    camera: vec4<f32>,
    right: vec4<f32>,
    up: vec4<f32>,
    forward: vec4<f32>,
    cover: vec4<f32>,
    ice: vec4<f32>,
    time: vec4<f32>,
}
@group(0) @binding(0) var<uniform> snow: SnowFrame;
@group(0) @binding(1) var scene_depth: DEPTH_TYPE;
@group(0) @binding(2) var scene_colour: texture_2d<f32>;
@group(0) @binding(3) var scene_stencil: STENCIL_TYPE;
@group(0) @binding(4) var<storage, read> cover_cells: array<vec2<f32>>;
@group(0) @binding(5) var tracks: texture_2d_array<f32>;
@group(0) @binding(6) var<storage, read> track_keys: array<vec2<i32>>;
@group(0) @binding(7) var<storage, read> frozen_cells: array<vec2<f32>>;

const COVER_SIZE: i32 = 225;
const TRACK_LIFE: f32 = 38.0;

fn hash(seed: u32) -> f32 {
    var v = seed ^ (seed >> 16u);
    v = v * 0x7feb352du;
    v = (v ^ (v >> 15u)) * 0x846ca68bu;
    return f32((v ^ (v >> 16u)) >> 8u) / 16777216.0;
}

fn lattice(cell: vec2<i32>) -> u32 {
    return bitcast<u32>(cell.x) * 25165843u ^ bitcast<u32>(cell.y) * 1610612741u;
}

fn cover_at(xz: vec2<f32>) -> vec2<f32> {
    let cell = vec2<i32>(round((xz - snow.cover.xy) / max(snow.cover.z, 0.1)));
    if snow.cover.w < 0.5 || any(cell < vec2<i32>(0)) || any(cell >= vec2<i32>(COVER_SIZE)) {
        return vec2<f32>(-1000000.0);
    }
    return cover_cells[u32(cell.x + cell.y * COVER_SIZE)];
}

// Keep exposed ramps and kerbs continuous across neighbouring coverage columns.
// Evaluate heights separately so interpolation does not create a false surface between levels.
fn exposed_column(cell: vec2<i32>, height: f32) -> f32 {
    if snow.cover.w < 0.5 || any(cell < vec2<i32>(0)) || any(cell >= vec2<i32>(COVER_SIZE)) {
        return 0.0;
    }
    let column = cover_cells[u32(cell.x + cell.y * COVER_SIZE)];
    let shade = 1.0 - smoothstep(0.20, 0.58, column.y - height);
    return shade * (1.0 - smoothstep(0.45, 1.25, abs(height - column.x)));
}

fn exposed_snow(world: vec3<f32>) -> f32 {
    let grid = (world.xz - snow.cover.xy) / max(snow.cover.z, 0.1);
    let cell = vec2<i32>(floor(grid));
    let f = fract(grid);
    let x = vec2<i32>(1, 0);
    let z = vec2<i32>(0, 1);
    let a = mix(exposed_column(cell, world.y), exposed_column(cell + x, world.y), f.x);
    let b = mix(exposed_column(cell + z, world.y), exposed_column(cell + x + z, world.y), f.x);
    let half_span = 0.5 * f32(COVER_SIZE - 1);
    let distance = abs(grid - vec2<f32>(half_span));
    let edge = 1.0 - smoothstep(half_span - 14.0, half_span - 2.0, max(distance.x, distance.y));
    return smoothstep(0.08, 0.71, mix(a, b, f.y)) * edge;
}

// The rain grid supplies water levels at half-metre intervals. Interpolate
// coverage independently of those levels, so an ice margin follows the shore.
fn pond_at(xz: vec2<f32>) -> vec3<f32> {
    let size = i32(snow.ice.w);
    let grid = (xz - snow.ice.xy) / max(snow.ice.z, 0.1);
    let cell = vec2<i32>(floor(grid));
    if size < 2 || any(cell < vec2<i32>(0)) || any(cell >= vec2<i32>(size - 1)) {
        return vec3<f32>(0.0);
    }
    let f = fract(grid);
    let weights = vec4<f32>((1.0-f.x)*(1.0-f.y), f.x*(1.0-f.y), (1.0-f.x)*f.y, f.x*f.y);
    let origin = cell.x + cell.y * size;
    let indices = vec4<i32>(origin, origin + 1, origin + size, origin + size + 1);
    var coverage = 0.0;
    var levels = vec2<f32>(0.0);
    for (var corner = 0u; corner < 4u; corner++) {
        let point = frozen_cells[indices[corner]];
        if point.x > point.y + 0.006 {
            levels += point * weights[corner];
            coverage += weights[corner];
        }
    }
    return vec3<f32>(levels / max(0.001, coverage), coverage);
}

// Palette values are authored in display space. Depth, coverage and
// opacity remain scalar weights for linear-light mixing.
fn snow_swatch(c:vec3<f32>)->vec3<f32> {return c*c;}
fn frozen_pond(world: vec3<f32>, relative: vec3<f32>, base: vec3<f32>) -> vec4<f32> {
    let water = pond_at(world.xz);
    if water.z < 0.32 || world.y > water.x + 0.005 || world.y < water.y - 0.27 {
        return vec4<f32>(0.);
    }
    if relative.y > -0.0001 { return vec4<f32>(0.); }
    let travel = (water.x - snow.camera.y) / relative.y;
    if travel < 0.0 || travel > 1.0 { return vec4<f32>(0.); }
    let surface = snow.camera.xyz + relative * travel;
    let neighbour = pond_at(surface.xz);
    if abs(neighbour.x - water.x) > 0.04 || neighbour.z < 0.32 {
        return vec4<f32>(0.);
    }
    let grain = hash(lattice(vec2<i32>(floor(surface.xz * 19.0))));
    let frost = 0.51 + 0.11 * sin(surface.x * 5.0 + surface.z * 7.0) + 0.08 * grain;
    let ice = mix(base, snow_swatch(vec3<f32>(0.38, 0.57, 0.70)), frost);
    let shore = smoothstep(0.33, 0.80, min(water.z, neighbour.z));
    return vec4<f32>(ice, shore);
}

fn unproject(pixel: vec2<f32>, depth: f32) -> vec3<f32> {
    let ndc = vec3<f32>(pixel / vec2<f32>(textureDimensions(scene_depth)) * vec2<f32>(2., -2.) + vec2<f32>(-1., 1.), depth);
    let m = transpose(snow.clip);
    let a = m[0] - ndc.x * m[3];
    let b = m[1] - ndc.y * m[3];
    let c = m[2] - ndc.z * m[3];
    let bc = cross(b.xyz, c.xyz);
    let ca = cross(c.xyz, a.xyz);
    let ab = cross(a.xyz, b.xyz);
    return (-a.w * bc - b.w * ca - c.w * ab) / dot(a.xyz, bc);
}

fn track_sample(texel: vec2<i32>, height: f32) -> f32 {
    let tile_size = i32(textureDimensions(tracks, 0).x);
    let key = vec2<i32>(floor(vec2<f32>(texel) / f32(tile_size)));
    let wrapped = (key % vec2<i32>(8) + vec2<i32>(8)) % vec2<i32>(8);
    let layer = wrapped.x + wrapped.y * 8;
    if any(track_keys[layer] != key) {
        return 0.0;
    }
    let xy = texel - key * tile_size;
    let sample = textureLoad(tracks, xy, layer, 0).xy;
    let alignment = 1.0 - smoothstep(0.20, 0.42, abs(sample.x - height));
    return clamp((sample.y - snow.time.x) / TRACK_LIFE, 0.0, 1.0) * alignment;
}

fn compaction(world: vec3<f32>) -> vec2<f32> {
    let texel = world.xz * (f32(textureDimensions(tracks, 0).x) / 4.0) - vec2<f32>(0.5);
    let cell = vec2<i32>(floor(texel));
    let f = fract(texel);
    let a = track_sample(cell, world.y);
    let b = track_sample(cell + vec2<i32>(1, 0), world.y);
    let c = track_sample(cell + vec2<i32>(0, 1), world.y);
    let d = track_sample(cell + vec2<i32>(1, 1), world.y);
    let depth = mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
    let light = mix(b - a, d - c, f.y) * 0.65 + mix(c - a, d - b, f.x) * 0.35;
    return vec2<f32>(depth, light);
}

fn cloud_noise(point: vec2<f32>) -> f32 {
    let cell = vec2<i32>(floor(point));
    let fraction = smoothstep(vec2<f32>(0.0), vec2<f32>(1.0), fract(point));
    let near = mix(hash(lattice(cell)), hash(lattice(cell + vec2<i32>(1, 0))), fraction.x);
    let far = mix(hash(lattice(cell + vec2<i32>(0, 1))), hash(lattice(cell + vec2<i32>(1, 1))), fraction.x);
    return mix(near, far, fraction.y);
}

fn winter_sky(direction: vec3<f32>, native: vec3<f32>) -> vec3<f32> {
    let elevation = max(direction.y, 0.0);
    let clouds_uv = direction.xz * 6.0 / (elevation + 0.45) + vec2<f32>(snow.time.x * 0.015, 0.0);
    let clouds = 0.72 * cloud_noise(clouds_uv) + 0.28 * cloud_noise(clouds_uv * 2.8);
    let ceiling = mix(snow_swatch(vec3<f32>(0.43, 0.48, 0.55)), snow_swatch(vec3<f32>(0.69, 0.72, 0.76)), clouds);
    let deck = mix(snow_swatch(vec3<f32>(0.68, 0.72, 0.76)), ceiling, smoothstep(0.0, 0.52, elevation));
    return mix(deck, native, mix(.09,.47,snow.time.z));
}

@vertex fn surface_vs(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let xy = array<vec2<f32>, 3>(vec2<f32>(-1., -1.), vec2<f32>(3., -1.), vec2<f32>(-1., 3.));
    return vec4<f32>(xy[index], 0.0, 1.0);
}

@fragment fn surface_fs(@builtin(position) pixel: vec4<f32>) -> @location(0) vec4<f32> {
    let p = vec2<i32>(pixel.xy);
    let original = textureLoad(scene_colour, p, 0);
    var depth = 0.0;
    var sky = 0.0;
    var character = 0u;
    for (var i = 0u; i < SNOW_SAMPLES; i++) {
        let value = textureLoad(scene_depth, p, i32(i));
        depth += value;
        sky += select(0.0, 1.0, value >= 0.9999999);
        character = max(character, textureLoad(scene_stencil, p, i32(i)).x);
    }
    depth /= f32(SNOW_SAMPLES);
    let relative = unproject(pixel.xy, min(depth, 0.9999998));
    let world = relative + snow.camera.xyz;
    let normal = cross(dpdx(relative), dpdy(relative));
    let upward = abs(normal.y) / max(length(normal), 1.e-8);
    let brightness = dot(original.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    if sky >= f32(SNOW_SAMPLES) {
        return vec4<f32>(winter_sky(normalize(relative), original.rgb), original.a);
    }
    if sky > 0.0 || character != 0u {
        return original;
    }
    let ice = frozen_pond(world, relative, original.rgb);
    if ice.a > 0.0 { return vec4<f32>(mix(original.rgb, ice.rgb, ice.a), original.a); }

    let column = cover_at(world.xz);
    var base = original.rgb;
    if column.y <= world.y + 0.35 {
        let cooled = mix(original.rgb, vec3<f32>(brightness), 0.24) * vec3<f32>(0.93, 0.99, 1.09);
        let haze = smoothstep(40.0, 200.0, length(relative)) * 0.16;
        base = mix(cooled, snow_swatch(vec3<f32>(0.62, 0.67, 0.73)), haze);
    }
    // Retain wall texture under frost. Snow collects on shelves first.
    if column.y<=world.y+.35 && upward<.69 {
        let crystals=cloud_noise(world.xz*9.7+vec2<f32>(world.y));
        let frost=smoothstep(.40,.97,crystals)*snow.time.y*smoothstep(.04,.55,upward);
        base=mix(base,snow_swatch(vec3<f32>(.70,.79,.86))*(.52+brightness*.55),frost*.39);
    }
    if upward < 0.38 {
        return vec4<f32>(base, original.a);
    }
    let accumulated = smoothstep(0., 1., snow.time.y);
    let slope = smoothstep(0.38, 0.75, upward);
    let grain = mix(hash(lattice(vec2<i32>(floor(world.xz * 39.0)))),0.5,smoothstep(3.,15.,length(relative)));
    let drift = cloud_noise(world.xz * 0.72);
    let build = clamp(accumulated * 1.29 - (0.13 * drift + 0.04 * grain), 0.0, 1.0);
    let blanket = exposed_snow(world) * slope * build;
    if blanket < 0.005 {
        return vec4<f32>(base, original.a);
    }
    var rut = vec2<f32>(0.0);
    if length(world.xz - snow.camera.xz) < 44.0 {
        rut = compaction(world);
    }
    let ripples = cloud_noise(world.xz * 4.0 + vec2<f32>(drift * 1.8));
    // The original powder ramp was tuned against post-curve display
    // brightness. Evaluate only its scalar control there, then lift the
    // resulting swatch back to radiance before mixing tracks and coverage.
    let dynamic = snow.time.z > .5;
    let reference = sqrt(scene_tone(original.rgb, dynamic));
    let shade = dot(reference, vec3<f32>(0.2126, 0.7152, 0.0722));
    let snow_light = clamp(0.49 + sqrt(shade) * 0.49 + (grain - 0.5) * 0.035
        + (ripples - 0.5) * accumulated * 0.085 - rut.y * 0.21, 0., 1.0);
    let powder_light = mix(snow_light, .22 + .42 * snow_light + .12 * saturate(shade), snow.time.z);
    let powder = scene_from_palette(snow_swatch(vec3<f32>(0.91, 0.96, 1.0) * powder_light), dynamic);
    let packed = mix(powder * vec3<f32>(0.67, 0.76, 0.87), base * vec3<f32>(0.85, 0.91, 1.05), 0.44);
    let colour = mix(base, mix(powder, packed, rut.x), blanket);
    return vec4<f32>(colour, original.a);
}

struct Flake {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) opacity: f32,
}

@vertex fn flake_vs(@builtin(vertex_index) corner: u32, @builtin(instance_index) instance: u32) -> Flake {
    let cells = instance / 14u;
    let local = vec2<i32>(i32(cells % 17u), i32(cells / 17u)) - vec2<i32>(8);
    let cell = vec2<i32>(floor(snow.camera.xz / 4.0)) + local;
    let seed = lattice(cell) + (instance % 14u) * 8731u;
    let clock = snow.time.x;
    let drift = vec2<f32>(sin(clock * 0.74 + hash(seed + 4u) * 6.28), cos(clock * 0.51 + hash(seed + 9u) * 6.28));
    let xz = (vec2<f32>(cell) + vec2<f32>(hash(seed + 1u), hash(seed + 2u))) * 4.0 + drift * 0.45;
    let fall = 0.65 + hash(seed + 5u) * 0.95;
    let y = snow.camera.y - 4.0 + 15.0 * fract(hash(seed + 3u) - (clock * fall + snow.camera.y - 4.0) / 15.0);
    let origin = vec3<f32>(xz.x, y, xz.y);
    let column = cover_at(xz);
    let relative = origin - snow.camera.xyz;
    let distance = length(relative);
    let air = smoothstep(max(column.x, column.y) - 0.02, max(column.x, column.y) + 0.31, y);
    let opacity = air * smoothstep(0.38, 1.6, distance) * (1.0 - smoothstep(23., 34., distance))
        * smoothstep(-4., -2.8, relative.y) * (1.0 - smoothstep(9.5, 11., relative.y));
    let uv = array<vec2<f32>, 6>(vec2<f32>(-1., -1.), vec2<f32>(1., -1.), vec2<f32>(1., 1.),
        vec2<f32>(-1., -1.), vec2<f32>(1., 1.), vec2<f32>(-1., 1.))[corner];
    let size = 0.017 + 0.020 * hash(seed + 7u);
    let quad = relative + size * (uv.x * snow.right.xyz + uv.y * snow.up.xyz);
    return Flake(snow.clip * vec4<f32>(quad, 1.), uv, opacity * (0.34 + 0.59 * hash(seed + 8u)));
}

@fragment fn flake_fs(input: Flake) -> @location(0) vec4<f32> {
    let p = vec2<i32>(input.clip.xy);
    var depth = 1.0;
    for (var i = 0u; i < SNOW_SAMPLES; i++) {
        depth = min(depth, textureLoad(scene_depth, p, i32(i)));
    }
    if input.clip.z > depth || input.opacity < 0.005 {
        discard;
    }
    let shape = 1.0 - smoothstep(0.12, 1.0, length(input.uv));
    return vec4<f32>(snow_swatch(vec3<f32>(0.86, 0.92, 1.0)), shape * input.opacity);
}
