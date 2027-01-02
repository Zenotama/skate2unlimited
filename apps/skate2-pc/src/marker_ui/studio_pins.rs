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
// Resolve the original basename before collapsing it into a Studio glyph.
fn icon_stem(name: &str) -> String {
    let mut base = name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(name)
        .to_ascii_lowercase();
    if base.ends_with(".texture") {
        base.truncate(base.len() - ".texture".len());
    }
    base
}

// Skate 1's pro is the one map_icon entry in the minimap dictionary.
fn skate1_icon(name: &str) -> String {
    let stem = icon_stem(name);
    let icon = match stem.strip_prefix("mini_").unwrap_or(&stem) {
        "pro" | "danny" | "rob" | "prochallenge" | "map_icon_chal_pro" => "map_icon_chal_pro",
        "skater" => "mini_icon_skater",
        "trainstation" => "mini_icon_trainstation",
        "spotfound" | "cas" => "mini_icon_spot",
        "spotowned" | "casowned" | "spotkilled" | "caskilled" | "killed" | "capped" => {
            "mini_icon_spotowned"
        }
        "thrasher" | "thrash" => "mini_icon_chal_photo_thrash",
        "smag" | "spotphoto" | "friendfilm" | "spotfilm" => "mini_icon_chal_photo_smag",
        "besttrick" => "mini_icon_chal_besttrick_nopath",
        "skate" | "1up" | "gvr" => "mini_icon_chal_skate_nopath",
        "spotracegate" | "gate" | "gate_next" | "gate_final" => "mini_icon_racegate",
        "deathrace" | "hom" => "mini_icon_chal_deathrace_smag",
        "follow" => "mini_icon_follow",
        "chaser" => "mini_icon_chaserarrow",
        "jam" | "fa_simultaneous" | "fa_tag" => "mini_icon_chal_jam_nopath",
        "security" | "noskatezone" | "bigblack" => "mini_icon_security",
        "demo" => "mini_icon_chal_demo_smag",
        "tutorial" => "mini_icon_chal_tutorial_smag",
        "megaramp" => "mini_icon_megapark",
        "marker" => "mini_icon_marker",
        // Preserve explicit disc variants, including magazine paths and numbered skaters.
        key if key.starts_with("icon_") => return format!("s1-map-mini_{key}"),
        _ => "mini_icon_waypoint",
    };
    format!("s1-map-{icon}")
}

pub(super) const SKATE3_ICONS: &[&str] = &[
    "1up",
    "activities",
    "deathrace",
    "demo",
    "domination",
    "follow",
    "gate",
    "gate_final",
    "gate_next",
    "hom",
    "landmark",
    "photographer",
    "pro",
    "prochallenge",
    "skate",
    "skater",
    "smag",
    "spotfilm",
    "spotfound",
    "spotkilled",
    "spotowned",
    "spotphoto",
    "spotracegate",
    "street",
    "teleport",
    "thrasher",
    "tutorial",
    "vert",
];

fn imported_icon(style: usize, name: &str) -> Option<String> {
    match style {
        5 => Some(skate1_icon(name)),
        6 => {
            // Preserve exact donor identities before the broader symbol
            // families (for example, race gates are not deathrace pins).
            let stem = icon_stem(name);
            let id = stem.strip_prefix("mini_").unwrap_or(&stem);
            if SKATE3_ICONS.contains(&id) {
                return Some(format!("s3-map-mini_{id}"));
            }
            let icon = match symbol(name) {
                Mark::Double => "mini_spotkilled",
                Mark::Check => "mini_spotowned",
                Mark::Spot => "mini_spotfound",
                Mark::Camera => "mini_photographer",
                Mark::Film => "mini_spotfilm",
                Mark::Star => "mini_pro",
                Mark::Flag | Mark::Finish => "mini_deathrace",
                Mark::Trophy => "mini_skate",
                Mark::Skull => "mini_hom",
                Mark::Ramp => "mini_vert",
                Mark::Book => "mini_tutorial",
                Mark::Play => "mini_demo",
                Mark::Bolt => "mini_street",
                _ => "mini_landmark",
            };
            Some(format!("s3-map-{icon}"))
        }
        _ => None,
    }
}

enum PinSize {
    Radius(f32),
    Radar(f32),
}

impl PinSize {
    fn bounds(self, width: u32, height: u32) -> [f32; 4] {
        let (x, y) = match self {
            Self::Radius(r) => (r, r),
            Self::Radar(scale) => (width as f32 * 0.5 * scale, height as f32 * 0.5 * scale),
        };
        [-x, -y, x, y]
    }
}

fn draw_imported(
    assets: &Assets,
    out: &mut Vec<Batch>,
    size: (u32, u32),
    key: String,
    matrix: super::Matrix,
    extent: PinSize,
    opacity: f32,
) -> bool {
    let Some(texture) = assets.textures.get(&key) else {
        return false;
    };
    let vertices = quad(
        matrix,
        extent.bounds(texture.width, texture.height),
        [0., 0., 1., 1.],
        [1., 1., 1., opacity],
        size,
        true,
    );
    out.push(Batch {
        texture: Some(key),
        wrapped: false,
        vertices,
    });
    true
}

