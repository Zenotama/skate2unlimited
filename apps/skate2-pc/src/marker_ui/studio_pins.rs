//! Studio challenge-map symbols. Build a small white alpha atlas once.
//! Palette changes only tint the quads. The gameplay compass never uses it.
use super::{Assets, Batch, IDENTITY, quad};
use skate2_core::hud_theme::{self, Setting};
use skate2_formats::material::*;

const KEY: &str = "studio_map_symbols.texture";
const CELL: usize = 64;
const COLS: usize = 8;
const ROWS: usize = 4;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Mark {
    Disc,
    Spot,
    Check,
    Double,
    Flag,
    Camera,
    Play,
    Home,
    Park,
    Landmark,
    Plaza,
    Trophy,
    Skull,
    Star,
    Clock,
    Pool,
    Book,
    Pin,
    Arrow,
    Ramp,
    Bolt,
    Sale,
    Stop,
    Group,
    Medal,
    Finish,
    Film,
    Target,
    Next,
    Keycap, Diamond, Ring,
}
fn symbol(name: &str) -> Mark {
    use Mark::*;
    let name = name.to_ascii_lowercase();
    let key = name
        .trim_end_matches(".texture")
        .trim_start_matches("mini_");
    match key {
        "hom" => Skull,
        "spotfound" | "cas" => Spot,
        "caskilled" | "spotkilled" | "killed" => Double,
        "casowned" | "spotowned" | "capped" => Check,
        "spotphoto" | "smag" | "thrasher" => Camera,
        "friendfilm" | "spotfilm" => Film,
        "deathrace" | "spotracegate" | "gate" => Flag,
        "gate_final" => Finish,
        "follow" | "gate_next" | "chaser" => Next,
        "timedrun" | "fa_survival" => Clock,
        "1up" | "besttrick" | "gvr" | "skate" => Trophy,
        "bronze" | "silver" | "gold" => Medal,
        "property" => Home,
        "forsale" => Sale,
        "tutorial" => Book,
        "landmark" => Landmark,
        "plaza" => Plaza,
        "skatepark" => Park,
        "megaramp" | "vert" => Ramp,
        "pool" | "pool_empty" | "pool_full" => Pool,
        "rob" | "danny" | "pro" | "prochallenge" => Star,
        "jam" | "fa_simultaneous" | "fa_tag" | "skater" => Group,
        "demo" => Play,
        "security" | "noskatezone" | "bigblack" => Stop,
        "street" | "fa_gap" | "fa_list" | "fa_accumulation" => Bolt,
        "teleport" => Pin,
        _ => Target,
    }
}

