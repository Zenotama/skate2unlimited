//! PC port addition: the weather Gameplay Settings' Weather Settings picks
//! (`skate2_core::ui::gameplay_modes`), as the renderer and mixer read it. Vanilla is the
//! original's sky; every weather pass, the rain's world model and its sounds stay idle there.
pub(crate) use skate2_core::ui::gameplay_modes::Weather as Mode;
use std::{
    sync::{Mutex, atomic::{AtomicBool, AtomicU32, Ordering}},
    time::Instant,
};

use skate2_core::{online::effects::Sky, ui::gameplay_modes as modes};

// A presentation override only. Never publish a remote player's settings
// back into the profile, puddle physics or online speed.
static HOST: std::sync::RwLock<Option<Sky>> = std::sync::RwLock::new(None);

pub(crate) fn follow(sky: Option<Sky>) {
    let mut value = HOST.write().unwrap();
    if *value == sky {return;}
    if value.map(|s| s.weather) != sky.map(|s| s.weather)
        && std::env::var_os("SKATE2_TRACE_ONLINE").is_some() {
        eprintln!("Online sky {sky:?}");
    }
    *value = sky;
}

fn host() -> Option<Sky> { *HOST.read().unwrap() }

pub(crate) fn preset() -> Mode {
    host().map_or_else(|| modes::current().weather, |s| s.weather)
}
pub(crate) fn front() -> (f32,f32) {
    host().map_or_else(modes::weather_front, |s| s.front.into())
}
pub(crate) fn storm() -> f32 {
    host().map_or_else(modes::storm_progress, |s| s.front[0])
}
pub(crate) fn current() -> Mode {
    host().map_or_else(modes::weather, |s| modes::resolved_weather(s.weather, s.front))
}

/// Rain Volume, as a fraction of the sound effects' volume.
pub(crate) fn rain_volume() -> f32 {
    skate2_core::ui::gameplay_modes::rain_volume()
}

/// How hard it rains.
pub(crate) trait Precipitation {
    /// The rain, `0..=1`.
    fn rain(self) -> f32;
}
impl Precipitation for Mode {
    fn rain(self) -> f32 {
        if crate::weather::preset() == Self::Dynamic {
            return crate::weather::front().1;
        }
        match self {
            Self::Vanilla | Self::AfterRain | Self::Snow | Self::Fog | Self::Spring | Self::Autumn => 0.,
            Self::Dynamic => crate::weather::front().1,
            Self::PassingStorm => crate::weather::storm(),
            Self::Drizzle => 0.35,
            Self::Rain => 0.65,
            Self::Storm => 1.,
        }
    }
}

/// A map is drawn this frame, so the weather shows and sounds.
static VISIBLE: AtomicBool = AtomicBool::new(false);
pub(crate) fn set_visible(value: bool) {
    VISIBLE.store(value, Ordering::Relaxed);
}
pub(crate) fn visible() -> bool {
    VISIBLE.load(Ordering::Relaxed)
}

/// Cloud rendering belongs to Weather, never to the time-of-day switch.
/// Weather is currently locked to Vanilla outside diagnostic runs.
pub(crate) fn needs_cloud_volume() -> bool {
    current() != Mode::Vanilla || std::env::var_os("SKATE2_DIAGNOSTIC_WEATHER").is_some()
}

/// The cloud cover the surface, character and post-effect shaders take in place of the sun's
/// direct light: none for Vanilla.
pub(crate) fn cloud_cover() -> f32 {
    let mode = current();
    if crate::weather::preset() == Mode::Dynamic {
        return crate::weather::front().0;
    }
    if crate::weather::preset()==Mode::PassingStorm{
        return 0.32+0.68*crate::weather::storm();
    }
    match mode {
        Mode::Fog =>return 0.68,
        Mode::AfterRain => return 0.32,
        Mode::Snow => return 0.80,
        _ => {}
    }
    (mode.rain() * 2.).min(1.)
}

/// Age of the visible Snow preset. Tracks use their own clock so that changing
/// Snow Cover does not age impressions or jump the snowfall animation.
static SNOW_START: Mutex<Option<(String, Instant)>> = Mutex::new(None);
static SNOW_COVER: AtomicU32 = AtomicU32::new(0);
const SNOW_ACCUMULATION_SECONDS: f32 = 32.0;

