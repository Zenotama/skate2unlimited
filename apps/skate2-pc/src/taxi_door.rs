//! The sedan exports the rear doors in the chassis and glass triangle
//! lists. Split only those two known LOD0 geometries, retaining all
//! original vertex streams, skin weights, indices and material bindings.
use skate2_formats::render::NativeMeshGeometry;

pub(super) fn split(mesh: &NativeMeshGeometry) -> Option<[NativeMeshGeometry; 3]> {
    let [draw] = mesh.draws.as_slice() else {
        return None;
    };
    if !matches!(
        (mesh.positions.len(), mesh.indices.len()),
        (2776, 10344) | (72, 168)
    ) || draw.primitive_type != 4
        || draw.base_vertex_index != 0
        || draw.start_index != 0
        || draw.index_count as usize != mesh.indices.len()
    {
        return None;
    }
    let mut pieces = std::array::from_fn(|_| {
        let mut g = mesh.clone();
        g.indices.clear();
        g
    });
    for tri in mesh.indices.chunks_exact(3) {
        let mut center = [0.; 3];
        let mut outer = true;
        for &idx in tri {
            let p = mesh.positions.get(idx as usize)?;
            outer &= p[0].abs() > 0.55;
            for i in 0..3 {
                center[i] += p[i] / 3.;
            }
        }
        let [x, y, z] = center;
        // Sill, rear wheel arch, C pillar, then the sloping window frame.
        let back = -0.93 - (y - 0.27).clamp(0., 0.68) * 0.35 + (y - 0.99).max(0.) * 0.55;
        let front = -0.124 - 0.24 * (y - 0.9).max(0.);
        let part = if outer
            && x.abs() > 0.86 - (y - 0.92).max(0.) * 0.63
            && (0.272..1.342).contains(&y)
            && (back..front).contains(&z)
        {
            if x < 0. { 1 } else { 2 }
        } else {
            0
        };
        pieces[part].indices.extend_from_slice(tri);
    }
    for piece in &mut pieces {
        if piece.indices.is_empty() {
            return None;
        }
        piece.draws[0].index_count = piece.indices.len().try_into().ok()?;
    }
    Some(pieces)
}

// Postmultiply the palette by T(hinge) Ry(angle) T(-hinge). The same
// transform on both glass and steel keeps the window in the frame.
pub(super) fn pivot(rows: &mut [[f32; 4]], angle: f32) {
    let (s, c) = angle.sin_cos();
    let hinge = -angle.signum() * 0.96;
    for row in rows {
        let (x, z) = (row[0], row[2]);
        row[0] = x * c - z * s;
        row[2] = x * s + z * c;
        row[3] += (x - row[0]) * hinge - (z - row[2]) * 0.124;
    }
}
