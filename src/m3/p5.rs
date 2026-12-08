use super::{T029, T076, T077, Version, f113, f468, f470};
use std::collections::HashSet;
use std::io::{Error, ErrorKind, Read, Seek};
use std::ops::Range;

#[derive(Debug)]
pub(crate) struct T208 {
    pub glue: Vec<Vec<T206>>,
    pub parts: Vec<Vec<T206>>,
    pub rotations: Vec<Vec<T206>>,
    pub warps: Vec<Vec<T206>>,
    pub meshes: Vec<Vec<T206>>,
    pub colors: Option<super::p3::T088>,
    pub parameters: HashSet<usize>,
}

#[derive(Debug)]
pub(crate) struct T206 {
    pub parameter: usize,
    pub targets: Vec<(f32, f32)>,
    pub form_rows: Range<usize>,
    pub target_rows: Vec<usize>,
    pub constraints: Vec<T207>,
    pub offscreen: Option<Vec<super::T120>>,
}

#[derive(Debug)]
pub(crate) struct T207 {
    pub parameter: usize,
    pub points: Vec<(f32, f32)>,
}

pub(super) fn invalid(message: impl Into<String>) -> T077 {
    Error::new(ErrorKind::InvalidData, message.into()).into()
}

pub(super) fn range(begin: i32, count: i32, len: usize, field: &str) -> Result<Range<usize>, T077> {
    if count == 0 && begin == -1 {
        return Ok(0..0);
    }
    if begin < 0 || count < 0 || begin as u64 + count as u64 > len as u64 {
        return Err(invalid(format!(
            "Scalar BlendShape {field} span is invalid"
        )));
    }
    Ok(begin as usize..begin as usize + count as usize)
}

pub(super) fn index(value: i32, len: usize, field: &str) -> Result<usize, T077> {
    if value < 0 || value as usize >= len {
        return Err(invalid(format!(
            "Scalar BlendShape {field} index is invalid"
        )));
    }
    Ok(value as usize)
}

pub(super) fn validate_spans(
    c: &T029,
    offsets: &[u32],
    len: u64,
    version: Version,
) -> Result<(), T077> {
    for (slots, count) in [
        (114..117, c.parameters()),
        (117..120, c.f049()),
        (120..125, c.f048()),
        (125..128, c.f054()),
        (128..131, c.f050()),
        (131..132, c.f045()),
        (132..135, c.f047()),
        (135..137, c.f046()),
        (143..146, c.f052()),
        (146..149, c.f053()),
        (149..152, c.f051()),
        (164..167, c.get(37)),
        (77..78, c.keys()),
        (100..101, c.glue_keyforms()),
    ] {
        if slots.start == 164 && version < Version::V5_03
            || slots.start >= 143 && version < Version::V5_00
        {
            continue;
        }
        for slot in slots {
            f113(offsets, slot, "Scalar BlendShape", count as usize, 4, len)?;
        }
    }
    if version >= Version::V5_00 && c.f053() > 0 {
        for (slots, count) in [
            (139..141, c.rotation_deformer_keyforms()),
            (108..111, c.f304()),
            (111..114, c.f306()),
        ] {
            for slot in slots {
                f113(
                    offsets,
                    slot,
                    "Rotation BlendShape color",
                    count as usize,
                    4,
                    len,
                )?;
            }
        }
    }
    Ok(())
}

