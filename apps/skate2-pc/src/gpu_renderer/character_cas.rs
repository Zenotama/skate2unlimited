//! Distinct original CAS material programs; common skinning/lighting owners are
//! shared with character_surface. See edit-skater-room evidence for boundaries.
use super::*;
pub(crate) fn mode(effect: &str) -> Option<f32> {
    match effect {
        "cacstamp_cloth" | "cacstamp_cloth_ropa" => Some(0.),
        "cacstamp_skin" => Some(1.),
        "cacstamp_face" => Some(2.),
        "cacstamp_shift" => Some(3.),
        "cac_hair" | "cac_hair_ropa" => Some(4.),
        _ => None,
    }
}
pub(super) fn cas_vertex_bytes(geometry:&NativeMeshGeometry,palette_count:u16,family:CharacterShaderFamily)->Result<Vec<u8>,CharacterGpuError>{
        let base = vertex_bytes(geometry, palette_count, family)?;
        let (tangent, binormal) = stamp::vectors(geometry)?;
        // D3D::PatchVertexShaderToMatchVertexDeclaration82c43eb0..bc
        // supplies (0,0,0,1) for an absent semantic. Some original CAS cloth
        // meshes omit TEXCOORD1; its zero XY disables the decal branch.
        let uv = declared_uv(geometry, 1)?;
        let ear = ear_vertices(&geometry.positions, uv_attribute(geometry, 0)?);
        let mut vertices = Vec::with_capacity(geometry.positions.len() * 60);
        for (index, base) in base
            .chunks_exact(if family == CharacterShaderFamily::Hair {
                36
            } else {
                28
            })
            .enumerate()
        {
            vertices.extend_from_slice(&base[..28]);
            // All skinning paths reconstruct W from XYZ. Only the head reads
            // the spare byte, leaving the UVs (including decal UVs) untouched.
            if let Some(mask) = &ear {
                vertices[index * 60 + 23] = u8::from(mask[index]) * 255;
            }
            vertices.extend(
                tangent[index]
                    .iter()
                    .chain(&binormal[index])
                    .flat_map(|v| v.to_ne_bytes()),
            );
            vertices.extend(uv.map_or([0.0; 2], |uv| uv[index]).iter().flat_map(|v| v.to_ne_bytes()));
        }
    Ok(vertices)
}
// The front of each stock ear occupies a separate UV island. The back
// belongs to the scalp island. Weld the common perimeter for rotation,
// without entraining nearby scalp vertices at similar distances.
fn ear_vertices(positions: &[[f32; 3]], uv: &[[f32; 2]]) -> Option<Vec<bool>> {
    let key = |p: &[f32; 3]| p.map(f32::to_bits);
    let mut rim = std::collections::BTreeSet::new();
    for (p, &[u, v]) in positions.iter().zip(uv) {
        let [x, y, z] = *p;
        if (0.028..0.050).contains(&x.abs()) && (0.394..0.434).contains(&y)
            && (-0.021..0.007).contains(&z) && (0.19..0.35).contains(&(u - 0.5).abs())
            && (0.85..=1.0).contains(&v)
        {
            rim.insert(key(p));
        }
    }
    if rim.is_empty() { return None; }
    Some(positions.iter().map(|p| rim.contains(&key(p))).collect())
}

#[cfg(test)]
mod ear_tests {
    #[test]
    fn rotate_both_copies_of_the_rim_but_not_the_scalp() {
        let rim = [0.04, 0.42, -0.016];
        let scalp = [0.037, 0.42, -0.015];
        let ear = super::ear_vertices(&[rim, rim, scalp], &[[0.84, 0.91], [0.81, 0.35], [0.83, 0.35]]);
        assert_eq!(ear, Some(vec![true, true, false]));
    }
}

