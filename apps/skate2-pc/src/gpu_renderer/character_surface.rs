//! Final defaultcharacter/defaulthair programs, sharing stamp's material/SH/shadow owners.
use super::*;

pub(super) const HAIR_ATTRIBUTES:[wgpu::VertexAttribute;7]=wgpu::vertex_attr_array![
    0=>Float32x3,1=>Float32x2,2=>Uint8x4,3=>Uint8x4,4=>Float32x3,5=>Float32x3,6=>Float32x2];

impl GpuRenderer {
    /// Attach original material resources to the already owned character mesh.
    /// The ordinary palette, indexed draws, opacity and shadow owner are retained.
    pub(crate) fn bind_character_surface(&self,object:&mut GpuObject,geometry:&NativeMeshGeometry,
        normal:&GpuTexture,alpha:Option<&GpuTexture>,inputs:&stamp::Inputs)->RenderResult<()> {
        let character=object.character.as_ref().ok_or(CharacterGpuError::NotCharacterObject)?;
        let hair=character.family.is_hair();
        if !matches!(character.family,CharacterShaderFamily::Character|CharacterShaderFamily::Hair|CharacterShaderFamily::HairRopa|CharacterShaderFamily::Ropa){
            return Err("character surface material family".into());
        }
        if hair && alpha.is_none(){return Err(CharacterGpuError::HairAlphaBinding.into());}
        let base=vertex_bytes(geometry,character.palette_count,character.family)?;
        let (tangent,binormal)=stamp::vectors(geometry)?;
        let mut vertices=Vec::with_capacity(geometry.positions.len()*if hair{60}else{52});
        for (index,base) in base.chunks_exact(if hair{36}else{28}).enumerate(){
            vertices.extend_from_slice(&base[..28]);
            vertices.extend(tangent[index].iter().chain(&binormal[index]).flat_map(|v|v.to_ne_bytes()));
            if hair{vertices.extend_from_slice(&base[28..36]);}
        }
        self.bind_character_lighting(object,normal,alpha,inputs)?;
        object.mesh.vertices=self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor{
            label:Some("original character tangent/binormal surface stream"),contents:&vertices,
            usage:wgpu::BufferUsages::VERTEX|wgpu::BufferUsages::COPY_DST}).into();
        Ok(())
    }
}

