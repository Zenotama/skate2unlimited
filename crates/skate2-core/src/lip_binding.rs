//! One barycentric skin sample drives every vertex of a rigid lip fitting.
use super::{
    NativeVertexAttributeValues as V, PresentationArena, PresentationMesh, SkinPoint,
    VertexSemantic as S,
};
pub(super) struct LipBinding {
    bones: Vec<(String, [f32; 16])>,
    weights: [u8; 4],
}
impl LipBinding {
    pub(super) fn sample(
        point: &SkinPoint,
        mesh: &PresentationMesh,
        arena: &PresentationArena,
    ) -> Option<Self> {
        let index = arena.meshes.iter().position(|m| std::ptr::eq(m, mesh))?;
        let model = arena
            .models
            .iter()
            .find(|m| m.meshes.iter().any(|link| link.mesh_index == index))?;
        let bytes = |semantic| {
            mesh.geometry
                .attributes
                .iter()
                .find_map(|a| match &a.values {
                    V::UnsignedByte4(v) if a.semantic == semantic => Some(v),
                    _ => None,
                })
        };
        let ids = bytes(S::BlendIndices(0))?;
        let values = bytes(S::BlendWeight(0))?;
        let mut sums = std::collections::BTreeMap::new();
        for (i, amount) in point.vertices.into_iter().zip(point.weights) {
            let w = values.get(i)?;
            let mut left = 255u8;
            for (slot, id) in ids.get(i)?.iter().enumerate() {
                let weight = if slot == 3 { left } else { w[slot].min(left) };
                left -= weight;
                if weight == 0 || amount <= 0. {
                    continue;
                }
                let bone = usize::from(*mesh.skin_palette.get(usize::from(*id))?);
                *sums.entry(bone).or_insert(0f32) += amount * f32::from(weight);
            }
        }
        let mut sorted: Vec<_> = sums.into_iter().collect();
        sorted.sort_by(|a, b| b.1.total_cmp(&a.1));
        sorted.truncate(4);
        let total = sorted.iter().map(|x| x.1).sum::<f32>();
        if total <= 0. {
            return None;
        }
        let mut bones = Vec::new();
        let mut weights = [0; 4];
        let mut remaining = 255u8;
        for (i, (bone, weight)) in sorted.into_iter().enumerate() {
            bones.push((
                model.bone_names.get(bone)?.clone(),
                *model.inverse_bind_pose.get(bone)?,
            ));
            weights[i] = ((255. * weight / total).floor() as u8).min(remaining);
            remaining -= weights[i];
        }
        weights[0] += remaining;
        Some(Self { bones, weights })
    }
    pub(super) fn apply(&self, arena: &mut PresentationArena) {
        let count = self.bones.len() as u16;
        if std::env::var_os("SKATE2_DIAGNOSTIC_JEWELRY").is_some() {
            eprintln!(
                "lip attachment {:?} {:?}",
                self.bones.iter().map(|b| &b.0).collect::<Vec<_>>(),
                self.weights
            );
        }
        for model in &mut arena.models {
            model.named_bone_count = count;
            model.total_bone_count = count;
            (model.bone_names, model.inverse_bind_pose) = self.bones.iter().cloned().unzip();
        }
        for mesh in &mut arena.meshes {
            mesh.skin_palette = (0..count).collect();
            for a in &mut mesh.geometry.attributes {
                if let V::UnsignedByte4(v) = &mut a.values {
                    match a.semantic {
                        S::BlendWeight(0) => v.fill(self.weights),
                        S::BlendIndices(0) => v.fill(std::array::from_fn(|i| {
                            if i < self.bones.len() { i as u8 } else { 0 }
                        })),
                        _ => {}
                    }
                }
            }
        }
    }
}
