// Decode each texel in the sRGB view before bilinear/trilinear filtering.
// Prefer the filtered linear sample. The compatibility branch restores
// the original gamma-2 response. Alpha stays in the mask domain.
const LINEAR_DIFFUSE:bool=true;
const LINEAR_MATERIALS:bool=true;
fn srgb_light(c:vec3<f32>)->vec3<f32>{
    return select(pow((c+.055)/1.055,vec3(2.4)),c/12.92,c<=vec3(.04045));
}
fn albedo_texel(c:vec4<f32>)->vec4<f32>{
    if LINEAR_MATERIALS {
        if LINEAR_DIFFUSE {return c;}
        return vec4(srgb_light(c.rgb),c.a);
    }
    if !LINEAR_DIFFUSE {return vec4(c.rgb*c.rgb,c.a);}
    let authored=select(1.055*pow(c.rgb,vec3(1./2.4))-.055,12.92*c.rgb,c.rgb<=vec3(.0031308));
    return vec4(authored*authored,c.a);
}
fn albedo_sample(tex:texture_2d<f32>, s:sampler, uv:vec2<f32>)->vec4<f32>{
    return albedo_texel(textureSample(tex,s,uv));
}
