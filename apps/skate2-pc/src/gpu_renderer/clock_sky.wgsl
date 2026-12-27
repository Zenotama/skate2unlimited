// Unlimited sky colours use the original gamma-2 palette. The authored
// signed detail map and solar profile alpha are data, never RGB light.
const LINEAR_SKIES:bool=true;
fn sky_light(c:vec3<f32>)->vec3<f32>{
    return select(c,c*c,LINEAR_SKIES);
}
fn sky_gain(v:f32)->f32{
    return select(v,v*v,LINEAR_SKIES);
}
fn sky_output(c:vec3<f32>)->vec3<f32>{
    return select(c*c,c,LINEAR_SKIES);
}
fn clock_sky(direction:vec3<f32>,native:vec3<f32>)->vec3<f32>{
    let sun=globals.solar.xyz;
    if globals.solar.w<=0. {return sky_light(native);}
    let v=normalize(direction);
    let sky=max(v.y,0.);
    let horizon=exp(-sky*5.);
    let facing=max(0.,dot(v,sun));
    let clear=1.-clamp(globals.animation_time.w,0.,1.);
    let day=smoothstep(-.17,.25,sun.y);
    let dusk=1.-smoothstep(.01,.32,abs(sun.y));
    let dawn=globals.solar.w<13.;
    let twilight=mix(sky_light(vec3<f32>(.34,.26,.52)),sky_light(select(vec3<f32>(1.,.43,.16),vec3<f32>(1.,.62,.46),dawn)),horizon);
    var night=mix(sky_light(vec3<f32>(.036,.063,.16)),sky_light(vec3<f32>(.23,.32,.47)),horizon);
    let cell=v*370.;
    let rnd=city_hash(floor(cell));
    let dist=length(fract(cell)-vec3<f32>(.5));
    let stars=smoothstep(.985,1.,rnd)*(1.-smoothstep(.08,.44,dist))*smoothstep(.03,.32,sky);
    let moon=length(v+sun);
    let disc=1.-smoothstep(.019,.022,moon);
    let craters=city_hash(floor((v+sun)*280.));
    let above=smoothstep(-.008,.014,v.y);
    night+=clear*sky_light(vec3<f32>(.85,.92,1.)*(stars*1.6+above*(disc*(1.55+.24*craters)+.46*exp(-moon*17.))));
    let blue=mix(sky_light(vec3<f32>(.065,.265,.59)),sky_light(vec3<f32>(.71,.815,.90)),horizon);
    // Keep the stock texture, including its baked clouds, in Vanilla only.
    let forward_air=pow(facing,4.)*(.052+.085*horizon);
    let sky_tint=blue+sky_light(vec3<f32>(.14,.13,.095)*(1.-sky)*.54)+sky_light(vec3<f32>(1.,.88,.68)*forward_air);
    var col=mix(night,sky_tint,day);
    col=mix(col,twilight*sky_gain(.72+.44*facing)+sky_gain(.10)*sky_tint,dusk*(.35+.62*horizon));
    let radius=length(v-sun);
    let glow=exp(-radius*6.)*.46+exp(-radius*32.)*.54;
    col+=clear*above*mix(vec3<f32>(1.),sky_light(vec3<f32>(1.,.58,.23)),dusk)*sky_gain(glow+1.5*(1.-smoothstep(.012,.015,radius)));
    // March from the camera toward the visible horizon through a bounded
    // layer. The step is longer for grazing rays, with a haze fade at 4 km.
    let eye=globals.view_position.xyz;
    if globals.animation_time.w<=0. || sky<=.035 || eye.y>=CLOUD_BASE+CLOUD_DEPTH {return col;}
    let near=max(0.,(CLOUD_BASE-eye.y)/sky);
    let far=min(4300.,(CLOUD_BASE+CLOUD_DEPTH-eye.y)/sky);
    if near>=far {return col;}
    let ds=(far-near)/16.;
    // Sunset still lights cloud tops after the ground loses direct sun.
    // Fade the directional term before changing to the opposite moon.
    let source=select(-sun,sun,sun.y>=-.075);
    let directional=smoothstep(0.,.095,abs(sun.y+.075));
    let light_step=source*56.;
    let rim=pow(max(0.,dot(v,source)),12.);
    let direct=mix(sky_light(vec3<f32>(.21,.27,.43)),sky_light(vec3<f32>(1.,.986,.96)),day);
    let light=mix(direct,sky_light(vec3<f32>(1.,.52,.26)),dusk)*sky_gain(.81+.49*rim)*directional;
    let fill=mix(sky_light(vec3<f32>(.045,.068,.131)),sky_light(vec3<f32>(.36,.47,.61)),day);
    let air=1.-smoothstep(1600.,4300.,near);
    var transmittance=1.;
    var scattered=vec3<f32>(0.);
    for(var i=0;i<16;i++){
        let point=eye+v*(near+ds*(f32(i)+.5));
        let p=cloud_coord(point);
        let mass=cloud_mass(p);
        if mass<.002 {continue;}
        // Taper fine erosion at distance to limit aliasing near the horizon.
        // Advect irregular billows in volume space, never in screen space.
        let detail=textureSampleLevel(cloud_volume,cloud_sampler,p*vec3<f32>(4.7,.71,4.7),0.).rg;
        let fine=textureSampleLevel(cloud_volume,cloud_sampler,p.zyx*vec3<f32>(13.1,1.7,13.1),0.).y;
        let erosion=(detail.x-.5)*.48+(detail.y-.5)*.57
            +(fine-.5)*.32*(1.-smoothstep(900.,2400.,near));
        let density=smoothstep(.14,.69,mass+erosion)*smoothstep(.0,.18,mass);
        // Approximate the light path through the neighbouring cloud. Thin
        // edges transmit more sunlight than the dense underside.
        let toward_light=cloud_mass(cloud_coord(point+light_step));
        let lit=exp(-1.94*toward_light-.64*density);
        let ambient=fill*sky_gain(.68+.51*p.y+.16*erosion);
        let incoming=ambient+light*lit;
        let alpha=1.-exp(-density*ds*.032);
        scattered+=transmittance*alpha*incoming;
        transmittance*=1.-alpha;
        if transmittance<.012 {break;}
    }
    let distant=mix(col,sky_light(vec3<f32>(.65,.74,.88)),day*.23);
    let fog=smoothstep(850.,3600.,near);
    let cloudy=col*transmittance+mix(scattered,distant*(1.-transmittance),fog);
    return mix(col,cloudy,air*globals.animation_time.w);
}
