//! Native deck, truck and wheel dimensions, with the original ASI's save format.
use std::{fs, io, path::PathBuf, sync::{Mutex, OnceLock}};

pub(crate) const STOCK: u8 = 5;
pub(crate) const LAST: u8 = 10;
const FORMAT: &str = "length-width";

struct Preference {
    steps: [u8; 2],
    saved: Option<[u8; 2]>,
}

fn path() -> PathBuf {
    std::env::var_os("SKATE2_SAVE_ROOT").map_or_else(|| PathBuf::from("saves"), PathBuf::from)
        .join("skate2-board-size.txt")
}

fn preference() -> &'static Mutex<Preference> {
    static PREFERENCE: OnceLock<Mutex<Preference>> = OnceLock::new();
    PREFERENCE.get_or_init(|| {
        let (steps, legacy) = fs::read_to_string(path()).ok().as_deref()
            .and_then(parse_settings).unwrap_or(([STOCK; 2], false));
        Mutex::new(Preference { steps, saved: (!legacy).then_some(steps) })
    })
}

pub(crate) fn current() -> [u8; 2] {
    preference().lock().map_or([STOCK; 2], |value| value.steps)
}

pub(crate) fn restore(steps: [u8; 2]) -> io::Result<()> {
    if steps.iter().any(|&v| v > LAST) { return Err(io::Error::other("invalid deck size")); }
    preference().lock().map_err(|_| io::Error::other("board preference lock"))?.steps = steps;
    Ok(())
}

pub(crate) fn step(width: bool, forward: bool) {
    if let Ok(mut value) = preference().lock() {
        let step = &mut value.steps[usize::from(width)];
        *step = if forward { step.saturating_add(1).min(LAST) } else { step.saturating_sub(1) };
    }
}

pub(crate) fn save() -> io::Result<()> {
    let mut value = preference().lock().map_err(|_| io::Error::other("board preference lock"))?;
    if value.saved != Some(value.steps) {
        let [length, width] = value.steps;
        let path = path();
        let tmp = path.with_extension("tmp");
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&tmp, format!("{FORMAT} {length} {width}\n"))?;
        fs::rename(tmp, path)?;
        value.saved = Some(value.steps);
    }
    Ok(())
}

type Matrix = [f32; 16];
type Point = [f32; 3];
pub(crate) fn percent(step: u8) -> u8 {
    75 + step * 5
}

fn parse_settings(text: &str) -> Option<([u8; 2], bool)> {
    let mut fields = text.split_ascii_whitespace();
    let first = fields.next()?;
    let step = |field: &str| Some(field.parse::<u8>().ok()?.min(LAST));
    if first == FORMAT {
        let length = step(fields.next()?)?;
        let width = step(fields.next()?)?;
        return Some(([length, width], false));
    }
    // The first legacy value was thickness and has no length equivalent.
    // Keep the old width as closely as the new five-percent steps allow.
    step(first)?;
    let width = step(fields.next()?)?;
    let width = if width > STOCK {
        (STOCK + ((width - STOCK) * 6 + 2) / 5).min(LAST)
    } else {
        width
    };
    Some(([STOCK, width], true))
}

fn dot(a: Point, b: Point) -> f32 {
    a.into_iter().zip(b).map(|(a, b)| a * b).sum()
}
fn cross([x, y, z]: Point, [a, b, c]: Point) -> Point {
    [y * c - z * b, z * a - x * c, x * b - y * a]
}
fn direction(matrix: &Matrix, v: Point) -> Point {
    std::array::from_fn(|i| matrix[i] * v[0] + matrix[4 + i] * v[1] + matrix[8 + i] * v[2])
}
fn translation(matrix: &Matrix) -> Point {
    [matrix[12], matrix[13], matrix[14]]
}
pub(crate) fn bind_origin(inverse: &Matrix) -> Option<Point> {
    let x = [inverse[0], inverse[1], inverse[2]];
    let y = [inverse[4], inverse[5], inverse[6]];
    let z = [inverse[8], inverse[9], inverse[10]];
    let rows = [cross(y, z), cross(z, x), cross(x, y)];
    let determinant = dot(x, rows[0]);
    (determinant.is_finite() && determinant.abs() >= 0.000_001)
        .then(|| rows.map(|row| -dot(row, translation(inverse)) / determinant))
}

pub(crate) fn board_component(name: &str) -> bool {
    matches!(name, "SkateBoard" | "SkateTruck" | "SkateWheel")
}

#[derive(Clone, Copy)]
pub(crate) struct BoardScale {
    pivot: Point,
    factors: Point,
}

impl BoardScale {
    pub(crate) fn new(inverse: &Matrix, steps: [u8; 2]) -> Option<Self> {
        let pivot = bind_origin(inverse)?;
        let [length, width] = steps.map(|step| f32::from(percent(step)) * 0.01);
        Some(Self {
            pivot,
            // Mesh bind space has X across the deck, Y up, and Z along the deck.
            // The board's animated bone can be rotated relative to those axes.
            factors: [width, 1., length],
        })
    }

    // Measure the axle offset in the deck's bind axes. The wheel's own
    // basis spins around the axle and would rotate part of this offset.
    pub(crate) fn apply_wheel(&self, matrix: &mut Matrix, center: Point, deck: &Matrix, baked: bool) {
        let offset = direction(deck, std::array::from_fn(|i| {
            let distance = (center[i] - self.pivot[i]) * (self.factors[i] - 1.0);
            if baked { distance / self.factors[i] } else { distance }
        }));
        for (lane, offset) in matrix[12..15].iter_mut().zip(offset) {
            *lane += offset;
        }
    }

    // Postmultiply a bind-space skin deformation. This is the same transform
    // the live rig carries online in its standard inverse-bind matrices.
    pub(crate) fn apply(&self, matrix: &mut Matrix) {
        let source = *matrix;
        for (column, factor) in self.factors.into_iter().enumerate() {
            for lane in &mut matrix[4 * column..4 * column + 3] {
                *lane *= factor;
            }
        }
        let offset = direction(
            &source,
            std::array::from_fn(|i| self.pivot[i] * (1. - self.factors[i])),
        );
        for i in 0..3 {
            matrix[12 + i] = source[12 + i] + offset[i];
        }
    }
}
