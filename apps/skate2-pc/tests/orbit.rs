//! Regression for a front-right impact leaving an eye at its old position.
//! Use the shipped WGSL for the socket, the detached frame and tether.
#[test]
fn orbital_impact() {
    let fit = include_str!("../src/gpu_renderer/garment_fit.wgsl");
    let section = |start: &str, end: &str| {
        let rest = &fit[fit.find(start).unwrap()..];
        &rest[..rest.find(end).unwrap()]
    };
    let program=[
        r"struct Stamp {injuries:array<vec4<f32>,154>}
var<private> stamp:Stamp;
@group(0) @binding(1) var<storage,read_write> result:array<vec4<f32>,2>;
",
        section("fn skull_offset","fn fitted_world"),
        section("fn debris_rotation","fn loose_leg_basis"),
        r"@compute @workgroup_size(1)
fn probe(){
    stamp.injuries[50]=vec4<f32>(.5543,.621,.5543,2.);
    let r=socket_shift(true);
    let l=socket_shift(false);
    let eye=eye_centre(true);
    let reference=vec3<f32>(.031,1.648,.075);
    stamp.injuries[27]=vec4<f32>(0.,.990268,.139173,0.);
    stamp.injuries[29]=vec4<f32>(0.,1.,0.,2.16);
    let rot=debris_rotation(26u);
    result[0]=vec4<f32>(length(r),length(l),distance(eye,reference+r),distance(rot*eye,rot*(reference+r)));
    stamp.injuries[135]=vec4<f32>(3.,4.,5.,2.);
    stamp.injuries[140]=vec4<f32>(3.01,3.95,5.02,2.);
    let a=loose_eye(rot*eye,135u);
    stamp.injuries[135].w=3.;
    let b=loose_eye(rot*eye,135u);
    stamp.injuries[50].w=0.;
    result[1]=vec4<f32>(distance(a,rot*eye+vec3<f32>(.01,-.05,.02)),distance(b,stamp.injuries[140].xyz),length(socket_shift(true)),length(socket_shift(false)));
}"].concat();
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle().with_env());
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&Default::default())) else {
        eprintln!("No adapter available for the orbital impact probe");
        return;
    };
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let error_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("orbital impact regression"),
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
    let entries = [wgpu::BindGroupEntry {
        binding: 1,
        resource: output.as_entire_binding(),
    }];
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
    if let Some(error) = pollster::block_on(error_scope.pop()) {
        panic!("{error}");
    }

    assert!(
        actual[0] > 0.012 && actual[0] > actual[1] * 2.,
        "insufficient near-side displacement {actual:?}"
    );
    assert!(
        actual[2..].iter().all(|d| *d < 0.00001),
        "socket or tether drift {actual:?}"
    );
}
