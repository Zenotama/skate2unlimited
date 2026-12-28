struct View {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat) palette: u32,
}

@vertex fn vs(@builtin(vertex_index) i: u32, @builtin(instance_index) palette: u32) -> View {
    let xy = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return View(vec4f(xy * 2.0 - 1.0, 0.0, 1.0), xy, palette);
}

@fragment fn fs(v: View) -> @location(0) vec4f {
    var base = vec3f(0.012, 0.019, 0.034);
    var key = vec3f(0.18, 0.24, 0.32);
    var rim = vec3f(0.08, 0.12, 0.17);
    switch v.palette {
        case 3u: {
            base = vec3f(0.32, 0.34, 0.37);
            key = vec3f(0.76, 0.73, 0.68);
            rim = vec3f(0.55, 0.57, 0.60);
        }
        case 4u: {
            base = vec3f(0.047, 0.009, 0.028);
            key = vec3f(0.88, 0.27, 0.075);
            rim = vec3f(0.26, 0.023, 0.07);
        }
        case 5u: {
            base = vec3f(0.002, 0.022, 0.051);
            key = vec3f(0.03, 0.55, 0.44);
            rim = vec3f(0.047, 0.12, 0.38);
        }
        default: {}
    }
    let p = v.uv - vec2f(0.55, 0.49);
    let spot = p * vec2f(1.6, 1.15);
    let fill = p + vec2f(0.37, -0.14);
    let wall = base + key * exp(-3.9 * dot(spot, spot)) + rim * exp(-6.0 * dot(fill, fill));
    let floor_color = base + (key + rim) * (0.10 + 0.27 * exp(-7.0*p.x*p.x));
    let grain = fract(52.982 * fract(dot(v.position.xy, vec2f(0.06711, 0.00584))));
    let color = mix(floor_color, wall, smoothstep(0.07, 0.34, v.uv.y));
    return vec4f(color * (0.993 + grain * 0.014), 1.0);
}
