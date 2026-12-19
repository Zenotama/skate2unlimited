// Pixel programs8212b250/b748/f2e0/df38,82130478. The base-bloom copy from
// 82130038 remains, but its six lens reflections are intentionally omitted
// as a PC presentation choice (2026-10-12).
// Each render target has its own constant buffer; no late-write aliasing.
struct Parameters { v: array<vec4<f32>, 33>, }
@group(0) @binding(0) var<uniform> p: Parameters;
@group(0) @binding(1) var source: texture_2d<f32>;
@group(0) @binding(2) var low: texture_2d<f32>;
@group(0) @binding(3) var cube: texture_3d<f32>;
@group(0) @binding(4) var linear_clamp: sampler;
@group(0) @binding(5) var depth: texture_depth_2d;
@group(0) @binding(6) var overlay: texture_2d<f32>;
@group(0) @binding(7) var stencil: texture_2d<u32>;
@group(0) @binding(8) var left_eye: texture_2d<f32>;
@group(0) @binding(9) var city_grunge: texture_2d<f32>;
// Colour was already resolved across samples. A single uncovered sample
// must not put a distant blur or an unrelated stencil on the foreground.
fn closest_depth(pixel:vec2<i32>)->f32 {
    var z=textureLoad(depth,pixel,0);
    for(var i=1u;i<1u /*depth_count*/;i++){
        z=min(z,textureLoad(depth,pixel,i32(i)));
    }
    return z;
}
fn character_coverage(pixel:vec2<i32>)->f32 {
    var sum=0.;
    let count=1u /*stencil_count*/;
    for(var i=0u;i<count;i++){sum+=f32(textureLoad(stencil,pixel,i32(i)).x);}
    return sum/(255.*f32(count));
}
struct Vertex { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>, }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Vertex {
    let x = f32((i << 1u) & 2u); let y = f32(i & 2u);
    return Vertex(vec4(x*2.-1.,1.-y*2.,0.,1.),vec2(x,y));
}
fn sample_at(uv: vec2<f32>) -> vec4<f32> { return textureSampleLevel(source,linear_clamp,uv,0.); }
@fragment fn inspect(v: Vertex) -> @location(0) vec4<f32> { return vec4(max(sample_at(v.uv).rgb,vec3(0.)),1.); }
fn matrix(value: vec4<f32>) -> vec3<f32> {
    return vec3(dot(p.v[10],value),dot(p.v[11],value),dot(p.v[12],value));
}
// The CPU meter remains normalized. RGB can exceed diffuse white in
// the FP16 bloom chain. Bound extreme flashes before the weighted taps.
fn bloom_light(value: vec4<f32>) -> vec4<f32> {
    return clamp(value, vec4(0.), vec4(16.,16.,16.,1.));
}
fn skate1_bloom_sample(uv: vec2<f32>) -> vec4<f32> {
    let colour = sample_at(uv);
    let dims = vec2<i32>(textureDimensions(stencil));
    let pixel = clamp(vec2<i32>(uv * vec2<f32>(dims)), vec2<i32>(0), dims - vec2<i32>(1));
    // The stock skater writes coverage rather than brightness to alpha.
    let skater = textureLoad(stencil, pixel, 0).x == 255u;
    let brightness = clamp(dot(sqrt(max(colour.rgb,vec3(0.))), vec3<f32>(0.3, 0.6, 0.1)) / 8.0, 0.0, 1.0);
    return vec4<f32>(colour.rgb, select(colour.a, brightness, skater));
}

// Each cell spans four reference pixels. Threshold the denser grid before
// reduction so a small bright source can contribute even against dark ground.
fn bloom_grid(uv:vec2<f32>,d:vec2<f32>,city:bool)->vec3<f32>{
    let n=i32(p.v[32].w);
    var sum=vec3(0.);
    for(var y=0;y<n;y++){
        for(var x=0;x<n;x++){
            let t=(vec2<f32>(f32(x),f32(y))+.5)/f32(n)-.5;
            let pos=uv+t*4.*d;
            if city {
                let v=skate1_bloom_sample(pos);
                sum+=v.rgb*saturate((v.a-p.v[25].x)/(1.0000001-p.v[25].x));
            } else {
                let v=sample_at(pos).rgb;
                sum+=max((v-p.v[9].w)*p.v[9].z,vec3(0.))+p.v[9].x;
            }
        }
    }
    return sum/f32(n*n);
}