// Local units run from -12 to +12. Round joins keep these legible at low scale.
fn mask(mark: Mark, x: f32, y: f32) -> bool {
    use Mark::*;
    let r = x.hypot(y);
    let u = x.abs();
    let v = y.abs();
    let line = |a: f32, b: f32, c: f32, d: f32| {
        let (dx, dy) = (c - a, d - b);
        let t = (((x - a) * dx + (y - b) * dy) / (dx * dx + dy * dy).max(0.01)).clamp(0., 1.);
        (x - a - t * dx).hypot(y - b - t * dy) < 1.22
    };
    let path = |p: &[(f32, f32)]| p.windows(2).any(|w| line(w[0].0, w[0].1, w[1].0, w[1].1));
    match mark {
        Disc => r <= 11.,
        Keycap => (u-7.).max(0.).hypot((v-7.).max(0.))<=4.,
        Diamond => u+v<=11.,
        Ring => (9.8..=11.).contains(&r),
        Spot => path(&[
            (1., -7.),
            (-5., 1.),
            (0., 1.),
            (-1., 7.),
            (5., -1.),
            (0., -1.),
            (1., -7.),
        ]),
        Check => path(&[(-6., 0.), (-2., 4.), (6., -5.)]),
        Double => {
            path(&[(-7., -1.), (-4., 3.), (1., -4.)]) || path(&[(-1., 2.), (1., 4.), (7., -4.)])
        }
        Flag => line(-4., -6., -4., 6.) || (x >= -4. && x < 6. && y >= -6. && y < 1. - x * 0.24),
        Finish => {
            u < 6.5 && v < 6.5 && (((x + 6.5) / 4.34) as u8 + ((y + 6.5) / 4.34) as u8) % 2 == 0
        }
        Camera => {
            (u < 7. && v < 4.8 && !(1.8..3.9).contains(&r)) || (u < 3. && y >= -6.5 && y < 0.)
        }
        Play => x >= -4. && v < 0.62 * (7. - x),
        Film => (x >= -7. && x < 1. && v < 4.5) || (x > 2. && x < 7. && v < x * 0.65),
        Home => {
            path(&[(-7., 0.), (0., -6.), (7., 0.)])
                || (u < 5.5 && y >= 0. && y < 6. && (u > 1.6 || y < 2.))
        }
        Park => path(&[
            (-7., -5.),
            (-6., 1.),
            (-3., 4.),
            (3., 4.),
            (6., 1.),
            (7., -5.),
        ]),
        Landmark => {
            (u < 1.5 && v < 7.)
                || (y > -4. && y < 0. && u < 6. - y * 0.25)
                || (y > 4. && y < 6.5 && u < 5.)
        }
        Plaza => u < 6.5 && v < 6.5 && u > 1. && v > 1.,
        Ramp => {
            path(&[(-7., 5.), (-2., 5.), (2., 3.), (5., -1.), (6., -6.)]) || line(6., -6., 6., 5.)
        }
        Trophy => {
            (u < 6. && y >= -6. && y < 3. - u * u * 0.19)
                || line(0., 2., 0., 5.)
                || line(-4., 6., 4., 6.)
        }
        Skull => {
            ((x.hypot(y + 1.4) < 6.6 && (u - 2.7).hypot(y + 1.2) > 1.85)
                || (u < 4. && y > 2. && y < 6.5))
                && !(y > 4.5 && u < 1.)
        }
        Star => r < 5.5 + 2.4 * (5. * x.atan2(-y)).cos(),
        Clock => (5.6..7.8).contains(&r) || path(&[(0., -4.), (0., 0.), (3., 2.)]),
        Pool => u < 7. && ((y - (x * 0.7).sin() * 1.4).abs() - 2.8).abs() < 1.32,
        Book => u < 6.8 && u > 1. && (y + u * 0.22).abs() < 5.4,
        Pin => (2.3..5.9).contains(&x.hypot(y + 2.)) || (y >= 1. && u < (8. - y) * 0.68),
        Arrow => y > -10. && u < (y + 10.) * 0.45 && y < 4. + u * 0.53,
        Bolt => line(-6., 5., 1., -5.) || line(0., 5., 7., -5.),
        Sale => u + v < 8.8 && (x - 3.).hypot(y) > 1.6,
        Stop => (5.5..7.7).contains(&r) || line(-4., 4., 4., -4.),
        Group => (u - 3.6).hypot(y + 3.) < 2.65 || ((u - 3.6).hypot(y - 5.) < 3.2 && y < 6.),
        Medal => (2.4..5.).contains(&x.hypot(y + 2.)) || (y >= 2. && y < 6. && u < 4. && u > 1.),
        Target => (5.3..7.5).contains(&r) || r < 2.6,
        Next => path(&[(-3., -6.), (3., 0.), (-3., 6.)]),
    }
}

