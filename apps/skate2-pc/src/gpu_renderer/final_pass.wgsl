// Final shipped basictex_fisheye_PS8212cda8 / noise_PS8212cff0.
// Lens taps and light transport use linear FP16. Authored gains are gamma-2.
struct Parameters {
    warp: vec4<f32>,
    vignette: vec4<f32>,
    scroll: vec4<f32>,
    fade: vec4<f32>,
    dot1: vec4<f32>,
    dot2: vec4<f32>,
    uv_transform: vec4<f32>,
    display_adjustment: vec4<f32>,
    projection: vec4<f32>,
    grade: array<vec4<f32>,3>,
    sun_screen: vec4<f32>,
    graded_hdr: vec4<f32>,
}
@group(0) @binding(0) var<uniform> parameters: Parameters;
@group(0) @binding(1) var scene: texture_2d<f32>;
@group(0) @binding(2) var noise: texture_2d<f32>;
@group(0) @binding(3) var vignette: texture_2d<f32>;
@group(0) @binding(4) var clamp_sampler: sampler;
@group(0) @binding(5) var repeat_sampler: sampler;

@group(0) @binding(8) var glare:texture_2d<f32>;
@group(0) @binding(7) var<uniform> adapted:vec4<f32>;
@group(0) @binding(6) var scene_depth: texture_depth_2d;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}
@vertex fn vs(@builtin(vertex_index) index: u32) -> VertexOutput {
    let uv = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    var output: VertexOutput;
    output.position = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    output.uv = uv * parameters.uv_transform.xy + parameters.uv_transform.zw;
    return output;
}

