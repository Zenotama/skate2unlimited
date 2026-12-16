// Horizontal period 2400 m. The vertical profile has a shallow base and
// tapers into the upper half. Only the horizontal coordinates drift.
const CLOUD_BASE = 340.;
const CLOUD_DEPTH = 155.;
fn cloud_coord(world:vec3<f32>)->vec3<f32>{
    let wind=globals.animation_time.x*vec2<f32>(3.6,1.23);
    let uv=(world.xz+wind)/2400.;
    return vec3<f32>(uv.x,(world.y-CLOUD_BASE)/CLOUD_DEPTH,uv.y);
}
fn cloud_mass(p:vec3<f32>)->f32{
    let uv=vec3<f32>(p.x,.17+.33*p.y,p.z);
    let cloud=textureSampleLevel(cloud_volume,cloud_sampler,uv,0.).rg;
    let shape=smoothstep(0.,.19,p.y)*(1.-smoothstep(.32,1.,p.y));
    return smoothstep(.49,.685,cloud.x+.115*(cloud.y-.5)-.27*(1.-shape))*shape;
}
// Four stratified samples on the same ray as the sky. Integrate only the
// broad envelope to keep the shadow stable over roads and moving actors.
fn cloud_transmission(world:vec3<f32>,light:vec3<f32>)->f32{
    if globals.animation_time.w<=0. || globals.solar.w<=0. || light.y<=.035 || world.y>=CLOUD_BASE+CLOUD_DEPTH {return 1.;}
    let origin=cloud_coord(world);
    let dxz=light.xz*(CLOUD_DEPTH/(2400.*light.y));
    let step=vec3<f32>(dxz.x,1.,dxz.y);
    let base=origin-step*origin.y;
    let amount=cloud_mass(base+step*.125)+cloud_mass(base+step*.375)
        +cloud_mass(base+step*.625)+cloud_mass(base+step*.875);
    let visible=exp(-amount*.95/max(.36,light.y));
    return mix(1.,visible,.68*smoothstep(.035,.25,light.y)*globals.animation_time.w);
}
