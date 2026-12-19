// All coordinates refer to the internal scene grid. History contains the
// unwarped, pre-grade result in linear light. Alpha on the scene itself
// remains the current frame's native coverage or bloom mask.
struct Params {
    inverse_clip:mat4x4<f32>,
    previous:mat4x4<f32>,
    projection:vec4<f32>,
    eye:vec4<f32>,
    delta:vec4<f32>,
    sun:vec4<f32>,
    quality:vec4<f32>,
    jitter:vec4<f32>,
    field_size:vec4<f32>,
    mist:vec4<f32>, // density, variation, lamp gain, active shadow tiles
    fixtures:array<vec4<f32>,16>, // world position and combined handoff fade
}
struct World { rows:array<vec4<f32>,3> }
@group(0) @binding(0) var<uniform> p:Params;
@group(0) @binding(1) var depth:texture_depth_2d;
@group(0) @binding(2) var atlas:texture_2d<f32>;
@group(0) @binding(3) var<uniform> world:World;
@group(0) @binding(4) var scene:texture_2d<f32>;
@group(0) @binding(5) var fog:texture_2d<f32>;
@group(0) @binding(6) var history:texture_2d<f32>;
@group(0) @binding(7) var linear_clamp:sampler;
@group(0) @binding(8) var stencil:texture_2d<u32>;
@group(0) @binding(9) var street:texture_depth_2d;

@vertex fn vs(@builtin(vertex_index) i:u32)->@builtin(position) vec4<f32> {
    let uv=vec2<f32>(f32((i<<1u)&2u),f32(i&2u));
    return vec4(uv*2.-1.,0.,1.);
}
fn metric(pixel:vec2<i32>)->f32 {
    var d=textureLoad(depth,pixel,0);
    for(var i=1u;i<1u /*samples*/;i++){
        d=min(d,textureLoad(depth,pixel,i32(i)));
    }
    // A clear depth value denotes sky even with a short camera far plane.
    return select(min(10000.,-p.projection.w/max(1.e-7,p.projection.z-d)),10000.,d>=.999999);
}
fn view_ray(uv:vec2<f32>,shift:vec2<f32>)->vec3<f32> {
    let ndc=uv*vec2(2.,-2.)+vec2(-1.,1.)-shift;
    let q=p.inverse_clip*vec4(ndc,.5,1.);
    // Direction per metre of forward depth. Remove the residual translation
    // of the camera-relative clip before constructing the ray.
    let eye=p.inverse_clip*vec4(0.,0.,p.projection.w,0.);
    return q.xyz-eye.xyz*q.w;
}
fn light_direction()->vec3<f32>{
    return p.sun.xyz*inverseSqrt(max(1.e-6,dot(p.sun.xyz,p.sun.xyz)));
}
fn visibility(at:vec3<f32>)->f32{
    let edge=max(abs(at.x),abs(at.y));
    if edge>=1. || world.rows[2].y>=0. {return 1.;}
    let dims=vec2<i32>(textureDimensions(atlas));
    let uv=at.xy*vec2(.5,-.5)+.5;
    let pixel=clamp(vec2<i32>(uv*vec2<f32>(dims)),vec2(0),dims-1);
    let blocker=textureLoad(atlas,pixel,0).r;
    let blocked=smoothstep(.0003,.002,at.z-blocker);
    return 1.-blocked*(1.-smoothstep(.88,1.,edge));
}
fn shadow_space(v:vec4<f32>)->vec3<f32>{
    return vec3(dot(world.rows[0],v),dot(world.rows[1],v),dot(world.rows[2],v));
}

// Broad, world-locked variations avoid screen-space noise swimming during
// camera motion. Suppress finer detail when the ray steps cannot resolve it.
fn mist_layer(point:vec3<f32>,stride:f32)->f32 {
    if p.mist.y<=0. {return 1.;}
    let a=sin(dot(point,vec3(.042,.072,.023)));
    // Shafts can demand a finer shared grid. Keep the fog tier in
    // control of the spatial frequencies even on that finer grid.
    if p.quality.y<1.5 {return 1.+p.mist.y*.45*a;}
    let b=sin(dot(point,vec3(-.036,.084,.077))+1.4*a);
    if p.quality.y<2.5 {return 1.+p.mist.y*(.45*a+.35*b);}
    let c=sin(dot(point,vec3(.12,-.19,.089))+1.7*b);
    return 1.+p.mist.y*(.45*a+.35*b+.20*c*(1.-smoothstep(6.,16.,stride)));
}

