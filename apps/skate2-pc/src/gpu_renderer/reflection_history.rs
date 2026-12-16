//! Dynamic reflections use one reduced pre-HUD scene with linear camera depth.
//! Reproject through the same camera that produced that image, including replay FOV.
use wgpu::{BindGroupLayoutEntry, BindingType, ShaderStages};

pub(super) struct History {
    pub(super) probe: super::map_draw::city_probe::Probe,
    pub view: wgpu::TextureView,
    pub camera: wgpu::Buffer,
    reduce: wgpu::ComputePipeline,
    location: String,
    hour: Option<f32>,
}

pub(super) fn layout() -> [BindGroupLayoutEntry; 2] {
    [
        BindGroupLayoutEntry {
            binding: 10, visibility: ShaderStages::FRAGMENT, count: None,
            ty: BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2, multisampled: false,
            },
        },
        BindGroupLayoutEntry {
            binding: 11, visibility: ShaderStages::FRAGMENT, count: None,
            ty: BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false,
                min_binding_size: wgpu::BufferSize::new(80),
            },
        },
    ]
}

impl History {
    pub fn new(device: &wgpu::Device, multisampled: bool, diffuse:&wgpu::BindGroupLayout,
        rows:&wgpu::BindGroupLayout, dynamic:&wgpu::BindGroupLayout, street:&wgpu::TextureView) -> Self {
        let view = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Dynamic reflection scene and distance"),
            size: wgpu::Extent3d {width:640,height:360,depth_or_array_layers:1},
            mip_level_count:1, sample_count:1, dimension:wgpu::TextureDimension::D2,
            format:wgpu::TextureFormat::Rgba16Float,
            usage:wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
            view_formats:&[],
        }).create_view(&Default::default());
        let camera = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Dynamic reflection camera"),size:80,
            usage:wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation:false,
        });
        Self { probe:super::map_draw::city_probe::Probe::new(device,diffuse,rows,dynamic,street), view, camera, reduce: Self::pipeline(device, multisampled),
            location: String::new(), hour: None }
    }

    pub fn set_msaa(&mut self, device:&wgpu::Device, multisampled:bool) {
        self.reduce=Self::pipeline(device,multisampled);
        self.hour=None;
    }

    // A teleport can preserve camera coordinates in another map. Discard
    // the previous projection before rendering the first frame there.
    pub fn prepare(&mut self, encoder:&mut wgpu::CommandEncoder, location:&str, hour:Option<f32>) {
        let continuous=self.hour.zip(hour).is_some_and(|(a,b)| {
            let delta=(a-b).abs();
            delta.min((24.-delta).abs())<0.25
        });
        if !continuous || self.location!=location {
            self.probe.reset();
            encoder.clear_buffer(&self.camera,0,None);
        }
        if self.location!=location { location.clone_into(&mut self.location); }
        self.hour=hour;
    }

    fn pipeline(device:&wgpu::Device, multisampled:bool)->wgpu::ComputePipeline {
        let code = r"
@group(0) @binding(0) var scene:texture_2d<f32>;
@group(0) @binding(1) var depth:DEPTH_TYPE;
@group(0) @binding(2) var history:texture_storage_2d<rgba16float,write>;
@group(0) @binding(3) var<uniform> clip:mat4x4<f32>;
@compute @workgroup_size(8,8) fn reduce(@builtin(global_invocation_id) id:vec3<u32>) {
    let uv=(vec2<f32>(id.xy)+.5)/vec2<f32>(textureDimensions(history));
    let p=vec2<i32>(uv*vec2<f32>(textureDimensions(depth)));
    var z=textureLoad(depth,p,0);
    RESOLVE_DEPTH
    let row_w=vec3<f32>(clip[0].w,clip[1].w,clip[2].w);
    let row_z=vec3<f32>(clip[0].z,clip[1].z,clip[2].z);
    let a=dot(row_z,row_w)/max(dot(row_w,row_w),.000001);
    let b=clip[3].z-a*clip[3].w;
    let distance=select(0.,clamp(b/min(-.000001,z-a),0.,512.),z<.999999 && b<0.);
    let c=textureLoad(scene,vec2<i32>(uv*vec2<f32>(textureDimensions(scene))),0).rgb;
    textureStore(history,vec2<i32>(id.xy),vec4<f32>(clamp(c,vec3<f32>(0.),vec3<f32>(1.)),distance));
}".replace("RESOLVE_DEPTH", if multisampled {
            "for(var i=1u;i<textureNumSamples(depth);i++){z=min(z,textureLoad(depth,p,i32(i)));}"
        } else {""}).replace("DEPTH_TYPE", if multisampled {"texture_depth_multisampled_2d"} else {"texture_depth_2d"});
        let module=device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label:Some("Dynamic reflection resolve"),source:wgpu::ShaderSource::Wgsl(code.into()),
        });
        device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            module:&module,label:Some("Dynamic reflection resolve"),layout:None,entry_point:Some("reduce"),
            cache:None,compilation_options:Default::default(),
        })
    }

    pub fn record(&self, device:&wgpu::Device, encoder:&mut wgpu::CommandEncoder,
        scene:&wgpu::TextureView, depth:&wgpu::TextureView, camera:&wgpu::Buffer) {
        let group=device.create_bind_group(&wgpu::BindGroupDescriptor {
            label:Some("Dynamic reflection inputs"), layout:&self.reduce.get_bind_group_layout(0),
            entries:&[
                wgpu::BindGroupEntry{binding:0,resource:wgpu::BindingResource::TextureView(scene)},
                wgpu::BindGroupEntry{binding:1,resource:wgpu::BindingResource::TextureView(depth)},
                wgpu::BindGroupEntry{binding:2,resource:wgpu::BindingResource::TextureView(&self.view)},
                wgpu::BindGroupEntry{binding:3,resource:camera.as_entire_binding()},
            ],
        });
        encoder.copy_buffer_to_buffer(camera,0,&self.camera,0,80);
        let mut pass=encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
        pass.set_pipeline(&self.reduce);
        pass.set_bind_group(0,&group,&[]);
        pass.dispatch_workgroups(80,45,1);
    }
}
