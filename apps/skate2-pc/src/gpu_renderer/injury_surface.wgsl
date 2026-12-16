
fn wound_colour(base:vec3<f32>,p:vec3<f32>)->vec4<f32> {
    let count=u32(stamp.injuries[0].x);
    if count==0u || (stamp.custom[20].w==12. && stamp.injuries[shoe_row(p)].w==26.) {return vec4<f32>(base,0.);}
    var result=base;
    var gloss=0.;
    for(var j=1u;j<=count;j++) {
        let hit=stamp.injuries[j];
        let i=wound_region(hit);
        let severity=f32(wound_level(hit));
        if severity<2. {continue;}
        let rel=p-hit.xyz;
        let radius=select(select(.165,.086,arm_region(i)),.125,leg_region(i));
        if dot(rel,rel)>radius*radius*1.65 {continue;}
        let out=wound_out(i,hit.xyz);
        let along=normalize(cross(vec3<f32>(0.,1.,0.),out));
        let facing=dot(rel,out);
        let loc=vec2<f32>(dot(rel,along),rel.y);
        let grain=sin(dot(p,vec3<f32>(459.,718.,123.)))*sin(dot(p,vec3<f32>(567.,-412.,609.)));
        let ripple=sin(loc.y*157.+2.*sin(loc.x*135.))*.003+grain*.002;
        let wide=.021+.0048*severity;
        let dist=length(loc*vec2<f32>(1.,.83))+ripple;
        let front=smoothstep(-.01,.025,facing);
        let wrap=front;
        let bruise=(1.-smoothstep(wide*.65,wide*1.78,dist))*wrap;
        let under=base*vec3<f32>(.53,.18,.31)+vec3<f32>(.039,.003,.017);
        result=mix(result,under,bruise*select(.16,.58,severity>3.));
        if severity<4. {continue;}
        // Thin parallel abrasions, a wet wound centre and uneven blood runs.
        let abrasion=abs(sin(loc.y*420.+loc.x*124.+grain*.83));
        let cuts=(1.-smoothstep(.12,.42,abrasion))*bruise;
        let stream=abs(loc.x-.006*sin(loc.y*67.)-ripple*.38);
        let drip=(1.-smoothstep(.001,.004,stream))*smoothstep(-wide*2.44,-wide*1.52,loc.y)*(1.-smoothstep(-wide*.6,0.,loc.y));
        let tear=length(vec2<f32>(loc.x*1.15,loc.y*.65))+ripple;
        let open=1.-smoothstep(.18*wide,.72*wide,tear);
        let flecks=smoothstep(.58,.82,grain)*bruise;
        let wet=max(max(cuts*.84,max(flecks,bruise*.22)),select(0.,max(open,drip)*front,severity>=4.));
        let blood=mix(vec3<f32>(.36,.008,.009),vec3<f32>(.073,.001,.002),open*.89+grain*.09);
        result=mix(result,blood,wet);
        gloss=max(gloss,wet);
    }
    return vec4<f32>(result,gloss);
}

