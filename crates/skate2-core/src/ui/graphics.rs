//! GPU resources stay consistent across streamed materials until the next launch.
use std::{
    io,
    path::PathBuf,
    sync::{OnceLock, RwLock},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Sun,
    Street,
    Distance,
    Textures,
    Filtering,
    Mips,
    Composite,
    Capture,
    Hud,
    Materials,
    Dither,
    Occlusion,
    Contacts,
    ScreenReflections,
    LocalProbes,
    WetReflections,
    LinearSkies,
    BloomQuality,
    Sharpening,
    TemporalAa,
    Volumetrics,
    Shafts,
    Aerial,
    ViewDistance,
    FogDensity,
    MistDetail,
    LampMist,
    BakedDetail,
}
use Control::*;
pub const ALL: [Control; 28] = [
    Sun, Street, Distance, Textures, Filtering, Mips, Composite, Capture, Hud,
    Materials, Dither, Occlusion, Contacts, ScreenReflections, LocalProbes, WetReflections,
    LinearSkies, BloomQuality, Sharpening, TemporalAa, Volumetrics, Shafts, Aerial, ViewDistance,
    FogDensity, MistDetail, LampMist, BakedDetail,
];

// File order is stable across menu reorganizations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    World,
    Atmosphere,
    Shadows,
    Reflections,
    Surfaces,
    Image,
    Output,
}
impl Group {
    pub const ALL: [Self; 7] = [
        Self::World, Self::Atmosphere, Self::Shadows, Self::Reflections,
        Self::Surfaces, Self::Image, Self::Output,
    ];
    pub const fn title(self) -> &'static str {
        match self {
            Self::World => "World Detail",
            Self::Atmosphere => "Atmosphere",
            Self::Shadows => "Shadows & Occlusion",
            Self::Reflections => "Reflections",
            Self::Surfaces => "Textures & Materials",
            Self::Image => "Image Quality",
            Self::Output => "HDR & Capture",
        }
    }
    pub const fn controls(self) -> &'static [Control] {
        match self {
            Self::World => &[ViewDistance, BakedDetail],
            Self::Atmosphere => &[Volumetrics, FogDensity, MistDetail, LampMist, Aerial, Shafts],
            Self::Shadows => &[Distance, Sun, Street, Contacts, Occlusion],
            Self::Reflections => &[ScreenReflections, LocalProbes, WetReflections],
            Self::Surfaces => &[Filtering, Mips, Textures, Materials, LinearSkies],
            Self::Image => &[TemporalAa, Sharpening, BloomQuality, Dither],
            Self::Output => &[Composite, Hud, Capture],
        }
    }
    pub const fn live(self) -> bool {
        matches!(self, Self::World | Self::Atmosphere)
    }
}