@fragment fn extract(v: Vertex) -> @location(0) vec4<f32> {
    // RenderQuad's explicit UV offset plus the Xenos-to-WGPU pixel-center
    // conversion. Downsample/Blur9 already compensate their native centers.
    let uv=v.uv+p.v[24].zw;
    let d=p.v[24].xy;
    if p.v[25].w != 0.0 {
        let sum = skate1_bloom_sample(uv - d) + skate1_bloom_sample(uv + vec2(d.x, -d.y))
            + skate1_bloom_sample(uv + vec2(-d.x, d.y)) + skate1_bloom_sample(uv + d);
        let average = sum * 0.25;
        let threshold = p.v[25].x;
        let bloom = clamp((average.a - threshold) / (1.0000001 - threshold), 0.0, 1.0);
        let luminance = dot(4.*sqrt(max(average.rgb,vec3(0.))), vec3<f32>(0.0375, 0.0625, 0.025));
        var glow=average.rgb*bloom;
        if p.v[32].w>2. {glow=bloom_grid(uv,d,true);}
        return bloom_light(vec4<f32>(glow, (sum.a * 0.5 + 1.0) * luminance));
    }
    let a=sample_at(uv+vec2(-d.x,-d.y)).rgb;
    let b=sample_at(uv+vec2(d.x,-d.y)).rgb;
    let c=sample_at(uv+vec2(-d.x,d.y)).rgb;
    let e=sample_at(uv+d).rgb;
    let avg=(e+c+b+a)*0.25;
    let alpha=clamp(dot(clamp(avg,vec3(0.),vec3(1.)),vec3(0.3,0.4,0.3)),0.,1.);
    var colour=max((avg-p.v[9].w)*p.v[9].z,vec3(0.))+p.v[9].x;
    if p.v[32].w>2. {colour=bloom_grid(uv,d,false);}
    return bloom_light(vec4(matrix(vec4(colour,1.)),alpha));
}
@fragment fn downsample(v: Vertex) -> @location(0) vec4<f32> {
    let d=p.v[24].xy;
    return bloom_light((sample_at(v.uv-d)+sample_at(v.uv+vec2(d.x,-d.y))+
        sample_at(v.uv+vec2(-d.x,d.y))+sample_at(v.uv+d))*0.25);
}
fn blur(uv:vec2<f32>,direction:vec2<f32>) -> vec4<f32> {
    var value=sample_at(uv+direction*p.v[7].x)*p.v[7].z;
    for(var i=6;i>=0;i=i-1) { value=sample_at(uv+direction*p.v[u32(i)].x)*p.v[u32(i)].z+value; }
    return sample_at(uv+direction*p.v[8].x)*p.v[8].z+value;
}
@fragment fn blur9(v:Vertex) -> @location(0) vec4<f32> {
    let direction=((v.uv-0.5)*5.-p.v[14].xy)*p.v[14].w+p.v[14].xy;
    let uv=v.uv+direction*(-0.75)*p.v[4].x*p.v[14].w;
    let result=blur(uv,direction);
    return vec4(result.rgb*((1.+p.v[14].w)*p.v[13].x),result.a);
}
@fragment fn combined(v:Vertex) -> @location(0) vec4<f32> {
    // Shipped combined3 shader samples only tf0 and tf1. The third level
    // remains the exposure surface; inventing a tf2 contribution is incorrect.
    if p.v[25].w != 0.0 {
        let fine = blur(v.uv, vec2(0.0, 1.0));
        let broad = textureSampleLevel(low, linear_clamp, v.uv, 0.0);
        return bloom_light(fine * p.v[25].x + broad * p.v[25].y);
    }
    let radial=p.v[14].w;
    let quad_uv=v.uv+p.v[24].zw;
    let direction=vec2((quad_uv.x-0.5)*5.*radial,1.-(quad_uv.y-0.5)*5.*radial);
    let uv=quad_uv+direction*(-0.75)*p.v[4].x*radial;
    var a=sample_at(uv+direction*p.v[8].x).rgb*p.v[8].z;
    for(var i=7;i>=0;i=i-1) { a=sample_at(uv+direction*p.v[u32(i)].x).rgb*p.v[u32(i)].z+a; }
    let b=textureSampleLevel(low,linear_clamp,quad_uv,0.).rgb;
    let edge=max(abs(quad_uv*2.-1.)-0.6,vec2(0.));
    let alpha=1.-clamp(length(edge)*5.-1.,0.,1.);
    return bloom_light(vec4(a*((1.+radial)*p.v[13].x)+b*p.v[13].y,alpha));
}
@fragment fn bloom_copy(v:Vertex) -> @location(0) vec4<f32> {
    // Preserve the untransformed base sample from native 82130038 slots8/33,
    // including its sampling phase. Removing only the
    // reflection contribution keeps the normal sign/light bloom path intact.
    // PC port: the glow's scale (`GLARE` in postfx.rs).
    let base=sample_at(v.uv+p.v[24].zw);
    return vec4(base.rgb*select(p.v[15].y,1.0,p.v[25].w != 0.0),base.a);
}
fn skate1_lens(uv: vec2<f32>) -> vec3<f32> {
    let sharp = sample_at(uv).rgb;
    if p.v[16].w == 0.0 || p.v[31].y <= 1.0 { return sharp; }
    let depth_size = vec2<i32>(textureDimensions(depth));
    let pixel = clamp(vec2<i32>(uv * vec2<f32>(depth_size)), vec2<i32>(0), depth_size - vec2<i32>(1));
    let depth_value = closest_depth(pixel);
    let view_depth = p.v[31].x / (depth_value - p.v[31].y);
    let blur = clamp((view_depth - p.v[16].x) * p.v[16].y, 0.0, 1.0);
    if blur == 0.0 { return sharp; }
    // Original focus leaves the foreground sharp. Scale the far blur against
    // the 720p presentation rather than changing its footprint with render size.
    let aspect = f32(textureDimensions(source).x) / f32(textureDimensions(source).y);
    let d = vec2(1.0 / aspect, 1.0) * (p.v[16].z * blur / 720.0);
    let axial = sample_at(uv - vec2(d.x, 0.0)).rgb + sample_at(uv + vec2(d.x, 0.0)).rgb
        + sample_at(uv - vec2(0.0, d.y)).rgb + sample_at(uv + vec2(0.0, d.y)).rgb;
    let diag = sample_at(uv - d).rgb + sample_at(uv + d).rgb
        + sample_at(uv - vec2(d.x, -d.y)).rgb + sample_at(uv + vec2(d.x, -d.y)).rgb;
    return mix(sharp, (4.0 * sharp + 2.0 * axial + diag) / 16.0, blur);
}

