use skate2_formats::render::{
    DrawIndexedParameters, NativeMeshGeometry, NativeVertexAttribute, NativeVertexAttributeValues,
    PRIMITIVE_TYPE_TRIANGLE_LIST, VERTEX_FORMAT_FLOAT2, VERTEX_FORMAT_SHORT4N,
    VERTEX_FORMAT_UBYTE4, VertexSemantic,
};

pub const ATLAS_SIDE: usize = 256;
pub const ATLAS_BYTES: usize = ATLAS_SIDE * ATLAS_SIDE * 4;
pub const DONOR_ATLAS_SIDE: usize = 1024;

#[derive(Clone, Copy)]
enum Material {
    Rubber,
    Shell,
    Metal,
    Bevel,
    Black,
    Pearl,
    Accent = 7,
    Display,
    Keys,
    SkateBody,
    SkateBezel,
}

impl Material {
    fn uv(self, u: f32, v: f32, donor: bool) -> [f32; 2] {
        let (x, y) = match self {
            // The two flattened donor sprites have different rotations and
            // transparent gutters. Follow their key rows and bezel edges.
            Self::SkateBody => {
                return [
                    (26. + 970. * u - 21. * v) / 1024.,
                    (988. - 72. * u - 282. * v) / 1024.,
                ];
            }
            Self::SkateBezel => {
                return [
                    (555. + 449. * u - 19. * v) / 1024.,
                    (367. - 36. * u - 322. * v) / 1024.,
                ];
            }
            Self::Display => (8.5 + 159. * u, 119.5 - 79. * v),
            Self::Keys => (8.5 + 159. * u, 215.5 - 79. * v),
            _ => (16. + 32. * self as u8 as f32, 16.),
        };
        let dimension = if donor { 512. } else { ATLAS_SIDE as f32 };
        [x / dimension, y / dimension]
    }
}

#[derive(Default)]
struct Mesh {
    positions: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    indices: Vec<u32>,
    joints: Vec<[u8; 4]>,
    joint: u8,
    donor: bool,
}

impl Mesh {
    fn vertex(&mut self, p: [f32; 3], t: [f32; 2]) -> u32 {
        let index = self.positions.len() as u32;
        // The stock defaultcharacter vertex shader decodes POSITION0 as
        // position * 2 + (0, 0.8, 0), including on a rigid palette joint.
        self.positions
            .push([p[0] * 0.5, p[1] * 0.5 - 0.4, p[2] * 0.5]);
        self.uv.push(t);
        self.joints.push([self.joint, 0, 0, 0]);
        index
    }

    fn vertex_from_edge(&mut self, index: u32, uv: [f32; 2]) -> u32 {
        self.positions.push(self.positions[index as usize]);
        self.uv.push(uv);
        self.joints.push([self.joint, 0, 0, 0]);
        (self.positions.len() - 1) as u32
    }

    /// Rounded corners and bevels are geometry. Each ring faces the same way.
    fn rounded(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        bottom: f32,
        top: f32,
        bevel: f32,
        edge: Material,
        face: Material,
    ) {
        let points = 20;
        let tiers = [
            (bottom, bevel),
            (bottom + bevel, 0.),
            (top - bevel, 0.),
            (top, bevel),
        ];
        let mut rings = [[0; 20]; 4];
        for (j, (z, inset)) in tiers.into_iter().enumerate() {
            for corner in 0..4 {
                let cx = x + if corner == 0 || corner == 3 {
                    w / 2. - radius
                } else {
                    radius - w / 2.
                };
                let cy = y + if corner < 2 {
                    h / 2. - radius
                } else {
                    radius - h / 2.
                };
                for step in 0..5 {
                    let t = (corner as f32 + step as f32 / 4.) * std::f32::consts::FRAC_PI_2;
                    let px = cx + (radius - inset) * t.cos();
                    let py = cy + (radius - inset) * t.sin();
                    let tex = if j == 3 { face } else { edge };
                    // Map the entire inset face to its atlas rectangle. Keep
                    // the bevel separate so it cannot sample adjacent tiles.
                    let uv = tex.uv(
                        (px - x) / (w - 2. * inset) + 0.5,
                        (py - y) / (h - 2. * inset) + 0.5,
                        self.donor,
                    );
                    rings[j][corner * 5 + step] = self.vertex([px, py, z], uv);
                }
            }
        }
        let face_ring = rings[3];
        for (i, &v) in face_ring.iter().enumerate() {
            rings[3][i] = self.vertex_from_edge(v, edge.uv(0.5, 0.5, self.donor));
        }
        for j in 0..3 {
            for i in 0..points {
                let next = (i + 1) % points;
                let [a, b, c, d] = [
                    rings[j][i],
                    rings[j][next],
                    rings[j + 1][next],
                    rings[j + 1][i],
                ];
                self.indices.extend([a, b, c, a, c, d]);
            }
        }
        rings[3] = face_ring;
        for ring in [0, 3] {
            for i in 1..points - 1 {
                let [a, b, c] = [rings[ring][0], rings[ring][i], rings[ring][i + 1]];
                self.indices
                    .extend(if ring == 0 { [a, c, b] } else { [a, b, c] });
            }
        }
    }