// Eight-sided tapered fragment with an uneven fracture plane. Draw only
// for BreakAll on a long bone, using that mesh's actual joint transform.
fn fragment_vertex(vertex:u32,instance:u32)->Output {
    let hit=stamp.injuries[1u+instance/24u];
    let i=wound_region(hit);
    let tube=instance%24u;
    let tri=tube%3u;
    let side=tube/3u;
    let outward=wound_out(i,hit.xyz);
    let x=normalize(cross(vec3<f32>(0.,1.,0.),outward));
    let axis=normalize(outward+vec3<f32>(0.,.24,0.));
    let y=cross(axis,x);
    let corner=select(select(vertex,3u-vertex,tri==1u),vertex,tri==2u);
    let top=corner>=2u || tri==2u;
    let theta=f32(side+select(0u,1u,corner==1u || corner==3u))*.785398163;
    let radial=x*cos(theta)+y*sin(theta);
    let cap=tri==2u;
    let size=select(.069,select(.103,.133,upper_leg(i)),leg_region(i));
    let full=size+.037+.009*cos(theta)+.004*sin(3.*theta);
    let length_axis=select(.012,full,top);
    let r=select(select(.016,.009,top),0.,cap && vertex==2u);
    let p=hit.xyz+axis*length_axis+radial*r;
    let joint=vec4<u32>(u32(hit.w)>>8u);
    let world=skin_world((p-vec3<f32>(0.,.8,0.))*.5,vec4<u32>(255u,0u,0u,0u),joint);
    let norm=select(radial,axis,cap);
    let a=blend_row(joint*3u,vec4<f32>(1.,0.,0.,0.),0u).xyz;
    let b=blend_row(joint*3u,vec4<f32>(1.,0.,0.,0.),1u).xyz;
    let c=blend_row(joint*3u,vec4<f32>(1.,0.,0.,0.),2u).xyz;
    let n=normalize(vec3<f32>(dot(a,norm),dot(b,norm),dot(c,norm)));
    let mask=vec4<f32>(0.,0.,length_axis/size,select(-2.,-3.,cap));
    return Output(object.world_to_clip*world,mask,x,y,n,world.xyz,vec4<f32>(0.,0.,0.,1.),p,0.);
}
// Two brief pulsed fans per cut. Streaks follow the local surface normal,
// separate into droplets, fall under gravity and fade by shrinking.
fn jet_vertex(vertex:u32,instance:u32)->Output {
    let base=26u+5u*(instance/384u);
    let lane=instance%384u;
    let k=lane%192u;
    let loose=k>=96u;
    let seed=f32(k/2u+base*97u);
    let r=fract(sin(seed*12.971)*41357.68);
    let q=fract(sin(seed*31.87)*9136.19);
    let motion=stamp.injuries[base+4u];
    let t=motion.w;
    let pulse=floor(seed%6.);
    let birth=.42*pulse+.17*q*q;
    let age=clamp(t-birth,0.,.64);
    let hit=stamp.injuries[base];
    let axis=normalize(stamp.injuries[base+1u].xyz);
    let joint=vec4<u32>(u32(hit.w)-1u);
    let w=vec4<u32>(255u,0u,0u,0u);
    let bind=(hit.xyz-vec3<f32>(0.,.8,0.))*.5;
    let skin=skin_world(bind,w,joint).xyz;
    let normal=normalize(skin_world(bind+axis*.06,w,joint).xyz-skin);
    let dir=select(normal,-(debris_rotation(base)*axis),loose);
    let origin=select(skin,stamp.injuries[base+2u].xyz,loose);
    let strength=1.-birth*.29;
    let jitter=vec3<f32>(r-.5,q-.5,fract(seed*.618)-.5);
    let v=(dir*(1.8+q*2.4)+jitter*1.46+vec3<f32>(0.,1.65,0.))*strength
        +select(vec3<f32>(0.),motion.xyz*.32,loose);
    let centre=origin+v*age-vec3<f32>(0.,4.905*age*age,0.);
    let flow=v-vec3<f32>(0.,9.81*age,0.);
    let across=normalize(cross(flow,centre+vec3<f32>(.001)));
    // CAS material variants can cull either side of the ribbon.
    let vtx=select(vertex,2u-vertex,(lane/192u)%2u==1u);
    let corner=select(vtx,3u-vtx,k%2u!=0u);
    let size=select(0.,strength*(1.-smoothstep(.26,.64,age)),t>=birth && age<.64);
    let uv=vec2<f32>(select(-1.,1.,corner%2u!=0u),select(-1.,1.,corner>=2u));
    let pos=centre+size*(across*uv.x*(.004+r*.010)
        +flow*uv.y*(.003+.033*(1.-smoothstep(0.,.24,age))));
    return Output(object.world_to_clip*vec4<f32>(pos,1.),vec4<f32>(uv,r,-4.),across,dir,dir,pos,
        vec4<f32>(0.,0.,0.,1.),hit.xyz,0.);
}
fn fragment_colour(input:Output)->vec4<f32> {
    if input.uv.w< -3.5 {
        let xy=input.uv.xy;
        let p=vec2<f32>(xy.x*(1.16-.36*xy.y),xy.y);
        let radius=dot(p,p);
        if radius>1. {discard;}
        let glint=max(0.,1.-length((p-vec2<f32>(-.35,.36))*vec2<f32>(4.,2.6)));
        let colour=vec3<f32>(.13+.19*input.uv.z,.002,.004)*(.96-.54*radius)
            +vec3<f32>(.16,.042,.031)*glint;
        return vec4<f32>(cas_tone(colour*stamp.material[0].y,input.fog),object.color.a);
    }
    let n=normalize(input.normal);
    let light=.34+.66*abs(dot(n,stamp.light.xyz));
    let end=select(vec3<f32>(.86,.77,.59),vec3<f32>(.61,.34,.23),input.uv.w< -2.5);
    let shade=mix(vec3<f32>(.33,.009,.012),end,smoothstep(.64,1.07,input.uv.z));
    return vec4<f32>(cas_tone(shade*light*stamp.material[0].y,input.fog),object.color.a);
}
