use super::COMMON;

#[test]
fn linear_materials_keep_filtered_light_and_coverage() {
    let common = COMMON.replace("@group(0) @binding(0) var<uniform> globals: Globals;",
        "var<private> globals: Globals;");
    let values = compute_material(&format!("{common}{}", r"
@group(0) @binding(1) var<storage,read_write> result: array<vec4<f32>,2>;
@compute @workgroup_size(1) fn probe() {
    result[0]=albedo_texel(vec4(.5,.25,.125,.4));
    result[1]=vec4(srgb_light(vec3(.5,0.,1.)),1.);
}
"));
    for (v, expected) in values.iter().zip([0.5, 0.25, 0.125, 0.4, 0.214041, 0., 1., 1.]) {
        assert!((v - expected).abs() < 0.0001);
    }
}

/// Execute the production helper against the final programs' multiply-chain
/// Fresnel values, including a negative dot that the previous WRAP lookup
/// could fold back toward the facing end of its table.
#[test]
fn final_program_fresnel_and_specular_execute_on_gpu() {
    // The stock Fresnel case has no camera or weather override.
    let common=COMMON.replace("@group(0) @binding(0) var<uniform> globals: Globals;",
        "var<private> globals: Globals;");
    let actual=compute_material(&format!("{common}{}", r"
@group(0) @binding(1) var<storage,read_write> result: array<vec4<f32>,2>;
@compute @workgroup_size(1) fn probe() {
    let n=vec3<f32>(0.,0.,1.);
    result[0]=vec4<f32>(environment_fresnel(vec3<f32>(1.,0.,0.),n),
        environment_fresnel(n,n),environment_fresnel(vec3<f32>(0.8660254,0.,0.5),n),
        environment_fresnel(-n,n));
    result[1]=vec4<f32>(calculated_specular_term(n,n,n,vec3<f32>(1.,0.,0.),1.),1.);
}
"));
    let expected = [5., 1., 1.015625, 5., 16.2, 13.5, 9.45, 1.];
    for (actual, expected) in actual.iter().zip(expected) {
        assert!(
            (actual - expected).abs() < 0.00001,
            "native material value {actual} != {expected}"
        );
    }
}

#[test]
fn palette_round_trips_across_both_material_shoulders() {
    let values = compute_material(&format!("{}{}", include_str!("scene_tone.wgsl"), r"
@group(0) @binding(1) var<storage,read_write> result: array<vec4<f32>,2>;
@compute @workgroup_size(1) fn probe() {
    let v=vec3<f32>(.025,.5,1.25);
    let d=vec3<f32>(.2,.5,2.);
    result[0]=vec4<f32>(scene_tone(scene_from_palette(v,false),false),
        scene_tone(scene_from_palette(vec3<f32>(.84),true),true).x);
    result[1]=vec4<f32>(scene_tone(scene_from_palette(d,true),true),
        scene_tone(scene_from_palette(vec3<f32>(5.),true),true).x);
}
"));
    if values.is_empty() { return; }
    for (y, expected) in values.iter().zip([0.025, 0.5, 1.25, 0.84, 0.2, 0.5, 2., 3.5]) {
        assert!((y - expected).abs() < 0.00001, "{values:?}");
    }
}

#[test]
fn dynamic_highlights_keep_hue_and_reflections_follow_the_sky() {
    let common = COMMON.replace("@group(0) @binding(0) var<uniform> globals: Globals;",
        "var<private> globals: Globals;");
    let actual = compute_with_volume(&format!("{common}{}", r"
@group(0) @binding(1) var<storage,read_write> result: array<vec4<f32>,2>;
@compute @workgroup_size(1) fn probe() {
    let ray=vec3<f32>(0.,1.,0.);
    let cube=vec3<f32>(.6);
    let native=outdoor_reflection(cube,ray);
    globals.solar=vec4<f32>(0.,.9,-.43589,13.);
    let day=outdoor_reflection(cube,ray);
    result[0]=vec4<f32>(scene_tone(vec3<f32>(4.,2.,1.),dynamic_enabled()),1.);
    globals.solar=vec4<f32>(0.,-.9,.43589,1.);
    let night=outdoor_reflection(cube,ray);
    result[1]=vec4<f32>(native.x,day.b,night.b,night.r);
}
"), true);
    if actual.is_empty() {return;}
    assert!(actual[0] < 1. && actual[0] > 0.8);
    assert!((actual[0]-4.*actual[2]).abs()<0.00001);
    assert_eq!(actual[4],0.6);
    assert!(actual[5]>actual[6] && actual[6]>actual[7]);
}

#[test]
fn screen_reflections_follow_both_lighting_modes_and_reject_camera_cuts() {
    // Substitute a uniform red wall at four metres and an empty local cube.
    // Keep the production projection, marching, refinement and confidence.
    let common = COMMON
        .replace("@group(0) @binding(0) var<uniform> globals: Globals;", "var<private> globals: Globals;")
        .replace("@group(0) @binding(11) var<uniform> last_camera:LastCamera;", "var<private> last_camera:LastCamera;")
        .replace("textureDimensions(reflection_scene)", "extent")
        .replace("textureLoad(reflection_scene,", "wall(")
        .replace("textureSampleLevel(city_cube,cloud_sampler,ray,0.)", "vec4<f32>(0.)")
        .replace("textureSampleLevel(city_cube,cloud_sampler,dir,0.)", "vec4<f32>(0.)")
        .replace("textureSampleLevel(city_cube,cloud_sampler,axis,0.)", "vec4<f32>(0.)")
        .replace("textureDimensions(city_cube)", "vec2<u32>(1u)");
    let values = compute_material(&format!("{common}{}", r"
var<private> extent:vec2<u32>;
fn wall(pixel:vec2<i32>,level:i32)->vec4<f32> {return vec4(1.,0.,0.,4.);}
@group(0) @binding(1) var<storage,read_write> results:array<f32,8>;
fn trace()->f32 {
    return live_reflection(vec3(0.),vec3(0.,0.,2.),vec3(0.,0.,1.),1.).r;
}
@compute @workgroup_size(1) fn probe(){
    globals.camera_axes[2].w=1.;
    globals.clip_from_camera[2].w=1.;
    last_camera.clip=globals.clip_from_camera;
    for(var i=1u;i<=3u;i++){
        extent=vec2(640u,360u)*i;
        globals.solar.w=0.;
        results[i-1u]=trace();
        globals.solar.w=13.;
        results[i+2u]=trace();
    }
    last_camera.eye.x=4.;
    results[6]=trace();
    last_camera.eye.x=0.;
    extent=vec2(1u);
    results[7]=trace();
}
"));
    if values.is_empty() {return;}
    assert!(values[..6].iter().all(|&x| x>0.35 && x<=0.721), "{values:?}");
    assert_eq!(values[..3], values[3..6]);
    assert_eq!(values[6..], [0.,0.]);
}

#[test]
fn city_lamps_reach_ground_and_objects_but_not_behind_the_car() {
    // Use the production light function with a private, controlled frame.
    let actual=compute_material(&format!("{}{}",include_str!("local_lights.wgsl"),r"
fn street_tile_size()->i32 {return 512;}
fn street_fetch(pixel:vec2<i32>)->f32 {return 1.;}
struct TestFrame {
    view_position: vec4<f32>,
    solar: vec4<f32>,
    animation_time: vec4<f32>,
    lamps: array<vec4<f32>,256>,
    light_grid: array<vec4<u32>,576>,
}
var<private> globals:TestFrame;
@group(0) @binding(1) var<storage,read_write> result: array<vec4<f32>,2>;
@compute @workgroup_size(1) fn probe() {
    let up=vec3<f32>(0.,1.,0.);
    let wall=vec3<f32>(0.,0.,-1.);
    let grey=vec3<f32>(.3);
    globals.solar=vec4<f32>(0.,-1.,0.,1.);
    globals.light_grid[300].x=1u;
    globals.light_grid[276].x=1u;
    globals.lamps[0]=vec4<f32>(0.,8.,0.,3.);
    globals.lamps[1]=vec4<f32>(1.,-1.,0.,17.);
    result[0]=vec4<f32>(artificial_light(vec3<f32>(0.),up,grey),0.);
    result[0].w=artificial_light(vec3<f32>(0.,2.,3.),wall,grey).x;
    globals.lamps[0]=vec4<f32>(0.,.65,0.,1.);
    globals.lamps[1]=vec4<f32>(0.,-.067,1.,23.);
    result[1].x=artificial_light(vec3<f32>(.65,0.,6.),up,grey).x;
    result[1].y=artificial_light(vec3<f32>(.65,1.,6.),wall,grey).x;
    result[1].z=artificial_light(vec3<f32>(0.,0.,-4.),up,grey).x;
    globals.solar=vec4<f32>(0.,1.,0.,13.);
    result[1].w=artificial_light(vec3<f32>(.65,0.,6.),up,grey).x;
}
"));
    if actual.is_empty() {return;}
    assert!(actual[0]>actual[1] && actual[1]>actual[2] && actual[2]>0.);
    assert!(actual[3..6].iter().all(|&c| c>0.05), "{actual:?}");
    assert_eq!(&actual[6..], &[0.,0.]);
}

#[test]
fn city_lamp_gloss_and_lens_follow_geometry() {
    let actual=compute_material(&format!("{}{}",include_str!("local_lights.wgsl"),r"
fn street_tile_size()->i32 {return 512;}
fn street_fetch(pixel:vec2<i32>)->f32 {return 1.;}
struct TestFrame {
    view_position: vec4<f32>,
    solar: vec4<f32>,
    animation_time: vec4<f32>,
    lamps: array<vec4<f32>,256>,
    light_grid: array<vec4<u32>,576>,
}
var<private> globals:TestFrame;
@group(0) @binding(1) var<storage,read_write> result: array<vec4<f32>,2>;
@compute @workgroup_size(1) fn probe() {
    let up=vec3<f32>(0.,1.,0.);
    let pos=vec3<f32>(0.);
    let grey=vec3<f32>(.18);
    globals.solar=vec4<f32>(0.,-1.,0.,1.);
    globals.view_position=vec4<f32>(0.,4.,0.,1.);
    globals.light_grid[300].w=0x80000000u;
    globals.lamps[254]=vec4<f32>(0.,8.,0.,3.);
    globals.lamps[255]=vec4<f32>(1.,-1.,0.,18.);
    result[0].x=artificial_light(pos,up,grey).x;
    result[0].y=lamp_material(pos,up,grey,vec2<f32>(1.,.88)).x;
    globals.lamps[255].x=.5;
    result[0].z=artificial_light(pos,up,grey).x;
    globals.lamps[254]=vec4<f32>(.61,.69,0.,1.);
    globals.lamps[255]=vec4<f32>(0.,-.067,1.,23.);
    let axis=vec3<f32>(0.,0.,1.);
    result[1].x=artificial_light(vec3<f32>(.61,.69,0.),axis,grey).x;
    result[1].y=artificial_light(vec3<f32>(0.,.69,0.),axis,grey).x;
}
"));
    if actual.is_empty() {return;}
    assert!(actual[1]>actual[0] && actual[0]>0.);
    assert!((actual[0]*0.5-actual[2]).abs()<0.0001);
    assert!(actual[4]>1. && actual[5]==0.);
}

#[test]
fn each_street_shadow_attenuates_only_its_own_lamp() {
    let actual=compute_material(&format!("{}{}",include_str!("local_lights.wgsl"),r"
fn street_tile_size()->i32 {return 512;}
fn street_fetch(pixel:vec2<i32>)->f32 {return select(1.,0.91,pixel.x<512);}
struct TestFrame {
    view_position: vec4<f32>,
    solar: vec4<f32>,
    animation_time: vec4<f32>,
    lamps: array<vec4<f32>,256>,
    light_grid: array<vec4<u32>,576>,
}
var<private> globals:TestFrame;
@group(0) @binding(1) var<storage,read_write> result: array<vec4<f32>,2>;
@compute @workgroup_size(1) fn probe() {
    let up=vec3<f32>(0.,1.,0.);
    let grey=vec3<f32>(.3);
    globals.solar=vec4<f32>(0.,-1.,0.,1.);
    globals.light_grid[300].y=1u;
    globals.lamps[64]=vec4<f32>(0.,8.,0.,3.);
    globals.lamps[65]=vec4<f32>(1.,0.,1.,18.);
    result[0].x=artificial_light(vec3<f32>(0.),up,grey).x;
    globals.lamps[66]=globals.lamps[64];
    globals.lamps[67]=vec4<f32>(1.,1.,1.,18.);
    globals.light_grid[300].y=2u;
    result[0].y=artificial_light(vec3<f32>(0.),up,grey).x;
    globals.light_grid[300].y=3u;
    result[0].z=artificial_light(vec3<f32>(0.),up,grey).x;
    globals.lamps[65].z=0.;
    result[0].w=artificial_light(vec3<f32>(0.),up,grey).x;
}
"));
    if actual.is_empty() {return;}
    assert!(actual[1]>0.1 && actual[0]<actual[1]*0.1, "{actual:?}");
    assert!((actual[2]-actual[0]-actual[1]).abs()<0.0001);
    assert!((actual[3]-2.*actual[1]).abs()<0.0001);
}

#[test]
fn penumbra_opens_with_distance_and_haze_thins_at_altitude() {
    let actual=compute_material(&format!("{COMMON}{}",r"
@group(0) @binding(1) var<storage,read_write> result: array<vec4<f32>,2>;
@compute @workgroup_size(1) fn probe() {
    result[0]=vec4<f32>(penumbra_width(0.,10.,.8),penumbra_width(12.,10.,.8),
                       penumbra_width(40.,10.,.8),penumbra_width(400.,10.,.8));
    result[1]=vec4<f32>(air_column(-40.,-40.),air_column(120.,120.),
                       air_column(-45.,20.),air_column(20.,-45.));
}
"));
    if actual.is_empty() {return;}
    assert_eq!(actual[0],0.);
    assert!(actual[1]>0. && actual[1]<actual[2] && actual[2]<actual[3]);
    assert_eq!(actual[3],3.5);
    assert!(actual[4]>actual[5] && actual[5]>0.);
    assert_eq!(actual[6],actual[7]);
}

#[test]
fn clear_sky_ignores_baked_clouds_and_wind_only_in_dynamic() {
    let common=COMMON.replace("@group(0) @binding(0) var<uniform> globals: Globals;",
        "var<private> globals: Globals;");
    let actual=compute_with_volume(&format!("{common}{}{}",super::SKY_VS,r"
@group(0) @binding(1) var<storage,read_write> result: array<vec4<f32>,2>;
@compute @workgroup_size(1) fn probe() {
    let direction=vec3<f32>(.2,.4,.8);
    let stock=vec3<f32>(.12,.32,.75);
    result[0]=vec4<f32>(sky_output(clock_sky(direction,stock)),0.);
    for(var i=0;i<4;i++){
        let a=f32(i)*1.5707963;
        globals.solar=vec4<f32>(sin(a),cos(a),0.,1.+f32(i)*6.);
        globals.animation_time.x=0.;
        let first=clock_sky(direction,stock);
        globals.animation_time.x=80.;
        result[1][i]=distance(first,clock_sky(direction,vec3<f32>(1.)));
    }
}
"),true);
    if actual.is_empty() {return;}
    for (value, expected) in actual.iter().zip([0.12_f32,0.32,0.75]) {
        assert!((value-expected*expected).abs()<1.0e-6_f32);
    }
    assert_eq!(&actual[4..], &[0.;4]);
}

#[test]
fn sky_palette_filters_light_only_when_enabled() {
    for (enabled, midpoint) in [(true, 0.5), (false, 0.25)] {
        let sky = super::SKY_VS.replace(
            "const LINEAR_SKIES:bool=true;",
            &format!("const LINEAR_SKIES:bool={enabled};"),
        );
        let values = compute_material(&format!("{COMMON}{sky}{}", r"
@group(0) @binding(1) var<storage,read_write> result: array<vec4<f32>,2>;
@compute @workgroup_size(1) fn probe() {
    let lo=sky_light(vec3<f32>(0.,.5,1.));
    let hi=sky_light(vec3<f32>(1.,.5,0.));
    result[0]=vec4(sky_output(mix(lo,hi,.5)),sky_gain(.5));
    result[1]=vec4(sky_output(sky_light(vec3<f32>(.5,1.,2.))),1.);
}
"));
        if values.is_empty() { return; }
        assert_eq!(&values[..3], &[midpoint, 0.25, midpoint]);
        assert_eq!(values[3], if enabled { 0.25 } else { 0.5 });
        assert_eq!(&values[4..], &[0.25, 1., 4., 1.]);
    }
}

#[test]
fn cloud_shadows_move_and_leave_vanilla_unchanged() {
    let common = COMMON.replace("@group(0) @binding(0) var<uniform> globals: Globals;",
        "var<private> globals: Globals;");
    let sampled = compute_with_volume(&format!("{common}{}", r"
@group(0) @binding(1) var<storage,read_write> result: array<vec4<f32>,2>;
@compute @workgroup_size(1) fn probe() {
    let light=vec3<f32>(0.,1.,0.);
    let origin=vec3<f32>(0.);
    let vanilla=cloud_transmission(origin,light);
    globals.solar=vec4<f32>(light,13.);
    let clear=cloud_transmission(origin,light);
    globals.animation_time.w=1.;
    var lo=1.;
    var hi=0.;
    var change=0.;
    for(var i=0;i<48;i++){
        let p=vec3<f32>(50.*f32(i),0.,540.);
        globals.animation_time.x=0.;
        let a=cloud_transmission(p,light);
        globals.animation_time.x=45.;
        let b=cloud_transmission(p,light);
        lo=min(lo,a);
        hi=max(hi,a);
        change=max(change,abs(a-b));
    }
    result[0]=vec4<f32>(vanilla,lo,hi,change);
    result[1]=vec4<f32>(cloud_mass(vec3<f32>(.37,0.,.24)),cloud_mass(vec3<f32>(.81,1.,.7)),clear,0.);
}
"), true);
    if sampled.is_empty() {return;}
    assert_eq!(sampled[0],1.);
    assert!(sampled[1]<0.8 && sampled[2]>0.95 && sampled[3]>0.15, "{sampled:?}");
    assert_eq!(&sampled[4..6], &[0.,0.]);
    assert_eq!(sampled[6],1.);
}

#[test]
fn street_mist_obeys_camera_depth_shadow_tiles_and_fixture_fade() {
    // The first tile is occluded, the adjacent one clear. Exercise the
    // actual view-ray integration with deterministic atlas contents.
    let outdoor = include_str!("outdoor.wgsl")
        .replace("@group(0) @binding(0) var<uniform> p:Params;", "var<private> p:Params;")
        .replace("@binding(1) var depth", "@binding(10) var depth")
        .replace("textureDimensions(street).x", "2048u")
        .replace("textureLoad(street,origin+pixel,0)", "select(0.,1.,origin.x+pixel.x>=512)");
    let samples = compute_material(&format!("{}\n{outdoor}\n{}", include_str!("scene_tone.wgsl"), r"
@group(0) @binding(1) var<storage,read_write> result:array<vec4<f32>,2>;
@compute @workgroup_size(1) fn probe() {
    let ray=vec3(0.,0.,1.);
    p.field_size.w=23.;
    p.mist=vec4(1.,0.,1.,1.);
    p.fixtures[0]=vec4(0.,6.,18.,1.);
    p.fixtures[1]=p.fixtures[0];
    result[0].x=lamp_light(ray,50.,.001);
    p.mist.w=2.;
    result[0].y=lamp_light(ray,50.,.001);
    result[0].z=lamp_light(ray,7.,.001);
    p.fixtures[1].w=.5;
    result[0].w=lamp_light(ray,50.,.001);
    p.field_size.w=12.;
    result[1].x=lamp_light(ray,50.,.001);
    result[1].y=air_path(0.,180.);
    result[1].z=air_path(.028,180.);
    result[1].w=mist_layer(vec3(8.,4.,2.),4.);
}
"));
    if samples.is_empty() {
        return;
    }
    assert_eq!(samples[0], 0.);
    assert!(samples[1] > 0.);
    assert_eq!(samples[2], 0.);
    assert!((samples[3] - 0.5 * samples[1]).abs() < 1e-6);
    assert_eq!(samples[4], 0.);
    assert_eq!(samples[5], 180.);
    assert!((35.0..36.0).contains(&samples[6]));
    assert_eq!(samples[7], 1.);
}

fn compute_material(program:&str)->Vec<f32> {
    compute_with_volume(program, false)
}

fn compute_with_volume(program:&str, clouds: bool)->Vec<f32> {
    let instance = wgpu::Instance::default();
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&Default::default())) else {
        return Vec::new();
    };
    let (device, queue) =
        pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let error_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("environment material regression"),
        source: wgpu::ShaderSource::Wgsl(program.into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        cache: None,
        compilation_options: Default::default(),
        label: None,
        layout: None,
        module: &shader,
        entry_point: Some("probe"),
    });
    let output = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 32,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 32,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let volume=clouds.then(|| super::cloud_volume::Volume::new(&device,&queue));
    let mut entries=vec![wgpu::BindGroupEntry {binding:1, resource:output.as_entire_binding()}];
    if let Some(cloud)=&volume {
        entries.extend([cloud.texture(7),cloud.sampler(8)]);
    }
    let binding = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &binding, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&output, 0, &readback, 0, 32);
    queue.submit(Some(encoder.finish()));
    let (send, receive) = std::sync::mpsc::channel();
    readback
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |r| send.send(r).unwrap());
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    receive.recv().unwrap().unwrap();
    let bytes = readback.slice(..).get_mapped_range().unwrap();
    let actual: Vec<_> = bytes
        .chunks_exact(4)
        .map(|b| f32::from_ne_bytes(b.try_into().unwrap()))
        .collect();
    drop(bytes);
    readback.unmap();
    if let Some(error)=pollster::block_on(error_scope.pop()){panic!("{error}");}
    actual
}