// March just the portion of each downlight in front of the first surface.
// Match local_lights.wgsl and lamp_clip, with a single depth comparison per
// step instead of filtering each sample as a separate surface.
fn lamp_light(ray:vec3<f32>,distance:f32,density:f32)->f32 {
    if p.mist.w<1. || distance<=.4 {return 0.;}
    let elevation=.9*cos((p.field_size.w-12.)*.26179939);
    let power=max(1.-smoothstep(-.09,.20,elevation),.48*smoothstep(.66,.98,p.jitter.w));
    if power<=0. || density<=0. {return 0.;}
    let size=i32(textureDimensions(street).x)/4;
    let n=select(6,12,p.mist.z>1.);
    var sum=0.;
    for(var i=0;i<i32(p.mist.w);i++){
        let light=p.fixtures[i];
        let to_center=light.xyz-p.eye.xyz-vec3(0.,5.,0.);
        let along=dot(to_center,ray);
        if along < -10. || along > distance+10. {continue;}
        let side=to_center-along*ray;
        let chord=100.-dot(side,side);
        if chord<=0. || light.w<=0. {continue;}
        let half_width=sqrt(chord);
        let start=max(0.,along-half_width);
        let end=min(distance,along+half_width);
        if end<=start {continue;}
        let step_size=(end-start)/f32(n);
        let origin=vec2<i32>(i%4,i/4)*size;
        var beam=0.;
        for(var j=0;j<n;j++){
            let t=start+(f32(j)+.5)*step_size;
            let q=ray*t;
            let v=q-(light.xyz-p.eye.xyz);
            let h=-v.y;
            if h<=.4 {continue;}
            let xy=vec2(v.x,-v.z)/(1.9*h);
            let edge=max(abs(xy.x),abs(xy.y));
            if edge>=1. {continue;}
            let pixel=clamp(vec2<i32>((xy*.5+.5)*f32(size)),vec2(0),vec2(size-1));
            let depth_value=textureLoad(street,origin+pixel,0);
            let projected=(18./17.6)*(1.-.4/h);
            let visibility=1.-smoothstep(.0001,.0015,projected-depth_value);
            let falloff=(1.-smoothstep(30.,100.,dot(q-to_center,q-to_center)))
                *(1.-smoothstep(.25,1.,edge))*smoothstep(.4,1.,h);
            if visibility<=0. || falloff<=0. {continue;}
            let medium=mist_layer(p.eye.xyz+q,step_size)*exp(-.028*max(q.y,0.));
            beam+=visibility*falloff*medium*76./(12.+dot(v,v));
        }
        sum+=light.w*step_size*beam*exp(-density*.5*(start+end));
    }
    return sum*density*p.mist.z*power;
}

// Integrate a ground-hugging aerosol layer up to the first opaque
// surface. The light ray uses the city's orthographic shadow texture,
// including occluders outside the current view.
@fragment fn scatter(@builtin(position) pos:vec4<f32>)->@location(0) vec4<f32>{
    let size=vec2<f32>(textureDimensions(depth));
    let pixel=vec2<i32>(pos.xy*size/p.field_size.xy);
    let z=metric(pixel);
    let ray=view_ray((vec2<f32>(pixel)+.5)/size,p.jitter.xy);
    let length_scale=length(ray);
    let distance=min(180.,z*length_scale);
    let direction=ray/max(.0001,length_scale);
    let start=shadow_space(vec4(p.eye.xyz,1.));
    let axis=shadow_space(vec4(direction,0.));
    let step_length=distance/p.quality.x;
    let noise=fract(52.982*fract(dot(floor(pos.xy),vec2(.06711056,.00583715))));

    var direct=0.;
    var transmission=1.;
    let density=.00084*(1.+2.5*p.jitter.w);
    for(var i=0;i<i32(p.quality.x);i++){
        let t=(f32(i)+.25+.5*noise)*step_length;
        let altitude=max(0.,direction.y*t);
        let layer=exp(-.028*altitude)*mist_layer(p.eye.xyz+direction*t,step_length);
        let a=1.-exp(-density*step_length*layer);
        let visible=visibility(start+axis*t);
        direct+=transmission*a*visible;
        transmission*=1.-a;
    }
    // Lighting and optical depth share one low-resolution field.
    let lamp_density=density*p.mist.x;
    return vec4(direct,lamp_light(direction,distance,lamp_density),1.-transmission,z);
}

