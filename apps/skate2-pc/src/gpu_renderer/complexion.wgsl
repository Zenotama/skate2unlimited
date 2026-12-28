// Unlimited skin material. Sample a continuous 3D field across all of the
// authored UV islands, even where the head and torso use different atlases.
// Units are metres. Do not alias sub-pixel detail into a distant character.
struct SkinSurface {
    albedo:vec3<f32>,
    slope:vec2<f32>,
    relief:f32,
    gloss:f32,
}

@group(3) @binding(17) var skin_reference:texture_2d<f32>;
@group(3) @binding(16) var skin_atlas:texture_2d<f32>;

// Reconstruct the low-resolution pigmentation with a four-sample cubic
// B-spline. Preserve edges on lips and brows, suppress BC block transitions
// on flat skin. Minification keeps the hardware-filtered native mip chain.
fn skin_pigment(uv:vec2<f32>,original:vec3<f32>,pixel:f32,style:f32)->vec3<f32> {
    let dims=vec2<f32>(textureDimensions(diffuse,0));
    let u=uv*dims-.5;
    let f=fract(u);
    let inv=1.-f;
    let w0=inv*inv*inv/6.;
    let w1=(4.-6.*f*f+3.*f*f*f)/6.;
    let w3=f*f*f/6.;
    let w2=1.-w0-w1-w3;
    let a=w0+w1;
    let b=w2+w3;
    let lo=(floor(u)-.5+w1/a)/dims;
    let hi=(floor(u)+1.5+w3/b)/dims;
    let upper=mix(albedo_texel(textureSampleLevel(diffuse,diffuse_sampler,lo,0.)).rgb,
                  albedo_texel(textureSampleLevel(diffuse,diffuse_sampler,vec2(hi.x,lo.y),0.)).rgb,b.x);
    let lower=mix(albedo_texel(textureSampleLevel(diffuse,diffuse_sampler,vec2(lo.x,hi.y),0.)).rgb,
                  albedo_texel(textureSampleLevel(diffuse,diffuse_sampler,hi,0.)).rgb,b.x);
    let filtered=mix(upper,lower,b.y);
    let edge=smoothstep(.026,.12,length(original-filtered));
    let blend=select(.61,.9,style==2.)*(1.-smoothstep(.00055,.00165,pixel));
    return mix(original,filtered,blend*(1.-edge));
}

// A continuous pair of oblique projections avoids a UV seam at the jaw,
// neck, clavicles and mirrored limbs. The second covers surfaces edge-on
// to the first. Both depend only on the common unposed position.
fn atlas_material(p:vec3<f32>)->vec4<f32> {
    let a = vec2<f32>(p.x+.43*p.z,p.y-.28*p.z)*1.93;
    let b = vec2<f32>(p.z-.36*p.y,p.y+.51*p.x)*2.07+.343;
    return mix(textureSampleLevel(skin_atlas,normal_sampler,a,0.),
               textureSampleLevel(skin_atlas,normal_sampler,b,0.),.36);
}

fn collar_blend(p:vec3<f32>)->f32 {
    // Rostral includes the collar down to 1.379 m at the sternum,
    // ending higher over the shoulders and upper back.
    let shoulder=smoothstep(.058,.116,abs(p.x));
    let front=smoothstep(-.01,.073,p.z);
    let line=1.464-.086*front+.025*shoulder*front+
        .017*(1.-smoothstep(.009,.052,abs(p.z+.047)));
    return (1.-smoothstep(.021,.062,abs(p.y-line)))
        *(1.-smoothstep(.144,.185,abs(p.x)));
}

