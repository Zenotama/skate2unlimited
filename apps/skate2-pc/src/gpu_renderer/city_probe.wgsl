// All receivers use the main view's light bins and the current street atlas.
// Inputs contain no sampled view of this cube.
struct Probe {
    clip: mat4x4<f32>, view_position: vec4<f32>, solar: vec4<f32>,
    lamps:array<vec4<f32>,256>, light_grid:array<vec4<u32>,576>,
    animation_time:vec4<f32>,
}
@group(0) @binding(0) var<uniform> globals: Probe;
@group(0) @binding(1) var street_depth:texture_depth_2d;
fn street_tile_size()->i32 {return i32(textureDimensions(street_depth).x)/4;}
fn street_fetch(pixel:vec2<i32>)->f32 {return textureLoad(street_depth,pixel,0);}
@group(1) @binding(0) var diffuse: texture_2d<f32>;
struct Vertex {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) offset: vec3<f32>,
}
fn project(p:vec3<f32>,uv:vec2<f32>)->Vertex {
    let clip=globals.clip*vec4<f32>(p+globals.view_position.xyz,1.);
    return Vertex(clip,uv,p);
}
fn shade(input:Vertex,albedo:vec3<f32>)->vec4<f32> {
    let g=cross(dpdy(input.offset),dpdx(input.offset));
    let n=g*inverseSqrt(max(dot(g,g),1.e-16))*select(1.,-1.,dot(g,input.offset)>0.);
    let day=select(1.,smoothstep(-.12,.24,globals.solar.y),globals.solar.w>0.);
    let direct=max(0.,dot(n,globals.solar.xyz));
    let indirect=mix(vec3<f32>(.05,.075,.138),vec3<f32>(.32,.36,.435),day);
    let lit=indirect*(.86+.28*n.y)+vec3<f32>(1.,.89,.75)*direct*day;
    let world=input.offset+globals.view_position.xyz;
    var local=vec3<f32>(0.);
    if globals.solar.w>0. {local=artificial_light(world,n,albedo);}
    return vec4<f32>(albedo*lit+local,clamp(length(input.offset)/145.,.004,1.));
}
