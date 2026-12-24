// Project into the resident material before shadowing, exposure and fog.
// No replacement pavement texture or planar disc on top of the street.
fn fracture_noise(p: vec2<f32>) -> f32 {
    let c = floor(p);
    let f = smoothstep(vec2<f32>(0.), vec2<f32>(1.), fract(p));
    let a = mix(blood_hash(c).x, blood_hash(c+vec2<f32>(1.,0.)).x, f.x);
    let b = mix(blood_hash(c+vec2<f32>(0.,1.)).x, blood_hash(c+1.).x, f.x);
    return mix(a, b, f.y)-0.5;
}

// Nearest two irregular pavement fragments. The difference of the distances
// defines the fracture. The third component varies the face brightness.
fn chipped_edge(p: vec2<f32>) -> vec3<f32> {
    var best = vec3<f32>(8.,8.,0.);
    for (var y=-1; y<=1; y++) {
        for (var x=-1; x<=1; x++) {
            let grid = vec2<f32>(f32(x),f32(y));
            let seed = blood_hash(floor(p)+grid);
            let d = length(grid+0.1+seed.xy*0.8-fract(p));
            if d<best.x {
                best = vec3<f32>(d,best.x,seed.z);
            } else { best.y = min(best.y,d); }
        }
    }
    return best;
}

var<private> ground_gloss: f32 = 1.;
fn ground_albedo(rgb: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    let base = stain_albedo(rgb, world);
    let mark = globals.travel_ground[0];
    if mark.w == 0. { return base; }
    let dx = dpdx(world);
    let dy = dpdy(world);
    let n = cross(dx,dy);
    let p = world-mark.xyz;
    if abs(n.y)<0.64*length(n) || abs(p.y)>0.82 || dot(p.xz,p.xz)>11. {return base;}
    if mark.w < 0. {
        // Soft chassis contact close to the tyres, including when CSM is off.
        let f = normalize(globals.travel_ground[1].xz);
        let local = abs(vec2<f32>(dot(p.xz,f),dot(p.xz,vec2<f32>(f.y,-f.x))));
        let edge = length(max(local-vec2<f32>(2.02,0.69),vec2<f32>(0.)));
        return base * (0.40+0.60*smoothstep(0.,0.56,edge));
    }
    let r = mark.w;
    let radial = length(p.xz);
    if radial>r+0.49 {return base;}
    let pixel = clamp(max(length(dx.xz),length(dy.xz)),0.002,0.042);
    let growth = smoothstep(0.,0.35,r);
    let grain = fracture_noise(p.xz*66.);
    let warp = 0.20*fracture_noise(p.xz*3.8)+0.059*fracture_noise(p.xz*15.)+0.024*grain;
    let cells = chipped_edge(p.xz*6.2+0.11*grain);
    let gap = cells.y-cells.x;
    let d = radial-r + growth*(warp+0.064*(cells.z-0.5));
    let band = 1.-smoothstep(0.,0.26+0.16*cells.z,abs(d));
    let width = max(0.014, pixel*4.);
    let joint = 1.-smoothstep(0.012,0.024+width,gap);
    let bevel = smoothstep(0.,width,gap)*(1.-smoothstep(width,0.11+width,gap));
    let face = 0.88+0.33*cells.z+0.19*grain+0.27*bevel-0.82*joint;
    let rubble = base*mix(1.,face,band*growth);
    // Ray distance to the far side of the bore. The exposed cut face is
    // deeper on the far wall and the foreground lip hides the near wall.
    let ray = world-globals.view_position.xyz;
    let dir = ray.xz/max(0.001,length(ray.xz));
    let b = dot(dir,p.xz);
    let run = sqrt(max(0.,b*b-2.*r*d+d*d))-b;
    let depth = max(0.,run)*abs(ray.y)/max(0.01,length(ray.xz));
    let strata = fracture_noise(vec2<f32>(p.x+p.z,depth*3.)*9.);
    ground_gloss = smoothstep(-pixel,0.04+pixel,d);
    let ledge = 1.-smoothstep(0.035,0.096,depth);
    let rock = mix(vec3<f32>(dot(rubble,vec3<f32>(0.25,0.62,0.13))),rubble,0.32);
    let wall = (rock*0.56+vec3<f32>(0.075,0.044,0.025)+rubble*ledge*0.38)*
        (0.86+0.46*strata+0.4*grain)*exp(-5.4*depth);
    let rim = rubble*(1.+0.42*exp(-max(0.,d)*37.)*growth);
    return mix(wall,rim,smoothstep(-pixel,pixel,d));
}
