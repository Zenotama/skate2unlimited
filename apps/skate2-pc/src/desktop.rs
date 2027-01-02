//! PC-only front-end input. Navigation still goes through the active player's
//! pad reader so enabled rows, confirmations and network events have one owner.
use crate::gpu_renderer::marker_ui::Batch;
use skate2_core::XboxPadSample;
use std::{
    collections::VecDeque,
    sync::{Mutex, MutexGuard, OnceLock},
    time::Instant,
};
use winit::{
    event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    keyboard::{KeyCode, PhysicalKey},
};

const UP: u16 = 1;
const DOWN: u16 = 2;
const LEFT: u16 = 4;
const RIGHT: u16 = 8;
const START: u16 = 16;
const ACCEPT: u16 = 4096;
const CANCEL: u16 = 8192;
pub const CAMERA: u16 = 0x901;
pub const SET: u16 = 0x902;
pub const LIGHT: u16 = 0x903;
pub const RESET: u16 = 0x904;
const LT: u16 = 0x905;
const RT: u16 = 0x906;
const FRESH: f32 = 0.55;

#[derive(Clone, Copy, Default)]
pub struct Preview {
    pub yaw: f32,
    pub height: f32,
    pub zoom: f32,
    pub shot: usize,
    pub background: usize,
    pub light: usize,
}
pub const SHOTS: [&str; 5] = ["Auto", "Full", "Face", "Torso", "Shoes"];
pub const SETS: [&str; 6] = ["Default", "Pete's", "Slate", "Paper", "Sunset", "Lagoon"];
pub const LIGHTS: [&str; 5] = ["Room", "Daylight", "Warm", "Cool", "Softbox"];
impl Preview {
    fn adjust(&mut self, action: u16) {
        match action {
            CAMERA => {
                self.shot = (self.shot + 1) % SHOTS.len();
                self.zoom = 0.;
                self.height = 0.;
            }
            SET => self.background = (self.background + 1) % SETS.len(),
            LIGHT => self.light = (self.light + 1) % LIGHTS.len(),
            RESET => *self = Self::default(),
            _ => {}
        }
    }
    fn zoom_by(&mut self, steps: f32) {
        self.zoom = (self.zoom + steps * 0.105).clamp(-0.48, 1.18);
    }
    pub fn shot(self) -> Option<[f32; 3]> {
        match self.shot {
            1 => Some([2.85, 0.94, 0.04]),
            2 => Some([0.86, 1.62, 0.02]),
            3 => Some([1.53, 1.18, 0.04]),
            4 => Some([1.06, 0.21, 0.25]),
            _ => None,
        }
    }
    pub fn coefficients(
        self,
        mut sh: skate2_formats::irradiance::Coefficients,
    ) -> skate2_formats::irradiance::Coefficients {
        let (rgb, contrast) = match self.light {
            1 => ([1.26, 1.33, 1.41], 0.94),
            2 => ([1.63, 1.13, 0.72], 1.14),
            3 => ([0.83, 1.16, 1.72], 1.08),
            4 => ([1.73, 1.74, 1.72], 0.48),
            _ => return sh,
        };
        for (j, band) in sh.iter_mut().enumerate() {
            for (v, gain) in band.iter_mut().zip(rgb) {
                *v *= gain * if j == 0 { 1. } else { contrast };
            }
        }
        sh
    }
}
#[derive(Clone, Copy, Default)]
pub struct Input {
    slot: u32,
    mask: u16,
    trigger: u16,
    axes: [i16; 4],
    connected: bool,
}
impl Input {
    pub fn virtual_pad(self, slot: u32) -> bool {
        self.connected && slot == self.slot
    }
    pub fn idle(self) -> XboxPadSample {
        XboxPadSample {
            buttons: self.mask,
            left_trigger: if self.trigger == LT { 255 } else { 0 },
            right_trigger: if self.trigger == RT { 255 } else { 0 },
            left_x: self.axes[0],
            left_y: self.axes[1],
            right_x: self.axes[2],
            right_y: self.axes[3],
        }
    }
    pub fn merge(self, slot: u32, mut real: XboxPadSample) -> XboxPadSample {
        if self.virtual_pad(slot) {
            real.buttons |= self.mask;
            for (axis, value) in [
                &mut real.left_x,
                &mut real.left_y,
                &mut real.right_x,
                &mut real.right_y,
            ]
            .into_iter()
            .zip(self.axes)
            {
                if value != 0 {
                    *axis = value;
                }
            }
            if self.trigger == LT {
                real.left_trigger = 255;
            }
            if self.trigger == RT {
                real.right_trigger = 255;
            }
        }
        real
    }
}

