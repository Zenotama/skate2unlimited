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
    travel: vec4<f32>,
}
@group(0) @binding(0) var<uniform> parameters: Parameters;
@group(0) @binding(1) var scene: texture_2d<f32>;
@group(0) @binding(2) var noise: texture_2d<f32>;
@group(0) @binding(3) var vignette: texture_2d<f32>;
@group(0) @binding(4) var clamp_sampler: sampler;
@group(0) @binding(5) var repeat_sampler: sampler;

@group(0) @binding(9) var earth_map:texture_2d<f32>;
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
fn lens_resolve(uv: vec2<f32>, step: vec2<f32>) -> vec4<f32> {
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
// Contrast-limited luma sharpening before grain and HUD. Keep colour
// ratios and the filtered HDR signal, and suppress high-contrast silhouettes.
fn resolve_colour(uv:vec2<f32>, step:vec2<f32>)->vec4<f32>{
    let base=lens_resolve(uv,step);
    let strength=parameters.graded_hdr.w;
    if strength<=0. {return base;}
    let luma=vec3<f32>(.2126,.7152,.0722);
    let center=dot(base.rgb,luma);
    let dx=vec2<f32>(step.x*4.,0.);
    let dy=vec2<f32>(0.,step.y*4.);
    let taps=vec4(dot(warped_scene(uv-dx).rgb,luma),dot(warped_scene(uv+dx).rgb,luma),
                  dot(warped_scene(uv-dy).rgb,luma),dot(warped_scene(uv+dy).rgb,luma));
    let lo=min(min(taps.x,taps.y),min(taps.z,taps.w));
    let hi=max(max(taps.x,taps.y),max(taps.z,taps.w));
    let contrast=(max(hi,center)-min(lo,center))/max(.01,max(hi,center));
    let amount=strength*(1.-smoothstep(.55,.94,contrast));
    let delta=(center-dot(taps,vec4(.25)))*amount;
    let scale=1.+clamp(delta/max(.01,center),-.12,.12);
    return vec4(base.rgb*scale,base.a);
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
fn travel_source(uv:vec2<f32>,step:vec2<f32>)->vec4<f32>{
    var resolved=resolve_colour(uv,step);
    let flight=parameters.travel;
    if flight.y>0. {
        var blur=vec3<f32>(0.);
        for(var i=0; i<12; i++) {
            let t=(f32(i)+.5)/12.;
            let offset=(uv-.5)*(t-.5)*.24+vec2(cos(t*31.4),sin(t*31.4))*.009;
            blur+=warped_scene(uv+flight.y*offset).rgb;
        }
        resolved=mix(resolved,vec4(blur/12.,0.),flight.y);
    }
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
    let rgb=base*gain+sun_shafts(coord)+halo*glare_gain;
    let solar=cos((clock-13.)*.26179939);
    let day=smoothstep(-.21,.28,solar);
    let dusk=1.-smoothstep(.02,.43,abs(solar));
    let luma=dot(rgb,vec3<f32>(.213,.715,.072));
    let warm=smoothstep(.08,.30,rgb.r-rgb.b)*smoothstep(.24*.24,.60*.60,luma);
    let tint=mix(vec3(.48,.58,.80),vec3(.99,.88,.82),warm);
    let floor_light=vec3(.014,.019,.038);
    // Imported baked materials can bypass the dynamic hemisphere. Lift
    // their shadow detail while keeping black pixels and bright lamps intact.
    let shadow_fill=(1.-smoothstep(.025,.22,luma))*(1.-warm);
    let moon=rgb*(tint*tint+vec3(.125,.122,.105)*shadow_fill*parameters.grade[0].w)+floor_light*floor_light;
    let night=moon+vec3(.16,.135,.095)*smoothstep(.56*.56,.84*.84,luma);
    let sunset=mix(vec3(1.),vec3(1.14,.95,.81),dusk);
    let graded=vec4(mix(night,rgb*(1.32*1.32),day)*sunset*sunset,1.);
    let g=parameters.grade;
    let col=max(vec3<f32>(0.),vec3<f32>(dot(graded.xyz,g[0].xyz),dot(graded,g[1]),dot(graded,g[2])));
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
// Rotate NASA's equirectangular Blue Marble under an independently
// lit atmosphere. Sample weather in three dimensions to avoid a date seam.
fn orbit_random(p:vec3<f32>)->f32{
    var q=fract(p*vec3(.1031,.11369,.13787));
    q+=vec3(dot(q,q.yzx+19.19));
    return fract((q.x+q.y)*q.z);
}
fn orbit_field(p:vec3<f32>)->f32{
    let i=floor(p);
    let d=fract(p);
    let t=d*d*(3.-2.*d);
    let a=mix(orbit_random(i),orbit_random(i+vec3(1.,0.,0.)),t.x);
    let b=mix(orbit_random(i+vec3(0.,1.,0.)),orbit_random(i+vec3(1.,1.,0.)),t.x);
    let c=mix(orbit_random(i+vec3(0.,0.,1.)),orbit_random(i+vec3(1.,0.,1.)),t.x);
    let e=mix(orbit_random(i+vec3(0.,1.,1.)),orbit_random(i+vec3(1.)),t.x);
    return mix(mix(a,b,t.y),mix(c,e,t.y),t.z);
}
fn orbit_weather(normal:vec3<f32>,time:f32)->f32{
    var p=normal*vec3(9.,15.,9.)+vec3(time*.32,1.17,4.);
    let twist=orbit_field(p*.49)+.3*orbit_field(p*1.2);
    p+=vec3(cos(twist*5.),sin(twist*4.),twist)*1.3;
    var total=0.;
    var weight=.45;
    for(var i=0;i<7;i++){
        total+=weight*orbit_field(p);
        p=p.yzx*2.13+vec3(.21,.71,1.23);
        weight*=.56;
    }
    return smoothstep(.48,.70,total);
}
fn orbit_view(uv:vec2<f32>,t:f32)->vec3<f32>{
    let dimensions=vec2<f32>(textureDimensions(scene));
    let scale=min(dimensions.x,dimensions.y);
    let phase=2.*min(t,1.-t);
    let zoom=smoothstep(.22,.78,phase);
    let radius=.405*exp2(7.6*(1.-zoom));
    let screen=(uv-.5)*dimensions/scale;
    let pos=screen*vec2(1.,-1.)/radius;
    let r=length(pos);
    let star_pos=(screen+vec2(t*.012,0.))*615.;
    let cell=floor(star_pos);
    let seed=orbit_random(vec3(cell,5.));
    let stars=smoothstep(.997,1.,seed)*exp(-24.*dot(fract(star_pos)-.5,fract(star_pos)-.5));
    let space=vec3(.00035,.00065,.0016)+vec3(.57,.72,.87)*stars;
    let light=normalize(vec3(-.73,.47,.68));
    let eye=vec3(pos,sqrt(max(0.,1.-r*r)));
    let light_amount=dot(eye,light);
    let day=smoothstep(-.15,.26,light_amount);
    let blue=vec3(.074,.38,.93);
    let rim=blue*exp(-62.*abs(r-1.))*(.05+.94*day);
    if r>1.0015{return space+rim;}
    let spin=smoothstep(.283,.717,t);
    let latitude=mix(.625,.19,zoom);
    let s=sin(latitude);
    let c=cos(latitude);
    let axis=vec3(eye.x,eye.y*c+eye.z*s,eye.z*c-eye.y*s);
    let longitude=-2.135+6.30*spin;
    let normal=vec3(axis.x*cos(longitude)+axis.z*sin(longitude),axis.y,axis.z*cos(longitude)-axis.x*sin(longitude));
    let coords=vec2(atan2(normal.x,normal.z)*.159154943+.5,.5-asin(clamp(normal.y,-1.,1.))*.318309886);
    let albedo=textureSampleLevel(earth_map,repeat_sampler,coords,0.).rgb;
    let ocean=smoothstep(.002,.045,albedo.b-max(albedo.r,albedo.g));
    let waves=orbit_weather(normal,t);
    let coast=mix(albedo,albedo*vec3(.39,.54,.83),ocean);
    let glint=pow(max(0.,dot(eye,normalize(light+vec3(0.,0.,1.)))),98.)*ocean;
    let atmosphere=pow(1.-eye.z,3.);
    let ground=coast*(.016+1.12*max(light_amount,0.))+glint*vec3(.68,.65,.60);
    let clouds=vec3(.91,.95,1.)*(.015+.86*day)*(.4+.6*max(light_amount,0.));
    let surface=mix(ground,clouds,waves*.9)+day*(.012+.52*atmosphere)*blue;
    return mix(surface,space,smoothstep(.9985,1.0015,r))+rim;
}
fn scene_colour(uv:vec2<f32>,step:vec2<f32>)->vec4<f32>{
    let source=travel_source(uv,step);
    let cover=parameters.travel.z;
    if cover<=0. {return source;}
    let mode=parameters.travel.x;
    if mode==9. {
        let dims=textureDimensions(scene_depth);
        let pixel=clamp(vec2<i32>(uv*vec2<f32>(dims)),vec2(0),vec2<i32>(dims)-1);
        var depth=textureLoad(scene_depth,pixel,0);
        for(var i=1u;i<1u /*depth_count*/;i++){
            depth=min(depth,textureLoad(scene_depth,pixel,i32(i)));
        }
        if depth<=-parameters.travel.y {return source;}
        let clock=parameters.travel.w;
        let ray=vec2((uv.x-.5)*f32(dims.x)/f32(dims.y),uv.y-.37);
        let horizon=mix(vec3(.035,.185,.51),vec3(.63,.81,.98),smoothstep(-.42,.14,ray.y));
        let plane=vec3(ray.x,.5,1.)/(.34+max(.0,ray.y));
        let mist=orbit_weather(.52*plane+vec3(0.,0.,clock*.22),clock);
        let sky=mix(horizon,vec3(.91,.96,1.),mist*.94*smoothstep(-.12,.15,ray.y));
        return mix(source,vec4(sky,0.),cover);
    }
    if mode==8. {return mix(source,vec4(orbit_view(uv,parameters.travel.w),0.),cover);}
    if mode>6.5 {return mix(source,vec4(1.,1.,1.,1.),cover);}
    if mode>4.5 {return mix(source,vec4(1.,1.,1.,1.),cover*.65);}
    if mode>3.5 {return source;}
    if mode>2.5 {return mix(source,vec4(0.,0.,0.,1.),cover);}
    let pixels=vec2<f32>(textureDimensions(scene));
    if mode>1.5 {
        // Crossfade adjacent power-of-two grids to avoid jumping cell edges.
        let level=cover*max(1.,log2(pixels.y/14.));
        let cell=exp2(floor(level))/pixels;
        let a=(floor(uv/cell)+.5)*cell;
        let b=(floor(uv/(2.*cell))+.5)*2.*cell;
        let tile=mix(travel_source(a,step),travel_source(b,step),smoothstep(0.,1.,fract(level)));
        return mix(source,tile,smoothstep(0.,.23,cover));
    }
    // Fixed sample count and a continuously expanding disk on the scene only.
    var sum=vec3<f32>(0.);
    for(var i=0; i<20; i++) {
        let a=f32(i)*2.399963;
        let delta=vec2(cos(a),sin(a))*sqrt((f32(i)+.5)/20.);
        sum+=warped_scene(uv+delta*cover*.032*pixels.y/pixels).rgb;
    }
    return mix(source,vec4(sum*.05,source.a),cover);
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
fn display_pixel(light: vec4<f32>, p:vec2<f32>) -> vec4<f32> {
    let encoded=sqrt(max(light.rgb,vec3(0.)));
    // Stable, zero-centred quantisation noise only on the byte output.
    let noise=fract(52.982*fract(dot(p,vec2(.06711056,.00583715))))-.5;
    return vec4(encoded+vec3(noise*parameters.graded_hdr.z/255.), light.a);
}
struct HdrPixel {
    @location(0) composite: vec4<f32>,
    @location(1) light: vec4<f32>,
}
fn split_light(light: vec4<f32>, p:vec2<f32>) -> HdrPixel {
    let pixel = display_pixel(light,p);
    // Start HUD coverage at zero. Keep the scene and highlight intensity
    // independent of the SDR capture surface and the overlaid UI.
    // The compatibility compositor reconstructs the byte composite;
    // the separate HUD path consumes the linear lens output directly.
    let rgb=select(pixel.rgb,light.rgb,parameters.graded_hdr.y>.5);
    return HdrPixel(vec4<f32>(pixel.rgb,0.), vec4<f32>(rgb,1.-pixel.a));
}
@fragment fn fs_standard(input: VertexOutput) -> @location(0) vec4<f32> {
    return display_pixel(standard_colour(input),input.position.xy);
}
@fragment fn fs_noise(input: VertexOutput) -> @location(0) vec4<f32> {
    return display_pixel(noise_colour(input),input.position.xy);
}
@fragment fn fs_hdr(input: VertexOutput) -> HdrPixel {
    return split_light(standard_colour(input),input.position.xy);
}
@fragment fn fs_hdr_noise(input: VertexOutput) -> HdrPixel {
    return split_light(noise_colour(input),input.position.xy);
}
