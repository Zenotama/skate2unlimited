// Meter the centre of the ungraded scene. A clipped geometric mean keeps
// headlights and slivers of sky from dominating a dark underpass.
@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var<storage,read_write> state: vec4<f32>;
@group(0) @binding(2) var<uniform> timing: vec4<f32>;
var<workgroup> samples: array<f32,128>;
@compute @workgroup_size(16,8)
fn meter(@builtin(local_invocation_id) id:vec3<u32>, @builtin(local_invocation_index) i:u32) {
    let uv=(vec2<f32>(id.xy)+.5)/vec2<f32>(16.,8.);
    let at=vec2<f32>(.5,.52)+(uv-.5)*vec2<f32>(.82,.66);
    let rgb=textureLoad(scene,vec2<i32>(at*vec2<f32>(textureDimensions(scene))),0).rgb;
    samples[i]=log2(clamp(dot(rgb,vec3<f32>(.2126,.7152,.0722)),.032,.63));
    workgroupBarrier();
    for(var stride=64u;stride>0u;stride>>=1u){
        if i<stride { samples[i]+=samples[i+stride]; }
        workgroupBarrier();
    }
    if i==0u {
        let level=exp2(samples[0]/128.);
        let day=timing.y;
        let target_gain=clamp(pow(mix(.115,.235,day)/level,.39),.88,1.24);
        let prev=select(state.x,1.,timing.z>.5 || state.x<.5);
        let rate=select(2.85,.94,target_gain>prev);
        let gain=mix(prev,target_gain,1.-exp(-rate*timing.x));
        state=vec4<f32>(gain,level,0.,0.);
    }
}