impl Control {
    pub const fn title(self) -> &'static str {
        match self {
            Sun => "Sun Shadows",
            Street => "Lamp Shadows",
            Distance => "Shadow Distance",
            Textures => "Linear Textures",
            Filtering => "Anisotropy",
            Mips => "Color Mipmaps",
            Composite => "HDR Composite",
            Capture => "HDR Screenshots",
            Hud => "HDR HUD Blend",
            Materials => "Linear Materials",
            Dither => "Dithering",
            Occlusion => "Ambient Occlusion",
            Contacts => "Contact Shadows",
            ScreenReflections => "Screen Reflections",
            LocalProbes => "Local Probes",
            WetReflections => "Wet Reflections",
            LinearSkies => "Linear Skies",
            BloomQuality => "Bloom Quality",
            Sharpening => "Sharpening",
            TemporalAa => "Temporal AA",
            Volumetrics => "Volumetric Fog",
            Shafts => "Sun Shafts",
            Aerial => "Aerial Perspective",
            ViewDistance => "View Distance",
            FogDensity => "Fog Density",
            MistDetail => "Mist Detail",
            LampMist => "Lamp Mist (Dynamic)",
            BakedDetail => "Baked Detail (Dynamic)",
        }
    }
    fn choices(self) -> &'static [&'static str] {
        match self {
            Sun => &["512", "1024", "2048", "4096"],
            Street => &["512", "1024", "2048"],
            ViewDistance => &["Original", "Extended", "Far", "Ultra"],
            BakedDetail => &["Off", "Subtle", "Normal", "Strong"],
            Distance => &["Original", "1.5x", "2x", "3x"],
            Filtering => &["1x", "4x", "8x", "16x"],
            Mips => &["Original", "Generate Missing"],
            Composite => &["Standard", "FP16"],
            Capture => &["Off", "PFM"],
            Hud => &["Original", "Translucent"],
            Textures | Materials | Dither | LinearSkies => &["Off", "On"],
            Occlusion => &["Off", "GTAO Low", "GTAO Medium", "GTAO High"],
            BloomQuality => &["Original", "Enhanced", "High"],
            TemporalAa => &["Off", "Balanced", "High"],
            Volumetrics => &["Off", "Low", "Medium", "High", "Original"],
            FogDensity => &["Thin", "Normal", "Thick", "Heavy"],
            Contacts | WetReflections | Sharpening | Shafts | Aerial | MistDetail | LampMist => {
                &["Off", "Low", "Medium", "High"]
            }
            ScreenReflections => &["Off", "360p", "720p", "1080p"],
            LocalProbes => &["Off", "128", "256", "512"],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings([u8; ALL.len()]);
impl Default for Settings {
    fn default() -> Self {
        Self([1, 0, 1, 1, 3, 1, 1, 0, 0, 1, 1, 2, 2, 2, 2, 2, 1, 1, 0, 0, 2, 2, 1, 2, 1, 1, 2, 2])
    }
}
impl Settings {
    pub fn label(self, c: Control) -> &'static str {
        c.choices()[self.0[c as usize] as usize]
    }
    pub fn sun(self) -> u32 {
        512 << self.0[Sun as usize]
    }
    pub fn street(self) -> u32 {
        512 << self.0[Street as usize]
    }
    pub fn distance(self) -> f32 {
        [1., 1.5, 2., 3.][self.0[Distance as usize] as usize]
    }
    pub fn view_distance(self) -> f32 {
        [1., 1.5, 2., 3.][self.0[ViewDistance as usize] as usize]
    }
    pub fn baked_detail(self) -> f32 {
        [0., 0.45, 0.8, 1.][usize::from(self.0[BakedDetail as usize])]
    }
    pub fn linear(self) -> bool {
        self.0[Textures as usize] != 0
    }
    pub fn anisotropy(self) -> u16 {
        [1, 4, 8, 16][self.0[Filtering as usize] as usize]
    }
    pub fn mips(self) -> bool {
        self.0[Mips as usize] != 0
    }
    pub fn float_hud(self) -> bool {
        self.0[Composite as usize] != 0
    }
    pub fn capture(self) -> bool {
        self.0[Capture as usize] != 0
    }
    pub fn translucent_hud(self) -> bool {
        self.0[Hud as usize] != 0
    }
    pub fn materials(self) -> bool {
        self.0[Materials as usize] != 0
    }
    pub fn dither(self) -> bool {
        self.0[Dither as usize] != 0
    }
    pub fn occlusion(self) -> u8 {
        self.0[Occlusion as usize]
    }
    pub fn reflection_size(self) -> [u32; 2] {
        let quality = u32::from(self.0[ScreenReflections as usize]);
        [640 * quality, 360 * quality]
    }
    pub fn probe_size(self) -> u32 {
        [0, 128, 256, 512][usize::from(self.0[LocalProbes as usize])]
    }
    pub fn wet_reflections(self) -> u8 {
        self.0[WetReflections as usize]
    }
    pub fn linear_skies(self) -> bool {
        self.0[LinearSkies as usize] != 0
    }
    pub fn bloom_grid(self) -> u8 {
        [2, 4, 8][usize::from(self.0[BloomQuality as usize])]
    }
    pub fn sharpening(self) -> f32 {
        0.2 * f32::from(self.0[Sharpening as usize])
    }
    pub fn temporal_aa(self) -> u8 {
        self.0[TemporalAa as usize]
    }
    pub fn atmosphere(self) -> [u8; 3] {
        let fog = if self.original_fog() { 0 } else { self.0[Volumetrics as usize] };
        [fog, self.0[Shafts as usize], self.0[Aerial as usize]]
    }
    pub fn original_fog(self) -> bool {
        self.0[Volumetrics as usize] == 4
    }
    /// Scale only the new volume. Keep the original map fog and
    /// independently adjustable aerial perspective outside these controls.
    pub fn mist(self) -> [f32; 3] {
        if self.atmosphere()[0] == 0 {
            return [0.; 3];
        }
        [
            [0.23, 0.82, 1.65, 2.6][usize::from(self.0[FogDensity as usize])],
            [0., 0.3, 0.6, 0.9][usize::from(self.0[MistDetail as usize])],
            [0., 0.45, 1., 1.7][usize::from(self.0[LampMist as usize])],
        ]
    }
    pub fn contacts(self) -> u8 {
        self.0[Contacts as usize]
    }
    fn reset_page(&mut self, c: Control) {
        let defaults = Self::default();
        for group in Group::ALL {
            if group.controls().contains(&c) {
                for &item in group.controls() {
                    self.0[item as usize] = defaults.0[item as usize];
                }
            }
        }
    }
    fn step(&mut self, c: Control, right: bool) {
        let v = &mut self.0[c as usize];
        let n = c.choices().len() as u8;
        *v = (*v + if right { 1 } else { n - 1 }) % n;
    }
    fn decode(text: &str) -> Option<Self> {
        let mut fields = text.split_whitespace();
        let mut s = Self::default();
        for c in ALL {
            let Some(value) = fields.next() else {
                return matches!(c, Hud | Materials | ScreenReflections | LinearSkies | TemporalAa | ViewDistance | FogDensity | BakedDetail).then_some(s);
            };
            let i = value.parse::<u8>().ok()?;
            if usize::from(i) >= c.choices().len() {
                return None;
            }
            s.0[c as usize] = i;
        }
        fields.next().is_none().then_some(s)
    }
    fn encode(self) -> String {
        self.0.map(|n| n.to_string()).join(" ") + "\n"
    }
}

fn path() -> PathBuf {
    std::env::var_os("SKATE2_SAVE_ROOT")
        .map_or_else(|| PathBuf::from("saves"), PathBuf::from)
        .join("skate2-graphics.txt")
}
fn saved() -> &'static RwLock<Settings> {
    static SETTINGS: OnceLock<RwLock<Settings>> = OnceLock::new();
    SETTINGS.get_or_init(|| {
        RwLock::new(
            std::fs::read_to_string(path())
                .ok()
                .and_then(|s| Settings::decode(&s))
                .unwrap_or_default(),
        )
    })
}
pub fn current() -> Settings {
    *saved().read().unwrap()
}
// Keep resource formats pinned within a profile. Publish only the live pages as
// one snapshot after a successful save, without a lock in the render loop.
use std::sync::atomic::{AtomicU32, Ordering};
static LIVE: AtomicU32 = AtomicU32::new(0);
fn live_controls() -> impl Iterator<Item = Control> {
    Group::ALL.into_iter().filter(|g| g.live()).flat_map(|g| g.controls().iter().copied())
}
fn pack(settings: Settings) -> u32 {
    live_controls().enumerate().fold(1 << 31, |bits, (i, c)| {
        bits | (u32::from(settings.0[c as usize]) << (i * 3))
    })
}
fn apply_live(mut startup: Settings, bits: u32) -> Settings {
    if bits != 0 {
        for (i, c) in live_controls().enumerate() {
            startup.0[c as usize] = ((bits >> (i * 3)) & 7) as u8;
        }
    }
    startup
}
// Vanilla uses fixed presentation defaults and authored fog. Keep shared
// HDR output and the display menu (including MSAA) independent of presets.
fn vanilla() -> Settings {
    let mut s = Settings([0; ALL.len()]);
    s.0[Sun as usize] = 1;
    s.0[Composite as usize] = 1;
    s.0[Volumetrics as usize] = 4;
    s
}
/// Immutable resource choices for one renderer generation. The menu may
/// change on the simulation thread while a city upload is still in flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Vanilla,
    Remastered(Settings),
}