pub(super) fn read<R: Read + Seek>(
    r: &mut R,
    moc: &T076,
    offscreen: Option<&super::T122>,
    len: u64,
) -> Result<T208, T077> {
    let c = &moc.counts;
    let mut ints = |slot, count| {
        f470(
            r,
            &moc.offsets,
            slot,
            "Scalar BlendShape",
            count as usize,
            len,
        )
    };
    let types = ints(114, c.parameters())?;
    let param_begin = ints(115, c.parameters())?;
    let param_count = ints(116, c.parameters())?;
    let key_begin = ints(117, c.f049())?;
    let key_count = ints(118, c.f049())?;
    let neutral = ints(119, c.f049())?;
    let binding_param = ints(120, c.f048())?;
    let form_begin = ints(121, c.f048())?;
    let form_count = ints(122, c.f048())?;
    let constraint_begin = ints(123, c.f048())?;
    let constraint_count = ints(124, c.f048())?;
    let constraint_indices = ints(131, c.f045())?;
    let controllers = ints(132, c.f047())?;
    let point_begin = ints(133, c.f047())?;
    let point_count = ints(134, c.f047())?;

    let mut binding_owners = vec![None; key_begin.len()];
    for p in 0..types.len() {
        for binding in range(
            param_begin[p],
            param_count[p],
            key_begin.len(),
            "parameter ownership",
        )? {
            if binding_owners[binding].replace(p).is_some() {
                return Err(invalid(
                    "Scalar BlendShape parameter binding has multiple owners",
                ));
            }
        }
    }
    let owner_of = |binding: usize| -> Result<usize, T077> {
        let p = binding_owners[binding]
            .ok_or_else(|| invalid("Scalar BlendShape parameter binding has no owner"))?;
        if types[p] != 1 {
            return Err(invalid(
                "Scalar BlendShape parameter binding owner is not a morph parameter",
            ));
        }
        Ok(p)
    };

    let mut rows = Vec::new();
    let mut parameters = HashSet::new();
    let mut owner_parameters = HashSet::new();
    for (slot, count, begins, counts, values) in [
        (
            125,
            c.f054(),
            &moc.warp_deformers.keyform_sources_begin,
            &moc.warp_deformers.keyform_sources_count,
            &moc.warp_deformer_keyforms.opacities,
        ),
        (
            128,
            c.f050(),
            &moc.art_meshes.keyform_sources_begin,
            &moc.art_meshes.keyform_sources_count,
            &moc.art_mesh_keyforms.opacities,
        ),
        (
            143,
            c.f052(),
            &moc.parts.keyform_sources_begin,
            &moc.parts.keyform_sources_count,
            &moc.part_keyforms.draw_orders,
        ),
        (
            146,
            c.f053(),
            &moc.rotation_deformers.keyform_sources_begin,
            &moc.rotation_deformers.keyform_sources_count,
            &moc.rotation_deformer_keyforms.angles,
        ),
        (
            149,
            c.f051(),
            &moc.glue.keyform_sources_begin,
            &moc.glue.keyform_sources_count,
            &moc.glue_keyforms.intensities,
        ),
        (
            164,
            c.get(37),
            &moc.parts.keyform_sources_begin,
            &moc.parts.keyform_sources_count,
            &moc.part_keyforms.draw_orders,
        ),
    ] {
        if slot >= 143 && moc.header.version < Version::V5_00 {
            continue;
        }
        let owners = ints(slot, count)?;
        let binding_begins = ints(slot + 1, count)?;
        let binding_counts = ints(slot + 2, count)?;
        for row in 0..owners.len() {
            let owner = if slot == 164 {
                let layer = index(owners[row], c.f393() as usize, "offscreen morph owner")?;
                let part = index(
                    offscreen
                        .ok_or_else(|| invalid("Missing offscreen morph owner"))?
                        .rows[layer]
                        .owner as i32,
                    begins.len(),
                    "offscreen Part owner",
                )?;
                if moc.parts.offscreen_rendering_sources_indices[part] != layer as i32 {
                    return Err(invalid("Offscreen BlendShape owner is not a Part layer"));
                }
                part
            } else {
                index(owners[row], begins.len(), "scalar owner")?
            };
            if (slot == 146 || slot == 125)
                && moc
                    .deformers
                    .types
                    .iter()
                    .zip(&moc.deformers.specific_sources_indices)
                    .filter(|(kind, specific)| {
                        **kind == u32::from(slot == 146) && **specific == owner as i32
                    })
                    .count()
                    != 1
            {
                return Err(invalid(
                    "Rotation BlendShape owner must map to exactly one rotation deformer",
                ));
            }
            let bindings = range(
                binding_begins[row],
                binding_counts[row],
                binding_param.len(),
                "scalar bindings",
            )?;
            let ordinary = range(begins[owner], counts[owner], values.len(), "ordinary forms")?;
            if bindings.is_empty() || ordinary.is_empty() {
                return Err(invalid(
                    "Scalar BlendShape needs bindings and an ordinary base form",
                ));
            }
            if values[ordinary.clone()].iter().any(|v| !v.is_finite()) {
                return Err(invalid("Scalar BlendShape ordinary value is not finite"));
            }
            if slot == 143
                && values[ordinary.clone()]
                    .iter()
                    .any(|&v| f205(v).is_none_or(|order| !(0..=1000).contains(&order)))
            {
                return Err(invalid(
                    "Part BlendShape ordinary draw order must be an integer in 0..=1000",
                ));
            }
            if slot == 146 {
                f674(moc, ordinary)?;
            } else if slot == 125 || slot == 128 {
                f648(moc, slot, owner, ordinary, false)?;
            }
            for row in bindings {
                let binding = index(binding_param[row], key_begin.len(), "parameter binding")?;
                let parameter = owner_of(binding)?;
                if !owner_parameters.insert((slot, owner, parameter)) {
                    return Err(invalid(
                        "Scalar BlendShape owner has duplicate parameter schedules",
                    ));
                }
                parameters.insert(parameter);
                rows.push((slot, owner, row, binding, parameter));
            }
        }
    }

    for (p, &kind) in types.iter().enumerate() {
        if kind == 1 && param_count[p] == 0 {
            parameters.insert(p);
        }
    }
    for &p in &parameters {
        let ordinary = range(
            moc.parameters.parameter_binding_sources_begin[p],
            moc.parameters.parameter_binding_sources_count[p],
            moc.parameter_bindings.keys_sources_begin.len(),
            "ordinary parameter ownership",
        )?;
        if moc
            .parameter_binding_indices
            .iter()
            .any(|&pb| pb >= 0 && ordinary.contains(&(pb as usize)))
        {
            return Err(invalid(
                "Scalar morph parameter also drives an ordinary keyform grid",
            ));
        }
    }

    let constraint_keys = f468(
        r,
        &moc.offsets,
        135,
        "BlendShape constraint keys",
        c.f046() as usize,
        len,
    )?;
    let weights = f468(
        r,
        &moc.offsets,
        136,
        "BlendShape constraint weights",
        c.f046() as usize,
        len,
    )?;
    let mut result = T208 {
        glue: (0..moc.glue.ids.len()).map(|_| Vec::new()).collect(),
        parts: (0..moc.parts.ids.len()).map(|_| Vec::new()).collect(),
        rotations: (0..moc.rotation_deformers.base_angles.len())
            .map(|_| Vec::new())
            .collect(),
        warps: (0..moc.warp_deformers.rows.len())
            .map(|_| Vec::new())
            .collect(),
        meshes: (0..moc.art_meshes.ids.len()).map(|_| Vec::new()).collect(),
        colors: None,
        parameters,
    };
    let mut layer_bindings: Vec<Vec<T206>> = if moc.header.version == Version::V5_03 {
        (0..moc.parts.ids.len()).map(|_| Vec::new()).collect()
    } else {
        Vec::new()
    };
    for (slot, owner, row, binding, parameter) in rows {
        let values = match slot {
            125 => &moc.warp_deformer_keyforms.opacities,
            128 => &moc.art_mesh_keyforms.opacities,
            143 => &moc.part_keyforms.draw_orders,
            164 => {
                &moc.offscreen_rendering_keyforms
                    .as_ref()
                    .expect("V5.3 forms")
                    .opacities
            }
            146 => &moc.rotation_deformer_keyforms.angles,
            _ => &moc.glue_keyforms.intensities,
        };
        let keys = range(
            key_begin[binding],
            key_count[binding],
            moc.keys.len(),
            "keys",
        )?;
        let forms = range(form_begin[row], form_count[row], values.len(), "deltas")?;
        if keys.len() != forms.len() || keys.len() < 2 {
            return Err(invalid(
                "Scalar BlendShape keys and deltas must have matching nontrivial schedules",
            ));
        }
        let neutral = index(neutral[binding], keys.len(), "neutral key")?;
        let keys = &moc.keys[keys];
        let deltas = &values[forms.clone()];
        if slot == 125 || slot == 128 {
            f648(moc, slot, owner, forms.clone(), false)?;
            f648(
                moc,
                slot,
                owner,
                forms.start + neutral..forms.start + neutral + 1,
                true,
            )?;
        }
        if slot == 143 && deltas.iter().any(|&v| f205(v).is_none()) {
            return Err(invalid("Part BlendShape delta is not an exact integer"));
        }
        if slot == 146 {
            f674(moc, forms.clone())?;
        }
        if keys[neutral] != 0.0 || deltas[neutral] != 0.0 {
            return Err(invalid(
                "Scalar BlendShape neutral key and delta must be zero",
            ));
        }
        if slot == 146 {
            let neutral_row = forms.start + neutral;
            let k = &moc.rotation_deformer_keyforms;
            if [
                k.opacities[neutral_row],
                k.origin_x[neutral_row],
                k.origin_y[neutral_row],
                k.scales[neutral_row],
            ]
            .iter()
            .any(|&v| v != 0.0)
            {
                return Err(invalid(
                    "Rotation BlendShape neutral numeric components must be zero",
                ));
            }
        }
        if keys.iter().chain(deltas).any(|v| !v.is_finite())
            || keys.windows(2).any(|w| w[0] >= w[1])
        {
            return Err(invalid(
                "Scalar BlendShape schedule must be finite and strictly increasing",
            ));
        }
        let targets = keys
            .iter()
            .zip(deltas)
            .enumerate()
            .filter(|(i, _)| *i != neutral)
            .map(|(_, (&k, &d))| (k, d))
            .collect();
        let mut constraints = Vec::new();
        let mut seen_controllers = HashSet::new();
        for ci in range(
            constraint_begin[row],
            constraint_count[row],
            constraint_indices.len(),
            "constraint indices",
        )? {
            let cr = index(constraint_indices[ci], controllers.len(), "constraint")?;
            let controller = index(
                controllers[cr],
                moc.parameters.ids.len(),
                "constraint parameter",
            )?;
            if !seen_controllers.insert(controller) {
                return Err(invalid(
                    "Scalar BlendShape has duplicate constraint controllers",
                ));
            }
            let points = range(
                point_begin[cr],
                point_count[cr],
                weights.len(),
                "constraint points",
            )?;
            if points.is_empty() {
                return Err(invalid("Scalar BlendShape constraint has no points"));
            }
            let keys = &constraint_keys[points.clone()];
            let values = &weights[points];
            if keys.iter().chain(values).any(|v| !v.is_finite())
                || keys.windows(2).any(|w| w[0] >= w[1])
            {
                return Err(invalid(
                    "Scalar BlendShape constraint must be finite and strictly increasing",
                ));
            }
            constraints.push(T207 {
                parameter: controller,
                points: keys.iter().copied().zip(values.iter().copied()).collect(),
            });
        }
        if slot == 164 {
            let layer_forms = &offscreen
                .ok_or_else(|| invalid("Missing offscreen morph forms"))?
                .forms;
            for (i, &form) in layer_forms[forms.clone()].iter().enumerate() {
                if !form.opacity.is_finite()
                    || !form
                        .multiply
                        .into_iter()
                        .chain(form.screen)
                        .all(f32::is_finite)
                    || i == neutral && (form.multiply != [0.0; 3] || form.screen != [0.0; 3])
                {
                    return Err(invalid("Offscreen BlendShape form has invalid RGB deltas"));
                }
            }
        }
        let target_rows: Vec<_> = forms
            .clone()
            .enumerate()
            .filter(|(i, _)| *i != neutral)
            .map(|(_, row)| row)
            .collect();
        let morph = T206 {
            parameter,
            targets,
            target_rows: target_rows.clone(),
            form_rows: forms,
            constraints,
            offscreen: if slot == 164 {
                Some(
                    target_rows
                        .iter()
                        .map(|&row| offscreen.expect("offscreen forms").forms[row])
                        .collect(),
                )
            } else {
                None
            },
        };
        if slot == 164 {
            layer_bindings[owner].push(morph);
        } else {
            let owners = match slot {
                125 => &mut result.warps,
                128 => &mut result.meshes,
                143 => &mut result.parts,
                146 => &mut result.rotations,
                _ => &mut result.glue,
            };
            owners[owner].push(morph);
        }
    }
    for (owner, layers) in layer_bindings.into_iter().enumerate() {
        let links = &moc
            .part_keyforms
            .offscreen_rendering_keyform_sources_indices;
        let parts = &mut result.parts[owner];
        if moc.parts.offscreen_rendering_sources_indices[owner] < 0 {
            if parts
                .iter()
                .any(|binding| binding.form_rows.clone().any(|row| links[row] >= 0))
            {
                return Err(invalid("Part BlendShape links a disabled offscreen layer"));
            }
            continue;
        }
        if layers.is_empty()
            && parts
                .iter()
                .all(|binding| binding.form_rows.clone().all(|row| links[row] < 0))
        {
            continue;
        }
        if parts.len() != layers.len() {
            return Err(invalid(
                "Offscreen Part morph must have paired typed bindings",
            ));
        }
        let layer_neutrals: Vec<_> = layers.iter().map(neutral_row).collect();
        for part in parts {
            let layer = layers
                .iter()
                .find(|layer| layer.parameter == part.parameter)
                .ok_or_else(|| invalid("Offscreen Part morph parameter has no matching layer"))?;
            if part.form_rows.len() != layer.form_rows.len()
                || part.target_rows.len() != layer.target_rows.len()
                || part
                    .target_rows
                    .iter()
                    .zip(&layer.target_rows)
                    .any(|(&p, &l)| p - part.form_rows.start != l - layer.form_rows.start)
                || part
                    .targets
                    .iter()
                    .zip(&layer.targets)
                    .any(|(p, l)| p.0 != l.0)
                || part.constraints.len() != layer.constraints.len()
                || part.constraints.iter().any(|c| {
                    !layer
                        .constraints
                        .iter()
                        .any(|d| c.parameter == d.parameter && c.points == d.points)
                })
            {
                return Err(invalid(
                    "Offscreen Part morph key schedule or constraints disagree",
                ));
            }
            for (&part_row, &layer_row) in part.target_rows.iter().zip(&layer.target_rows) {
                if links[part_row] == -1 {
                    return Err(invalid(
                        "Offscreen morph target lacks a direct Part form link; shared editable form identity is unresolved",
                    ));
                }
                if links[part_row] != layer_row as i32 {
                    return Err(invalid("Offscreen Part morph form link disagrees"));
                }
            }
            let neutral_link = links[neutral_row(part)];
            if neutral_link >= 0 && !layer_neutrals.contains(&(neutral_link as usize)) {
                return Err(invalid("Offscreen Part morph neutral link disagrees"));
            }
            part.offscreen = layer.offscreen.clone();
        }
    }
    if result
        .warps
        .iter()
        .chain(&result.rotations)
        .chain(&result.meshes)
        .any(|b| !b.is_empty())
    {
        result.colors = Some(super::p3::read(r, moc, &result, len)?);
    }
    Ok(result)
}