#[derive(Clone, Copy, Default)]
struct Page {
    id: u32,
    sel: usize,
    cols: usize,
}
#[derive(Clone, Copy)]
struct Hit {
    bounds: [f32; 4],
    row: usize,
    action: u16,
}
struct Request {
    page: u32,
    row: usize,
    action: u16,
    sent: Option<usize>,
    at: Instant,
}
#[derive(Default)]
struct State {
    active: bool,
    editor: bool,
    connected: bool,
    drag: bool,
    held: [bool; 8],
    position: Option<[f32; 2]>,
    touched: Option<Instant>,
    published: Option<Instant>,
    preview: Preview,
    page: Page,
    targets: Vec<Hit>,
    request: Option<Request>,
    pulses: VecDeque<u16>,
    gap: u8,
    diagnostic_tick: u64,
}
fn lock() -> MutexGuard<'static, State> {
    static DESKTOP: OnceLock<Mutex<State>> = OnceLock::new();
    DESKTOP
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
pub fn preview() -> Preview {
    lock().preview
}
pub fn show_tools() -> bool {
    lock()
        .touched
        .is_some_and(|t| t.elapsed().as_secs_f32() < 5.)
}
pub fn cursor() -> bool {
    lock().active
}

impl State {
    fn clear(&mut self) {
        skate2_core::advanced_offboard::release_keys();
        self.held.fill(false);
        self.pulses.clear();
        self.request = None;
        self.drag = false;
        self.gap = 0;
    }
    fn push(&mut self, key: u16) {
        self.request = None;
        if (CAMERA..=RESET).contains(&key) {
            if self.editor {
                self.preview.adjust(key);
            }
            return;
        }
        if self.pulses.len() < 8 {
            self.pulses.push_back(key);
        }
    }
    fn press(&mut self) {
        let Some([x, y]) = self.position else {
            return;
        };
        if self
            .published
            .is_some_and(|t| t.elapsed().as_secs_f32() < FRESH)
            && let Some(&hit) = self.targets.iter().rev().find(|h| {
                let [l, t, r, b] = h.bounds;
                x >= l && x <= r && y >= t && y <= b
            })
        {
            self.pulses.clear();
            if hit.row == usize::MAX || self.page.sel == hit.row {
                self.push(hit.action);
            } else {
                self.request = Some(Request {
                    page: self.page.id,
                    row: hit.row,
                    action: hit.action,
                    sent: None,
                    at: Instant::now(),
                });
            }
        } else if self.editor {
            self.drag = true;
        }
    }
    // Scripted live checks use the same keyboard and transformed hit tests as
    // the window, independently of gameplay's paused frame counter.
    fn diagnostic(&mut self, script: &str) {
        self.diagnostic_tick += 1;
        for item in script.split(';') {
            let Some((at, command)) = item.split_once(':') else {
                continue;
            };
            if at.parse::<u64>().ok() != Some(self.diagnostic_tick) {
                continue;
            }
            use KeyCode::*;
            let key = match command {
                "scene" => F2,
                "camera" => F1,
                "light" => F3,
                "zoom" => Equal,
                "spin" => KeyL,
                "pause" => F10,
                "ok" => Enter,
                "down" => ArrowDown,
                "right" => ArrowRight,
                "capture" => {
                    crate::render_window::request_diagnostic_capture();
                    continue;
                }
                _ => {
                    if let Some((x, y)) = command.split_once(',')
                        && let (Ok(x), Ok(y)) = (x.parse(), y.parse())
                    {
                        self.position = Some([x, y]);
                        self.press();
                        self.drag = false;
                    }
                    continue;
                }
            };
            self.key(key, false);
            self.touched = Some(Instant::now());
        }
    }
    fn step(&mut self) -> u16 {
        if self.gap > 0 {
            self.gap -= 1;
            return 0;
        }
        if let Some(mask) = self.pulses.pop_front() {
            self.gap = 2;
            return mask;
        }
        let Some(req) = &mut self.request else {
            return 0;
        };
        let page = self.page;
        if page.id != req.page
            || req.at.elapsed().as_secs_f32() > 1.6
            || self
                .published
                .is_none_or(|t| t.elapsed().as_secs_f32() > FRESH)
        {
            self.request = None;
            return 0;
        }
        // A disabled row can be skipped by the game's controller. Stop
        // rather than bouncing back and forth across an unreachable row.
        if page.cols <= 1
            && req.sent.is_some_and(|prev| {
                (prev < req.row && page.sel > req.row) || (prev > req.row && page.sel < req.row)
            })
        {
            self.request = None;
            return 0;
        }
        if req.sent == Some(page.sel) {
            return 0;
        }
        self.gap = 2;
        if page.sel == req.row {
            let key = req.action;
            self.request = None;
            return key;
        }
        req.sent = Some(page.sel);
        if page.cols == 0 || req.row / page.cols == page.sel / page.cols {
            // The Magazine hub has a short final row. Walk it in reading order.
            if req.row > page.sel { RIGHT } else { LEFT }
        } else if req.row > page.sel {
            DOWN
        } else {
            UP
        }
    }
    fn key(&mut self, key: KeyCode, repeat: bool) {
        use KeyCode::*;
        if !self.active {
            if !repeat && matches!(key, Escape | F10) {
                self.push(START);
            }
            return;
        }
        if self.editor {
            match key {
                F1 if !repeat => return self.push(CAMERA),
                F2 if !repeat => return self.push(SET),
                F3 if !repeat => return self.push(LIGHT),
                Home if !repeat => return self.push(RESET),
                Equal | NumpadAdd => return self.preview.zoom_by(1.),
                Minus | NumpadSubtract => return self.preview.zoom_by(-1.),
                KeyJ => {
                    self.preview.yaw -= 0.13;
                    return;
                }
                KeyL => {
                    self.preview.yaw += 0.13;
                    return;
                }
                KeyI => {
                    self.preview.height = (self.preview.height + 0.04).min(1.6);
                    return;
                }
                KeyK => {
                    self.preview.height = (self.preview.height - 0.04).max(-1.6);
                    return;
                }
                _ => {}
            }
        }
        let mask = match key {
            ArrowUp | KeyW => UP,
            ArrowDown | KeyS => DOWN,
            ArrowLeft | KeyA => LEFT,
            ArrowRight | KeyD => RIGHT,
            KeyZ => LT,
            KeyC => RT,
            _ if repeat => return,
            Enter | NumpadEnter | Space => ACCEPT,
            Escape | Backspace => CANCEL,
            KeyX => 0x4000,
            KeyY => 0x8000,
            KeyV => 0x40,
            KeyB => 0x80,
            KeyQ | PageUp => 0x0100,
            KeyE | PageDown => 0x0200,
            F10 => START,
            Tab => 0x20,
            _ => return,
        };
        self.push(mask);
    }
}

