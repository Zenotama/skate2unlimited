struct Stamp { material:array<vec4<f32>,7>, sh:array<vec4<f32>,9>, attributes:array<vec4<f32>,3>,
    light:vec4<f32>, csm:array<vec4<f32>,4>, camera_lod:vec4<f32>, custom:array<vec4<f32>,22>, drape:vec4<f32>, injuries:array<vec4<f32>,154> }
// Legacy fit for imported waistlines and shirt hems only.
fn hip_contour(xz:vec2<f32>,y:f32)->vec2<f32> {
    let hip=1.-smoothstep(.876,1.043,y);
    let seat=1.-smoothstep(.0,.137,abs(y-.906));
    let centre=vec2<f32>(0.,.011-.010*seat);
    let radial=xz-centre;
    let size=stamp.custom[16].w;
    let radii=vec2<f32>(.131+.025*hip,.108+.005*hip+.007*seat)+size*vec2<f32>(.049,.056);
    let unit=radial/max(length(radial/radii),.001);
    let back=smoothstep(.015,.089,-unit.y);
    let shaping=back*(.006*seat*smoothstep(.0,.05,abs(unit.x))-.003*seat);
    let seat_fit=centre+unit-vec2<f32>(0.,shaping);
    if y<.910 || stamp.custom[7].y<.98 {return seat_fit;}
    let v=xz-vec2<f32>(0.,.011);
    let radius=torso_sample(v).x+.0035+.006*max(0.,size);
    let rim=vec2<f32>(0.,.011)+v*(radius/max(.001,length(v)));
    return mix(seat_fit,rim,smoothstep(.910,1.002,y));
}

fn torso_pair(i:u32)->vec2<f32> {
    let row=stamp.custom[7u+i/2u];
    return select(row.xy,row.zw,(i&1u)!=0u);
}
fn torso_sample(v:vec2<f32>)->vec2<f32> {
    let t=clamp(atan2(max(.000001,abs(v.x)),v.y)*2.86478898,0.,9.);
    let i=min(8u,u32(t));
    return mix(torso_pair(i),torso_pair(i+1u),t-f32(i));
}

// Measured torso edge and retail low-waist band use the same polar axis.
// Follow the elastic with a short flare, then continue down to the seat.
// Both layers query the same radius. The slider never enters this curve.
fn boxer_radius(dir:vec2<f32>, y:f32, rim:vec2<f32>, size:f32)->f32 {
    let side=dir.x*dir.x;
    let back=max(0.,-dir.y);
    let measured=rim.y>.98;
    let neutral=mix(.106,.130,side);
    let radius=select(neutral+size*.05,rim.x,measured);
    let height=select(1.03+.024*side,rim.y,measured);
    let band=smoothstep(.002,.043,height+.003-y);
    let ease=mix(.003,.012,side)+.008*back*back;
    let seat=smoothstep(.0,.11,.973-y);
    let fullness=.012*side+.015*back*back;
    return radius+.0028+ease*band+fullness*seat;
}

// Use the native cut wherever it already clears the boxers. Tighten a
// loose strap only as it slides, without reshaping the fabric below it.
fn trouser_radius(native:f32, surface:f32, below:f32, drop:f32, lift:f32)->f32 {
    let strap=1.-smoothstep(.039,.075,below);
    let cinch=strap*smoothstep(0.,.065,drop);
    let minimum=surface+.0065+lift;
    let outside=max(native,minimum);
    let fitted=mix(outside,minimum+.18*(outside-minimum),cinch);
    return mix(native,fitted,1.-smoothstep(.045,.092,below));
}

// Contour the unscaled deck around both trucks. Leave the hardware and axle spacing intact.
fn deck_shape(p:vec3<f32>)->vec3<f32> {
    if stamp.custom[12].w!=3. {return p;}
    let mode=stamp.custom[21].x;
    let end=smoothstep(.23,.415,abs(p.z));
    let nose=smoothstep(.20,.415,p.z);
    let tail=smoothstep(.20,.415,-p.z);
    var width=1.;
    var length_scale=1.;
    if mode==1. {width=1.03-.33*end;}
    if mode==2. {width=1.08+.14*nose-.23*tail;length_scale=1.-.05*tail;}
    if mode==3. {width=1.18-.14*nose+.20*tail;length_scale=1.-.12*nose;}
    if mode==4. {width=1.06-.25*nose+.10*tail;length_scale=1.-.095*end;}
    let rail=smoothstep(.027,.091,abs(p.x));
    return vec3<f32>(p.x*mix(1.,width,rail),p.y,p.z*length_scale);
}
// Centres of retail whole-torso arm sections, in metres. Mirrored
// coordinates keep the sleeve ring and its joint weights on one axis.
fn arm_distance(p:vec3<f32>)->f32 {
    return dot(vec3<f32>(abs(p.x)-.373,p.y-1.193,p.z-.003),vec3<f32>(.64,-.69,.34));
}
fn arm_centre(d:f32)->vec3<f32> {
    let axis=mix(vec3<f32>(.69,-.74,.17),vec3<f32>(.64,-.72,.37),smoothstep(-.06,.04,d));
    return vec3<f32>(.373,1.193,.003)+d*axis;
}
// Close the two front panels from the hem upward. The same bind-space
// adjustment runs in the depth and colour passes before skeletal skinning.
fn fit_outer(p:vec3<f32>)->vec3<f32> {
    if stamp.custom[12].w!=7. {return p;}
    let adjustment=stamp.custom[21].xyz;
    let x=abs(p.x);
    let side=sign(p.x);
    let roll=select(adjustment.z,adjustment.y,p.x>0.);
    if x>.224 {
        // Spread shortening across both sections of the bent arm.
        // Use the sleeve centreline, not the outer edge, to pick a
        // position on the arm. Avoid stacking wrist rings at the elbow.
        if roll<=0. {return p;}
        let t=smoothstep(.224,.308,x);
        let along=arm_distance(p);
        let radial=vec3<f32>(x,p.y,p.z)-arm_centre(along);
        let dst=along-roll*.368*clamp(along+.19,0.,.46);
        let radius=max(.001,length(radial));
        // Allow for different skin weights through the joint. Taper the
        // gathered fabric towards the wrist without flattening its rings.
        let elbow=1.-smoothstep(.035,.132,abs(dst));
        // The wrist edge encloses a narrower section of the forearm
        // than the last fold. Preserve that taper at maximum roll.
        let hem=smoothstep(.147,.210,along);
        let clearance=mix(.046+.013*elbow,.049,hem);
        let limit=mix(.075,.052,hem);
        let sized=mix(radius,clamp(radius,clearance,limit),roll*smoothstep(-.15,-.044,along));
        let fit=arm_centre(dst)+radial*(sized/radius);
        return mix(p,fit*vec3<f32>(side,1.,1.),t);
    }
    if adjustment.x==0. {return p;}
    let stop=.865+.647*adjustment.x;
    let sections=stamp.custom[15];
    let t=clamp((p.y-.94)/.148,0.,3.);
    let segment=min(2u,u32(t));
    let edge=mix(sections[segment],sections[segment+1u],t-f32(segment));
    let close=(1.-smoothstep(stop-.049,stop+.03,p.y))*smoothstep(.04,.077,p.z);
    let fold=close*(1.-smoothstep(edge+.016,.195,x));
    let new_x=mix(x,max(-.003,x-edge-.01),fold);
    let bulge=max(0.,.148-.058*smoothstep(.94,1.29,p.y)-p.z);
    return vec3<f32>(side*new_x,p.y,p.z+(.016+bulge)*fold);
}

