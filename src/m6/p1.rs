use super::*;

pub(super) fn f524(moc: &T076) -> Vec<f32> {
    let parents = &moc.deformers.parent_deformer_indices;
    let mut factors = vec![1.0; parents.len()];
    let ppu = moc.canvas.pixels_per_unit;
    if (1.0 / ppu - 1.0).abs() > 1e-6 {
        let mut warp_children = vec![Vec::new(); parents.len()];
        let mut pending = Vec::new();
        for (i, &parent) in parents.iter().enumerate() {
            if parent < 0 {
                pending.push(i);
            } else if moc.deformers.types[parent as usize] == 0 {
                warp_children[parent as usize].push(i);
            }
        }
        while let Some(i) = pending.pop() {
            match moc.deformers.types[i] {
                0 => pending.extend_from_slice(&warp_children[i]),
                1 => factors[i] = ppu,
                _ => (),
            }
        }
    }
    factors
}

pub(super) const K077: &str = "1970-01-01T00:00:00Z";
pub(super) const K034: usize = 300_000;
pub(super) const K035: usize = 400_000;

pub(super) fn f002(deformers: &[T017], deformer_idx: i32) -> f32 {
    if deformer_idx < 0 {
        return 0.0;
    }
    match &deformers[deformer_idx as usize] {
        T017::Warp { .. } => 0.0,
        T017::Rotation {
            angle_rad,
            parent_idx,
            ..
        } => *angle_rad + f002(deformers, *parent_idx),
    }
}

pub(super) fn f003(deformers: &[T017], deformer_idx: i32) -> f32 {
    if deformer_idx < 0 {
        return 1.0;
    }
    match &deformers[deformer_idx as usize] {
        T017::Warp { .. } => 1.0,
        T017::Rotation {
            scale, parent_idx, ..
        } => *scale * f003(deformers, *parent_idx),
    }
}

