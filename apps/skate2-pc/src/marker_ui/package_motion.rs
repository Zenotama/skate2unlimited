//! Render-only movie lifetime. The game can pop a page before its last
//! authored frame. Retain only that page's UI vertices, never its controller,
//! scene, render targets or gameplay HUD. One player per mounted UI.
use super::*;
use std::collections::BTreeMap;
use std::sync::Mutex;
type Key = &'static str;

#[derive(Default)]
pub(in crate::marker_ui) struct Player(Mutex<State>);

#[derive(Default)]
struct State {
    viewport: Option<(usize, (u32, u32))>,
    now: Option<Instant>,
    previous: Option<Key>,
    pages: BTreeMap<Key, Page>,
    leaving: Vec<Exit>,
    focus: BTreeMap<Key, Focus>,
    current: Option<Key>,
}
struct Page {
    start: Instant,
    intro: Key,
    target: Option<Key>,
    section: Option<String>,
    visible: bool,
    captured: bool,
    layers: Vec<Layer>,
}
struct Layer {
    depth: i32,
    batches: Vec<Batch>,
}
struct Exit {
    key: Key,
    label: Key,
    start: Instant,
    layers: Vec<Layer>,
}
#[derive(Clone, Copy)]
struct Focus {
    current: usize,
    last: Option<usize>,
    since: Instant,
    seen: bool,
}
fn incoming(key: Key, from: Option<Key>, default: Key) -> Key {
    match (key, from) {
        ("s1-main", Some("s1-party")) => "from_partyplay",
        ("s1-main", Some("s1-free")) => "from_freeskate",
        ("s1-main", Some("s1-extras" | "s1-settings")) => "from_extras",
        ("s1-main", Some("s1-phone")) => "from_sidekick",
        ("s1-guide" | "s1-book", Some("s1-map" | "s1-book" | "s1-guide")) => "from_other",
        _ => default,
    }
}
fn outgoing(key: Key, to: Option<Key>) -> Key {
    match (key, to) {
        ("s1-main", Some("s1-party")) => "to_partyplay",
        ("s1-main", Some("s1-free")) => "to_freeskate",
        ("s1-main", Some("s1-extras" | "s1-settings")) => "to_extras",
        ("s1-main", Some("s1-phone")) => "to_sidekick",
        ("s1-main", _) => "to_loading",
        ("s1-free" | "s1-party", None) => "to_loading",
        ("s1-party", _) => "to_menu",
        ("s1-phone", Some("s1-main" | "s1-menu" | "s1-settings")) => "to_menu",
        ("s1-phone" | "s1-sponsor", _) => "to_game",
        ("s1-extras", _) => "to_mainmenu",
        ("s1-map" | "s1-book" | "s1-guide", None) => "to_game",
        ("s1-free" | "s1-settings" | "s1-guide" | "s1-map" | "s1-book", _) => "to_other",
        _ => "outro",
    }
}
impl Player {
    pub(in crate::marker_ui) fn begin(&self, size: (u32, u32)) {
        self.begin_at(hud_theme::current().menu_game(), size, Instant::now());
    }
    pub(super) fn begin_at(&self, game: usize, size: (u32, u32), now: Instant) {
        let mut s = self.0.lock().unwrap();
        if s.viewport != Some((game, size)) {
            *s = State {
                viewport: Some((game, size)),
                ..Default::default()
            };
        }
        if game == 0 {
            return;
        }
        s.now = Some(now);
        s.current = None;
        for p in s.pages.values_mut() {
            p.visible = false;
        }
        for f in s.focus.values_mut() {
            f.seen = false;
        }
    }
    pub(super) fn opening(&self) -> bool {
        let s = self.0.lock().unwrap();
        s.now.is_some() && matches!(s.previous, None | Some("s1-intro"))
    }
    pub(super) fn open(&self, a: &Assets, key: Key, default: Key) -> Option<(Key, f32)> {
        let mut s = self.0.lock().unwrap();
        let now = s.now?;
        let intro = incoming(key, s.previous, default);
        // ScreenTransitionManager waits for the previous outro before
        // PlayIntro. Only serialize direct front-screen handoffs, never
        // popups, shared chrome or controls on a still-visible parent.
        let mut start = now;
        if !s.pages.contains_key(key) {
            s.leaving.retain(|e| e.key != key);
            if let Some(old) = s.previous
                && matches!(
                    (old, key),
                    (
                        "s1-main",
                        "s1-free" | "s1-settings" | "s1-extras" | "s1-party"
                    ) | (
                        "s1-free" | "s1-settings" | "s1-extras" | "s1-party",
                        "s1-main"
                    ) | (
                        "s3-menu",
                        "s3-free" | "s3-settings" | "s3-extras" | "s3-dlc"
                    ) | (
                        "s3-free" | "s3-settings" | "s3-extras" | "s3-dlc",
                        "s3-menu"
                    ) | ("s3-settings", "s3-audio")
                        | ("s3-audio", "s3-settings")
                        | ("s1-main" | "s1-settings", "s1-phone")
                        | ("s1-phone", "s1-main" | "s1-settings")
                )
                && s.pages
                    .get(old)
                    .is_some_and(|p| !p.visible && !p.layers.is_empty() && p.start <= now)
                && let Some(movie) = a.panel_motion.get(old)
                && let Some(span) = movie.tracks[0].span(outgoing(old, Some(key)))
            {
                start += std::time::Duration::from_secs_f32(span.len() as f32 / movie.fps);
            }
        }
        if key != "s1-letterbox" {
            s.current = Some(key);
        }
        let page = s.pages.entry(key).or_insert_with(|| Page {
            start,
            intro,
            target: None,
            section: None,
            visible: false,
            captured: false,
            layers: Vec::new(),
        });
        if !page.visible {
            // section() still needs the outgoing vertices until the first new draw.
            page.captured = false;
            page.visible = true;
        }
        Some((
            page.intro,
            now.saturating_duration_since(page.start).as_secs_f32(),
        ))
    }
    // Settings and setup drill down through several pages sharing one
    // stage. The page title is stable while the values or focus change.
    pub(super) fn section(&self, key: Key, title: &str) {
        let mut s = self.0.lock().unwrap();
        let Some(now) = s.now else { return };
        let State {
            pages,
            leaving,
            focus,
            ..
        } = &mut *s;
        let Some(p) = pages.get_mut(key) else { return };
        if let Some(old) = &p.section {
            if old == title {
                return;
            }
            focus.remove("picker");
            // GameSettings deletes and reattaches the mItems in place.
            // The panel's authored intro/outro belongs to the screen.
            if key == "s3-settings" {
                p.section = Some(title.to_owned());
                return;
            }
            p.start = now;
            leaving.retain(|e| e.key != key);
            leaving.push(Exit {
                key,
                label: outgoing(key, Some(key)),
                start: now,
                layers: std::mem::take(&mut p.layers),
            });
        }
        p.section = Some(title.to_owned());
    }
    pub(super) fn destination(&self, key: Key, to: Option<Key>) {
        if let Some(p) = self.0.lock().unwrap().pages.get_mut(key) {
            p.target = to;
        }
    }
    pub(super) fn save(&self, key: Key, depth: i32, batches: &[Batch]) {
        if batches.is_empty() {
            return;
        }
        let mut s = self.0.lock().unwrap();
        if let Some(p) = s.pages.get_mut(key).filter(|p| p.visible) {
            if !p.captured {
                p.layers.clear();
                p.captured = true;
            }
            p.layers.push(Layer {
                depth,
                batches: batches
                    .iter()
                    .filter(|b| !b.vertices.is_empty() && !crate::desktop::is_target(b))
                    .map(copy)
                    .collect(),
            });
        }
    }
    pub(in crate::marker_ui) fn focus(&self, group: Key, selected: usize) {
        let mut s = self.0.lock().unwrap();
        let Some(now) = s.now else {
            return;
        };
        let f = s.focus.entry(group).or_insert(Focus {
            current: selected,
            last: None,
            since: now,
            seen: true,
        });
        if f.current != selected {
            f.last = Some(f.current);
            f.current = selected;
            f.since = now;
        }
        f.seen = true;
    }
    pub(super) fn selection(&self, group: Key) -> Option<usize> {
        Some(self.0.lock().unwrap().focus.get(group)?.current)
    }
    pub(super) fn previous(&self, group: Key) -> Option<usize> {
        self.0.lock().unwrap().focus.get(group)?.last
    }
    pub(super) fn age(&self, group: Key, index: Option<usize>) -> f32 {
        let s = self.0.lock().unwrap();
        if let Some(now) = s.now
            && let Some(f) = s.focus.get(group)
            && index.is_none_or(|i| i == f.current || Some(i) == f.last)
        {
            return now.duration_since(f.since).as_secs_f32();
        }
        f32::MAX
    }
    pub(in crate::marker_ui) fn finish(&self, a: &Assets, out: &mut Vec<Batch>) {
        let mut s = self.0.lock().unwrap();
        let Some(now) = s.now.take() else { return };
        let Some((_, size)) = s.viewport else { return };
        let next = s.current;
        if next.is_some() {
            s.previous = next;
        }
        s.focus.retain(|_, f| f.seen);
        let waiting = next
            .and_then(|k| s.pages.get(k))
            .is_some_and(|p| p.start > now);
        let State { pages, leaving, .. } = &mut *s;
        pages.retain(|&key, p| {
            if p.visible {
                return true;
            }
            if !p.layers.is_empty() && p.start <= now {
                leaving.push(Exit {
                    key,
                    label: outgoing(key, next.or(p.target)),
                    start: now,
                    layers: std::mem::take(&mut p.layers),
                });
            }
            false
        });
        // Keep arriving controls readable over departing sheets and the
        // long core-menu dimmer. Dialogs stay above their parent screen.
        let mut behind = Vec::new();
        leaving.retain(|exit| {
            if !waiting && next.is_some() && !exit.key.ends_with("-popup") {
                exit.draw(a, size, now, &mut behind)
            } else {
                exit.draw(a, size, now, out)
            }
        });
        if !behind.is_empty() {
            out.splice(0..0, behind);
        }
    }
}
fn copy(b: &Batch) -> Batch {
    Batch {
        texture: b.texture.clone(),
        wrapped: b.wrapped,
        vertices: b.vertices.clone(),
    }
}
impl Exit {
    fn draw(&self, a: &Assets, size: (u32, u32), now: Instant, out: &mut Vec<Batch>) -> bool {
        let Some(root) = stage(a, self.key) else {
            return false;
        };
        let track = if self.key == "s1-letterbox" {
            root.at(1).map_or(0, |n| n.id)
        } else {
            0
        };
        let Some(span) = root
            .movie
            .tracks
            .get(track)
            .and_then(|t| t.span(self.label))
        else {
            return false;
        };
        let index = (now.duration_since(self.start).as_secs_f32() * root.movie.fps) as usize;
        let Some(frame) = span.get(index) else {
            return false;
        };
        for l in &self.layers {
            let entry = |e: &&Entry| e.depth == l.depth;
            let (Some(first), Some(sample)) =
                (span[0].iter().find(entry), frame.iter().find(entry))
            else {
                continue;
            };
            let alpha = (sample.scale >> 24) as f32 / ((first.scale >> 24).max(1) as f32);
            if alpha == 0. {
                continue;
            }
            let start = out.len();
            out.extend(l.batches.iter().map(copy));
            transform(
                &mut out[start..],
                size,
                sample.matrix,
                first.matrix,
                alpha.min(1.),
            );
        }
        true
    }
}

pub(super) fn transform(
    batches: &mut [Batch],
    size: (u32, u32),
    a: Matrix,
    b: Matrix,
    opacity: f32,
) {
    let det = b.a * b.d - b.b * b.c;
    if det.abs() < 1e-5 {
        return;
    }

    let origin = ui::vertex(IDENTITY, [0., 0.], [0.; 2], WHITE, size, true);
    let sx = -origin[0] / 640.;
    let sy = origin[1] / 360.;
    if sx <= 0. || sy <= 0. {
        return;
    }
    for v in batches.iter_mut().flat_map(|batch| &mut batch.vertices) {
        let x = v[0] / sx + 640. - b.tx;
        let y = 360. - v[1] / sy - b.ty;
        let u = (b.d * x - b.c * y) / det;
        let w = (b.a * y - b.b * x) / det;
        v[0] = (a.tx + a.a * u + a.c * w - 640.) * sx;
        v[1] = (360. - a.ty - a.b * u - a.d * w) * sy;
        v[9] *= opacity;
    }
}