thread_local! {
    static BOUND: std::cell::Cell<Option<Profile>> = const { std::cell::Cell::new(None) };
}

impl Profile {
    pub fn selected() -> Self {
        if super::world_clock::current().dynamic() {
            Self::Remastered(current())
        } else {
            Self::Vanilla
        }
    }

    pub fn remastered(self) -> bool {
        matches!(self, Self::Remastered(_))
    }

    /// Called at renderer creation, at a mode boundary and before each
    /// background upload. Worker jobs inherit their creator's resources.
    pub fn bind(self) {
        BOUND.set(Some(self));
    }

    fn settings(self, live: u32) -> Settings {
        match self {
            Self::Vanilla => vanilla(),
            Self::Remastered(saved) => apply_live(saved, live),
        }
    }
}

pub fn active() -> Settings {
    BOUND.get().unwrap_or_else(Profile::selected).settings(LIVE.load(Ordering::Relaxed))
}

#[test]
fn switching_lighting_isolates_all_advanced_controls() {
    let max = Settings(ALL.map(|c| (c.choices().len() - 1) as u8));
    let live = pack(Settings::default());
    for saved in [max, Settings::default(), Settings([0; ALL.len()])] {
        let remastered = Profile::Remastered(saved);
        assert_eq!(remastered.settings(0), saved);
        assert_eq!(Profile::Vanilla.settings(live), vanilla());
        assert_eq!(remastered.settings(live), apply_live(saved, live));
        assert_eq!(Profile::Vanilla.settings(pack(saved)), vanilla());
    }
}

