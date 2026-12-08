use super::p4::{f207, f262, f292, f520, f572, f574};
use super::{T024, T027, Value, ac_form, f585, fld, fmt_f32, obj, obj_a, raw_binding_keys, sref};
use crate::m3::{T206, f205};

impl T027<'_> {
    pub(super) fn f558(&self, owner: &str, message: &str) -> T024 {
        T024::CModelGraphInvalidField {
            owner_id: owner.into(),
            field: "keyformMorphTargetSet".into(),
            message: message.into(),
        }
    }

    pub(super) fn f557(&self, owner: &str, kb: i32, form_count: usize) -> Result<usize, T024> {
        let moc = self.moc;
        let mut raw_form = 0;
        let mut stride = 1usize;
        if kb >= 0 {
            let kb = kb as usize;
            let count = moc.keyform_bindings.parameter_binding_index_sources_count[kb];
            if count < 0 {
                return Err(self.f558(owner, "ordinary grid has a negative axis count"));
            }
            for offset in 0..count as usize {
                let begin = moc.keyform_bindings.parameter_binding_index_sources_begin[kb] as usize;
                let pb = moc.parameter_binding_indices[begin + offset] as usize;
                let parameter = usize::try_from(self.pb_to_param[pb])
                    .map_err(|_| self.f558(owner, "ordinary grid axis has no parameter owner"))?;
                let min = moc.parameters.min_values[parameter];
                let max = moc.parameters.max_values[parameter];
                let default = self
                    .parameter_default_overrides
                    .get(&moc.parameters.ids[parameter])
                    .copied()
                    .unwrap_or(moc.parameters.default_values[parameter]);
                if !min.is_finite() || !max.is_finite() || min > max || !default.is_finite() {
                    return Err(self.f558(owner, "ordinary base parameter domain is invalid"));
                }
                let keys = raw_binding_keys(moc, pb);
                let repeat = moc.parameters.is_repeat[parameter] != 0;
                let selected =
                    f379(keys, default.clamp(min, max), min, max, repeat).ok_or_else(|| {
                        self.f558(owner, "ordinary grid has no finite nearest base key")
                    })?;
                let next_stride = stride
                    .checked_mul(keys.len())
                    .ok_or_else(|| self.f558(owner, "ordinary grid dimensions overflow"))?;
                raw_form += selected * stride;
                stride = next_stride;
            }
        }
        if stride != form_count || raw_form >= form_count {
            return Err(self.f558(owner, "ordinary forms do not cover the base grid"));
        }
        Ok(raw_form)
    }

    pub(super) fn f065(
        &self,
        owner: usize,
        source_id: &str,
        form_guids: &[String],
        forms: &mut Vec<Value>,
    ) -> Result<Value, T024> {
        let id = &self.moc.glue.ids[owner];
        let raw = self.f557(
            id,
            self.moc.glue.keyform_binding_indices[owner],
            forms.len(),
        )?;
        let base = self.moc.glue_keyforms.intensities
            [self.moc.glue.keyform_sources_begin[owner] as usize + raw];
        let bindings = &self.scalar_morphs.expect("Glue morph backing").glue[owner];
        let mut target_index = 0;
        for binding in bindings {
            for &(_, delta) in &binding.targets {
                let intensity = base + delta;
                if !intensity.is_finite() {
                    return Err(self.f558(id, "rebased morph intensity is not finite"));
                }
                if intensity - base != delta {
                    return Err(self.f558(
                        id,
                        "morph delta cannot round-trip at the effective ordinary base",
                    ));
                }
                let guid = &form_guids[target_index];
                target_index += 1;
                forms.push(obj(
                    "CGlueForm",
                    vec![
                        fld(
                            "super",
                            obj(
                                "ACAffecterForm",
                                vec![fld("super", ac_form(guid, "CGlueSource", source_id))],
                            ),
                        ),
                        fld("intensity", Value::Float(intensity)),
                    ],
                ));
            }
        }
        Ok(self.f086(bindings, "CGlueSource", source_id, form_guids))
    }

    pub(super) fn f078(
        &self,
        owner: usize,
        source_id: &str,
        form_guids: &[String],
        base_form: &Value,
        forms: &mut Vec<Value>,
    ) -> Result<Value, T024> {
        let id = &self.moc.parts.ids[owner];
        let base = base_form.as_object().expect("Part form");
        let Value::Int(order) = base.f264("drawOrder").expect("Part draw order") else {
            unreachable!()
        };
        let base_opacity = base.f264("opacity");
        let bindings = &self.scalar_morphs.expect("Part morph backing").parts[owner];
        let mut target_index = 0;
        for binding in bindings {
            for (axis, &(_, delta)) in binding.targets.iter().enumerate() {
                let target = f205(*order as f32 + delta).ok_or_else(|| {
                    self.f558(id, "rebased Part draw order is not an exact integer")
                })?;
                if !(0..=1000).contains(&target) {
                    return Err(self.f558(id, "rebased Part draw order must be in 0..=1000"));
                }

                let difference = target as f32 - *order as f32;
                let exported = f205((difference + 0.001 * difference.signum()).trunc());
                if exported.map(|v| v as f32) != Some(delta) {
                    return Err(self.f558(
                        id,
                        "Part morph delta cannot round-trip at the effective ordinary base",
                    ));
                }
                let mut form = f147(base_form, &form_guids[target_index]);
                let object = f243(&mut form);
                object
                    .fields
                    .iter_mut()
                    .find(|f| f.name == "drawOrder")
                    .expect("Part draw order")
                    .value = Value::Int(target);
                if let Some(offscreen) = &binding.offscreen {
                    let delta = offscreen[axis];
                    let Value::Float(opacity) = base_opacity.expect("offscreen Part opacity")
                    else {
                        unreachable!()
                    };
                    let opacity = f207(*opacity, delta.opacity).ok_or_else(|| {
                        self.f558(id, "Part opacity morph cannot preserve source wire delta")
                    })?;
                    let base_colors = f262(base);
                    let mut colors = [0.0; 6];
                    for (i, (&ordinary, change)) in base_colors
                        .iter()
                        .zip(delta.multiply.into_iter().chain(delta.screen))
                        .enumerate()
                    {
                        colors[i] = f207(ordinary, change).ok_or_else(|| {
                            self.f558(id, "Part color morph cannot preserve source wire delta")
                        })?;
                    }
                    f574(&mut form, "opacity", Value::Float(opacity));
                    for (name, offset) in [("multiplyColor", 0), ("screenColor", 3)] {
                        f574(
                            &mut form,
                            name,
                            obj_a(
                                "CFloatColor",
                                &[
                                    ("red", &colors[offset].to_string()),
                                    ("green", &colors[offset + 1].to_string()),
                                    ("blue", &colors[offset + 2].to_string()),
                                    ("alpha", "1"),
                                ],
                                vec![],
                            ),
                        );
                    }
                }
                forms.push(form);
                target_index += 1;
            }
        }
        Ok(self.f086(bindings, "CPartSource", source_id, form_guids))
    }

    pub(super) fn f083(
        &self,
        owner: usize,
        specific: usize,
        source_id: &str,
        form_guids: &[String],
        base_form: &Value,
        keyform_scale_factor: f32,
        forms: &mut Vec<Value>,
    ) -> Result<Value, T024> {
        let id = &self.moc.deformers.ids[owner];
        let base = base_form.as_object().expect("Rotation form");
        let attributes: Vec<f32> = ["angle", "originX", "originY", "scale"]
            .iter()
            .map(|name| {
                base.f261(name)
                    .expect("Rotation component")
                    .parse()
                    .expect("finite rotation component")
            })
            .collect();
        let base_super = base
            .f264("super")
            .expect("Rotation super form")
            .as_object()
            .expect("deformer form");
        let Value::Float(base_opacity) = base_super.f264("opacity").expect("Rotation opacity")
        else {
            unreachable!()
        };
        let base_colors = f262(base_super);
        let root = self.moc.deformers.parent_deformer_indices[owner] < 0;
        let forward_scale = self.f357(keyform_scale_factor);
        let rx = base.f261("isReflectX") == Some("true");
        let ry = base.f261("isReflectY") == Some("true");
        let bindings = &self
            .scalar_morphs
            .expect("Rotation morph backing")
            .rotations[specific];
        let k = &self.moc.rotation_deformer_keyforms;
        let colors = &self
            .scalar_morphs
            .expect("Rotation morph backing")
            .colors
            .as_ref()
            .expect("Rotation morph colors")
            .rotations;
        let mut target_index = 0;
        for binding in bindings {
            let neutral = binding
                .form_rows
                .clone()
                .find(|&row| !binding.target_rows.contains(&row))
                .expect("neutral rotation row");
            if k.is_reflect_x[neutral] != u32::from(rx) || k.is_reflect_y[neutral] != u32::from(ry)
            {
                return Err(self.f558(id, &format!("Rotation morph row {neutral} neutral reflection differs from effective ordinary base")));
            }
            for &row in &binding.target_rows {
                let mut form = f147(base_form, &form_guids[target_index]);
                for (i, (name, wire)) in [
                    ("angle", k.angles[row]),
                    ("originX", k.origin_x[row]),
                    ("originY", k.origin_y[row]),
                    ("scale", k.scales[row]),
                ]
                .into_iter()
                .enumerate()
                {
                    let value = match i {
                        1 | 2 if root => {
                            let origin = self.f521()[(i - 1) % 2];
                            let base_wire = f520(attributes[i], origin, self.ppu);
                            f292(attributes[i] + wire * self.ppu, wire, |v| f520(v, origin, self.ppu) - base_wire)
                        }
                        3 => f292(attributes[i] + wire * keyform_scale_factor, wire, |v| v * forward_scale - attributes[i] * forward_scale),
                        _ => f207(attributes[i], wire),
                    }.ok_or_else(|| self.f558(id, &format!("Rotation morph row {row} {name} cannot preserve source wire delta {wire}")))?;
                    f243(&mut form)
                        .attributes
                        .iter_mut()
                        .find(|(field, _)| field == name)
                        .expect("Rotation component")
                        .1 = fmt_f32(value);
                }
                let opacity = f207(*base_opacity, k.opacities[row]).ok_or_else(|| {
                    self.f558(
                        id,
                        &format!(
                            "Rotation morph row {row} opacity cannot preserve source wire delta"
                        ),
                    )
                })?;
                f574(
                    &mut f243(&mut form)
                        .fields
                        .iter_mut()
                        .find(|field| field.name == "super")
                        .expect("Rotation super")
                        .value,
                    "opacity",
                    Value::Float(opacity),
                );
                let base_flags = [rx, ry];
                for (i, name) in ["isReflectX", "isReflectY"].into_iter().enumerate() {
                    let wire = if i == 0 {
                        k.is_reflect_x[row] != 0
                    } else {
                        k.is_reflect_y[row] != 0
                    };
                    if base_flags[i] && !wire {
                        return Err(self.f558(id, &format!("Rotation morph row {row} {name} cannot preserve source wire flag at the effective ordinary base")));
                    }
                    f243(&mut form)
                        .attributes
                        .iter_mut()
                        .find(|(field, _)| field == name)
                        .expect("Rotation reflection")
                        .1 = wire.to_string();
                }
                let delta_colors = colors[row].expect("Rotation morph color row");
                let mut rgb = [0.0; 6];
                for i in 0..6 {
                    rgb[i] = f207(base_colors[i], delta_colors[i]).ok_or_else(|| self.f558(id, &format!("Rotation morph row {row} RGB[{i}] cannot preserve source wire delta")))?;
                }
                f572(&mut form, rgb);
                forms.push(form);
                target_index += 1;
            }
        }
        Ok(self.f086(bindings, "CRotationDeformerSource", source_id, form_guids))
    }

    pub(super) fn f086(
        &self,
        bindings: &[T206],
        source_class: &str,
        source_id: &str,
        form_guids: &[String],
    ) -> Value {
        let mut targets = Vec::with_capacity(form_guids.len());
        let mut constraints = Vec::new();
        for binding in bindings {
            let parameter = &self.param_guid_ids[binding.parameter];
            for &(key, _) in &binding.targets {
                let guid = &form_guids[targets.len()];
                targets.push(obj(
                    "KeyFormMorphTarget",
                    vec![
                        fld("parameterGuid", sref("CParameterGuid", parameter)),
                        fld("keyValue", Value::Float(key)),
                        fld("keyformGuid", sref("CFormGuid", guid)),
                        fld("owner", sref(source_class, source_id)),
                        fld(
                            "editBaseParameterMap",
                            obj(
                                "MorphTargetEditBaseParameterMap",
                                vec![fld("baseParameterMap", Value::Null)],
                            ),
                        ),
                    ],
                ));
            }
            for curve in &binding.constraints {
                for &(key, weight) in &curve.points {
                    constraints.push(obj(
                        "MorphTargetBlendWeightConstraint",
                        vec![
                            fld(
                                "morphTargetParameterGuid",
                                sref("CParameterGuid", parameter),
                            ),
                            fld(
                                "constraintParameterGuid",
                                sref("CParameterGuid", &self.param_guid_ids[curve.parameter]),
                            ),
                            fld("constraintParameterValue", Value::Float(key)),
                            fld("blendWeight", Value::Float(weight)),
                        ],
                    ));
                }
            }
        }
        obj(
            "KeyFormMorphTargetSet",
            vec![
                fld("_morphTargets", Value::List(targets)),
                fld(
                    "blendWeightConstraintSet",
                    obj(
                        "MorphTargetBlendWeightConstraintSet",
                        vec![fld("_constraints", Value::List(constraints))],
                    ),
                ),
            ],
        )
    }
}