    fn key(&mut self, x: f32, y: f32, w: f32, h: f32, material: Material) {
        self.rounded(
            x,
            y,
            w,
            h,
            0.001,
            0.003,
            0.006,
            0.0006,
            Material::Black,
            material,
        );
    }

    fn finish(self) -> NativeMeshGeometry {
        let weights = vec![[255, 0, 0, 0]; self.positions.len()];
        NativeMeshGeometry {
            positions: self.positions,
            attributes: vec![
                NativeVertexAttribute {
                    semantic: VertexSemantic::TextureCoordinate(0),
                    original_format: VERTEX_FORMAT_FLOAT2,
                    values: NativeVertexAttributeValues::Float2(self.uv),
                },
                NativeVertexAttribute {
                    semantic: VertexSemantic::BlendWeight(0),
                    original_format: VERTEX_FORMAT_UBYTE4,
                    values: NativeVertexAttributeValues::UnsignedByte4(weights),
                },
                NativeVertexAttribute {
                    semantic: VertexSemantic::BlendIndices(0),
                    original_format: VERTEX_FORMAT_UBYTE4,
                    values: NativeVertexAttributeValues::UnsignedByte4(self.joints),
                },
            ],
            draws: vec![DrawIndexedParameters {
                primitive_type: PRIMITIVE_TYPE_TRIANGLE_LIST,
                base_vertex_index: 0,
                start_index: 0,
                index_count: self.indices.len() as u32,
            }],
            indices: self.indices,
            position_format: VERTEX_FORMAT_SHORT4N,
        }
    }
}

pub fn geometry(donor: bool) -> NativeMeshGeometry {
    use Material::*;
    let mut mesh = Mesh {
        donor,
        ..Mesh::default()
    };
    // 130 x 59 x 22 mm closed, with the trackball and four surrounding keys.
    mesh.rounded(
        0., 0., 0.130, 0.059, 0.017, -0.014, 0.002, 0.003, Rubber, Shell,
    );
    mesh.rounded(
        0.,
        0.,
        0.127,
        0.056,
        0.015,
        0.001,
        0.004,
        0.001,
        Bevel,
        if donor { SkateBody } else { Metal },
    );
    if !donor {
        mesh.rounded(
            0., 0., 0.085, 0.047, 0.003, 0.003, 0.005, 0.0005, Black, Keys,
        );
        mesh.rounded(
            0.051, 0., 0.012, 0.012, 0.006, 0.004, 0.009, 0.0017, Bevel, Pearl,
        );
        mesh.rounded(
            -0.050, 0., 0.014, 0.014, 0.0065, 0.004, 0.007, 0.0015, Bevel, Rubber,
        );
        mesh.key(-0.050, 0., 0.011, 0.003, Shell);
        mesh.key(-0.050, 0., 0.003, 0.011, Shell);
        for (x, color) in [(-0.049, Black), (0.049, Shell)] {
            mesh.key(x, 0.014, 0.010, 0.0055, color);
            mesh.key(
                x,
                -0.014,
                0.010,
                0.0055,
                if x > 0. { Accent } else { color },
            );
        }
    }
    mesh.rounded(
        -0.044, 0.011, 0.011, 0.011, 0.004, -0.015, -0.011, 0.001, Bevel, Black,
    );
    mesh.rounded(
        -0.033, 0.011, 0.004, 0.004, 0.0015, -0.015, -0.013, 0.0007, Shell, Pearl,
    );
    mesh.rounded(
        0., 0.016, 0.014, 0.014, 0.006, 0.004, 0.010, 0.001, Bevel, Metal,
    );

    mesh.joint = 1;
    mesh.rounded(
        0.,
        0.032,
        0.088,
        0.049,
        0.006,
        0.0055,
        0.011,
        0.0016,
        Shell,
        if donor { SkateBezel } else { Metal },
    );
    if !donor {
        mesh.rounded(
            0., 0.032, 0.080, 0.041, 0.003, 0.010, 0.012, 0.0005, Black, Black,
        );
    }
    mesh.rounded(
        0., 0.032, 0.069, 0.033, 0.0008, 0.0115, 0.0124, 0.0003, Black, Display,
    );
    mesh.finish()
}

