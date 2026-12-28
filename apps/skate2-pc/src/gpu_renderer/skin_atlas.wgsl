// Tileable pigment, vascular mottling, freckle density and surface height.
// Each lattice wraps before hashing so sampling across a tile is continuous.
@group(0) @binding(0) var atlas: texture_storage_2d<rgba8unorm,write>;

fn hash(cell: vec2<f32>, n: f32) -> vec3<f32> {
    let q = cell - n*floor(cell/n);
    var p = fract(q.xyx*vec3<f32>(.1031,.1030,.0973));
    p += vec3<f32>(dot(p,p.yxz+33.33));
    return fract((p.xxy+p.yxx)*p.zyx);
}

fn octave(uv: vec2<f32>, n: f32) -> f32 {
    let pos = uv*n;
    let b = floor(pos);
    let f = fract(pos);
    let s = f*f*(3.-2.*f);
    let a = mix(hash(b,n).x,hash(b+vec2<f32>(1.,0.),n).x,s.x);
    let c = mix(hash(b+vec2<f32>(0.,1.),n).x,hash(b+1.,n).x,s.x);
    return mix(a,c,s.y);
}

@compute @workgroup_size(8,8)
fn bake_skin(@builtin(global_invocation_id) id: vec3<u32>) {
    let dims = textureDimensions(atlas);
    if any(id.xy >= dims) {return;}
    let uv = (vec2<f32>(id.xy)+.5)/vec2<f32>(dims);
    let warp = vec2<f32>(octave(uv,23.),octave(uv+.524,37.))-.5;
    let q = uv+warp*.006;
    let pigment = .48*octave(q,11.)+.32*octave(q,53.)+.2*octave(q,128.);
    let blush = .54*octave(q+.19,19.)+.3*octave(q,93.)+.16*octave(q,312.);
    let grain = octave(q,1091.);
    let cluster = octave(q,9.);
    let scatter = octave(q,212.)+.23*(cluster-.5)+.13*(grain-.5);
    let freckles = smoothstep(.78,1.09,scatter);
    // Jittered follicle centres and slightly raised rims. Radius and depth
    // vary per follicle and the two crease directions are not orthogonal.
    let grid = q*688.;
    let seed = hash(floor(grid),688.);
    let dist = length(fract(grid)-(.27+.46*seed.xy));
    let radius = .08+.115*seed.z;
    let pit = 1.-smoothstep(.02,radius,dist);
    let lip = 1.-smoothstep(0.,.083,abs(dist-radius));
    let line = abs(octave(vec2<f32>(q.x+q.y*2.,q.y),332.)-.5);
    let crease = 1.-smoothstep(.0,.085,line);
    let height = .53+.24*(grain-.5)+.18*(octave(q,475.)-.5)
        -.29*pit+.048*lip-.068*crease;
    // Linear, untinted diffuse. Blue carries the localized melanin variation,
    // allowing the four finishes to share a single registered pore map.
    let rgb = vec3<f32>(.608+.086*(pigment-.5),.405+.061*(blush-.5),
                        .312+.032*(pigment-.5)-.105*freckles);
    textureStore(atlas,vec2<i32>(id.xy),vec4<f32>(rgb,height));
}