// Six folded radial samples per slice, from the sternum to the spine.
// The upper three slices are closer together through the collar.
fn upper_sample(i:u32)->f32 {
    let row=i/4u;
    return stamp.custom[7u+row+select(0u,1u,row>=5u)][i%4u];
}
fn upper_radius(v:vec2<f32>,y:f32)->f32 {
    let h=clamp(min(2.,(y-1.17)/.095)+max(0.,(y-1.36)/.052),0.,5.);
    let angle=clamp(atan2(max(.000001,abs(v.x)),v.y)*1.59154943,0.,5.);
    let i=min(4u,u32(angle));
    let j=min(4u,u32(h));
    let k=6u*j+i;
    let s=angle-f32(i);
    let radii=vec4<f32>(upper_sample(k),upper_sample(k+1u),upper_sample(k+6u),upper_sample(k+7u));
    let t=h-f32(j);
    let weights=vec4<f32>((1.-s)*(1.-t),s*(1.-t),(1.-s)*t,s*t);
    // A neckline or an open panel may have no intersection on a ray.
    // Never interpolate such a miss as a point on the spine.
    return dot(weights,radii)/max(.0001,dot(weights,step(vec4<f32>(.001),radii)));
}

// Match the bind-space clipping planes in pants_cuffs.
fn cuff_height(x:f32)->f32 {
    let level=select(stamp.custom[13].y,stamp.custom[13].x,x>0.);
    return select(select(0.,.21,level==1.),select(.34,.50,level==3.),level>=2.);
}

// Slide fabric over the joints. Keep the hem and folded lip fixed,
// ease into the stack, then carry the rise and fly down together.
fn denim_travel(y:f32, cuff:f32)->f32 {
    let start=max(.107,cuff+.042);
    let span=.698+.265*cuff-start;
    let ease=.061;
    let t=clamp(y-start,0.,span);
    let lo=max(0.,ease-t);
    let hi=max(0.,t-span+ease);
    return clamp((t-.5*ease+(lo*lo-hi*hi)/(2.*ease))/(span-ease),0.,1.);
}

fn trouser_axis(y:f32, side:f32)->vec2<f32> {
    let t=smoothstep(.36,.589,y);
    return vec2<f32>(side*mix(.106,.094,t),mix(-.041,.016,t));
}

