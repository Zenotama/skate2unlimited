// Windows linear scRGB uses 80 nits per unit. Composite RGB remains the SDR
// capture image. In the full-size path alpha holds coverage from subsequent UI.
@group(0) @binding(0) var image: texture_2d<f32>;
const DITHER: f32 = 0.;
struct Controls {
    levels: vec4<f32>, // paper white, peak nits, highlight gain, shadow lift
    flags: vec4<f32>,  // calibration chart, full-size light buffer
}
@group(0) @binding(1) var<uniform> controls: Controls;
@group(0) @binding(2) var lighting: texture_2d<f32>;
@group(0) @binding(3) var overlay: texture_2d<f32>;

@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(uv * 2. - 1., 0., 1.);
}

fn encode(c: vec3<f32>) -> vec3<f32> {
    return select(1.055*pow(c,vec3(1./2.4))-.055,12.92*c,c<=vec3(.0031308));
}

fn decode(c: vec3<f32>) -> vec3<f32> {
    return select(pow((c + .055) / 1.055, vec3(2.4)), c / 12.92, c <= vec3(.04045));
}

fn detail(peak: f32) -> f32 {
    return 1. + controls.levels.w * (1. - smoothstep(.005, .16, peak));
}

@fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    let at = vec2<i32>(p.xy);
    let levels = controls.levels;
    if controls.flags.x > .5 {
        // Black surround, near-black steps, diffuse white and peak clipping steps.
        let q = (p.xy / vec2<f32>(textureDimensions(image)) - vec2(.64,.41)) / vec2(.27,.18);
        if all(q > vec2(0.)) && all(q < vec2(1.)) {
            var nits = 0.;
            if q.x > .04 && q.x < .96 {
                let t = floor((q.x-.04)/.92 * 6.) / 5.;
                if q.y > .07 && q.y < .33 { nits = t*t*2. * detail(t*t*2./levels.x); }
                if q.y > .37 && q.y < .63 { nits = levels.x; }
                if q.y > .67 && q.y < .93 { nits = mix(levels.x,levels.y,.65+.35*t); }
            }
            return vec4<f32>(vec3<f32>(nits/80.),1.);
        }
    }
    if controls.flags.w > .5 {
        // Fully floating-point presentation. UI is premultiplied and
        // anchored at paper white, independent of the scene shoulder.
        let scene = textureLoad(lighting, at, 0);
        let hud = textureLoad(overlay, at, 0);
        let light = max(scene.rgb,vec3(0.));
        let peak = max(light.r,max(light.g,light.b));
        let hue = light / max(.00001,peak);
        let energy = saturate(scene.a*levels.z)*smoothstep(.12,.79,peak);
        let diffuse = min(1.,peak)*levels.x*detail(peak);
        let nits = min(levels.y,diffuse+(levels.y-levels.x)*energy);
        // Sub-code-value relative dither ahead of Windows HDR quantisation.
        // Keep blacks, paper-white UI and the calibration chart deterministic.
        let noise=fract(52.982*fract(dot(p.xy,vec2(.06711056,.00583715))))-.5;
        let behind = hue*min(levels.y,nits*(1.+noise*0.003*DITHER*(1.-smoothstep(.97,1.,nits/levels.y))));
        let uncovered = 1.-saturate(hud.a);
        var result = behind*uncovered+hud.rgb*levels.x;
        if controls.flags.w > 1.5 && hud.a > 0. {
            // Reproduce native source-over opacity below paper white. Only
            // the uncovered portion of scene highlights can exceed it.
            let base = min(behind,vec3(levels.x));
            let composite = hud.rgb + encode(base/levels.x)*uncovered;
            result = decode(saturate(composite))*levels.x+(behind-base)*uncovered;
        }
        return vec4(clamp(result,vec3(0.),vec3(levels.y))/80.,1.);
    }
    let pixel = textureLoad(image, at, 0);
    var composite = decode(pixel.rgb);
    let coverage = select(1. - pixel.a, 0., controls.flags.z > .5);
    var source = composite;
    var energy = 1.;
    if controls.flags.y > .5 {
        let scene = textureLoad(lighting, at, 0);
        let rgb = saturate(scene.rgb);
        source = decode(rgb);
        // The attachment blended in linear light. Only the uncovered scene
        // carries sub-byte detail and contributes to the highlight colour.
        let residue = source - decode(round(rgb * 255.) / 255.);
        composite = select(saturate(composite + residue * coverage), source, pixel.a == 0.);
        energy = scene.a;
    }
    let peak = max(source.r, max(source.g, source.b));
    let boost = saturate(energy * levels.z) * smoothstep(.12, .79, peak);
    let extra = levels.x * (detail(peak) - 1.) + (levels.y - levels.x) * boost / max(.001,peak);
    let nits = composite * levels.x + source * (coverage * extra);
    return vec4<f32>(min(nits, vec3<f32>(levels.y)) / 80., 1.);
}