fn skin_surface(base:vec3<f32>,p:vec3<f32>,pixel:f32,style:f32)->SkinSurface {
    let soft=style==2.;
    let sun=style==3.;
    let aged=style==4.;
    let s=select(select(1.,1.28,aged),.42,soft);
    let cheek=length((vec3<f32>(abs(p.x),p.y,p.z)-vec3<f32>(.044,1.62,.079))*vec3<f32>(28.,46.,25.));
    let blush=1.-smoothstep(.2,1.2,cheek);
    let shoulders=smoothstep(1.28,1.46,p.y)*(1.-smoothstep(1.47,1.55,p.y));
    let exposed=max(shoulders,smoothstep(1.55,1.61,p.y));
    let detail=1.-smoothstep(.00042,.0015,pixel);
    let collar=collar_blend(p);
    let atlas=atlas_material(p);
    let mean=vec3<f32>(.608,.405,.312);
    let pigment=(atlas.r-mean.r)/.086;
    let vessels=(atlas.g-mean.g)/.061;
    let freckles=clamp((mean.b+.032*pigment-atlas.b)/.105,0.,1.);
    let warm=(.081*blush+.105*vessels)*s+select(0.,.093*exposed,sun);
    let melanin=select(1.,.94-.065*exposed,sun);
    let fade=1.-smoothstep(.001,.004,pixel);
    var tint=vec3<f32>(1.+warm*.36,1.-warm*.56,1.-warm*.71)*melanin;
    let spots=select(select(.085,.59,aged),.78,sun)*(.29+.71*exposed);
    tint*=mix(vec3<f32>(1.),vec3<f32>(.48,.255,.18),freckles*spots*fade*s);
    var slope=vec2<f32>(0.);
    if detail>0. {
        let texel=1./f32(textureDimensions(skin_atlas).x);
        let at=vec2<f32>(p.x+.43*p.z,p.y-.28*p.z)*1.93;
        let h=textureSampleLevel(skin_atlas,normal_sampler,at,0.).a;
        let hx=textureSampleLevel(skin_atlas,normal_sampler,at+vec2<f32>(texel,0.),0.).a;
        let hy=textureSampleLevel(skin_atlas,normal_sampler,at+vec2<f32>(0.,texel),0.).a;
        slope=(vec2<f32>(h)-vec2<f32>(hx,hy))*.29*s*detail;
        tint*=1.+(atlas.a-.52)*.29*s*detail;
    }
    if aged && pixel<.003 {
        // Restrict fine folds to the brow and lateral eye corners. Skin
        // outside those regions has its own larger, irregular grain.
        let front=smoothstep(.048,.08,p.z);
        let brow=front*(1.-smoothstep(.006,.023,abs(p.y-1.687)))
            *(1.-smoothstep(.027,.056,abs(p.x)));
        let temple=front*(1.-smoothstep(.006,.018,abs(p.y-1.64)))
            *smoothstep(.037,.055,abs(p.x));
        let arc=abs(p.x)-.033;
        let fold=(p.y+arc*arc*1.72+vessels*.001+temple*.18*arc)*900.;
        let wrinkle=pow(.5+.5*sin(fold),7.)*max(brow,temple);
        let fine=wrinkle*(1.-smoothstep(.00082,.0022,pixel));
        tint*=1.-.13*fine;
        slope.y+=.067*fine*cos(fold);
    }
    // Replace ordinary skin while retaining the native build-specific
    // anatomical shading, lip/eye artwork and the dark/light base family.
    // Skin Colour is multiplied once in cas_colour, before the tattoo pass.
    let field=vec3<f32>(atlas.r,atlas.g,atlas.b+.105*freckles);
    let albedo=mix(mean,field,s*fade);
    let face=smoothstep(1.525,1.57,p.y)*smoothstep(.025,.072,p.z);
    let features=face*(1.-smoothstep(.048,.088,abs(p.y-1.613)));
    let value=dot(base,vec3<f32>(.30,.59,.11));
    // Sample the same cheek and forehead swatches on every skin draw.
    // This keeps both native texture families and avoids matching a shadow
    // at the edge of the torso UV to a highlight on the head UV.
    let forehead=albedo_texel(textureSampleLevel(skin_reference,diffuse_sampler,vec2<f32>(.5,.207),3.)).rgb;
    let cheek_tone=albedo_texel(textureSampleLevel(skin_reference,diffuse_sampler,vec2<f32>(.639,.395),3.)).rgb;
    let chest=albedo_texel(textureSampleLevel(skin_reference,diffuse_sampler,vec2<f32>(.5,.915),2.)).rgb;
    let reference=max(mix(mix(forehead,cheek_tone,.47),chest,.73),vec3<f32>(.008));
    let anatomy=clamp(value/dot(reference,vec3<f32>(.30,.59,.11)),.48,1.28);
    let painted=mix(.46,.94,features)*(1.-collar);
    let body=albedo*(reference/mean)*mix(anatomy,.94,collar);
    let skin=mix(body,base*albedo/mean,painted);
    let relief=select(select(.82,1.02,aged),.51,soft)*(1.-collar);
    let gloss=select(select(.89,.68,aged),1.06,soft);
    return SkinSurface(max(vec3<f32>(0.),skin*tint),slope,relief,gloss);
}