fn fit_pants(source:vec3<f32>,uv:vec2<f32>)->vec3<f32> {
    let hood=stamp.custom[21].x;
    if stamp.custom[20].w==15. && hood>0. && stamp.injuries[46].w!=27. {
        // Ease the crown under the hood. Preserve the projecting bill and
        // release the fit when a bail detaches the hat.
        let crown=smoothstep(hood-.170,hood-.068,source.y);
        // Preserve the panel at the forehead but taper its upper corners
        // where the hood curves inward. Taller hoods leave more headroom.
        let roof=smoothstep(hood-.065,hood-.026,source.y)*(1.-smoothstep(.087,.123,source.z));
        let inside=max(1.-smoothstep(.005,.064,source.z),roof);
        let scale=1.-.135*crown*inside;
        let y=min(source.y-.014*crown*inside,hood-.018);
        return vec3<f32>(source.x*scale,y,source.z*scale);
    }
    if stamp.custom[20].w==9. {
        let layer=stamp.custom[20];
        if layer.z>0. || (layer.x>0. && layer.y>=1.) {return vec3<f32>(0.,1.32,0.);}
        let chest=stamp.custom[15];
        let t=clamp((source.y-1.12)/.12,0.,3.);
        let i=min(2u,u32(t));
        let front=mix(chest[i],chest[i+1u],t-f32(i));
        let anchor=1.-smoothstep(1.38,1.53,source.y);
        let weight=anchor*smoothstep(-.015,.075,source.z);
        let cover=layer.x*(1.-smoothstep(.865+.647*layer.y,.940+.647*layer.y,source.y));
        let swing=stamp.custom[21].xy*weight*mix(1.,.15+.42*(1.-cover),layer.x);
        let x=source.x+swing.x;
        let z=max(.064,front)-.021*smoothstep(.015,.132,abs(x));
        let lift=swing.x*swing.x*1.12;
        // Retain relief between links and the pendant while seating the
        // rear of the chain against the active garment, even on a bare chest.
        let rest=mix(.151,.071,smoothstep(1.13,1.52,source.y));
        let relief=clamp((source.z-rest)*.45,-.002,.006);
        let outward=mix(.0035,.002,layer.x);
        let back=(1.-smoothstep(-.105,-.05,source.z))*(1.-layer.x);
        return vec3<f32>(x,source.y+lift,mix(source.z,z+outward+relief,weight)+swing.y-.014*back);
    }
    var bind=fit_outer(source);
    if stamp.injuries[50].w>0. {
        if stamp.injuries[147].z==1. {
            // Translate each globe rigidly with its socket, including an
            // uninjured eye on the edge of a neighbouring impact.
            let right=source.x>0.;
            return source+socket_shift(right);
        }
        bind+=skull_offset(source);
    }
    let mode=stamp.custom[20].w;
    let x=abs(source.x);
    if mode==24. {
        // Tuck only the lateral neck seam beneath the crew neck. Keep the
        // exposed throat, tattoo coordinates and facial silhouette intact.
        // Outer skirt vertices reach 1.500 m at maximum Size. Start
        // easing out above that ring, before the next row under the jaw.
        let corner=smoothstep(.066,.105,x)*(1.-smoothstep(1.506,1.553,source.y));
        bind.x-=source.x*.17*corner;
        bind.y-=.034*corner;
        // At maximum Size the lower front edge crosses the fabric by
        // several millimetres. Ease it back below the visible collar.
        let front=smoothstep(.018,.055,source.z)*(1.-smoothstep(1.430,1.463,source.y));
        bind.z-=source.z*.14*corner+.012*front;
        return bind;
    }
    let backing=(stamp.custom[21].z==23. || stamp.custom[21].z==22.) && (mode==0. || mode==7. || mode==8.);
    if mode==20. || backing {
        let arm=smoothstep(.193,.267,x);
        let d=arm_distance(source);
        let axis=arm_centre(d)*vec3<f32>(sign(source.x),1.,1.);
        let delta=source-axis;
        let r=max(.001,length(delta));
        let v=source.xz-vec2<f32>(0.,.011);
        let radius=max(.001,length(v));
        let torso=(1.-arm)*smoothstep(1.04,1.16,source.y)*(1.-smoothstep(1.475,1.535,source.y));
        let sleeve=arm*(1.-smoothstep(.176,.244,d));
        var panel=-.004*torso;
        var extra=-.0035*sleeve;
        if mode==20. {
            // Only lift cloth inside the body envelope. Keep loose folds.
            let limit=upper_radius(v,source.y);
            panel=clamp(limit+.007-radius,0.,.025)*torso*smoothstep(.026,.06,limit);
            let cuff=.041+.019*(1.-smoothstep(-.13,.045,d));
            extra=clamp(cuff-r,0.,.015)*sleeve;
        }
        let shoulder=smoothstep(.084,.145,x)*(1.-smoothstep(.215,.287,x))*smoothstep(1.31,1.448,source.y);
        let pit=smoothstep(.118,.157,x)*(1.-smoothstep(.22,.252,x))*
            smoothstep(1.125,1.255,source.y)*(1.-smoothstep(1.31,1.405,source.y));
        if mode==20. {
            // Keep the imported hem clear of a belt even where a tight
            // button shirt crosses the buckle.
            let front=smoothstep(.062,.121,source.z)*(1.-smoothstep(.058,.114,x));
            let hemline=smoothstep(.77,.835,source.y)*(1.-smoothstep(1.032,1.105,source.y));
            panel+=front*hemline*clamp(.166-source.z,0.,.024);
            bind.y+=.005*shoulder;
        } else if stamp.custom[21].z==23. {
            bind.y-=.009*shoulder;
            bind.x-=sign(source.x)*.008*pit;
            bind.z-=source.z*.066*pit;
        }
        bind+=vec3<f32>(v.x,0.,v.y)*(panel/radius)+delta*(extra/r);
    }
    let hem=stamp.custom[21];
    if (mode==3. || mode==17. || mode==18.) && hem.w==1. {
        // Shorten or lengthen the original panel from the hem up. The
        // shoulders, neck, arm mesh and graphics on the chest stay fixed.
        let side=1.-smoothstep(.196,.258,abs(source.x));
        let weight=side*(1.-smoothstep(hem.y,max(1.21,hem.y+.245),source.y));
        let edge=select(max(.925,hem.z+.012),.969,mode==3.);
        let crop=clamp(edge-hem.y,0.,select(.135,.099,mode==3.));
        let delta=select(crop,-.066,hem.x==2.);
        bind.y+=weight*select(delta,.978-hem.y,mode==17.);
        if mode==18. && hem.x==2. && hem.z>0. {
            // Long panels cross the widest part of the hips. Preserve loose
            // folds and push only the intersections out of the trouser sides.
            let hip=1.-smoothstep(.86,1.028,bind.y);
            let half_width=mix(.172,.222,hip);
            let depth=mix(.139,.167,hip);
            let offset=bind.xz-vec2<f32>(0.,.003);
            let r=length(offset/vec2<f32>(half_width,depth));
            let coverage=(1.-smoothstep(.976,1.073,bind.y))*
                (1.-smoothstep(.224,.274,abs(source.x)));
            let lift=clamp(1./max(.75,r)-1.,0.,.19)*coverage;
            bind+=vec3<f32>(offset.x,0.,offset.y)*lift;
        }
        if hem.x==1. {
            // Cropped tees hug the ribcage. Keep a little ease for folds
            // and fade back into the original underarm and upper chest.
            let axis=vec2<f32>(0.,.011);
            let radial=bind.xz-axis;
            let radius=max(length(radial),.001);
            let ribs=smoothstep(1.10,1.34,bind.y);
            let desired=length(hip_contour(bind.xz,bind.y)-axis)+.008+.017*ribs;
            let panel=side*(1.-smoothstep(1.14,1.345,bind.y));
            // Ease over fixed waistbands instead of pinching the back
            // through them with the adjustable denim contour.
            let overlap=select(0.,1.-smoothstep(hem.z,hem.z+.062,bind.y),mode==18. && hem.z>0.);
            let fixed=radial/vec2<f32>(.181,.151);
            let clearance=radius/max(.001,length(fixed));
            let regular=clamp((radius-desired)*.87,0.,.043)*panel;
            let reduction=mix(regular,clamp((radius-clearance)*.88,-.022,.055),overlap*side);
            let fitted=radial*(1.-reduction/radius)+axis;
            bind=vec3<f32>(fitted.x,bind.y,fitted.y);
        }
        if mode==17. {
            let rim=hip_contour(bind.xz,bind.y);
            let blouse=.016*smoothstep(1.030,1.072,bind.y);
            let dir=normalize(rim+vec2<f32>(.000001));
            let at_belt=rim+dir*(blouse-.005);
            let xz=mix(bind.xz,at_belt,side*(1.-smoothstep(1.033,1.137,bind.y)));
            return vec3<f32>(xz.x,bind.y,xz.y);
        }
    }
    if stamp.custom[12].w==3. {return deck_shape(bind);}
    let waist=stamp.custom[20];
    if waist.w==19. {
        // Raise the panel to the retail high waist. Both cuts share the
        // top edge but the Low cut retains its sewn-in underwear strip.
        let y=bind.y+waist.z*smoothstep(.735,.946,bind.y);
        let edge=hip_contour(bind.xz,y);
        let centre=vec2<f32>(0.,.011);
        // Leave room for the long rim chords on the simplified sweatpants.
        let target_xz=edge+.0085*normalize(edge-centre+vec2<f32>(.000001));
        let xz=mix(bind.xz,target_xz,smoothstep(.953,.997,bind.y)*.9);
        return vec3<f32>(xz.x,y,xz.y);
    }
    if waist.w==7. {
        // Only imported flat-cut waistlines need a torso extension.
        if waist.z<=0. {return bind;}
        let v=bind.xz-vec2<f32>(0.,.011);
        let native=torso_sample(v);
        let height=select(1.028+.027*smoothstep(.035,.13,abs(bind.x)),native.y,native.y>.98);
        let hem=(1.-smoothstep(.003,.020,bind.y-height))*(1.-smoothstep(.19,.23,abs(bind.x)));
        let y=mix(bind.y,min(bind.y,waist.z),hem);
        return vec3<f32>(bind.x,y,bind.z);
    }
    if waist.w==5. {
        // Scale individual hardware around its attachment or mesh center.
        return waist.xyz+(bind-waist.xyz)*stamp.custom[21].x;
    }
    if waist.w==4. {return bind;}
    if waist.w==2. {
        // Keep the sampled retail band in bind space. Size expands the
        // seat about the pelvis and the openings about each thigh.
        // The stock bind shape already matches the slim endpoint.
        let size=max(0.,stamp.custom[16].w);
        let centre=vec2<f32>(sign(bind.x)*.093,.015);
        let legs=bind.xz+(bind.xz-centre)*(.34*size);
        let axis=vec2<f32>(0.,.011);
        let offset=bind.xz-axis;
        let dir=offset/max(.00001,length(offset));
        let rim=torso_sample(offset);
        var height=bind.y;
        if rim.y>.98 && bind.y>.97 {
            let depth=uv.y*.281;
            let contact=1.-smoothstep(.0,.043,depth);
            height+=clamp(rim.y+.003-depth-bind.y,-.008,.009)*contact;
        }
        let radius=boxer_radius(dir,height,rim,size);
        // Carry the outside panel down past the lowest belt. Leave
        // inner saddle vertices on the authored split between the legs.
        let outside=smoothstep(.071,.105,length(offset));
        let panel=mix(smoothstep(.824,.850,height),smoothstep(.784,.845,height),outside);
        var cloth=mix(legs,axis+dir*radius,panel);
        // Keep the first folded row behind the belt, including at low LOD.
        let buried=smoothstep(.022,.054,waist.z-height)*(1.-smoothstep(.0,.36,drop_amount()));
        cloth=axis+(cloth-axis)*(1.-.10*buried);
        return vec3<f32>(cloth.x,height,cloth.y);
    }
    if waist.w==3. {
        // Only move tight portions of the hem. Loose garments and sleeves
        // outside the waist envelope already clear the hardware.
        let overlap=smoothstep(.752,.876,bind.y)*(1.-smoothstep(waist.x,waist.x+.055,bind.y));
        let hip=1.-smoothstep(.91,1.065,bind.y);
        let loops=1.-smoothstep(.026,.074,abs(bind.y-waist.x+.027));
        let radii=mix(vec2<f32>(.151,.121),vec2<f32>(.184,.144),hip)+waist.y*loops+waist.z*vec2<f32>(.032,.038);
        let v=bind.xz-vec2<f32>(0.,.012);
        let r=length(v/radii);
        let expand=overlap*smoothstep(.54,.83,r)*max(0.,1./max(.74,r)-1.);
        return bind+vec3<f32>(v.x,0.,v.y)*expand;
    }
    if waist.w!=1. {return bind;}
    let cut=stamp.custom[16].z;
    let shorts=cut==2.;
    let slim=cut==1.;
    let sag=max(0.,-waist.x);
    let cuff_y=cuff_height(bind.x);
    var travel=smoothstep(.56,.85,bind.y);
    if sag>0. {
        travel=select(denim_travel(bind.y,cuff_y),smoothstep(.105,.69,bind.y),shorts);
    }
    let y=bind.y+waist.x*travel;
    let side=select(-1.,1.,bind.x>0.);
    var base=bind.xz;
    if sag>0. && !shorts {
        // Follow the offset between calf and thigh. Stack excess above
        // the finished edge of this leg, including asymmetric rolls.
        let away=bind.xz-trouser_axis(bind.y,side);
        let distance=y-max(.09,cuff_y);
        let ripple=sin(68.*distance+side*.72+away.y*11.)+.34*sin(113.*distance+2.7*side);
        let stack=smoothstep(.038,.079,distance)*(1.-smoothstep(.146,.29,distance));
        let gather=sag*stack*select(.064,.042,slim)*(.84+.61*ripple);
        base=trouser_axis(y,side)+away*(1.+gather/max(.001,length(away)));
    }
    if shorts && sag>0. {
        // The calf sits behind the knee. Translate the entire opening
        // down that centreline, then clear the outer knee-high sock.
        let calf=1.-smoothstep(.345,.525,y);
        let axis=vec2<f32>(side*mix(.095,.108,calf),mix(.006,-.044,calf));
        let shift=axis-vec2<f32>(side*.095,.006);
        let hem=1.-smoothstep(.52,.644,y);
        let rel=bind.xz+shift-axis;
        let leg_radius=vec2<f32>(.081,.090)+.006*smoothstep(.40,.57,y);
        let ratio=length(rel/leg_radius);
        base=bind.xz+hem*(shift+rel*max(0.,1./max(.30,ratio)-1.));
    }
    let below=waist.z-y;
    if below>=.092 {return vec3<f32>(base.x,y,base.y);}
    let axis=vec2<f32>(0.,.011);
    let radial=base-axis;
    let radius=max(.00001,length(radial));
    let dir=radial/radius;
    let surface=boxer_radius(dir,y,torso_sample(radial),max(0.,stamp.custom[16].w));
    let keeper=uv.x>=4. && uv.x<7.1;
    let bridge=uv.x>=6. && uv.x<7.1;
    let hardware=uv.x>=8. && uv.x<=9. && uv.y>=8. && uv.y<13.;
    let gear=select(.0045,.011,uv.y>=10.);
    let lift=select(select(0.,gear,hardware),select(.001,.0085,bridge),keeper);
    let fit=axis+dir*trouser_radius(radius,surface,below,sag,lift);
    return vec3<f32>(fit.x,y,fit.y);
}


