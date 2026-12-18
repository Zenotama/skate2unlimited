// Unlimited applies the material response once per resolved pixel. Keep
// alpha (the native material mask or bloom weight) out of this transform.
fn scene_tone(light: vec3<f32>, dynamic: bool) -> vec3<f32> {
    let c = max(light, vec3<f32>(0.));
    if dynamic {
        let peak = max(c.r, max(c.g, c.b));
        let excess = max(peak - 4., 0.);
        let knee = min(peak, 4.) + excess / (1. + .125 * excess);
        return c / (1. + .88 * knee + .25 * (peak - knee));
    }
    // postfx_functions.fxh:51
    let low = max(vec3<f32>(1.) - c, vec3<f32>(0.));
    return .5 * (max(c * .25 + vec3<f32>(.75), vec3<f32>(1.)) - low * low);
}

// Sky palettes and imported surfaces already specify a post-curve look.
// Lift these into the same space as the other material outputs. Bound the
// inverse near Dynamic's asymptote to keep extreme sun texels finite.
fn scene_from_palette(rgb: vec3<f32>, dynamic: bool) -> vec3<f32> {
    let y = max(rgb, vec3<f32>(0.));
    if dynamic {
        let peak = max(y.r, max(y.g, y.b));
        if peak <= 4. / 4.52 { return y / (1. - .88 * peak); }
        // Above the knee y = x(x+4) / (.25 x^2 + 9.56 x - 6.08).
        let v = min(peak, 3.5);
        let a = 1. - .25 * v;
        let b = 9.56 * v - 4.;
        let x = (b + sqrt(max(0., b*b - 24.32*a*v))) / (2.*a);
        return y * (x / peak);
    }
    let low = sqrt(max(vec3<f32>(0.), vec3<f32>(1.) - 2.*y));
    return select(2.*y / (vec3<f32>(1.) + low), 8.*y - vec3<f32>(3.), y > vec3<f32>(.5));
}