#[test]
fn vanilla_uses_original_visibility_and_disables_screen_effects() {
    let s = vanilla();
    assert!(s.original_fog());
    assert_eq!(s.atmosphere(), [0;3]);
    assert_eq!(s.view_distance(), 1.);
    assert_eq!(s.temporal_aa(), 0);
    assert_eq!(s.probe_size(), 0);
    assert_eq!(s.occlusion(), 0);
}
pub fn adjust(c: Control, right: bool, reset: bool) -> io::Result<Settings> {
    let mut old = saved().write().unwrap();
    let mut next = *old;
    if reset {
        next.reset_page(c);
    } else {
        next.step(c, right)
    }
    let file = path();
    std::fs::create_dir_all(file.parent().unwrap())?;
    std::fs::write(file, next.encode())?;
    *old = next;
    LIVE.store(pack(next), Ordering::Relaxed);
    Ok(next)
}

#[test]
fn graphics_pages_are_complete_and_live_edits_isolate_resources() {
    let rows: Vec<_> = Group::ALL.iter().flat_map(|g| g.controls()).copied().collect();
    assert_eq!(rows.len(), ALL.len());
    assert!(ALL.iter().all(|c| rows.contains(c)));
    assert!(rows.windows(2).any(|pair| pair == [Volumetrics, FogDensity]));
    assert!(live_controls().count() * 3 < 32);
    let initial = Settings::default();
    let mut next = initial;
    next.step(Sun, true);
    next.step(ViewDistance, true);
    next.step(FogDensity, false);
    next.step(Volumetrics, false);
    let applied = apply_live(initial, pack(next));
    assert_eq!(applied.sun(), initial.sun());
    assert_eq!(applied.view_distance(), 3.);
    assert_eq!(applied.mist()[0], 0.23);
    next.reset_page(FogDensity);
    assert_eq!(next.mist(), initial.mist());
    assert_eq!(next.view_distance(), 3.);
    assert_ne!(next.sun(), initial.sun());
    let legacy = initial.encode().split_whitespace().take(27).collect::<Vec<_>>().join(" ");
    assert_eq!(Settings::decode(&legacy), Some(initial));
}

