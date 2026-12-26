//! Optional local HUD movies. Compile only placement data, never execute
//! imported bytecode. Unsupported symbol tables keep the standalone layout.
use skate2_core::ui::{
    apt_timeline::Timeline,
    trick_backend::{LandingGrade, PhysicsFrame, TricksBackend},
};
use skate2_formats::{
    apt::{Animation, Character, Control, Geometry, Matrix},
    mount::MountedBig,
};
pub(super) struct Entry {
    pub depth: i32,
    pub child: usize,
    pub gesture: bool,
    pub matrix: Matrix,
    pub scale: u32,
    pub bias: u32,
}
#[derive(Default)]
pub(super) struct Track {
    pub frames: Vec<Vec<Entry>>,
    pub text: Option<skate2_formats::apt::Text>,
    labels: Vec<(String, usize)>,
}
impl Track {
    pub fn start(&self, label: &str) -> Option<usize> {
        self.labels
            .iter()
            .find(|(name, _)| name == label)
            .map(|(_, index)| *index)
    }
    pub fn span(&self, label: &str) -> Option<&[Vec<Entry>]> {
        let i = self.labels.iter().position(|(name, _)| name == label)?;
        let end = self.labels.get(i + 1).map_or(self.frames.len(), |e| e.1);
        self.frames
            .get(self.labels[i].1..end)
            .filter(|v| !v.is_empty())
    }
}
pub(super) struct Movie {
    pub geometry: Geometry,
    pub tracks: Vec<Track>,
    pub colours: Vec<Option<u32>>,
    pub fps: f32,
    pub score_seconds: f32,
    pub exit_seconds: f32,
}
impl Movie {
    // The shared control uses a 640x480 authoring stage. Use its GEO
    // shapes directly, without applying screen or trick timeline rules.
    pub fn buttons(b:&MountedBig)->Option<Self>{
        let data=b.read_path(r"data\fe\source\controls\button_item.geo").ok()?;
        Some(Self {
            geometry: Geometry::parse(&data).ok()?,
            tracks: Vec::new(),
            colours: Vec::new(),
            fps: 0.,
            score_seconds: 0.,
            exit_seconds: 0.,
        })
    }
    pub fn load(b: &MountedBig, path: &str, film: bool) -> Option<Self> {
        Self::read_movie(b, &format!(r"screens\{path}"), film)
    }
    pub fn read_movie(b: &MountedBig, path: &str, film: bool) -> Option<Self> {
        let read = |ext: &str| {
            b.read_path(&format!(r"data\fe\source\{path}.{ext}"))
                .ok()
        };
        let geometry = Geometry::parse(&read("geo")?).ok()?;
        let a = Animation::parse(&read("apt")?, &read("const")?).ok()?;
        let stage_size = match path {
            r"controls\menupicker" | r"controls\menu_part_glow" | r"controls\menu_picker"
            | r"controls\menu_part_text_hilite" | r"controls\highlight_option"
            | r"controls\highlight_selector" | r"controls\highlight_slider" => (640, 480),
            _ => (1280, 720),
        };
        if (a.width, a.height) != stage_size || a.milliseconds_per_frame == 0 {
            return None;
        }
        let mut tracks = Vec::new();
        let mut colours = Vec::new();
        for c in &a.characters {
            colours.push(match c {
                Some(Character::Text(t)) => Some(t.colour),
                _ => None,
            });
            let mut track = Track::default();
            if let Some(Character::Text(t)) = c {
                track.text = Some(t.clone());
            }
            if let Some(t) = c.as_ref().and_then(|c| c.movie()) {
                let mut play = Timeline::default();
                for (j, frame) in t.frames.iter().enumerate() {
                    for cmd in &frame.controls {
                        if let Control::Label(label) = cmd {
                            track.labels.push((label.to_string(), j));
                        }
                    }
                    play.goto(t, j).ok()?;
                    track.frames.push(
                        play.entries()
                            .iter()
                            .map(|(&depth, e)| Entry {
                                depth,
                                child: e.identity.character as usize,
                                gesture: matches!(e.name.as_deref(), Some("mGestureComp" | "mGestureCompX")),
                                matrix: e.matrix,
                                scale: e.colour_scale,
                                bias: e.colour_bias,
                            })
                            .collect(),
                    );
                }
            }
            tracks.push(track);
        }
        if !path.contains("trickdisplay") && !path.ends_with("minimap") {
            if tracks.first()?.frames.is_empty() {
                return None;
            }
            return Some(Self {
                geometry,
                tracks,
                colours,
                fps: 1000. / a.milliseconds_per_frame as f32,
                score_seconds: 0.,
                exit_seconds: 0.,
            });
        }
        if path.ends_with("minimap") {
            let (intro, outro) = if film {
                ("intro", "outro")
            } else {
                ("hudintro", "hudoutro")
            };
            let root = tracks.first()?;
            for label in [intro, outro] {
                let frames = root.span(label)?;
                if frames.is_empty()
                    || !frames
                        .iter()
                        .all(|entries| entries.iter().any(|e| e.depth == if film { 9 } else { 11 }))
                {
                    return None;
                }
            }
            return Some(Self {
                geometry,
                tracks,
                colours,
                fps: 1000. / a.milliseconds_per_frame as f32,
                score_seconds: 0.,
                exit_seconds: 0.,
            });
        }
        let required: &[(usize, &str)] = if film {
            &[
                (0, "bail"),
                (9, "intro"),
                (62, "pulse"),
                (69, "set"),
                (75, "intro"),
                (78, "hold"),
            ]
        } else {
            &[
                (17, "clean"),
                (18, "hold"),
                (33, "fakie"),
                (49, "end"),
                (66, "x3"),
                (77, "x2"),
                (78, "all"),
            ]
        };
        for &(id, label) in required
            .iter()
            .chain(&[(0, "intro"), (5, "0Outro"), (5, "1-2")])
        {
            tracks.get(id)?.span(label)?;
        }
        let fps = 1000. / a.milliseconds_per_frame as f32;
        let duration =
            |id: usize, label: &str| Some(tracks.get(id)?.span(label)?.len() as f32 / fps);
        let (score_seconds, exit_seconds) = if film {
            (duration(78, "set")?, duration(9, "outro")?)
        } else {
            (
                duration(18, "set")? + duration(18, "hide")?,
                duration(78, "clearlong")?,
            )
        };
        Some(Self {
            score_seconds,
            exit_seconds,
            geometry,
            tracks,
            colours,
            fps,
        })
    }
}

