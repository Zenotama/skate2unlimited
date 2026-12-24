// Occluded light sources, drawn in the scene pass before the lens and HUD.
struct LampView {
    clip:mat4x4<f32>,
    @size(64) eye:vec4<f32>,
    @size(336) environment:vec4<f32>,
    solar:vec4<f32>,
    // Skip the local grid and mark buffers after the nearby sources.
    @size(20000) lamps:array<vec4<f32>,256>,
    distant:array<vec4<f32>,384>,
}
@group(0) @binding(0) var<uniform> frame:LampView;
struct Vertex {
    @builtin(position) clip:vec4<f32>,
    @location(0) uv:vec2<f32>,
    @location(1) tint:vec3<f32>,
}
@vertex fn vs(@builtin(vertex_index) id:u32,@builtin(instance_index) index:u32)->Vertex {
    var lamp:vec4<f32>;
    var axis:vec4<f32>;
    if index>=128u {
        let fixture=frame.distant[index-128u];
        lamp=vec4<f32>(fixture.xyz,select(0.,3.,fixture.w>0.));
        axis=vec4<f32>(fixture.w,-1.,0.,18.);
    } else {
        lamp=frame.lamps[index*2u];
        axis=frame.lamps[index*2u+1u];
    }
    let ray=lamp.xyz-frame.eye.xyz;
    let dist=length(ray);
    let car=lamp.w==1.;
    let night=1.-smoothstep(-.09,.20,frame.solar.y);
    if lamp.w==0. || night<=0. || dist<.15 {
        return Vertex(vec4<f32>(0.,0.,-1.,1.),vec2<f32>(0.),vec3<f32>(0.));
    }
    let facing=dot(-ray/dist,axis.xyz);
    let reach=92.*(1.+2.*frame.environment.z);
    let gain=select(axis.x,smoothstep(.04,.87,facing)*(1.-smoothstep(.70*reach,reach,dist)),car);
    let uv=array<vec2<f32>,6>(vec2<f32>(-1.,-1.),vec2<f32>(1.,-1.),vec2<f32>(-1.,1.),
        vec2<f32>(-1.,1.),vec2<f32>(1.,-1.),vec2<f32>(1.,1.))[id];
    // Pull just clear of the lens cover, leaving intervening geometry opaque.
    let centre=frame.clip*vec4<f32>(ray*(1.-min(.18,select(.24,.09,car)/dist)),1.);
    let f=vec2<f32>(length(vec3<f32>(frame.clip[0].x,frame.clip[1].x,frame.clip[2].x)),
        length(vec3<f32>(frame.clip[0].y,frame.clip[1].y,frame.clip[2].y)));
    let extent=select(1.22,.67,car)+(.007+.003*smoothstep(150.,350.,dist))*dist;
    let tint=select(vec3<f32>(1.,.708,.385),vec3<f32>(1.,.944,.79),car);
    let power=select(gain,0.,lamp.w==2.);
    return Vertex(centre+vec4<f32>(uv*f*extent,0.,0.),uv,tint*tint*(night*power*(1.+.6*smoothstep(150.,350.,dist))));
}
@fragment fn fs(v:Vertex)->@location(0) vec4<f32>{
    let r2=dot(v.uv,v.uv);
    // Tight lens core with a wider, lower-energy halo in the same
    // depth-tested billboard, so solid scenery still occludes the lamp.
    let power=(.71*exp(-r2*162.)+.13*exp(-r2*21.)+.036*exp(-r2*4.2))*(1.-smoothstep(.52,1.,r2));
    return vec4<f32>(power*v.tint,0.);
}