fn warp_uv(uv: vec2<f32>) -> vec2<f32> {
    let centered = uv - vec2<f32>(0.5);
    // Image warp intentionally uses the unscaled UV radius; only the
    // vignette lookup below uses the authored 16:9 aspect correction.
    let square = centered * centered;
    let radius2 = square.x + square.y;
    let weighted = radius2 * parameters.warp.x;
    let factor = fma(weighted, radius2, parameters.warp.y);
    return fma(centered, vec2<f32>(factor), vec2<f32>(0.5));
}
fn warped_scene(uv: vec2<f32>) -> vec4<f32> {
    let sample_uv = warp_uv(uv);
    let colour = textureSample(scene, clamp_sampler, sample_uv);
    // PC brightness lift for world/sky only. The original warp,
    // vignette and noise constants stay separate; HUD draws after this pass.
    let lift = max(0., parameters.display_adjustment.x);
    var rgb = colour.rgb * (lift * lift);
    // PC weather: rain greys the image (z, zero otherwise).
    let rain = clamp(parameters.display_adjustment.z, 0.0, 1.0);
    if rain > 0.0 {
        let luminance = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
        let dim = 1.0 - rain * 0.1;
        rgb = mix(rgb, vec3<f32>(luminance), rain * 0.5) * (dim * dim);
    }
    // Raw scene alpha is a material mask. Only the graded HDR path can
    // carry highlights past the LUT. Filter them with the same taps as RGB.
    return vec4<f32>(rgb, saturate(colour.a - 1.) * parameters.graded_hdr.x);
}
// PC Resolution Scale above 100%: four warped samples a quarter of a target pixel from its
// centre (`step`), a box over the larger scene: at 200% exactly the target pixel's 2x2 texels.
fn resolve_colour(uv: vec2<f32>, step: vec2<f32>) -> vec4<f32> {
    if parameters.display_adjustment.y > 0.5 {
        return 0.25 * (warped_scene(uv - step) + warped_scene(uv + vec2<f32>(step.x, -step.y))
            + warped_scene(uv + vec2<f32>(-step.x, step.y)) + warped_scene(uv + step));
    }
    // Spatial edge resolve before grain and HUD. No reprojection history to
    // smear cuts, map travel, or rapidly moving boards.
    let centre=warped_scene(uv);
    let dx=vec2<f32>(step.x*3.,0.);
    let dy=vec2<f32>(0.,step.y*3.);
    let a=warped_scene(uv-dx);
    let b=warped_scene(uv+dx);
    let c=warped_scene(uv-dy);
    let d=warped_scene(uv+dy);
    let luma=vec3<f32>(.2126,.7152,.0722);
    // Perceptual edge detection controls the weights of a linear filter.
    let slope=abs(sqrt(vec2(dot(a.rgb,luma),dot(c.rgb,luma)))
                - sqrt(vec2(dot(b.rgb,luma),dot(d.rgb,luma))));
    let contrast=max(slope.x,slope.y);
    let diagonal=min(slope.x,slope.y)/max(.001,contrast);
    let weight=smoothstep(.085,.34,contrast)*(.07+.31*diagonal);
    return mix(centre,(a+b+c+d)*.25,weight);
}
// Reconstruct metric view-space positions from the actual projection.
fn surface_at(p:vec2<i32>,size:vec2<i32>)->vec3<f32>{
    let pixel=clamp(p,vec2<i32>(0),size-1);
    // Use the frontmost covered surface even when sample zero sees sky.
    var depth=textureLoad(scene_depth,pixel,0);
    for(var i=1u;i<1u /*depth_count*/;i++){
        depth=min(depth,textureLoad(scene_depth,pixel,i32(i)));
    }
    let proj=parameters.projection;
    let z=select(-proj.w/max(.000001,proj.z-depth),10000.,depth>=.999999);
    let xy=((vec2<f32>(pixel)+.5)/vec2<f32>(size)*2.-1.)/proj.xy;
    return vec3<f32>(xy*z,z);
}
fn continuous(a:vec3<f32>,b:vec3<f32>)->vec3<f32>{
    return select(a,b,abs(b.z)<abs(a.z));
}
// Short-range ambient occlusion and a small coloured bounce from visible
// neighbours. Reject depth discontinuities and avoid edge wrap on wide views.
fn contact_light(uv:vec2<f32>,rgb:vec3<f32>)->vec3<f32>{
    let size=vec2<i32>(textureDimensions(scene_depth));
    let p=clamp(vec2<i32>(uv*vec2<f32>(size)),vec2<i32>(0),size-1);
    let c=surface_at(p,size);
    if c.z>65. || c.z<.01 {return rgb;}
    let x=vec2<i32>(1,0);
    let y=vec2<i32>(0,1);
    let dx=continuous(surface_at(p+x,size)-c,c-surface_at(p-x,size));
    let dy=continuous(surface_at(p+y,size)-c,c-surface_at(p-y,size));
    let normal=cross(dy,dx);
    let n=normal*inverseSqrt(max(dot(normal,normal),1.e-20));
    let radius=clamp(.56*abs(parameters.projection.y)*f32(size.y)/c.z,4.,max(4.,.09*f32(size.y)));
    let footprint=max(length(dx),length(dy));
    let bias=clamp(footprint*.24,.002,.026);
    let aspect=abs(parameters.projection.x/parameters.projection.y)*f32(size.x)/f32(size.y);
    var visibility=0.;
    var bounce=vec3<f32>(0.);
    var dir=vec2<f32>(.8,.6);
    for(var i=0;i<12;i++){
        let t=(f32(i)+.75)/12.;
        let q=p+vec2<i32>(round(dir*vec2<f32>(aspect,1.)*(1.+radius*t*t)));
        dir=vec2<f32>(-.73737*dir.x-.67549*dir.y,.67549*dir.x-.73737*dir.y);
        if any(q<vec2<i32>(0)) || any(q>=size) {continue;}
        let v=surface_at(q,size)-c;
        let d2=dot(v,v);
        // Reduce silhouette halos from unrelated nearby depth layers.
        let w=max(0.,(dot(v,n)-bias)*inverseSqrt(max(.00001,d2))-.075)
            *smoothstep(.0001,.0016,d2)*(1.-smoothstep(.015,.86,d2))*(1.-smoothstep(.26,.78,abs(v.z)));
        visibility+=w;
        if w>0. {
            let neighbour=textureLoad(scene,q,0).rgb;
            // Use the facing side of each local obstruction as a diffuse
            // bounce source. Avoid transferring bright sky across silhouettes.
            let nx=continuous(surface_at(q+x,size)-c-v,c+v-surface_at(q-x,size));
            let ny=continuous(surface_at(q+y,size)-c-v,c+v-surface_at(q-y,size));
            let receiver=cross(ny,nx);
            let facing=clamp(dot(receiver,-v)*inverseSqrt(max(1.e-20,d2*dot(receiver,receiver))),0.,1.);
            bounce+=w*facing*min(neighbour,vec3<f32>(.62));
        }
    }
    let fade=1.-smoothstep(32.,65.,c.z);
    let highlights=smoothstep(.36*.36,.86*.86,max(rgb.r,max(rgb.g,rgb.b)));
    let response=1.-fade*min(.35,visibility*.094)*(1.-.74*highlights)+fade*bounce*.106;
    return rgb*response*response;
}
// PC clear-sky shafts. Integrate distant bright openings along the
// projected solar ray. Uniform open sky contributes very little. Use the
// ungraded scene so HUD text and foreground lamps cannot generate rays.
fn sun_shafts(uv:vec2<f32>)->vec3<f32>{
    let sun=parameters.sun_screen;
    if sun.w<=0. {return vec3<f32>(0.);}
    let size=textureDimensions(scene_depth);
    let aspect=f32(size.x)/f32(size.y);
    let ray=sun.xy-uv;
    let r=length(ray*vec2<f32>(aspect,1.));
    if r>=.84 {return vec3<f32>(0.);}
    let z=surface_at(vec2<i32>(uv*vec2<f32>(size)),vec2<i32>(size)).z;
    let amount=smoothstep(1.,9.,z)*(1.-.86*smoothstep(80.,230.,z));
    if amount<=0. {return vec3<f32>(0.);}
    var open=0.;
    var weight=0.;
    let jitter=fract(52.982*fract(dot(floor(uv*vec2<f32>(size)),vec2<f32>(.06711,.00584))));
    for(var i=0;i<14;i++){
        let t=(f32(i)+.25+.5*jitter)/14.;
        let at=uv+ray*t;
        let w=t*(1.-.72*t);
        weight+=w;
        if any(at<vec2<f32>(0.)) || any(at>=vec2<f32>(1.)){continue;}
        let p=vec2<i32>(at*vec2<f32>(size));
        let far=surface_at(p,vec2<i32>(size)).z;
        if far>95. {
            let color=textureLoad(scene,vec2<i32>(at*vec2<f32>(textureDimensions(scene))),0).rgb;
            open+=w*smoothstep(95.,235.,far)*smoothstep(.38*.38,.78*.78,dot(color,vec3<f32>(.27,.61,.12)));
        }
    }
    let f=open/weight;
    let hue=mix(vec3<f32>(1.,.54,.26),vec3<f32>(1.,.92,.78),smoothstep(.01,.58,sun.z));
    let gain=sun.w*smoothstep(.0,.10,sun.z)*(1.-smoothstep(.05,.84,r));
    return hue*hue*(.13*gain*amount*f*(1.-.86*f));
}
fn scene_colour(uv:vec2<f32>,step:vec2<f32>)->vec4<f32>{
    let resolved=resolve_colour(uv,step);
    let base=resolved.rgb;
    let clock=parameters.display_adjustment.w;
    if clock<=0. {
        // Keep Vanilla's baked colour, PostFX and LUT. Expand the bright end
        // of its own image, independent of the Dynamic sky and exposure meter.
        let peak = sqrt(max(base.r, max(base.g,base.b)));
        let shoulder = smoothstep(.74, 1.16, peak);
        let energy = mix(shoulder, 1., resolved.a * smoothstep(.74, 1., peak));
        return vec4<f32>(base, 1. - parameters.fade.w * energy);
    }
    let protection=smoothstep(.36*.36,.81*.81,max(base.r,max(base.g,base.b)));
    let gain=mix(adapted.x,1.,protection);
    let coord=warp_uv(uv);
    let halo=textureSampleLevel(glare,clamp_sampler,coord,0.).rgb;
    // Diffuse point lights into shadow while protecting already bright surfaces.
    let glare_gain=(.105-.085*adapted.z)*(1.-.72*protection);
    let rgb=contact_light(coord,base)*gain+sun_shafts(coord)+halo*glare_gain;
    let solar=cos((clock-13.)*.26179939);
    let day=smoothstep(-.21,.28,solar);
    let dusk=1.-smoothstep(.02,.43,abs(solar));
    let luma=dot(rgb,vec3<f32>(.213,.715,.072));
    let warm=smoothstep(.08,.30,rgb.r-rgb.b)*smoothstep(.24*.24,.60*.60,luma);
    let tint=mix(vec3(.48,.58,.80),vec3(.99,.88,.82),warm);
    let floor_light=vec3(.014,.019,.038);
    let moon=rgb*tint*tint+floor_light*floor_light;
    let night=moon+vec3(.16,.135,.095)*smoothstep(.56*.56,.84*.84,luma);
    let sunset=mix(vec3(1.),vec3(1.14,.95,.81),dusk);
    let graded=vec4(mix(night,rgb*(1.32*1.32),day)*sunset*sunset,1.);
    let g=parameters.grade;
    let col=max(vec3<f32>(0.),vec3<f32>(dot(graded,g[0]),dot(graded,g[1]),dot(graded,g[2])));
    // Continuous shoulder in display space. Scale all channels together
    // to keep coloured windows, lamps and dusk skies from clipping to white.
    let peak=sqrt(max(col.r,max(col.g,col.b)));
    let over=max(0.,peak-.74);
    let mapped=min(.74,peak)+over/(1.+over/.26);
    // Retain intensity before the SDR shoulder for scRGB presentation.
    let excess = max(peak - .76, 0.);
    let energy = excess * excess / (.36 + excess * excess);
    let scale=mapped/max(.00001,peak);
    return vec4<f32>(col*(scale*scale), 1. - parameters.fade.w * energy);
}
fn quarter_pixel(uv: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(dpdx(uv.x), dpdy(uv.y)) * 0.25;
}
fn vignette_colour(uv: vec2<f32>, x: f32) -> vec4<f32> {
    let y = uv.y - 0.5;
    let radius = sqrt(abs(x * x + y * y));
    let u = fma(radius, -parameters.warp.z, parameters.vignette.x + 1.0);
    let colour = textureSample(vignette, clamp_sampler, vec2<f32>(u, parameters.vignette.y));
    return clamp(colour + vec4<f32>(parameters.vignette.w), vec4<f32>(0.0), vec4<f32>(1.0));
}
fn standard_colour(input: VertexOutput) -> vec4<f32> {
    let x = fma(input.uv.x, 1.7777777910232544, -0.8888888955116272);
    let scene_pixel = scene_colour(input.uv, quarter_pixel(input.uv));
    let mask = vignette_colour(input.uv, x).rgb;
    return vec4<f32>(scene_pixel.rgb * mask * mask, scene_pixel.a);
}
fn noise_colour(input: VertexOutput) -> vec4<f32> {
    let first_uv = input.uv * vec2<f32>(10.0, 5.625) + parameters.scroll.xy;
    let second_uv = fma(input.uv, vec2<f32>(11.0, 6.625), parameters.scroll.zw);
    let first = textureSample(noise, repeat_sampler, first_uv);
    let second = textureSample(noise, repeat_sampler, second_uv);
    // Preserve native dp4 operand permutation / addition ordering.
    let a = dot(first.yxzw, parameters.dot1.yxzw);
    let b = dot(second.yxwz, parameters.dot2.yxwz);
    let b_again = dot(second.yxzw, parameters.dot2.yxzw);
    let snow = clamp(((b + a) - 2.0) + b_again + a, 0.0, 1.0);
    let scene_pixel = scene_colour(input.uv, quarter_pixel(input.uv));
    let base = scene_pixel.rgb * parameters.fade.x;
    // Noise slots4/11 use separate MUL/ADD; standard slot3 uses MAD.
    let x = input.uv.x * 1.7777777910232544 - 0.8888888955116272;
    let mask = vignette_colour(input.uv, x).rgb;
    let colour = fma(base, mask * mask, vec3<f32>(snow * snow * parameters.fade.y));
    return vec4<f32>(colour, mix(1., scene_pixel.a, clamp(parameters.fade.x, 0., 1.)));
}