pub fn event(e: &WindowEvent, allow: bool) {
    if matches!(
        e,
        WindowEvent::Focused(false) | WindowEvent::CursorLeft { .. }
    ) {
        let mut s = lock();
        if matches!(e, WindowEvent::Focused(false)) {
            s.clear();
        }
        s.drag = false;
        s.position = None;
        return;
    }
    if !allow {
        if matches!(
            e,
            WindowEvent::KeyboardInput { .. } | WindowEvent::MouseInput { .. }
        ) {
            let mut s = lock();
            skate2_core::advanced_offboard::release_keys();
            s.held.fill(false);
            s.drag = false;
        }
        return;
    }
    let mut s = lock();
    match e {
        WindowEvent::KeyboardInput { event, .. } => {
            use KeyCode::*;
            if let PhysicalKey::Code(code) = event.physical_key {
                if matches!(code, KeyZ | KeyC) && !s.active {
                    if !event.repeat {
                        let down = event.state == ElementState::Pressed;
                        skate2_core::advanced_offboard::key(code == KeyC, down);
                        s.connected |= down;
                    }
                    return;
                }
                // Analog-only editors (colour, decal placement and scale).
                let axes = [KeyF, KeyH, KeyG, KeyR, Numpad4, Numpad6, Numpad2, Numpad8];
                if let Some(index) = axes.iter().position(|&k| k == code) {
                    s.held[index] = s.active && event.state == ElementState::Pressed;
                } else if event.state == ElementState::Pressed {
                    s.key(code, event.repeat);
                }
            }
        }
        WindowEvent::CursorMoved { position, .. } if s.active => {
            let now = [position.x as f32, position.y as f32];
            if let Some([x, y]) = s.position.replace(now)
                && s.drag
                && s.editor
            {
                s.preview.yaw += (now[0] - x) * 0.009;
                s.preview.height = (s.preview.height + (now[1] - y) * 0.0025).clamp(-1.6, 1.6);
            }
        }
        WindowEvent::MouseInput { state, button, .. } if s.active => match (state, button) {
            (ElementState::Pressed, MouseButton::Left) => s.press(),
            (ElementState::Released, MouseButton::Left) => s.drag = false,
            (ElementState::Pressed, MouseButton::Right | MouseButton::Back) => s.push(CANCEL),
            (ElementState::Pressed, MouseButton::Middle) if s.editor => s.push(RESET),
            (ElementState::Pressed, MouseButton::Middle) => s.push(ACCEPT),
            _ => {}
        },
        WindowEvent::MouseWheel { delta, .. } if s.active => {
            let amount = match delta {
                MouseScrollDelta::LineDelta(_, y) => *y,
                MouseScrollDelta::PixelDelta(p) => p.y as f32 / 52.,
            };
            if s.editor {
                s.preview.zoom_by(amount);
            } else if amount.abs() > 0.01 {
                s.push(if amount > 0. { UP } else { DOWN });
            }
        }
        _ => return,
    }
    s.touched = Some(Instant::now());
}