pub(super) fn register(assets: &mut Assets) {
    use Mark::*;
    let mut linear_levels = Vec::new();
    for level in 0..4 {
        let cell = CELL >> level;
        let width = (COLS * cell) as u32;
        let height = (ROWS * cell) as u32;
        let mut data = vec![255; width as usize * height as usize * 4];
        for mark in [
            Disc, Spot, Check, Double, Flag, Camera, Play, Home, Park, Landmark, Plaza, Trophy,
            Skull, Star, Clock, Pool, Book, Pin, Arrow, Ramp, Bolt, Sale, Stop, Group, Medal,
            Finish, Film, Target, Next, Keycap, Diamond, Ring,
        ] {
            let id = mark as usize;
            let start = (id / COLS * width as usize + id % COLS) * cell;
            for y in 0..cell {
                for x in 0..cell {
                    let coord = |p: usize, d: f32| (p as f32 + d) * 24. / cell as f32 - 12.;
                    let mut coverage = 0;
                    for dy in [0.25, 0.75] {
                        for dx in [0.25, 0.75] {
                            coverage += u16::from(mask(mark, coord(x, dx), coord(y, dy)));
                        }
                    }
                    data[(start + y * width as usize + x) * 4 + 3] = (coverage * 255 / 4) as u8;
                }
            }
        }
        linear_levels.push(LinearTextureLevel {
            level,
            face: 0,
            width,
            height,
            width_in_blocks: width,
            height_in_blocks: height,
            bytes_per_block: 4,
            row_pitch: width * 4,
            data,
        });
    }
    assets.textures.insert(
        KEY.into(),
        skate2_core::texture::NativeTexture {
            dictionary_index: 0,
            guid: 0,
            name: KEY.into(),
            texture_type: TextureType::TwoDimensional,
            endian: TextureEndian::None,
            width: linear_levels[0].width,
            height: linear_levels[0].height,
            depth: 1,
            mip_levels: linear_levels.len() as u32,
            pixel_format: PIXEL_FORMAT_A8R8G8B8,
            packed_mips: false,
            mip_data_offset: 0,
            encoded_data: Vec::new(),
            linear_levels,
        },
    );
}

pub(super) fn button(key:bool)->(&'static str,[f32;4]){
    cell(if key { Mark::Keycap } else { Mark::Disc })
}

pub(super) fn direction(down: bool) -> (&'static str, [f32; 4]) {
    let (key, mut uv) = cell(Mark::Arrow);
    if down { uv.swap(1, 3); }
    (key, uv)
}

fn cell(mark: Mark) -> (&'static str, [f32; 4]) {
    let id = mark as usize;
    let u=(id%COLS)as f32/COLS as f32;
    let v=(id/COLS)as f32/ROWS as f32;
    (KEY,[u,v,u+1./COLS as f32,v+1./ROWS as f32])
}
pub(super) fn enabled() -> bool {
    let theme = hud_theme::current();
    theme.menus() && theme.index(Setting::MapIcons) != 1
}

