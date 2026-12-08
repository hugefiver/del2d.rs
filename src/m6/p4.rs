use super::p12::{f147, f243};
use super::{T024, T027, Value, fld, obj_a};
use crate::m3::f205;

impl T027<'_> {
    pub(super) fn f260(&self, mesh: bool, owner: usize) -> usize {
        self.scalar_morphs.map_or(0, |m| {
            let bindings = if mesh {
                &m.meshes[owner]
            } else {
                &m.warps[owner]
            };
            bindings.iter().map(|b| b.targets.len()).sum()
        })
    }

    pub(super) fn f272(&self, family: usize, row: usize) -> bool {
        self.scalar_morphs
            .and_then(|m| m.colors.as_ref())
            .is_some_and(|colors| {
                (match family {
                    0 => &colors.geometry_warps,
                    1 => &colors.geometry_rotations,
                    _ => &colors.geometry_meshes,
                })[row]
            })
    }

    pub(super) fn f018(&self, family: usize, row: usize, form: &mut Value) {
        let Some(colors) = self.scalar_morphs.and_then(|m| m.colors.as_ref()) else {
            return;
        };
        let rows = match family {
            0 => &colors.warps,
            1 => &colors.rotations,
            _ => &colors.meshes,
        };
        let Some(rgb) = rows[row] else {
            return;
        };
        f572(form, rgb);
    }

    pub(super) fn f521(&self) -> [f32; 2] {
        let normal = self.f213();
        [
            normal.0 * self.display_canvas.pixel_width as f32,
            normal.1 * self.display_canvas.pixel_height as f32,
        ]
    }

    pub(super) fn f517(&self, raw: &[f32], points: &mut [f32]) -> bool {
        let origin = self.f521();
        let scale = 1.0 / self.ppu;
        if !scale.is_finite() || scale <= 0.0 {
            return false;
        }
        let mut changed = false;
        for (i, (&wire, point)) in raw.iter().zip(points).enumerate() {
            let origin = origin[i % 2];

            if origin.is_finite()
                && wire.to_bits() != (-0.0f32).to_bits()
                && let Some(exact) = f292(*point, wire, |v| f520(v, origin, self.ppu) + 0.0)
            {
                changed |= exact.to_bits() != point.to_bits();
                *point = exact;
            }
        }
        changed
    }

    pub(super) fn f515(
        &self,
        owner: &str,
        row: usize,
        raw: &[f32],
        points: &mut [f32],
        constant_mesh: bool,
    ) -> Result<bool, T024> {
        let origins = self.f521();
        let mut changed = false;
        for (i, (&wire, point)) in raw.iter().zip(points.iter_mut()).enumerate() {
            let origin = origins[i % 2];
            if let Some(exact) = f292(*point, wire, |v| f520(v, origin, self.ppu)) {
                changed |= exact.to_bits() != point.to_bits();
                *point = exact;
            } else if !constant_mesh {
                return Err(self.f558(owner, &format!("ordinary row {row} positions[{i}] cannot preserve source wire value {wire} under padded canvas {}x{} (export origin {origin}); no propagated geometry error bound is established", self.display_canvas.pixel_width, self.display_canvas.pixel_height)));
            }
        }
        if constant_mesh {
            for (vertex, (wire, point)) in raw
                .as_chunks::<2>()
                .0
                .iter()
                .zip(points.as_chunks::<2>().0)
                .enumerate()
            {
                let dx = f64::from(f520(point[0], origins[0], self.ppu)) - f64::from(wire[0]);
                let dy = f64::from(f520(point[1], origins[1], self.ppu)) - f64::from(wire[1]);
                let error = dx.hypot(dy) * f64::from(self.ppu).abs();
                if !error.is_finite() || error > 0.001 {
                    return Err(self.f558(owner, &format!("ordinary row {row} vertex {vertex} has direct root geometry error {error} px, exceeding 0.001 px")));
                }
            }
        }
        Ok(changed)
    }

    pub(super) fn f293(&self, owner: usize) -> bool {
        let moc = self.moc;
        let kb = moc.art_meshes.keyform_binding_indices[owner];
        if moc.art_meshes.keyform_sources_count[owner] != 1
            || (kb >= 0
                && moc.keyform_bindings.parameter_binding_index_sources_count[kb as usize] != 0)
            || moc
                .glue
                .art_mesh_indices_a
                .iter()
                .chain(&moc.glue.art_mesh_indices_b)
                .any(|&i| i == owner as i32)
        {
            return false;
        }
        let Some(morphs) = self.scalar_morphs else {
            return false;
        };
        let count = moc.art_meshes.vertex_counts[owner] as usize * 2;
        morphs.meshes[owner].iter().all(|binding| {
            binding.target_rows.iter().all(|&row| {
                let begin = moc.art_mesh_keyforms.keyform_position_sources_begin[row] as usize;
                moc.keyform_positions[begin..begin + count]
                    .iter()
                    .all(|&v| v == 0.0)
            })
        })
    }

    pub(super) fn f516(
        &self,
        owner: &str,
        row: usize,
        wire: f32,
        inverse_factor: f32,
    ) -> Result<f32, T024> {
        let forward = self.f357(inverse_factor);
        f292(wire * inverse_factor, wire, |v| v * forward).ok_or_else(|| self.f558(owner, &format!("ordinary row {row} rotation scale cannot preserve source wire value {wire} after export scaling")))
    }

    pub(super) fn f357(&self, inverse_factor: f32) -> f32 {
        if inverse_factor == 1.0 {
            1.0
        } else {
            1.0 / self.ppu
        }
    }

    pub(super) fn f063(
        &self,
        mesh: bool,
        owner: usize,
        source_id: &str,
        form_guids: &[String],
        base: &Value,
        forms: &mut Vec<Value>,
    ) -> Result<Value, T024> {
        let moc = self.moc;
        let (id, parent, begins, orders, bindings, colors, class) = if mesh {
            let m = self.scalar_morphs.expect("Mesh morph backing");
            (
                &moc.art_meshes.ids[owner],
                moc.art_meshes.parent_deformer_indices[owner],
                &moc.art_mesh_keyforms.keyform_position_sources_begin,
                Some(&moc.art_mesh_keyforms.draw_orders),
                &m.meshes[owner],
                &m.colors.as_ref().expect("geometry colors").meshes,
                "CArtMeshSource",
            )
        } else {
            let d = moc
                .deformers
                .types
                .iter()
                .zip(&moc.deformers.specific_sources_indices)
                .position(|(&kind, &specific)| kind == 0 && specific == owner as i32)
                .expect("unique warp owner");
            let m = self.scalar_morphs.expect("Warp morph backing");
            (
                &moc.deformers.ids[d],
                moc.deformers.parent_deformer_indices[d],
                &moc.warp_deformer_keyforms.keyform_position_sources_begin,
                None,
                &m.warps[owner],
                &m.colors.as_ref().expect("geometry colors").warps,
                "CWarpDeformerSource",
            )
        };
        let base_object = base.as_object().expect("geometry form");
        let Value::FloatArray(base_points) =
            base_object.f264("positions").expect("geometry positions")
        else {
            unreachable!()
        };
        let base_super = base_object.f264("super").unwrap().as_object().unwrap();
        let Value::Float(base_opacity) = base_super.f264("opacity").unwrap() else {
            unreachable!()
        };
        let base_colors = f262(base_super);
        let mut target_index = 0;
        for binding in bindings {
            for (&(_, opacity_delta), &row) in binding.targets.iter().zip(&binding.target_rows) {
                let mut target = f147(base, &form_guids[target_index]);
                target_index += 1;
                let mut points = Vec::with_capacity(base_points.len());
                let start = begins[row] as usize;
                for (i, &base_value) in base_points.iter().enumerate() {
                    let delta = moc.keyform_positions[start + i];
                    let value = if parent < 0 {
                        let origin = self.f521()[i % 2];
                        let wire_base = f520(base_value, origin, self.ppu);
                        f292(base_value + delta * self.ppu, delta, |v| f520(v, origin, self.ppu) - wire_base)
                    } else {
                        f207(base_value, delta)
                    }.ok_or_else(|| self.f558(id, &format!("morph row {row} positions[{i}] delta {delta} cannot round-trip at the effective ordinary base")))?;
                    points.push(value);
                }
                f574(&mut target, "positions", Value::FloatArray(points));
                let super_form = &mut f243(&mut target)
                    .fields
                    .iter_mut()
                    .find(|f| f.name == "super")
                    .unwrap()
                    .value;
                let opacity = f207(*base_opacity, opacity_delta).ok_or_else(|| self.f558(id, &format!("morph row {row} opacity cannot round-trip at the effective ordinary base")))?;
                f574(super_form, "opacity", Value::Float(opacity));
                if let Some(orders) = orders {
                    let Value::Int(base_order) = base_super.f264("drawOrder").unwrap() else {
                        unreachable!()
                    };
                    let delta = orders[row];
                    let target_order = f205(*base_order as f32 + delta).ok_or_else(|| {
                        self.f558(
                            id,
                            "ArtMesh morph draw order is not a representable integer",
                        )
                    })?;
                    let difference = target_order as f32 - *base_order as f32;
                    if (difference + 0.001 * difference.signum()).trunc() != delta {
                        return Err(self.f558(id, "ArtMesh morph draw order cannot round-trip"));
                    }
                    f574(super_form, "drawOrder", Value::Int(target_order));
                }
                let delta_colors = colors[row].expect("geometry morph color row");
                let mut rgb = [0.0; 6];
                for i in 0..6 {
                    rgb[i] = f207(base_colors[i], delta_colors[i]).ok_or_else(|| self.f558(id, &format!("morph row {row} RGB[{i}] cannot round-trip at the effective ordinary base")))?;
                }
                f572(&mut target, rgb);
                forms.push(target);
            }
        }
        Ok(self.f086(bindings, class, source_id, form_guids))
    }
}

