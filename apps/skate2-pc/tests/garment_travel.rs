//! Check the shipping shader at the greatest drop for each long cut.
#[test]
fn lowered_denim_transports_the_rise_and_keeps_its_hem() {
    let shader = include_str!("../src/gpu_renderer/garment_fit.wgsl");
    let start = shader.find("fn denim_travel(").unwrap();
    let end = start + shader[start..].find("\n}").unwrap() + 2;
    let program = String::from(&shader[start..end])
        + r"
@group(0) @binding(1) var<storage,read_write> result:array<vec4<f32>,2>;
@compute @workgroup_size(1)
fn probe(){
    let rims=array<f32,7>(1.0122,.9854,1.0167,.9856,1.0155,.9864,.9889);
    var least=1.;
    var fixed=0.;
    var belt=0.;
    var biggest=0.;
    for (var i=0u;i<7u;i++){
        let rim=rims[i];
        for (var j=0u;j<4u;j++) {
            let cuff=array<f32,4>(0.,.21,.34,.50)[j];
            var last=.08;
            for (var k=81u;k<=1020u;k++){
                let y=.001*f32(k);
                let fit=y+denim_travel(y,cuff)*(.856-rim);
                if y<=max(.107,cuff+.042) {fixed=max(fixed,abs(fit-y));}
                if y>.835 {belt=max(belt,abs(fit-y-(.856-rim)));}
                least=min(least,1000.*(fit-last));
                biggest=max(biggest,1000.*(fit-last));
                last=fit;
            }
        }
    }
    result[0]=vec4<f32>(least,biggest,fixed,belt);
    result[1]=vec4<f32>(denim_travel(.705,0.),denim_travel(.705,.21),
                         denim_travel(.705,.34),denim_travel(.705,.50));
}
";
    let Some(actual) = run_probe(program) else {
        return;
    };
    // At minimum waist, no inverted or collapsed rows, even below knee.
    assert!(actual[0] > 0.28 && actual[1] < 1.001, "{actual:?}");
    assert!(actual[2] < 1e-6 && actual[3] < 1e-6, "{actual:?}");
    // A waistband-only ramp leaves the 705 mm inseam nearly stationary.
    for (movement, minimum) in actual[4..].iter().zip([0.99, 0.93, 0.8, 0.5]) {
        assert!(*movement >= minimum, "{actual:?}");
    }
}

#[test]
fn boxer_panel_and_denim_stay_continuous_through_the_first_step() {
    let shader = include_str!("../src/gpu_renderer/garment_fit.wgsl");
    let start = shader.find("fn boxer_radius(").unwrap();
    let end = shader.find("fn trouser_radius(").unwrap();
    let end = end + shader[end..].find("\n}").unwrap() + 2;
    let program = String::from(&shader[start..end])
        + r"
@group(0) @binding(1) var<storage,read_write> result:array<vec4<f32>,2>;
@compute @workgroup_size(1)
fn probe(){
    var inward=0.;
    var clearance=1.;
    var jump=0.;
    var distortion=0.;
    for(var i=0u;i<3u;i++){
        let dir=array<vec2<f32>,3>(vec2<f32>(1.,0.),vec2<f32>(0.,1.),vec2<f32>(0.,-1.))[i];
        for(var j=0u;j<2u;j++){
            let size=f32(j)*.5;
            let rim=vec2<f32>(select(.106,.130,i==0u)+size*.05,select(1.031,1.054,i==0u));
            var last=0.;
            var belt=0.;
            for(var k=0u;k<=200u;k++){
                let drop=.001*f32(k);
                let radius=boxer_radius(dir,1.055-drop,rim,size);
                inward=max(inward,last-radius);
                last=radius;
                let edge=boxer_radius(dir,1.016-drop,rim,size);
                let fit=trouser_radius(.165,edge,.012,drop,0.);
                clearance=min(clearance,fit-edge);
                if k>0u {jump=max(jump,abs(fit-belt));}
                belt=fit;
                distortion=max(distortion,abs(trouser_radius(.166,edge,.10,drop,0.)-.166));
            }
        }
    }
    result[0]=vec4<f32>(inward,clearance,jump,distortion);
    result[1]=vec4<f32>(0.);
}
";
    let Some(actual) = run_probe(program) else {
        return;
    };
    // No reversal between the elastic and belt. Leave room for cloth,
    // limit the change per millimetre and keep the original seat below.
    assert!(actual[0] < 1e-6 && actual[1] >= 0.0064, "{actual:?}");
    assert!(actual[2] < 0.002 && actual[3] < 1e-6, "{actual:?}");
}

fn run_probe(program: String) -> Option<Vec<f32>> {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle().with_env());
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&Default::default())) else {
        eprintln!("No adapter available for the rise probe");
        return None;
    };
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let error_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("rise regression"),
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
    Some(actual)
}