// Preserve the game's gamma-2 look at the single display boundary. HDR
// retains the same signal at full precision before UI coverage is applied.
fn display_pixel(light: vec4<f32>) -> vec4<f32> {
    return vec4(sqrt(max(light.rgb,vec3(0.))), light.a);
}
struct HdrPixel {
    @location(0) composite: vec4<f32>,
    @location(1) light: vec4<f32>,
}
fn split_light(light: vec4<f32>) -> HdrPixel {
    let pixel = display_pixel(light);
    // Start HUD coverage at zero. Keep the scene and highlight intensity
    // independent of the SDR capture surface and the overlaid UI.
    return HdrPixel(vec4<f32>(pixel.rgb,0.), vec4<f32>(pixel.rgb,1.-pixel.a));
}
@fragment fn fs_standard(input: VertexOutput) -> @location(0) vec4<f32> {
    return display_pixel(standard_colour(input));
}
@fragment fn fs_noise(input: VertexOutput) -> @location(0) vec4<f32> {
    return display_pixel(noise_colour(input));
}
@fragment fn fs_hdr(input: VertexOutput) -> HdrPixel {
    return split_light(standard_colour(input));
}
@fragment fn fs_hdr_noise(input: VertexOutput) -> HdrPixel {
    return split_light(noise_colour(input));
}
