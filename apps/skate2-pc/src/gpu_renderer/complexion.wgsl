// Unlimited skin material. Sample a continuous 3D field across all of the
// authored UV islands, even where the head and torso use different atlases.
// Units are metres. Do not alias sub-pixel detail into a distant character.
struct SkinSurface {
    albedo:vec3<f32>,
    slope:vec2<f32>,
    relief:f32,
    gloss:f32,
}

fn skin_hash(p:vec3<f32>)->f32 {
    var h=fract(p*vec3<f32>(.11369,.13787,.09987));
    h+=vec3<f32>(dot(h,h.yzx+vec3<f32>(19.19)));
    return fract((h.x+h.y)*h.z);
}

fn epidermis(q:vec3<f32>)->f32 {
    let b=floor(q);
    let v=fract(q);
    let t=v*v*(3.-2.*v);
    let x=vec3<f32>(1.,0.,0.);
    let y=x.zxy;
    let z=x.yzx;
    let l=mix(skin_hash(b),skin_hash(b+x),t.x);
    let m=mix(skin_hash(b+y),skin_hash(b+y+x),t.x);
    let n=mix(skin_hash(b+z),skin_hash(b+z+x),t.x);
    let o=mix(skin_hash(b+y+z),skin_hash(b+x+y+z),t.x);
    return mix(mix(l,m,t.y),mix(n,o,t.y),t.z)-.5;
}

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

// Keep the low-frequency anatomy and tone of the equipped skin. Replace
// the surface pigment, fine detail, normal response and roughness together.
fn skin_surface(base:vec3<f32>,p:vec3<f32>,pixel:f32,style:f32)->SkinSurface {
    let soft=style==2.;
    let sun=style==3.;
    let aged=style==4.;
    let s=select(select(1.,1.38,aged),.42,soft);
    let cheek=length((vec3<f32>(abs(p.x),p.y,p.z)-vec3<f32>(.044,1.62,.079))*vec3<f32>(28.,46.,25.));
    let blush=1.-smoothstep(.2,1.2,cheek);
    let shoulders=smoothstep(1.28,1.46,p.y)*(1.-smoothstep(1.47,1.55,p.y));
    let exposed=max(shoulders,smoothstep(1.55,1.61,p.y));
    let pigment=epidermis(p*39.);
    let vessels=epidermis(p*138.+pigment*.7)*(1.-smoothstep(.002,.008,pixel));
    let warm=(.08*blush+.10*pigment+.072*vessels)*s+select(0.,.105*exposed,sun);
    let melanin=select(1.,.93-.06*exposed,sun)*(1.+s*.075*pigment);
    var tint=vec3<f32>(1.+warm*.48,1.-warm*.51,1.-warm*.72)*melanin;
    var slope=vec2<f32>(0.);
    let detail=1.-smoothstep(.0004,.0016,pixel);
    if detail>0. {
        let micro=p*vec3<f32>(1180.,1380.,1220.);
        let grain=epidermis(micro);
        let furrow=epidermis(p*vec3<f32>(185.,1140.,250.)+grain*.73);
        let strength=detail*s;
        slope=strength*vec2<f32>(grain,epidermis(micro+4.71))*.088;
        let weather=select(.018,.085,aged)*furrow;
        tint*=1.+strength*(grain*.093+weather);
    }
    if !soft && pixel<.004 {
        let scatter=epidermis(p*select(478.,331.,sun)+pigment);
        let freckle=smoothstep(select(.235,.164,sun),.36,scatter)*(1.-smoothstep(.0007,.004,pixel));
        let amount=select(.12,.84,sun || aged)*(.49+.51*max(exposed,blush));
        tint*=mix(vec3<f32>(1.),vec3<f32>(.50,.30,.22),freckle*amount);
    }
    // Break up highlights around follicles. Derive the pore walls and tint
    // from the same local sample so the two never swim apart during motion.
    if detail>0. {
        let pore=epidermis(p*1790.+vec3<f32>(9.,18.,11.));
        let pit=smoothstep(.13,.34,pore)*detail*s;
        tint*=1.-pit*.074;
        slope+=vec2<f32>(pit*.019,-pit*.026);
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
    let collar=(1.-smoothstep(.02,.061,abs(p.y-1.505)))*(1.-smoothstep(.06,.13,abs(p.x)));
    let skin=mix(base,vec3<f32>(dot(base,vec3<f32>(.30,.59,.11)))*vec3<f32>(1.41,.865,.697),.38*collar);
    let relief=select(select(.86,1.06,aged),.56,soft)*(1.-.31*collar);
    let gloss=select(select(.89,.68,aged),1.06,soft);
    return SkinSurface(max(vec3<f32>(0.),skin*tint),slope,relief,gloss);
}
