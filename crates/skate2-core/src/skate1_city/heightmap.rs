//! Original Pegasus depth-map records and the Skate 1 sun-space projection.
use crate::skate1_city::Result;

fn word(bytes: &[u8], at: usize) -> Result<u32> {
    Ok(u32::from_be_bytes(
        bytes
            .get(at..at + 4)
            .ok_or("Truncated Skate 1 depth map")?
            .try_into()?,
    ))
}

pub(crate) struct DepthMap<'a> {
    height: [f32; 2],
    min: [f32; 2],
    size: [usize; 2],
    row_offsets: &'a [u8],
    codes: &'a [u8],
}

impl<'a> DepthMap<'a> {
    pub(crate) fn parse(bytes: &'a [u8]) -> Result<Self> {
        let float = |i| word(bytes, i).map(f32::from_bits);
        let height = [float(0)?, float(4)?];
        let min = [float(8)?.floor(), float(16)?.floor()];
        let dimensions = [float(24)?, float(28)?];
        let size = dimensions.map(|value| value as usize);
        if dimensions
            .iter()
            .any(|&dim| !dim.is_finite() || dim.fract() != 0.0 || !(1.0..65536.0).contains(&dim))
            || height
                .into_iter()
                .chain(min)
                .any(|value| !value.is_finite())
        {
            return Err("Invalid Skate 1 depth dimensions".into());
        }
        let count = word(bytes, 32)? as usize;
        let offsets = word(bytes, 36)? as usize;
        let length = word(bytes, 40)? as usize;
        let data = word(bytes, 44)? as usize;
        if count != size[1] {
            return Err("Skate 1 shadow row count differs from height".into());
        }
        let row_offsets = bytes
            .get(offsets..offsets + count * 4)
            .ok_or("Missing Skate 1 shadow rows")?;
        let codes = bytes
            .get(data..data + length)
            .ok_or("Missing Skate 1 shadow runs")?;
        Ok(Self {
            height,
            min,
            size,
            row_offsets,
            codes,
        })
    }

    pub(crate) fn covers(&self, point: [f32; 2], margin: f32) -> bool {
        (0..2).all(|axis| {
            (self.min[axis] - margin..self.min[axis] + self.size[axis] as f32 * 0.2 + margin)
                .contains(&point[axis])
        })
    }

    pub(crate) fn origin(&self) -> [f32; 2] {
        self.min
    }

    pub(crate) fn depth(&self, point: [f32; 2]) -> Result<Option<f32>> {
        let [x, y] =
            std::array::from_fn(|index| ((point[index] - self.min[index]) * 5.0).floor() as isize);
        if x < 0 || y < 0 || x as usize >= self.size[0] || y as usize >= self.size[1] {
            return Ok(None);
        }
        let row = word(self.row_offsets, y as usize * 4)? as usize;
        let end = if y as usize + 1 < self.size[1] {
            word(self.row_offsets, (y as usize + 1) * 4)? as usize
        } else {
            self.codes.len()
        };
        let mut bytes = self
            .codes
            .get(row..end)
            .ok_or("Invalid Skate 1 shadow row offsets")?
            .iter();
        let mut total = 0;
        while let Some(&code) = bytes.next() {
            let low = usize::from(code & 31);
            total += 1 + if code & 128 != 0 {
                (low << 8) + usize::from(*bytes.next().ok_or("Skate 1 extended shadow run")?)
            } else {
                low
            };
            let sample = if code & 96 == 0 {
                0
            } else {
                u16::from_le_bytes([
                    *bytes.next().ok_or("Skate 1 shadow height")?,
                    *bytes.next().ok_or("Skate 1 shadow height")?,
                ])
            };
            // The authored reader accepts the ending column as part of the run.
            if x as usize <= total {
                return Ok((sample != 0).then(|| {
                    (self.height[1] - self.height[0])
                        .mul_add(f32::from(sample) / 65535.0, self.height[0])
                }));
            }
        }
        Err("Skate 1 shadow row ended early".into())
    }
}

pub(crate) fn project(position: [f32; 3]) -> [f32; 2] {
    let sun = [-0.79771_f32, -0.443888, -0.408195];
    let len = sun.iter().map(|x| x * x).sum::<f32>().sqrt();
    let [x, y, z] = sun.map(|v| v / len);
    let right = [-z, 0.0, x];
    let up = [x * y, -(x * x + z * z), y * z];
    [right, up].map(|axis| position.into_iter().zip(axis).map(|(a, b)| a * b).sum())
}
