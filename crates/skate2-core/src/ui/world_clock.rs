//! Lighting Settings, the outdoor sun and the phone use the same clock.
use std::{io, path::PathBuf, sync::{OnceLock,RwLock},time::Instant};

// Preserve the on-disk codes. Legacy Fixed (2) now starts a 6x cycle.
const SCALES: [(usize,&str,f32);5] = [
    (3,"6x",6.), (4,"12x",12.), (5,"24x",24.), (6,"60x",60.), (1,"PC Clock",0.)
];
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Settings { dynamic: bool, fixed: bool, scale: usize, hour: u8, fill_steps: i8 }

#[derive(Clone, Copy)]
pub enum Change { Mode, Cycle, Timescale, Hour, Ambient }

impl Settings {
    fn decode(raw:&str)->Self {
        let mut parts=raw.split_whitespace();
        let code=parts.next().and_then(|v|v.parse::<usize>().ok()).unwrap_or(0);
        let hour=parts.next().and_then(|v|v.parse().ok()).filter(|&i|i<24).unwrap_or(12);
        let dynamic=(1..=6).contains(&code);
        let retained=parts.next().and_then(|v|v.parse().ok()).unwrap_or(3);
        let saved=if dynamic {code} else {retained};
        // Old two/three-column files always ran the selected timescale.
        let fixed=parts.next()==Some("static");
        let scale=SCALES.iter().position(|s|s.0==saved).unwrap_or(0);
        let fill_steps=raw.split_whitespace().find_map(|v|v.strip_prefix("ambient=")?.parse::<i8>().ok())
            .unwrap_or(0).clamp(-20,20);
        Self{dynamic,fixed,scale,hour,fill_steps}
    }
    fn encode(self)->String {
        let code=SCALES[self.scale].0;
        format!("{} {} {}{} ambient={}\n",if self.dynamic{code}else{0},self.hour,code,if self.fixed{" static"}else{""},self.fill_steps)
    }
    pub const fn ambient_percent(self) -> i32 { 100 + self.fill_steps as i32 * 5 }
    pub fn night_fill(self) -> f32 { self.ambient_percent() as f32 / 100. }
    pub const fn dynamic(self)->bool { self.dynamic }
    pub const fn local(self)->bool { !self.fixed && SCALES[self.scale].0==1 }
    pub const fn fixed(self)->bool { self.fixed }
    pub const fn cycle(self)->&'static str { if self.fixed {"Static"} else {"Dynamic"} }
    pub fn label(self)->&'static str { if self.dynamic {"Remastered"} else {"Vanilla"} }
    pub fn timescale(self)->&'static str { SCALES[self.scale].1 }
    pub fn start(self)->String { format!("{:02}:00",self.hour) }
    fn step(mut self,change:Change,forward:bool)->Self {
        match change {
            Change::Ambient => self.fill_steps=(self.fill_steps+if forward {1} else {-1}).clamp(-20,20),
            Change::Mode=>self.dynamic=!self.dynamic,
            Change::Cycle if self.dynamic=>self.fixed=!self.fixed,
            Change::Timescale if self.dynamic && !self.fixed=>{
                let count=SCALES.len();
                self.scale=(self.scale+if forward{1}else{count-1})%count;
            }
            Change::Hour if self.dynamic && !self.local()=>self.hour=(self.hour+if forward{1}else{23})%24,
            _=>{}
        }
        self
    }
}

fn path() -> PathBuf {
    std::env::var_os("SKATE2_SAVE_ROOT").map_or_else(|| PathBuf::from("saves"), PathBuf::from)
        .join("skate2-world-clock.txt")
}
struct Clock { settings:Settings, start:Instant, offset:f32 }
impl Clock {
    fn scaled_hour(&self)->f32 {
        if self.settings.fixed {return f32::from(self.settings.hour);}
        (self.offset+self.start.elapsed().as_secs_f32()*SCALES[self.settings.scale].2/3600.).rem_euclid(24.)
    }
}
fn clock() -> &'static RwLock<Clock> {
    static STATE: OnceLock<RwLock<Clock>> = OnceLock::new();
    STATE.get_or_init(|| {
        let settings=Settings::decode(&std::fs::read_to_string(path()).unwrap_or_default());
        RwLock::new(Clock{settings,start:Instant::now(),offset:f32::from(settings.hour)})
    })
}
pub fn current()->Settings {clock().read().unwrap().settings}
pub fn adjust(change:Change,forward:bool)->io::Result<Settings> {
    let mut lock=clock().write().unwrap();
    let next=lock.settings.step(change,forward);
    if next==lock.settings {return Ok(next);}
    let file=path();
    std::fs::create_dir_all(file.parent().unwrap())?;
    std::fs::write(file,next.encode())?;
    if matches!(change,Change::Ambient) {
        lock.settings=next;
        return Ok(next);
    }
    // Changing speed mid-session must not jump back to the configured start.
    let offset=if matches!(change,Change::Timescale) && !next.local() && !lock.settings.local(){
        lock.scaled_hour()
    } else {f32::from(next.hour)};
    *lock=Clock{settings:next,start:Instant::now(),offset};
    Ok(next)
}
pub fn hour(local:impl FnOnce()->[u16;6])->Option<f32>{
    let clock=clock().read().unwrap();
    if !clock.settings.dynamic {return None;}
    if clock.settings.local(){
        let [_,_,_,h,m,s]=local();
        Some(h as f32+m as f32/60.+s as f32/3600.)
    } else { Some(clock.scaled_hour()) }
}