pub(crate) fn update_snow_cover(location: Option<&str>) {
    let settings = skate2_core::ui::gameplay_modes::current();
    let Ok(mut start) = SNOW_START.lock() else { return };
    if settings.weather != Mode::Snow {
        *start = None;
        SNOW_COVER.store(0, Ordering::Relaxed);
    } else if let Some(location) = location {
        if start.as_ref().is_none_or(|(map, _)| map != location) {
            *start = Some((location.to_owned(), Instant::now()));
            SNOW_COVER.store(0, Ordering::Relaxed);
        }
        let elapsed = start.as_ref().map_or(0.0, |(_, since)| since.elapsed().as_secs_f32());
        let progress = if settings.instant_snow_cover {
            1.0
        } else {
            (elapsed / SNOW_ACCUMULATION_SECONDS).min(1.0)
        };
        // A live switch to Instant fills the map. Switching back resumes
        // gradual accumulation the next time Snow starts.
        let progress = progress.max(snow_cover());
        SNOW_COVER.store(progress.to_bits(), Ordering::Relaxed);
    } else {
        *start = None;
        SNOW_COVER.store(0, Ordering::Relaxed);
    }
}

pub(crate) fn snow_cover() -> f32 {
    f32::from_bits(SNOW_COVER.load(Ordering::Relaxed))
}

/// The last rendered storm clock: the next tree draw sways with the same gust.
static RAIN_CLOCK: AtomicU32 = AtomicU32::new(0);
pub(crate) fn set_rain_clock(value: f32) {
    RAIN_CLOCK.store(value.to_bits(), Ordering::Relaxed);
}
pub(crate) fn rain_clock() -> f32 {
    f32::from_bits(RAIN_CLOCK.load(Ordering::Relaxed))
}

pub(crate) fn hour() -> Option<f32> {
    host().map_or_else(|| skate2_core::ui::world_clock::hour(crate::local_calendar::now), |sky| sky.hour)
}

/// Rotate the existing light bearing through an east-west arc. At night
/// the same shadow caster becomes a low, diffuse moon.
pub(crate) fn daylight(stock:[f32;4])->[f32;4] {
    let Some(h)=hour() else{return stock};
    let phase=(h-12.)*std::f32::consts::TAU/24.;
    let (s,c)=phase.sin_cos();
    let sign=if c>=0. {1.} else {-1.};
    [-s*sign,(c.abs()*0.90).max(0.035),-0.43589*c*sign,stock[3]]
}

// The first 32 sources are reserved for 14 pairs of headlights and four guards.
type Lamps=[[f32;4];256];
static LAMPS:std::sync::Mutex<Lamps>=std::sync::Mutex::new([[0.;4];256]);
pub(crate) fn lights()->Lamps{*LAMPS.lock().unwrap()}
pub(crate) fn update_lamps(eye:[f32;3], cars:&[([[f32;3];2],[f32;3])], people:&[skate2_core::SelectedPedestrianVisual]){
    let time = hour();
    skate2_core::ui::world_clock::set_city_hour(time);
    let mut lamps=[[0.;4];256];
    if time.is_some_and(|h|!(7.5..16.5).contains(&h) || cloud_cover()>0.72){
        let distance=|p:[f32;3]|(p[0]-eye[0]).hypot(p[2]-eye[2]);
        let reach=92.*skate2_core::ui::graphics::active().view_distance();
        let mut nearby=cars.iter().filter(|(p,_)|distance(p[0])<reach).collect::<Vec<_>>();
        nearby.sort_unstable_by(|a,b|distance(a.0[0]).total_cmp(&distance(b.0[0])));
        for (slots,(pair,[x,y,z])) in lamps.chunks_exact_mut(4).take(14).zip(nearby){
            let length=x.hypot(*z).max(0.01);
            for (slot,p) in slots.chunks_exact_mut(2).zip(pair) {
                slot[0]=[p[0],p[1],p[2],1.];
                slot[1]=[x/length,(y/length).clamp(-0.55,0.55)-0.067,z/length,23.];
            }
        }
        let mut guards=people.iter().filter_map(|p| {
            let [x,_,z]=p.guard_forward?;
            let d=distance(p.position);
            let len=x.hypot(z);
            (d<65. && len>0.01).then(||(d,p.position,x/len,z/len))
        }).collect::<Vec<_>>();
        guards.sort_unstable_by(|a,b|a.0.total_cmp(&b.0));
        for (slot,(_,p,x,z)) in lamps.chunks_exact_mut(2).skip(28).take(4).zip(guards){
            slot[0]=[p[0]+x*0.31,p[1]+1.27,p[2]+z*0.31,2.];
            slot[1]=[x,-0.23,z,10.];
        }
    }
    *LAMPS.lock().unwrap()=lamps;
}