// Mean transmittance density over a ray segment, stable near the horizon.
fn air_path(slope:f32,distance:f32)->f32 {
    let h=slope*distance;
    return distance*select((1.-exp(-h))/max(h,.0001),1.-.5*h,h<.001);
}

fn scattering(pixel:vec2<i32>,z:f32,near_column:f32)->vec3<f32> {
    if p.quality.x==0. {return vec3(0.);}
    let uv=(vec2<f32>(pixel)+.5)/vec2<f32>(textureDimensions(scene));
    let at=uv*p.field_size.xy-.5;
    let base=vec2<i32>(floor(at));
    var result=vec3(0.);
    var total=0.;
    for(var i=0;i<4;i++){
        let offset=vec2(i%2,i/2);
        let q=clamp(base+offset,vec2(0),vec2<i32>(p.field_size.xy)-1);
        let sample=textureLoad(fog,q,0);
        let weight=1.-abs(vec2<f32>(offset)-fract(at));
        let dz=abs(min(z,200.)-min(sample.w,200.))/max(1.,.08*min(z,200.));
        let w=weight.x*weight.y/(1.+dz*dz);
        result+=w*sample.xyz;
        total+=w;
    }
    // A subpixel gap in foliage can have no matching low-resolution
    // receiver. Reconstruct the clear column there instead of leaking a
    // foreground lamp or leaving a clear fringe around a distant object.
    let opacity=1.-exp(-near_column*.00084*(1.+2.5*p.jitter.w));
    return mix(vec3(.8*opacity,0.,opacity),result/max(.001,total),smoothstep(.005,.16,total));
}
fn atmosphere(pixel:vec2<i32>, z:f32, value:vec3<f32>)->vec3<f32>{
    let uv=(vec2<f32>(pixel)+.5)/vec2<f32>(textureDimensions(scene));
    let ray=view_ray(uv,p.jitter.xy);
    let path_length=z*length(ray);
    let direction=normalize(ray);
    let day=p.sun.w;
    let low_sun=1.-smoothstep(.07,.52,p.sun.y);
    let forward=pow(max(0.,dot(direction,light_direction())),6.);
    let dust=mix(vec3(.43,.58,.81),vec3(.70,.42,.30),low_sun*(.35+.65*forward));
    let ambient=mix(vec3(.034,.052,.122),dust,day);
    let sunlight=mix(vec3(1.,.84,.58),vec3(1.,.35,.11),low_sun);
    let slope=max(direction.y,0.)*.028;
    let s=scattering(pixel,z,air_path(slope,min(path_length,180.)));
    let cosine=max(0.,dot(direction,light_direction()));
    let phase=.13+.44*pow(cosine,5.)+3.8*pow(cosine,28.);
    let clear=1.-p.jitter.w;
    let shafts=s.x*phase*day*clear*clear*.5*p.quality.z*sunlight;
    // Keep the high-altitude skyline distinguishable from sky at midday.
    // Both are in linear scene units before the exposure and grade passes.
    let scatter=ambient*mix(1.,.72,day)*mix(1.,.65,p.jitter.w);
    // Sky and distant objects continue through the same height layer.
    // Use a smooth tail instead of giving every remote building the
    // same optical depth past a hard cap.
    let far_length=1650.*(1.-exp(-max(0.,path_length-180.)/1650.));
    let column=exp(-180.*slope)*air_path(slope,far_length);
    let optical_depth=column*.00084*(1.+2.5*p.jitter.w);
    // Sample count controls precision. Extinction depends on density alone.
    let volume=p.mist.x;
    let remote=mix(value,scatter,1.-exp(-volume*optical_depth));
    let opacity=1.-pow(max(.00001,1.-s.z),volume);
    let lit=remote*(1.-opacity)+scatter*(.52+.48*s.x/max(.00001,s.z))*opacity;
    // A lighter, independent distance tint. Thin at the zenith to keep
    // the sky gradient, stars and solar disc visible.
    let aerial=(1.-exp(-max(path_length-25.,0.)*.0019))*p.quality.w*.085
        *exp(-4.*abs(direction.y));
    let result=max(vec3(0.),mix(lit,scatter,aerial)+shafts+s.y*vec3(1.,.705,.4));
    // Fade in behind the skater, especially at silhouettes where low-res
    // volume samples may have come from a much more distant receiver.
    return mix(value,result,smoothstep(2.,12.,path_length));
}
fn colour(pixel:vec2<i32>,z:f32)->vec4<f32>{
    let src=textureLoad(scene,pixel,0);
    let light=atmosphere(pixel,z,src.rgb);
    return vec4(scene_tone(light,p.eye.w>.5),src.a);
}
@fragment fn spatial(@builtin(position) pos:vec4<f32>)->@location(0) vec4<f32>{
    let pixel=vec2<i32>(pos.xy);
    return colour(pixel,metric(pixel));
}