pub(super) fn radar_bank(theme: hud_theme::Preferences) -> Option<usize> {
    match theme.index(Setting::MapIcons) {
        bank @ (5 | 6) if theme.menus() => Some(bank),
        _ => None,
    }
}

pub(super) fn imported_radar_pin(
    bank: usize,
    assets: &Assets,
    out: &mut Vec<Batch>,
    size: (u32, u32),
    pin: &skate2_core::ui::minimap::Icon,
    matrix: super::Matrix,
    opacity: f32,
) -> bool {
    let Some(key) = imported_icon(bank, &pin.texture) else {
        return false;
    };
    draw_imported(
        assets,
        out,
        size,
        key,
        matrix,
        PinSize::Radar(pin.scale),
        opacity,
    )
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
    if heading.is_none()
        && let Some(key) = imported_icon(style, name)
        && draw_imported(
            assets,
            out,
            size,
            key,
            super::Matrix {
                tx: point[0],
                ty: point[1],
                ..IDENTITY
            },
            PinSize::Radius(scale * if selected { 24. } else { 17. }),
            opacity,
        )
    {
        return;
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
    fn radar_uses_disc_dimensions_and_live_scale_while_map_keeps_its_selection_size() {
        assert_eq!(PinSize::Radar(1.).bounds(32, 32), [-16., -16., 16., 16.]);
        assert_eq!(PinSize::Radar(1.5).bounds(16, 16), [-12., -12., 12., 12.]);
        assert_eq!(PinSize::Radius(24.).bounds(16, 16), [-24., -24., 24., 24.]);
    }

    #[test]
    fn skate3_exact_names_win_over_generic_symbols() {
        for icon in SKATE3_ICONS {
            let path = format!(r"icons\MINI_{}.Texture", icon.to_ascii_uppercase());
            assert_eq!(imported_icon(6, &path), Some(format!("s3-map-mini_{icon}")));
        }
        assert_eq!(imported_icon(1, "mini_pro"), None);
        assert_eq!(
            imported_icon(5, "mini_pro"),
            Some("s1-map-map_icon_chal_pro".into())
        );
    }

    #[test]
    fn skate1_pins_keep_activity_and_disc_identity() {
        for (name, expected) in [
            ("mini_pro.Texture", "map_icon_chal_pro"),
            ("mini_skater.Texture", "mini_icon_skater"),
            ("mini_besttrick", "mini_icon_chal_besttrick_nopath"),
            ("mini_gate_final", "mini_icon_racegate"),
            ("mini_spotowned", "mini_icon_spotowned"),
            ("mini_teleport", "mini_icon_waypoint"),
            ("mini_icon_trainstation.Texture", "mini_icon_trainstation"),
            (
                r"minimap\minimap_icons\MINI_ICON_CHAL_PRO_THRASH.Texture",
                "mini_icon_chal_pro_thrash",
            ),
        ] {
            assert_eq!(skate1_icon(name), format!("s1-map-{expected}"));
        }
        assert_eq!(
            imported_icon(6, "mini_pro").as_deref(),
            Some("s3-map-mini_pro")
        );
        assert_eq!(
            imported_icon(6, "mini_besttrick").as_deref(),
            Some("s3-map-mini_skate")
        );
        for style in 0..=4 {
            assert!(imported_icon(style, "mini_pro").is_none());
        }
    }

    #[test]
    #[ignore = "requires SKATE1_GAME_ROOT pointing to the English disc"]
    fn skate1_icon_bank_on_disc() {
        let root = std::path::PathBuf::from(std::env::var_os("SKATE1_GAME_ROOT").unwrap());
        let bank =
            skate2_formats::mount::MountedBig::open(root.join("data/big/miscboot.big"), false)
                .unwrap();
        let raw = bank.read_path(r"data\maps\minimap.rx2").unwrap();
        let mut keys = std::collections::BTreeSet::new();
        for texture in super::super::assets::textures(&raw).unwrap() {
            let stem = texture
                .name
                .rsplit(['/', '\\'])
                .next()
                .unwrap()
                .split('.')
                .next()
                .unwrap();
            let key = format!("s1-map-{}", stem.to_ascii_lowercase());
            assert_eq!(skate1_icon(&texture.name), key);
            assert!(!texture.linear_levels.is_empty());
            let dimensions = (texture.width, texture.height);
            match stem {
                "mini_icon_trainstation" | "map_icon_chal_pro" | "mini_icon_north" => {
                    assert_eq!(dimensions, (32, 32));
                }
                "mini_icon_skater" | "mini_icon_arrow" => assert_eq!(dimensions, (16, 16)),
                _ => {}
            }
            keys.insert(key);
        }
        assert_eq!(keys.len(), 54);
        for pin in [
            "mini_pro",
            "mini_skater",
            "mini_icon_trainstation",
            "mini_spotfound",
            "mini_spotowned",
            "mini_smag",
            "mini_thrasher",
            "mini_besttrick",
            "mini_skate",
            "mini_gate",
            "mini_deathrace",
            "mini_follow",
            "mini_chaser",
            "mini_jam",
            "mini_security",
            "mini_demo",
            "mini_tutorial",
            "mini_megaramp",
            "mini_marker",
            "mini_teleport",
            "mini_icon_arrow",
            "mini_icon_north",
        ] {
            assert!(keys.contains(&skate1_icon(pin)), "{pin}");
        }
    }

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
