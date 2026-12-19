// Four strata per lane. Weight the centre, but measure bright area separately
// so a doorway opens exposure more slowly than it closes on exiting a tunnel.
@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var<storage,read_write> state: vec4<f32>;
@group(0) @binding(2) var<uniform> timing: vec4<f32>;
var<workgroup> samples: array<vec3<f32>,128>;
@compute @workgroup_size(16,8)
fn meter(@builtin(local_invocation_id) id:vec3<u32>, @builtin(local_invocation_index) i:u32) {
    var sums=vec3<f32>(0.);
    for(var j=0u;j<4u;j++){
        let sub=vec2<f32>(f32(j&1u),f32(j>>1u));
        let off=(vec2<f32>(id.xy)*2.+sub+.5)/vec2<f32>(32.,16.)-.5;
        let at=vec2<f32>(.5,.53)+off*vec2<f32>(.9,.76);
        let rgb=textureLoad(scene,vec2<i32>(at*vec2<f32>(textureDimensions(scene))),0).rgb;
        let luma=dot(rgb,vec3<f32>(.2126,.7152,.0722));
        let weight=1./(1.+8.*dot(off,off));
        sums+=vec3<f32>(log2(clamp(luma,.027*.027,.70*.70))*weight,weight,smoothstep(.54*.54,.93*.93,luma));
    }
    samples[i]=sums;
    workgroupBarrier();
    for(var stride=64u;stride>0u;stride>>=1u){
        if i<stride { samples[i]+=samples[i+stride]; }
        workgroupBarrier();
    }
    if i==0u {
        let level=samples[0].x/samples[0].y;
        let bright=samples[0].z/512.;
        let reference=mix(.11,.24,timing.y);
        let ev=clamp((log2(reference*reference)-level)*.36-.32*smoothstep(.045,.4,bright),-.62,.92);
        let prev=select(log2(max(state.x,.5)),ev,timing.z>.5 || state.x<.5);
        let delta=ev-prev;
        let rate=select(3.5+bright*3.,.91,delta>0.);
        let gain=exp2(prev+delta*smoothstep(.016,.10,abs(delta))*(1.-exp(-rate*timing.x)));
        state=vec4<f32>(gain,exp2(level),bright,ev);
    }
}

@group(0) @binding(3) var output_image:texture_storage_2d<rgba16float,write>;

// Approximate the inverse of the material shoulder before filtering. Accumulate
// bright subpixels in linear light so thin lamp filaments survive reduction.
@compute @workgroup_size(8,8)
fn extract_glare(@builtin(global_invocation_id) id:vec3<u32>){
    if any(id.xy>=textureDimensions(output_image)){return;}
    var light=vec3<f32>(0.);
    for(var k=0u;k<16u;k++){
        let p=min(id.xy*4u+vec2<u32>(k%4u,k/4u),textureDimensions(scene)-1u);
        let c=textureLoad(scene,vec2<i32>(p),0).rgb;
        let peak=max(c.r,max(c.g,c.b));
        // Keep saturated signs and lamps bright without giving a broad pale sky
        // the same gain as a filament. The meter measures bright screen area.
        let knee=smoothstep(.69*.69,.98*.98,peak);
        light+=c*(knee/max(.21,1.-.88*peak));
    }
    textureStore(output_image,vec2<i32>(id.xy),vec4<f32>(light/16.,1.));
}

@compute @workgroup_size(8,8)
fn blur_glare(@builtin(global_invocation_id) id:vec3<u32>){
    if any(id.xy>=textureDimensions(output_image)){return;}
    let weights=array<f32,5>(1.,4.,6.,4.,1.);
    var light=vec3<f32>(0.);
    let limit=vec2<i32>(textureDimensions(scene))-1;
    for(var y=0;y<5;y++){
        for(var x=0;x<5;x++){
            let p=clamp(vec2<i32>(id.xy)+vec2<i32>(x,y)-2,vec2<i32>(0),limit);
            light+=textureLoad(scene,p,0).rgb*weights[x]*weights[y];
        }
    }
    textureStore(output_image,vec2<i32>(id.xy),vec4<f32>(light/256.,1.));
}

// The extraction already visits every pixel. Increase density across the
// same six-texel radius instead of enlarging the halo or changing the meter.
const GLARE_RADIUS:i32=2;
// Retain a tight core and scatter a fraction of its energy into a wider skirt.
// The binomial prefilter above suppresses gaps between the wider taps.
// Reuse the extraction target, keeping the two-buffer allocation.
@compute @workgroup_size(8,8)
fn diffuse_glare(@builtin(global_invocation_id) id:vec3<u32>){
    if any(id.xy>=textureDimensions(output_image)){return;}
    let p=vec2<i32>(id.xy);
    let core=textureLoad(scene,p,0).rgb;
    let limit=vec2<i32>(textureDimensions(scene))-1;
    var skirt=vec3<f32>(0.);
    var weight=0.;
    for(var y=-GLARE_RADIUS;y<=GLARE_RADIUS;y++){
        for(var x=-GLARE_RADIUS;x<=GLARE_RADIUS;x++){
            let delta=vec2<i32>(x,y)*(6/GLARE_RADIUS);
            let w=1./(1.+.65*(f32(dot(delta,delta))/9.));
            let q=clamp(p+delta,vec2<i32>(0),limit);
            skirt+=textureLoad(scene,q,0).rgb*w;
            weight+=w;
        }
    }
    textureStore(output_image,p,vec4<f32>(mix(core,skirt/weight,.44),1.));
}