fn neutral_row(binding: &T206) -> usize {
    binding
        .form_rows
        .clone()
        .find(|row| !binding.target_rows.contains(row))
        .expect("validated morph neutral")
}

pub(super) fn f648(
    moc: &T076,
    slot: usize,
    owner: usize,
    forms: Range<usize>,
    neutral: bool,
) -> Result<(), T077> {
    let (begins, count) = if slot == 125 {
        (
            &moc.warp_deformer_keyforms.keyform_position_sources_begin,
            moc.warp_deformers.vertex_counts[owner],
        )
    } else {
        (
            &moc.art_mesh_keyforms.keyform_position_sources_begin,
            moc.art_meshes.vertex_counts[owner],
        )
    };
    let count = count
        .checked_mul(2)
        .filter(|&v| v > 0)
        .ok_or_else(|| invalid("Geometry BlendShape vertex count is invalid"))?;
    for row in forms {
        let points = range(
            begins[row],
            count,
            moc.keyform_positions.len(),
            "geometry positions",
        )?;
        if moc.keyform_positions[points]
            .iter()
            .any(|v| !v.is_finite() || (neutral && *v != 0.0))
        {
            return Err(invalid(format!(
                "Geometry BlendShape owner {owner} row {row} has invalid positions"
            )));
        }
        if slot == 128 {
            let order = moc.art_mesh_keyforms.draw_orders[row];
            if f205(order).is_none() || (neutral && order != 0.0) {
                return Err(invalid(format!(
                    "ArtMesh BlendShape owner {owner} row {row} has invalid draw order"
                )));
            }
        }
    }
    Ok(())
}

pub(crate) fn f205(value: f32) -> Option<i32> {
    (value.is_finite()
        && value.fract() == 0.0
        && f64::from(value) >= f64::from(i32::MIN)
        && f64::from(value) <= f64::from(i32::MAX))
    .then_some(value as i32)
}

pub(super) fn f674(moc: &T076, forms: Range<usize>) -> Result<(), T077> {
    let k = &moc.rotation_deformer_keyforms;
    for i in forms {
        for value in [
            k.opacities[i],
            k.angles[i],
            k.origin_x[i],
            k.origin_y[i],
            k.scales[i],
        ] {
            if !value.is_finite() {
                return Err(invalid(
                    "Rotation BlendShape numeric component is not finite",
                ));
            }
        }
        if k.is_reflect_x[i] > 1 || k.is_reflect_y[i] > 1 {
            return Err(invalid(
                "Rotation BlendShape reflection flag is not boolean",
            ));
        }
    }
    Ok(())
}