impl GpuRenderer {
    pub(crate) fn bind_cas_surface(
        &self,
        object: &mut GpuObject,
        geometry: &NativeMeshGeometry,
        normal: &GpuTexture,
        alpha: Option<&GpuTexture>,
        decal: Option<&GpuTexture>,
        decal2: Option<&GpuTexture>,
        inputs: &stamp::Inputs,
        custom: [[f32; 4]; 22],
        reference: &GpuTexture,
    ) -> RenderResult<()> {
        let character = object
            .character
            .as_ref()
            .ok_or(CharacterGpuError::NotCharacterObject)?;
        let vertices=cas_vertex_bytes(geometry,character.palette_count,character.family)?;
        self.bind_character_lighting_custom(
            object,
            normal,
            alpha,
            decal,
            decal2,
            inputs,
            Some(custom),
            Some(reference),
        )?;
        object.mesh.vertices = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("original CAS skin/tangent/decal stream"),
                contents: &vertices,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            })
            .into();
        Ok(())
    }
    pub(crate) fn set_character_fog(
        &self,
        object: &GpuObject,
        frame: super::super::FrameEnvironment,
    ) -> RenderResult<()> {
        let c = object
            .character
            .as_ref()
            .ok_or(CharacterGpuError::NotCharacterObject)?;
        let mut data = [0; 32];
        for (bytes, value) in data.chunks_exact_mut(4)
            .zip(frame.fog_k1.into_iter().chain(frame.actor_fog_colour())) {
            bytes.copy_from_slice(&value.to_ne_bytes());
        }
        self.character_uploads
            .write(&c.rows, ((MAX_BONES * 3 + 2) * 16) as u64, &data);
        Ok(())
    }
}
pub(super) const SHADER: &str = concat!(include_str!("complexion.wgsl"),r"
const CHARACTER_LIGHT_VIEW:u32=0u;
@group(3) @binding(10) var cas_decal:texture_2d<f32>;
@group(3) @binding(11) var cas_decal2:texture_2d<f32>;
@vertex fn vs_cas(@builtin(vertex_index) vertex:u32,@builtin(instance_index) piece:u32,@location(0) p:vec3<f32>,@location(1) uv:vec2<f32>,
 @location(2) w:vec4<u32>,@location(3) i:vec4<u32>,@location(4) t:vec3<f32>,
 @location(5) b:vec3<f32>,@location(6) uv2:vec2<f32>)->Output {
 if piece>=2048u {return soft_vertex(vertex,piece-2048u);}
 if piece>=1024u {return jet_vertex(vertex,piece-1024u);}
 if piece>=8u {return fragment_vertex(vertex,piece-8u);}
 var o=surface_vertex(p,uv,w,i,t,b,piece);
 var atlas=sock_uv(uv);
 if stamp.custom[20].w==1. && uv.x>=4. && uv.x<7.1 {
    atlas.x-=select(4.,6.,uv.x>=6.);
 }
 if stamp.custom[20].w==1. && uv.x>30. {
    let row=lining_row(uv);
    o.uv=vec4<f32>(uv.x-32.-4.*row,uv.y+.028*row,row,5.);return o;
 }
 if stamp.custom[20].w==1. && uv.x>23. {
    o.uv=vec4<f32>(atlas.x-24.,atlas.y,uv2.x,4.);return o;
 }
 o.uv=vec4<f32>(atlas,uv2);return o;
}
fn cas_tone(lit:vec3<f32>,fog:vec4<f32>)->vec3<f32>{
 let x=(lit*fog.a+fog.xyz)*stamp.attributes[2].z;
 return max(x,vec3<f32>(0.));
}
// Soft edges measured in bind-space metres. Fade subpixel threads at
// distance so the fine ribbing doesn't shimmer while skating.
fn sewing_line(distance:f32,half_width:f32,px:f32)->f32 {
    let blur=max(.0003,px*.55);
    let width=max(half_width,blur);
    return (1.-smoothstep(width-blur,width+blur,abs(distance)))*half_width/width;
}

fn boxer_tailoring(base:vec3<f32>,p:vec3<f32>,u:f32,depth:f32,style:f32,px:f32)->vec3<f32>{
    let y=p.y;
    let x=p.x;
    let fine=1.-smoothstep(.0008,.0035,px);
    let stitches=mix(.72,.5+.5*smoothstep(-.6,.0,sin(1131.*y)),fine);
    let front=smoothstep(.026,.088,p.z);
    let rear=smoothstep(.035,.084,-p.z);
    let side_seam=abs(p.z-.012+.009*smoothstep(.76,.98,y));
    let edge=min(side_seam,select(1.,abs(x),rear>.5));
    let thread=vec3<f32>(.17,.163,.154);
    var cloth=base;
    // Gathered cotton below the elastic, and twin-needle flat seams.
    let fold=u*207.345+2.3*sin(u*75.398)+6.*y;
    let gathered=smoothstep(.89,.985,y);
    cloth*=1.+gathered*(.043*sin(fold)+.029*cos(2.*fold));
    cloth*=1.-.26*sewing_line(edge,.0016,px)-.075*sewing_line(edge,.005,px);
    cloth+=thread*stitches*sewing_line(edge-.0036,.00078,px);
    let hem=1.-smoothstep(.742,.744,y);
    let double_hem=min(abs(y-.738),abs(y-.734));
    cloth*=1.-.14*hem-.21*sewing_line(y-.743,.001,px);
    cloth+=thread*sewing_line(double_hem,.00085,px)*(.8+.2*fine*cos(u*628.319));

    // A folded button placket with a curved, reinforced bottom edge.
    let arc=1.-smoothstep(.845,.877,y);
    let fly=x+.003-.017*arc;
    let mask=front*smoothstep(.841,.847,y);
    let opening=fly+.014;
    let fold_edge=fly-.017;
    let placket=(1.-smoothstep(.014,.017,abs(fly-.0015)))*mask;
    cloth=mix(cloth,vec3<f32>(dot(cloth,vec3<f32>(.30,.57,.13))),placket*.20);
    cloth*=1.-mask*(.45*sewing_line(opening,.0017,px)+.19*sewing_line(opening+.003,.003,px)
                  +.17*sewing_line(fold_edge,.0011,px));
    cloth+=thread*stitches*mask*(sewing_line(opening-.003,.001,px)+sewing_line(fold_edge+.003,.0008,px));
    cloth*=1.-.28*front*sewing_line(y-.846,.0016,px)*(1.-smoothstep(.015,.018,abs(fly)));
    let button=vec2<f32>(x+.002,y-select(.883,.944,y>.9135));
    let radius=length(button);
    let disk=front*(1.-smoothstep(.0052-px*.42,.0052+px*.42,radius));
    let holes=length(vec2<f32>(abs(button.x)-.0016,button.y));
    let pearl=select(.83,.32,style==3. || style==7.);
    let detail=.12*sewing_line(radius-.004,.0007,px)-.44*sewing_line(holes,.001,px);
    cloth*=1.-.55*front*sewing_line(length(button+vec2<f32>(0.,.0015)),.006,px);
    cloth=mix(cloth,vec3<f32>(pearl+detail)*vec3<f32>(1.,.978,.925),disk);

    // A separate knitted elastic, with two woven stripes and a small
    // stitched tab on the left front. Keep the print off the elastic.
    let light=style==5. || style==6. || style==8.;
    let trim=select(vec3<f32>(.105,.115,.138),vec3<f32>(.91,.897,.852),light);
    var stripe=select(vec3<f32>(.61,.626,.65),vec3<f32>(.12,.24,.42),light);
    if style==5. || style==8. {stripe=vec3<f32>(.68,.066,.10);}
    let rib=.92+.055*fine*cos(1709.0264*u)+.028*sin(301.593*u);
    var elastic=trim*rib;
    let bands=min(abs(depth-.007),abs(depth-.013));
    elastic=mix(elastic,stripe,sewing_line(bands,.00135,px)*.94);
    elastic*=1.-.23*sewing_line(depth-.026,.001,px);
    elastic+=thread*sewing_line(depth-.023,.0009,px)*(.75+.25*fine*sin(1055.575*u));
    let tab=vec2<f32>(x-.057,.015-depth);
    let label=front*(1.-smoothstep(.0,.001,max(abs(tab.x)-.014,abs(tab.y)-.010)));
    let chevron=sewing_line(abs(tab.x)*.69-tab.y-.002,.00125,px)*(1.-smoothstep(.006,.008,abs(tab.x)));
    elastic=mix(elastic,mix(vec3<f32>(.12,.13,.16),vec3<f32>(.94,.9,.78),chevron),label);
    cloth*=1.-.26*sewing_line(depth-.031,.0019,px);
    return clamp(mix(cloth,elastic,1.-smoothstep(.029,.031,depth)),vec3<f32>(0.),vec3<f32>(1.));
}
fn cas_colour(input:Output)->vec4<f32>{
 dust_cut(input.relative);
 let mode=stamp.custom[4].x;
 let uv=input.uv.zw;
 let decal_sample=textureSample(cas_decal,normal_sampler,uv);
 let dirt_sample=textureSample(cas_decal2,normal_sampler,input.uv.xy);
 let underwear=stamp.custom[21];
 // Generated belt and buckle UVs occupy three isolated bands above the garment's atlas.
 let belt=underwear.z>0. && input.uv.x>=8. && input.uv.x<=9. && input.uv.y>=8. && input.uv.y<13.;
 let metal=belt && input.uv.y>=10.;
 let cloth=stamp.custom[20].w==2.;
 let cloth_style=underwear.x;
 // A fixed fabric repeat across the whole boxer mesh.
 let p=input.bind_position;
 // Below the seat each leg gets its own wrap, with the seam on the
 // inside. Front and rear coordinates meet the upper panel continuously.
 let centre_z=mix(.015,.011,smoothstep(.78,.88,p.y));
 let outer=.5+atan2(p.x,centre_z-p.z)*.15915494;
 let side=select(-1.,1.,p.x>=0.);
 let thigh=.5+side*(.25-atan2(centre_z-p.z,abs(p.x)-.093)*.07957747);
 // Keep the weave straight down the fly and across the saddle.
 // Return to the cylindrical wrap around the outside of each thigh.
 let wrap=mix(thigh,outer,smoothstep(.787,.866,p.y));
 let width=abs(p.x)*1.30;
 let panel=.5+side*select(width,.5-width,p.z>=centre_z);
 let panel_weight=(1.-smoothstep(.055,.117,abs(p.x)))*(1.-smoothstep(.84,.93,p.y));
 let band_u=mix(wrap,panel,panel_weight);
 let band_v=1.-abs(fract((1.055-p.y)/.109)*2.-1.);
 let swatch_y=((clamp(cloth_style,1.,2.)-1.)*64.+2.5+band_v*59.)/128.;
 // Pattern units are roughly metres of cloth in bind pose. Integer repeats
 // keep the print continuous across the wrap, including staggered rows.
 let repeat=vec2<f32>(band_u*16.,(p.y-.745)/.052);
 let rate=abs(dpdx(repeat))+abs(dpdy(repeat));
 let aa=clamp(max(min(rate.x,.22),rate.y)*.5,.006,.14);
 let fabric_px=clamp(max(length(dpdx(p)),length(dpdy(p))),.00035,.008);
 let replace_underwear=cloth && cloth_style>0.;
 let alpha_uv=select(input.uv.xy,vec2<f32>(band_u,swatch_y),replace_underwear);
 let alpha_sample=textureSample(surface_alpha,surface_alpha_sampler,alpha_uv);
 let hair_alpha=textureSample(surface_alpha,surface_alpha_sampler,uv).r;
 let uv_dx=dpdx(uv);let uv_dy=dpdy(uv);
 var tattoo=stamp.custom[3];var tattoo_alpha=alpha_sample.g;
 var skin_damage=stamp.custom[6];
 if alpha_sample.r!=0. {tattoo=stamp.custom[2];tattoo_alpha=alpha_sample.r;skin_damage=stamp.custom[5];}
 // Unassigned skin and the sentinel slot must be white, never cell zero.
 var tattoo_index=8.;
 if tattoo_alpha>.8 {tattoo_index=tattoo.w;}else if tattoo_alpha>.6 {tattoo_index=tattoo.z;}
 else if tattoo_alpha>.4 {tattoo_index=tattoo.y;}else if tattoo_alpha>.2 {tattoo_index=tattoo.x;}
 let tattoo_scale=vec2<f32>(.25,.5);
 let tattoo_offset=vec2<f32>(.25*f32(i32(floor(tattoo_index))%4),select(0.,.5,tattoo_index>3.));
 // Derive the footprint before switching atlas cells. A filtered mask edge
 // must not select a low mip or pull ink through the neighbouring arm.
 let pad=min(vec2<f32>(.2),max(1./(vec2<f32>(textureDimensions(cas_decal))*tattoo_scale),
                             abs(uv_dx)+abs(uv_dy)));
 let tattoo_uv=clamp(uv,pad,vec2<f32>(1.)-pad)*tattoo_scale+tattoo_offset;
 let tattoo_sample=textureSampleGrad(cas_decal,normal_sampler,tattoo_uv,
                                    uv_dx*tattoo_scale,uv_dy*tattoo_scale);
 var sample=albedo_sample(diffuse,diffuse_sampler,grip_uv(input.uv.xy,input.bind_position));
 // Limit anisotropy across the inseam when the thighs separate. Use
 // a small neighbouring patch of the same atlas, anchored in garment
 // coordinates, keeping the fly, pockets and buckle on their native UVs.
 let area=length(cross(dpdx(input.relative),dpdy(input.relative)));
 let rest_area=length(cross(dpdx(p),dpdy(p)));
 let strain=smoothstep(1.55,3.9,area/max(rest_area,1.e-12));
 let seam=stamp.custom[20];
 if seam.w==1. && seam.x<0. {
   let bridge=(1.-smoothstep(.035,.115,abs(p.x)))*smoothstep(.45,.54,p.y)
       *(1.-smoothstep(seam.z-.225,seam.z-.123,p.y))*smoothstep(.01,.105,-seam.x);
   let patch_uv=input.uv.xy+vec2<f32>(p.x*.43,p.x*.11);
   let fabric_patch=albedo_texel(textureSampleBias(diffuse,normal_sampler,patch_uv,.35));
   let soft=albedo_texel(textureSampleBias(diffuse,normal_sampler,input.uv.xy,1.6));
   sample=vec4<f32>(mix(sample.rgb,mix(soft.rgb,fabric_patch.rgb,.62),bridge*strain),sample.a);
 }
 if seam.w==1. && input.uv.w>3.5 && input.uv.w<4.5 {
    let hem=cuff_height(p.x);
    let width=select(.052,.042,hem<.25);
    let t=(p.y-hem)/width;
    let rim=smoothstep(.0,.13,t)*(1.-smoothstep(.91,1.02,t));
    let seam_line=1.-smoothstep(.014,.05,abs(t-.86));
    let lining=mix(sample.rgb,vec3<f32>(.4489,.4624,.4761),.24);
    let gain=.76+.24*rim-.15*seam_line;
    sample=vec4<f32>(lining*gain*gain,sample.a);
 }
 if seam.w==1. && input.uv.w>4.5 && input.uv.w<5.5 {
    let row=input.uv.z;
    let lining=mix(sample.rgb,vec3<f32>(.4489,.4624,.4761),.24);
    let crease=1.-smoothstep(.01,.09,abs(row-.82));
    let gain=mix(.76,.24,smoothstep(.3,2.8,row))-.13*crease;
    sample=vec4<f32>(lining*gain*gain,0.);
 }
 let concealed=concealed_layer(p);
 if replace_underwear {
   var fabric=alpha_sample.xyz;
   if cloth_style>=5. {
     let stagger=vec2<f32>(fract(floor(repeat.y)*.5),0.);
     let cell=fract(repeat+stagger)-vec2<f32>(.5);
     if cloth_style==5. {
       // The folded upper arcs meet a tapered point. Alternate rows lean
       // in opposite directions like a tossed novelty print.
       let tilt=select(-.19,.19,stagger.x>0.);
       let h=vec2<f32>(abs(.982*cell.x-tilt*cell.y),.982*cell.y+tilt*cell.x);
       let arc=length(h-vec2<f32>(.144,.116))-.184;
       let point=.77*h.x-.638*(h.y+.346);
       let heart=select(arc,point,h.y<.116+(h.x-.144)*(-.83));
       fabric=mix(vec3<f32>(.97,.944,.90),vec3<f32>(.82,.055,.105),1.-smoothstep(-aa,aa,heart));
     } else if cloth_style==6. {
       let stripe=abs(fract(repeat.x*3.)-.5);
       let line=1.-smoothstep(.069-aa*2.,.069+aa*2.,stripe);
       fabric=mix(vec3<f32>(.67,.795,.912),vec3<f32>(.1,.22,.45),line);
     } else if cloth_style==7. {
       let dot_mask=1.-smoothstep(.145-aa*1.5,.145+aa*1.5,length(fract(repeat*1.5+
            vec2<f32>(fract(floor(repeat.y*1.5)*.5),0.))-vec2<f32>(.5)));
       fabric=mix(vec3<f32>(.075,.118,.225),vec3<f32>(.965,.94,.895),dot_mask);
     } else {
       let check=abs(fract(repeat*2.)-vec2<f32>(.5));
       let weave=smoothstep(vec2<f32>(.25-aa*2.),vec2<f32>(.25+aa*2.),check);
       fabric=mix(vec3<f32>(.955,.927,.885),vec3<f32>(.52,.076,.118),(weave.x+weave.y)*.5);
     }
     fabric*=.975+.025*sin(band_u*1043.)*cos(p.y*1250.);
   } else if cloth_style>=3. {
     let grain=.91+.09*sin(band_u*849.)*sin(band_v*167.);
     let thread=select(.13,.44,cloth_style>=4.);
     fabric=vec3<f32>(thread*grain);
   }
   fabric=boxer_tailoring(fabric,p,band_u,input.uv.y*.281,cloth_style,fabric_px);
   sample=vec4<f32>(fabric*fabric,.08);
 }
 // Generate a complete skin material in bind space. Tiny face submaterials
 // (eyes, mouth) and unrelated clothing share the shader but keep their maps.
 var skin=SkinSurface(sample.rgb,vec2<f32>(0.),1.,1.);
 let style=stamp.custom[19].x;
 if (mode==1. || mode==2.) && style>=1. && style<=4. && textureDimensions(diffuse,0).x>=128u {
    var pigment=sample.rgb;
    if fabric_px<.00165 {pigment=skin_pigment(input.uv.xy,pigment,fabric_px,style);}
    skin=skin_surface(pigment,p,fabric_px,style);
    sample=vec4<f32>(skin.albedo,sample.a);
 }
 let normal_detail=select(skin.relief,0.,replace_underwear);
 // PC port: custom[4].z, when set, stands for a diffuse with no specular mask in its alpha
 // (a linked Skate 3 data folder's skin, `cas_custom`).
 var colour=vec4<f32>(sample.xyz,1.);
 var diffuse_spec_mask=select(sample.a*sample.a,stamp.custom[4].z,stamp.custom[4].z>0.);
 // The retail Skate 3 head stores the mask separately and uses the base UVs.
 let face_spec_mask=dirt_sample.r;
 if belt {
   let t=fract(input.uv.y);
   var leather=vec3<f32>(.022,.017,.015);
   if underwear.z==2. {leather=vec3<f32>(.100,.037,.017);}
   if underwear.z==3. {leather=vec3<f32>(.278,.182,.096);}
   let run=(input.uv.x-8.)*39.;
   if underwear.z==4. {leather=vec3<f32>(.215,.022,.032);}
   if underwear.z==5. {leather=vec3<f32>(.12,.145,.066)*(.91+.09*cos(run*23.));}
   if underwear.z==6. {leather=vec3<f32>(select(.02,.65,fract((floor(run*2.)+floor(t*3.))*.5)>.25));}
   if underwear.z==7. {leather=mix(vec3<f32>(.016,.036,.091),vec3<f32>(.79,.56,.15),1.-smoothstep(.09,.13,abs(t-.5)));}
   if underwear.w==2. {
     let warp=cos(t*149.)*cos(run*26.);
     leather*=.87+.13*warp;
   }
   if underwear.w==3. && !metal {
     let radial=length(vec2<f32>((fract(run)-.5)*.023,(abs(t-.5)-.235)*.038));
     let rim=1.-smoothstep(.0027,.0037,radial);
     leather=mix(leather,vec3<f32>(.47,.44,.37),rim);
     leather*=.05+.95*smoothstep(.0014,.0021,radial);
   }
   let edge=(1.-smoothstep(.035,.07,min(t,1.-t)))*.56;
   let stitch=(1.-smoothstep(.009,.026,abs(min(t,1.-t)-.10)))*smoothstep(.43,.63,fract((input.uv.x-8.)*165.));
   let grain=1.+.08*sin(input.uv.x*2627.)*sin(t*143.);
   colour=vec4<f32>(leather*(1.-edge)*grain+stitch*leather*.56,1.);
   diffuse_spec_mask=.12;
   if metal {
     let brushed=.91+.09*sin(t*202.);
     let enamel=input.uv.y>=12.;
     colour=vec4<f32>(select(vec3<f32>(.69,.72,.78)*brushed*mix(.44,1.,smoothstep(10.14,10.72,input.uv.y)),vec3<f32>(.045,.067,.081),enamel),1.);
     diffuse_spec_mask=select(.75,.24,enamel);
   }
 }
 var spec_mask=select(diffuse_spec_mask,face_spec_mask*face_spec_mask,mode==2. && stamp.custom[4].w>0.);
 if (mode==1. || mode==2.) && style>=1. && style<=4. {
    spec_mask=mix(spec_mask,.034,collar_blend(p));
 }
 let packed=textureSample(normal_map,normal_sampler,input.uv.xy);
 let xy=(packed.ag*2.-vec2<f32>(1.))*select(normal_detail,0.,belt)+skin.slope;let z=sqrt(abs(1.-dot(xy,xy)));
 let n=normalize(xy.x*input.tangent+xy.y*input.binormal+z*input.normal);
 let view=normalize(-input.relative);let light=stamp.light.xyz;
 let world=vec4<f32>(input.relative+stamp.camera_lod.xyz,1.);
 let world_shadow=world_shadow_value(world);
 if mode==4. {
   var diffuse=clamp(.75*dot(n,light)+.25,0.,1.);
   if stamp.light.w>0. {diffuse*=1.-stamp.light.w;}
   let h=normalize(light+view);let th=clamp(dot(input.tangent,h),-1.,1.);
   let spec=stamp.custom[1].xyz*pow(sqrt(1.-th*th),stamp.material[2].w)*clamp(1.75*dot(n,light)+.25,0.,1.);
   var direct_spec=spec;
   if stamp.light.w>0. {direct_spec*=1.-stamp.light.w;}
   let softness=.065*pow(1.-clamp(dot(n,view),0.,1.),3.)*world_shadow;
   let lit=((vec3<f32>(diffuse*world_shadow+softness)+irradiance(n)*stamp.material[5].w)*stamp.custom[0].xyz+direct_spec*world_shadow)*colour.xyz+artificial_light(world.xyz,n,colour.xyz);
   return vec4<f32>(cas_tone(lit,input.fog),hair_alpha*object.color.a);
 }
 if concealed && !(input.uv.w < -1.5 && (input.uv.w < -5.5 || stamp.injuries[0].y>0. || stamp.injuries[0].w>0.)) {
    discard;
 }
 if mode!=3. && !replace_underwear && !belt {colour*=stamp.custom[0];}
 // PC port: Edit Griptape's colour (custom[2], its fourth lane set) over the deck's top face,
 // which the first texture coordinate set keeps within custom[3]: the diffuse squared, brought
 // to a mean of one there, times the colour's tint. The fourth lane is the most of the diffuse
 // squared that counts, so a bright mark in the griptape takes the colour and does not shine.
 if (mode==0. || mode==3.) && stamp.custom[2].w>0. && all(input.uv.xy>=stamp.custom[3].xy) && all(input.uv.xy<=stamp.custom[3].zw) {
   colour=vec4<f32>(min(sample.xyz,vec3<f32>(stamp.custom[2].w))*stamp.custom[2].xyz,1.);
 }
 colour=vec4<f32>(board_unworn(face_finish(iris_finish(colour.xyz,input.uv.xy,input.bind_position.x),input.bind_position),input.uv.xy,sqrt(sample.xyz),input.bind_position,surface_alpha,surface_alpha_sampler),colour.a);
 if uv.x>0. && uv.y>0. && !belt && !cloth {
   if mode==0. || (mode==3. && uv.x<1. && uv.y<1.) {
     let decal=decal_sample;colour=colour*(1.-decal.a)+decal*decal.a;
   } else if mode==1. {
     if tattoo_index<8. && all(uv<=vec2<f32>(1.)) { colour*=tattoo_sample; }
     if tattoo_alpha>.2 {
       let lane=select(select(0u,1u,tattoo_alpha>.4),select(2u,3u,tattoo_alpha>.8),tattoo_alpha>.6);
       let damage=u32(skin_damage[lane]);
       if (damage & 255u)!=0u {
         let scale=vec2<f32>(.25,.75);
         let origin=vec2<f32>(.25*f32(damage>>8u),.25);
         let scuff=textureSampleGrad(cas_decal2,normal_sampler,uv*scale+origin,uv_dx*scale,uv_dy*scale);
         colour=mix(colour,scuff,scuff.a*f32(damage & 255u)/255.);
       }
     }
   } else if mode==2. && alpha_sample.b>.2 {
     let region=alpha_sample.b;
     let lane=select(select(3u,2u,region>.4),select(1u,0u,region>.8),region>.6);
     let damage=u32(stamp.custom[5][lane]);
     if (damage & 255u)!=0u {
       let scale=vec2<f32>(.25);
       let origin=vec2<f32>(.25*f32(damage>>8u),0.);
       let scuff=textureSampleGrad(cas_decal,normal_sampler,uv*scale+origin,uv_dx*scale,uv_dy*scale);
       colour=mix(colour,scuff,scuff.a*f32(damage & 255u)/255.);
     }
   }
 }
 if (mode==0. || mode==3.) && !belt && !cloth {
   let dirt=dirt_sample;
   let stock=select(stamp.custom[4].y,1.,mode==3.);
   let amount=select(stock,deck_wear(stock),stamp.custom[12].w==3.);
   colour=(colour*(1.-dirt.a)+dirt*dirt.a)*amount+(1.-amount)*colour;
 }
 let wear=stamp.custom[4].y;
 if stamp.custom[12].w==3. {
   let cas=mode==0. || mode==3.;
   let amount=deck_wear(select(0.,select(wear,1.,mode==3.),cas));
   colour=vec4<f32>(deck_abrasion(colour.rgb,input.uv.xy,input.bind_position,amount,select(0.,dirt_sample.a,cas)),colour.a);
 } else if wear>0. && !belt && (mode==0. || mode==3.) {
   let at=input.bind_position;
   let abrasion=sin(at.x*249.+sin(at.y*118.))*sin(at.z*370.+at.y*114.);
   if !all(stamp.custom[3].zw>stamp.custom[3].xy) && abs(at.x)<.24 {
     let knee=1.-smoothstep(.02,.085,abs(at.y-.485));
     let seam=abs(at.y-.49+.006*abrasion+.012*sin(at.x*44.));
     let fibre=(1.-smoothstep(.002,.008,seam))*smoothstep(.3,.82,wear);
     let worn=mix(colour.rgb,vec3<f32>(.41,.35,.28),knee*wear*(.23+.12*abrasion));
     colour=vec4<f32>(mix(worn,vec3<f32>(.035,.028,.026),fibre*.84),colour.a);
   }
 }
 // The recessed insole travels with the removed shoe. Never paint
 // subsequent injuries from the still-attached foot onto it.
 if (stamp.custom[20].w==11. && input.uv.x>6.) || (stamp.custom[20].w==12. && input.uv.x < -14.) {
    return vec4<f32>(cas_tone(vec3<f32>(.006,.006,.007),input.fog),object.color.a);
 }
 let injury=wound_colour(colour.rgb,input.bind_position);
 colour=vec4<f32>(injury.xyz,colour.a);
 if stamp.injuries[0].z>0. && input.fracture<1. {
    // A centre weight on a crossing triangle is independent of the
    // garment radius. Untouched faces have a constant value of one.
    let p=input.bind_position;
    let r=clamp(input.fracture,0.,1.);
    let grain=sin(dot(p,vec3<f32>(117.,214.,168.))+r*29.);
    let fibres=.5+.5*sin(22.*r+grain*3.+sin(80.*p.z));
    let tissue=mix(vec3<f32>(.067,.001,.004),vec3<f32>(.38,.031,.024),fibres*.68+.12*grain);
    let radius=r+grain*.023;
    let marrow=mix(vec3<f32>(.22,.018,.014),vec3<f32>(.81,.66,.45),smoothstep(.043,.085,radius));
    let core=mix(marrow,tissue,smoothstep(.135,.18,radius));
    colour=vec4<f32>(mix(core,colour.rgb,smoothstep(.72,.98,r)),colour.a);
 }
 spec_mask=mix(spec_mask*skin.gloss,.71,injury.w);
 // cacstamp_shift_defaultPS pc22/54 uses depth+1 and pc36..53 uses
 // fixed +/-one-texel offsets. Cloth/skin/face instead read charattributes.
 // The original shift HLSL also passes scalar -1 as the entire bias vector.
 var self_shadow=csm_shadow(world);
 if mode==3. {self_shadow=csm_shadow_parameters(world,-1.,-1.);}
 // The dressing room uses a very close key. Filter its moving
 // self-shadow separately from the room and gameplay shadow maps.
 if stamp.attributes[2].w==1. {
   let bias=max(stamp.attributes[0].x,.012*length(stamp.csm[3].xyz));
   let filter_radius=max(2.,abs(stamp.attributes[0].z)*2.);
   let soft=csm_shadow_parameters(world,bias,filter_radius);
   self_shadow=mix(1.,soft,.55);
 }
 // Allow for animated fabric moving between the shadow and beauty
 // passes. Keep the world shadow intact and filter only cloth self-shadow.
 if mode==0. && stamp.attributes[2].w!=1. && !belt {
   let bias=max(stamp.attributes[0].x,.015*length(stamp.csm[3].xyz));
   let cloth_shadow=csm_shadow_parameters(world,bias,max(1.75,abs(stamp.attributes[0].z)));
   self_shadow=mix(1.,cloth_shadow,.42);
 }
 let shadow=self_shadow*world_shadow;
 let rim=normalize(light*vec3<f32>(-1.,.2,-1.)-view);
 let facing=1.-clamp(dot(n,view),0.,1.);
 let key_fresnel=pow(facing,stamp.material[1].w);let rim_fresnel=pow(facing,stamp.material[0].z);
 var key_diffuse=character_key(input.relative+stamp.camera_lod.xyz)*clamp(dot(n,light),0.,1.)*stamp.material[1].xyz*shadow;
 if globals.solar.w>0. && (mode==1. || mode==2.) {
    // Broader red response across the terminator. Keep the shadow and
    // albedo factors so skin tone, tattoos and contact shadows survive.
    let nl=dot(n,light);
    let wrap=vec3<f32>(.34,.18,.095);
    let scatter=max(vec3<f32>(0.),(nl+wrap)/(1.+wrap));
    let transmission=pow(facing,3.)*max(-nl,0.)*vec3<f32>(.17,.052,.021);
    key_diffuse=character_key(world.xyz)*stamp.material[1].xyz*shadow*
        (mix(vec3<f32>(max(nl,0.)),scatter,.58)+transmission);
 }
 let rim_diffuse=clamp(dot(n,rim)*rim_fresnel,0.,1.)*stamp.material[6].xyz;
 let ambient=irradiance(n)*stamp.material[5].w;
 let key_spec=pow(clamp(dot(view,reflect(-light,n)),0.,1.),stamp.material[2].w)*shadow;
 let rim_spec=pow(clamp(dot(view,reflect(-rim,n)),0.,1.),stamp.material[3].w);
 let spec=clamp((key_spec*stamp.material[2].xyz*key_fresnel+rim_spec*stamp.material[3].xyz*rim_fresnel)*spec_mask,vec3<f32>(0.),vec3<f32>(1.));
 if CHARACTER_LIGHT_VIEW==1u {return vec4<f32>(self_shadow,world_shadow,clamp(dot(n,light),0.,1.),object.color.a);}
 if CHARACTER_LIGHT_VIEW==2u {return vec4<f32>(clamp(key_diffuse*.25,vec3<f32>(0.),vec3<f32>(1.)),object.color.a);}
 if CHARACTER_LIGHT_VIEW==3u {return vec4<f32>(clamp(ambient+rim_diffuse,vec3<f32>(0.),vec3<f32>(1.)),object.color.a);}
 if stamp.custom[6].w == -77. {
    let shaded=ce_lighting(sample.xyz,packed,dirt_sample,n,view,key_diffuse,ambient,rim_diffuse,world.xyz);
    return vec4<f32>(cas_tone(shaded*stamp.material[0].y,input.fog),object.color.a);
 }
 let weave=select(0.,.08*pow(facing,3.)*max(0.,dot(n,light))*shadow,mode==0. && !belt);
 if is_jewelry() {
    let hardware=jewelry_light(input,world.xyz,view,light,ambient,key_diffuse,shadow);
    return vec4<f32>(cas_tone(hardware,input.fog),object.color.a);
 }
 let lit=colour.xyz*(key_diffuse+ambient+rim_diffuse+vec3<f32>(weave))+spec+artificial_light(world.xyz,n,colour.xyz);
 return vec4<f32>(cas_tone(hardware_light(input,key_diffuse,ambient,rim_diffuse,spec,lit)*stamp.material[0].y,input.fog),object.color.a);
}
@fragment fn fs_cas(input:Output)->@location(0) vec4<f32>{
 let colour=cas_colour(input);
 if input.uv.w < -1.5 && (input.uv.w < -5.5 || stamp.injuries[0].y>0. || stamp.injuries[0].w>0.) {return fragment_colour(input);}
 if fractured(input) || gauge_opening(input) {discard;}return colour;
}
@fragment fn fs_cas_ghost(input:Output)->@location(0) vec4<f32>{
 let colour=cas_colour(input);
 if input.uv.w < -1.5 && (input.uv.w < -5.5 || stamp.injuries[0].y>0. || stamp.injuries[0].w>0.) {return fragment_colour(input);}
 if object.color.a<.0039215689 || fractured(input) || gauge_opening(input) {discard;}
 return colour;
}
");