pub(super) fn draw(
    assets: &Assets,
    out: &mut Vec<Batch>,
    size: (u32, u32),
    name: &str,
    point: [f32; 2],
    selected: bool,
    heading: Option<f32>,
    scale: f32,
    opacity: f32,
) {
    let accent = super::studio::menus::accent();
    let style = hud_theme::current().index(Setting::MapIcons);
    if heading.is_none() && matches!(style, 5 | 6) {
        let icon = match (style, symbol(name)) {
            (5, Mark::Check | Mark::Double) => "mini_icon_spotowned",
            (5, Mark::Spot) => "mini_icon_spot",
            (5, Mark::Film | Mark::Camera) => "mini_icon_chal_photo_smag",
            (5, Mark::Star) => "mini_icon_chal_pro_smag",
            (5, Mark::Trophy) => "mini_icon_chal_skate_nopath",
            (5, Mark::Skull | Mark::Flag | Mark::Finish) => "mini_icon_chal_deathrace_smag",
            (5, Mark::Group) => "mini_icon_chal_jam_nopath",
            (5, Mark::Stop) => "mini_icon_security",
            (5, Mark::Play) => "mini_icon_chal_demo_smag",
            (5, _) => "mini_icon_waypoint",
            (_, Mark::Double) => "mini_spotkilled",
            (_, Mark::Check) => "mini_spotowned",
            (_, Mark::Spot) => "mini_spotfound",
            (_, Mark::Camera) => "mini_photographer",
            (_, Mark::Film) => "mini_spotfilm",
            (_, Mark::Star) => "mini_pro",
            (_, Mark::Flag | Mark::Finish) => "mini_deathrace",
            (_, Mark::Trophy) => "mini_skate",
            (_, Mark::Skull) => "mini_hom",
            (_, Mark::Ramp) => "mini_vert",
            (_, Mark::Book) => "mini_tutorial",
            (_, Mark::Play) => "mini_demo",
            (_, Mark::Bolt) => "mini_street",
            _ => "mini_landmark",
        };
        let key = format!("s{}-map-{icon}", if style == 5 {1} else {3});
        if assets.textures.contains_key(&key) {
            let [x,y] = point;
            let r = scale * if selected {24.} else {17.};
            let mut vertices = Vec::new();
            vertices.extend(quad(IDENTITY, [x-r,y-r,x+r,y+r], [0.,0.,1.,1.], [1.,1.,1.,opacity],size,true));
            out.push(Batch {texture:Some(key),wrapped:false,vertices});
            return;
        }
    }
    let dark = [0.03, 0.05, 0.07, 1.];
    let light = [0.96, 0.98, 1., 1.];
    if out
        .last()
        .is_none_or(|batch| batch.texture.as_deref() != Some(KEY))
    {
        out.push(Batch {
            texture: Some(KEY.into()),
            wrapped: false,
            vertices: Vec::new(),
        });
    }
    let vertices = &mut out.last_mut().expect("map symbol batch").vertices;
    let mut paint = |mark: Mark, w: f32, tint: [f32; 4]| {
        let id = mark as usize;
        let (u, v) = (
            (id % COLS) as f32 / COLS as f32,
            (id / COLS) as f32 / ROWS as f32,
        );
        let uv = [u, v, u + 1. / COLS as f32, v + 1. / ROWS as f32];
        let [x, y] = point;
        let r = w * 0.5 * scale;
        let mut tint = tint;
        tint[3] *= opacity;
        let transform = if let Some(theta) = heading {
            // The skater's angle is measured from +Z. The arrow points up in the atlas.
            let (sin, cos) = theta.sin_cos();
            super::Matrix {
                a: -cos,
                b: sin,
                c: -sin,
                d: -cos,
                tx: x,
                ty: y,
            }
        } else {
            super::Matrix {
                tx: x,
                ty: y,
                ..IDENTITY
            }
        };
        vertices.extend(quad(transform, [-r, -r, r, r], uv, tint, size, true));
    };
    if heading.is_some() {
        paint(Mark::Arrow, 40., dark);
        paint(Mark::Arrow, 30., light);
        paint(Mark::Arrow, 23., accent);
    } else if hud_theme::current().index(Setting::MapIcons)==2 {
        paint(Mark::Diamond,if selected{48.}else{37.},if selected{accent}else{[1.,0.64,0.14,1.]});
        paint(Mark::Diamond,if selected{41.}else{32.},dark);
        paint(symbol(name),if selected{28.}else{22.},light);
    } else if hud_theme::current().index(Setting::MapIcons)==3 {
        let color=match symbol(name) {Mark::Film|Mark::Camera=>[0.95,0.39,0.18,1.],Mark::Spot|Mark::Check|Mark::Double=>[0.29,0.84,0.51,1.],_=>[0.25,0.65,1.,1.]};
        paint(Mark::Keycap,if selected{40.}else{30.},if selected{accent}else{light});
        paint(Mark::Keycap,if selected{35.}else{26.},color);
        paint(symbol(name),if selected{31.}else{23.},dark);
    } else if hud_theme::current().index(Setting::MapIcons)==4 {
        paint(Mark::Disc,32.,[0.,0.,0.,0.55]);
        paint(Mark::Ring,32.,if selected{accent}else{light});
        paint(symbol(name),24.,if selected{accent}else{light});
    } else if selected {
        paint(Mark::Disc, 42., dark);
        paint(Mark::Disc, 37., accent);
        paint(symbol(name), 34., dark);
    } else {
        paint(Mark::Disc, 29., [0.88, 0.91, 0.94, 0.9]);
        paint(Mark::Disc, 26., dark);
        paint(symbol(name), 24., light);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_symbols_preserve_status_and_activity() {
        assert_eq!(symbol("mini_spotfound.Texture"), Mark::Spot);
        assert_eq!(symbol("MINI_SPOTOWNED.texture"), Mark::Check);
        assert_eq!(symbol("mini_spotkilled.Texture"), Mark::Double);
        assert_ne!(
            symbol("mini_spotfilm.Texture"),
            symbol("mini_spotphoto.Texture")
        );
        assert_ne!(
            symbol("mini_skatepark.Texture"),
            symbol("mini_landmark.Texture")
        );
        assert_eq!(symbol("new_pack.Texture"), Mark::Target);
    }
}