pub fn context(active: bool, editor: bool) {
    let mut s = lock();
    if s.active != active || s.editor != editor {
        s.clear();
        s.targets.clear();
        s.published = None;
        if s.editor != editor {
            s.preview = Preview::default();
            s.touched = None;
        }
        s.active = active;
        s.editor = editor;
    }
}

pub fn tick(slot: u32, typing: bool, demo: bool) -> Input {
    let mut s = lock();
    if demo && let Ok(script) = std::env::var("SKATE2_DIAGNOSTIC_DESKTOP") {
        s.diagnostic(&script);
    }
    if typing {
        s.clear();
    }
    let mask = s.step();
    let axes =
        std::array::from_fn(|i| (i16::from(s.held[2 * i + 1]) - i16::from(s.held[2 * i])) * 21800);
    if mask != 0 || axes != [0; 4] {
        s.connected = true;
    }
    Input {
        slot,
        mask: if matches!(mask, LT | RT) { 0 } else { mask },
        trigger: mask,
        axes,
        connected: s.connected,
    }
}

// Keep the targets with the UI through animation, scaling and safe-area
// transforms. Strip them before texture lookup or submission to the GPU.
const TARGET: &str = "\0menu-target";
pub fn is_target(batch: &Batch) -> bool {
    batch.texture.as_deref() == Some(TARGET)
}
pub fn discard(batches: &mut Vec<Batch>) {
    batches.retain(|b| !is_target(b));
}
thread_local! {static CURRENT:std::cell::Cell<Page>=std::cell::Cell::new(Page::default());}
pub fn page(tag: &str, title: &str, sel: usize, cols: usize) {
    use std::hash::{Hash, Hasher};
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    (tag, title, cols).hash(&mut hash);
    CURRENT.set(Page {
        id: hash.finish() as u32,
        sel,
        cols,
    });
}
pub fn target(mut vertices: Vec<[f32; 10]>, row: usize, action: u16) -> Batch {
    let p = CURRENT.get();
    vertices[0][4] = p.sel as f32;
    vertices[0][5] = p.cols as f32;
    vertices[1][4] = if row == usize::MAX { -1. } else { row as f32 };
    vertices[1][5] = action as f32;
    vertices[2][4] = (p.id >> 16) as f32;
    vertices[2][5] = (p.id & 65535) as f32;
    Batch {
        texture: Some(TARGET.into()),
        wrapped: false,
        vertices,
    }
}
pub fn publish(batches: &mut Vec<Batch>, (w, h): (u32, u32)) {
    if !batches.iter().any(is_target) {
        return;
    }
    let mut targets = Vec::new();
    let mut page = Page::default();
    batches.retain(|b| {
        if !is_target(b) {
            return true;
        }
        let vs = &b.vertices;
        if vs.len() < 3 {
            return false;
        }
        let id = ((vs[2][4] as u32) << 16) | vs[2][5] as u32;
        if id != page.id {
            targets.clear();
        }
        page = Page {
            id,
            sel: vs[0][4] as usize,
            cols: vs[0][5] as usize,
        };
        let mut bounds = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for v in vs {
            let x = (1. + v[0] / v[3]) * 0.5 * w as f32;
            let y = (1. - v[1] / v[3]) * 0.5 * h as f32;
            bounds = [
                bounds[0].min(x),
                bounds[1].min(y),
                bounds[2].max(x),
                bounds[3].max(y),
            ];
        }
        targets.push(Hit {
            bounds,
            row: if vs[1][4] < 0. {
                usize::MAX
            } else {
                vs[1][4] as usize
            },
            action: vs[1][5] as u16,
        });
        false
    });
    if !targets.is_empty() {
        let mut s = lock();
        s.page = page;
        s.targets = targets;
        s.published = Some(Instant::now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keyboard_is_menu_only_and_repeat_cannot_confirm() {
        let mut s = State::default();
        s.key(KeyCode::KeyW, false);
        s.key(KeyCode::Enter, false);
        assert_eq!(s.step(), 0);
        s.key(KeyCode::Escape, false);
        assert_eq!(s.step(), START);
        s.clear();
        s.active = true;
        s.key(KeyCode::ArrowDown, true);
        s.key(KeyCode::Enter, true);
        s.key(KeyCode::Escape, false);
        assert_eq!(
            [s.step(), s.step(), s.step(), s.step()],
            [DOWN, 0, 0, CANCEL]
        );
    }
    #[test]
    fn target_follows_transformed_geometry_and_waits_for_selection() {
        page("MAP", "Locations", 0, 1);
        let mut quad = vec![[0.; 10]; 6];
        for v in &mut quad {
            v[3] = 1.;
        }
        quad[0][0] = 0.5;
        quad[1][1] = 0.5;
        let mut batches = vec![target(quad, 1, ACCEPT)];
        publish(&mut batches, (1600, 900));
        assert!(batches.is_empty());
        let mut s = lock();
        assert_eq!(s.targets[0].bounds, [800., 225., 1200., 450.]);
        s.position = Some([950., 300.]);
        s.press();
        assert_eq!(s.step(), DOWN);
        for _ in 0..4 {
            assert_eq!(s.step(), 0);
        }
        s.page.sel = 1;
        assert_eq!(s.step(), ACCEPT);
        assert!(s.request.is_none());
    }
    #[test]
    fn changing_pages_revokes_pending_activation() {
        let mut s = State::default();
        s.request = Some(Request {
            page: 7,
            row: 0,
            action: ACCEPT,
            sent: None,
            at: Instant::now(),
        });
        s.published = Some(Instant::now());
        assert_eq!(s.step(), 0);
        assert!(s.request.is_none());
    }
    #[test]
    fn preview_is_independent_and_resets_to_room_lighting() {
        let mut s = State {
            editor: true,
            active: true,
            ..Default::default()
        };
        for code in [KeyCode::F1, KeyCode::F2, KeyCode::F3, KeyCode::KeyJ] {
            s.key(code, false);
        }
        assert!(s.preview.shot().is_some());
        assert_eq!(s.preview.background, 1);
        assert!(s.preview.yaw < 0.);
        let sh = [[1.; 4]; 9];
        assert_ne!(s.preview.coefficients(sh), sh);
        s.preview.zoom_by(10000.);
        assert_eq!(s.preview.zoom, 1.18);
        s.key(KeyCode::Home, false);
        assert_eq!(s.preview.coefficients(sh), sh);
        assert!(s.preview.shot().is_none());
        assert_eq!(s.preview.zoom, 0.);
        assert_eq!(s.step(), 0);
    }
    #[test]
    fn active_slot_preserves_controller_input() {
        let k = Input {
            slot: 1,
            mask: DOWN,
            connected: true,
            trigger: 0,
            axes: [0; 4],
        };
        let mut pad = Input::default().idle();
        pad.left_x = 280;
        pad.buttons = ACCEPT;
        assert_eq!(k.merge(0, pad).buttons, ACCEPT);
        assert_eq!(k.merge(1, pad).buttons, ACCEPT | DOWN);
        assert_eq!(k.merge(1, pad).left_x, 280);
    }
}