// Bind the rim to the same two joints on all three surfaces. Fade back
// to the original leg and torso influences outside the contact area.
// Slots are encoded as 1 + forearm fraction. Missing samples use
// the analytic curve individually to avoid discontinuities at mesh seams.
fn elbow_sample(base:u32,i:u32)->f32 {
    let val=stamp.custom[base+i/4u][i%4u];
    let analytic=smoothstep(-.065,.068,f32(i)*.03-.105);
    return select(analytic,mix(analytic,clamp(val-1.,0.,1.),.8),val>=1.);
}
fn skull_offset(source:vec3<f32>)->vec3<f32> {
    let hit=stamp.injuries[50];
    if hit.w<=0. {return vec3<f32>(0.);}
    let rel=source-vec3<f32>(0.,1.636,.007);
    let depth=dot(rel,hit.xyz);
    let off=rel-hit.xyz*depth;
    let band=smoothstep(1.497,1.556,source.y)*(1.-smoothstep(1.755,1.826,source.y));
    let dent=(1.-smoothstep(.023,.112,length(off)))*smoothstep(.004,.105,depth)*band;
    let split=select(0.,.007*sin(off.x*247.+off.z*149.+off.y*311.),hit.w>=2.);
    return (vec3<f32>(select(-.012,.012,hit.x>=0.),-.017,.004)-hit.xyz*(select(.039,.066,hit.w>=2.)+split))*dent;
}
fn socket_shift(right:bool)->vec3<f32> {
    // Sample the eyelid surface, not the recessed centre of the eyeball.
    return skull_offset(vec3<f32>(select(-.031,.031,right),1.648,.089));
}
fn eye_centre(right:bool)->vec3<f32> {
    return vec3<f32>(select(-.031,.031,right),1.648,.075)+socket_shift(right);
}
fn loose_eye(root:vec3<f32>,base:u32)->vec3<f32> {
    let tip=stamp.injuries[base+5u].xyz;
    if stamp.injuries[base].w==3. {return tip;}
    return root+tip-stamp.injuries[base].xyz;
}
// Drop the complete outer garment once. Each leg follows its shin,
// but the fly, inseam, waistband and belt must span both moving shins.
fn drop_amount()->f32 {
    return select(0.,stamp.custom[19].x,stamp.custom[19].z == -707.);
}