pub(super) fn f574(form: &mut Value, name: &str, value: Value) {
    f243(form)
        .fields
        .iter_mut()
        .find(|f| f.name == name)
        .expect("generated field")
        .value = value;
}

pub(super) fn f572(form: &mut Value, rgb: [f32; 6]) {
    let super_form = &mut f243(form)
        .fields
        .iter_mut()
        .find(|f| f.name == "super")
        .unwrap()
        .value;
    for (name, channel) in [("multiplyColor", 0), ("screenColor", 3)] {
        let value = obj_a(
            "CFloatColor",
            &[
                ("red", &rgb[channel].to_string()),
                ("green", &rgb[channel + 1].to_string()),
                ("blue", &rgb[channel + 2].to_string()),
                ("alpha", "1"),
            ],
            vec![],
        );
        let object = f243(super_form);
        if let Some(field) = object.fields.iter_mut().find(|f| f.name == name) {
            field.value = value;
        } else {
            object.fields.push(fld(name, value));
        }
    }
}

pub(super) fn f262(form: &super::T119) -> [f32; 6] {
    let mut rgb = [0.0; 6];
    for (name, offset) in [("multiplyColor", 0), ("screenColor", 3)] {
        let color = form.f264(name).unwrap().as_object().unwrap();
        for (channel, attr) in ["red", "green", "blue"].iter().enumerate() {
            rgb[offset + channel] = color.f261(attr).unwrap().parse().unwrap();
        }
    }
    rgb
}