fn skate1_screen_aspect() -> f32 {
    let size = vec2<f32>(textureDimensions(source));
    return (size.x / size.y) / (16.0 / 9.0);
}

fn skate1_lens_uv(uv: vec2<f32>) -> vec2<f32> {
    if p.v[16].w == 0.0 { return uv; }
    let point = (uv - vec2(0.5)) * p.v[19].xy;
    let warp = pow(dot(point, point), p.v[18].z);
    return point * (vec2(1.0) + p.v[20].xy * warp) * p.v[20].zw + vec2(0.5);
}

fn skate1_radial_vignette(uv: vec2<f32>) -> f32 {
    if p.v[16].w == 0.0 { return 1.0; }
    let aspect = skate1_screen_aspect();
    let scale = p.v[19].xy;
    let shape = scale * vec2(aspect, 1.0);
    let delta = (uv - vec2(0.5)) * shape;
    let radius_squared = dot(delta, delta) * dot(scale, scale) / max(0.0001, dot(shape, shape));
    return max(0.0, 1.0 - pow(radius_squared, p.v[18].x) * p.v[18].y);
}

fn skate1_vignette(uv: vec2<f32>, grade: vec4<f32>) -> vec4<f32> {
    if p.v[16].w == 0.0 { return grade; }
    let aspect = skate1_screen_aspect();
    let shape = vec2(aspect, 1.0) * sqrt(2.0 / (aspect * aspect + 1.0));
    let cover = vec2(min(aspect, 1.0), min(1.0 / aspect, 1.0));
    let radius = length((uv - p.v[17].zw) * 2.0 * shape);
    let edge = clamp((radius - p.v[17].x) * p.v[17].y, 0.0, 1.0);
    var grunge = vec3(0.72 * edge);
    if p.v[19].z != 0.0 {
        let grunge_uv = (skate1_lens_uv(uv) - vec2(0.5)) * cover + vec2(0.5);
        grunge = textureSampleLevel(city_grunge, linear_clamp, grunge_uv, 0.0).rgb;
    }
    let falloff = vec3(1.) - saturate(edge * grunge);
    return vec4(grade.rgb * falloff * falloff, grade.a);
}