// Slide along the bent leg. A straight interpolation from hip to
// ankle takes a shortcut through the front of the thigh and knee.
struct LegSection { centre:vec3<f32>, up:vec3<f32> }
fn leg_section(upper:f32,lower:f32,side:f32,y:f32)->LegSection {
    let i=u32(lower-1.)*3u;
    let j=u32(max(1.,upper)-1.)*3u;
    let t=select(0.,smoothstep(.41,.55,y),upper>=1.);
    let x=mix(palette.rows[i],palette.rows[j],t);
    let v=mix(palette.rows[i+1u],palette.rows[j+1u],t);
    let z=mix(palette.rows[i+2u],palette.rows[j+2u],t);
    let axis=trouser_axis(y,side);
    let p=vec4<f32>(axis.x,y,axis.y,1.);
    return LegSection(vec3<f32>(dot(p,x),dot(p,v),dot(p,z)),vec3<f32>(x.y,v.y,z.y));
}

fn lining_row(uv:vec2<f32>)->f32 {
    return clamp(round((uv.x-32.)*.25),0.,3.);
}

fn dropped_garment(bind:vec3<f32>,fit:vec3<f32>,world:vec4<f32>,uv:vec2<f32>)->vec4<f32> {
    let amount=drop_amount();
    let joints=stamp.custom[15].zw;
    if amount<=0. || stamp.custom[20].w!=1. || min(joints.x,joints.y)<1. {return world;}

    // Compress the leg panels into folds above the shoes. Use the
    // original cut for the vertical parameter so a low waist doesn't
    // flatten the rise. Keep the last 65 mm at full height for hardware.
    let side=select(-1.,1.,bind.x>0.);
    let hem=select(max(.085,cuff_height(bind.x)),.395,stamp.custom[16].z==2.);
    let leg=clamp((bind.y-hem)/(.70-hem),0.,1.);
    let band=stamp.custom[20].y-.065;
    let rise=clamp((bind.y-.70)/max(.08,band-.70),0.,1.);
    let join=smoothstep(.55,.79,bind.y);
    let radial=fit.xz-trouser_axis(fit.y,side);
    let dir=radial/max(.001,length(radial));
    let fold=sin(24.*leg+1.65*dir.x+side)+.38*cos(39.*leg+dir.y);
    let width=.084+.015*sin(leg*3.14159)+.008*fold;
    let tube=dir*width;
    let y=.101+.092*leg+.063*rise+max(0.,bind.y-band);

    // Use a common cross section at each height. Spread the centre of
    // the waist between the ankles, leaving room around both calves.
    // Bend the band down between the shins, including the buckle.
    let span=clamp(fit.x/.133,-1.,1.);
    let sag=.037*(1.-span*span);
    let height=y+mix(.007*side*dir.y,-sag,join);
    let at=mix(fit.y,height,amount);
    let l=leg_section(stamp.custom[15].x,joints.x,1.,at);
    let r=leg_section(stamp.custom[15].y,joints.y,-1.,at);
    let across=l.centre-r.centre;
    let axis=across/max(.0001,length(across));
    let normal=cross(axis,l.up+r.up);
    let front=normal/max(.0001,length(normal));
    let anchor=mix(side,span,join);
    let centre=mix(r.centre,l.centre,.5+.5*anchor);
    let panel=vec2<f32>(fit.x-.062*span,(fit.z-.011)*.86);
    // Allow extra clearance while the waistband travels over the knees.
    let clearance=1.+.18*smoothstep(.31,.49,at);
    let offset=mix(tube,panel,join)*clearance;
    var gathered=centre+axis*offset.x+front*offset.y;
    if uv.x>30. {
        // Roll over the lip, descend inside the waist, then close the
        // recess below the visible edge with a fold under the calves.
        let row=u32(lining_row(uv));
        let inset=array<f32,4>(0.,.075,.19,1.)[row];
        let recess=array<f32,4>(0.,.003,.047,.078)[row];
        let up=l.up+r.up;
        gathered=mix(gathered,.5*(l.centre+r.centre),inset)
            -up*(recess/max(.0001,length(up)));
    }
    return mix(world,vec4<f32>(gathered,1.),smoothstep(0.,.32,amount));
}

fn leg_motion(fit:vec3<f32>,bind:vec3<f32>)->vec3<f32> {
    if stamp.custom[19].z != -707. {return fit;}
    let side=select(-1.,1.,bind.x>0.);
    let motion=select(stamp.custom[18].xyz,stamp.custom[17].xyz,bind.x>0.);
    let y=fit.y;
    let rim=max(.13,cuff_height(bind.x)+.045);
    let free=smoothstep(rim,rim+.074,y)*(1.-smoothstep(.67,.765,y))
        *smoothstep(.031,.082,abs(fit.x));
    let shin=1.-smoothstep(.38,.461,y);
    let thigh=smoothstep(.501,.59,y);
    let radial=fit.xz-trouser_axis(y,side);
    let dir=radial/max(.001,length(radial));
    let lag=motion.x*thigh+motion.y*shin;
    let fold=.73+.27*sin((y-rim)*51.+dir.x*side*1.8);
    let lift=max(0.,lag*dir.y)*free*fold;
    // Move both surfaces of the folded lip together. The rolled leg
    // underneath has 25 mm overlap. Leave at least 10 mm at peak lift.
    let cuff=cuff_height(bind.x);
    let edge=max(.105,cuff);
    let travel=min(motion.z,select(.018,.015,cuff>0.))*
        (1.-smoothstep(edge+.055,edge+.188,y));
    let slide=trouser_axis(y+travel,side)-trouser_axis(y,side);
    return fit+vec3<f32>(dir.x*lift+slide.x,travel,dir.y*lift+slide.y);
}

fn fitted_world(position:vec3<f32>,bind:vec3<f32>,fit:vec3<f32>,uv:vec2<f32>,
        weights:vec4<u32>,indices:vec4<u32>)->vec4<f32> {
    let world=skinned_garment(position,bind,fit,weights,indices);
    return dropped_garment(bind,fit,world,uv);
}

