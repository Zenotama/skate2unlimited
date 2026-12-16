// One opaque face. Do not bind the main lighting group here, as that
// group samples this very cube. The alpha channel holds hit distance.
struct Probe { clip: mat4x4<f32>, eye: vec4<f32>, sun: vec4<f32> }
@group(0) @binding(0) var<uniform> probe: Probe;
@group(1) @binding(0) var diffuse: texture_2d<f32>;
@group(1) @binding(1) var repeat_sampler: sampler;
struct Vertex {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) offset: vec3<f32>,
}
@vertex fn vs(@location(0) xyz: vec3<f32>, @location(1) uv: vec2<f32>,
    @location(2) x: vec4<f32>, @location(3) y: vec4<f32>,
    @location(4) z: vec4<f32>, @location(5) p: vec4<f32>) -> Vertex {
    let world = mat4x4<f32>(x,y,z,p) * vec4<f32>(xyz,1.);
    return Vertex(probe.clip * world, uv, world.xyz - probe.eye.xyz);
}
@fragment fn fs(input: Vertex) -> @location(0) vec4<f32> {
    let albedo = textureSampleBias(diffuse,repeat_sampler,input.uv,.45);
    let g = cross(dpdy(input.offset),dpdx(input.offset));
    let n = g * inverseSqrt(max(dot(g,g),1.e-16)) * select(1.,-1.,dot(g,input.offset)>0.);
    let day = smoothstep(-.12,.24,probe.sun.y);
    let direct = max(0.,dot(n,probe.sun.xyz));
    let indirect = mix(vec3<f32>(.05,.075,.138),vec3<f32>(.32,.36,.435),day);
    let fill = indirect * (.86 + .28*n.y);
    let lit = fill + vec3<f32>(1.,.89,.75)*direct*day;
    let d = length(input.offset);
    return vec4<f32>(albedo.rgb*lit,clamp(d/145.,.004,1.));
}