pub(super) fn f207(base: f32, delta: f32) -> Option<f32> {
    let target = base + delta;
    (target.is_finite() && target - base == delta).then_some(target)
}

pub(super) fn f520(point: f32, origin: f32, ppu: f32) -> f32 {
    (point - origin) * (1.0 / ppu)
}

pub(super) fn f292(candidate: f32, expected: f32, export: impl Fn(f32) -> f32) -> Option<f32> {
    if !candidate.is_finite() || !expected.is_finite() {
        return None;
    }
    if export(candidate) == expected {
        return Some(candidate);
    }
    let ordered = |v: f32| {
        let b = v.to_bits();
        if b >> 31 == 0 { b ^ 0x8000_0000 } else { !b }
    };
    let value = |b: u32| f32::from_bits(if b >> 31 != 0 { b ^ 0x8000_0000 } else { !b });
    let lower_bound = |strict: bool| {
        let mut lo = ordered(-f32::MAX) as u64;
        let mut hi = ordered(f32::MAX) as u64 + 1;
        while lo < hi {
            let mid = (lo + hi) / 2;
            let result = export(value(mid as u32));
            if result < expected || (strict && result == expected) {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        lo
    };
    let begin = lower_bound(false);
    let end = lower_bound(true);
    if begin >= end {
        return None;
    }
    let result = value((ordered(candidate) as u64).clamp(begin, end - 1) as u32);
    (result.is_finite() && export(result) == expected).then_some(result)
}