#[test]
fn quality_ranges_and_persistence() {
    let mut s = Settings::default();
    for c in ALL {
        let initial = s;
        for _ in c.choices() {
            s.step(c, true);
            assert_eq!(Settings::decode(&s.encode()), Some(s));
            assert!(s.sun() * 2 <= 8192 && s.street() * 4 <= 8192);
        }
        assert_eq!(s, initial);
        s.step(c, false);
        s.step(c, true);
        assert_eq!(s, initial);
    }
    assert!(
        !Settings::decode("1 0 1 1 3 1 1 0")
            .unwrap()
            .translucent_hud()
    );
    let migrated = Settings::decode("2 1 1 1 3 1 1 0 1").unwrap();
    assert!(migrated.translucent_hud() && migrated.materials() && migrated.dither());
    assert_eq!((migrated.sun(), migrated.occlusion(), migrated.contacts()), (2048, 2, 2));
    assert!(Settings::decode("1 0 1 1 3 1 1 0 1 1 1 4 0").is_none());
    let old = Settings::decode("1 0 1 1 3 1 1 0 1 0 0 3 1").unwrap();
    assert_eq!((old.occlusion(), old.contacts()), (3, 1));
    assert_eq!(old.reflection_size(), [1280, 720]);
    assert_eq!((old.probe_size(), old.wet_reflections()), (256, 2));
    assert!(Settings::decode("1 0 1 1 3 1 1 0 1 0 0 3 1 1").is_none());
    assert!(Settings::decode("1 0 1 1 3 1 1 0 1 0 0 3 1 1 1 4").is_none());
    let previous = "1 0 1 1 3 1 1 0 1 0 0 3 1 1 0 3";
    let old = Settings::decode(previous).unwrap();
    assert!(old.linear_skies() && old.sharpening().abs() < f32::EPSILON);
    assert_eq!((old.probe_size(), old.wet_reflections(), old.bloom_grid()), (0, 3, 4));
    let high = Settings::decode(&format!("{previous} 0 2 3")).unwrap();
    assert!(!high.linear_skies() && high.sharpening() > 0.59);
    assert_eq!(high.bloom_grid(), 8);
    for tail in ["1", "1 0", "1 3 0", "0 0 4", "1 2 3 0"] {
        assert!(Settings::decode(&format!("{previous} {tail}")).is_none());
    }
    assert_eq!((high.temporal_aa(), high.atmosphere()), (0, [2, 2, 1]));
    let full = Settings::decode(&format!("{previous} 1 1 0 2 3 2 0")).unwrap();
    assert_eq!((full.temporal_aa(), full.atmosphere()), (2, [3, 2, 0]));
    assert_eq!(full.view_distance(), 2.);
    let original = Settings::decode(&format!("{previous} 1 1 0 0 4 0 0 3")).unwrap();
    assert!(original.original_fog());
    assert_eq!(original.atmosphere(), [0; 3]);
    assert_eq!(original.view_distance(), 3.);
    assert_eq!(original.mist(), [0.; 3]);
    let legacy = format!("{previous} 1 1 0 1 2 2 1 2");
    assert_eq!(Settings::decode(&legacy).unwrap().mist(), [0.82, 0.3, 1.]);
    assert_eq!(Settings::decode(&format!("{legacy} 3 0 2")).unwrap().mist(), [2.6, 0., 1.]);
    assert_eq!(Settings::decode(&format!("{previous} 1 1 0 1 0 2 1 2 3 3 3")).unwrap().mist(), [0.; 3]);
    for suffix in ["0", "1 2", "1 4 0", "4 1 2", "1 2 4", "1 1 1 4", "1 1 1 1 1"] {
        assert!(Settings::decode(&format!("{legacy} {suffix}")).is_none());
    }
    for tail in ["3 2 1 0", "1 0", "0 1 2 4", "2 3 3 3 4", "0 5 1 1 2"] {
        assert!(Settings::decode(&format!("{previous} 1 1 0 {tail}")).is_none());
    }
    for invalid in ["", "4 1 1 1 1 1 1 1", "0 3 0 0 0 0 0 0", "0 0 0 0 0 0 2 0"] {
        assert!(Settings::decode(invalid).is_none());
    }
}