pub(crate) fn hair(
    style: skate2_core::stilwater::Style,
    pack: &skate2_core::stilwater::Pack,
    uv: &[[f32; 2]],
    palette: &super::CharacterPalette,
) -> NativeMeshGeometry {
    use super::stilwater::fit;
    let face = fit::Face::new(palette);
    let mut mesh = Mesh::default();
    let mut weights = Vec::new();
    let amount = if pack.has_hair(1, style.hair) {
        (((i32::from(style.length) + 4) % 9) - 4) as f32 * 0.1
    } else {
        0.
    };
    let styles = if style.hat { &pack.hat } else { &pack.hair };
    let waist = (style.wear[19] != 0).then(|| fit::Waist::new(palette));
    let mut slots = vec![(style.hair, styles), (style.beard, &pack.beard)];
    slots.extend(style.wear.into_iter().zip(&pack.wear));
    for (piece, (slot, items)) in slots.into_iter().enumerate() {
        let Some(source) = items.get(usize::from(slot).wrapping_sub(1)) else {
            continue;
        };
        let offset = mesh.positions.len() as u32;
        let mut center = [0f32; 3];
        let anchor = if (4..21).contains(&piece) {
            let mut lo = [f32::INFINITY; 3];
            let mut hi = [f32::NEG_INFINITY; 3];
            for p in &source.vertices {
                for i in 0..3 {
                    lo[i] = lo[i].min(p[i]);
                    hi[i] = hi[i].max(p[i]);
                }
            }
            center = std::array::from_fn(|i| (hi[i] + lo[i]) * 0.5);
            let site = piece - 2;
            let span = hi[1] - lo[1];
            if (site < 8 || site == 11) && span > 0.010 {
                center[1] = hi[1] - 0.003;
            }
            if matches!(site, 10 | 12..=17) && span > 0.010 {
                center[1] += match site {
                    15 | 16 => -0.0025,
                    10 | 12 => 0.003,
                    _ => 0.0025,
                };
                center[2] -= if matches!(site, 15 | 16) {
                    0.004
                } else {
                    0.0018
                };
            }
            Some(face.site(piece - 2))
        } else {
            None
        };
        for &[x, y, z, a, b, c] in &source.vertices {
            let vertex = match piece {
                0 => face.hair(
                    slot,
                    style.hat,
                    [x + amount * a, y + amount * b, z + amount * c],
                ),
                1 => face.beard(slot, [x, y, z]),
                2 => fit::hat([x, y, z], &face),
                3 => fit::coat([x, y, z], palette),
                21 => waist.as_ref().unwrap().place([x, y, z]),
                _ => {
                    let mut v = anchor.expect("piercing anchor");
                    let scale = if matches!(piece, 12 | 14 | 15..=19) {
                        0.88
                    } else {
                        1.
                    };
                    v.p[0] -= (x - center[0]) * scale;
                    v.p[1] += (y - center[1]) * scale;
                    v.p[2] += (z - center[2]) * scale;
                    v
                }
            };
            let t = if piece < 2 {
                uv[mesh.positions.len()]
            } else if piece < 4 {
                let tile = if piece == 2 {
                    [0, 1, 5][(c as usize).min(2)]
                } else {
                    2 + c as usize
                };
                [
                    0.5 + (tile % 2) as f32 * 0.25 + (a * 255. + 0.5) / 1024.,
                    (tile / 2) as f32 * 0.25 + (b * 255. + 0.5) / 1024.,
                ]
            } else if piece == 21 {
                [
                    (if c > 0.5 { 256.5 } else { 0.5 } + a * 255.) / 1024.,
                    (512.5 + b * 255.) / 1024.,
                ]
            } else {
                [(998.5 + piece as f32) / 1024., 1023.5 / 1024.]
            };
            mesh.vertex(vertex.p, t);
            *mesh.joints.last_mut().unwrap() = vertex.bones;
            weights.push(vertex.weights);
        }
        mesh.indices
            .extend(source.indices.iter().map(|i| offset + i));
    }
    let mut geo = mesh.finish();
    for a in &mut geo.attributes {
        if a.semantic == VertexSemantic::BlendWeight(0) {
            a.values = NativeVertexAttributeValues::UnsignedByte4(std::mem::take(&mut weights));
        }
    }
    // UV1 carries an octahedral normal, offset to mark the fitted shader.
    let mut normals = vec![[0f32; 3]; geo.positions.len()];
    for tri in geo.indices.chunks_exact(3) {
        let [a, b, c] = std::array::from_fn(|j| geo.positions[tri[j] as usize]);
        let u: [f32; 3] = std::array::from_fn(|i| b[i] - a[i]);
        let v: [f32; 3] = std::array::from_fn(|i| c[i] - a[i]);
        let n = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        for &j in tri {
            let t = &mut normals[j as usize];
            let sign = if t[0] * n[0] + t[1] * n[1] + t[2] * n[2] < 0. {
                -1.
            } else {
                1.
            };
            for i in 0..3 {
                t[i] += sign * n[i];
            }
        }
    }
    let coords = normals
        .into_iter()
        .map(|[x, y, z]| {
            let k = (x.abs() + y.abs() + z.abs()).max(1e-15);
            if z < 0. {
                [
                    -16. + (1. - y.abs() / k) * x.signum(),
                    (1. - x.abs() / k) * y.signum(),
                ]
            } else {
                [x / k - 16., y / k]
            }
        })
        .collect();
    geo.attributes.push(NativeVertexAttribute {
        semantic: VertexSemantic::TextureCoordinate(1),
        original_format: VERTEX_FORMAT_FLOAT2,
        values: NativeVertexAttributeValues::Float2(coords),
    });
    geo
}