fn skinned_garment(position:vec3<f32>,bind:vec3<f32>,fit:vec3<f32>,
        weights:vec4<u32>,indices:vec4<u32>)->vec4<f32> {
    let local=position+(leg_motion(fit,bind)-bind)*.5;
    let original=skin_world(local,weights,indices);
    if stamp.injuries[147].z==1. {
        let base=select(135u,141u,bind.x>0.);
        let mode=stamp.injuries[base].w;
        if mode==1. {return skin_world(local+vec3<f32>(0.,0.,.0025),weights,indices);}
        if mode>=2. {
            let centre=eye_centre(bind.x>0.);
            let home=skin_world((centre-vec3<f32>(0.,.8,0.))*.5,weights,indices);
            return vec4<f32>(loose_eye(home.xyz,base)+(original.xyz-home.xyz)*1.08,1.);
        }
    }
    let waist=stamp.custom[20];
    if stamp.custom[12].w==7. && abs(bind.x)>.29 {
        let bones=stamp.custom[16];
        let left=bind.x>0.;
        let roll=select(stamp.custom[21].z,stamp.custom[21].y,left);
        let arm=select(bones.y,bones.x,left);
        let shoulder=select(bones.w,bones.z,left);
        if roll>0. && arm>0. && shoulder>0. {
            let joint=arm_distance(fit);
            let base=select(9u,7u,left);
            let t=clamp((joint+.105)/.03,0.,7.);
            let i=min(u32(t),6u);
            let sampled=mix(elbow_sample(base,i),elbow_sample(base,i+1u),t-f32(i));
            let w=u32(round(255.*mix(sampled,step(0.,joint),smoothstep(.079,.112,abs(joint)))));
            let pose=skin_world(local,vec4<u32>(w,255u-w,0u,0u),
                vec4<u32>(u32(arm-1.),u32(shoulder-1.),0u,0u));
            return mix(original,pose,smoothstep(-.117,.025,arm_distance(bind))*smoothstep(.0,.49,roll));
        }
    }
    if waist.w!=1. && waist.w!=2. && waist.w!=7. && waist.w!=17. && waist.w!=19. {return original;}
    if waist.w==1. && waist.x>=0. {return original;}
    let joints=select(waist.xy,stamp.custom[21].xy,waist.w==1.);
    if joints.x<1. {return original;}
    let hips=u32(joints.x-1.);
    let spine=u32(round(90.*smoothstep(.96,1.035,fit.y)));
    let torso=skin_world(local,vec4<u32>(255u-spine,spine,0u,0u),
        vec4<u32>(hips,u32(max(1.,joints.y)-1.),0u,0u));
    if waist.w==19. {
        let band=smoothstep(.951,1.022,fit.y)*(1.-smoothstep(.158,.19,abs(bind.x)));
        return mix(original,torso,band);
    }
    if waist.w==7. || waist.w==17. {
        let blend=(1.-smoothstep(1.026,1.09,fit.y))*(1.-smoothstep(.158,.19,abs(bind.x)));
        return mix(original,torso,blend);
    }
    // Common hip and knee curves are functions of anatomical height.
    // The belt and exposed liner follow the same leg even at minimum waist.
    let leg=stamp.custom[15];
    let twist=stamp.custom[16];
    let left=fit.x>0.;
    let upper=select(leg.y,leg.x,left);
    let lower=select(leg.w,leg.z,left);
    let turn=select(twist.y,twist.x,left);
    let thigh=select(upper,turn,turn>0.);
    if thigh<1. {return mix(original,torso,smoothstep(.745,1.005,fit.y));}
    // A sliding thigh row is coarser than the original knee rings.
    // Interpolate over its neighbours to avoid a single angular crease.
    let slide=smoothstep(.0,.046,bind.y-fit.y);
    let knee=mix(smoothstep(.425,.532,fit.y),smoothstep(.403,.567,fit.y),slide);
    let shin=select(0.,1.-knee,lower>0.);
    let twist_weight=select(1.,.70,upper>0.);
    let w=vec3<u32>(round(255.*vec3<f32>((1.-shin)*twist_weight,shin,0.)));
    let leg_pose=skin_world(local,vec4<u32>(w,0u),
        vec4<u32>(u32(thigh-1.),u32(max(1.,lower)-1.),hips,u32(max(1.,upper)-1.)));
    // A low crotch bridges both thighs. Use continuous bilateral weights
    // across the seam, keeping the belt on the pelvis during a wide stance.
    // Use the same reference space on both sides of a moving waistband.
    // In a crouch, sampling the original (unlowered) denim height gives
    // adjacent rows opposite weights and folds the liner through the belt.
    let drop=select(0.,smoothstep(.005,.135,-waist.x),waist.w==1.);
    // Only widen the blend across the sewn gusset. Above it the leg
    // must have the same influence as the fixed liner at this height.
    let gusset=drop*select(1.-smoothstep(.744,.837,fit.y),1.,twist.z==2.);
    let seam=1.-smoothstep(.0,mix(.086,.136,gusset),abs(fit.x));
    let opposite=select(leg.x,leg.y,left);
    let far_joint=select(opposite,select(twist.x,twist.y,left),select(twist.x,twist.y,left)>0.);
    let far_weight=select(255u,179u,opposite>0.);
    let other=skin_world(local,vec4<u32>(far_weight,0u,0u,0u),
        vec4<u32>(u32(max(1.,far_joint)-1.),hips,hips,u32(max(1.,opposite)-1.)));
    // Identify the sewn bridge before moving it. A low waist can otherwise
    // put the entire first row below the bilateral blend, tearing it wide.
    let saddle=mix(smoothstep(.60,.80,fit.y),smoothstep(.595,.752,bind.y),gusset);
    let inner=seam*saddle;
    let bilateral=mix(leg_pose,other,select(0.,.5*inner,far_joint>0.));
    let rear=1.-smoothstep(-.097,.068,fit.z);
    // Fixed anatomical waist, never the moving garment edge. Previously
    // the entire exposed back was rigid above .861 m. Start the bend
    // immediately below the elastic and distribute it through the saddle.
    let pelvis=smoothstep(.780,1.012,fit.y);
    let seat=smoothstep(.716,1.004,fit.y);
    let anchor=mix(pelvis,seat,max(rear,inner));
    var anchored=mix(bilateral,torso,anchor);
    if anchor>0. && anchor<1. {
        // Limit loss of hip volume on deep bends. Measure compression of
        // the radial vector about the moving joint, not world translation.
        let centre=vec3<f32>(.09*clamp(fit.x/.09,-1.,1.),.89,.004);
        let pivot=(centre-vec3<f32>(0.,.8,0.))*.5;
        let root=skin_world(pivot,vec4<u32>(255u,0u,0u,0u),vec4<u32>(hips));
        let socket=skin_world(pivot,vec4<u32>(255u,0u,0u,0u),vec4<u32>(u32(thigh-1.)));
        let radial=anchored.xyz-mix(socket.xyz,root.xyz,anchor);
        // Preserve the scaled radius, including asymmetric thigh bulk.
        // A rest-length target would partially undo the Size and Muscle controls.
        let target_len=mix(length(bilateral.xyz-socket.xyz),length(torso.xyz-root.xyz),anchor);
        let lost=clamp(target_len/max(.001,length(radial))-1.,0.,.44);
        let support=4.*anchor*(1.-anchor)*(.90-.57*inner);
        anchored+=vec4<f32>(radial*(lost*support),0.);
        // On a bent hip the front of a fitted leg can fold inward directly
        // under the strap. Recover the missing arc at the anatomical crease,
        // measured from relative rotations so translation cannot puff it up.
        if waist.w==1. && twist.z==1. {
            let swing=(leg_pose.xyz-socket.xyz)-(torso.xyz-root.xyz);
            let flex=smoothstep(.035,.128,length(swing));
            let front=smoothstep(.018,.093,fit.z);
            let crease=smoothstep(.764,.882,fit.y)*(1.-smoothstep(.882,.976,fit.y));
            let panel=smoothstep(.028,.072,waist.z-fit.y);
            let lift=.016*flex*front*crease*panel;
            anchored+=vec4<f32>(radial*(lift/max(.080,length(radial))),0.);
        }
    }
    // Transfer sliding rows across the knee at their destination height.
    // Retain authored skin at a fixed cuff and for cuts with no shin joint.
    let shift=select(0.,slide*smoothstep(.255,.371,fit.y),lower>0.);
    let influence=select(max(smoothstep(.56,.737,bind.y),shift),1.,waist.w==2. || twist.z==2.);
    // Preserve authored weights through the first few slider increments.
    let travel=select(1.,smoothstep(0.,.048,-waist.x),waist.w==1.);
    return mix(original,anchored,influence*travel);
}

