// Match light_grid::lamp_clip and lamp_shadows::Atlas. The depth bias
// scales with the world-space footprint of a texel on a sloped receiver.
fn street_visibility(v:vec3<f32>,cosine:f32,axis:vec4<f32>)->f32 {
    let h=-v.y;
    if axis.z<=0. || h<=.4 {return 1.;}
    let xy=vec2<f32>(v.x,-v.z)/(1.9*h);
    let edge=max(abs(xy.x),abs(xy.y));
    if edge>=1. {return 1.;}
    let tile=u32(axis.y);
    let size=street_tile_size();
    let origin=vec2<i32>(i32(tile%4u),i32(tile/4u))*size;
    let center=(xy*.5+.5)*f32(size);
    let base=vec2<i32>(floor(center));
    let slope=sqrt(max(0.,1.-cosine*cosine))/max(.25,cosine);
    let bias=.009+h*(3.8/f32(size))*(.24+1.35*slope);
    let z=(18./17.6)*(1.-.4/max(.4,h-bias));
    var blocked=0.;
    var blocker_depth=0.;
    var weight=0.;
    for(var y=-1;y<=1;y++){
        for(var x=-1;x<=1;x++){
            let at=base+vec2<i32>(x,y);
            let w=1.5-abs(vec2<f32>(at)+.5-center);
            let d=street_fetch(origin+clamp(at,vec2<i32>(0),vec2<i32>(size-1)));
            let occluded=select(0.,w.x*w.y,d<z);
            blocked+=occluded;
            blocker_depth+=occluded*d;
            weight+=w.x*w.y;
        }
    }
    var shadow=blocked/weight;
    // Estimate separation using the atlas projection. Close contacts stay
    // sharp while more distant casters soften away from their base.
    if shadow>.001 && shadow<.999 {
        let caster=.4/max(.02,1.-(17.6/18.)*blocker_depth/blocked);
        let spread=clamp(.085*f32(size)/(3.8*h)*(h-caster)/caster,0.,3.2);
        if spread>.75 {
            var disk=0.;
            var dir=vec2<f32>(.924,.383);
            for(var i=0;i<8;i++){
                let at=vec2<i32>(floor(center+dir*spread));
                let d=street_fetch(origin+clamp(at,vec2<i32>(0),vec2<i32>(size-1)));
                disk+=select(0.,.125,d<z);
                dir=vec2<f32>(dir.x-dir.y,dir.x+dir.y)*.70710678;
            }
            shadow=mix(shadow,disk,.58*smoothstep(.75,2.6,spread));
        }
    }
    return 1.-.94*axis.z*(1.-smoothstep(.81,1.,edge))*shadow;
}

fn darkness()->f32 {
    return select(0.,max(1.-smoothstep(-.09,.20,globals.solar.y),.48*smoothstep(.66,.98,globals.animation_time.w)),globals.solar.w>0.);
}

// World space, in linear material colour before fog and tone mapping.
// Four masks select nearby moving sources and fixtures in this cell.
fn artificial_light(pos:vec3<f32>, normal:vec3<f32>, albedo:vec3<f32>)->vec3<f32>{
    return lamp_material(pos,normal,albedo,vec2<f32>(0.));
}

