
//
// Hall of Meat. Region, offset damage level and optional skinning joint
// share one exact integer. All placement is pre-skinning so marks stick
// to the same part of the body through falls and replay seeks.
fn wound_region(row:vec4<f32>)->u32 {return (u32(row.w)>>3u)&31u;}
fn wound_level(row:vec4<f32>)->u32 {return u32(row.w)&7u;}
fn arm_region(i:u32)->bool {return i>=2u && i<=9u;}
fn leg_region(i:u32)->bool {return i>=14u && i<=21u;}
fn upper_leg(i:u32)->bool {return i==17u || i==21u;}
fn lower_leg(i:u32)->bool {return i==16u || i==20u;}
fn wound_out(i:u32,p:vec3<f32>)->vec3<f32> {
    // Direct a fracture out of the convex side of the bend. A forward
    // projection buries an arm fragment under the wrist in a prone fall.
    if arm_region(i) {return normalize(vec3<f32>(sign(p.x)*.72,.14,-.71));}
    if leg_region(i) {return normalize(vec3<f32>(sign(p.x)*.94,.05,.34));}
    return vec3<f32>(0.,0.,select(-1.,1.,i==23u || i==24u));
}