// The LUT lattice is addressed in native gamma-2 coordinates, but its
// texels, interpolation and output to the final lens are linear.
fn display_rgb(light:vec3<f32>) -> vec3<f32> {
    return sqrt(max(light,vec3(0.)));
}
fn lookup_grade(linear:vec3<f32>) -> vec4<f32> {
    let value=display_rgb(linear);
    let uv=vec3(value.g*0.96875+0.015625,-value.r*0.96875+0.984375,value.b*0.96875+0.015625);
    return textureSampleLevel(cube,linear_clamp,uv,0.);
}
fn lit_scene(light:vec3<f32>, gain:f32, uv:vec2<f32>) -> vec4<f32> {
    let bloom=textureSampleLevel(low,linear_clamp,uv,0.).rgb;
    return vec4(light*(gain*gain)+bloom,1.);
}
@fragment fn grade(v:Vertex) -> @location(0) vec4<f32> {
    let uv=skate1_lens_uv(v.uv);
    let radial=skate1_radial_vignette(v.uv);
    let value=matrix(lit_scene(skate1_lens(uv),p.v[15].x,uv)) * (radial*radial);
    let graded=skate1_vignette(v.uv,lookup_grade(value));
    let peak = sqrt(max(0., max(value.r, max(value.g, value.b))));
    return vec4(max(graded.rgb,vec3(0.)), 1. + smoothstep(1., 2., peak));
}
// ICE ApplyVisualFX82847610 (visualFX_PS8212e570) writes the near/far colour
// transform into an A8R8G8B8 intermediate before ApplyUber828334d8 samples
// the colour cube: the near (c7-c9) and far (c10-c12) matrices weighted by
// linear depth z = c2.x/(d - c3.x) as saturate(z*c5.xy + c6.xy). Its
// g_StencilLerpMod is characterEffectMaskValue, 0 in every shipped take, so
// the characters take the grade too. The blur amount it leaves in alpha
// feeds the unported DOF.
@fragment fn visual(v:Vertex) -> @location(0) vec4<f32> {
    let colour=lit_scene(sample_at(v.uv).rgb,1.41412354,v.uv);
    let d=closest_depth(vec2<i32>(v.position.xy));
    let z=p.v[31].x/(d-p.v[31].y);
    let w=clamp(z*p.v[30].xy+p.v[30].zw,vec2(0.),vec2(1.));
    let far=vec3(dot(p.v[27],colour),dot(p.v[28],colour),dot(p.v[29],colour));
    let graded=matrix(colour)*w.x+far*w.y;
    // visualFX_PS slot 14/19/27/28: stencil byte, saturate(2*s),
    // g_StencilLerpMod (1 during HoM, ICE's character mask otherwise).
    let s=character_coverage(vec2<i32>(v.position.xy));
    let mask=clamp(2.*s,0.,1.)*p.v[32].y*(1.-p.v[32].z);
    return vec4(graded+(colour.rgb-graded)*mask,0.);
}
// uberPostFX_PS8212dc28 reads the screen at (u, frac(v + g_ScanlineOffset.x))
// (c0), the roll ICE's scanline channel drives, and ends with
// oC0 = r0 * g_FinalMult (c2).
@fragment fn cinematic_grade(v:Vertex) -> @location(0) vec4<f32> {
    let screen_uv=vec2(v.uv.x,fract(v.uv.y+p.v[26].x));
    let value=sample_at(screen_uv);
    var graded=lookup_grade(value.rgb);
    // uberPostFX_PS 8212dc28 slots 11..18: xray.Texture modulation,
    // then the stencil byte restores the pre-cube character colour.
    let xray=textureSampleLevel(overlay,linear_clamp,screen_uv,0.);
    let size=textureDimensions(stencil);
    let pixel=clamp(vec2<i32>(screen_uv*vec2<f32>(size)),vec2(0),vec2<i32>(size)-1);
    let s=character_coverage(pixel);
    let modulation=vec4(1.)+p.v[32].x*(2.*xray-vec4(1.));
    graded*=vec4(modulation.rgb*modulation.rgb,modulation.a);
    graded+=(value-graded)*(s*p.v[32].x)*(1.-p.v[32].z);
    let gain=max(p.v[25].rgb,vec3(0.));
    return vec4(max(graded.rgb,vec3(0.))*gain*gain,graded.a*p.v[25].a);
}

// Original stereo_uberPostFX_PS8212e1a8: right scene *1.41 + bloom,
// near matrix, cube (G,-R,B); replace red with main2's left VisualFX red.
@fragment fn stereo_grade(v:Vertex) -> @location(0) vec4<f32> {
    let right=lookup_grade(matrix(lit_scene(sample_at(v.uv).rgb,1.41,v.uv)));
    let left=textureSampleLevel(left_eye,linear_clamp,v.uv,0.);
    return vec4(max(vec3(left.r,right.gb),vec3(0.)),right.a);
}