// The first two source mask channels describe specular weight and gloss.
// Broaden the highlight for rough surfaces and near-field area lights.
fn lamp_material(pos:vec3<f32>, normal:vec3<f32>, albedo:vec3<f32>, surface:vec2<f32>)->vec3<f32>{
    let strength=darkness();
    var sum=vec3<f32>(0.);
    if strength<=0. {return sum;}
    let response=max(albedo,vec3<f32>(0.))+.035;
    let cell=vec2<i32>(floor((pos.xz-globals.view_position.xz)/16.+12.));
    if any(cell<vec2<i32>(0)) || any(cell>=vec2<i32>(24)) {return sum;}
    let to_eye=globals.view_position.xyz-pos;
    let view=to_eye*inverseSqrt(max(.0001,dot(to_eye,to_eye)));
    let smoothness=clamp(surface.y,0.,1.);
    let masks=globals.light_grid[cell.y*24+cell.x];
    for(var group_index=0u;group_index<4u;group_index++){
      var remaining=masks[group_index];
      loop {
        if remaining==0u {break;}
        let i=(group_index*32u+firstTrailingBit(remaining))*2u;
        remaining=remaining&(remaining-1u);
        let lamp=globals.lamps[i];

        let v=pos-lamp.xyz;
        let distance2=dot(v,v);
        let axis=globals.lamps[i+1u];
        if distance2>=axis.w*axis.w {continue;}
        let incoming=-v*inverseSqrt(max(distance2,.0001));
        let cosine=max(0.,dot(normal,incoming));
        var spec=0.;
        if surface.x>0. && cosine>0. {
            let h=incoming+view;
            let halfway=h*inverseSqrt(max(.0001,dot(h,h)));
            let nh=clamp(dot(normal,halfway),0.,1.);
            let vh=clamp(dot(view,halfway),0.,1.);
            let fresnel=.04+.65*pow(1.-vh,5.);
            let a2=clamp(pow(1.-smoothness*.83,4.)+.07/(distance2+.1),.012,1.);
            let denom=1.+nh*nh*(a2-1.);
            spec=min(.8,clamp(surface.x,0.,1.)*fresnel*.32*a2/(denom*denom));
        }
        if lamp.w==3. {
            // A broad downlight with softer spill for kerbs, walls and pedestrians.
            let warm=vec3<f32>(1.,.705,.4);
            let fixture=1.-smoothstep(.012,.13,distance2);
            // Street luminaires spread light along the pavement, with a
            // soft shoulder and a cutoff above the horizontal.
            let shoulder=smoothstep(.27,.64,incoming.y)*(1.-smoothstep(.65,1.,incoming.y));
            let cone=smoothstep(.12,.90,incoming.y)+.24*shoulder;
            let bounce=vec3<f32>(.055,.043,.030)*smoothstep(.26,.7,incoming.y)
                *(1.-abs(normal.y))*(1.-smoothstep(55.,155.,distance2));
            let range=1.-smoothstep(72.,axis.w*axis.w,distance2);
            let visibility=street_visibility(v,cosine,axis);
            sum+=axis.x*visibility*bounce*response;
            sum+=warm*axis.x*(1.9*fixture+visibility*(response*(.10+.90*cosine)+vec3<f32>(spec*cosine))*cone*range*178./(24.+distance2));
        } else {
            let d=dot(v.xz,axis.xz);
            let car=lamp.w==1.;
            let side=abs(dot(v.xz,vec2<f32>(axis.z,-axis.x)));
            // A small emissive patch at the same surface that emits the beam.
            if car && abs(d)<.16 && dot(normal,axis.xyz)>.18 {
                let lens=vec2<f32>(side,v.y-axis.y*d)/vec2<f32>(.195,.098);
                sum+=vec3<f32>(2.6,2.3,1.8)*(1.-smoothstep(.12,1.,dot(lens,lens)));
            }
            if d<=0. {continue;}
            let dy=v.y-axis.y*d;
            let radii=vec2<f32>(.24,.16)+d*select(vec2<f32>(.25,.24),vec2<f32>(.38,.19),car);
            let q=vec2<f32>(side,dy)/radii;
            let cutoff=select(1.,1.-smoothstep(.22,.64,q.y),car);
            let beam=(1.-smoothstep(.04,1.,dot(q,q)))*cutoff;
            // Grazing incidence on pavement still receives the lower lobe of the beam.
            let falloff=(1.-smoothstep(.42*axis.w,axis.w,d))/(1.+distance2*.012);
            sum+=vec3<f32>(1.,.93,.78)*(response+vec3<f32>(spec))*beam*(.32+.68*cosine)*falloff*select(9.5,5.8,car);
        }
      }
    }
    return strength*sum;
}