// Final PS: defaultcharacter pc90 SH floor,106 rim,109 specular clamp;
// defaulthair pc51 rim,55 SH floor,67 specular clamp. UPDB's rim/spec differs.
pub(super) const SHADER:&str=r"
@group(3) @binding(8) var surface_alpha:texture_2d<f32>;
@group(3) @binding(9) var surface_alpha_sampler:sampler;
@vertex fn vs_surface_hair(@builtin(instance_index) piece:u32,@location(0) position:vec3<f32>,@location(1) uv:vec2<f32>,
    @location(2) weights:vec4<u32>,@location(3) indices:vec4<u32>,
    @location(4) tangent:vec3<f32>,@location(5) binormal:vec3<f32>,@location(6) alpha_uv:vec2<f32>)->Output {
    var result=surface_vertex(position,uv,weights,indices,tangent,binormal,piece);
    result.uv=vec4<f32>(uv,alpha_uv);return result;
}
fn is_jewelry()->bool {
    let tag=stamp.custom[13].w;
    return tag == -11. || tag == -12.;
}
fn jewelry_light(input:Output,world:vec3<f32>,view:vec3<f32>,light:vec3<f32>,
    ambient:vec3<f32>,key_diffuse:vec3<f32>,shadow:f32)->vec3<f32>{
    let jewelry=stamp.custom[13];
    // The tiny curved surfaces need a broad reflected sky and a narrow
    // highlight. Use the geometry normal so donor texture detail does
    // not interrupt reflections on the generated plug and septum.
    var normal=normalize(input.normal);
    let plug=stamp.custom[19];
    if plug.w!=0. {
        // The cap is a triangle fan. Bend its shading normal along the
        // radial bitangent, with a tighter roll at each machined edge.
        let offset=input.bind_position-gauge_center(plug);
        let axis=ear_axis(plug.xyz);
        let depth=dot(offset,axis);
        let r=length(offset-axis*depth)/(.0049*gauge_scale(plug));
        let outer=smoothstep(.86,1.,r);
        let inner=select(0.,1.-smoothstep(.71,.81,r),plug.w<0.);
        let slope=(.32*r+outer*.96-inner*1.08)*smoothstep(.0036,.00378,abs(depth)/gauge_depth(plug));
        normal=select(-normal,normal,dot(normal,view)>0.);
        normal=normalize(normal+input.binormal*sign(depth*axis.x)*slope);
    }
    let ray=reflect(-view,normal);
    let edge=pow(1.-clamp(dot(normal,view),0.,1.),4.);
    let glint=pow(max(0.,dot(ray,light)),36.)*shadow;
    let local=artificial_light(world,normal,jewelry.rgb);
    let sky=mix(vec3<f32>(.24,.22,.20),vec3<f32>(.78,.88,1.),smoothstep(-.12,.38,ray.y));
    let strip=1.-smoothstep(.02,.19,abs(ray.y+.3));
    let metal=mix(jewelry.rgb,vec3<f32>(1.),edge*.32)*(sky+strip*.81+glint*1.6);
    let plastic=jewelry.rgb*(ambient+key_diffuse+.09)+vec3<f32>(.28*glint+.07*edge);
    return select(plastic,metal*clamp(.35+ambient.g+key_diffuse.g,.36,1.3),jewelry.w == -11.)+local;
}
fn surface_colour(input:Output,hair:bool,hair_ropa:bool)->vec4<f32>{
    dust_cut(input.relative);
    let sample=albedo_sample(diffuse,diffuse_sampler,grip_uv(input.uv.xy,input.bind_position));
    var colour=vec4(sample.rgb,sample.a*sample.a);
    // PC port: Edit Griptape's colour over a deck's top face, as `cas_colour` lays it.
    if stamp.custom[2].w>0. && all(input.uv.xy>=stamp.custom[3].xy) && all(input.uv.xy<=stamp.custom[3].zw) {
        colour=vec4<f32>(min(colour.xyz,vec3<f32>(stamp.custom[2].w))*stamp.custom[2].xyz,colour.a);
    }
    colour=vec4<f32>(board_finish(face_finish(iris_finish(colour.xyz,input.uv.xy,input.bind_position.x),input.bind_position),input.uv.xy,sqrt(sample.xyz),input.bind_position,surface_alpha,surface_alpha_sampler),colour.a);
    if !hair || stamp.injuries[50].w>0. {
        colour=vec4<f32>(wound_colour(colour.rgb,input.bind_position).xyz,colour.a);
    }
    let packed=textureSample(normal_map,normal_sampler,input.uv.xy);
    let xy=packed.ag*2.-vec2<f32>(1.);
    let z=sqrt(abs(1.-dot(xy,xy)));
    let n=normalize(xy.x*input.tangent+xy.y*input.binormal+z*input.normal);
    let view=normalize(-input.relative);let light=stamp.light.xyz;
    let rim=normalize(light*vec3<f32>(-1.,.2,-1.)-view);
    let world=vec4<f32>(input.relative+stamp.camera_lod.xyz,1.);
    var shadow=world_shadow_value(world);
    if !hair {shadow*=csm_shadow(world);}
    let facing=1.-clamp(dot(n,view),0.,1.);
    let key_fresnel=pow(facing,stamp.material[1].w);
    let rim_fresnel=pow(facing,stamp.material[0].z);
    let key_diffuse=character_key(input.relative+stamp.camera_lod.xyz)*clamp(dot(n,light),0.,1.)*stamp.material[1].xyz*shadow;
    let rim_diffuse=clamp(dot(n,rim)*rim_fresnel,0.,1.)*stamp.material[6].xyz;
    let ambient=irradiance(n)*stamp.material[5].w;
    let key_spec=pow(clamp(dot(view,reflect(-light,n)),0.,1.),stamp.material[2].w)*shadow;
    let rim_spec=pow(clamp(dot(view,reflect(-rim,n)),0.,1.),stamp.material[3].w);
    // Final defaulthair_ropa_defaultPS pc61 squares RGB only; pc67 uses
    // the original diffuse alpha. Ordinary hair squares all four lanes.
    var specular_mask=select(colour.a,sample.a,hair_ropa);
    let extra=textureSample(surface_alpha,surface_alpha_sampler,input.uv.xy);
    let separate=extra.r;
    // Mean squared coverage of Jake Brown's Skate 2 body and face
    // gloss channels, used only for the imported constant grey mask.
    // Deck custom[12].y identifies the bolt design. Its auxiliary texture
    // holds artwork, never a full-surface gloss map.
    if stamp.custom[12].w==3. {
        specular_mask=colour.a;
    } else if stamp.custom[12].y==2. {
        specular_mask=mix(.0105,.0367,smoothstep(1.42,1.54,input.bind_position.y));
    } else if stamp.custom[12].y>0. {
        specular_mask=separate*separate;
    } else if stamp.custom[12].y<0. && sample.a>=.999 {
        specular_mask=.012;
    }
    let spec=clamp((key_spec*stamp.material[2].xyz*key_fresnel+rim_spec*stamp.material[3].xyz*rim_fresnel)*specular_mask,vec3<f32>(0.),vec3<f32>(1.));
    if CHARACTER_LIGHT_VIEW>=4u && CHARACTER_LIGHT_VIEW<=6u {
        let p=vec2<f32>(dot(world_shadow.rows[0],world),dot(world_shadow.rows[1],world));
        let depth=dot(world_shadow.rows[2],world);
        let moments=textureSample(shadow_world,world_sampler,p*vec2<f32>(.5,-.5)+vec2<f32>(.5)).xy;
        if CHARACTER_LIGHT_VIEW==6u {
            let above=(world_shadow.rows[2].w-moments.x)/(-world_shadow.rows[2].y)-world.y;
            return vec4<f32>(clamp(above/5.,0.,1.),clamp(above/50.,0.,1.),clamp(above/500.,0.,1.),object.color.a);
        }
        if CHARACTER_LIGHT_VIEW==4u {return vec4<f32>(select(0.,1.,max(abs(p.x),abs(p.y))<.99),moments.y,select(0.,1.,moments.x>=depth),object.color.a);}
        return vec4<f32>(p*.5+vec2<f32>(.5),clamp(depth,0.,1.),object.color.a);
    }
    if CHARACTER_LIGHT_VIEW==1u {return vec4<f32>(select(csm_shadow(world),1.,hair),world_shadow_value(world),clamp(dot(n,light),0.,1.),object.color.a);}
    var lit=colour.xyz*(key_diffuse+ambient+rim_diffuse)+spec+artificial_light(world.xyz,n,colour.xyz);
    lit=hardware_light(input,key_diffuse,ambient,rim_diffuse,spec,lit);
    if is_jewelry() {
        lit=jewelry_light(input,world.xyz,view,light,ambient,key_diffuse,shadow);
    }
    if stamp.custom[6].w == -77. {
        lit=ce_lighting(sample.xyz,packed,extra,n,view,key_diffuse,ambient,rim_diffuse,world.xyz);
    }
    let x=(lit*(stamp.material[0].y*input.fog.a)+input.fog.xyz)*stamp.attributes[2].z;
    var alpha=object.color.a;
    if hair {alpha*=textureSample(surface_alpha,surface_alpha_sampler,input.uv.zw).r;}
    if stamp.custom[20].w==12. && input.uv.x < -14. {
        return vec4<f32>(max(vec3<f32>(.005)*input.fog.a+input.fog.xyz,vec3<f32>(0.)),object.color.a);
    }
    return vec4<f32>(max(x,vec3<f32>(0.)),alpha);
}
@fragment fn fs_surface(input:Output)->@location(0) vec4<f32>{
    let colour=surface_colour(input,false,false);if fractured(input) || gauge_opening(input){discard;}return colour;
}
@fragment fn fs_surface_ghost(input:Output)->@location(0) vec4<f32>{
    let colour=surface_colour(input,false,false);if object.color.a<.0039215689 || fractured(input) || gauge_opening(input){discard;}return colour;
}
@fragment fn fs_surface_hair(input:Output)->@location(0) vec4<f32>{return surface_colour(input,true,false);}
@fragment fn fs_surface_hair_ropa(input:Output)->@location(0) vec4<f32>{return surface_colour(input,true,true);}
";