// Rotate the separated portion of the actual equipped mesh as a single
// piece. Reproject both colour and depth from the same bind-space cut.
fn debris_rotation(base:u32)->mat3x3<f32> {
    let axis=normalize(stamp.injuries[base+1u].xyz);
    let side=normalize(cross(axis,vec3<f32>(0.,0.,1.)));
    let frame=mat3x3<f32>(axis,side,cross(axis,side));
    let plane=stamp.injuries[base+3u];
    let along=vec3<f32>(cos(plane.w),0.,sin(plane.w));
    let forward=normalize(along-plane.xyz*dot(plane.xyz,along));
    return mat3x3<f32>(forward,plane.xyz,cross(forward,plane.xyz))*transpose(frame);
}
// Skin the loose pelvis about its own hip sockets, independently of
// the ragdoll that still owns the torso. Reuse this for the shadow caster.
fn loose_leg_basis(down:vec3<f32>,lateral:vec3<f32>)->mat3x3<f32> {
    let y=normalize(-down+vec3<f32>(0.,.000001,0.));
    let z=normalize(cross(lateral,y)+vec3<f32>(0.,0.,.000001));
    return mat3x3<f32>(cross(y,z),y,z);
}
fn loose_pelvis(p:vec3<f32>,root:vec3<f32>,pivot:vec3<f32>)->vec3<f32> {
    let left=stamp.injuries[148].xyz;
    let right=stamp.injuries[151].xyz;
    let lateral=normalize(left-right);
    let pelvis=loose_leg_basis(.5*(left+right)-root,lateral);
    let centre=root+pelvis*(p-pivot);
    let start=select(151u,148u,p.x>0.);
    let hip=stamp.injuries[start].xyz;
    let knee=stamp.injuries[start+1u].xyz;
    let ankle=stamp.injuries[start+2u].xyz;
    let x=select(-.096,.096,p.x>0.);
    let a=loose_leg_basis(knee-hip,lateral);
    let b=loose_leg_basis(ankle-knee,lateral);
    let thigh=hip+a*(p-vec3<f32>(x,.905,.012));
    let calf=knee+b*(p-vec3<f32>(x,.498,.012));
    let foot=ankle+b*(p-vec3<f32>(x,.089,.012));
    let lower=mix(foot,calf,smoothstep(.09,.25,p.y));
    let leg=mix(lower,thigh,smoothstep(.435,.565,p.y));
    // Keep the saddle continuous across the centre seam.
    let influence=(1.-smoothstep(.695,.925,p.y))*max(smoothstep(.002,.065,abs(p.x)),1.-smoothstep(.605,.765,p.y));
    return mix(centre,leg,influence);
}
fn debris_world(p:vec3<f32>,base:u32)->vec4<f32> {
    if stamp.injuries[base+2u].w==14. && stamp.injuries[148].w>0. {
        return vec4<f32>(loose_pelvis(p,stamp.injuries[base+2u].xyz,stamp.injuries[base].xyz),1.);
    }
    return vec4<f32>(stamp.injuries[base+2u].xyz+debris_rotation(base)*(p-stamp.injuries[base].xyz),1.);
}
fn cut_distance(bind:vec3<f32>,base:u32)->f32 {
    let plane=stamp.injuries[base+1u];
    let side=bind.x*plane.w;
    let local=bind-stamp.injuries[base].xyz;
    var d=dot(local,normalize(plane.xyz));
    let region=stamp.injuries[base+2u].w;
    if region==1. {return d;}
    let style=stamp.injuries[base+4u].x;
    if style>=5. && abs(d)<.13 {
        // A local scallop interrupts the seam. Use the same signed distance
        // on both halves so both end caps track it through the entire bail.
        let pocket=vec3<f32>(cos(style*2.8),0.,sin(style*2.8))*.062;
        let bite=(local-pocket)/vec3<f32>(.079,.084,.081);
        d+=.066*(1.-smoothstep(.04,1.18,dot(bite,bite)));
    }
    if region==14. {
        if plane.w==3. {return min(d,.24-abs(bind.x));}
        return d;
    }
    if region<=9. {
        // The loose hem can be wider than the shoulder. Keep the section
        // on the arm side of the axilla all the way down to the cuff.
        let seam=.198+.21*(1.-smoothstep(.97,1.30,bind.y));
        return min(d,min(side-seam,bind.y-.82));
    }
    return min(d,side);
}
struct DeckPiece { world:vec4<f32>, fracture:f32 }
// The two shoe meshes may share one draw. Move the worn vertices once
// per side and let the underlying sock continue with the articulated foot.
fn shoe_row(bind:vec3<f32>)->u32 { return select(48u,46u,bind.x>0.); }
fn shoe_basis(plane:vec4<f32>)->mat3x3<f32> {
    let heading=vec3<f32>(cos(plane.w),0.,sin(plane.w));
    let across=normalize(cross(plane.xyz,heading));
    return mat3x3<f32>(across,plane.xyz,cross(across,plane.xyz));
}
fn sock_uv(uv:vec2<f32>)->vec2<f32> {
    return select(uv,uv-vec2<f32>(8.,0.),stamp.custom[20].w==11. && uv.x>6.);
}
fn deck_piece(original:vec4<f32>,bind:vec3<f32>,uv:vec2<f32>,piece:u32,weights:vec4<u32>,indices:vec4<u32>)->DeckPiece {
    let kind=stamp.custom[20].w;
    if kind>=13. && kind<=16. {
        let gear=stamp.injuries[46];
        let dropped=gear.w==select(27.,28.,kind==16.);
        if (kind==13. && dropped) || (kind==14. && !dropped) || (kind>=15. && dropped && piece>0u) {
            return DeckPiece(vec4<f32>(0.,0.,0.,1.),-1.);
        }
        if kind>=15. && dropped {
            let offset=bind-stamp.custom[20].xyz;
            return DeckPiece(vec4<f32>(gear.xyz+shoe_basis(stamp.injuries[47])*offset,1.),1.);
        }
    }
    if kind==11. || kind==12. {
        let row=shoe_row(bind);
        let shoe=stamp.injuries[row];
        let released=shoe.w==26.;
        let lining=kind==11. && uv.x>14.;
        if ((kind==11. && uv.x>6. || kind==12. && uv.x < -14.) && !released) || ((kind==12. || lining) && released && piece>0u) {
            return DeckPiece(vec4<f32>(0.,0.,0.,1.),-1.);
        }
        if (kind==12. || lining) && released {
            let basis=shoe_basis(stamp.injuries[row+1u]);
            let pivot=vec3<f32>(sign(bind.x)*.102,.056,-.045);
            return DeckPiece(vec4<f32>(shoe.xyz+basis*(bind-pivot),1.),1.);
        }
    }
    var world=original;
    var fracture=1.;
    if stamp.injuries[0].z>0. {
        var base=26u;
        if stamp.injuries[base+1u].w==2. {
            if piece==0u {return DeckPiece(vec4<f32>(0.,0.,0.,1.),-1.);}
            if stamp.injuries[147].z==1. {
                let row=select(135u,141u,bind.x>0.);
                let mode=stamp.injuries[row].w;
                if mode>=2. {
                    let centre=eye_centre(bind.x>0.);
                    let home=debris_world(centre,base).xyz;
                    return DeckPiece(vec4<f32>(loose_eye(home,row)+debris_rotation(base)*(bind-centre),1.),1.);
                }
                if mode==1. {return DeckPiece(debris_world(bind+vec3<f32>(0.,0.,.005),base),1.);}
            }
            return DeckPiece(debris_world(bind,base),1.);
        }
        var d=cut_distance(bind,base);
        if piece>0u {
            base+=5u*(piece-1u);
            if stamp.injuries[base+4u].w == -99. {return DeckPiece(vec4<f32>(0.,0.,0.,1.),-1.);}
            d=cut_distance(bind,base);
            // A leg already separated from the pelvis must not appear
            // again on the loose lower half. Close each opening locally.
            if stamp.injuries[base+2u].w==14. {
                for(var j=0u;j<piece-1u;j++){
                    let leg=26u+5u*j;
                    if stamp.injuries[leg+2u].w>=16. && cut_distance(bind,leg)>0. {
                        return DeckPiece(debris_world(stamp.injuries[leg].xyz,base),-.002);
                    }
                }
            }
        } else {
            for(var j=1u;j<u32(stamp.injuries[0].z);j++){
                let next=26u+5u*j;
                let distance=cut_distance(bind,next);
                if stamp.injuries[next+2u].w==14. && distance>0. {
                    d=distance;base=next;break;
                }
                if distance>d {d=distance;base=next;}
            }
        }
        let plane=stamp.injuries[base+1u];
        let section=stamp.injuries[base];
        let axis=normalize(plane.xyz);
        let signed=select(-d,d,piece>0u);
        // Close crossing triangles to an inset centre in the same draw.
        // The interpolated centre weight shades only the new end triangles.
        let offset=select(-.002,.002,piece>0u);
        let style=stamp.injuries[base+4u].x;
        let region=stamp.injuries[base+2u].w;
        let splinter=style>=5. && region>1. && region!=14.;
        let chipped=select(piece==0u,piece>0u,style==6.);
        let extension=select(.0,.024+.003*style,splinter && chipped);
        let end=section.xyz+axis*(offset-sign(offset)*extension);
        if signed<=0. {
            if piece>0u {return DeckPiece(debris_world(end,base),-.002);}
            var centre=skin_world((end-vec3<f32>(0.,.8,0.))*.5,weights,indices);
            if section.w>0. {
                centre=skin_world((end-vec3<f32>(0.,.8,0.))*.5,
                    vec4<u32>(255u,0u,0u,0u),vec4<u32>(u32(section.w)-1u));
            }
            return DeckPiece(centre,-.002);
        }
        if piece>0u {return DeckPiece(debris_world(bind,base),1.);}
        return DeckPiece(original,1.);
    }
    let snap=stamp.custom[20];
    if snap.w==6. {
        let side=select(-1.,1.,piece==1u);
        let axle=side*.24;
        let pivot=stamp.custom[17u+piece];
        let pitch=stamp.custom[19][piece];
        let roll=stamp.custom[19][2u+piece];
        let v=deck_shape(bind)-vec3<f32>(0.,.032,axle);
        let u=vec3<f32>(v.x*cos(roll)-v.y*sin(roll),v.x*sin(roll)+v.y*cos(roll),v.z);
        let p=vec3<f32>(u.x,u.y*cos(pitch)-u.z*sin(pitch),u.z*cos(pitch)+u.y*sin(pitch));
        let a=pivot.w;
        world=vec4<f32>(pivot.xyz+vec3<f32>(p.x*cos(a)+p.z*sin(a),p.y,p.z*cos(a)-p.x*sin(a)),1.);
        fracture=side*(bind.z-snap.x);
    }
    return DeckPiece(world,fracture);
}
fn split_discard(distance_to_split:f32,x:f32)->bool {
    if stamp.injuries[0].z>0. { return distance_to_split < -.0019; }
    let fibres=.003*sin(611.*x)+.005*sin(139.*x);
    return distance_to_split < fibres;
}

