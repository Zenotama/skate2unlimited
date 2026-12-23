//! PC regional travel. Each streamed world has its own coordinate system.
//! The islands are arranged schematically. Pin positions within each island
//! use the same world extents as its overhead photograph.
use super::pause_menu::PauseMenuInput;
use skate2_formats::{mount::MountSet, stream::CollectionMap};
use std::sync::Arc;
const STREAM: &str = r"data\content\world\stream";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Travel,
    Challenge,
    Retry,
    Property,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pin {
    pub key: u64,
    pub title: String,
    pub game: u8,
    pub kind: Kind,
    pub world: String,
    pub point: [f32; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub world: String,
    pub title: String,
    pub game: u8,
    pub layout: Layout,
    pub origin: [f32; 2],
    pub side: f32,
}
impl Sheet {
    pub fn unproject(&self, point: [f32; 2]) -> [f32; 2] {
        std::array::from_fn(|i| {
            self.layout.center[i] + (point[i] - self.origin[i]) * self.layout.span / self.side
        })
    }
    fn project(&self, p: [f32; 2]) -> [f32; 2] {
        std::array::from_fn(|i| {
            self.origin[i] + self.side * (p[i] - self.layout.center[i]) / self.layout.span
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Atlas {
    pub pins: Arc<[Pin]>,
    pub sheets: Arc<[Sheet]>,
    pub player: Option<[f32; 2]>,
    pub tab: u8,
    pub focus: usize,
    pub cursor: Option<[f32; 2]>,
    pub zoom: f32,
    pub filter: u8,
    held: [bool; 2],
    pub home: u8,
    previous_game: u8,
}

#[derive(PartialEq, Debug)]
pub enum Action {
    Stay,
    Browse,
    Switch(u8),
    Go(usize),
}

impl Atlas {
    pub(crate) fn build(
        mounts: &MountSet,
        mut pins: Vec<Pin>,
        world: &str,
        player: Option<[f32; 2]>,
    ) -> Self {
        let linked = crate::skate3::linked();
        let mut sheets = Vec::<Sheet>::new();
        pins.sort_by_key(|p| (p.game, p.kind == Kind::Travel, p.kind == Kind::Retry));
        let mut extra = 0;
        for pin in &mut pins {
            let sheet = if let Some(s) = sheets.iter().find(|s| s.world == pin.world) {
                s
            } else {
                let district = linked.as_ref().and_then(|s| s.district(&pin.world));
                let source = district
                    .and_then(|_| linked.as_ref())
                    .map_or(mounts, |s| s.mounts.as_ref());
                let layout = Layout::for_world(source, &pin.world).unwrap_or(Layout::MAIN);
                let (title, origin, side) = match pin.world.as_str() {
                    "BAM" => ("New San Vanelona".into(), [0., 0.], 620.),
                    crate::skate1_city::WORLD => ("San Vanelona".into(), [-650., 0.], 620.),
                    "DIST_University" => ("University".into(), [505., -170.], 310.),
                    "DIST_DownTown" => ("Downtown".into(), [840., -170.], 310.),
                    "DIST_Industrial" => ("Industrial".into(), [505., 170.], 310.),
                    _ => {
                        let title = district
                            .map(|d| d.spec.title.trim_start_matches('#').to_owned())
                            .unwrap_or_else(|| pin.world.replace('_', " "));
                        let center = [
                            -780. + (extra % 8) as f32 * 245.,
                            470. + (extra / 8) as f32 * 245.,
                        ];
                        extra += 1;
                        (title, center, 218.)
                    }
                };
                sheets.push(Sheet {
                    title,
                    world: pin.world.clone(),
                    game: pin.game,
                    layout,
                    origin,
                    side,
                });
                sheets.last().unwrap()
            };
            pin.point = sheet.project(pin.point);
        }
        let current = sheets.iter().find(|s| s.world.eq_ignore_ascii_case(world));
        let home = current.map_or(2, |s| s.game);
        let player = current.and_then(|s| player.map(|p| s.project(p)));
        Self {
            pins: pins.into(),
            sheets: sheets.into(),
            tab: home,
            home,
            previous_game: home,
            player,
            focus: 0,
            cursor: None,
            zoom: 1.,
            filter: 0,
            held: [false; 2],
        }
    }
    pub fn shows(&self, p: &Pin) -> bool {
        (self.tab == 0 || self.tab == p.game)
            && match self.filter {
                1 => p.kind != Kind::Travel,
                2 => p.kind == Kind::Travel,
                _ => true,
            }
    }
    pub fn rows(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.pins.len()).filter(|&i| self.shows(&self.pins[i]))
    }
    pub fn overview(&self) -> ([f32; 2], f32) {
        let mut lo = [f32::INFINITY; 2];
        let mut hi = [f32::NEG_INFINITY; 2];
        for s in self
            .sheets
            .iter()
            .filter(|s| self.tab == 0 || self.tab == s.game)
        {
            for j in 0..2 {
                lo[j] = lo[j].min(s.origin[j] - s.side * 0.5);
                hi[j] = hi[j].max(s.origin[j] + s.side * 0.5);
            }
        }
        if !lo[0].is_finite() {
            return ([0.; 2], 1.);
        }
        (
            std::array::from_fn(|i| (lo[i] + hi[i]) * 0.5),
            (820. / (hi[0] - lo[0])).min(492. / (hi[1] - lo[1])),
        )
    }
    pub fn view(&self) -> ([f32; 2], f32) {
        let (center, scale) = self.overview();
        if let Some(at) = self.cursor {
            return (at, self.zoom);
        }
        if let Some(i) = self.focus.checked_sub(1).and_then(|n| self.rows().nth(n)) {
            return (self.pins[i].point, scale.max(1.35));
        }
        (center, scale)
    }
    pub fn selected(&self) -> Option<usize> {
        if let Some([x, y]) = self.cursor {
            let distance = |i: usize| {
                let [a, b] = self.pins[i].point;
                (a - x).hypot(b - y) * self.zoom
            };
            if let Some(i) = self.focus.checked_sub(1).and_then(|n| self.rows().nth(n))
                && distance(i) <= 21.
            {
                return Some(i);
            }
            return self
                .rows()
                .filter(|&i| distance(i) <= 21.)
                .min_by(|&a, &b| distance(a).total_cmp(&distance(b)));
        }
        self.rows().nth(self.focus.checked_sub(1)?)
    }
    pub fn available(&self, tab: u8) -> bool {
        matches!(tab, 0 | 2) || self.pins.iter().any(|p| p.game == tab)
    }

    fn fit(&mut self) {
        let (center, scale) = self.overview();
        self.cursor = Some(center);
        self.zoom = scale;
        self.focus = 0;
    }

    pub(crate) fn update(&mut self, i: PauseMenuInput) -> Action {
        let prev = self.held;
        self.held = i.bumpers;
        if i.cancel && self.tab == 0 {
            self.tab = self.previous_game;
            self.cursor = None;
            return Action::Stay;
        }
        if let Some(dir) = (0..2).find(|&d| i.bumpers[d] && !prev[d]) {
            if self.tab != 0 {
                self.previous_game = self.tab;
            }
            for _ in 0..4 {
                self.tab = (self.tab + if dir == 0 { 3 } else { 1 }) % 4;
                if self.available(self.tab) {
                    break;
                }
            }
            self.focus = 0;
            self.filter = 0;
            if self.tab != 0 {
                self.cursor = None;
                return Action::Switch(self.tab);
            }
            self.fit();
            return Action::Stay;
        }
        if self.tab != 0 {
            return Action::Browse;
        }
        if i.misc {
            self.filter = (self.filter + 1) % 3;
            self.focus = 0;
            return Action::Stay;
        }
        if i.option {
            self.fit();
            return Action::Stay;
        }
        let count = self.rows().count();
        if let Some(mut at) = self.cursor {
            if i.right_click {
                self.fit();
                if let Some(pos) = self.player {
                    self.cursor = Some(pos);
                    self.zoom = self.zoom.max(1.15);
                }
                return Action::Stay;
            }
            let (center, scale) = self.overview();
            self.zoom =
                (self.zoom * (1. + 0.045 * (i.triggers[1] - i.triggers[0]))).clamp(scale, 14.);
            let mut moved = false;
            for (j, value) in [i.morph_axis, -i.left_stick_y].into_iter().enumerate() {
                if value.abs() > 0.18 {
                    let bound = [460., 310.][j] / scale;
                    at[j] = (at[j] + value * value.abs() * 7. / self.zoom)
                        .clamp(center[j] - bound, center[j] + bound);
                    moved = true;
                }
            }
            if moved {
                self.focus = 0;
                self.cursor = Some(at)
            }
            if count > 0 && (i.dpad_right || i.dpad_left || i.dpad_up || i.dpad_down) {
                let n = self
                    .selected()
                    .and_then(|s| self.rows().position(|p| p == s));
                let row = if i.dpad_left || i.dpad_up {
                    n.map_or(count - 1, |n| (n + count - 1) % count)
                } else {
                    n.map_or(0, |n| (n + 1) % count)
                };
                let j = self.rows().nth(row).unwrap();
                self.focus = row + 1;
                self.cursor = Some(self.pins[j].point);
            }
        }
        if i.select
            && let Some(n) = self.selected()
        {
            return Action::Go(n);
        }
        Action::Stay
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub center: [f32; 2],
    pub span: f32,
}
impl Layout {
    pub const MAIN: Self = Self {
        center: [0.; 2],
        span: 4096.,
    };
    pub fn for_world(mounts: &MountSet, world: &str) -> Option<Self> {
        if world == "BAM" {
            return Some(Self::MAIN);
        }
        // The two remote Skate 1 parks reach x=2487 and z=2006.
        // Keep both clear of the feathered edge and leave room to pan.
        if world.eq_ignore_ascii_case("S1_BAM") {
            return Some(Self {
                center: [400., -50.],
                span: 5100.,
            });
        }
        let idx = CollectionMap::parse(
            &mounts
                .read_path(&format!(r"{STREAM}\{world}\{world}_Pres.xsm"))
                .ok()?,
        )
        .ok()?;
        let mut lo = [f32::INFINITY; 2];
        let mut hi = [f32::NEG_INFINITY; 2];
        for e in idx.collections {
            let mut parts = e.filename.split('_').skip(1);
            let (Some(x), Some(z)) = (
                parts.next().and_then(|s| s.parse::<f32>().ok()),
                parts.next().and_then(|s| s.parse::<f32>().ok()),
            ) else {
                continue;
            };
            for (i, v) in [x, z].into_iter().enumerate() {
                lo[i] = lo[i].min(v);
                hi[i] = hi[i].max(v);
            }
        }
        if !lo[0].is_finite() {
            return Some(Self::MAIN);
        }
        Some(Self {
            center: std::array::from_fn(|i| (lo[i] + hi[i]) * 0.5),
            span: (hi[0] - lo[0]).max(hi[1] - lo[1]) + 480.,
        })
    }
}

// PC transit links use real spawn points. Keep their IDs outside Skate's
// nine train regions. A missing linked district removes that connection.
#[derive(Clone, Copy)]
pub struct Stop {
    pub name: &'static str,
    pub key: u64,
    pub game: u8,
}
pub const TERMINALS: [Stop; 6] = [
    Stop {
        name: "Waterfront",
        key: 0xb8498233e89e527e,
        game: 2,
    },
    Stop {
        name: "Loading Docks",
        key: 0x4a2ffcbaa99e4efd,
        game: 3,
    },
    Stop {
        name: "Matrix Plaza",
        key: 0xb38cc7f632afd57c,
        game: 2,
    },
    Stop {
        name: "San Van Dam",
        key: 0x4adc8476222c08db,
        game: 2,
    },
    Stop {
        name: "Campus Entrance",
        key: 0x2786d0ad71bbc009,
        game: 3,
    },
    Stop {
        name: "Plaza of Solitude",
        key: 0x8c5ab8bd10194ad4,
        game: 3,
    },
];
pub const FIRST: usize = 100;
pub fn terminal(id: usize) -> Option<Stop> {
    TERMINALS.get(id.checked_sub(FIRST)?).copied()
}
pub fn routes(from: usize) -> impl Iterator<Item = (usize, Stop)> {
    let origin = terminal(from);
    let linked = crate::skate3::linked();
    TERMINALS.into_iter().enumerate().filter_map(move |(n, s)| {
        let id = FIRST + n;
        let here = origin?;
        let ferry = from <= FIRST + 1 && n <= 1;
        if from == id || (s.game != here.game && !ferry) {
            return None;
        }
        if s.game == 3 && linked.as_ref()?.spot(s.key).is_none() {
            return None;
        }
        Some((id, s))
    })
}
pub fn step(from: usize, to: Option<usize>, previous: bool) -> Option<(usize, usize)> {
    let choices = routes(from).map(|p| p.0).collect::<Vec<_>>();
    let n = choices.len();
    if n == 0 {
        return None;
    }
    let selected = to.and_then(|v| choices.iter().position(|&p| p == v));
    let i = selected.map_or(0, |i| (i + if previous { n - 1 } else { 1 }) % n);
    Some((from, choices[i]))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Atlas {
        let pins = [1, 2, 2, 3]
            .into_iter()
            .enumerate()
            .map(|(i, game)| Pin {
                key: i as u64,
                game,
                kind: if i == 2 {
                    Kind::Travel
                } else {
                    Kind::Challenge
                },
                title: String::new(),
                world: match game {
                    1 => "S1_BAM",
                    2 => "BAM",
                    _ => "DIST_Industrial",
                }
                .into(),
                point: [0., 0.],
            })
            .collect();
        Atlas::build(&MountSet::new(), pins, "BAM", Some([0., 0.]))
    }
    #[test]
    fn held_bumper_changes_one_tab_then_wraps_through_all() {
        let mut a = sample();
        let right = PauseMenuInput {
            bumpers: [false, true],
            ..Default::default()
        };
        a.update(right);
        a.update(right);
        assert_eq!(a.tab, 3);
        a.update(Default::default());
        a.update(right);
        assert_eq!((a.tab, a.rows().count()), (0, 4));
        a.update(Default::default());
        a.update(right);
        assert_eq!((a.tab, a.rows().count()), (1, 1));
    }
    #[test]
    fn cursor_cycles_coincident_pins_and_returns_to_list() {
        let mut a = sample();
        let select = PauseMenuInput {
            select: true,
            ..Default::default()
        };
        let back = PauseMenuInput {
            cancel: true,
            ..Default::default()
        };
        assert_eq!(a.update(select), Action::Browse);
        a.tab = 0;
        a.cursor = a.player;
        let first = a.selected().unwrap();
        a.update(PauseMenuInput {
            dpad_down: true,
            ..Default::default()
        });
        let second = a.selected().unwrap();
        assert_ne!(first, second);
        assert_eq!(a.update(select), Action::Go(second));
        assert_eq!(a.update(back), Action::Stay);
        assert_eq!(a.tab, 2);
        assert_eq!(a.update(back), Action::Browse);
    }
    #[test]
    fn filter_and_zoom_do_not_warp_to_an_empty_point() {
        let mut a = sample();
        a.tab = 0;
        a.fit();
        a.update(PauseMenuInput {
            misc: true,
            ..Default::default()
        });
        assert!(a.rows().all(|n| a.pins[n].kind == Kind::Challenge));
        let initial = a.zoom;
        a.cursor = Some([200., 200.]);
        assert_eq!(
            a.update(PauseMenuInput {
                select: true,
                triggers: [0., 1.],
                ..Default::default()
            }),
            Action::Stay
        );
        assert!((a.zoom - initial * 1.045).abs() < 1e-5);
    }
    #[test]
    fn game_tabs_pass_native_controls_through_and_all_uses_cursor() {
        let mut a = sample();
        for input in [
            PauseMenuInput {
                cancel: true,
                ..Default::default()
            },
            PauseMenuInput {
                misc: true,
                ..Default::default()
            },
            PauseMenuInput {
                option: true,
                ..Default::default()
            },
        ] {
            assert_eq!(a.update(input), Action::Browse);
        }
        let rb = PauseMenuInput {
            bumpers: [false, true],
            ..Default::default()
        };
        assert_eq!(a.update(rb), Action::Switch(3));
        a.update(Default::default());
        assert_eq!(a.update(rb), Action::Stay);
        assert!(a.cursor.is_some());
        a.update(PauseMenuInput {
            cancel: true,
            ..Default::default()
        });
        assert_eq!(a.tab, 3);
        assert!(a.cursor.is_none());
    }
    #[test]
    fn free_skate_tabs_show_only_their_own_locations() {
        use crate::ui::map_menu::{MapCategory as C, MapLocation, MapMenuSnapshot};
        let locations = [C::Landmarks, C::Skate1, C::Skate3Area0, C::Skate3Area2]
            .into_iter()
            .enumerate()
            .map(|(i, category)| MapLocation {
                key: i as u64,
                category,
                localization_key: String::new(),
                world_position: [0.; 2],
                image: String::new(),
                icon: String::new(),
            })
            .collect::<Vec<_>>();
        let mut snapshot = MapMenuSnapshot {
            atlas: Some(sample()),
            ..Default::default()
        };
        for (game, categories) in [
            (1, vec![C::Skate1]),
            (2, vec![C::Locations]),
            (3, vec![C::Skate3Area0, C::Skate3Area2]),
        ] {
            snapshot.atlas.as_mut().unwrap().tab = game;
            let rows = snapshot.rows(&locations);
            assert_eq!(
                rows.iter().map(|r| r.category).collect::<Vec<_>>(),
                categories
            );
            assert!(rows.iter().all(|r| r.count == 1));
        }
    }
    #[test]
    fn inland_shuttles_have_no_direct_intercity_service() {
        for n in 2..TERMINALS.len() {
            assert!(
                routes(FIRST + n).all(|(id, s)| id != FIRST + n && s.game == TERMINALS[n].game)
            );
        }
    }
}
