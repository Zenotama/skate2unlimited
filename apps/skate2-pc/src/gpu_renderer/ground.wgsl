// Depth and view positions use positive forward Z, positive screen-down Y.
struct Camera {
    projection: vec4<f32>,
    light: vec4<f32>,
    quality: vec4<u32>,
}
@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var depth: texture_depth_2d;
@group(0) @binding(3) var resolved: texture_2d<f32>;
@group(0) @binding(2) var field: texture_2d<f32>;

@vertex fn vs(@builtin(vertex_index) i:u32) -> @builtin(position) vec4<f32> {
    let xy=vec2<f32>(f32(i&1u),f32(i>>1u));
    return vec4(xy*4.-1.,0.,1.);
}
fn source_z(p:vec2<i32>) -> f32 {
    var d=textureLoad(depth,p,0);
    for(var i=1u;i<1u /*samples*/;i++){
        d=min(d,textureLoad(depth,p,i32(i)));
    }
    let proj=camera.projection;
    return select(-proj.w/max(1e-6,proj.z-d),10000.,d>=.999999);
}
// The MSAA variant stores the nearest visible surface in metres once.
// Single-sample draws read depth directly without allocating a copy.
@fragment fn resolve(@builtin(position) at:vec4<f32>)->@location(0) f32 {
    return source_z(vec2<i32>(at.xy));
}
fn linear_z(p:vec2<i32>)->f32 {
    return source_z(p);
}
fn position(p:vec2<i32>,size:vec2<i32>)->vec3<f32>{
    let xy=((vec2<f32>(p)+.5)/vec2<f32>(size)*2.-1.)/camera.projection.xy;
    return vec3(xy,1.)*linear_z(clamp(p,vec2(0),size-1));
}
fn derivative(a:vec3<f32>,b:vec3<f32>)->vec3<f32>{
    return select(a,b,abs(b.z)<abs(a.z));
}
// Cosine-weighted visible arc of a projected surface normal on one
// side of a GTAO slice. Integrate only the hemisphere above the tangent.
fn arc(h:f32,n:f32)->f32{
    return .25*(cos(n)+2.*h*sin(n)-cos(2.*h-n));
}
fn horizon(p:vec2<i32>,size:vec2<i32>,c:vec3<f32>,v:vec3<f32>,n:vec3<f32>,pixels:vec2<f32>)->f32{
    let slices=camera.quality.x;
    let steps=slices+1u;
    var obscured=0.;
    var projected=0.;
    let reach=min(vec2(.78),.10*vec2<f32>(size)/pixels);
    for(var i=0u;i<slices;i++){
        let angle=3.14159265*(f32(i)+.27)/f32(slices);
        let axis=vec2(cos(angle),sin(angle));
        let t=normalize(vec3(axis,0.)-v*dot(axis,v.xy));
        let normal=vec2(dot(n,t),max(0.,dot(n,v)));
        let length_n=length(normal);
        if length_n<.001 {continue;}
        let tilt=atan2(normal.x,normal.y);
        for(var side=-1;side<=1;side+=2){
            let a=f32(side)*tilt;
            let limit=1.57079633+a;
            let tangent=cos(limit);
            var highest=tangent;
            for(var j=1u;j<=steps;j++){
                let f=f32(j)/f32(steps);
                let offset=axis*f32(side)*(1.+reach*pixels*f*f);
                let q=p+vec2<i32>(round(offset));
                if any(q<vec2(0)) || any(q>=size) {continue;}
                let delta=position(q,size)-c;
                // Rounded taps drift across the slice on oblique surfaces.
                // Coplanar and back-facing taps cannot occlude this receiver.
                if dot(n,delta)<=.001 {continue;}
                let d2=dot(delta,delta);
                let elevation=dot(v,delta)*inverseSqrt(max(1e-8,d2));
                // Reject separated layers and bias against quantised flat surfaces.
                let weight=(1.-smoothstep(.012,.61,d2))*(1.-smoothstep(.17,.56,abs(delta.z)));
                highest=max(highest,mix(tangent,elevation-.045,weight));
            }
            let full=arc(limit,a);
            projected+=length_n*full;
            if highest>tangent {
                obscured+=length_n*max(0.,full-arc(acos(clamp(highest,-1.,1.)),a));
            }
        }
    }
    return saturate(obscured/max(.001,projected));
}
// March along the actual map light (including the rotating moon). A
// distant foreground layer cannot shadow a receiver across a depth break.
fn contact(c:vec3<f32>,n:vec3<f32>,size:vec2<i32>,pixel:f32)->f32{
    let l=camera.light.xyz;
    let cosine=dot(n,l);
    if cosine<.06 || camera.light.w<=0. {return 0.;}
    let count=camera.quality.y;
    let origin=c+n*max(.003,1.3*pixel);
    var occ=0.;
    for(var i=1u;i<=count;i++){
        let f=f32(i)/f32(count);
        // Later samples cannot beat the best hit once their weight falls below it.
        let weight=1.-smoothstep(.5,1.,f);
        if weight<=occ {break;}
        let ray=origin+l*(.009+.30*f*f);
        if ray.z<.02 {break;}
        let uv=.5+.5*ray.xy*camera.projection.xy/ray.z;
        if any(uv<vec2(0.)) || any(uv>=vec2(1.)) {break;}
        let gap=ray.z-linear_z(vec2<i32>(uv*vec2<f32>(size)));
        let bias=max(.002,1.1*pixel);
        let hit=smoothstep(bias,2.*bias,gap)*(1.-smoothstep(.026,.085,gap));
        occ=max(occ,hit*weight);
    }
    return occ*smoothstep(.06,.45,cosine)*camera.light.w;
}
@fragment fn evaluate(@builtin(position) at:vec4<f32>)->@location(0) vec2<f32>{
    let size=vec2<i32>(textureDimensions(depth));
    let p=min(vec2<i32>(at.xy)*2,size-1);
    let c=position(p,size);
    if c.z>=55. || c.z<.02 {return vec2(c.z,0.);}
    let x=vec2(1,0);
    let y=vec2(0,1);
    let dx=derivative(position(p+x,size)-c,c-position(p-x,size));
    let dy=derivative(position(p+y,size)-c,c-position(p-y,size));
    let n=normalize(cross(dy,dx));
    let pixels=.5*vec2<f32>(size)*camera.projection.xy/c.z;
    var ao=0.;
    var shadow=0.;
    if camera.quality.x>0u {ao=horizon(p,size,c,normalize(-c),n,pixels);}
    if camera.quality.y>0u {shadow=contact(c,n,size,1./pixels.y);}
    let loss=min(.54,ao*.56+shadow*.31);
    return vec2(c.z,loss*(1.-smoothstep(25.,55.,c.z)));
}
// Joint bilateral reconstruction. Never borrow a background value to
// fill a thin foreground feature. Retain the original material alpha.
@fragment fn apply(@builtin(position) at:vec4<f32>)->@location(0) vec4<f32>{
    let p=vec2<i32>(at.xy);
    let z=linear_z(p);
    if z>=55. {return vec4(1.);}
    let texel=vec2<f32>(p)*.5;
    let size=vec2<i32>(textureDimensions(field));
    let tolerance=max(.012,z*.004);
    var total=.035;
    var sum=0.;
    for(var y=-1;y<=1;y++){
        for(var x=-1;x<=1;x++){
            let q=clamp(p/2+vec2(x,y),vec2(0),size-1);
            let sample=textureLoad(field,q,0).rg;
            let delta=vec2<f32>(q)-texel;
            let weight=max(0.,1.-.44*dot(delta,delta))*(1.-smoothstep(.3,1.,abs(z-sample.x)/tolerance));
            sum+=weight*sample.y;
            total+=weight;
        }
    }
    return vec4(vec3(1.-sum/total),1.);
}
