
fn wound_colour(base:vec3<f32>,p:vec3<f32>)->vec4<f32> {
    if stamp.injuries[147].z==1. {return vec4<f32>(base,0.);}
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
        let variant=fract(hit.w);
        if variant>0. {
            // A dry, dragged transfer with a torn margin and broken islands.
            let phase=variant*117.+f32(i)*2.8;
            let axis=vec2<f32>(cos(phase),sin(phase));
            let q=loc-vec2<f32>(sin(phase*3.),cos(phase*7.))*.028;
            let s=dot(axis,q);
            let t=dot(vec2<f32>(-axis.y,axis.x),q)+.004*sin(phase+s*120.);
            let fibres=sin(t*915.+s*57.+phase)*sin(s*356.+t*91.);
            let edge=.15*sin(s*230.+phase)+.17*cos(t*377.-s*120.)+.22*fibres;
            let blot=length(vec2<f32>(s/.056,t/.019))+edge+.28*s/.056;
            let dry=(1.-smoothstep(.24,.88+.18*(severity-4.),blot))*smoothstep(.0,.024,facing);
            result=mix(result,base*vec3<f32>(.41,.09,.08)+vec3<f32>(.046,.004,.003),dry*.86);
            continue;
        }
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
    let skull=stamp.injuries[50];
    if skull.w>0. && skull.w<3. && p.y>1.50 {
        // Evaluate a recessed wound on the struck side in head space.
        let d=p-vec3<f32>(0.,1.636,.007);
        let axis=skull.xyz;
        let right=normalize(cross(vec3<f32>(0.,1.,0.),axis));
        let xy=vec2<f32>(dot(d,right),dot(d,cross(axis,right)));
        let uv=xy*vec2<f32>(1.09,.92);
        let deep=skull.w>1.;
        let size=select(.044,.074,deep);
        let grain=sin(uv.x*717.+2.*sin(uv.y*389.))*cos(uv.y*541.-sin(uv.x*377.));
        let edge=length(uv)+.005*sin(uv.x*192.+sin(uv.y*71.))+.005*sin(uv.y*224.)+.002*grain;
        let side=smoothstep(-.003,.025,dot(d,axis))*(1.-smoothstep(.132,.17,length(d)));
        let split=abs(uv.x+.25*uv.y+.005*sin(uv.y*165.)+.001*grain);
        let crack=(1.-smoothstep(.001,.004,split))*(1.-smoothstep(size,size+.043,length(uv)));
        let raw=mix(vec3<f32>(.082,.002,.003),vec3<f32>(.43,.025,.013),.52+.39*grain);
        let rim=1.-smoothstep(.002,.009,abs(edge-size*.68));
        let torn=mix(raw,vec3<f32>(.82,.64,.42),rim*(.88+.12*grain));
        let fold=abs(sin(uv.x*316.+2.*sin(uv.y*125.+uv.x*83.))+sin(uv.y*247.+uv.x*69.)*.64);
        let inner=mix(vec3<f32>(.094,.004,.009),vec3<f32>(.61,.175,.14),smoothstep(.08,.87,fold));
        let core=select(raw,inner,deep && axis.y>-.3 && (axis.z<.85 || xy.y>.009));
        let exposed=mix(core,torn,smoothstep(size*.44,size*.69,edge));
        let zone=(1.-smoothstep(size*.83,size+.005,edge));
        result=mix(result,result*vec3<f32>(.79,.21,.24),side*(1.-smoothstep(size,size+.028,edge)));
        result=mix(result,exposed,side*max(zone,crack));
        gloss=max(gloss,side*zone);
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
    return Output(object.world_to_clip*world,mask,x,y,n,world.xyz,vec4<f32>(0.,0.,0.,1.),p,0.,vec3<f32>(0.));
}
// The collision solver owns both the stream and its impact marks.
// Construct a double-sided, velocity-aligned ribbon per recorded drop.
// The first ring follows the skin palette. The rest follows the recorded
// particle chain so free ends do not slide with the camera during playback.
fn soft_vertex(vertex:u32,instance:u32)->Output {
    if instance>=704u {
        let id=(instance-704u)/128u;
        let node=stamp.injuries[131u+id].xyz;
        let corner=select(vertex,3u-vertex,instance%2u==1u);
        let t=f32(instance/16u%8u+corner/2u)/8.;
        let a=f32(instance/2u%8u+corner%2u)*.78539816;
        let n=vec3<f32>(cos(a)*sin(t*3.141593),cos(t*3.141593),sin(a)*sin(t*3.141593));
        let seed=f32(id)*1.73;
        let r=.018+.003*cos(seed)+.003*sin(5.*a+seed)*sin(13.*t);
        let pos=node+n*r*vec3<f32>(1.23,.79,1.);
        return Output(object.world_to_clip*vec4<f32>(pos,1.),vec4<f32>(a,t,seed,-9.),n,n,n,pos,
            vec4<f32>(0.,0.,0.,1.),vec3<f32>(0.),0.,vec3<f32>(0.));
    }
    let optic=instance>=288u;
    let globe=instance>=448u;
    let segments=select(9u,select(5u,8u,globe),optic);
    let index=instance-select(0u,select(288u,448u,globe),optic);
    let side=index/(segments*16u);
    let base=select(115u+side*10u,135u+side*6u,optic);
    let slot=u32(select(stamp.injuries[147].x,stamp.injuries[147].y,optic))-1u;
    let rest=select(vec3<f32>(select(-.034,.034,side==1u),stamp.injuries[147].w,.012),eye_centre(side==1u),optic);
    var home=skin_world((rest-vec3<f32>(0.,.8,0.))*.5,vec4<u32>(255u,0u,0u,0u),vec4<u32>(slot)).xyz;
    if optic {
        for(var j=0u;j<u32(stamp.injuries[0].z);j++){
            let cut=26u+5u*j;
            if stamp.injuries[cut+2u].w==1. {home=debris_world(rest,cut).xyz;break;}
        }
    }
    let corner=select(vertex,3u-vertex,index%2u==1u);
    let ring=index/16u%segments+corner/2u;
    let theta=f32(index/2u%8u+corner%2u)*.78539816;
    let last=select(segments,5u,!optic && side==1u && stamp.injuries[131].w!=2.);
    let t=f32(ring)/f32(last);
    let seed=f32(side)*3.8;
    var pos=home;
    var n=vec3<f32>(0.,1.,0.);
    if globe {
        let a=t*3.141593;
        n=vec3<f32>(cos(theta)*sin(a),cos(a),sin(theta)*sin(a));
        pos=loose_eye(home,base)+.014*n;
    } else {
        let shift=home-stamp.injuries[base].xyz;
        let correction=select(1.-smoothstep(0.,.54,t),1.,optic);
        let centre=stamp.injuries[base+ring].xyz+shift*correction;
        let a=stamp.injuries[base+max(1u,ring)-1u].xyz;
        let b=stamp.injuries[base+min(last,ring+1u)].xyz;
        let axis=normalize(b-a+vec3<f32>(0.,.00001,.00001));
        let u=normalize(cross(axis,select(vec3<f32>(0.,1.,0.),vec3<f32>(1.,0.,0.),abs(axis.y)>.87)));
        n=u*cos(theta)+cross(axis,u)*sin(theta);
        let width=(.023+.004*sin(t*17.+seed)+.003*cos(theta*2.+t*7.))*(1.-.96*smoothstep(.84,1.,t));
        pos=centre+n*select(width,.0036-.0019*t,optic);
    }
    let kind=select(-6.,select(-7.,-8.,globe),optic);
    return Output(object.world_to_clip*vec4<f32>(pos,1.),vec4<f32>(theta,t,seed,kind),n,n,n,pos,
        vec4<f32>(0.,0.,0.,1.),vec3<f32>(0.),0.,vec3<f32>(0.));
}
fn jet_vertex(vertex:u32,instance:u32)->Output {
    let row=51u+2u*(instance/4u);
    let drop=stamp.injuries[row];
    let vel=stamp.injuries[row+1u];
    let centre=drop.xyz;
    let axis=normalize(vel.xyz+vec3<f32>(.0001,.0001,0.));
    let across=normalize(cross(axis,centre)+vec3<f32>(.00001,0.,0.));
    let vtx=select(vertex,2u-vertex,(instance%4u)>=2u);
    let corner=select(vtx,3u-vtx,instance%2u!=0u);
    let uv=vec2<f32>(select(-1.,1.,corner%2u!=0u),select(-1.,1.,corner>=2u));
    let seed=fract(sin(dot(vel.xyz,vec3<f32>(13.,0.,29.))+floor(vel.w)*31.)*177.25);
    let width=clamp(drop.w*(.088+.052*seed),.0025,.016);
    // Trail behind the swept position, never ahead of the impact.
    let age=fract(vel.w);
    let trail=min(age*256./60.,min(.155/max(.1,length(vel.xyz)),(.008+.033*seed)*(1.-.68*smoothstep(.0,.105,age))));
    let pos=centre+across*uv.x*width+axis*uv.y*width-(.5-.5*uv.y)*vel.xyz*trail;
    return Output(object.world_to_clip*vec4<f32>(pos,1.),vec4<f32>(uv,seed,-4.),across,axis,axis,pos,
        vec4<f32>(0.,0.,0.,1.),vec3<f32>(0.),0.,vec3<f32>(0.));
}
fn fragment_colour(input:Output)->vec4<f32> {
    if input.uv.w< -5.5 {
        let n=normalize(input.normal);
        let a=input.uv.x;
        let t=input.uv.y;
        let fibre=sin(7.*a+sin(27.*t+input.uv.z)*1.4+sin(45.*t+a*2.));
        let vein=smoothstep(.92,.999,fibre);
        let body=mix(vec3<f32>(.17,.009,.014),vec3<f32>(.57,.098,.083),.45+.21*cos(3.*a+15.*t)+.16*sin(t*79.));
        let tissue=select(body,vec3<f32>(.62,.27,.19),input.uv.w< -6.5);
        var base=select(tissue,vec3<f32>(.79,.63,.53),input.uv.w< -7.5);
        if input.uv.w< -8.5 {
            base=mix(vec3<f32>(.11,.005,.014),vec3<f32>(.68,.22,.17),smoothstep(.05,.69,abs(fibre)));
        }
        let light=max(0.,dot(n,normalize(vec3<f32>(.36,.86,.28))));
        let shade=mix(base,vec3<f32>(.19,.003,.008),.58*vein)*(.48+.57*light)+vec3<f32>(.38)*pow(light,24.);
        return vec4<f32>(cas_tone(shade*stamp.material[0].y,input.fog),object.color.a);
    }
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