fn concealed_layer(p:vec3<f32>)->bool {
    let waist=stamp.custom[20];
    if waist.w==23. || (waist.w==11. && waist.z==1.) {
        // The No Pants cut meets the boxer shell at .737 m. Reveal from
        // the waist down as the garment falls, retaining cuff overlap.
        let hem=select(waist.y,waist.x,p.x>0.);
        // Start the mask just inside the boxer join, below even the
        // lowest fitted waist (.856). The shin and hip poses diverge
        // during the bend, so uncover extra skin through mid-travel.
        let depth=drop_amount();
        let edge=mix(.775,.195,depth)-.14*depth*(1.-depth);
        return p.y>.737 || (p.y>hem && p.y<edge);
    }
    // Preserve the tattooed skin inside the placket and collar. The
    // backing uses the full torso mesh, including the covered shoulders.
    if stamp.custom[21].z==22. && (waist.w==7. || waist.w==0.) && abs(p.x)<.249 && p.y<1.49 {
        let widths=stamp.custom[13];
        let h=clamp((p.y-.942)/.148,0.,3.);
        let row=min(2u,u32(h));
        let opening=mix(widths[row],widths[row+1u],h-f32(row));
        let neck=smoothstep(1.302,1.453,p.y);
        let half_width=mix(clamp(opening+.025,.066,.12),.115,neck);
        if abs(p.x)>half_width || p.z<mix(.003,-.126,neck) {return true;}
    }
    if (waist.w==7. || waist.w==8.) && abs(p.x)>.225 {
        // Truncate the hidden skin inside the sleeve, independently per
        // arm. Keep a full overlap under the hem at every supported roll.
        let roll=select(stamp.custom[21].y,stamp.custom[21].x,p.x>0.);
        if roll>0. && arm_distance(p)<.109-.106*roll {return true;}
    }
    return (waist.w==9. && (waist.z>0. || (waist.x>0. && waist.y>=1.))) ||
           (waist.w==8. && abs(p.x)<.264) ||
           (waist.w==2. && p.y < mix(waist.z,.22,drop_amount())-.055) ||

           (waist.w==4. && p.y>.737) ||
           (waist.w==7. && waist.z>0. && p.y<waist.z-.001 && abs(p.x)<.20);
}
