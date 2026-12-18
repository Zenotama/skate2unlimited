struct In { @location(0) clip: vec4<f32>, @location(1) uv: vec2<f32>, @location(2) colour: vec4<f32> };
struct Out { @builtin(position) clip: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) colour: vec4<f32> };
@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var image_sampler: sampler;
@vertex fn vs(v:In)->Out { var o:Out; o.clip=v.clip; o.uv=v.uv; o.colour=v.colour; return o; }
@fragment fn fs(v:Out)->@location(0) vec4<f32> {
    // APT tint is authored against the texture bytes. Preserve it and
    // decode the result for straight-alpha blending on the sRGB view.
    let c = saturate(textureSample(image,image_sampler,v.uv)*v.colour);
    let rgb = max(c.rgb,vec3(0.));
    let light = select(pow((rgb+.055)/1.055,vec3(2.4)),rgb/12.92,rgb<=vec3(.04045));
    return vec4(light,c.a);
}
// Emulate the original authored opacity curve. A faint white texel
// blended as linear light can become a visible rectangle behind a glyph.
@fragment fn fs_authored(v:Out)->@location(0) vec4<f32> {
    let c = saturate(textureSample(image,image_sampler,v.uv)*v.colour);
    if c.a < .5/255. { discard; }
    return c;
}
// Render3D8262a550's CSrcSrcAlpha_CDestInvSrcAlpha_Add (AddDefaultBlendStates 0x82e181a0) alpha
// tests GREATEREQUAL 1: an 8-bit alpha of 0 neither colours nor writes depth.
@fragment fn fs_world(v:Out)->@location(0) vec4<f32> {
    let c=textureSample(image,image_sampler,v.uv)*v.colour;
    if (c.a*255.0<0.5) { discard; }
    return vec4<f32>(c.rgb * c.rgb, c.a);
}

@group(1) @binding(0) var<uniform> eye_clip:mat4x4<f32>;
@vertex fn vs_world(v:In)->Out { var o:Out; o.clip=v.clip; o.uv=v.uv; o.colour=v.colour; o.clip=eye_clip*o.clip; return o; }
