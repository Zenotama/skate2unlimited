// Decode each texel in the sRGB view before bilinear/trilinear filtering.
// Return the filtered sample in the authored domain for the original
// material equations (including their gamma-2 tints). Alpha is coverage.
const LINEAR_DIFFUSE:bool=true;
fn colour_sample(tex:texture_2d<f32>, s:sampler, uv:vec2<f32>)->vec4<f32>{
    let c=textureSample(tex,s,uv);
    if !LINEAR_DIFFUSE {return c;}
    let encoded=select(1.055*pow(c.rgb,vec3(1./2.4))-.055,12.92*c.rgb,c.rgb<=vec3(.0031308));
    return vec4(encoded,c.a);
}