pub(super) fn f585(raw_keys: &[f32]) -> Vec<usize> {
    let mut indices: Vec<_> = (0..raw_keys.len()).collect();
    indices.sort_by(|&a, &b| {
        raw_keys[a]
            .partial_cmp(&raw_keys[b])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    indices
}

pub(super) const K079: f32 = 0.01;

pub(super) fn f186(
    moc: &T076,
    parameter_default_overrides: &HashMap<String, f32>,
    index: usize,
) -> f32 {
    parameter_default_overrides
        .get(&moc.parameters.ids[index])
        .copied()
        .unwrap_or(moc.parameters.default_values[index])
        .clamp(
            moc.parameters.min_values[index],
            moc.parameters.max_values[index],
        )
}

pub(super) fn raw_binding_keys(moc: &T076, binding: usize) -> &[f32] {
    let begin = moc.parameter_bindings.keys_sources_begin[binding] as usize;
    let count = moc.parameter_bindings.keys_sources_count[binding] as usize;
    moc.keys
        .get(begin..begin.saturating_add(count))
        .unwrap_or_default()
}

pub(super) fn f305(moc: &T076, kb_idx: i32, target_len: usize) -> Vec<usize> {
    if kb_idx < 0 {
        return (0..target_len).collect();
    }

    let kb = kb_idx as usize;
    if kb
        >= moc
            .keyform_bindings
            .parameter_binding_index_sources_begin
            .len()
    {
        return (0..target_len).collect();
    }

    let pbi_begin = moc.keyform_bindings.parameter_binding_index_sources_begin[kb] as usize;
    let pbi_count = moc.keyform_bindings.parameter_binding_index_sources_count[kb] as usize;

    let mut key_counts = Vec::with_capacity(pbi_count);
    let mut sort_perms = Vec::with_capacity(pbi_count);
    for offset in 0..pbi_count {
        let pbi_pos = pbi_begin + offset;
        if pbi_pos >= moc.parameter_binding_indices.len() {
            break;
        }
        let pb_idx = moc.parameter_binding_indices[pbi_pos] as usize;
        if pb_idx >= moc.parameter_bindings.keys_sources_begin.len() {
            continue;
        }
        let raw_keys = raw_binding_keys(moc, pb_idx);
        if raw_keys.is_empty() {
            continue;
        }

        sort_perms.push(f585(raw_keys));
        key_counts.push(raw_keys.len());
    }

    if key_counts.is_empty() {
        return (0..target_len).collect();
    }

    let total: usize = key_counts.iter().product();
    let mut out = Vec::with_capacity(total.min(target_len));
    for kf in 0..total.min(target_len) {
        let mut rem = kf;
        let mut old_kf = 0usize;
        let mut stride = 1usize;
        for dim in 0..key_counts.len() {
            let new_ki = rem % key_counts[dim];
            rem /= key_counts[dim];
            let old_ki = sort_perms[dim][new_ki];
            old_kf += old_ki * stride;
            stride *= key_counts[dim];
        }
        out.push(old_kf);
    }

    if out.len() < target_len {
        out.extend(out.len()..target_len);
    }
    out
}

pub(super) fn f654(moc: &T076, pb_to_param: &[i32]) -> Result<(), T024> {
    for (i, &kb_idx) in moc.art_meshes.keyform_binding_indices.iter().enumerate() {
        f653(
            moc,
            pb_to_param,
            format!("CArtMeshSource:{}", moc.art_meshes.ids[i]),
            kb_idx,
            moc.art_meshes.keyform_sources_count[i],
        )?;
    }

    for (i, &kb_idx) in moc.deformers.keyform_binding_indices.iter().enumerate() {
        let spec_idx = moc.deformers.specific_sources_indices[i] as usize;
        let keyform_count = match moc.deformers.types[i] {
            0 => moc
                .warp_deformers
                .keyform_sources_count
                .get(spec_idx)
                .copied()
                .unwrap_or(-1),
            1 => moc
                .rotation_deformers
                .keyform_sources_count
                .get(spec_idx)
                .copied()
                .unwrap_or(-1),
            _ => 0,
        };
        f653(
            moc,
            pb_to_param,
            format!("CDeformerSource:{}", moc.deformers.ids[i]),
            kb_idx,
            keyform_count,
        )?;
    }

    for (i, &kb_idx) in moc.parts.keyform_binding_indices.iter().enumerate() {
        f653(
            moc,
            pb_to_param,
            format!("CPartSource:{}", moc.parts.ids[i]),
            kb_idx,
            moc.parts.keyform_sources_count[i],
        )?;
    }

    for (i, &kb_idx) in moc.glue.keyform_binding_indices.iter().enumerate() {
        f653(
            moc,
            pb_to_param,
            format!("CGlueSource:{}", moc.glue.ids[i]),
            kb_idx,
            moc.glue.keyform_sources_count[i],
        )?;
    }

    Ok(())
}

pub(super) fn f653(
    moc: &T076,
    pb_to_param: &[i32],
    owner: String,
    kb_idx: i32,
    keyform_count: i32,
) -> Result<(), T024> {
    let keyform_count = keyform_count.max(0) as usize;
    if kb_idx < 0 {
        if keyform_count > 1 {
            return Err(T024::KeyformGridCartesianCellCount {
                owner,
                binding_index: kb_idx,
                keyform_count,
                cartesian_count: 1,
            });
        }
        return Ok(());
    }

    let kb = kb_idx as usize;
    let Some((&pbi_begin, &pbi_count)) = moc
        .keyform_bindings
        .parameter_binding_index_sources_begin
        .get(kb)
        .zip(
            moc.keyform_bindings
                .parameter_binding_index_sources_count
                .get(kb),
        )
    else {
        return Err(T024::KeyformGridBindingRange {
            owner,
            binding_index: kb_idx,
            begin: kb_idx,
            end: kb_idx + 1,
            len: moc
                .keyform_bindings
                .parameter_binding_index_sources_begin
                .len(),
        });
    };

    if pbi_count <= 0 {
        if keyform_count <= 1 {
            return Ok(());
        }
        return Err(T024::KeyformGridEmptyBinding {
            owner,
            binding_index: kb_idx,
        });
    }
    let pbi_end =
        pbi_begin
            .checked_add(pbi_count)
            .ok_or_else(|| T024::KeyformGridBindingRange {
                owner: owner.clone(),
                binding_index: kb_idx,
                begin: pbi_begin,
                end: i32::MAX,
                len: moc.parameter_binding_indices.len(),
            })?;
    if pbi_begin < 0
        || pbi_end < pbi_begin
        || pbi_end as usize > moc.parameter_binding_indices.len()
    {
        return Err(T024::KeyformGridBindingRange {
            owner,
            binding_index: kb_idx,
            begin: pbi_begin,
            end: pbi_end,
            len: moc.parameter_binding_indices.len(),
        });
    }

    let mut parameter_axes = HashSet::new();
    let mut key_counts = Vec::with_capacity(pbi_count as usize);
    for pbi_pos in pbi_begin as usize..pbi_end as usize {
        let pb_idx = moc.parameter_binding_indices[pbi_pos];
        if pb_idx < 0 || pb_idx as usize >= moc.parameter_bindings.keys_sources_begin.len() {
            return Err(T024::KeyformGridParameterBindingIndex {
                owner,
                binding_index: kb_idx,
                parameter_binding_index: pb_idx,
                len: moc.parameter_bindings.keys_sources_begin.len(),
            });
        }
        let pb = pb_idx as usize;
        let param_idx = pb_to_param.get(pb).copied().unwrap_or(-1);
        if param_idx < 0 || param_idx as usize >= moc.parameters.ids.len() {
            return Err(T024::KeyformGridParameterBindingOwner {
                owner,
                parameter_binding_index: pb_idx,
            });
        }
        if !parameter_axes.insert(param_idx) {
            return Err(T024::KeyformGridDuplicateAxis {
                owner,
                binding_index: kb_idx,
                parameter_index: param_idx,
            });
        }

        let key_begin = moc.parameter_bindings.keys_sources_begin[pb];
        let key_count = moc.parameter_bindings.keys_sources_count[pb];
        let key_end = key_begin.checked_add(key_count).ok_or_else(|| {
            T024::KeyformGridParameterBindingRange {
                owner: owner.clone(),
                parameter_binding_index: pb_idx,
                begin: key_begin,
                end: i32::MAX,
                len: moc.keys.len(),
            }
        })?;
        if key_count <= 0
            || key_begin < 0
            || key_end < key_begin
            || key_end as usize > moc.keys.len()
        {
            return Err(T024::KeyformGridParameterBindingRange {
                owner,
                parameter_binding_index: pb_idx,
                begin: key_begin,
                end: key_end,
                len: moc.keys.len(),
            });
        }

        let keys = &moc.keys[key_begin as usize..key_end as usize];
        let mut seen_keys = Vec::with_capacity(keys.len());
        for (key_offset, &key) in keys.iter().enumerate() {
            if seen_keys.contains(&key) {
                return Err(T024::KeyformGridDuplicateKey {
                    owner,
                    parameter_binding_index: pb_idx,
                    key_index: key_offset,
                    value: key,
                });
            }
            seen_keys.push(key);
        }
        key_counts.push(keys.len());
    }

    let cartesian_count = key_counts
        .iter()
        .try_fold(1usize, |acc, count| acc.checked_mul(*count));
    let cartesian_count = cartesian_count.unwrap_or(usize::MAX);
    if cartesian_count != keyform_count {
        return Err(T024::KeyformGridCartesianCellCount {
            owner,
            binding_index: kb_idx,
            keyform_count,
            cartesian_count,
        });
    }

    let perm = f305(moc, kb_idx, keyform_count);
    f652(&owner, kb_idx, keyform_count, &perm)
}

pub(super) fn f652(
    owner: &str,
    binding_index: i32,
    keyform_count: usize,
    permutation: &[usize],
) -> Result<(), T024> {
    let mut seen = vec![false; keyform_count];
    for (cell_index, &raw_index) in permutation.iter().enumerate() {
        if raw_index >= keyform_count {
            return Err(T024::KeyformGridCellIndex {
                owner: owner.to_string(),
                binding_index,
                cell_index,
                raw_index,
                keyform_count,
            });
        }
        if seen[raw_index] {
            return Err(T024::KeyformGridDuplicateCell {
                owner: owner.to_string(),
                binding_index,
                raw_index,
            });
        }
        seen[raw_index] = true;
    }

    if let Some(raw_index) = seen.iter().position(|used| !*used) {
        return Err(T024::KeyformGridMissingCell {
            owner: owner.to_string(),
            binding_index,
            raw_index,
        });
    }
    Ok(())
}
pub(super) fn f679(moc: &T076) -> Result<(), T024> {
    for (i, &parent_part) in moc.parts.parent_part_indices.iter().enumerate() {
        f666(
            format!("CPartSource:{}", moc.parts.ids[i]),
            "parentPartIndices",
            parent_part,
            moc.parts.ids.len(),
        )?;
    }
    for (i, &parent_part) in moc.deformers.parent_part_indices.iter().enumerate() {
        f666(
            format!("CDeformerSource:{}", moc.deformers.ids[i]),
            "parentPartIndices",
            parent_part,
            moc.parts.ids.len(),
        )?;
    }
    for (i, &parent_deformer) in moc.deformers.parent_deformer_indices.iter().enumerate() {
        f666(
            format!("CDeformerSource:{}", moc.deformers.ids[i]),
            "parentDeformerIndices",
            parent_deformer,
            moc.deformers.ids.len(),
        )?;
    }
    for (i, &parent_part) in moc.art_meshes.parent_part_indices.iter().enumerate() {
        f666(
            format!("CArtMeshSource:{}", moc.art_meshes.ids[i]),
            "parentPartIndices",
            parent_part,
            moc.parts.ids.len(),
        )?;
    }
    for (i, &parent_deformer) in moc.art_meshes.parent_deformer_indices.iter().enumerate() {
        f666(
            format!("CArtMeshSource:{}", moc.art_meshes.ids[i]),
            "parentDeformerIndices",
            parent_deformer,
            moc.deformers.ids.len(),
        )?;
    }

    for i in 0..moc.art_meshes.ids.len() {
        let owner = format!("CArtMeshSource:{}", moc.art_meshes.ids[i]);
        let begin = moc.art_meshes.drawable_mask_sources_begin[i];
        let count = moc.art_meshes.drawable_mask_sources_count[i];
        f680(
            owner.clone(),
            "drawableMaskSources",
            begin,
            count,
            moc.drawable_masks.len(),
        )?;
        if count > 0 {
            for mask_pos in begin as usize..begin as usize + count as usize {
                f666(
                    owner.clone(),
                    "drawableMasks",
                    moc.drawable_masks[mask_pos],
                    moc.art_meshes.ids.len(),
                )?;
            }
        }
    }

    for i in 0..moc.glue.ids.len() {
        let owner = format!("CGlueSource:{}", moc.glue.ids[i]);
        let invalid_index = |field: &str, index, len| T024::SourceGraphInvalidIndex {
            owner: owner.clone(),
            field: field.to_string(),
            index,
            len,
        };
        let a = moc.glue.art_mesh_indices_a[i];
        let b = moc.glue.art_mesh_indices_b[i];
        let mesh_count = moc
            .art_meshes
            .ids
            .len()
            .min(moc.art_meshes.vertex_counts.len());
        for (field, mesh) in [("artMeshIndicesA", a), ("artMeshIndicesB", b)] {
            if mesh < 0 || mesh as usize >= mesh_count {
                return Err(invalid_index(field, mesh, mesh_count));
            }
        }
        let begin = moc.glue.glue_info_sources_begin[i];
        let count = moc.glue.glue_info_sources_count[i];
        f680(
            owner.clone(),
            "glueInfoWeights",
            begin,
            count,
            moc.glue_info.weights.len(),
        )?;
        f680(
            owner.clone(),
            "glueInfoPositionIndices",
            begin,
            count,
            moc.glue_info.position_indices.len(),
        )?;
        if count > 0 {
            let first = begin as usize;
            let vertices = &moc.glue_info.position_indices[first..first + count as usize];
            let limits =
                [a, b].map(|mesh| moc.art_meshes.vertex_counts[mesh as usize].max(0) as usize);
            crate::m3::f650(
                vertices,
                limits,
                || {
                    invalid_index(
                        "missing B endpoint in glueInfoPositionIndices",
                        count,
                        vertices.len(),
                    )
                },
                invalid_index,
            )?;
        }
    }

    if let Some((child, &parent)) = moc
        .deformers
        .parent_deformer_indices
        .iter()
        .enumerate()
        .find(|&(child, &parent)| parent >= 0 && parent as usize >= child)
    {
        f678(moc)?;
        return Err(T024::SourceGraphInvalidIndex {
            owner: format!("CDeformerSource:{}", moc.deformers.ids[child]),
            field: "parentDeformerIndices (editable project requires an earlier parent)".into(),
            index: parent,
            len: child,
        });
    }
    Ok(())
}

pub(super) fn f666(owner: String, field: &str, index: i32, len: usize) -> Result<(), T024> {
    if index < 0 {
        return Ok(());
    }
    if index as usize >= len {
        return Err(T024::SourceGraphInvalidIndex {
            owner,
            field: field.to_string(),
            index,
            len,
        });
    }
    Ok(())
}

pub(super) fn f680(
    owner: String,
    field: &str,
    begin: i32,
    count: i32,
    len: usize,
) -> Result<(), T024> {
    if count == 0 {
        return Ok(());
    }
    let end = begin
        .checked_add(count)
        .ok_or_else(|| T024::SourceGraphInvalidRange {
            owner: owner.clone(),
            field: field.to_string(),
            begin,
            end: i32::MAX,
            len,
        })?;
    if begin < 0 || count < 0 || end < begin || end as usize > len {
        return Err(T024::SourceGraphInvalidRange {
            owner,
            field: field.to_string(),
            begin,
            end,
            len,
        });
    }
    Ok(())
}

pub(super) fn f678(moc: &T076) -> Result<(), T024> {
    let mut state = vec![0u8; moc.deformers.ids.len()];
    for start in 0..moc.deformers.ids.len() {
        let mut current = start;
        let mut stack = Vec::new();
        loop {
            match state[current] {
                1 => return Err(T024::SourceGraphDeformerCycle { index: current }),
                2 => break,
                _ => {
                    state[current] = 1;
                    stack.push(current);
                }
            }
            let parent = moc.deformers.parent_deformer_indices[current];
            if parent < 0 {
                break;
            }
            current = parent as usize;
        }
        for index in stack {
            state[index] = 2;
        }
    }
    Ok(())
}

pub fn f637(document: &T036) -> Result<(), T024> {
    p16::validate(&(), document)
}
pub(super) fn f505(
    moc: &T076,
    pb_to_param: &[i32],
    parameter_default_overrides: &HashMap<String, f32>,
    kb_idx: i32,
    kf_begin: usize,
    kf_count: usize,
) -> usize {
    if kf_count == 0 {
        return kf_begin;
    }
    if kb_idx < 0 {
        return kf_begin + kf_count / 2;
    }

    let kb = kb_idx as usize;
    if kb
        >= moc
            .keyform_bindings
            .parameter_binding_index_sources_begin
            .len()
    {
        return kf_begin + kf_count / 2;
    }

    let pbi_begin = moc.keyform_bindings.parameter_binding_index_sources_begin[kb] as usize;
    let pbi_count = moc.keyform_bindings.parameter_binding_index_sources_count[kb] as usize;
    let mut selected_keys = Vec::with_capacity(pbi_count);

    for offset in 0..pbi_count {
        let pbi_pos = pbi_begin + offset;
        if pbi_pos >= moc.parameter_binding_indices.len() {
            break;
        }
        let pb_idx = moc.parameter_binding_indices[pbi_pos] as usize;
        if pb_idx >= moc.parameter_bindings.keys_sources_begin.len() {
            continue;
        }

        let raw_keys = raw_binding_keys(moc, pb_idx);
        if raw_keys.is_empty() {
            continue;
        }

        let perm = f585(raw_keys);

        let param_idx = pb_to_param.get(pb_idx).copied().unwrap_or(-1);
        let default_value = if param_idx >= 0 {
            f186(moc, parameter_default_overrides, param_idx as usize)
        } else {
            0.0
        };

        let default_sorted_idx = perm
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                let da = (raw_keys[**a] - default_value).abs();
                let db = (raw_keys[**b] - default_value).abs();
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(idx, _)| idx)
            .unwrap_or(0);

        selected_keys.push((default_sorted_idx, perm[default_sorted_idx], raw_keys.len()));
    }

    if selected_keys.is_empty() {
        return kf_begin + kf_count / 2;
    }

    let mut sorted_row = 0usize;
    let mut raw_row = 0usize;
    let mut stride = 1usize;
    for (sorted_key, raw_key, axis_len) in selected_keys {
        sorted_row += sorted_key * stride;
        raw_row += raw_key * stride;
        stride *= axis_len;
    }
    if sorted_row >= kf_count {
        return kf_begin + (kf_count - 1);
    }
    kf_begin + raw_row.min(kf_count - 1)
}

pub(super) fn f211(texture_index: usize, width: u32, height: u32) -> Result<usize, T024> {
    (width as usize)
        .checked_mul(height as usize)
        .and_then(|count| count.checked_mul(4))
        .ok_or_else(|| T024::SyntheticPsdPngDecode {
            texture_index,
            message: "texture dimensions overflow while preparing synthetic PSD".to_string(),
        })
}