#[test]
fn ambient_is_independent_of_time() {
    for raw in ["3 0 3 static", "4 12", "0 18 5"] {
        let mut s=Settings::decode(raw);
        assert_eq!(s.ambient_percent(),100);
        for up in [true,false] {
            for _ in 0..50 { s=s.step(Change::Ambient,up); }
            assert_eq!(s.ambient_percent(),if up {200} else {0});
            assert_eq!(s,Settings::decode(&s.encode()));
            assert_eq!(s.fixed(),raw.ends_with("static"));
        }
    }
}

#[test]
fn scale_selection_and_upgrade() {
    let mut s=Settings::decode("2 22");
    assert_eq!((s.label(),s.start()),("Remastered","22:00".to_owned()));
    for name in ["6x","12x","24x","60x","PC Clock"] {
        assert_eq!(s.timescale(),name);
        let off=s.step(Change::Mode,true);
        assert_eq!(Settings::decode(&off.encode()).step(Change::Mode,false),s);
        if s.local(){ assert_eq!(s.step(Change::Hour,true),s); }
        s=s.step(Change::Timescale,true);
    }
    assert_eq!(s.timescale(),"6x");
    assert!(!Settings::decode("0 15").dynamic());
    assert!(Settings::decode("1 13").local());
}

#[test]
fn static_time_ignores_wall_clock_and_preserves_speed() {
    let s=Settings::decode("1 23").step(Change::Cycle,true).step(Change::Hour,true);
    assert_eq!((s.start(),s.cycle()),("00:00".to_owned(),"Static"));
    assert!(!s.local());
    assert_eq!(Settings::decode(&s.encode()),s);
    assert_eq!(Clock{settings:s,start:Instant::now(),offset:8.}.scaled_hour(),0.);
    assert!(s.step(Change::Cycle,false).local());
    let off=s.step(Change::Mode,false);
    assert_eq!(Settings::decode(&off.encode()).step(Change::Mode,true),s);
}

// The PC renderer supplies the same local-time sample used by its sun.
// Limit only ambient arrivals. No existing actor is removed on a clock change.
static CITY_HOUR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(u32::MAX);
pub fn set_city_hour(hour: Option<f32>) {
    CITY_HOUR.store(hour.map_or(u32::MAX, f32::to_bits), std::sync::atomic::Ordering::Relaxed);
}
pub(crate) fn ambient_limit(limit: i32, traffic: bool) -> i32 {
    use super::gameplay_modes::{weather, Weather};
    let hour = f32::from_bits(CITY_HOUR.load(std::sync::atomic::Ordering::Relaxed));
    if !hour.is_finite() || limit <= 1 {return limit;}
    let rise = |start:f32,end:f32| {
        let t=((hour-start)/(end-start)).clamp(0.,1.);
        t*t*(3.-2.*t)
    };
    let busy=if traffic {rise(4.,8.)*(1.-rise(19.,24.))} else {rise(5.,10.)*(1.-rise(17.,23.))};
    let night=if traffic {0.42} else {0.24};
    let activity = if crate::hud_theme::current().index(crate::hud_theme::Setting::CityLife) != 0 {
        let city = if crate::skate1_city::active() || crate::skate1::active() { 1 }
            else if crate::skate3::district_active() { 3 } else { 2 };
        local_activity(city, hour, traffic)
    } else { night+(1.-night)*busy };
    let shelter=match weather() {
        Weather::Storm | Weather::Snow if !traffic => 0.62,
        Weather::Rain | Weather::Drizzle if !traffic => 0.80,
        Weather::Snow if traffic => 0.80,
        _ => 1.,
    };
    ((limit as f32 * activity*shelter).round() as i32).clamp(1,limit)
}

// Optional PC schedules. Scale new ambient arrivals only, preserving the
// authored road/population masks, user limits and reserved challenge actors.
fn local_activity(city: u8, hour: f32, traffic: bool) -> f32 {
    // Midnight, early morning, breakfast, midday, after school, evening, midnight.
    let levels = match (city, traffic) {
        (1, false) => [0.28, 0.18, 0.96, 0.72, 1., 0.81, 0.28],
        (1, true)  => [0.33, 0.28, 0.86, 0.69, 0.90, 0.61, 0.33],
        (3, false) => [0.36, 0.17, 0.68, 1., 0.95, 0.87, 0.36],
        (3, true)  => [0.29, 0.46, 1., 0.86, 0.82, 0.55, 0.29],
        (_, false) => [0.32, 0.16, 0.72, 0.93, 1., 0.71, 0.32],
        (_, true)  => [0.36, 0.29, 1., 0.66, 1., 0.68, 0.36],
    };
    let times = [0., 5., 8., 12., 17., 20., 24.];
    let hour = hour.rem_euclid(24.);
    let i = times.partition_point(|&t| t <= hour).saturating_sub(1).min(5);
    let t = (hour-times[i]) / (times[i+1]-times[i]);
    levels[i] + (levels[i+1]-levels[i])*t*t*(3.-2.*t)
}

#[test]
fn city_activity_wraps_and_respects_density_limits() {
    for city in 1..=3 {
        for traffic in [false,true] {
            for m in 0..1440 {
                assert!((0.0..=1.0).contains(&local_activity(city, m as f32/60., traffic)));
            }
            assert_eq!(local_activity(city, 0., traffic), local_activity(city, 24., traffic));
        }
    }
    assert!(local_activity(1, 8., false) > local_activity(1, 12., false));
    assert!(local_activity(2, 17., true) > local_activity(2, 12., true));
    assert!(local_activity(3, 12., false) > local_activity(3, 8., false));
}
