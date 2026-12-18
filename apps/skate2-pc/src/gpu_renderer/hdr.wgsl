// Linear scRGB swapchain. Windows maps 1.0 to 80 nits.
// Composite RGB is the ordinary display image. One minus alpha carries
// the scene's highlight energy after HUD coverage and fades.
@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var<uniform> levels: vec4<f32>;

@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(uv * 2. - 1., 0., 1.);
}

@fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    let pixel = textureLoad(image, vec2<i32>(p.xy), 0);
    let c = pixel.rgb;
    let linear = select(pow((c + .055) / 1.055, vec3<f32>(2.4)), c / 12.92, c <= vec3<f32>(.04045));
    let peak = max(linear.r, max(linear.g, linear.b));
    // Preserve hue and roll off with the vignette. Never relight faded blacks.
    let boost = (1. - pixel.a) * smoothstep(.12, .79, peak);
    let nits = linear * (levels.x + (levels.y - levels.x) * boost / max(.001, peak));
    return vec4<f32>(min(nits, vec3<f32>(levels.y)) / 80., 1.);
}