// Clip the history to this pixel's neighbourhood. Work in YCoCg so
// saturated moving signs cannot leave coloured trails in grey pavement.
fn opponent(c:vec3<f32>)->vec3<f32>{
    return vec3(.25*c.r+.5*c.g+.25*c.b,.5*(c.r-c.b),.5*c.g-.25*(c.r+c.b));
}
fn rgb(c:vec3<f32>)->vec3<f32>{
    return vec3(c.x+c.y-c.z,c.x+c.z,c.x-c.y-c.z);
}
fn accumulate(pixel:vec2<i32>,z:f32,now:vec3<f32>)->vec3<f32>{
    if p.delta.w==0. {return now;}
    let dim=vec2<i32>(textureDimensions(scene));
    let size=vec2<f32>(dim);
    let uv=(vec2<f32>(pixel)+.5)/size;
    // Both the history grid and the output grid are centred. Reproject
    // their centres so a stationary camera never resamples history.
    let ray=view_ray(uv,vec2(0.));
    let previous=p.previous*vec4(ray*z+p.delta.xyz,1.);
    if previous.w<=.001 {return now;}
    let coord=previous.xy/previous.w*vec2(.5,-.5)+.5;
    let margin=.5/size;
    if any(coord<margin) || any(coord>1.-margin) {return now;}
    let old=textureSampleLevel(history,linear_clamp,coord,0.);
    let error=abs(old.a-previous.w)/max(.035,previous.w*.018);
    if error>=1. {return now;}
    let center=opponent(now);
    var lo=center;
    var hi=center;
    var sum=center;
    var square=center*center;
    let high=p.jitter.z>1.;
    let n=select(4,8,high);
    let offsets=array<vec2<i32>,8>(vec2(-1,0),vec2(1,0),vec2(0,-1),vec2(0,1),
        vec2(-1,-1),vec2(1,-1),vec2(-1,1),vec2(1,1));
    let raw=textureLoad(scene,pixel,0).rgb;
    let correction=now-scene_tone(raw,p.eye.w>.5);
    for(var i=0;i<n;i++){
        let q=clamp(pixel+offsets[i],vec2(0),dim-1);
        let v=opponent(max(vec3(0.),scene_tone(textureLoad(scene,q,0).rgb,p.eye.w>.5)+correction));
        lo=min(lo,v); hi=max(hi,v);
        sum+=v; square+=v*v;
    }
    if high {
        let mean=sum/9.;
        let extent=1.35*sqrt(max(vec3(0.),square/9.-mean*mean));
        lo=max(lo,mean-extent);
        hi=min(hi,mean+extent);
    }
    let prior=opponent(old.rgb);
    let bounded=clamp(prior,lo,hi);
    let reactive=abs(center.x-prior.x)/max(.035,max(center.x,prior.x));
    let speed=length((coord-uv)*size);
    let trust=select(.79,.89,high)*(1.-smoothstep(.18,.95,error))
        *(1.-.85*smoothstep(.18,.74,reactive))*(1.-.7*smoothstep(4.,65.,speed));
    return mix(now,max(vec3(0.),rgb(bounded)),trust);
}
struct Pair { @location(0) light:vec4<f32>, @location(1) saved:vec4<f32> }
@fragment fn temporal(@builtin(position) pos:vec4<f32>)->Pair {
    let pixel=vec2<i32>(pos.xy);
    let z=metric(pixel);
    let current=colour(pixel,z);
    var actor=false;
    for(var i=0u;i<1u /*samples*/;i++){
        actor=actor || textureLoad(stencil,pixel,i32(i)).r==255u;
    }
    // The skinned character has no per-vertex velocities. Negative depth
    // rejects that pixel again on the frame where it uncovers the ground.
    var result=current.rgb;
    if !actor {result=accumulate(pixel,z,result);}
    return Pair(vec4(result,current.a),vec4(result,select(z,-z,actor)));
}