pub(super) fn f243(value: &mut Value) -> &mut super::T119 {
    let Value::Object(object) = value else {
        unreachable!("generated form object")
    };
    object
}

pub(super) fn f147(base: &Value, guid: &str) -> Value {
    let mut form = base.clone();
    let mut object = f243(&mut form);
    while object.class_name != "ACForm" {
        object = f243(
            &mut object
                .fields
                .iter_mut()
                .find(|f| f.name == "super")
                .expect("form superclass")
                .value,
        );
    }
    object
        .fields
        .iter_mut()
        .find(|f| f.name == "guid")
        .expect("form GUID")
        .value = sref("CFormGuid", guid);
    form
}

fn f379(keys: &[f32], default: f32, min: f32, max: f32, repeat: bool) -> Option<usize> {
    if keys.iter().any(|v| !v.is_finite()) || (repeat && (max <= min || !(max - min).is_finite())) {
        return None;
    }
    let indices: Vec<_> = f585(keys)
        .into_iter()
        .filter(|&i| !repeat || (min <= keys[i] && keys[i] <= max))
        .collect();
    let first = *indices.first()?;
    let last = *indices.last()?;
    let mut candidates: Vec<_> = indices.iter().map(|&i| (i, keys[i])).collect();
    if repeat {
        let previous = keys[last] - (max - min);
        let next = keys[first] + (max - min);
        if !candidates.iter().any(|&(_, v)| v == previous) {
            candidates.insert(0, (last, previous));
        }
        if !candidates.iter().any(|&(_, v)| v == next) {
            candidates.push((first, next));
        }
    }
    candidates
        .into_iter()
        .min_by(|(_, a), (_, b)| (a - default).abs().total_cmp(&(b - default).abs()))
        .map(|(index, _)| index)
}
