use super::p5::{T208, f648, f674, index, invalid, range};
use super::{T076, T077, Version, f468, f470};
use std::io::{Read, Seek};

#[derive(Debug)]
pub(crate) struct T088 {
    pub warps: Vec<Option<[f32; 6]>>,
    pub rotations: Vec<Option<[f32; 6]>>,
    pub meshes: Vec<Option<[f32; 6]>>,
    pub geometry_warps: Vec<bool>,
    pub geometry_rotations: Vec<bool>,
    pub geometry_meshes: Vec<bool>,
    pub affected_meshes: Vec<bool>,
}

pub(super) fn read<R: Read + Seek>(
    r: &mut R,
    moc: &T076,
    morphs: &T208,
    len: u64,
) -> Result<T088, T077> {
    let mut planes = Vec::new();
    for slot in 108..114 {
        let count = if slot < 111 {
            moc.counts.f304()
        } else {
            moc.counts.f306()
        };
        planes.push(f468(
            r,
            &moc.offsets,
            slot,
            "BlendShape dependency color plane",
            count as usize,
            len,
        )?);
    }
    let rotation_indices = if morphs.rotations.iter().any(|b| !b.is_empty()) {
        Some([
            f470(
                r,
                &moc.offsets,
                139,
                "Rotation multiply indices",
                moc.rotation_deformer_keyforms.opacities.len(),
                len,
            )?,
            f470(
                r,
                &moc.offsets,
                140,
                "Rotation screen indices",
                moc.rotation_deformer_keyforms.opacities.len(),
                len,
            )?,
        ])
    } else {
        None
    };
    let mut rotation_geometry = vec![false; morphs.rotations.len()];
    let mut rotation_effect = vec![false; morphs.rotations.len()];
    let k = &moc.rotation_deformer_keyforms;
    for (owner, bindings) in morphs.rotations.iter().enumerate() {
        for binding in bindings {
            for &row in &binding.target_rows {
                let geometry =
                    k.origin_x[row] != 0.0 || k.origin_y[row] != 0.0 || k.scales[row] != 0.0;
                rotation_geometry[owner] |= geometry;
                rotation_effect[owner] |= geometry || k.opacities[row] != 0.0;
                let indices = rotation_indices
                    .as_ref()
                    .expect("Rotation morph color indices");
                for channel in 0..6 {
                    let value = planes[channel][index(
                        indices[channel / 3][row],
                        planes[channel].len(),
                        "Rotation morph color",
                    )?];
                    if !value.is_finite() {
                        return Err(invalid(format!(
                            "Rotation BlendShape owner {owner} row {row} has nonfinite color delta"
                        )));
                    }
                    rotation_effect[owner] |= value != 0.0;
                }
            }
        }
    }
    let mut deformers = vec![false; moc.deformers.ids.len()];
    let mut geometry_deformers = vec![false; deformers.len()];
    let mut meshes = vec![false; moc.art_meshes.ids.len()];
    let mut geometry_meshes = vec![false; meshes.len()];
    let mut children = vec![Vec::new(); deformers.len()];
    let mut order = Vec::with_capacity(deformers.len());
    for (d, &parent) in moc.deformers.parent_deformer_indices.iter().enumerate() {
        if parent < 0 {
            order.push(d);
        } else {
            children[parent as usize].push(d);
        }
    }
    let mut visited = 0;
    while visited < order.len() {
        let d = order[visited];
        order.extend_from_slice(&children[d]);
        visited += 1;
        let parent = moc.deformers.parent_deformer_indices[d];
        let specific = moc.deformers.specific_sources_indices[d] as usize;
        let warp = moc.deformers.types[d] == 0 && !morphs.warps[specific].is_empty();
        let rotation = moc.deformers.types[d] == 1;
        geometry_deformers[d] = (parent >= 0 && geometry_deformers[parent as usize])
            || warp
            || (rotation && rotation_geometry[specific]);
        deformers[d] = (parent >= 0 && deformers[parent as usize])
            || warp
            || (rotation && rotation_effect[specific]);
    }
    if order.len() != deformers.len() {
        return Err(invalid(
            "BlendShape dependency deformer graph contains a cycle",
        ));
    }
    for (i, active) in meshes.iter_mut().enumerate() {
        let pd = moc.art_meshes.parent_deformer_indices[i];
        *active = !morphs.meshes[i].is_empty() || (pd >= 0 && deformers[pd as usize]);
        geometry_meshes[i] =
            !morphs.meshes[i].is_empty() || (pd >= 0 && geometry_deformers[pd as usize]);
    }
    let mut glue_neighbors = vec![Vec::new(); meshes.len()];
    for (&a, &b) in moc
        .glue
        .art_mesh_indices_a
        .iter()
        .zip(&moc.glue.art_mesh_indices_b)
    {
        glue_neighbors[a as usize].push(b as usize);
        glue_neighbors[b as usize].push(a as usize);
    }
    let mut mesh_order: Vec<_> = meshes
        .iter()
        .enumerate()
        .filter_map(|(i, &active)| active.then_some(i))
        .collect();
    let mut visited = 0;
    while visited < mesh_order.len() {
        let mesh = mesh_order[visited];
        visited += 1;
        for &neighbor in &glue_neighbors[mesh] {
            if !meshes[neighbor] {
                meshes[neighbor] = true;
                mesh_order.push(neighbor);
            }
        }
    }
    let mut geometry_mesh_order: Vec<_> = geometry_meshes
        .iter()
        .enumerate()
        .filter_map(|(i, &active)| active.then_some(i))
        .collect();
    let mut visited = 0;
    while visited < geometry_mesh_order.len() {
        let mesh = geometry_mesh_order[visited];
        visited += 1;
        for &neighbor in &glue_neighbors[mesh] {
            if !geometry_meshes[neighbor] {
                geometry_meshes[neighbor] = true;
                geometry_mesh_order.push(neighbor);
            }
        }
    }
    for (i, &active) in meshes.iter().enumerate() {
        let parent = moc.art_meshes.parent_deformer_indices[i];
        if active && parent >= 0 {
            deformers[parent as usize] = true;
        }
        if geometry_meshes[i] && parent >= 0 {
            geometry_deformers[parent as usize] = true;
        }
    }
    for &d in order.iter().rev() {
        let parent = moc.deformers.parent_deformer_indices[d];
        if deformers[d] && parent >= 0 {
            deformers[parent as usize] = true;
        }
        if geometry_deformers[d] && parent >= 0 {
            geometry_deformers[parent as usize] = true;
        }
    }
    let mut active_warps = vec![false; morphs.warps.len()];
    let mut active_rotations = vec![false; morphs.rotations.len()];
    let mut geometry_warps = vec![false; morphs.warps.len()];
    let mut geometry_rotations = vec![false; morphs.rotations.len()];
    for (d, &active) in deformers.iter().enumerate() {
        if active {
            let specific = moc.deformers.specific_sources_indices[d] as usize;
            match moc.deformers.types[d] {
                0 => active_warps[specific] = true,
                1 => active_rotations[specific] = true,
                _ => {
                    return Err(invalid(
                        "BlendShape dependency has an unsupported deformer type",
                    ));
                }
            }
        }
    }
    for (d, &active) in geometry_deformers.iter().enumerate() {
        if active {
            let specific = moc.deformers.specific_sources_indices[d] as usize;
            match moc.deformers.types[d] {
                0 => geometry_warps[specific] = true,
                1 => geometry_rotations[specific] = true,
                _ => {
                    return Err(invalid(
                        "BlendShape geometry dependency has an unsupported deformer type",
                    ));
                }
            }
        }
    }
    for (owner, bindings) in morphs.rotations.iter().enumerate() {
        active_rotations[owner] |= !bindings.is_empty();
    }
    let mut result = T088 {
        warps: vec![None; moc.warp_deformer_keyforms.opacities.len()],
        rotations: vec![None; moc.rotation_deformer_keyforms.opacities.len()],
        meshes: vec![None; moc.art_mesh_keyforms.opacities.len()],
        geometry_warps: vec![false; moc.warp_deformer_keyforms.opacities.len()],
        geometry_rotations: vec![false; moc.rotation_deformer_keyforms.opacities.len()],
        geometry_meshes: vec![false; moc.art_mesh_keyforms.opacities.len()],
        affected_meshes: meshes.clone(),
    };
    for (family, begins, counts, bindings, output, geometry_output, geometry_active) in [
        (
            0,
            &moc.warp_deformers.keyform_sources_begin,
            &moc.warp_deformers.keyform_sources_count,
            &morphs.warps,
            &mut result.warps,
            &mut result.geometry_warps,
            &geometry_warps,
        ),
        (
            1,
            &moc.rotation_deformers.keyform_sources_begin,
            &moc.rotation_deformers.keyform_sources_count,
            &morphs.rotations,
            &mut result.rotations,
            &mut result.geometry_rotations,
            &geometry_rotations,
        ),
        (
            2,
            &moc.art_meshes.keyform_sources_begin,
            &moc.art_meshes.keyform_sources_count,
            &morphs.meshes,
            &mut result.meshes,
            &mut result.geometry_meshes,
            &geometry_meshes,
        ),
    ] {
        let active = match family {
            0 => &active_warps,
            1 => &active_rotations,
            _ => &meshes,
        };
        if !active.iter().any(|&a| a) {
            continue;
        }
        let owned_indices = if family != 1 && moc.header.version >= Version::V5_00 {
            Some([
                f470(
                    r,
                    &moc.offsets,
                    137 + family as usize * 2,
                    "BlendShape multiply indices",
                    output.len(),
                    len,
                )?,
                f470(
                    r,
                    &moc.offsets,
                    138 + family as usize * 2,
                    "BlendShape screen indices",
                    output.len(),
                    len,
                )?,
            ])
        } else {
            None
        };
        let indices = if family == 1 {
            rotation_indices.as_ref()
        } else {
            owned_indices.as_ref()
        };
        let legacy = if indices.is_none() {
            f470(
                r,
                &moc.offsets,
                105 + family as usize,
                "ordinary color begin",
                begins.len(),
                len,
            )?
        } else {
            Vec::new()
        };
        for owner in 0..begins.len() {
            if !active[owner] {
                continue;
            }
            let ordinary = range(
                begins[owner],
                counts[owner],
                output.len(),
                "color dependency ordinary forms",
            )?;
            if ordinary.is_empty() {
                return Err(invalid("BlendShape color dependency has no ordinary base"));
            }
            if bindings[owner].is_empty() {
                let opacities = match family {
                    0 => &moc.warp_deformer_keyforms.opacities,
                    1 => &moc.rotation_deformer_keyforms.opacities,
                    _ => &moc.art_mesh_keyforms.opacities,
                };
                if opacities[ordinary.clone()].iter().any(|v| !v.is_finite()) {
                    return Err(invalid(
                        "BlendShape dependency ordinary opacity is not finite",
                    ));
                }
                if family == 1 {
                    f674(moc, ordinary.clone())?;
                    if moc.rotation_deformer_keyforms.angles[ordinary.clone()]
                        .iter()
                        .any(|v| !v.is_finite())
                    {
                        return Err(invalid(
                            "BlendShape dependency ordinary rotation angle is not finite",
                        ));
                    }
                } else if geometry_active[owner] {
                    f648(
                        moc,
                        if family == 0 { 125 } else { 128 },
                        owner,
                        ordinary.clone(),
                        false,
                    )?;
                }
            }
            for (offset, row) in ordinary.enumerate() {
                geometry_output[row] = geometry_active[owner];
                let mut rgb = [0.0; 6];
                for channel in 0..6 {
                    let color_index = if let Some(indices) = &indices {
                        indices[channel / 3][row]
                    } else {
                        legacy[owner]
                            .checked_add(offset as i32)
                            .ok_or_else(|| invalid("ordinary color index overflow"))?
                    };
                    rgb[channel] = planes[channel][index(
                        color_index,
                        planes[channel].len(),
                        "ordinary dependency color",
                    )?];
                }
                if rgb.iter().any(|v| !v.is_finite()) {
                    return Err(invalid(
                        "ordinary BlendShape dependency color is not finite",
                    ));
                }
                output[row] = Some(rgb);
            }
            for binding in &bindings[owner] {
                for row in binding.form_rows.clone() {
                    let mut rgb = [0.0; 6];
                    if let Some(indices) = &indices {
                        for channel in 0..6 {
                            rgb[channel] = planes[channel][index(
                                indices[channel / 3][row],
                                planes[channel].len(),
                                "morph color",
                            )?];
                        }
                    }
                    if rgb.iter().any(|v| !v.is_finite())
                        || (binding.target_rows.binary_search(&row).is_err()
                            && rgb.iter().any(|&v| v != 0.0))
                    {
                        return Err(invalid(format!(
                            "BlendShape family {family} owner {owner} row {row} has invalid color delta"
                        )));
                    }
                    output[row] = Some(rgb);
                }
            }
        }
    }
    Ok(result)
}