// Time in simulation seconds. Only real transitions restart the corresponding
// symbol. A live line can span several sequences, each with multiple tricks.
#[derive(Default)]
pub(super) struct Clock {
    pub group: f32,
    pub line: f32,
    pub stance: f32,
    pub tier: f32,
    pub sequence: f32,
    pub landing: f32,
    pub grade: Option<LandingGrade>,
    pub set: Option<f32>,
    pub exit: Option<f32>,
    pub bail: bool,
    pub film_fill: f32,
    pub last_total: u32,
    pub closing_score: bool,
    scoring: bool,
    pub last_stance: &'static str,
    active: bool,
    with_line: bool,
    pose: &'static str,
    multiplier: f32,
}
impl Clock {
    pub fn tick(&mut self, f: &PhysicsFrame, b: &TricksBackend, tail: f32) {
        let dt = f.simulation_rate;
        for age in [
            &mut self.group,
            &mut self.line,
            &mut self.stance,
            &mut self.tier,
            &mut self.sequence,
            &mut self.landing,
        ]
        .into_iter()
        .chain(self.set.iter_mut())
        .chain(self.exit.iter_mut())
        {
            *age += dt;
        }
        let pose = if f.fakie {
            "Fakie"
        } else if f.switched {
            "Switch"
        } else {
            ""
        };
        if pose != self.pose {
            self.pose = pose;
            self.stance = 0.;
            if !pose.is_empty() {
                self.last_stance = pose;
            }
        }
        let line = b.line_score > 0 || b.line_seconds > 0.;
        // mcBarmask eases one fifth of the remaining distance per update.
        let target = if line {
            let floor = match b.multiplier {
                3. => 0.75,
                2. => 0.5,
                1.5 => 0.27,
                _ => 0.,
            };
            (b.line_points as f32 / b.line_max_points.max(1) as f32).clamp(floor, 1.)
        } else {
            0.
        };
        self.film_fill += (target - self.film_fill) * (1. - 0.8_f32.powf(dt * 60.));
        if line != self.with_line {
            self.with_line = line;
            self.line = 0.;
        }
        if b.line_score > 0 {
            self.last_total = b.line_score as u32;
        }
        if self.multiplier != b.multiplier {
            self.multiplier = b.multiplier;
            self.tier = 0.;
        }
        // Both flags can be published together. A bail takes precedence
        // over the ordinary fade and must not be reset by a held stance.
        let bail = f.just_wiped_out || f.interrupted;
        let active = !bail && (tail > 0. || line || !pose.is_empty());
        if active && !self.active {
            self.group = 0.;
            self.exit = None;
            self.bail = false;
        }
        if f.sequence_begun || f.begun.is_some() || (!self.active && tail > 0.) {
            self.sequence = 0.;
            self.set = None;
            self.grade = None;
            self.bail = false;
        }
        if f.air_finished && f.just_landed && !bail {
            self.landing = 0.;
            self.grade = f
                .skate3_landing_grade
                .or(f.sketchy.then_some(LandingGrade::Sketchy));
        }
        if f.sequence_completed && !bail {
            self.set = Some(0.);
        }
        if self.active && !active {
            self.exit = Some(0.);
            self.bail = bail;
            self.closing_score = self.scoring;
        }
        if bail {
            self.set = None;
            self.grade = None;
        }
        self.scoring = !bail && tail > 0.;
        self.active = active;
    }
    pub fn preview(t: f32) -> Self {
        let phase = t % 6.;
        Self {
            film_fill: (1. - phase % 2. / 2.).max([0.27, 0.5, 0.75][(phase / 2.) as usize]),
            group: phase,
            line: phase,
            stance: phase,
            tier: phase % 2.,
            sequence: phase % 2.,
            landing: (phase % 2. - 0.85).max(0.),
            grade: if phase % 2. < 0.85 {
                None
            } else if phase < 4. {
                Some(LandingGrade::Clean)
            } else {
                Some(LandingGrade::Sketchy)
            },
            set: (phase % 2. >= 0.85).then_some(phase % 2. - 0.85),
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_label_ends_at_the_next_label() {
        let t = Track {
            text: None,
            frames: (0..10).map(|_| vec![]).collect(),
            labels: vec![("start".into(), 1), ("exit".into(), 6)],
        };
        assert_eq!(t.start("start"), Some(1));
        assert_eq!(t.start("exit"), Some(6));
        assert_eq!(t.span("start").unwrap().len(), 5);
        assert_eq!(t.span("exit").unwrap().len(), 4);
        assert!(t.span("absent").is_none());
    }
    #[test]
    fn film_mask_eases_to_the_active_tier_floor() {
        let f = PhysicsFrame {
            simulation_rate: 1. / 60.,
            ..Default::default()
        };
        let mut b = TricksBackend::default();
        b.line_score = 400;
        b.line_max_points = 400;
        b.line_points = 10;
        for (mult, target) in [(1.5, 0.27), (2., 0.5), (3., 0.75)] {
            let mut t = Clock::default();
            b.multiplier = mult;
            t.tick(&f, &b, 1.);
            assert!((t.film_fill - target / 5.).abs() < 0.0001);
            for _ in 0..60 {
                t.tick(&f, &b, 1.);
            }
            assert!((t.film_fill - target).abs() < 0.0001);
        }
    }
    #[test]
    fn new_score_and_multiplier_keep_the_line_running() {
        let mut t = Clock::default();
        let mut b = TricksBackend::default();
        b.multiplier = 1.5;
        b.line_score = 100;
        let mut f = PhysicsFrame {
            simulation_rate: 0.125,
            ..Default::default()
        };
        t.tick(&f, &b, 1.);
        f.air_finished = true;
        f.just_landed = true;
        f.skate3_landing_grade = Some(LandingGrade::Clean);
        f.sequence_completed = true;
        t.tick(&f, &b, 1.);
        assert_eq!(t.grade, Some(LandingGrade::Clean));
        f.sequence_completed = false;
        f.air_finished = false;
        f.skate3_landing_grade = None;
        b.multiplier = 2.;
        t.tick(&f, &b, 1.);
        assert_eq!(t.grade, Some(LandingGrade::Clean));
        assert_eq!((t.landing, t.tier, t.line), (0.125, 0., 0.25));
        f.sequence_begun = true;
        t.tick(&f, &b, 1.);
        assert_eq!((t.set, t.grade), (None, None));
        assert_eq!((t.sequence, t.tier, t.line), (0., 0.125, 0.375));
    }
    #[test]
    fn interrupted_trick_plays_one_bail_then_reopens() {
        let mut t = Clock::default();
        let b = TricksBackend::default();
        let f = PhysicsFrame {
            simulation_rate: 0.125,
            ..Default::default()
        };
        t.tick(&f, &b, 1.);
        t.tick(
            &PhysicsFrame {
                interrupted: true,
                just_wiped_out: true,
                ..f.clone()
            },
            &b,
            0.,
        );
        assert!(t.bail);
        assert_eq!(t.exit, Some(0.));
        t.tick(&f, &b, 0.);
        assert_eq!(t.exit, Some(0.125));
        t.tick(&f, &b, 1.);
        assert!(!t.bail);
        assert_eq!(t.exit, None);
    }
}
