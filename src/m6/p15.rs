use super::*;

pub fn f448(sidecar: &T154) -> Result<Value, crate::m2::T150> {
    let mut bytes = Vec::new();
    crate::m2::f719(&mut bytes, sidecar.width, sidecar.height, &sidecar.layers)?;
    Ok(f189(&sidecar.path, bytes))
}

pub(super) fn f189(path: &str, bytes: Vec<u8>) -> Value {
    if bytes.len() > K082 {
        log::warn!(
            "embedded psdBytes for {} is {} bytes, above {} byte archival warning threshold",
            path,
            bytes.len(),
            K082
        );
    }
    Value::ByteArray(bytes.into_iter().map(|byte| byte as i8).collect())
}

pub fn f356(version: crate::m3::Version) -> i32 {
    match version {
        crate::m3::Version::V3_00 => 3000,
        crate::m3::Version::V3_03 => 3030,
        crate::m3::Version::V4_00 => 400000,
        crate::m3::Version::V4_02 => 4020000,
        crate::m3::Version::V5_00 => 5000000,
        crate::m3::Version::V5_03 => 5030000,
    }
}

pub fn convert(
    moc: &T076,
    textures: &[T239],
    model3_json: Option<&serde_json::Value>,
    physics_json: Option<&serde_json::Value>,
    display_info_json: Option<&serde_json::Value>,
) -> T026 {
    f146(
        moc,
        textures,
        model3_json,
        physics_json,
        display_info_json,
        &T025::default(),
    )
}

pub fn f146(
    moc: &T076,
    textures: &[T239],
    model3_json: Option<&serde_json::Value>,
    physics_json: Option<&serde_json::Value>,
    display_info_json: Option<&serde_json::Value>,
    options: &T025,
) -> T026 {
    let output = T027::new(
        T087::V002(moc),
        textures,
        model3_json,
        physics_json,
        display_info_json,
        options,
    )
    .run();

    let missing = f636(&output.document);
    if !missing.is_empty() {
        let mut sorted: Vec<_> = missing.into_iter().collect();
        sorted.sort();
        eprintln!(
            "WARNING: {} class name(s) used in XML output but missing from import list:",
            sorted.len()
        );
        for name in &sorted {
            eprintln!("  - {name}");
        }
        eprintln!("Add their fully-qualified names to import_list() in converter/mod.rs");
    }

    output
}

pub fn f624(
    moc: &T076,
    textures: &[T239],
    model3_json: Option<&serde_json::Value>,
    physics_json: Option<&serde_json::Value>,
    display_info_json: Option<&serde_json::Value>,
    options: &T025,
) -> Result<T026, T024> {
    f622(
        T087::V002(moc),
        textures,
        model3_json,
        physics_json,
        display_info_json,
        options,
        false,
    )
    .map(T217::f289)
}

pub fn f623(
    source: &T078,
    textures: &[T239],
    model3_json: Option<&serde_json::Value>,
    physics_json: Option<&serde_json::Value>,
    display_info_json: Option<&serde_json::Value>,
    options: &T025,
) -> Result<T217, T024> {
    f622(
        T087::Source(source),
        textures,
        model3_json,
        physics_json,
        display_info_json,
        options,
        true,
    )
}

pub(super) fn f622(
    input: T087<'_>,
    textures: &[T239],
    model3_json: Option<&serde_json::Value>,
    physics_json: Option<&serde_json::Value>,
    display_info_json: Option<&serde_json::Value>,
    options: &T025,
    include_psd_masks: bool,
) -> Result<T217, T024> {
    f682(textures, options)?;
    let output = T027::new(
        input,
        textures,
        model3_json,
        physics_json,
        display_info_json,
        options,
    )
    .f625(include_psd_masks)?;

    let missing = f636(&output.document);
    if !missing.is_empty() {
        let mut sorted: Vec<_> = missing.into_iter().collect();
        sorted.sort();
        eprintln!(
            "WARNING: {} class name(s) used in XML output but missing from import list:",
            sorted.len()
        );
        for name in &sorted {
            eprintln!("  - {name}");
        }
        eprintln!("Add their fully-qualified names to import_list() in converter/mod.rs");
    }

    Ok(output)
}

pub(super) fn f128(value: &Value, names: &mut HashSet<String>) {
    match value {
        Value::Object(obj) => {
            names.insert(obj.class_name.clone());
            for field in &obj.fields {
                f128(&field.value, names);
            }
        }
        Value::Enum { class_name, .. } => {
            names.insert(class_name.clone());
        }
        Value::SharedRef(shared) => {
            f128(&shared.value, names);
        }
        Value::List(items) | Value::Set(items) => {
            for item in items {
                f128(item, names);
            }
        }
        Value::Map(entries) => {
            for (k, v) in entries {
                f128(k, names);
                f128(v, names);
            }
        }
        _ => {}
    }
}

pub(super) fn f636(doc: &T036) -> HashSet<String> {
    let import_simple: HashSet<&str> = doc
        .imports
        .iter()
        .map(|fqn| fqn.rsplit(['.', '$']).next().unwrap_or(fqn))
        .collect();

    let mut used = HashSet::new();
    f128(&doc.main, &mut used);
    for shared in &doc.shared {
        f128(&shared.value, &mut used);
    }

    used.into_iter()
        .filter(|name| !import_simple.contains(name.as_str()))
        .collect()
}

pub(super) fn f551<T: Clone>(arr: &[T], begin: usize, count: usize) -> Option<Vec<T>> {
    let end = begin.checked_add(count)?;
    if end <= arr.len() {
        Some(arr[begin..end].to_vec())
    } else {
        None
    }
}

pub(super) fn f008(affine: T001) -> Value {
    obj_a(
        "CAffine",
        &[
            ("m00", &affine.m00.to_string()),
            ("m01", &affine.m01.to_string()),
            ("m02", &affine.m02.to_string()),
            ("m10", &affine.m10.to_string()),
            ("m11", &affine.m11.to_string()),
            ("m12", &affine.m12.to_string()),
        ],
        vec![],
    )
}

pub(super) fn fld(name: &str, value: Value) -> T044 {
    T044 {
        name: name.to_string(),
        value,
    }
}

pub(super) fn obj(class: &str, fields: Vec<T044>) -> Value {
    Value::Object(T119 {
        class_name: class.to_string(),
        attributes: Vec::new(),
        fields,
    })
}

pub(super) fn obj_a(class: &str, attrs: &[(&str, &str)], fields: Vec<T044>) -> Value {
    Value::Object(T119 {
        class_name: class.to_string(),
        attributes: attrs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
        fields,
    })
}

pub(super) fn f099(size: u32) -> u32 {
    ((size.saturating_add(63)) / 64).max(1) * 64
}

pub(super) fn f100(image_resource_id: &str, raw_width: u32, raw_height: u32) -> Value {
    let cached_width = f099(raw_width);
    let cached_height = f099(raw_height);
    let scale_x = raw_width as f32 / cached_width as f32;
    let scale_y = raw_height as f32 / cached_height as f32;

    f101(
        image_resource_id,
        raw_width,
        raw_height,
        64,
        scale_x,
        scale_y,
    )
}

pub(crate) fn f101(
    image_resource_id: &str,
    raw_width: u32,
    raw_height: u32,
    mipmap_level: i32,
    scale_x: f32,
    scale_y: f32,
) -> Value {
    obj(
        "CCachedImageManager",
        vec![
            fld(
                "defaultCacheType",
                Value::Enum {
                    class_name: "CachedImageType".into(),
                    variant: "SCALE_1".into(),
                },
            ),
            fld("rawImage", sref("CImageResource", image_resource_id)),
            fld(
                "cachedImages",
                Value::List(vec![obj(
                    "CCachedImage",
                    vec![
                        fld(
                            "_cachedImageResource",
                            sref("CImageResource", image_resource_id),
                        ),
                        fld("isSharedImage", Value::Bool(true)),
                        fld(
                            "rawImageSize",
                            obj_a(
                                "CSize",
                                &[
                                    ("width", &raw_width.to_string()),
                                    ("height", &raw_height.to_string()),
                                ],
                                vec![],
                            ),
                        ),
                        fld("reductionRatio", Value::Int(1)),
                        fld("mipmapLevel", Value::Int(mipmap_level)),
                        fld("hasMargin", Value::Bool(false)),
                        fld("isCleaned", Value::Bool(false)),
                        fld(
                            "transformRawImageToCachedImage",
                            obj_a(
                                "CAffine",
                                &[
                                    ("m00", &format!("{scale_x}")),
                                    ("m01", "0"),
                                    ("m02", "0"),
                                    ("m10", "0"),
                                    ("m11", &format!("{scale_y}")),
                                    ("m12", "0"),
                                ],
                                vec![],
                            ),
                        ),
                    ],
                )]),
            ),
            fld("requiredMipmapLevel", Value::Int(64)),
        ],
    )
}

pub(super) fn sref(class: &str, id: &str) -> Value {
    Value::SharedRef(Box::new(T216 {
        id: id.to_string(),
        value: Value::Object(T119::new(class)),
    }))
}

pub(super) fn ac_form(form_guid_id: &str, source_class: &str, source_id: &str) -> Value {
    obj(
        "ACForm",
        vec![
            fld("guid", sref("CFormGuid", form_guid_id)),
            fld("isAnimatedForm", Value::Bool(false)),
            fld("isLocalAnimatedForm", Value::Bool(false)),
            fld("_source", sref(source_class, source_id)),
            fld("name", Value::Null),
            fld("notes", Value::String(String::new())),
        ],
    )
}

pub(super) fn make_uuid(category: u32, index: usize) -> String {
    format!(
        "{:08x}-{:04x}-4001-8000-{:012x}",
        category,
        ((index >> 32) & 0xFFFF) as u16,
        index & 0xFFFF_FFFF_FFFF
    )
}

pub(super) fn fmt_f32(v: f32) -> String {
    if v.fract() == 0.0 && v.is_finite() {
        format!("{:.1}", v)
    } else {
        v.to_string()
    }
}

pub(super) struct T027<'a> {
    pub(super) moc: &'a T076,
    pub(super) art_mesh_materials: Option<&'a [T006]>,
    pub(super) offscreen_parts: Option<&'a T122>,
    pub(super) scalar_morphs: Option<&'a T208>,
    pub(super) textures: &'a [T239],
    pub(super) model3_json: Option<&'a serde_json::Value>,
    pub(super) physics_json: Option<&'a serde_json::Value>,
    pub(super) physics_bindings: Vec<T136>,
    pub(super) display_info_json: Option<&'a serde_json::Value>,
    pub(super) parameter_default_overrides: HashMap<String, f32>,
    pub(super) extra_part_ids: HashSet<String>,
    pub(super) embed_synthetic_layers: bool,
    pub(super) synthetic_psd: Option<T235>,
    pub(super) embed_psd_bytes: bool,
    pub(super) shared: Vec<T216>,
    pub(super) next_id: u32,

    pub(super) pb_to_param: Vec<i32>,

    pub(super) param_guid_ids: Vec<String>,
    pub(super) art_mesh_guid_ids: Vec<String>,
    pub(super) deformer_guid_ids: Vec<String>,
    pub(super) part_guid_ids: Vec<String>,
    pub(super) glue_guid_ids: Vec<String>,
    pub(super) root_deformer_guid_id: String,
    pub(super) not_initialized_deformer_guid_id: String,

    pub(super) coord_deformer_local_id: String,
    pub(super) coord_basic_coord_id: String,
    pub(super) coord_canvas_id: String,

    pub(super) ppu: f32,
    pub(super) canvas_origin_x: f32,
    pub(super) canvas_origin_y: f32,
    pub(super) display_canvas: T035,
}

pub(super) fn f583(children: &mut [T124]) {
    children.sort_by(|a, b| match (a.traversal_rank, b.traversal_rank) {
        (Some(a_rank), Some(b_rank)) => a_rank
            .cmp(&b_rank)
            .then_with(|| a.stable_index.cmp(&b.stable_index)),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => a.stable_index.cmp(&b.stable_index),
    });
}

pub(super) fn f403(mut children: Vec<T124>) -> Vec<Value> {
    f583(&mut children);
    children.into_iter().map(|child| child.value).collect()
}

impl<'a> T027<'a> {
    pub(super) fn new(
        input: T087<'a>,
        textures: &'a [T239],
        model3_json: Option<&'a serde_json::Value>,
        physics_json: Option<&'a serde_json::Value>,
        display_info_json: Option<&'a serde_json::Value>,
        options: &'a T025,
    ) -> Self {
        let (moc, art_mesh_materials, offscreen_parts, scalar_morphs) = match input {
            T087::V002(moc) => (moc, None, None, None),
            T087::Source(source) => (
                source.model(),
                source.art_mesh_materials(),
                source.offscreen_parts(),
                source.scalar_morphs(),
            ),
        };

        let n_pb = moc.parameter_bindings.keys_sources_begin.len();
        let mut pb_to_param = vec![-1i32; n_pb];
        for (p, _) in moc.parameters.ids.iter().enumerate() {
            let begin = moc.parameters.parameter_binding_sources_begin[p] as usize;
            let count = moc.parameters.parameter_binding_sources_count[p] as usize;
            for pb in begin..begin.saturating_add(count) {
                if pb < n_pb {
                    pb_to_param[pb] = p as i32;
                }
            }
        }

        let mut parameter_default_overrides = options.parameter_default_overrides.clone();
        let (physics_json, physics_bindings) = match physics_json {
            Some(json) => match f043(json, &moc.parameters.ids) {
                Ok(bindings) => {
                    for setting in &bindings {
                        for row in setting.inputs.iter().chain(&setting.outputs).flatten() {
                            parameter_default_overrides.remove(&moc.parameters.ids[row.parameter]);
                        }
                    }
                    (Some(json), bindings)
                }
                Err(why) => {
                    log::warn!("Editable Physics omitted: {why}");
                    (None, Vec::new())
                }
            },
            None => (None, Vec::new()),
        };
        Self {
            moc,
            art_mesh_materials,
            offscreen_parts,
            scalar_morphs,
            textures,
            model3_json,
            physics_json,
            display_info_json,
            parameter_default_overrides,
            physics_bindings,
            extra_part_ids: options.extra_part_ids.clone(),
            embed_synthetic_layers: options.embed_synthetic_layers,
            synthetic_psd: options.synthetic_psd.clone(),
            embed_psd_bytes: options.embed_psd_bytes,
            shared: Vec::with_capacity(4096),
            next_id: 1,
            pb_to_param,
            param_guid_ids: Vec::new(),
            art_mesh_guid_ids: Vec::new(),
            deformer_guid_ids: Vec::new(),
            part_guid_ids: Vec::new(),
            glue_guid_ids: Vec::new(),
            root_deformer_guid_id: String::new(),
            not_initialized_deformer_guid_id: String::new(),
            coord_deformer_local_id: String::new(),
            coord_basic_coord_id: String::new(),
            coord_canvas_id: String::new(),
            ppu: moc.canvas.pixels_per_unit,
            canvas_origin_x: moc.canvas.origin_x,
            canvas_origin_y: moc.canvas.origin_y,
            display_canvas: T035::f380(moc),
        }
    }

    pub(super) fn f010(&mut self) -> String {
        let id = format!("#{}", self.next_id);
        self.next_id += 1;
        id
    }

    pub(super) fn f456(&mut self, id: String, value: Value) {
        self.shared.push(T216 { id, value });
    }

    pub(super) fn f457(&mut self, value: Value) -> String {
        let id = self.f010();
        self.f456(id.clone(), value);
        id
    }

    pub(super) fn f493(&mut self, class: &str, uuid: &str) -> String {
        let val = obj_a(class, &[("uuid", uuid), ("note", "")], vec![]);
        self.f457(val)
    }

    pub(super) fn f230(&self, param_id: &str) -> Option<&str> {
        self.moc
            .parameters
            .ids
            .iter()
            .position(|id| id == param_id)
            .and_then(|idx| self.param_guid_ids.get(idx))
            .map(|id| id.as_str())
    }

    pub(super) fn f606(&self) -> Option<&T238> {
        let config = self.synthetic_psd.as_ref()?;
        match config.mode {
            T233::SingleFile => config.model_path.as_ref(),
            T233::PerTexture => None,
        }
    }

    pub(super) fn f607(&self, texture_index: usize) -> Option<&T238> {
        let config = self.synthetic_psd.as_ref()?;
        match config.mode {
            T233::SingleFile => None,
            T233::PerTexture => config.texture_paths.get(texture_index),
        }
    }

    pub(super) fn f420(&self, part_idx: usize) -> bool {
        self.moc
            .draw_order_group_objects
            .types
            .iter()
            .enumerate()
            .any(|(obj_idx, &object_type)| {
                object_type == 1
                    && self
                        .moc
                        .draw_order_group_objects
                        .indices
                        .get(obj_idx)
                        .copied()
                        == Some(part_idx as i32)
                    && self
                        .moc
                        .draw_order_group_objects
                        .self_indices
                        .get(obj_idx)
                        .copied()
                        .unwrap_or(-1)
                        >= 0
            })
    }

    pub(super) fn f578(
        &self,
        model3: &serde_json::Value,
        name: &str,
        backing: &HashMap<&str, Option<usize>>,
    ) -> Option<Vec<Value>> {
        let mut groups =
            model3.get("Groups")?.as_array()?.iter().filter(|group| {
                group.get("Name").and_then(serde_json::Value::as_str) == Some(name)
            });
        let group = groups.next()?;
        if groups.next().is_some()
            || group.get("Target").and_then(serde_json::Value::as_str) != Some("Parameter")
        {
            return None;
        }
        let ids = group.get("Ids")?.as_array()?;
        if ids.is_empty() {
            return None;
        }
        ids.iter()
            .map(|id| {
                let id = id.as_str().filter(|id| !id.is_empty())?;
                let index = (*backing.get(id)?)?;
                Some(sref("CParameterGuid", self.param_guid_ids.get(index)?))
            })
            .collect()
    }

    pub(super) fn f060(&self) -> Value {
        let mut entries: Vec<(Value, Value)> = Vec::new();

        let Some(model3_json) = self.model3_json else {
            return obj(
                "CEffectParameterGroups",
                vec![fld("_parameterGroups", Value::Map(vec![]))],
            );
        };

        let bindings = f011(model3_json, &self.moc.parameters.ids);
        let mut backing = HashMap::new();
        for (index, id) in self.moc.parameters.ids.iter().enumerate() {
            backing
                .entry(id.as_str())
                .and_modify(|index| *index = None)
                .or_insert(Some(index));
        }
        for (binding, effect_name, effect_variant) in [
            (&bindings.eye_blink, "EyeBlink", "EYE_BLINK"),
            (&bindings.lip_sync, "LipSync", "LIPSYNC"),
        ] {
            let guid_refs: Vec<Value> = self
                .f578(model3_json, effect_name, &backing)
                .unwrap_or_else(|| {
                    binding
                        .parameter_ids
                        .iter()
                        .filter_map(|param_id| self.f230(param_id))
                        .map(|guid_id| sref("CParameterGuid", guid_id))
                        .collect()
                });

            if guid_refs.is_empty() {
                continue;
            }

            entries.push((
                Value::Enum {
                    class_name: "EffectParameterType".into(),
                    variant: effect_variant.into(),
                },
                Value::List(guid_refs),
            ));
        }

        obj(
            "CEffectParameterGroups",
            vec![fld("_parameterGroups", Value::Map(entries))],
        )
    }

    pub(super) fn f139(&self) -> T035 {
        let nominal_w = self.moc.canvas.width;
        let nominal_h = self.moc.canvas.height;
        let pad_l = (nominal_w * K038).max(K037);
        let pad_t = (nominal_h * K038).max(K037);
        let pad_r = pad_l;
        let pad_b = pad_t;

        T035 {
            pixel_width: (nominal_w + pad_l + pad_r).ceil() as i32,
            pixel_height: (nominal_h + pad_t + pad_b).ceil() as i32,
            shift_x: pad_l,
            shift_y: pad_t,
        }
    }

    pub(super) fn f070(&self) -> Value {
        let version = match self.moc.header.version {
            crate::m3::Version::V3_00 => "VERSION_30",
            crate::m3::Version::V3_03 => "VERSION_33",
            crate::m3::Version::V4_00 => "VERSION_40",
            crate::m3::Version::V4_02 => "VERSION_42",
            crate::m3::Version::V5_00 => "VERSION_50",
            crate::m3::Version::V5_03 => "VERSION_53",
        };

        p3::T086 {
            version,
            include_invisible: false,
            physics: self.physics_json.is_some(),
            display_info: self.display_info_json.is_some(),
            normal_origin: self.f213(),
            pixels_per_unit: self.moc.canvas.pixels_per_unit,
        }
        .f290()
    }

    pub(super) fn f213(&self) -> (f32, f32) {
        let normal_origin_x = if self.display_canvas.pixel_width > 0 {
            (self.moc.canvas.origin_x + self.display_canvas.shift_x)
                / self.display_canvas.pixel_width as f32
        } else {
            0.5
        };
        let normal_origin_y = if self.display_canvas.pixel_height > 0 {
            (self.moc.canvas.origin_y + self.display_canvas.shift_y)
                / self.display_canvas.pixel_height as f32
        } else {
            0.5
        };

        (normal_origin_x, normal_origin_y)
    }

    pub(super) fn f518(&self, raw: &[f32]) -> Vec<f32> {
        let mut points = f354(raw, self.ppu, self.canvas_origin_x, self.canvas_origin_y);
        f577(
            &mut points,
            self.display_canvas.shift_x,
            self.display_canvas.shift_y,
        );
        points
    }

    pub(super) fn f523(
        &self,
        def: usize,
        row: usize,
        raw: &[f32],
        backed: bool,
    ) -> Result<(Vec<f32>, bool), T024> {
        let mut points = self.f518(raw);
        let changed = if self.f272(0, row) {
            self.f515(&self.moc.deformers.ids[def], row, raw, &mut points, false)?
        } else {
            backed && self.f517(raw, &mut points)
        };
        Ok((points, changed))
    }

    pub(super) fn f522(&self, def: usize, row: usize, raw: [f32; 2]) -> Result<[f32; 2], T024> {
        let (x, y) = f353(
            raw[0],
            raw[1],
            self.ppu,
            self.canvas_origin_x,
            self.canvas_origin_y,
        );
        let mut origin = [
            x + self.display_canvas.shift_x,
            y + self.display_canvas.shift_y,
        ];
        if self.f272(1, row) {
            self.f515(&self.moc.deformers.ids[def], row, &raw, &mut origin, false)?;
        } else if row < self.moc.rotation_deformer_keyforms.origin_x.len()
            && row < self.moc.rotation_deformer_keyforms.origin_y.len()
        {
            self.f517(&raw, &mut origin);
        }
        Ok(origin)
    }

    pub(super) fn f491(&mut self) {
        let moc = self.moc;
        self.root_deformer_guid_id = self.f493("CDeformerGuid", K091);
        self.not_initialized_deformer_guid_id = self.f493("CDeformerGuid", K075);
        for i in 0..moc.parameters.ids.len() {
            let id = self.f493("CParameterGuid", &make_uuid(K018, i));
            self.param_guid_ids.push(id);
        }
        for i in 0..moc.art_meshes.ids.len() {
            let id = self.f493("CDrawableGuid", &make_uuid(K008, i));
            self.art_mesh_guid_ids.push(id);
        }
        for i in 0..moc.deformers.ids.len() {
            let id = self.f493("CDeformerGuid", &make_uuid(K009, i));
            self.deformer_guid_ids.push(id);
        }
        for i in 0..moc.parts.ids.len() {
            let id = self.f493("CPartGuid", &make_uuid(K020, i));
            self.part_guid_ids.push(id);
        }
        for i in 0..moc.glue.ids.len() {
            let id = self.f493("CAffecterGuid", &make_uuid(K012, i));
            self.glue_guid_ids.push(id);
        }
    }

    pub(super) fn f077(&self) -> HashMap<usize, Vec<Value>> {
        let moc = self.moc;
        let art_mesh_ranks = self.f021();
        let part_ranks = self.f421(&art_mesh_ranks);
        let mut children: HashMap<usize, Vec<T124>> = HashMap::new();
        let mut stable_index = 0usize;

        for (i, &p) in moc.parts.parent_part_indices.iter().enumerate() {
            if i >= self.part_guid_ids.len() || p < 0 {
                continue;
            }
            let traversal_rank = part_ranks.get(i).copied().flatten();
            children.entry(p as usize).or_default().push(T124 {
                value: sref("CPartGuid", &self.part_guid_ids[i]),
                traversal_rank,
                stable_index,
            });
            stable_index += 1;
        }
        for (i, &p) in moc.deformers.parent_part_indices.iter().enumerate() {
            if i >= self.deformer_guid_ids.len() || p < 0 {
                continue;
            }
            children.entry(p as usize).or_default().push(T124 {
                value: sref("CDeformerGuid", &self.deformer_guid_ids[i]),
                traversal_rank: None,
                stable_index,
            });
            stable_index += 1;
        }
        for (i, &p) in moc.art_meshes.parent_part_indices.iter().enumerate() {
            if i >= self.art_mesh_guid_ids.len() || p < 0 {
                continue;
            }
            let traversal_rank = art_mesh_ranks.get(i).copied().flatten();
            children.entry(p as usize).or_default().push(T124 {
                value: sref("CDrawableGuid", &self.art_mesh_guid_ids[i]),
                traversal_rank,
                stable_index,
            });
            stable_index += 1;
        }

        for i in 0..moc.glue.ids.len() {
            if i >= self.glue_guid_ids.len() {
                continue;
            }
            let ma = moc.glue.art_mesh_indices_a[i];
            if ma >= 0 && (ma as usize) < moc.art_meshes.parent_part_indices.len() {
                let pp = moc.art_meshes.parent_part_indices[ma as usize];
                if pp < 0 {
                    continue;
                }
                children.entry(pp as usize).or_default().push(T124 {
                    value: sref("CAffecterGuid", &self.glue_guid_ids[i]),
                    traversal_rank: None,
                    stable_index,
                });
                stable_index += 1;
            }
        }
        children
            .into_iter()
            .map(|(part_idx, values)| (part_idx, f403(values)))
            .collect()
    }

    pub(super) fn f021(&self) -> Vec<Option<usize>> {
        self.f179().0
    }

    pub(super) fn f179(&self) -> (Vec<Option<usize>>, Vec<Option<usize>>) {
        let moc = self.moc;
        let mut art_mesh_ranks = vec![None; moc.art_meshes.ids.len()];
        let mut part_group_ranks = vec![None; moc.parts.ids.len()];

        for group_idx in 0..moc.draw_order_groups.object_sources_begin.len() {
            let begin = moc.draw_order_groups.object_sources_begin[group_idx].max(0) as usize;
            let count = moc.draw_order_groups.object_sources_count[group_idx].max(0) as usize;
            let end = begin
                .saturating_add(count)
                .min(moc.draw_order_group_objects.types.len())
                .min(moc.draw_order_group_objects.indices.len());
            let group_len = end.saturating_sub(begin);

            for (local_index, obj_idx) in (begin..end).enumerate() {
                let rank = group_len - 1 - local_index;
                let object_index = moc.draw_order_group_objects.indices[obj_idx];
                match moc.draw_order_group_objects.types[obj_idx] {
                    0 if object_index >= 0 && (object_index as usize) < art_mesh_ranks.len() => {
                        art_mesh_ranks[object_index as usize] = Some(rank);
                    }
                    1 if object_index >= 0 && (object_index as usize) < part_group_ranks.len() => {
                        part_group_ranks[object_index as usize] = Some(rank);
                    }
                    _ => {}
                }
            }
        }

        (art_mesh_ranks, part_group_ranks)
    }

    pub(super) fn f421(&self, art_mesh_ranks: &[Option<usize>]) -> Vec<Option<usize>> {
        let (_, part_group_ranks) = self.f179();

        fn f462(
            part_idx: usize,
            moc: &T076,
            art_mesh_ranks: &[Option<usize>],
            part_group_ranks: &[Option<usize>],
            memo: &mut [Option<Option<usize>>],
        ) -> Option<usize> {
            if let Some(cached) = memo[part_idx] {
                return cached;
            }

            if let Some(rank) = part_group_ranks.get(part_idx).copied().flatten() {
                memo[part_idx] = Some(Some(rank));
                return Some(rank);
            }

            let mut best: Option<usize> = None;
            for (child_part_idx, &parent_idx) in moc.parts.parent_part_indices.iter().enumerate() {
                if parent_idx == part_idx as i32
                    && let Some(rank) =
                        f462(child_part_idx, moc, art_mesh_ranks, part_group_ranks, memo)
                {
                    best = Some(best.map_or(rank, |current| current.min(rank)));
                }
            }
            for (art_idx, &parent_idx) in moc.art_meshes.parent_part_indices.iter().enumerate() {
                if parent_idx == part_idx as i32
                    && let Some(rank) = art_mesh_ranks.get(art_idx).copied().flatten()
                {
                    best = Some(best.map_or(rank, |current| current.min(rank)));
                }
            }
            memo[part_idx] = Some(best);
            best
        }

        let mut memo = vec![None; self.moc.parts.ids.len()];
        for part_idx in 0..self.moc.parts.ids.len() {
            f462(
                part_idx,
                self.moc,
                art_mesh_ranks,
                &part_group_ranks,
                &mut memo,
            );
        }
        memo.into_iter().map(|entry| entry.flatten()).collect()
    }

    pub(super) fn f492(&mut self, base: usize, count: usize) -> Vec<String> {
        (0..count)
            .map(|i| self.f493("CFormGuid", &make_uuid(K011, base + i)))
            .collect()
    }

    pub(super) fn f458(&mut self, form_guid_ids: &[String]) -> String {
        let mut fields = vec![
            fld(
                "keyformsOnGrid",
                Value::List(
                    form_guid_ids
                        .first()
                        .map(|form_guid_id| {
                            obj(
                                "KeyformOnGrid",
                                vec![
                                    fld(
                                        "accessKey",
                                        obj(
                                            "KeyformGridAccessKey",
                                            vec![fld("_keyOnParameterList", Value::List(vec![]))],
                                        ),
                                    ),
                                    fld("keyformGuid", sref("CFormGuid", form_guid_id)),
                                ],
                            )
                        })
                        .into_iter()
                        .collect(),
                ),
            ),
            fld("keyformBindings", Value::List(vec![])),
        ];
        if let Some(form_guid_id) = form_guid_ids.first() {
            fields.push(fld("initialKeyform", sref("CFormGuid", form_guid_id)));
        }
        self.f457(obj("KeyformGridSource", fields))
    }

    pub(super) fn f066(
        &mut self,
        kb_idx: i32,
        form_guid_ids: &[String],
        source_name: &str,
    ) -> (String, Vec<usize>) {
        if kb_idx < 0 {
            let id = self.f458(form_guid_ids);
            return (id, (0..form_guid_ids.len()).collect());
        }

        let kb = kb_idx as usize;
        let moc = self.moc;
        if kb
            >= moc
                .keyform_bindings
                .parameter_binding_index_sources_begin
                .len()
        {
            let id = self.f458(form_guid_ids);
            return (id, (0..form_guid_ids.len()).collect());
        }
        let pbi_begin = moc.keyform_bindings.parameter_binding_index_sources_begin[kb] as usize;
        let pbi_count = moc.keyform_bindings.parameter_binding_index_sources_count[kb] as usize;

        let grid_id = self.f010();

        let mut raw_key_counts: Vec<usize> = Vec::with_capacity(pbi_count);
        let mut binding_param_guids: Vec<String> = Vec::with_capacity(pbi_count);
        let mut binding_names: Vec<String> = Vec::with_capacity(pbi_count);
        let mut raw_binding_keys: Vec<Vec<f32>> = Vec::with_capacity(pbi_count);

        for offset in 0..pbi_count {
            let pbi_pos = pbi_begin + offset;
            if pbi_pos >= moc.parameter_binding_indices.len() {
                break;
            }
            let pb_idx = moc.parameter_binding_indices[pbi_pos] as usize;
            if pb_idx >= moc.parameter_bindings.keys_sources_begin.len() {
                continue;
            }
            let k_begin = moc.parameter_bindings.keys_sources_begin[pb_idx] as usize;
            let k_count = moc.parameter_bindings.keys_sources_count[pb_idx] as usize;

            let raw_keys: Vec<f32> = f551(&moc.keys, k_begin, k_count)
                .unwrap_or_default()
                .to_vec();
            if raw_keys.is_empty() {
                continue;
            }
            let param_idx = self.pb_to_param.get(pb_idx).copied().unwrap_or(-1);

            raw_key_counts.push(raw_keys.len());
            raw_binding_keys.push(raw_keys);

            let pgid = if param_idx >= 0 && (param_idx as usize) < self.param_guid_ids.len() {
                self.param_guid_ids[param_idx as usize].clone()
            } else {
                "#0".to_string()
            };
            let pname = if param_idx >= 0 && (param_idx as usize) < moc.parameters.ids.len() {
                moc.parameters.ids[param_idx as usize].clone()
            } else {
                String::new()
            };
            binding_param_guids.push(pgid);
            binding_names.push(pname);
        }

        let mut on_grid: Vec<Value> = Vec::new();
        let kf_perm: Vec<usize>;
        let mut binding_ids: Vec<String> = Vec::with_capacity(raw_key_counts.len());

        if raw_key_counts.is_empty() {
            kf_perm = (0..form_guid_ids.len()).collect();
            if let Some(fid) = form_guid_ids.first() {
                on_grid.push(obj(
                    "KeyformOnGrid",
                    vec![
                        fld(
                            "accessKey",
                            obj(
                                "KeyformGridAccessKey",
                                vec![fld("_keyOnParameterList", Value::List(vec![]))],
                            ),
                        ),
                        fld("keyformGuid", sref("CFormGuid", fid)),
                    ],
                ));
            }
        } else {
            let actual = form_guid_ids.len();
            let total_raw_combinations: usize = raw_key_counts.iter().product();
            let computed_perm = f305(moc, kb_idx, actual);
            kf_perm = if computed_perm.len() == actual {
                computed_perm
            } else {
                (0..actual).collect()
            };
            let mut form_raw_key_indices: Vec<Vec<usize>> = Vec::with_capacity(actual);
            let mut used_raw_key_indices: Vec<Vec<bool>> = raw_binding_keys
                .iter()
                .map(|keys| vec![false; keys.len()])
                .collect();

            for &raw_form_idx in &kf_perm {
                let raw_form_idx = if total_raw_combinations == 0 {
                    raw_form_idx
                } else {
                    raw_form_idx.min(total_raw_combinations.saturating_sub(1))
                };
                let mut rem = raw_form_idx;
                let mut raw_key_indices = Vec::with_capacity(raw_key_counts.len());
                for dim in 0..raw_key_counts.len() {
                    let raw_key_count = raw_key_counts[dim];
                    if raw_key_count == 0 {
                        continue;
                    }
                    let raw_key_idx = rem % raw_key_count;
                    rem /= raw_key_count;
                    if let Some(used) = used_raw_key_indices
                        .get_mut(dim)
                        .and_then(|indices| indices.get_mut(raw_key_idx))
                    {
                        *used = true;
                    }
                    raw_key_indices.push(raw_key_idx);
                }

                form_raw_key_indices.push(raw_key_indices);
            }

            let mut raw_to_serialized_key_indices: Vec<Vec<usize>> =
                Vec::with_capacity(raw_binding_keys.len());
            for dim in 0..raw_binding_keys.len() {
                let raw_keys = &raw_binding_keys[dim];
                let perm = f585(raw_keys);

                let used_sorted_raw_indices: Vec<usize> = perm
                    .into_iter()
                    .filter(|&raw_idx| {
                        used_raw_key_indices
                            .get(dim)
                            .and_then(|used| used.get(raw_idx))
                            .copied()
                            .unwrap_or(false)
                    })
                    .collect();

                if !used_sorted_raw_indices.is_sorted() {
                    log::warn!(
                        "{source_name}: reordered keys for parameter '{}' to preserve editable forms; Core playback may differ from the source MOC3",
                        binding_names[dim]
                    );
                }
                let mut raw_idx_to_serialized_idx = vec![usize::MAX; raw_keys.len()];
                for (serialized_idx, &raw_idx) in used_sorted_raw_indices.iter().enumerate() {
                    raw_idx_to_serialized_idx[raw_idx] = serialized_idx;
                }
                raw_to_serialized_key_indices.push(raw_idx_to_serialized_idx);

                let key_vals: Vec<Value> = used_sorted_raw_indices
                    .iter()
                    .map(|&raw_idx| Value::Float(raw_keys[raw_idx]))
                    .collect();
                let binding = obj(
                    "KeyformBindingSource",
                    vec![
                        fld("_gridSource", sref("KeyformGridSource", &grid_id)),
                        fld(
                            "parameterGuid",
                            sref("CParameterGuid", &binding_param_guids[dim]),
                        ),
                        fld("keys", Value::List(key_vals)),
                        fld(
                            "interpolationType",
                            Value::Enum {
                                class_name: "InterpolationType".into(),
                                variant: "LINEAR".into(),
                            },
                        ),
                        fld(
                            "extendedInterpolationType",
                            Value::Enum {
                                class_name: "ExtendedInterpolationType".into(),
                                variant: "LINEAR".into(),
                            },
                        ),
                        fld("insertPointCount", Value::Int(1)),
                        fld("extendedInterpolationScale", Value::Float(1.0)),
                        fld("description", Value::String(binding_names[dim].clone())),
                    ],
                );
                binding_ids.push(self.f457(binding));
            }

            for (grid_idx, raw_key_indices) in form_raw_key_indices.iter().enumerate() {
                let mut kops = Vec::with_capacity(raw_key_indices.len());
                for (dim, &raw_key_idx) in raw_key_indices.iter().enumerate() {
                    let serialized_key_idx = raw_to_serialized_key_indices[dim][raw_key_idx];
                    debug_assert_ne!(serialized_key_idx, usize::MAX);
                    kops.push(obj(
                        "KeyOnParameter",
                        vec![
                            fld("binding", sref("KeyformBindingSource", &binding_ids[dim])),
                            fld("keyIndex", Value::Int(serialized_key_idx as i32)),
                        ],
                    ));
                }

                let access_key = obj(
                    "KeyformGridAccessKey",
                    vec![fld("_keyOnParameterList", Value::List(kops))],
                );
                on_grid.push(obj(
                    "KeyformOnGrid",
                    vec![
                        fld("accessKey", access_key),
                        fld(
                            "keyformGuid",
                            sref("CFormGuid", &form_guid_ids[kf_perm[grid_idx]]),
                        ),
                    ],
                ));
            }
        }

        let binding_refs: Vec<Value> = binding_ids
            .iter()
            .map(|id| sref("KeyformBindingSource", id))
            .collect();

        let grid = obj(
            "KeyformGridSource",
            vec![
                fld("keyformsOnGrid", Value::List(on_grid)),
                fld("keyformBindings", Value::List(binding_refs)),
            ],
        );
        self.f456(grid_id.clone(), grid);
        (grid_id, kf_perm)
    }

    pub(super) fn f141(
        &self,
        name: &str,
        visible: bool,
        locked: bool,
        parent_part_idx: i32,
        top_level_parent_guid: Option<&str>,
        grid_id: &str,
        extensions: Vec<Value>,
    ) -> Value {
        let parent =
            if parent_part_idx >= 0 && (parent_part_idx as usize) < self.part_guid_ids.len() {
                sref("CPartGuid", &self.part_guid_ids[parent_part_idx as usize])
            } else if let Some(root_guid_id) = top_level_parent_guid {
                sref("CPartGuid", root_guid_id)
            } else {
                Value::Null
            };
        obj(
            "ACParameterControllableSource",
            vec![
                fld("localName", Value::String(name.to_string())),
                fld("isVisible", Value::Bool(visible)),
                fld("isLocked", Value::Bool(locked)),
                fld("parentGuid", parent),
                fld("keyformGridSource", sref("KeyformGridSource", grid_id)),
                fld("_extensions", Value::List(extensions)),
            ],
        )
    }

    pub(super) fn f097(
        &mut self,
        def_idx: usize,
        source_id: &str,
        positions: &[f32],
        col: i32,
        row: i32,
    ) -> String {
        let ext_id = self.f010();
        let ext_guid_id = self.f493("CExtensionGuid", &make_uuid(K010, K034 + def_idx));

        let original_shape = obj(
            "WarpDeformerOriginalShape",
            vec![
                fld("positions", Value::FloatArray(positions.to_vec())),
                fld("lastUpdatedTimeString", Value::String(K077.to_string())),
                fld("autoRefreshIsAvailable", Value::Bool(true)),
                fld(
                    "creationMethod",
                    Value::Enum {
                        class_name: "CreationMethod".into(),
                        variant: "AFTER_KEY_ADDED".into(),
                    },
                ),
                fld("col", Value::Int(col)),
                fld("row", Value::Int(row)),
            ],
        );

        let ext = obj(
            "CDeformerOriginalShapeExtension",
            vec![
                fld(
                    "super",
                    obj(
                        "ACExtension",
                        vec![
                            fld("guid", sref("CExtensionGuid", &ext_guid_id)),
                            fld("_owner", sref("CWarpDeformerSource", source_id)),
                        ],
                    ),
                ),
                fld("originalShape", original_shape),
            ],
        );
        self.f456(ext_id.clone(), ext);
        ext_id
    }

    pub(super) fn f084(
        &mut self,
        def_idx: usize,
        source_id: &str,
        positions: &[f32],
        base_angle: f32,
        global_angle_deg: f32,
        global_scale: f32,
        circle_radius_times_scale: f32,
        handle_length: f32,
        reflect_x: bool,
        reflect_y: bool,
    ) -> String {
        let ext_id = self.f010();
        let ext_guid_id = self.f493("CExtensionGuid", &make_uuid(K010, K035 + def_idx));

        let original_shape = obj(
            "RotationDeformerOriginalShape",
            vec![
                fld("positions", Value::FloatArray(positions.to_vec())),
                fld("lastUpdatedTimeString", Value::String(K077.to_string())),
                fld("autoRefreshIsAvailable", Value::Bool(true)),
                fld(
                    "creationMethod",
                    Value::Enum {
                        class_name: "CreationMethod".into(),
                        variant: "AFTER_KEY_ADDED".into(),
                    },
                ),
                fld("baseAngle", Value::Float(base_angle)),
                fld("globalAngle", Value::Float(global_angle_deg)),
                fld("globalScale", Value::Float(global_scale)),
                fld(
                    "circleRadiusTimesScale",
                    Value::Float(circle_radius_times_scale),
                ),
                fld("handleLength", Value::Float(handle_length)),
                fld("isReflectX", Value::Bool(reflect_x)),
                fld("isReflectY", Value::Bool(reflect_y)),
            ],
        );

        let ext = obj(
            "CDeformerOriginalShapeExtension",
            vec![
                fld(
                    "super",
                    obj(
                        "ACExtension",
                        vec![
                            fld("guid", sref("CExtensionGuid", &ext_guid_id)),
                            fld("_owner", sref("CRotationDeformerSource", source_id)),
                        ],
                    ),
                ),
                fld("originalShape", original_shape),
            ],
        );
        self.f456(ext_id.clone(), ext);
        ext_id
    }

    pub(super) fn f519(&self) -> Value {
        sref("CDeformerGuid", &self.root_deformer_guid_id)
    }

    pub(super) fn f390(&self) -> Value {
        sref("CDeformerGuid", &self.not_initialized_deformer_guid_id)
    }

    pub(super) fn f056(
        &mut self,
        i: usize,
        form_base: &mut usize,
        tex2d_ids: &[String],
        model_image_guid_ids: &[String],
        texture_atlas_guid_ids: &[String],
        deformer_canvas: &[T017],
        deformer_psd_default: &[T149],
        deformer_psd_placement: &[Option<T149>],
        root_part_guid_id: &str,
    ) -> Result<T008, T024> {
        let moc = self.moc;
        let (uvs, raw_indices) = moc.f023(i, |field, begin, count, len| {
            T024::SourceGraphInvalidRange {
                owner: format!("CArtMeshSource:{}", moc.art_meshes.ids[i]),
                field: field.to_string(),
                begin,
                end: begin.saturating_add(count),
                len,
            }
        })?;
        let n_verts = uvs.len() / 2;
        let indices = f347(raw_indices, n_verts, &moc.art_meshes.ids[i])?;
        let source_id = self.f010();
        let kb = moc.art_meshes.keyform_binding_indices[i];
        let kf_begin = moc.art_meshes.keyform_sources_begin[i] as usize;
        let kf_count = (moc.art_meshes.keyform_sources_count[i] as usize).min(
            moc.art_mesh_keyforms
                .opacities
                .len()
                .saturating_sub(kf_begin),
        );
        let effective_kf = kf_count.max(1);
        let morph_count = self.f260(true, i);
        let morph_base = if morph_count > 0 {
            Some(self.f557(&moc.art_meshes.ids[i], kb, kf_count)?)
        } else {
            None
        };
        let fgids = self.f492(*form_base, effective_kf + morph_count);
        *form_base += effective_kf + morph_count;
        let (grid_id, kf_perm) = self.f066(kb, &fgids[..effective_kf], &moc.art_meshes.ids[i]);

        let pp = moc.art_meshes.parent_part_indices[i];
        let vis = moc.art_meshes.is_visible[i] != 0;

        let pd = moc.art_meshes.parent_deformer_indices[i];
        let mb = moc.art_meshes.drawable_mask_sources_begin[i] as usize;
        let mc = moc.art_meshes.drawable_mask_sources_count[i] as usize;
        let mask_slice = f551(&moc.drawable_masks, mb, mc).unwrap_or_default();
        let clips: Vec<Value> = mask_slice
            .iter()
            .filter_map(|&mi| {
                if mi >= 0 && (mi as usize) < self.art_mesh_guid_ids.len() {
                    Some(sref("CDrawableGuid", &self.art_mesh_guid_ids[mi as usize]))
                } else {
                    None
                }
            })
            .collect();

        let (default_row, default_raw_positions_for_coord, default_draw_order, default_opacity) =
            if kf_count > 0 {
                let ki = f505(
                    moc,
                    &self.pb_to_param,
                    &self.parameter_default_overrides,
                    kb,
                    kf_begin,
                    kf_count,
                );
                let pb = *moc
                    .art_mesh_keyforms
                    .keyform_position_sources_begin
                    .get(ki)
                    .unwrap_or(&0) as usize;
                (
                    ki,
                    f551(&moc.keyform_positions, pb, n_verts * 2).unwrap_or_default(),
                    *moc.art_mesh_keyforms.draw_orders.get(ki).unwrap_or(&500.0) as i32,
                    *moc.art_mesh_keyforms.opacities.get(ki).unwrap_or(&1.0),
                )
            } else {
                (kf_begin, Vec::new(), 500, 1.0)
            };
        let detach_from_warp =
            pd >= 0 && f632(deformer_canvas, pd, &default_raw_positions_for_coord);
        let target_def = if detach_from_warp {
            if self
                .scalar_morphs
                .and_then(|m| m.colors.as_ref())
                .is_some_and(|c| c.affected_meshes[i])
            {
                return Err(self.f558(&moc.art_meshes.ids[i], "root-placement detachment breaks the morph geometry/opacity/color dependency parent chain"));
            }
            log::warn!(
                "ArtMesh '{}' uses root placement for editing instead of source warp '{}'; its runtime deformation and inherited opacity are not preserved",
                moc.art_meshes.ids[i],
                moc.deformers.ids[pd as usize],
            );
            Some(self.f519())
        } else if pd >= 0 && (pd as usize) < self.deformer_guid_ids.len() {
            Some(sref("CDeformerGuid", &self.deformer_guid_ids[pd as usize]))
        } else {
            Some(self.f519())
        };

        let mut keyforms = Vec::with_capacity(kf_count);
        let mut default_root_form = None;
        for (kf, &source_row) in kf_perm.iter().take(kf_count).enumerate() {
            let ki = kf_begin + source_row;
            let opacity = *moc.art_mesh_keyforms.opacities.get(ki).unwrap_or(&1.0);
            let draw_order = *moc.art_mesh_keyforms.draw_orders.get(ki).unwrap_or(&500.0) as i32;
            let begin = moc.art_mesh_keyforms.keyform_position_sources_begin.get(ki);
            let source = f551(
                &moc.keyform_positions,
                begin.copied().unwrap_or(0) as usize,
                n_verts * 2,
            );
            let backed = begin.is_some() && source.is_some();
            let raw_positions = source.unwrap_or_else(|| vec![0.0; n_verts * 2]);

            let (positions, kf_coord_id) = if pd < 0 {
                let mut px = self.f518(&raw_positions);
                if self.f272(2, ki) {
                    self.f515(
                        &moc.art_meshes.ids[i],
                        ki,
                        &raw_positions,
                        &mut px,
                        self.f293(i),
                    )?;
                } else if backed {
                    self.f517(&raw_positions, &mut px);
                }
                if ki == default_row && backed {
                    default_root_form = Some(kf);
                }
                (px, &self.coord_canvas_id)
            } else if detach_from_warp {
                let mut canvas_positions = raw_positions;
                f577(
                    &mut canvas_positions,
                    self.display_canvas.shift_x,
                    self.display_canvas.shift_y,
                );
                (canvas_positions, &self.coord_canvas_id)
            } else {
                (raw_positions, &self.coord_deformer_local_id)
            };

            keyforms.push(obj(
                "CArtMeshForm",
                vec![
                    fld(
                        "super",
                        obj(
                            "ACDrawableForm",
                            vec![
                                fld(
                                    "super",
                                    ac_form(&fgids[source_row], "CArtMeshSource", &source_id),
                                ),
                                fld("drawOrder", Value::Int(draw_order)),
                                fld("opacity", Value::Float(opacity)),
                                fld("coordType", sref("CoordType", kf_coord_id)),
                            ],
                        ),
                    ),
                    fld("positions", Value::FloatArray(positions)),
                ],
            ));
            self.f018(2, ki, keyforms.last_mut().unwrap());
        }

        if keyforms.is_empty() {
            let def_coord_id = if pd < 0 {
                &self.coord_canvas_id
            } else {
                &self.coord_deformer_local_id
            };
            let def_positions = if pd < 0 {
                let mut out = vec![0.0; n_verts * 2];
                for pair in out.as_chunks_mut::<2>().0 {
                    pair[0] = self.canvas_origin_x + self.display_canvas.shift_x;
                    pair[1] = self.canvas_origin_y + self.display_canvas.shift_y;
                }
                out
            } else {
                vec![0.0; n_verts * 2]
            };
            keyforms.push(obj(
                "CArtMeshForm",
                vec![
                    fld(
                        "super",
                        obj(
                            "ACDrawableForm",
                            vec![
                                fld("super", ac_form(&fgids[0], "CArtMeshSource", &source_id)),
                                fld("drawOrder", Value::Int(default_draw_order)),
                                fld("opacity", Value::Float(default_opacity)),
                                fld("coordType", sref("CoordType", def_coord_id)),
                            ],
                        ),
                    ),
                    fld("positions", Value::FloatArray(def_positions)),
                ],
            ));
        }

        let tex_no = moc.art_meshes.texture_nos[i] as usize;
        let (tw, th) = if tex_no < self.textures.len() {
            (
                self.textures[tex_no].width as f32,
                self.textures[tex_no].height as f32,
            )
        } else {
            (1024.0, 1024.0)
        };

        let textured = tex_no < self.textures.len();
        let needs_sidecar = textured && self.synthetic_psd.is_some();
        let needs_embedded = textured && self.embed_synthetic_layers;

        let default_root_points = default_root_form.map(|index| {
            let Some(Value::FloatArray(points)) =
                keyforms[index].as_object().unwrap().f264("positions")
            else {
                unreachable!("ArtMesh form positions")
            };
            points
        });
        let primary_positions = if needs_sidecar && let Some(points) = default_root_points {
            points.clone()
        } else if needs_sidecar || needs_embedded {
            let mut document = if kf_count == 0 {
                uvs.as_chunks::<2>()
                    .0
                    .iter()
                    .flat_map(|uv| [uv[0] * tw, uv[1] * th])
                    .collect()
            } else if pd < 0 {
                if needs_sidecar {
                    f354(
                        &default_raw_positions_for_coord,
                        self.ppu,
                        self.canvas_origin_x,
                        self.canvas_origin_y,
                    )
                } else {
                    default_raw_positions_for_coord
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .flat_map(|point| {
                            [
                                point[0] * self.ppu + self.canvas_origin_x,
                                -point[1] * self.ppu + self.canvas_origin_y,
                            ]
                        })
                        .collect()
                }
            } else if detach_from_warp {
                default_raw_positions_for_coord.clone()
            } else {
                f619(
                    &deformer_psd_default[pd as usize],
                    &default_raw_positions_for_coord,
                )
            };
            if kf_count == 0 || pd < 0 || detach_from_warp {
                f577(
                    &mut document,
                    self.display_canvas.shift_x,
                    self.display_canvas.shift_y,
                );
            }
            document
        } else {
            Vec::new()
        };
        let primary_affine = (needs_sidecar || needs_embedded)
            .then(|| f136(uvs, &primary_positions, n_verts, tw, th));
        let embedded_atlas_to_canvas = if needs_embedded && needs_sidecar && kf_count > 0 {
            if pd < 0 {
                let mut document: Vec<f32> = default_raw_positions_for_coord
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .flat_map(|point| {
                        [
                            point[0] * self.ppu + self.canvas_origin_x,
                            -point[1] * self.ppu + self.canvas_origin_y,
                        ]
                    })
                    .collect();
                f577(
                    &mut document,
                    self.display_canvas.shift_x,
                    self.display_canvas.shift_y,
                );
                Some(f136(uvs, &document, n_verts, tw, th))
            } else if !detach_from_warp
                && let Some(Some(deformer)) = deformer_psd_placement.get(pd as usize)
            {
                let document = f619(deformer, &default_raw_positions_for_coord);
                Some(f136(uvs, &document, n_verts, tw, th))
            } else {
                primary_affine
            }
        } else if needs_embedded {
            primary_affine
        } else {
            None
        };

        let reference_points = if let Some(texture) = self.textures.get(tex_no) {
            uvs.as_chunks::<2>()
                .0
                .iter()
                .flat_map(|uv| {
                    [
                        (f64::from(uv[0]) * f64::from(texture.width)) as f32,
                        (f64::from(uv[1]) * f64::from(texture.height)) as f32,
                    ]
                })
                .collect()
        } else if kf_count == 0 {
            uvs.as_chunks::<2>()
                .0
                .iter()
                .flat_map(|uv| [uv[0] * tw, uv[1] * th])
                .collect()
        } else if let Some(points) = default_root_points {
            points.clone()
        } else if pd < 0 || detach_from_warp {
            let mut reference = if pd < 0 {
                f354(
                    &default_raw_positions_for_coord,
                    self.ppu,
                    self.canvas_origin_x,
                    self.canvas_origin_y,
                )
            } else {
                default_raw_positions_for_coord
            };
            f577(
                &mut reference,
                self.display_canvas.shift_x,
                self.display_canvas.shift_y,
            );
            reference
        } else {
            default_raw_positions_for_coord
        };

        let canvas_positions = if needs_sidecar {
            primary_positions
        } else {
            Vec::new()
        };
        let psd_atlas_to_canvas = if needs_sidecar { primary_affine } else { None };

        let mesh_guid_id = self.f493("GEditableMeshGuid", &make_uuid(K015, i));

        let edge_flat = f621(&indices);
        let edge_priority: Vec<i8> = vec![30; edge_flat.len() / 2];
        let editable_mesh = obj_a(
            "GEditableMesh2",
            &[
                ("nextPointUid", &(n_verts as i32).to_string()),
                ("useDelaunayTriangulation", "true"),
            ],
            vec![
                fld("point", Value::FloatArray(reference_points.clone())),
                fld("pointPriority", Value::ByteArray(vec![20; n_verts])),
                fld("edge", Value::ShortArray(edge_flat)),
                fld("edgePriority", Value::ByteArray(edge_priority)),
                fld("pointUid", Value::IntArray((0..n_verts as i32).collect())),
                fld("meshGuid", sref("GEditableMeshGuid", &mesh_guid_id)),
                fld("coordType", sref("CoordType", &self.coord_basic_coord_id)),
            ],
        );
        let editable_shared_index = self.shared.len();
        let editable_mesh_id = self.f457(editable_mesh);

        let ext_guid_id = self.f493("CExtensionGuid", &make_uuid(K010, i));

        let extension = obj(
            "CEditableMeshExtension",
            vec![
                fld(
                    "super",
                    obj(
                        "ACExtension",
                        vec![
                            fld("guid", sref("CExtensionGuid", &ext_guid_id)),
                            fld("_owner", sref("CArtMeshSource", &source_id)),
                        ],
                    ),
                ),
                fld("editableMesh", sref("GEditableMesh2", &editable_mesh_id)),
                fld("isLocked", Value::Bool(false)),
            ],
        );
        let ext_id = self.f457(extension);

        let tex_no = moc.art_meshes.texture_nos[i] as usize;
        let mut atlas_input_shared_index = None;
        let tex_ext_id = if i < model_image_guid_ids.len() && tex_no < texture_atlas_guid_ids.len()
        {
            let n_art = moc.art_meshes.ids.len();
            let tex_ext_guid_id = self.f493("CExtensionGuid", &make_uuid(K010, n_art + i));
            let pre_tex_ext_id = self.f010();

            let tex_input_mi = obj(
                "CTextureInput_ModelImage",
                vec![
                    fld(
                        "super",
                        obj(
                            "ACTextureInput",
                            vec![
                                fld(
                                    "optionalTransformOnCanvas",
                                    obj_a(
                                        "CAffine",
                                        &[
                                            ("m00", "1"),
                                            ("m01", "0"),
                                            ("m02", "0"),
                                            ("m10", "0"),
                                            ("m11", "1"),
                                            ("m12", "0"),
                                        ],
                                        vec![],
                                    ),
                                ),
                                fld("_owner", sref("CTextureInputExtension", &pre_tex_ext_id)),
                            ],
                        ),
                    ),
                    fld(
                        "_modelImageGuid",
                        sref("CModelImageGuid", &model_image_guid_ids[i]),
                    ),
                ],
            );
            let tex_input_mi_id = self.f457(tex_input_mi);

            let tex_input_tar = obj(
                "CTextureInput_TextureAtlasRegion",
                vec![
                    fld(
                        "super",
                        obj(
                            "ACTextureInput",
                            vec![
                                fld(
                                    "optionalTransformOnCanvas",
                                    obj_a(
                                        "CAffine",
                                        &[
                                            ("m00", "1"),
                                            ("m01", "0"),
                                            ("m02", "0"),
                                            ("m10", "0"),
                                            ("m11", "1"),
                                            ("m12", "0"),
                                        ],
                                        vec![],
                                    ),
                                ),
                                fld("_owner", sref("CTextureInputExtension", &pre_tex_ext_id)),
                            ],
                        ),
                    ),
                    fld(
                        "textureAtlasGuid",
                        sref("CTextureAtlasGuid", &texture_atlas_guid_ids[tex_no]),
                    ),
                    fld(
                        "inputImageLocalToCanvasTransform",
                        obj_a(
                            "CAffine",
                            &[
                                ("m00", "1"),
                                ("m01", "0"),
                                ("m02", "0"),
                                ("m10", "0"),
                                ("m11", "1"),
                                ("m12", "0"),
                            ],
                            vec![],
                        ),
                    ),
                ],
            );
            atlas_input_shared_index = Some(self.shared.len());
            let tex_input_tar_id = self.f457(tex_input_tar);

            let tex_ext = obj(
                "CTextureInputExtension",
                vec![
                    fld(
                        "super",
                        obj(
                            "ACExtension",
                            vec![
                                fld("guid", sref("CExtensionGuid", &tex_ext_guid_id)),
                                fld("_owner", sref("CArtMeshSource", &source_id)),
                            ],
                        ),
                    ),
                    fld(
                        "_textureInputs",
                        Value::List(vec![
                            sref("CTextureInput_ModelImage", &tex_input_mi_id),
                            sref("CTextureInput_TextureAtlasRegion", &tex_input_tar_id),
                        ]),
                    ),
                    fld(
                        "currentTextureInputData",
                        sref("CTextureInput_TextureAtlasRegion", &tex_input_tar_id),
                    ),
                ],
            );
            self.f456(pre_tex_ext_id.clone(), tex_ext);
            Some(pre_tex_ext_id)
        } else {
            None
        };

        let mut extensions = vec![sref("CEditableMeshExtension", &ext_id)];
        if let Some(ref tei) = tex_ext_id {
            extensions.push(sref("CTextureInputExtension", tei));
        }
        let top_level_parent_guid = if pp < 0 {
            Some(root_part_guid_id)
        } else {
            None
        };
        let mut ctrl = self.f141(
            &moc.art_meshes.ids[i],
            vis,
            false,
            pp,
            top_level_parent_guid,
            &grid_id,
            extensions,
        );
        if let Some(raw) = morph_base {
            let sorted = kf_perm
                .iter()
                .position(|&r| r == raw)
                .expect("ordinary mesh base");
            let base = keyforms[sorted].clone();
            let set = self.f063(
                true,
                i,
                &source_id,
                &fgids[effective_kf..],
                &base,
                &mut keyforms,
            )?;
            if let Value::Object(ref mut object) = ctrl {
                object.fields.push(fld("keyformMorphTargetSet", set));
            }
        }

        let flags = moc.art_meshes.drawable_flags[i];

        let (color_composition, alpha_composition) = if let Some(rows) = self.art_mesh_materials {
            rows[i].f134()
        } else if (flags & 0x01) != 0 {
            ("ADD", "OVER")
        } else if (flags & 0x02) != 0 {
            ("MULTIPLY", "OVER")
        } else {
            ("NORMAL", "OVER")
        };
        let culling = (flags & 0x04) == 0;
        let invert_clipping_mask = (flags & 0x08) != 0;

        let mut drawable_fields = vec![
            fld("super", ctrl),
            fld(
                "id",
                obj_a("CDrawableId", &[("idstr", &moc.art_meshes.ids[i])], vec![]),
            ),
            fld("guid", sref("CDrawableGuid", &self.art_mesh_guid_ids[i])),
        ];
        if let Some(td) = target_def {
            drawable_fields.push(fld("targetDeformerGuid", td));
        }
        drawable_fields.push(fld("clipGuidList", Value::List(clips)));
        drawable_fields.push(fld("invertClippingMask", Value::Bool(invert_clipping_mask)));
        let drawable_super = obj("ACDrawableSource", drawable_fields);

        let mesh = obj(
            "CArtMeshSource",
            vec![
                fld("super", drawable_super),
                fld("indices", Value::IntArray(indices.clone())),
                fld("keyforms", Value::List(keyforms)),
                fld("positions", Value::FloatArray(reference_points)),
                fld("uvs", Value::FloatArray(uvs.to_vec())),
                fld("texture", {
                    let tex_no = moc.art_meshes.texture_nos[i] as usize;
                    if tex_no < tex2d_ids.len() {
                        sref("GTexture2D", &tex2d_ids[tex_no])
                    } else {
                        obj("GTexture2D", vec![])
                    }
                }),
                fld(
                    "colorComposition",
                    Value::Enum {
                        class_name: "ColorComposition".into(),
                        variant: color_composition.into(),
                    },
                ),
                fld("culling", Value::Bool(culling)),
                fld(
                    "textureState",
                    Value::Enum {
                        class_name: "TextureState".into(),
                        variant: "TEXTURE_ATLAS".into(),
                    },
                ),
                fld("userData", Value::String(String::new())),
                fld(
                    "alphaComposition",
                    Value::Enum {
                        class_name: "AlphaComposition".into(),
                        variant: alpha_composition.into(),
                    },
                ),
            ],
        );

        let source_shared_index = self.shared.len();
        self.f456(source_id.clone(), mesh);

        Ok(T008 {
            source_id,
            source_guid_id: self.art_mesh_guid_ids[i].clone(),
            source_index: i,
            reference_binding: atlas_input_shared_index.map(|atlas_input_shared_index| T007 {
                source_shared_index,
                editable_shared_index,
                atlas_input_shared_index,
            }),
            art_mesh_id: moc.art_meshes.ids[i].clone(),
            tex_no,
            parent_part_idx: pp,
            parent_deformer_idx: pd,
            posed_mask_parent_deformer_idx: if detach_from_warp { -1 } else { pd },
            draw_order: default_draw_order,
            is_visible: vis,
            effective_default_opacity: default_opacity,
            psd_blend_mode: if self.art_mesh_materials.is_none()
                && moc.header.version < crate::m3::Version::V5_03
                && flags & 3 != 3
            {
                f316(color_composition)
            } else {
                None
            },
            psd_culling: culling,
            indices,
            uvs: uvs.to_vec(),
            canvas_positions,
            embedded_atlas_to_canvas,
            psd_atlas_to_canvas,
        })
    }

    pub(super) fn f570(&mut self, mesh: &T008, origin: [f32; 2]) {
        let binding = mesh
            .reference_binding
            .as_ref()
            .expect("textured MOC3 mesh must retain its reference bindings");
        let texture = &self.textures[mesh.tex_no];
        let reference_points: Vec<f32> = mesh
            .uvs
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|uv| {
                [
                    (f64::from(uv[0]) * f64::from(texture.width) + f64::from(origin[0])) as f32,
                    (f64::from(uv[1]) * f64::from(texture.height) + f64::from(origin[1])) as f32,
                ]
            })
            .collect();
        let atlas_transform = obj_a(
            "CAffine",
            &[
                ("m00", "1"),
                ("m01", "0"),
                ("m02", &origin[0].to_string()),
                ("m10", "0"),
                ("m11", "1"),
                ("m12", &origin[1].to_string()),
            ],
            vec![],
        );

        for (shared_index, name, value) in [
            (
                binding.source_shared_index,
                "positions",
                Value::FloatArray(reference_points.clone()),
            ),
            (
                binding.editable_shared_index,
                "point",
                Value::FloatArray(reference_points),
            ),
            (
                binding.atlas_input_shared_index,
                "inputImageLocalToCanvasTransform",
                atlas_transform,
            ),
        ] {
            let Value::Object(object) = &mut self.shared[shared_index].value else {
                unreachable!("MOC3 reference bindings target shared objects");
            };
            object
                .fields
                .iter_mut()
                .find(|field| field.name == name)
                .expect("MOC3 reference binding field must exist")
                .value = value;
        }
    }

    pub(super) fn f096(
        &mut self,
        def_idx: usize,
        spec_idx: usize,
        form_base: &mut usize,
        _deformer_canvas: &[T017],
        root_part_guid_id: &str,
    ) -> Result<Option<String>, T024> {
        let moc = self.moc;
        let source_id = self.f010();
        let kb = moc.deformers.keyform_binding_indices[def_idx];
        let kf_begin = moc.warp_deformers.keyform_sources_begin[spec_idx] as usize;
        let kf_total = moc.warp_deformers.keyform_sources_count[spec_idx] as usize;
        let kf_count = kf_total.min(
            moc.warp_deformer_keyforms
                .opacities
                .len()
                .saturating_sub(kf_begin),
        );
        let editor_row = moc.warp_deformers.rows[spec_idx];
        let editor_col = moc.warp_deformers.columns[spec_idx];
        let n_verts = moc.warp_deformers.vertex_counts[spec_idx] as usize;

        let effective_kf = kf_count.max(1);
        let morph_count = self.f260(false, spec_idx);
        let morph_base = if morph_count > 0 {
            Some(self.f557(&moc.deformers.ids[def_idx], kb, kf_count)?)
        } else {
            None
        };
        let fgids = self.f492(*form_base, effective_kf + morph_count);
        *form_base += effective_kf + morph_count;
        let (grid_id, kf_perm) = self.f066(kb, &fgids[..effective_kf], &moc.deformers.ids[def_idx]);

        let pp = moc.deformers.parent_part_indices[def_idx];
        let vis = moc.deformers.is_visible[def_idx] != 0;
        let pd = moc.deformers.parent_deformer_indices[def_idx];
        let target_def = if pd >= 0 && (pd as usize) < self.deformer_guid_ids.len() {
            Some(sref("CDeformerGuid", &self.deformer_guid_ids[pd as usize]))
        } else {
            Some(self.f519())
        };

        let default_positions = if kf_count > 0 {
            let ki = f505(
                moc,
                &self.pb_to_param,
                &self.parameter_default_overrides,
                kb,
                kf_begin,
                kf_count,
            );
            let pb = *moc
                .warp_deformer_keyforms
                .keyform_position_sources_begin
                .get(ki)
                .unwrap_or(&0) as usize;
            let raw_positions = f551(&moc.keyform_positions, pb, n_verts * 2).unwrap_or_default();
            if pd < 0 {
                self.f523(
                    def_idx,
                    ki,
                    &raw_positions,
                    ki < moc
                        .warp_deformer_keyforms
                        .keyform_position_sources_begin
                        .len(),
                )?
                .0
            } else {
                raw_positions
            }
        } else {
            vec![0.0; n_verts * 2]
        };

        let original_shape_ext_id = self.f097(
            def_idx,
            &source_id,
            &default_positions,
            editor_col,
            editor_row,
        );
        let top_level_parent_guid = if pp < 0 {
            Some(root_part_guid_id)
        } else {
            None
        };
        let ctrl = self.f141(
            &moc.deformers.ids[def_idx],
            vis,
            true,
            pp,
            top_level_parent_guid,
            &grid_id,
            vec![sref(
                "CDeformerOriginalShapeExtension",
                &original_shape_ext_id,
            )],
        );

        let mut def_fields = vec![
            fld("super", ctrl),
            fld(
                "guid",
                sref("CDeformerGuid", &self.deformer_guid_ids[def_idx]),
            ),
            fld(
                "id",
                obj_a(
                    "CDeformerId",
                    &[("idstr", &moc.deformers.ids[def_idx])],
                    vec![],
                ),
            ),
        ];
        if let Some(td) = target_def {
            def_fields.push(fld("targetDeformerGuid", td));
        }
        let mut def_super = obj("ACDeformerSource", def_fields);

        let mut keyforms = Vec::with_capacity(kf_count);
        for &source_row in &kf_perm[..kf_count] {
            let ki = kf_begin + source_row;
            let opacity = *moc.warp_deformer_keyforms.opacities.get(ki).unwrap_or(&1.0);
            let begin = moc
                .warp_deformer_keyforms
                .keyform_position_sources_begin
                .get(ki);
            let source = f551(
                &moc.keyform_positions,
                begin.copied().unwrap_or(0) as usize,
                n_verts * 2,
            );
            let backed = begin.is_some() && source.is_some();
            let raw_positions = source.unwrap_or_else(|| vec![0.0; n_verts * 2]);

            let (positions, warp_coord_id) = if pd < 0 {
                let (px, _) = self.f523(def_idx, ki, &raw_positions, backed)?;
                (px, &self.coord_canvas_id)
            } else {
                (raw_positions, &self.coord_deformer_local_id)
            };

            keyforms.push(obj(
                "CWarpDeformerForm",
                vec![
                    fld(
                        "super",
                        obj(
                            "ACDeformerForm",
                            vec![
                                fld(
                                    "super",
                                    ac_form(&fgids[source_row], "CWarpDeformerSource", &source_id),
                                ),
                                fld("opacity", Value::Float(opacity)),
                                fld("coordType", sref("CoordType", warp_coord_id)),
                            ],
                        ),
                    ),
                    fld("positions", Value::FloatArray(positions)),
                ],
            ));
            self.f018(0, ki, keyforms.last_mut().unwrap());
        }

        if keyforms.is_empty() {
            let def_coord_id = if pd < 0 {
                &self.coord_canvas_id
            } else {
                &self.coord_deformer_local_id
            };
            let def_positions = if pd < 0 {
                let mut out = vec![0.0; n_verts * 2];
                for pair in out.as_chunks_mut::<2>().0 {
                    pair[0] = self.canvas_origin_x + self.display_canvas.shift_x;
                    pair[1] = self.canvas_origin_y + self.display_canvas.shift_y;
                }
                out
            } else {
                vec![0.0; n_verts * 2]
            };
            keyforms.push(obj(
                "CWarpDeformerForm",
                vec![
                    fld(
                        "super",
                        obj(
                            "ACDeformerForm",
                            vec![
                                fld(
                                    "super",
                                    ac_form(&fgids[0], "CWarpDeformerSource", &source_id),
                                ),
                                fld("opacity", Value::Float(1.0)),
                                fld("coordType", sref("CoordType", def_coord_id)),
                            ],
                        ),
                    ),
                    fld("positions", Value::FloatArray(def_positions)),
                ],
            ));
        }

        if let Some(raw) = morph_base {
            let sorted = kf_perm
                .iter()
                .position(|&r| r == raw)
                .expect("ordinary warp base");
            let base = keyforms[sorted].clone();
            let set = self.f063(
                false,
                spec_idx,
                &source_id,
                &fgids[effective_kf..],
                &base,
                &mut keyforms,
            )?;
            let Value::Object(ref mut deformer) = def_super else {
                unreachable!()
            };
            let Value::Object(ref mut control) = deformer
                .fields
                .iter_mut()
                .find(|f| f.name == "super")
                .unwrap()
                .value
            else {
                unreachable!()
            };
            control.fields.push(fld("keyformMorphTargetSet", set));
        }
        let is_quad = moc
            .warp_deformer_keyforms_v3_3
            .as_ref()
            .and_then(|v| v.is_quad_source.get(spec_idx))
            .copied()
            .unwrap_or(0)
            != 0;

        let warp = obj(
            "CWarpDeformerSource",
            vec![
                fld("super", def_super),
                fld("col", Value::Int(editor_col)),
                fld("row", Value::Int(editor_row)),
                fld("isQuadTransform", Value::Bool(is_quad)),
                fld("keyforms", Value::List(keyforms)),
            ],
        );

        self.f456(source_id.clone(), warp);
        Ok(Some(source_id))
    }

    pub(super) fn f082(
        &mut self,
        def_idx: usize,
        spec_idx: usize,
        form_base: &mut usize,
        deformer_canvas: &[T017],
        keyform_scale_factor: f32,
        root_part_guid_id: &str,
    ) -> Result<Option<String>, T024> {
        let moc = self.moc;
        let source_id = self.f010();
        let kb = moc.deformers.keyform_binding_indices[def_idx];
        let kf_begin = moc.rotation_deformers.keyform_sources_begin[spec_idx] as usize;
        let kf_count = (moc.rotation_deformers.keyform_sources_count[spec_idx] as usize).min(
            moc.rotation_deformer_keyforms
                .opacities
                .len()
                .saturating_sub(kf_begin),
        );
        let base_angle = moc.rotation_deformers.base_angles[spec_idx];

        let effective_kf = kf_count.max(1);
        let morph_count = self.scalar_morphs.map_or(0, |m| {
            m.rotations[spec_idx].iter().map(|b| b.targets.len()).sum()
        });
        let morph_base = if morph_count > 0 {
            Some(self.f557(&moc.deformers.ids[def_idx], kb, kf_count)?)
        } else {
            None
        };
        let fgids = self.f492(*form_base, effective_kf + morph_count);
        *form_base += effective_kf + morph_count;
        let (grid_id, kf_perm) = self.f066(kb, &fgids[..effective_kf], &moc.deformers.ids[def_idx]);

        let pp = moc.deformers.parent_part_indices[def_idx];
        let vis = moc.deformers.is_visible[def_idx] != 0;
        let pd = moc.deformers.parent_deformer_indices[def_idx];
        let target_def = if pd >= 0 && (pd as usize) < self.deformer_guid_ids.len() {
            Some(sref("CDeformerGuid", &self.deformer_guid_ids[pd as usize]))
        } else {
            Some(self.f519())
        };

        let top_level_parent_guid = if pp < 0 {
            Some(root_part_guid_id)
        } else {
            None
        };
        let mut def_fields = vec![
            fld("super", Value::Null),
            fld(
                "guid",
                sref("CDeformerGuid", &self.deformer_guid_ids[def_idx]),
            ),
            fld(
                "id",
                obj_a(
                    "CDeformerId",
                    &[("idstr", &moc.deformers.ids[def_idx])],
                    vec![],
                ),
            ),
        ];
        if let Some(td) = target_def {
            def_fields.push(fld("targetDeformerGuid", td));
        }
        let default_rotation_raw_idx = f505(
            moc,
            &self.pb_to_param,
            &self.parameter_default_overrides,
            kb,
            kf_begin,
            kf_count,
        );
        let default_origin_x = *moc
            .rotation_deformer_keyforms
            .origin_x
            .get(default_rotation_raw_idx)
            .unwrap_or(&0.0);
        let default_origin_y = *moc
            .rotation_deformer_keyforms
            .origin_y
            .get(default_rotation_raw_idx)
            .unwrap_or(&0.0);
        let _default_angle = *moc
            .rotation_deformer_keyforms
            .angles
            .get(default_rotation_raw_idx)
            .unwrap_or(&0.0);
        let _default_scale = *moc
            .rotation_deformer_keyforms
            .scales
            .get(default_rotation_raw_idx)
            .unwrap_or(&1.0);
        let default_reflect_x = moc
            .rotation_deformer_keyforms
            .is_reflect_x
            .get(default_rotation_raw_idx)
            .is_some_and(|&v| v != 0);
        let default_reflect_y = moc
            .rotation_deformer_keyforms
            .is_reflect_y
            .get(default_rotation_raw_idx)
            .is_some_and(|&v| v != 0);
        let default_positions = vec![default_origin_x, default_origin_y];
        let mut default_positions_canvas = default_positions.clone();
        if pd < 0 {
            f577(
                &mut default_positions_canvas,
                self.display_canvas.shift_x,
                self.display_canvas.shift_y,
            );
        }
        let global_angle_deg = f002(deformer_canvas, def_idx as i32) * 180.0 / std::f32::consts::PI;
        let global_scale = f003(deformer_canvas, def_idx as i32);
        let circle_radius_times_scale = 140.0 * global_scale;
        let handle_length = 512.0;
        let original_shape_ext_id = self.f084(
            def_idx,
            &source_id,
            &default_positions_canvas,
            base_angle,
            global_angle_deg,
            global_scale,
            circle_radius_times_scale,
            handle_length,
            default_reflect_x,
            default_reflect_y,
        );
        let mut ctrl = self.f141(
            &moc.deformers.ids[def_idx],
            vis,
            true,
            pp,
            top_level_parent_guid,
            &grid_id,
            vec![sref(
                "CDeformerOriginalShapeExtension",
                &original_shape_ext_id,
            )],
        );
        let mut keyforms = Vec::with_capacity(kf_count);
        for &raw_kf in &kf_perm[..kf_count] {
            let ki = kf_begin + raw_kf;
            let opacity = *moc
                .rotation_deformer_keyforms
                .opacities
                .get(ki)
                .unwrap_or(&1.0);
            let angle = *moc
                .rotation_deformer_keyforms
                .angles
                .get(ki)
                .unwrap_or(&0.0);
            let ox = *moc
                .rotation_deformer_keyforms
                .origin_x
                .get(ki)
                .unwrap_or(&0.0);
            let oy = *moc
                .rotation_deformer_keyforms
                .origin_y
                .get(ki)
                .unwrap_or(&0.0);
            let scale = *moc
                .rotation_deformer_keyforms
                .scales
                .get(ki)
                .unwrap_or(&1.0);
            let rx = moc
                .rotation_deformer_keyforms
                .is_reflect_x
                .get(ki)
                .is_some_and(|&v| v != 0);
            let ry = moc
                .rotation_deformer_keyforms
                .is_reflect_y
                .get(ki)
                .is_some_and(|&v| v != 0);

            let a_s = fmt_f32(angle);

            let is_child = pd >= 0;
            let rotation_coord_id = if is_child {
                &self.coord_deformer_local_id
            } else {
                &self.coord_canvas_id
            };
            let (ox_s, oy_s) = if is_child {
                (fmt_f32(ox), fmt_f32(oy))
            } else {
                let origin = self.f522(def_idx, ki, [ox, oy])?;
                (fmt_f32(origin[0]), fmt_f32(origin[1]))
            };
            let sc_s = fmt_f32(if self.f272(1, ki) {
                self.f516(&moc.deformers.ids[def_idx], ki, scale, keyform_scale_factor)?
            } else {
                scale * keyform_scale_factor
            });

            keyforms.push(obj_a(
                "CRotationDeformerForm",
                &[
                    ("angle", &a_s),
                    ("originX", &ox_s),
                    ("originY", &oy_s),
                    ("scale", &sc_s),
                    ("isReflectX", if rx { "true" } else { "false" }),
                    ("isReflectY", if ry { "true" } else { "false" }),
                ],
                vec![fld(
                    "super",
                    obj(
                        "ACDeformerForm",
                        vec![
                            fld(
                                "super",
                                ac_form(&fgids[raw_kf], "CRotationDeformerSource", &source_id),
                            ),
                            fld("opacity", Value::Float(opacity)),
                            fld("coordType", sref("CoordType", rotation_coord_id)),
                        ],
                    ),
                )],
            ));
            self.f018(1, ki, keyforms.last_mut().unwrap());
        }

        if keyforms.is_empty() {
            let is_child = pd >= 0;
            let rotation_coord_id = if is_child {
                &self.coord_deformer_local_id
            } else {
                &self.coord_canvas_id
            };
            let (def_ox, def_oy) = if is_child {
                (fmt_f32(0.0), fmt_f32(0.0))
            } else {
                (
                    fmt_f32(self.canvas_origin_x + self.display_canvas.shift_x),
                    fmt_f32(self.canvas_origin_y + self.display_canvas.shift_y),
                )
            };
            let def_sc = fmt_f32(1.0);
            keyforms.push(obj_a(
                "CRotationDeformerForm",
                &[
                    ("angle", "0"),
                    ("originX", &def_ox),
                    ("originY", &def_oy),
                    ("scale", &def_sc),
                    ("isReflectX", "false"),
                    ("isReflectY", "false"),
                ],
                vec![fld(
                    "super",
                    obj(
                        "ACDeformerForm",
                        vec![
                            fld(
                                "super",
                                ac_form(&fgids[0], "CRotationDeformerSource", &source_id),
                            ),
                            fld("opacity", Value::Float(1.0)),
                            fld("coordType", sref("CoordType", rotation_coord_id)),
                        ],
                    ),
                )],
            ));
        }

        if let Some(raw) = morph_base {
            let sorted = kf_perm
                .iter()
                .position(|&i| i == raw)
                .expect("ordinary base row");
            let base_form = keyforms[sorted].clone();
            let morph_set = self.f083(
                def_idx,
                spec_idx,
                &source_id,
                &fgids[effective_kf..],
                &base_form,
                keyform_scale_factor,
                &mut keyforms,
            )?;
            if let Value::Object(ref mut control) = ctrl {
                control.fields.push(fld("keyformMorphTargetSet", morph_set));
            }
        }
        def_fields[0] = fld("super", ctrl);
        let def_super = obj("ACDeformerSource", def_fields);
        let rot = obj(
            "CRotationDeformerSource",
            vec![
                fld("super", def_super),
                fld("useBoneUi_testImpl", Value::Bool(true)),
                fld("keyforms", Value::List(keyforms)),
                fld("handleLengthOnCanvas", Value::Float(512.0)),
                fld("circleRadiusOnCanvas", Value::Float(140.0)),
                fld("baseAngle", Value::Float(base_angle)),
            ],
        );

        self.f456(source_id.clone(), rot);
        Ok(Some(source_id))
    }

    pub(super) fn f419(&self, mut fields: Vec<T044>, runtime_row: Option<i32>) -> Value {
        if let Some(offscreen) = self.offscreen_parts {
            if runtime_row.is_none() {
                fields.push(fld("useOffscreen", Value::Bool(false)));
            }
            let layer = runtime_row
                .and_then(|i| usize::try_from(i).ok())
                .map(|row| &offscreen.rows[row]);
            let (color, alpha) = layer.map_or(("NORMAL", "OVER"), |p| p.material.f134());
            let clips = layer
                .into_iter()
                .flat_map(|p| &self.moc.drawable_masks[p.masks.clone()])
                .map(|&i| sref("CDrawableGuid", &self.art_mesh_guid_ids[i as usize]))
                .collect();
            fields.extend([
                fld("clipGuidList", Value::List(clips)),
                fld(
                    "invertClippingMask",
                    Value::Bool(layer.is_some_and(|p| p.inverted)),
                ),
                fld(
                    "colorComposition",
                    Value::Enum {
                        class_name: "ColorComposition".into(),
                        variant: color.into(),
                    },
                ),
                fld(
                    "alphaComposition",
                    Value::Enum {
                        class_name: "AlphaComposition".into(),
                        variant: alpha.into(),
                    },
                ),
            ]);
        }
        obj("CPartSource", fields)
    }

    pub(super) fn f414(
        &self,
        guid: &str,
        source: &str,
        order: i32,
        offscreen_row: Option<i32>,
    ) -> Value {
        let mut fields = vec![
            fld("super", ac_form(guid, "CPartSource", source)),
            fld("drawOrder", Value::Int(order)),
        ];
        let row = offscreen_row.and_then(|i| usize::try_from(i).ok());
        if let Some(parts) = self.offscreen_parts {
            let form = row.map_or(
                T120 {
                    opacity: 1.0,
                    multiply: [1.0; 3],
                    screen: [0.0; 3],
                },
                |i| parts.forms[i],
            );
            let color = |rgb: [f32; 3]| {
                obj_a(
                    "CFloatColor",
                    &[
                        ("red", &rgb[0].to_string()),
                        ("green", &rgb[1].to_string()),
                        ("blue", &rgb[2].to_string()),
                        ("alpha", "1"),
                    ],
                    vec![],
                )
            };
            fields.extend([
                fld("opacity", Value::Float(form.opacity)),
                fld("multiplyColor", color(form.multiply)),
                fld("screenColor", color(form.screen)),
            ]);
        } else if offscreen_row.is_some() {
            let opacity = row
                .and_then(|i| {
                    self.moc
                        .offscreen_rendering_keyforms
                        .as_ref()?
                        .opacities
                        .get(i)
                })
                .copied()
                .unwrap_or(1.0);
            fields.push(fld("opacity", Value::Float(opacity)));
        }
        obj("CPartForm", fields)
    }

    pub(super) fn f076(
        &mut self,
        i: usize,
        children: Vec<Value>,
        form_base: &mut usize,
        top_level_parent_guid: Option<&str>,
    ) -> Result<Option<String>, T024> {
        let moc = self.moc;
        let source_id = self.f010();
        let kb = moc.parts.keyform_binding_indices[i];
        let kf_begin = moc.parts.keyform_sources_begin[i] as usize;
        let kf_count = (moc.parts.keyform_sources_count[i] as usize)
            .min(moc.part_keyforms.draw_orders.len().saturating_sub(kf_begin));
        let enable_draw_order_group = self.f420(i);
        let morph_count = self
            .scalar_morphs
            .map_or(0, |m| m.parts[i].iter().map(|b| b.targets.len()).sum());
        let morph_base = if morph_count > 0 {
            if !enable_draw_order_group {
                return Err(self.f558(
                    &moc.parts.ids[i],
                    "Part morph owner has no draw-order-group backing",
                ));
            }
            Some(self.f557(&moc.parts.ids[i], kb, kf_count)?)
        } else {
            None
        };
        let default_order = if kf_count > 0 {
            let default_raw_idx = f505(
                moc,
                &self.pb_to_param,
                &self.parameter_default_overrides,
                kb,
                kf_begin,
                kf_count,
            );
            moc.part_keyforms
                .draw_orders
                .get(default_raw_idx)
                .copied()
                .unwrap_or(500.0) as i32
        } else {
            500
        };

        let effective_kf = kf_count.max(1);
        let fgids = self.f492(*form_base, effective_kf + morph_count);
        *form_base += effective_kf + morph_count;
        let (grid_id, kf_perm) = self.f066(kb, &fgids[..effective_kf], &moc.parts.ids[i]);

        let pp = moc.parts.parent_part_indices[i];
        let vis = moc.parts.is_visible[i] != 0;
        let local_name = self
            .f330(&moc.parts.ids[i])
            .unwrap_or_else(|| moc.parts.ids[i].clone());
        let mut ctrl = self.f141(
            &local_name,
            vis,
            false,
            pp,
            top_level_parent_guid,
            &grid_id,
            vec![],
        );

        let mut keyforms = Vec::with_capacity(kf_count);
        for kf in 0..kf_count {
            let ki = kf_begin + kf_perm[kf];
            let draw_order = *moc.part_keyforms.draw_orders.get(ki).unwrap_or(&500.0) as i32;
            let offscreen_kf_idx = moc
                .part_keyforms
                .offscreen_rendering_keyform_sources_indices
                .get(ki)
                .copied()
                .unwrap_or(-1);
            let guid_index = kf_perm[kf];
            keyforms.push(self.f414(
                &fgids[guid_index],
                &source_id,
                draw_order,
                Some(offscreen_kf_idx),
            ));
        }

        if keyforms.is_empty() {
            keyforms.push(self.f414(&fgids[0], &source_id, 500, Some(-1)));
        }

        if let Some(raw) = morph_base {
            let sorted = kf_perm
                .iter()
                .position(|&i| i == raw)
                .expect("ordinary base row");
            let base_form = keyforms[sorted].clone();
            let morph_set = self.f078(
                i,
                &source_id,
                &fgids[effective_kf..],
                &base_form,
                &mut keyforms,
            )?;
            if let Value::Object(ref mut control) = ctrl {
                control.fields.push(fld("keyformMorphTargetSet", morph_set));
            }
        }

        let offscreen_row = moc
            .parts
            .offscreen_rendering_sources_indices
            .get(i)
            .copied()
            .unwrap_or(-1);
        let part = self.f419(
            vec![
                fld("super", ctrl),
                fld("guid", sref("CPartGuid", &self.part_guid_ids[i])),
                fld("targetDeformerGuid", self.f390()),
                fld(
                    "id",
                    obj_a("CPartId", &[("idstr", &moc.parts.ids[i])], vec![]),
                ),
                fld("enableDrawOrderGroup", Value::Bool(enable_draw_order_group)),
                fld("useOffscreen", Value::Bool(offscreen_row >= 0)),
                fld("defaultOrder_forEditor", Value::Int(default_order)),
                fld("isSketch", Value::Bool(false)),
                fld(
                    "partsEditColor",
                    obj(
                        "CColor",
                        vec![
                            fld("red", Value::Float(1.0)),
                            fld("green", Value::Float(1.0)),
                            fld("blue", Value::Float(1.0)),
                            fld("alpha", Value::Float(1.0)),
                        ],
                    ),
                ),
                fld("_childGuids", Value::List(children)),
                fld("keyforms", Value::List(keyforms)),
            ],
            Some(offscreen_row),
        );

        self.f456(source_id.clone(), part);
        Ok(Some(source_id))
    }

    pub(super) fn f059(
        &mut self,
        idstr: &str,
        fallback_local_name: &str,
        default_order: i32,
        is_sketch: bool,
        root_part_guid_id: &str,
        form_base: &mut usize,
    ) -> (String, String) {
        let local_name = self
            .f330(idstr)
            .unwrap_or_else(|| fallback_local_name.to_string());
        let source_id = self.f010();
        let guid_id = self.f493("CPartGuid", &make_uuid(K020, 10_000 + *form_base));
        let form_guid_id = self.f493("CFormGuid", &make_uuid(K011, *form_base));
        *form_base += 1;

        let grid_id = self.f457(obj(
            "KeyformGridSource",
            vec![
                fld(
                    "keyformsOnGrid",
                    Value::List(vec![obj(
                        "KeyformOnGrid",
                        vec![
                            fld(
                                "accessKey",
                                obj(
                                    "KeyformGridAccessKey",
                                    vec![fld("_keyOnParameterList", Value::List(vec![]))],
                                ),
                            ),
                            fld("keyformGuid", sref("CFormGuid", &form_guid_id)),
                        ],
                    )]),
                ),
                fld("keyformBindings", Value::List(vec![])),
                fld("initialKeyform", sref("CFormGuid", &form_guid_id)),
            ],
        ));

        let ctrl = obj(
            "ACParameterControllableSource",
            vec![
                fld("localName", Value::String(local_name)),
                fld("isVisible", Value::Bool(false)),
                fld("isLocked", Value::Bool(false)),
                fld("parentGuid", sref("CPartGuid", root_part_guid_id)),
                fld("keyformGridSource", sref("KeyformGridSource", &grid_id)),
                fld("_extensions", Value::List(vec![])),
            ],
        );

        let form = self.f414(&form_guid_id, &source_id, default_order, None);

        let part = self.f419(
            vec![
                fld("super", ctrl),
                fld("guid", sref("CPartGuid", &guid_id)),
                fld("targetDeformerGuid", self.f390()),
                fld("id", obj_a("CPartId", &[("idstr", idstr)], vec![])),
                fld("enableDrawOrderGroup", Value::Bool(false)),
                fld("defaultOrder_forEditor", Value::Int(default_order)),
                fld("isSketch", Value::Bool(is_sketch)),
                fld(
                    "partsEditColor",
                    obj(
                        "CColor",
                        vec![
                            fld("red", Value::Float(1.0)),
                            fld("green", Value::Float(1.0)),
                            fld("blue", Value::Float(1.0)),
                            fld("alpha", Value::Float(1.0)),
                        ],
                    ),
                ),
                fld("_childGuids", Value::List(vec![])),
                fld("keyforms", Value::List(vec![form])),
            ],
            None,
        );

        self.f456(source_id.clone(), part);
        (source_id, guid_id)
    }

    pub(super) fn f081(&self, default_parts: &[(String, String)]) -> Vec<Value> {
        let moc = self.moc;
        let art_mesh_ranks = self.f021();
        let part_ranks = self.f421(&art_mesh_ranks);
        let mut children = Vec::new();
        let mut stable_index = 0usize;

        for (i, &parent_idx) in moc.parts.parent_part_indices.iter().enumerate() {
            if parent_idx >= 0 {
                continue;
            }
            if let Some(guid_id) = self.part_guid_ids.get(i) {
                children.push(T124 {
                    value: sref("CPartGuid", guid_id),
                    traversal_rank: part_ranks.get(i).copied().flatten(),
                    stable_index,
                });
                stable_index += 1;
            }
        }

        for (_, guid_id) in default_parts {
            children.push(T124 {
                value: sref("CPartGuid", guid_id),
                traversal_rank: None,
                stable_index,
            });
            stable_index += 1;
        }

        for (i, &parent_idx) in moc.deformers.parent_part_indices.iter().enumerate() {
            if parent_idx >= 0 {
                continue;
            }
            if let Some(guid_id) = self.deformer_guid_ids.get(i) {
                children.push(T124 {
                    value: sref("CDeformerGuid", guid_id),
                    traversal_rank: None,
                    stable_index,
                });
                stable_index += 1;
            }
        }

        for (i, &parent_idx) in moc.art_meshes.parent_part_indices.iter().enumerate() {
            if parent_idx >= 0 {
                continue;
            }
            if let Some(guid_id) = self.art_mesh_guid_ids.get(i) {
                children.push(T124 {
                    value: sref("CDrawableGuid", guid_id),
                    traversal_rank: art_mesh_ranks.get(i).copied().flatten(),
                    stable_index,
                });
                stable_index += 1;
            }
        }

        for (i, &art_idx) in moc.glue.art_mesh_indices_a.iter().enumerate() {
            if art_idx < 0 {
                continue;
            }
            if moc
                .art_meshes
                .parent_part_indices
                .get(art_idx as usize)
                .is_none_or(|p| *p >= 0)
            {
                continue;
            }
            if let Some(guid_id) = self.glue_guid_ids.get(i) {
                children.push(T124 {
                    value: sref("CAffecterGuid", guid_id),
                    traversal_rank: None,
                    stable_index,
                });
                stable_index += 1;
            }
        }

        f403(children)
    }

    pub(super) fn f330(&self, part_id: &str) -> Option<String> {
        let parts = self.display_info_json?.get("Parts")?.as_array()?;

        parts.iter().find_map(|entry| {
            let obj = entry.as_object()?;
            let id = obj.get("Id")?.as_str()?;
            if id != part_id {
                return None;
            }
            let name = obj.get("Name")?.as_str()?;
            if name.is_empty() {
                None
            } else {
                Some(name.to_string())
            }
        })
    }

    pub(super) fn f178(&self, part_id: &str) -> bool {
        let Some(parts) = self
            .display_info_json
            .and_then(|json| json.get("Parts"))
            .and_then(|value| value.as_array())
        else {
            return false;
        };

        parts.iter().any(|entry| {
            entry
                .as_object()
                .and_then(|obj| obj.get("Id"))
                .and_then(|id| id.as_str())
                == Some(part_id)
        })
    }

    pub(super) fn f064(
        &mut self,
        i: usize,
        form_base: &mut usize,
        root_part_guid_id: &str,
    ) -> Result<Option<String>, T024> {
        let moc = self.moc;
        let source_id = self.f010();
        let kb = moc.glue.keyform_binding_indices[i];
        let kf_begin = moc.glue.keyform_sources_begin[i] as usize;
        let kf_count = (moc.glue.keyform_sources_count[i] as usize)
            .min(moc.glue_keyforms.intensities.len().saturating_sub(kf_begin));

        let effective_kf = kf_count.max(1);
        let morph_count = self
            .scalar_morphs
            .map_or(0, |m| m.glue[i].iter().map(|b| b.targets.len()).sum());
        let fgids = self.f492(*form_base, effective_kf + morph_count);
        *form_base += effective_kf + morph_count;
        let (grid_id, kf_perm) = self.f066(kb, &fgids[..effective_kf], &moc.glue.ids[i]);

        let glue_parent_part_idx = moc
            .glue
            .art_mesh_indices_a
            .get(i)
            .copied()
            .filter(|&art_idx| art_idx >= 0)
            .and_then(|art_idx| {
                moc.art_meshes
                    .parent_part_indices
                    .get(art_idx as usize)
                    .copied()
            })
            .unwrap_or(-1);

        let top_level_parent_guid = if glue_parent_part_idx < 0 {
            Some(root_part_guid_id)
        } else {
            None
        };
        let mut ctrl = self.f141(
            &moc.glue.ids[i],
            true,
            false,
            glue_parent_part_idx,
            top_level_parent_guid,
            &grid_id,
            vec![],
        );

        let ma = moc.glue.art_mesh_indices_a[i];
        let mb = moc.glue.art_mesh_indices_b[i];
        let target_a = if ma >= 0 && (ma as usize) < self.art_mesh_guid_ids.len() {
            sref("CDrawableGuid", &self.art_mesh_guid_ids[ma as usize])
        } else {
            Value::Null
        };
        let target_b = if mb >= 0 && (mb as usize) < self.art_mesh_guid_ids.len() {
            sref("CDrawableGuid", &self.art_mesh_guid_ids[mb as usize])
        } else {
            Value::Null
        };

        let gi_begin = moc.glue.glue_info_sources_begin[i] as usize;
        let gi_count = moc.glue.glue_info_sources_count[i] as usize;
        let weights = f551(&moc.glue_info.weights, gi_begin, gi_count).unwrap_or_default();
        let raw_uids =
            f551(&moc.glue_info.position_indices, gi_begin, gi_count).unwrap_or_default();
        let bind_uids: Vec<i64> = raw_uids.iter().map(|&v| v as i64).collect();

        let mut keyforms = Vec::with_capacity(kf_count);
        for kf in 0..kf_count {
            let raw_kf = kf_perm[kf];
            let ki = kf_begin + raw_kf;
            let intensity = *moc.glue_keyforms.intensities.get(ki).unwrap_or(&1.0);
            keyforms.push(obj(
                "CGlueForm",
                vec![
                    fld(
                        "super",
                        obj(
                            "ACAffecterForm",
                            vec![fld(
                                "super",
                                ac_form(&fgids[raw_kf], "CGlueSource", &source_id),
                            )],
                        ),
                    ),
                    fld("intensity", Value::Float(intensity)),
                ],
            ));
        }

        if keyforms.is_empty() {
            keyforms.push(obj(
                "CGlueForm",
                vec![
                    fld(
                        "super",
                        obj(
                            "ACAffecterForm",
                            vec![fld("super", ac_form(&fgids[0], "CGlueSource", &source_id))],
                        ),
                    ),
                    fld("intensity", Value::Float(1.0)),
                ],
            ));
        }

        if morph_count > 0 {
            let morph_set = self.f065(i, &source_id, &fgids[effective_kf..], &mut keyforms)?;
            if let Value::Object(ref mut control) = ctrl {
                control.fields.push(fld("keyformMorphTargetSet", morph_set));
            }
        }

        let glue = obj(
            "CGlueSource",
            vec![
                fld(
                    "super",
                    obj(
                        "ACAffecterSource",
                        vec![
                            fld("super", ctrl),
                            fld("guid", sref("CAffecterGuid", &self.glue_guid_ids[i])),
                            fld(
                                "id",
                                obj_a("CAffecterId", &[("idstr", &moc.glue.ids[i])], vec![]),
                            ),
                            fld("editVersion", Value::Int(0)),
                        ],
                    ),
                ),
                fld("weights", Value::FloatArray(weights)),
                fld("keyforms", Value::List(keyforms)),
                fld("targetArtMeshA_guid", target_a),
                fld("targetArtMeshB_guid", target_b),
                fld("bindVertexUids", Value::LongArray(bind_uids)),
                fld(
                    "tabPosOnCanvas",
                    obj(
                        "GVector2",
                        vec![fld("x", Value::Float(0.0)), fld("y", Value::Float(0.0))],
                    ),
                ),
            ],
        );

        self.f456(source_id.clone(), glue);
        Ok(Some(source_id))
    }

    pub(super) fn f075(&self, bindings: &[p6::Parameter<'_>], group_guids: &[String]) -> Value {
        let moc = self.moc;
        let sources: Vec<Value> = (0..moc.parameters.ids.len())
            .map(|i| {
                let min_value = moc.parameters.min_values[i];
                let max_value = moc.parameters.max_values[i];
                let default_value = f186(moc, &self.parameter_default_overrides, i);
                let display_name = bindings[i].name.unwrap_or_else(|| {
                    moc.parameters.ids[i]
                        .strip_prefix("PARAM_")
                        .or_else(|| moc.parameters.ids[i].strip_prefix("PARAM"))
                        .unwrap_or(&moc.parameters.ids[i])
                });
                obj(
                    "CParameterSource",
                    vec![
                        fld("minValue", Value::Float(min_value)),
                        fld("maxValue", Value::Float(max_value)),
                        fld("defaultValue", Value::Float(default_value)),
                        fld("isRepeat", Value::Bool(moc.parameters.is_repeat[i] != 0)),
                        fld(
                            "paramType",
                            Value::Enum {
                                class_name: "Type".into(),
                                variant: if self
                                    .scalar_morphs
                                    .is_some_and(|m| m.parameters.contains(&i))
                                {
                                    "MORPH_TARGET"
                                } else {
                                    "NORMAL"
                                }
                                .into(),
                            },
                        ),
                        fld("guid", sref("CParameterGuid", &self.param_guid_ids[i])),
                        fld(
                            "id",
                            obj_a("CParameterId", &[("idstr", &moc.parameters.ids[i])], vec![]),
                        ),
                        fld("name", Value::String(display_name.into())),
                        fld("description", Value::Null),
                        fld("combined", Value::Bool(bindings[i].combined)),
                        fld(
                            "parentGroupGuid",
                            sref("CParameterGroupGuid", &group_guids[bindings[i].parent]),
                        ),
                        fld(
                            "decimalPlaces",
                            Value::Int(moc.parameters.decimal_places[i] as i32),
                        ),
                        fld("snapEpsilon", Value::Float(K079)),
                    ],
                )
            })
            .collect();

        obj(
            "CParameterSourceSet",
            vec![fld("_sources", Value::List(sources))],
        )
    }

    pub(super) fn f095(&mut self) -> (Vec<String>, Vec<String>, Vec<(String, Vec<u8>)>) {
        let mut tex2d_ids = Vec::with_capacity(self.textures.len());
        let mut img_res_ids = Vec::with_capacity(self.textures.len());
        let mut file_entries: Vec<(String, Vec<u8>)> = Vec::with_capacity(self.textures.len());

        for (i, tex) in self.textures.iter().enumerate() {
            let image_type = if tex.png_bytes.len() > 25 && tex.png_bytes[25] == 6 {
                "INT_ARGB"
            } else {
                "INT_RGB"
            };

            let img_res = Value::Object(T119 {
                class_name: "CImageResource".into(),
                attributes: vec![
                    ("width".into(), tex.width.to_string()),
                    ("height".into(), tex.height.to_string()),
                    ("type".into(), image_type.into()),
                    ("imageFileBuf_size".into(), tex.png_bytes.len().to_string()),
                    ("previewFileBuf_size".into(), "0".into()),
                ],
                fields: vec![fld("imageFileBuf", Value::File(tex.archive_path.clone()))],
            });
            let img_res_id = self.f457(img_res);
            img_res_ids.push(img_res_id.clone());

            file_entries.push((tex.archive_path.clone(), tex.png_bytes.clone()));

            let tex_guid_id = self.f493("GTextureGuid", &make_uuid(K015, 0x8000 + i));
            let tex2d_pre_id = self.f010();
            let tex2d = obj(
                "GTexture2D",
                vec![
                    fld(
                        "super",
                        obj(
                            "GTexture",
                            vec![
                                fld("name", Value::String(format!("texture_{:02}", i))),
                                fld(
                                    "wrapMode",
                                    Value::Enum {
                                        class_name: "WrapMode".into(),
                                        variant: "CLAMP_TO_BORDER".into(),
                                    },
                                ),
                                fld(
                                    "filterMode",
                                    obj(
                                        "FilterMode",
                                        vec![
                                            fld(
                                                "minFilter",
                                                Value::Enum {
                                                    class_name: "MinFilter".into(),
                                                    variant: "LINEAR_MIPMAP_LINEAR".into(),
                                                },
                                            ),
                                            fld(
                                                "magFilter",
                                                Value::Enum {
                                                    class_name: "MagFilter".into(),
                                                    variant: "LINEAR".into(),
                                                },
                                            ),
                                            fld("owner", sref("GTexture2D", &tex2d_pre_id)),
                                        ],
                                    ),
                                ),
                                fld("guid", sref("GTextureGuid", &tex_guid_id)),
                                fld(
                                    "anisotropy",
                                    Value::Enum {
                                        class_name: "Anisotropy".into(),
                                        variant: "ON".into(),
                                    },
                                ),
                            ],
                        ),
                    ),
                    fld("srcImageResource", sref("CImageResource", &img_res_id)),
                    fld(
                        "transformImageResource01toLogical01",
                        obj_a(
                            "CAffine",
                            &[
                                ("m00", "1"),
                                ("m01", "0"),
                                ("m02", "0"),
                                ("m10", "0"),
                                ("m11", "1"),
                                ("m12", "0"),
                            ],
                            vec![],
                        ),
                    ),
                    fld("mipmapLevel", Value::Int(64)),
                    fld("isPremultiplied", Value::Bool(true)),
                ],
            );
            self.f456(tex2d_pre_id.clone(), tex2d);
            tex2d_ids.push(tex2d_pre_id);
        }

        (tex2d_ids, img_res_ids, file_entries)
    }

    pub(super) fn f089(
        &mut self,
        texture_index: usize,
        synthetic_layers: &[T237],
        file_entries: &mut Vec<(String, Vec<u8>)>,
    ) -> Result<Vec<T222>, T024> {
        synthetic_layers
            .iter()
            .enumerate()
            .map(|(layer_index, layer)| {
                let (image_resource, file_entry) = f599(texture_index, layer_index, layer)?;
                let id = self.f457(image_resource);
                file_entries.push(file_entry);

                Ok(T222 { id })
            })
            .collect()
    }

    pub(super) fn f079(&mut self) -> Value {
        let json = match self.physics_json {
            Some(j) => j,
            None => {
                return obj(
                    "CPhysicsSettingsSourceSet",
                    vec![
                        fld("_sourceCubismPhysics", Value::List(vec![])),
                        fld("selectedCubismPhysics", Value::Null),
                        fld("settingFPS", Value::Null),
                    ],
                );
            }
        };

        let setting_fps = json
            .pointer("/Meta/Fps")
            .and_then(|v| v.as_f64())
            .map(|fps| Value::Int(fps as f32 as i32))
            .unwrap_or(Value::Null);

        let mut name_dict = HashMap::new();
        if let Some(dict) = json
            .pointer("/Meta/PhysicsDictionary")
            .and_then(|v| v.as_array())
        {
            for entry in dict {
                if let Some(id) = entry.get("Id").and_then(|v| v.as_str()) {
                    name_dict.entry(id).or_insert_with(|| {
                        entry.get("Name").and_then(|v| v.as_str()).unwrap_or("")
                    });
                }
            }
        }

        let settings = json.get("PhysicsSettings").and_then(|v| v.as_array());
        let mut physics_source_refs = Vec::new();
        let mut selected_physics_guid = Value::Null;

        if let Some(settings_arr) = settings {
            let mut next_row = 0;
            for (si, setting) in settings_arr.iter().enumerate() {
                let setting_id_str = setting.get("Id").and_then(|v| v.as_str()).unwrap_or("");
                let name = name_dict.get(setting_id_str).copied().unwrap_or("");

                let blank = name.chars().all(|c| {
                    (c.is_whitespace() && c != '\u{85}') || ('\u{1c}'..='\u{1f}').contains(&c)
                });
                let setting_name = if blank { "" } else { name }.to_owned();

                let phys_guid_id = self.f493("CPhysicsSettingsGuid", &make_uuid(K021, si));
                if si == 0 {
                    selected_physics_guid = sref("CPhysicsSettingsGuid", &phys_guid_id);
                }

                let input_base = next_row;
                let output_base = input_base + self.physics_bindings[si].inputs.len();
                let vertex_base = output_base + self.physics_bindings[si].outputs.len();
                let inputs: Vec<Value> = (0..self.physics_bindings[si].inputs.len())
                    .filter_map(|ii| {
                        let row = self.physics_bindings[si].inputs[ii]?;

                        let dgid = self.f493("CPhysicsDataGuid", &make_uuid(K022, input_base + ii));

                        let source_val =
                            sref("CParameterGuid", &self.param_guid_ids[row.parameter]);

                        Some(obj(
                            "CPhysicsInput",
                            vec![
                                fld("guid", sref("CPhysicsDataGuid", &dgid)),
                                fld("source", source_val),
                                fld("angleScale", Value::Float(0.0)),
                                fld(
                                    "translationScale",
                                    obj(
                                        "GVector2",
                                        vec![
                                            fld("x", Value::Float(0.0)),
                                            fld("y", Value::Float(0.0)),
                                        ],
                                    ),
                                ),
                                fld("weight", Value::Float(row.weight)),
                                fld(
                                    "type",
                                    Value::Enum {
                                        class_name: "CPhysicsSourceType".into(),
                                        variant: row.axis.into(),
                                    },
                                ),
                                fld("isReverse", Value::Bool(row.reflect)),
                            ],
                        ))
                    })
                    .collect();

                let mut translation_outputs = 0;
                let outputs: Vec<Value> = (0..self.physics_bindings[si].outputs.len())
                    .filter_map(|oi| {
                        let row = self.physics_bindings[si].outputs[oi]?;

                        let dgid =
                            self.f493("CPhysicsDataGuid", &make_uuid(K022, output_base + oi));

                        let dest_val = sref("CParameterGuid", &self.param_guid_ids[row.parameter]);

                        let (angle_scale, tx, ty) = match row.axis {
                            "SRC_TO_X" => (0.0, row.scale, 0.0),
                            "SRC_TO_Y" => (0.0, 0.0, row.scale),
                            _ => (row.scale, 0.0, 0.0),
                        };
                        if row.axis != "SRC_TO_G_ANGLE" {
                            translation_outputs += 1;
                        }

                        Some(obj(
                            "CPhysicsOutput",
                            vec![
                                fld("guid", sref("CPhysicsDataGuid", &dgid)),
                                fld("destination", dest_val),
                                fld("vertexIndex", Value::Int(row.vertex_index)),
                                fld(
                                    "translationScale",
                                    obj(
                                        "GVector2",
                                        vec![
                                            fld("x", Value::Float(tx)),
                                            fld("y", Value::Float(ty)),
                                        ],
                                    ),
                                ),
                                fld("angleScale", Value::Float(angle_scale)),
                                fld("weight", Value::Float(row.weight)),
                                fld(
                                    "type",
                                    Value::Enum {
                                        class_name: "CPhysicsSourceType".into(),
                                        variant: row.axis.into(),
                                    },
                                ),
                                fld("isReverse", Value::Bool(row.reflect)),
                            ],
                        ))
                    })
                    .collect();

                if translation_outputs != 0 {
                    log::warn!(
                        "Physics {setting_id_str}: Cubism 5.3 reopens {translation_outputs} X/Y output(s) as Angle, using translationScale.x. Keep the source physics3.json for runtime playback."
                    );
                }

                let vertices: Vec<Value> = setting
                    .get("Vertices")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .enumerate()
                            .map(|(vi, vtx)| {
                                let px = vtx
                                    .pointer("/Position/X")
                                    .and_then(|v| v.as_f64())
                                    .unwrap_or(0.0) as f32;
                                let py = vtx
                                    .pointer("/Position/Y")
                                    .and_then(|v| v.as_f64())
                                    .unwrap_or(0.0) as f32;
                                let mobility =
                                    vtx.get("Mobility").and_then(|v| v.as_f64()).unwrap_or(0.0)
                                        as f32;
                                let delay =
                                    vtx.get("Delay").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                                let accel =
                                    vtx.get("Acceleration")
                                        .and_then(|v| v.as_f64())
                                        .unwrap_or(0.0) as f32;
                                let radius =
                                    vtx.get("Radius").and_then(|v| v.as_f64()).unwrap_or(0.0)
                                        as f32;

                                let dgid = self
                                    .f493("CPhysicsDataGuid", &make_uuid(K022, vertex_base + vi));

                                obj(
                                    "CPhysicsVertex",
                                    vec![
                                        fld("guid", sref("CPhysicsDataGuid", &dgid)),
                                        fld(
                                            "position",
                                            obj(
                                                "GVector2",
                                                vec![
                                                    fld("x", Value::Float(px)),
                                                    fld("y", Value::Float(py)),
                                                ],
                                            ),
                                        ),
                                        fld("mobility", Value::Float(mobility)),
                                        fld("delay", Value::Float(delay)),
                                        fld("acceleration", Value::Float(accel)),
                                        fld("radius", Value::Float(radius)),
                                    ],
                                )
                            })
                            .collect()
                    })
                    .unwrap_or_default();

                next_row = vertex_base + vertices.len();

                let np_min = setting
                    .pointer("/Normalization/Position/Minimum")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(-10.0) as f32;
                let np_max = setting
                    .pointer("/Normalization/Position/Maximum")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(10.0) as f32;
                let np_def = setting
                    .pointer("/Normalization/Position/Default")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0) as f32;
                let na_min = setting
                    .pointer("/Normalization/Angle/Minimum")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(-10.0) as f32;
                let na_max = setting
                    .pointer("/Normalization/Angle/Maximum")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(10.0) as f32;
                let na_def = setting
                    .pointer("/Normalization/Angle/Default")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0) as f32;

                let phys_setting_shared_id = self.f010();
                let setting_id_val =
                    obj_a("CPhysicsSettingId", &[("idstr", setting_id_str)], vec![]);

                let phys_source = obj(
                    "CPhysicsSettingsSource",
                    vec![
                        fld("guid", sref("CPhysicsSettingsGuid", &phys_guid_id)),
                        fld("id", setting_id_val),
                        fld("name", Value::String(setting_name)),
                        fld("inputs", Value::List(inputs)),
                        fld("outputs", Value::List(outputs)),
                        fld("vertices", Value::List(vertices)),
                        fld("normalizedPositionValueMax", Value::Float(np_max)),
                        fld("normalizedPositionValueMin", Value::Float(np_min)),
                        fld("normalizedPositionDefaultValue", Value::Float(np_def)),
                        fld("normalizedAngleValueMax", Value::Float(na_max)),
                        fld("normalizedAngleValueMin", Value::Float(na_min)),
                        fld("normalizedAngleDefaultValue", Value::Float(na_def)),
                    ],
                );

                self.f456(phys_setting_shared_id.clone(), phys_source);
                physics_source_refs.push(sref("CPhysicsSettingsSource", &phys_setting_shared_id));
            }
        }

        obj(
            "CPhysicsSettingsSourceSet",
            vec![
                fld("_sourceCubismPhysics", Value::List(physics_source_refs)),
                fld("selectedCubismPhysics", selected_physics_guid),
                fld("settingFPS", setting_fps),
            ],
        )
    }

    pub(super) fn run(self) -> T026 {
        self.f625(false).expect("converter failed").f289()
    }

    pub(super) fn f625(mut self, include_psd_masks: bool) -> Result<T217, T024> {
        f654(self.moc, &self.pb_to_param)?;
        f679(self.moc)?;
        let parameter_tree = p6::T241::f251(self.display_info_json, &self.moc.parameters.ids)?;

        self.f491();

        self.coord_deformer_local_id = self.f457(obj(
            "CoordType",
            vec![fld("coordName", Value::String("DeformerLocal".into()))],
        ));
        self.coord_basic_coord_id = self.f457(obj(
            "CoordType",
            vec![fld("coordName", Value::String("Basic Coord".into()))],
        ));
        self.coord_canvas_id = self.f457(obj(
            "CoordType",
            vec![fld("coordName", Value::String("Canvas".into()))],
        ));

        let moc = self.moc;
        let root_part_guid_id = self.f493("CPartGuid", K094);

        let mut part_children = self.f077();
        let mut form_base: usize = 0;

        let (tex2d_ids, img_res_ids, mut file_entries) = self.f095();
        let mut psd_sidecar_entries = Vec::new();
        let mut psd_byte_arrays_by_path: HashMap<String, Value> = HashMap::new();
        if self.synthetic_psd.is_some() {
            f681(
                self.display_canvas.pixel_width.max(1) as u32,
                self.display_canvas.pixel_height.max(1) as u32,
            )?;
        }

        let mut model_image_guid_ids = Vec::with_capacity(moc.art_meshes.ids.len());
        for i in 0..moc.art_meshes.ids.len() {
            let mi_id = self.f493("CModelImageGuid", &make_uuid(K017, i));
            model_image_guid_ids.push(mi_id);
        }
        let raw_layout = p11::T155::new(
            self.textures.len(),
            self.embed_synthetic_layers,
            self.synthetic_psd.as_ref().map(|config| config.mode),
        );
        let mut layered_image_guid_ids = Vec::with_capacity(raw_layout.documents.len());
        let mut texture_atlas_guid_ids = Vec::with_capacity(self.textures.len());
        for t in 0..raw_layout.documents.len() {
            let li_id = self.f493("CLayeredImageGuid", &make_uuid(K013, t));
            layered_image_guid_ids.push(li_id);
        }
        for t in 0..self.textures.len() {
            let ta_id = self.f493("CTextureAtlasGuid", &make_uuid(K023, t));
            texture_atlas_guid_ids.push(ta_id);
        }

        self.display_canvas = self.f139();

        let default_rows = f163(moc, &self.pb_to_param, &self.parameter_default_overrides);
        let deformer_canvas = f137(
            moc,
            &default_rows,
            self.ppu,
            self.canvas_origin_x,
            self.canvas_origin_y,
        );
        let rotation_scale_factors = f524(moc);
        let (deformer_psd_default, deformer_psd_placement) = if (self.embed_synthetic_layers
            || self.synthetic_psd.is_some())
            && !self.textures.is_empty()
        {
            f138(&self, &default_rows, &rotation_scale_factors)?
        } else {
            (Vec::new(), Vec::new())
        };

        let n_art = moc.art_meshes.ids.len();
        let mut art_mesh_results: Vec<T008> = Vec::with_capacity(n_art);
        for i in 0..n_art {
            art_mesh_results.push(self.f056(
                i,
                &mut form_base,
                &tex2d_ids,
                &model_image_guid_ids,
                &texture_atlas_guid_ids,
                &deformer_canvas,
                &deformer_psd_default,
                &deformer_psd_placement,
                &root_part_guid_id,
            )?);
        }
        let _canvas_ox = moc.canvas.origin_x;
        let _canvas_oy = moc.canvas.origin_y;

        let blend_normal_id = self.f010();
        self.f456(
            blend_normal_id.clone(),
            obj("CBlend_Normal", vec![fld("super", obj("ACBlend", vec![]))]),
        );

        let synthetic_psd_config = self.synthetic_psd.clone();
        let decode_synthetic_textures =
            self.embed_synthetic_layers || synthetic_psd_config.is_some();
        let mut synthetic_psd_layers_by_texture: Vec<Option<Vec<T237>>> =
            (0..self.textures.len()).map(|_| None).collect();
        let mut embedded_synthetic_layers_by_texture: Vec<Option<Vec<T237>>> =
            (0..self.textures.len()).map(|_| None).collect();
        if decode_synthetic_textures {
            for t in 0..self.textures.len() {
                let texture_width = self.textures[t].width;
                let texture_height = self.textures[t].height;
                let (_, _, rgba_pixels) = f161(
                    t,
                    &self.textures[t].png_bytes,
                    texture_width,
                    texture_height,
                )?;

                if synthetic_psd_config.is_some() {
                    let mut synthetic_layers = f090(
                        t,
                        &rgba_pixels,
                        texture_width,
                        texture_height,
                        self.display_canvas.pixel_width.max(1) as u32,
                        self.display_canvas.pixel_height.max(1) as u32,
                        &art_mesh_results,
                    );

                    if synthetic_layers.is_empty() {
                        synthetic_layers.push(f608(
                            t,
                            texture_width,
                            texture_height,
                            rgba_pixels.clone(),
                        ));
                    }

                    f683(&synthetic_layers)?;
                    synthetic_psd_layers_by_texture[t] = Some(synthetic_layers);
                }

                if self.embed_synthetic_layers {
                    let embedded_layers = f061(
                        t,
                        &rgba_pixels,
                        texture_width,
                        texture_height,
                        &art_mesh_results,
                    )?;
                    f683(&embedded_layers)?;
                    embedded_synthetic_layers_by_texture[t] = Some(embedded_layers);
                }
            }
        }
        if synthetic_psd_config.is_some()
            && let Some(materials) = self.art_mesh_materials
        {
            for layer in synthetic_psd_layers_by_texture.iter().flatten().flatten() {
                if layer.meta.art_mesh_source_guid_id.is_none() {
                    continue;
                }
                if let Some(material) = materials.get(layer.meta.source_index) {
                    let (color, alpha) = material.f134();
                    if alpha != "OVER" {
                        log::warn!(
                            "synthetic PSD ArtMesh '{}' (source index {}) uses alpha {}; PSD raster material remains normal approximation",
                            moc.art_meshes.ids[layer.meta.source_index],
                            layer.meta.source_index,
                            alpha
                        );
                    } else if matches!(color, "ADD" | "MULTIPLY") {
                        log::warn!(
                            "synthetic PSD ArtMesh '{}' (source index {}) uses legacy color {}; PSD raster material remains normal approximation",
                            moc.art_meshes.ids[layer.meta.source_index],
                            layer.meta.source_index,
                            color
                        );
                    }
                }
                for part in f130(moc, layer.meta.parent_part_idx) {
                    if moc.parts.offscreen_rendering_sources_indices[part] >= 0 {
                        log::warn!(
                            "synthetic PSD ArtMesh '{}' (source index {}) belongs to offscreen Part '{}'; PSD group/offscreen composition is not recovered",
                            moc.art_meshes.ids[layer.meta.source_index],
                            layer.meta.source_index,
                            moc.parts.ids[part]
                        );
                    }
                }
            }
        }
        let mut mask_planes_by_source_index = if include_psd_masks && synthetic_psd_config.is_some()
        {
            p9::f091(
                moc,
                self.textures,
                &art_mesh_results,
                &synthetic_psd_layers_by_texture,
                &self.pb_to_param,
                &self.parameter_default_overrides,
            )?
        } else {
            HashMap::new()
        };

        if let Some(shared_psd_path) = self.f606().cloned() {
            let grouping_mode = synthetic_psd_config
                .as_ref()
                .map(|config| config.grouping_mode)
                .unwrap_or(T230::SplitPartGroups);
            let mut psd_documents = Vec::new();
            let mut record_masks = std::collections::BTreeMap::new();
            let mut record_materials = std::collections::BTreeMap::new();
            let mut record_offset = 0;
            for (texture_index, layers) in synthetic_psd_layers_by_texture.iter().enumerate() {
                let mut texture_materials = std::collections::BTreeMap::new();
                if let Some(layers) = layers
                    && let Some((width, height, document_layers, document_masks)) = f602(
                        moc,
                        texture_index,
                        self.display_canvas.pixel_width.max(1) as u32,
                        self.display_canvas.pixel_height.max(1) as u32,
                        layers,
                        grouping_mode,
                        &mut mask_planes_by_source_index,
                        self.art_mesh_materials,
                        &mut texture_materials,
                    )
                {
                    record_masks.extend(
                        document_masks
                            .into_iter()
                            .map(|(index, plane)| (index + record_offset, plane)),
                    );
                    record_materials.extend(
                        texture_materials
                            .into_iter()
                            .map(|(index, material)| (index + record_offset, material)),
                    );
                    record_offset += document_layers.len();
                    psd_documents.push((width, height, document_layers));
                }
            }
            let (psd_width, psd_height, all_psd_layers) =
                f344(psd_documents).expect("synthetic model PSD should have at least one layer");
            let sidecar = T154 {
                path: shared_psd_path.sidecar_output_path,
                width: psd_width,
                height: psd_height,
                layers: all_psd_layers,
            };
            let sidecar = T144::f704(sidecar, record_masks, record_materials);
            if self.embed_psd_bytes {
                psd_byte_arrays_by_path.insert(sidecar.path().to_owned(), sidecar.f190()?);
            }
            psd_sidecar_entries.push(sidecar);
        }

        let mut layered_image_ids = Vec::with_capacity(raw_layout.documents.len());
        let mut synthetic_leaf_layer_ref_by_source_id_by_texture: Vec<HashMap<String, T225>> =
            vec![HashMap::new(); self.textures.len()];
        let per_texture_psd = matches!(
            synthetic_psd_config.as_ref().map(|config| config.mode),
            Some(T233::PerTexture)
        );
        for (document_index, texture_indices) in raw_layout.documents.iter().enumerate() {
            let li_id = self.f010();
            let document_root_id = self.f010();
            let t = texture_indices[0];
            let synthetic_psd_path = self.f607(t).or_else(|| self.f606()).cloned();
            let layered_image_name = if !self.embed_synthetic_layers {
                format!("Texture {}", t)
            } else if per_texture_psd {
                f609(t)
            } else {
                "Runtime-derived model images".to_string()
            };

            let mut document_children = Vec::new();
            let mut document_entries = vec![sref("CLayerGroup", &document_root_id)];
            let mut psd_file_value = Value::Null;
            let mut psd_bytes_value = Value::Null;
            let mut psd_file_last_modified_value = Value::Long(0);

            for &t in texture_indices {
                let rl_id = if texture_indices.len() == 1 {
                    document_root_id.clone()
                } else {
                    self.f010()
                };
                let texture_root_name = if self.embed_synthetic_layers {
                    f609(t)
                } else {
                    "root".to_string()
                };
                let mut root_children = Vec::new();
                let mut layer_entry_refs = vec![sref("CLayerGroup", &rl_id)];
                let mut extra_group_shared = Vec::new();
                let mut record_materials = std::collections::BTreeMap::new();
                if per_texture_psd
                    && let (Some(synthetic_psd_path), Some(synthetic_layers)) = (
                        synthetic_psd_path.as_ref(),
                        synthetic_psd_layers_by_texture[t].as_ref(),
                    )
                    && let Some((psd_width, psd_height, psd_layers, record_masks)) = f602(
                        moc,
                        t,
                        self.display_canvas.pixel_width.max(1) as u32,
                        self.display_canvas.pixel_height.max(1) as u32,
                        synthetic_layers,
                        synthetic_psd_config
                            .as_ref()
                            .map(|config| config.grouping_mode)
                            .unwrap_or(T230::SplitPartGroups),
                        &mut mask_planes_by_source_index,
                        self.art_mesh_materials,
                        &mut record_materials,
                    )
                {
                    let sidecar = T154 {
                        path: synthetic_psd_path.sidecar_output_path.clone(),
                        width: psd_width,
                        height: psd_height,
                        layers: psd_layers,
                    };
                    let sidecar = T144::f704(sidecar, record_masks, record_materials);
                    if self.embed_psd_bytes {
                        psd_byte_arrays_by_path.insert(sidecar.path().to_owned(), sidecar.f190()?);
                    }
                    psd_sidecar_entries.push(sidecar);
                }

                if self.embed_synthetic_layers {
                    let synthetic_layers = embedded_synthetic_layers_by_texture[t]
                        .as_ref()
                        .expect("synthetic layers should be precomputed");
                    let layer_image_resources =
                        self.f089(t, synthetic_layers, &mut file_entries)?;

                    let hierarchy = f088(
                        &mut self,
                        &li_id,
                        &rl_id,
                        t,
                        synthetic_layers,
                        &layer_image_resources,
                        &blend_normal_id,
                    );
                    let T224 {
                        root_children: hierarchy_root_children,
                        layer_entry_refs: hierarchy_layer_entry_refs,
                        extra_group_shared: hierarchy_extra_group_shared,
                        leaf_layers,
                    } = hierarchy;
                    root_children = hierarchy_root_children;
                    layer_entry_refs = hierarchy_layer_entry_refs;
                    extra_group_shared = hierarchy_extra_group_shared;
                    synthetic_leaf_layer_ref_by_source_id_by_texture[t] = leaf_layers
                        .into_iter()
                        .map(|layer| (layer.art_mesh_source_id.clone(), layer))
                        .collect();
                }

                for (group_id, group_value) in extra_group_shared {
                    self.f456(group_id, group_value);
                }

                let root_layer = p11::f311(
                    texture_root_name,
                    &make_uuid(K014, t),
                    &li_id,
                    if texture_indices.len() == 1 {
                        Value::Null
                    } else {
                        sref("CLayerGroup", &document_root_id)
                    },
                    &blend_normal_id,
                    root_children,
                );
                self.f456(rl_id.clone(), root_layer);
                if texture_indices.len() > 1 {
                    document_children.push(sref("CLayerGroup", &rl_id));
                    document_entries.extend(layer_entry_refs);
                } else {
                    document_entries = layer_entry_refs;
                }
            }

            if texture_indices.len() > 1 {
                self.f456(
                    document_root_id.clone(),
                    p11::f311(
                        "Runtime-derived model images".into(),
                        &make_uuid(K014, 0x80_0000 + document_index),
                        &li_id,
                        Value::Null,
                        &blend_normal_id,
                        document_children,
                    ),
                );
            }
            if let Some(synthetic_psd_path) = synthetic_psd_path {
                psd_bytes_value = psd_byte_arrays_by_path
                    .get(&synthetic_psd_path.sidecar_output_path)
                    .cloned()
                    .unwrap_or(Value::Null);
                psd_file_value = Value::FileText(synthetic_psd_path.editor_visible_path);
                psd_file_last_modified_value = Value::Long(1);
            }

            let layered_image = obj(
                "CLayeredImage",
                vec![
                    fld("name", Value::String(layered_image_name)),
                    fld("memo", Value::String(String::new())),
                    fld("width", Value::Int(self.display_canvas.pixel_width.max(1))),
                    fld(
                        "height",
                        Value::Int(self.display_canvas.pixel_height.max(1)),
                    ),
                    fld("psdFile", psd_file_value),
                    fld("description", Value::String(String::new())),
                    fld(
                        "guid",
                        sref("CLayeredImageGuid", &layered_image_guid_ids[document_index]),
                    ),
                    fld("psdBytes", psd_bytes_value),
                    fld("psdFileLastModified", psd_file_last_modified_value),
                    fld("_rootLayer", sref("CLayerGroup", &document_root_id)),
                    fld(
                        "layerSet",
                        obj(
                            "LayerSet",
                            vec![
                                fld("_layeredImage", sref("CLayeredImage", &li_id)),
                                fld("_layerEntryList", Value::List(document_entries)),
                            ],
                        ),
                    ),
                    fld("icon16", Value::Null),
                    fld("icon64", Value::Null),
                ],
            );
            self.f456(li_id.clone(), layered_image);
            layered_image_ids.push(li_id);
        }

        let fvid_current_image_id = self.f010();
        self.f456(
            fvid_current_image_id.clone(),
            obj_a("FilterValueId", &[("idstr", "mi_currentImageGuid")], vec![]),
        );
        let fvid_layer_input_id = self.f010();
        self.f456(
            fvid_layer_input_id.clone(),
            obj_a(
                "FilterValueId",
                &[("idstr", "mi_input_layerInputData")],
                vec![],
            ),
        );

        let group_ids: Vec<_> = (0..raw_layout.f268()).map(|_| self.f010()).collect();
        let mut pre_atlas_ids = Vec::with_capacity(self.textures.len());
        for _ in 0..self.textures.len() {
            pre_atlas_ids.push(self.f010());
        }
        let mut model_image_refs_by_group = vec![Vec::new(); group_ids.len()];
        let mut model_image_entries_per_tex: Vec<Vec<Value>> =
            vec![Vec::new(); self.textures.len()];
        let mut missing_selector_layer_sources: Vec<(usize, String)> = Vec::new();

        for amr in &art_mesh_results {
            if amr.tex_no >= self.textures.len() {
                continue;
            }
            let raw_guid_id = &layered_image_guid_ids[raw_layout.document(amr.tex_no)];
            let group_index = raw_layout.group(amr.tex_no);
            let selector_layer = synthetic_leaf_layer_ref_by_source_id_by_texture
                .get(amr.tex_no)
                .and_then(|by_source_id| by_source_id.get(&amr.source_id));
            let mut selector_translation = [0.0; 2];
            let mut reference_origin = [0.0; 2];
            if let Some(layer_ref) = selector_layer {
                let (atlas_x, atlas_y) = layer_ref
                    .atlas_origin
                    .expect("embedded synthetic leaf must retain its atlas crop origin");
                for (axis, (crop, doc)) in [(atlas_x, layer_ref.doc_x), (atlas_y, layer_ref.doc_y)]
                    .into_iter()
                    .enumerate()
                {
                    let translation = (i64::from(crop) - i64::from(doc)) as f32;
                    selector_translation[axis] = translation;
                    reference_origin[axis] =
                        (f64::from(translation) + f64::from(doc) - f64::from(crop)) as f32;
                }
            }
            if reference_origin != [0.0; 2] {
                self.f570(amr, reference_origin);
            }
            let layer_selector_map_entries = if let Some(layer_ref) = selector_layer {
                vec![(
                    sref("CLayeredImageGuid", raw_guid_id),
                    Value::List(vec![obj(
                        "CLayerInputData",
                        vec![
                            fld("layer", sref("CLayer", &layer_ref.layer_shared_id)),
                            fld(
                                "affine",
                                obj_a(
                                    "CAffine",
                                    &[
                                        ("m00", "1"),
                                        ("m01", "0"),
                                        ("m02", &selector_translation[0].to_string()),
                                        ("m10", "0"),
                                        ("m11", "1"),
                                        ("m12", &selector_translation[1].to_string()),
                                    ],
                                    vec![],
                                ),
                            ),
                            fld("clippingOnTexturePx", Value::Null),
                        ],
                    )]),
                )]
            } else {
                if self.embed_synthetic_layers {
                    missing_selector_layer_sources.push((amr.tex_no, amr.source_id.clone()));
                }
                Vec::new()
            };
            let (
                filtered_image_id,
                filtered_image_width,
                filtered_image_height,
                material_local_to_canvas,
            ) = if let Some(layer_ref) = selector_layer {
                let (atlas_x, atlas_y) = layer_ref
                    .atlas_origin
                    .expect("embedded synthetic leaf must retain its atlas crop origin");
                (
                    layer_ref.image_resource_id.clone(),
                    layer_ref.width,
                    layer_ref.height,
                    T001 {
                        m00: 1.0,
                        m01: 0.0,
                        m02: (f64::from(atlas_x) + f64::from(reference_origin[0])) as f32,
                        m10: 0.0,
                        m11: 1.0,
                        m12: (f64::from(atlas_y) + f64::from(reference_origin[1])) as f32,
                    },
                )
            } else {
                (
                    img_res_ids[amr.tex_no].clone(),
                    self.textures[amr.tex_no].width,
                    self.textures[amr.tex_no].height,
                    T001 {
                        m00: 1.0,
                        m01: 0.0,
                        m02: 0.0,
                        m10: 0.0,
                        m11: 1.0,
                        m12: 0.0,
                    },
                )
            };
            let model_image_version = if selector_layer.is_some() { "4" } else { "1" };
            let material = f008(material_local_to_canvas);
            let (input_filter, material) = if selector_layer.is_some() {
                let ids = std::array::from_fn(|_| self.f010());
                let input_filter = f014(&mut self.shared, ids);
                (input_filter, material)
            } else {
                let ids = std::array::from_fn(|_| self.f010());
                p14::build(
                    &mut self.shared,
                    ids,
                    sref("CImageResource", &filtered_image_id),
                    material,
                )
            };

            let mi = obj_a(
                "CModelImage",
                &[("modelImageVersion", model_image_version)],
                vec![
                    fld(
                        "guid",
                        sref("CModelImageGuid", &model_image_guid_ids[amr.source_index]),
                    ),
                    fld("name", Value::String(format!("Layer {}", amr.source_index))),
                    fld("inputFilter", input_filter),
                    fld(
                        "inputFilterEnv",
                        obj(
                            "ModelImageFilterEnv",
                            vec![fld(
                                "super",
                                obj(
                                    "FilterEnv",
                                    vec![
                                        fld("parentEnv", Value::Null),
                                        fld(
                                            "envValues",
                                            Value::Map(vec![
                                                (
                                                    sref("FilterValueId", &fvid_current_image_id),
                                                    obj(
                                                        "EnvValueSet",
                                                        vec![
                                                            fld(
                                                                "id",
                                                                sref(
                                                                    "FilterValueId",
                                                                    &fvid_current_image_id,
                                                                ),
                                                            ),
                                                            fld(
                                                                "value",
                                                                sref(
                                                                    "CLayeredImageGuid",
                                                                    raw_guid_id,
                                                                ),
                                                            ),
                                                            fld("updateTimeMs", Value::Long(0)),
                                                        ],
                                                    ),
                                                ),
                                                (
                                                    sref("FilterValueId", &fvid_layer_input_id),
                                                    obj(
                                                        "EnvValueSet",
                                                        vec![
                                                            fld(
                                                                "id",
                                                                sref(
                                                                    "FilterValueId",
                                                                    &fvid_layer_input_id,
                                                                ),
                                                            ),
                                                            fld(
                                                                "value",
                                                                obj(
                                                                    "CLayerSelectorMap",
                                                                    vec![fld(
                                                                        "_imageToLayerInput",
                                                                        Value::LinkedMap(
                                                                            layer_selector_map_entries,
                                                                        ),
                                                                    )],
                                                                ),
                                                            ),
                                                            fld("updateTimeMs", Value::Long(0)),
                                                        ],
                                                    ),
                                                ),
                                            ]),
                                        ),
                                    ],
                                ),
                            )],
                        ),
                    ),
                    fld(
                        "_filteredImage",
                        sref("CImageResource", &filtered_image_id),
                    ),
                    fld("icon16", Value::Null),
                    fld("_materialLocalToCanvasTransform", material),
                    fld("_group", sref("CModelImageGroup", &group_ids[group_index])),
                    fld(
                        "linkedRawImageGuids",
                        Value::List(vec![sref(
                            "CLayeredImageGuid",
                            raw_guid_id,
                        )]),
                    ),
                    fld(
                        "cachedImageManager",
                        f100(
                            &filtered_image_id,
                            filtered_image_width,
                            filtered_image_height,
                        ),
                    ),
                    fld("memo", Value::String(String::new())),
                ],
            );
            let mi_id = self.f457(mi);

            let entry = obj(
                "ModelImageEntry",
                vec![
                    fld("atlas", sref("CTextureAtlas", &pre_atlas_ids[amr.tex_no])),
                    fld(
                        "modelImageGuid",
                        sref("CModelImageGuid", &model_image_guid_ids[amr.source_index]),
                    ),
                    fld(
                        "atlasLocalToCanvasTransform",
                        obj_a(
                            "CAffine",
                            &[
                                ("m00", "1"),
                                ("m01", "0"),
                                ("m02", &reference_origin[0].to_string()),
                                ("m10", "0"),
                                ("m11", "1"),
                                ("m12", &reference_origin[1].to_string()),
                            ],
                            vec![],
                        ),
                    ),
                    fld(
                        "materialLocalToAtlasTransform",
                        obj(
                            "GTransform2",
                            vec![
                                fld("x", Value::Float(0.0)),
                                fld("y", Value::Float(0.0)),
                                fld("scaleX", Value::Float(1.0)),
                                fld("scaleY", Value::Float(1.0)),
                                fld("angle", Value::Float(0.0)),
                            ],
                        ),
                    ),
                ],
            );
            model_image_entries_per_tex[amr.tex_no].push(entry);
            model_image_refs_by_group[group_index].push(sref("CModelImage", &mi_id));
        }
        if !missing_selector_layer_sources.is_empty() {
            let preview = missing_selector_layer_sources
                .iter()
                .take(8)
                .map(|(tex_no, source_id)| format!("tex{tex_no}:{source_id}"))
                .collect::<Vec<_>>()
                .join(", ");
            let more_count = missing_selector_layer_sources.len().saturating_sub(8);
            let suffix = if more_count == 0 {
                String::new()
            } else {
                format!(", and {more_count} more")
            };
            log::warn!(
                "{} CModelImage selector map(s) left empty because no embedded component-crop synthetic leaf layer matched ArtMesh source_id: {}{}",
                missing_selector_layer_sources.len(),
                preview,
                suffix
            );
        }
        for (group_index, group_id) in group_ids.iter().enumerate() {
            let all_layered_guid_refs = raw_layout
                .f269(group_index)
                .map(|index| sref("CLayeredImageGuid", &layered_image_guid_ids[index]))
                .collect();
            let model_image_group = obj(
                "CModelImageGroup",
                vec![
                    fld(
                        "groupName",
                        Value::String(if self.embed_synthetic_layers {
                            "Runtime-derived model images".into()
                        } else {
                            "Default".into()
                        }),
                    ),
                    fld("memo", Value::String(String::new())),
                    fld("_linkedRawImageGuids", Value::List(all_layered_guid_refs)),
                    fld(
                        "_modelImages",
                        Value::List(std::mem::take(&mut model_image_refs_by_group[group_index])),
                    ),
                ],
            );
            self.f456(group_id.clone(), model_image_group);
        }

        let mut texture_atlas_ids = Vec::with_capacity(self.textures.len());
        for t in 0..self.textures.len() {
            let entries = std::mem::take(&mut model_image_entries_per_tex[t]);
            let atlas = obj(
                "CTextureAtlas",
                vec![
                    fld("name", Value::String(format!("Texture Atlas {}", t))),
                    fld("width", Value::Int(self.textures[t].width as i32)),
                    fld("height", Value::Int(self.textures[t].height as i32)),
                    fld("cachedAtlasImage", sref("CImageResource", &img_res_ids[t])),
                    fld("lockCachedAtlasImage", Value::Bool(true)),
                    fld(
                        "guid",
                        sref("CTextureAtlasGuid", &texture_atlas_guid_ids[t]),
                    ),
                    fld("modelImages", Value::List(entries)),
                ],
            );
            self.f456(pre_atlas_ids[t].clone(), atlas);
            texture_atlas_ids.push(pre_atlas_ids[t].clone());
        }

        let tex_image_children: Vec<Value> = (0..self.textures.len())
            .map(|t| {
                obj(
                    "CTextureImage",
                    vec![
                        fld("textureName", Value::String(format!("texture_{:02}", t))),
                        fld("imageResource", sref("CImageResource", &img_res_ids[t])),
                    ],
                )
            })
            .collect();

        let raw_images: Vec<Value> = layered_image_ids
            .iter()
            .map(|li_id| {
                obj(
                    "LayeredImageWrapper",
                    vec![
                        fld("image", sref("CLayeredImage", li_id)),
                        fld("importedTimeMSec", Value::Long(-1)),
                        fld("lastModifiedTimeMSec", Value::Long(0)),
                        fld("isReplaced", Value::Bool(false)),
                    ],
                )
            })
            .collect();

        let texture_atlas_refs: Vec<Value> = texture_atlas_ids
            .iter()
            .map(|id| sref("CTextureAtlas", id))
            .collect();

        let texture_manager = obj(
            "CTextureManager",
            vec![
                fld(
                    "textureList",
                    obj(
                        "TextureImageGroup",
                        vec![fld("children", Value::List(tex_image_children))],
                    ),
                ),
                fld("_rawImages", Value::List(raw_images)),
                fld(
                    "_modelImageGroups",
                    Value::List(
                        group_ids
                            .iter()
                            .map(|id| sref("CModelImageGroup", id))
                            .collect(),
                    ),
                ),
                fld("_textureAtlases", Value::List(texture_atlas_refs)),
                fld("isTextureInputModelImageMode", Value::Bool(true)),
                fld("previewReductionRatio", Value::Int(1)),
                fld("artPathBrushUsingLayeredImageIds", Value::List(vec![])),
            ],
        );

        let n_def = moc.deformers.ids.len();
        let mut deformer_entries: Vec<(usize, String)> = Vec::with_capacity(n_def);
        for i in 0..n_def {
            let spec = moc.deformers.specific_sources_indices[i] as usize;
            let id = match moc.deformers.types[i] {
                0 => self.f096(
                    i,
                    spec,
                    &mut form_base,
                    &deformer_canvas,
                    &root_part_guid_id,
                )?,
                1 => self.f082(
                    i,
                    spec,
                    &mut form_base,
                    &deformer_canvas,
                    rotation_scale_factors[i],
                    &root_part_guid_id,
                )?,
                t => {
                    log::warn!("Unknown deformer type {} at index {}", t, i);
                    continue;
                }
            };
            match id {
                Some(id) => deformer_entries.push((i, id)),
                None => log::warn!("Skipping Deformer[{}] '{}'", i, moc.deformers.ids[i]),
            }
        }

        let n_glue = moc.glue.ids.len();
        let mut glue_ids = Vec::with_capacity(n_glue);
        for i in 0..n_glue {
            match self.f064(i, &mut form_base, &root_part_guid_id)? {
                Some(id) => glue_ids.push(id),
                None => log::warn!("Skipping Glue[{}] '{}'", i, moc.glue.ids[i]),
            }
        }

        let n_parts = moc.parts.ids.len();
        let mut part_ids = Vec::with_capacity(n_parts);

        for i in 0..n_parts {
            let children = part_children.remove(&i).unwrap_or_default();
            match self.f076(i, children, &mut form_base, Some(&root_part_guid_id))? {
                Some(id) => {
                    part_ids.push(id);
                }
                None => log::warn!("Skipping Part[{}] '{}'", i, moc.parts.ids[i]),
            }
        }

        let runtime_part_ids: HashSet<&str> = moc.parts.ids.iter().map(String::as_str).collect();
        let mut default_parts: Vec<(String, String)> = Vec::new();
        if !runtime_part_ids.contains("PartBackground") && self.f178("PartBackground") {
            default_parts.push(self.f059(
                "PartBackground",
                "Background",
                0,
                false,
                &root_part_guid_id,
                &mut form_base,
            ));
        }
        if !runtime_part_ids.contains("PartSketch") && self.f178("PartSketch") {
            default_parts.push(self.f059(
                "PartSketch",
                "[Sketch]",
                1000,
                true,
                &root_part_guid_id,
                &mut form_base,
            ));
        }
        let mut extra_part_ids: Vec<String> = self
            .extra_part_ids
            .iter()
            .filter(|id| !runtime_part_ids.contains(id.as_str()))
            .filter(|id| id.as_str() != "PartBackground" && id.as_str() != "PartSketch")
            .cloned()
            .collect();
        extra_part_ids.sort();
        for part_id in extra_part_ids {
            default_parts.push(self.f059(
                &part_id,
                &part_id,
                500,
                false,
                &root_part_guid_id,
                &mut form_base,
            ));
        }

        let default_part_ids: Vec<String> =
            default_parts.iter().map(|(id, _)| id.clone()).collect();

        let root_child_guids = self.f081(&default_parts);

        let root_form_guid_id = self.f493("CFormGuid", &make_uuid(K011, form_base));
        let root_grid_id = self.f457(obj(
            "KeyformGridSource",
            vec![
                fld(
                    "keyformsOnGrid",
                    Value::List(vec![obj(
                        "KeyformOnGrid",
                        vec![
                            fld(
                                "accessKey",
                                obj(
                                    "KeyformGridAccessKey",
                                    vec![fld("_keyOnParameterList", Value::List(vec![]))],
                                ),
                            ),
                            fld("keyformGuid", sref("CFormGuid", &root_form_guid_id)),
                        ],
                    )]),
                ),
                fld("keyformBindings", Value::List(vec![])),
                fld("initialKeyform", sref("CFormGuid", &root_form_guid_id)),
            ],
        ));

        let root_source_id = self.f010();

        let root_form = self.f414(&root_form_guid_id, &root_source_id, 500, None);

        let root_part = self.f419(
            vec![
                fld(
                    "super",
                    obj(
                        "ACParameterControllableSource",
                        vec![
                            fld("localName", Value::String("Root Part".into())),
                            fld("isVisible", Value::Bool(true)),
                            fld("isLocked", Value::Bool(true)),
                            fld("parentGuid", Value::Null),
                            fld(
                                "keyformGridSource",
                                sref("KeyformGridSource", &root_grid_id),
                            ),
                            fld("_extensions", Value::List(vec![])),
                        ],
                    ),
                ),
                fld("guid", sref("CPartGuid", &root_part_guid_id)),
                fld("targetDeformerGuid", self.f390()),
                fld("id", obj_a("CPartId", &[("idstr", "__RootPart__")], vec![])),
                fld("enableDrawOrderGroup", Value::Bool(false)),
                fld("defaultOrder_forEditor", Value::Int(500)),
                fld("isSketch", Value::Bool(false)),
                fld(
                    "partsEditColor",
                    obj(
                        "CColor",
                        vec![
                            fld("red", Value::Float(1.0)),
                            fld("green", Value::Float(1.0)),
                            fld("blue", Value::Float(1.0)),
                            fld("alpha", Value::Float(1.0)),
                        ],
                    ),
                ),
                fld("_childGuids", Value::List(root_child_guids)),
                fld("keyforms", Value::List(vec![root_form])),
            ],
            None,
        );
        self.f456(root_source_id.clone(), root_part);

        let (group_set, root_group, params) = parameter_tree.serialize(&mut self);

        let model_guid = obj_a(
            "CModelGuid",
            &[("uuid", &make_uuid(K016, 0)), ("note", "")],
            vec![],
        );

        let canvas = obj(
            "CImageCanvas",
            vec![
                fld("pixelWidth", Value::Int(self.display_canvas.pixel_width)),
                fld("pixelHeight", Value::Int(self.display_canvas.pixel_height)),
                fld(
                    "background",
                    obj(
                        "CColor",
                        vec![
                            fld("red", Value::Float(1.0)),
                            fld("green", Value::Float(1.0)),
                            fld("blue", Value::Float(1.0)),
                            fld("alpha", Value::Float(1.0)),
                        ],
                    ),
                ),
            ],
        );

        let drawable_refs: Vec<Value> = art_mesh_results
            .iter()
            .map(|mesh| sref("CArtMeshSource", &mesh.source_id))
            .collect();
        let deformer_refs: Vec<Value> = deformer_entries
            .iter()
            .map(|(i, id)| match moc.deformers.types[*i] {
                0 => sref("CWarpDeformerSource", id),
                _ => sref("CRotationDeformerSource", id),
            })
            .collect();
        let glue_refs: Vec<Value> = glue_ids.iter().map(|id| sref("CGlueSource", id)).collect();
        let mut part_refs: Vec<Value> = Vec::with_capacity(part_ids.len() + 1);
        part_refs.push(sref("CPartSource", &root_source_id));
        part_refs.extend(default_part_ids.iter().map(|id| sref("CPartSource", id)));
        part_refs.extend(part_ids.iter().map(|id| sref("CPartSource", id)));

        let effect_parameter_groups = self.f060();
        let model_export_setting = self.f070();

        let model_info = obj(
            "CModelInfo",
            vec![
                fld("pixelsPerUnit", Value::Float(1.0)),
                fld(
                    "originInPixels",
                    obj(
                        "CPoint",
                        vec![fld("x", Value::Int(0)), fld("y", Value::Int(0))],
                    ),
                ),
                fld("_effectParameterGroups", effect_parameter_groups),
            ],
        );

        let physics = self.f079();

        let main = obj_a(
            "CModelSource",
            &[("isDefaultKeyformLocked", "false")],
            vec![
                fld("guid", model_guid),
                fld("name", Value::String("Converted Model".into())),
                fld("editorEdition", obj("EditorEdition", Vec::new())),
                fld("canvas", canvas),
                fld("parameterSourceSet", params),
                fld("textureManager", texture_manager),
                fld("useLegacyDrawOrder__testImpl", Value::Bool(false)),
                fld(
                    "drawableSourceSet",
                    obj(
                        "CDrawableSourceSet",
                        vec![fld("_sources", Value::List(drawable_refs))],
                    ),
                ),
                fld(
                    "deformerSourceSet",
                    obj(
                        "CDeformerSourceSet",
                        vec![fld("_sources", Value::List(deformer_refs))],
                    ),
                ),
                fld(
                    "affecterSourceSet",
                    obj(
                        "CAffecterSourceSet",
                        vec![fld("_sources", Value::List(glue_refs))],
                    ),
                ),
                fld(
                    "partSourceSet",
                    obj(
                        "CPartSourceSet",
                        vec![fld("_sources", Value::List(part_refs))],
                    ),
                ),
                fld("physicsSettingsSourceSet", physics),
                fld("rootPart", sref("CPartSource", &root_source_id)),
                fld("parameterGroupSet", group_set),
                fld("rootParameterGroup", root_group),
                fld("modelInfo", model_info),
                fld(
                    "modelOptions",
                    Value::Map(vec![(
                        Value::String("MODEL_EXPORT_SETTING_KEY".into()),
                        model_export_setting,
                    )]),
                ),
                fld(
                    "gameMotionSet",
                    obj(
                        "CGameMotionSet",
                        vec![
                            fld("gameMotions", Value::List(vec![])),
                            fld("gameMotionGroups", Value::List(vec![])),
                        ],
                    ),
                ),
                fld(
                    "modelViewerSetting",
                    obj(
                        "ModelViewerSetting",
                        vec![fld("trackCursorSettings", Value::List(vec![]))],
                    ),
                ),
                fld(
                    "guides",
                    obj(
                        "CGuidesSetting",
                        vec![fld("guidesModeling", Value::List(vec![]))],
                    ),
                ),
                fld("targetVersionNo", Value::Int(f356(self.moc.header.version))),
                fld("latestVersionOfLastModelerNo", Value::Int(400000)),
                fld(
                    "artPathBrushesSetting",
                    obj(
                        "CArtPathBrushSetting",
                        vec![fld("brushes", Value::List(vec![]))],
                    ),
                ),
            ],
        );

        let mut document = T036 {
            versions: vec![
                ("CModelSource".into(), 15),
                ("CArtMeshSource".into(), 5),
                ("KeyformGridSource".into(), 1),
                ("CParameterGroup".into(), 3),
                ("CRotationDeformerForm".into(), 1),
                ("ACDeformerOriginalShape".into(), 1),
                ("WarpDeformerOriginalShape".into(), 1),
                ("RotationDeformerOriginalShape".into(), 1),
                ("CLabelColor".into(), 0),
                ("CModelImage".into(), 3),
                (
                    "com.live2d.cubism.doc.model.texture.textureAtlas.ModelImageEntry".into(),
                    2,
                ),
            ],
            imports: Self::import_list(),
            file_format_version: "401000004".into(),
            shared: self.shared,
            main,
        };
        if self.offscreen_parts.is_some() {
            document
                .versions
                .extend([("CPartSource".into(), 2), ("CPartForm".into(), 2)]);
        }
        if self.scalar_morphs.is_some() {
            document.versions.push(("KeyFormMorphTarget".into(), 2));
            document.imports.push(
                "com.live2d.cubism.doc.model.morphTarget.MorphTargetEditBaseParameterMap".into(),
            );
        }
        f637(&document)?;

        Ok(T217 {
            document,
            file_entries,
            psd_sidecar_entries,
            canvas_width: self.display_canvas.pixel_width,
            canvas_height: self.display_canvas.pixel_height,
        })
    }

    pub(super) fn import_list() -> Vec<String> {
        [

            "com.live2d.type.Guid",
            "com.live2d.type.CParameterGuid",
            "com.live2d.type.CDrawableGuid",
            "com.live2d.type.CDeformerGuid",
            "com.live2d.type.CPartGuid",
            "com.live2d.type.CAffecterGuid",
            "com.live2d.type.CFormGuid",
            "com.live2d.type.CModelGuid",
            "com.live2d.type.CParameterGroupGuid",
            "com.live2d.type.CAliasGuid",
            "com.live2d.type.CAnimationGuid",
            "com.live2d.type.CArtPathBrushGuid",
            "com.live2d.type.CArtPathPointGuid",
            "com.live2d.type.CControllerCurveGuid",
            "com.live2d.type.CControllerPointGuid",
            "com.live2d.type.CExtensionGuid",
            "com.live2d.type.CLayerGuid",
            "com.live2d.type.CLayeredImageGuid",
            "com.live2d.type.CModelImageGuid",
            "com.live2d.type.CMotionSyncSettingGuid",
            "com.live2d.type.CParamCtrlPointGuid",
            "com.live2d.type.CParameterControllableGuid",
            "com.live2d.type.CPhysicsDataGuid",
            "com.live2d.type.CPhysicsSettingsGuid",
            "com.live2d.type.CPlaylistGuid",
            "com.live2d.type.CResourceGroupGuid",
            "com.live2d.type.CResourceGuid",
            "com.live2d.type.CSceneBlendingSettingsGuid",
            "com.live2d.type.CSceneGroupGuid",
            "com.live2d.type.CSceneGuid",
            "com.live2d.type.CTextureAtlasGuid",
            "com.live2d.type.CTrackGuid",
            "com.live2d.type.CWorkspaceGroupGuid",
            "com.live2d.type.CWorkspaceGuid",
            "com.live2d.type.CWritableImageGuid",
            "com.live2d.type.CEViewContextGuid",
            "com.live2d.type.CGameDataGuid",
            "com.live2d.type.CGameMotionGuid",
            "com.live2d.type.CGuideGuid",
            "com.live2d.type.FileContentInstanceGuid",
            "com.live2d.type.FilterDefGuid",
            "com.live2d.type.GEditableMeshGuid",
            "com.live2d.type.GEntityGuid",
            "com.live2d.type.GlWrapperGuid",
            "com.live2d.type.GShaderGuid",
            "com.live2d.type.GTextureGuid",
            "com.live2d.type.MotionSyncPresetGuid",
            "com.live2d.type.ParamCtrlGoalDataGuid",
            "com.live2d.type.ParamCtrlMarkerGuid",
            "com.live2d.type.SGLayoutGuid",
            "com.live2d.type.SGPanelGuid",
            "com.live2d.type.StaticFilterDefGuid",
            "com.live2d.type.SyncAudioParamGuid",
            "com.live2d.type.SyncCubismParamGuid",
            "com.live2d.type.CColor",
            "com.live2d.type.CFloatColor",
            "com.live2d.type.CAffine",
            "com.live2d.type.CPoint",
            "com.live2d.type.CRect",
            "com.live2d.type.CSize",
            "com.live2d.type.CInsets",
            "com.live2d.type.CArrayList",

            "com.live2d.doc.CoordType",

            "com.live2d.graphics.CImageCanvas",
            "com.live2d.graphics.CImage",
            "com.live2d.graphics.CImageResource",
            "com.live2d.graphics.CWritableImage",
            "com.live2d.graphics.cachedImage.CCachedImage",
            "com.live2d.graphics.cachedImage.CCachedImageManager",
            "com.live2d.graphics.cachedImage.CachedImageType",

            "com.live2d.graphics3d.type.GVector2",
            "com.live2d.graphics3d.type.GVector3",
            "com.live2d.graphics3d.type.GVector3D",
            "com.live2d.graphics3d.type.GVector4",
            "com.live2d.graphics3d.type.GBounds",
            "com.live2d.graphics3d.type.GRectF",
            "com.live2d.graphics3d.type.GSize",
            "com.live2d.graphics3d.type.GMatrix23",
            "com.live2d.graphics3d.type.GMatrix34",
            "com.live2d.graphics3d.type.GMatrix44",
            "com.live2d.graphics3d.type.GMatrix44D",
            "com.live2d.graphics3d.type.GPolygon",
            "com.live2d.graphics3d.type.GQuat",
            "com.live2d.graphics3d.type.GEulerAngles",
            "com.live2d.graphics3d.type.GLine",
            "com.live2d.graphics3d.type.GCubicCurve",

            "com.live2d.graphics3d.texture.GTexture",
            "com.live2d.graphics3d.texture.GTexture$FilterMode",
            "com.live2d.graphics3d.texture.GTexture2D",
            "com.live2d.graphics3d.texture.WrapMode",
            "com.live2d.graphics3d.texture.Anisotropy",
            "com.live2d.graphics3d.texture.MinFilter",
            "com.live2d.graphics3d.texture.MagFilter",

            "com.live2d.cubism.doc.model.CModelSource",
            "com.live2d.cubism.doc.model.CModelInfo",
            "com.live2d.cubism.doc.model.CModel",
            "com.live2d.cubism.doc.model.ACForm",
            "com.live2d.cubism.doc.model.ACParameterControllableSource",
            "com.live2d.cubism.doc.model.CLabelColor",
            "com.live2d.cubism.doc.model.CLabelColorType",
            "com.live2d.cubism.doc.model.CLabelColorImpactType",
            "com.live2d.cubism.doc.model.CEffectParameterGroups",
            "com.live2d.cubism.doc.model.EffectParameterType",

            "com.live2d.cubism.doc.model.id.CDrawableId",
            "com.live2d.cubism.doc.model.id.CDeformerId",
            "com.live2d.cubism.doc.model.id.CPartId",
            "com.live2d.cubism.doc.model.id.CAffecterId",
            "com.live2d.cubism.doc.model.id.CParameterId",
            "com.live2d.cubism.doc.model.id.CParameterGroupId",
            "com.live2d.cubism.doc.model.id.CAliasId",
            "com.live2d.cubism.doc.model.id.CArtPathBrushId",
            "com.live2d.cubism.doc.model.id.CAttrId",
            "com.live2d.cubism.doc.model.id.CEffectId",
            "com.live2d.cubism.doc.model.id.CMotionSyncSettingId",
            "com.live2d.cubism.doc.model.id.CMvParameterGroupId",
            "com.live2d.cubism.doc.model.id.CParameterControllableId",
            "com.live2d.cubism.doc.model.id.CPhysicsSettingId",
            "com.live2d.cubism.doc.model.id.CResourceOptionId",
            "com.live2d.cubism.doc.model.id.MotionSyncPresetId",

            "com.live2d.cubism.doc.model.param.CParameterSource",
            "com.live2d.cubism.doc.model.param.CParameterSource$Type",
            "com.live2d.cubism.doc.model.param.CParameterSourceSet",
            "com.live2d.cubism.doc.model.param.group.CParameterGroup",
            "com.live2d.cubism.doc.model.param.group.CParameterGroupSet",

            "com.live2d.cubism.doc.model.drawable.ACDrawableSource",
            "com.live2d.cubism.doc.model.drawable.ACDrawableForm",
            "com.live2d.cubism.doc.model.drawable.CDrawableSourceSet",
            "com.live2d.cubism.doc.model.drawable.ColorComposition",
            "com.live2d.cubism.doc.model.drawable.AlphaComposition",
            "com.live2d.cubism.doc.model.drawable.TextureState",
            "com.live2d.cubism.doc.model.drawable.artMesh.CArtMeshForm",
            "com.live2d.cubism.doc.model.drawable.artMesh.CArtMeshSource",
            "com.live2d.cubism.doc.model.drawable.artMesh.MeshPointRef",
            "com.live2d.cubism.doc.model.drawable.artMesh.MeshPointRefEx",
            "com.live2d.cubism.doc.model.drawable.artMesh.PointInTriangle",
            "com.live2d.cubism.doc.model.drawable.artMesh.PointInTriangleD",
            "com.live2d.cubism.doc.model.drawable.artPath.CArtPathForm",
            "com.live2d.cubism.doc.model.drawable.artPath.CArtPathSource",
            "com.live2d.cubism.doc.model.drawable.artPath.CArtPathPoint",
            "com.live2d.cubism.doc.model.drawable.artPath.CArtPathDefaultBrushSetting",
            "com.live2d.cubism.doc.model.drawable.artPath.CArtPathDrawingCurveType",
            "com.live2d.cubism.doc.model.drawable.artPath.CArtPathPointToArtMeshExtension",
            "com.live2d.cubism.doc.model.drawable.artPath.CArtPathPointToArtMeshExtension_BindingData",
            "com.live2d.cubism.doc.model.drawable.artPath.ArtPathPointRef",
            "com.live2d.cubism.doc.model.drawable.artPath.ArtPathPointRefEx",
            "com.live2d.cubism.doc.model.drawable.artPath.LineAlgorithm",
            "com.live2d.cubism.doc.model.drawable.artPath.LineAlignment",
            "com.live2d.cubism.doc.model.drawable.artPath.Line.CArtPathBrush",
            "com.live2d.cubism.doc.model.drawable.artPath.Line.CArtPathBrush_TextureInput",
            "com.live2d.cubism.doc.model.drawable.artPath.Line.CArtPathBrushSetting",
            "com.live2d.cubism.doc.model.drawable.artPath.Line.FixWidthData",
            "com.live2d.cubism.doc.model.drawable.artPath.Line.SpriteData",
            "com.live2d.cubism.doc.model.drawable.artPath.Line.TextureUvData",

            "com.live2d.cubism.doc.model.deformer.ACDeformer",
            "com.live2d.cubism.doc.model.deformer.ACDeformerSource",
            "com.live2d.cubism.doc.model.deformer.ACDeformerForm",
            "com.live2d.cubism.doc.model.deformer.CDeformerSourceSet",
            "com.live2d.cubism.doc.model.deformer.CTrackSourceSet",
            "com.live2d.cubism.doc.model.deformer.warp.CWarpDeformerForm",
            "com.live2d.cubism.doc.model.deformer.warp.CWarpDeformerSource",
            "com.live2d.cubism.doc.model.deformer.warp.WarpPointRef",
            "com.live2d.cubism.doc.model.deformer.rotation.CRotationDeformerForm",
            "com.live2d.cubism.doc.model.deformer.rotation.CRotationDeformerSource",
            "com.live2d.cubism.doc.model.deformer.rotation.RotationDeformerPointRef",
            "com.live2d.cubism.doc.model.deformer.rotation.RotationDeformerPointOnHandleRef",
            "com.live2d.cubism.doc.model.deformer.autoYure.AutoYureConfig",
            "com.live2d.cubism.doc.model.deformer.autoYure.YureDeformConfig",
            "com.live2d.cubism.doc.model.deformer.autoYure.YureRootDirection",

            "com.live2d.cubism.doc.model.parts.CPartForm",
            "com.live2d.cubism.doc.model.parts.CPartSource",
            "com.live2d.cubism.doc.model.parts.CPartSourceSet",

            "com.live2d.cubism.doc.model.affecter.ACAffecterSource",
            "com.live2d.cubism.doc.model.affecter.ACAffecterForm",
            "com.live2d.cubism.doc.model.affecter.CAffecterSourceSet",
            "com.live2d.cubism.doc.model.affecter.glue.CGlueForm",
            "com.live2d.cubism.doc.model.affecter.glue.CGlueSource",
            "com.live2d.cubism.doc.model.affecter.glue.deformPathSkinning.CCurveForRotationDeformerExtension",

            "com.live2d.cubism.doc.model.alias.CAliasForm",
            "com.live2d.cubism.doc.model.alias.CAliasSource",
            "com.live2d.cubism.doc.model.alias.CAliasSourceSet",

            "com.live2d.cubism.doc.model.interpolator.KeyformGridSource",
            "com.live2d.cubism.doc.model.interpolator.KeyformBindingSource",
            "com.live2d.cubism.doc.model.interpolator.KeyformGridAccessKey",
            "com.live2d.cubism.doc.model.interpolator.KeyformOnGrid",
            "com.live2d.cubism.doc.model.interpolator.KeyOnParameter",
            "com.live2d.cubism.doc.model.interpolator.InterpolationType",
            "com.live2d.cubism.doc.model.interpolator.ParameterKeySearchType",
            "com.live2d.cubism.doc.model.interpolator.extendedInterpolation.ExtendedInterpolationType",
            "com.live2d.cubism.doc.model.interpolator.extendedInterpolation.CExtendedInterpolationExtension",

            "com.live2d.cubism.doc.model.extension.ACExtension",
            "com.live2d.cubism.doc.model.extension.autoYure.CAutoYureConfigExtension",
            "com.live2d.cubism.doc.model.extension.controller.CControllerCurve",
            "com.live2d.cubism.doc.model.extension.controller.CControllerExtension",
            "com.live2d.cubism.doc.model.extension.controller.CControllerPoint",
            "com.live2d.cubism.doc.model.extension.deformerOriginalShape.ACDeformerOriginalShape",
            "com.live2d.cubism.doc.model.extension.deformerOriginalShape.ACDeformerOriginalShape$CreationMethod",
            "com.live2d.cubism.doc.model.extension.deformerOriginalShape.CDeformerOriginalShapeExtension",
            "com.live2d.cubism.doc.model.extension.deformerOriginalShape.RotationDeformerOriginalShape",
            "com.live2d.cubism.doc.model.extension.deformerOriginalShape.WarpDeformerOriginalShape",
            "com.live2d.cubism.doc.model.extension.editableMesh.CEditableMeshExtension",
            "com.live2d.graphics3d.editableMesh.GEditableMesh2",
            "com.live2d.cubism.doc.model.extension.meshGenerator.CMeshGeneratorExtension",
            "com.live2d.cubism.doc.model.extension.meshGenerator.MeshGenerateCache",
            "com.live2d.cubism.doc.model.extension.meshGenerator.MeshGenerateSetting",
            "com.live2d.cubism.doc.model.extension.rotate3d.CRotate3DExtension",
            "com.live2d.cubism.doc.model.extension.rotate3d.KeyformFilterKind",
            "com.live2d.cubism.doc.model.extension.rotate3d.RotationMethod",
            "com.live2d.cubism.doc.model.extension.structureObserver.CTopologyObserverExtension",
            "com.live2d.cubism.doc.model.extension.subdivision.CSubdivisionExtension",
            "com.live2d.cubism.doc.model.extension.textureInput.ACTextureInput",
            "com.live2d.cubism.doc.model.extension.textureInput.CTextureInput_ModelImage",
            "com.live2d.cubism.doc.model.extension.textureInput.CTextureInput_TextureAtlasRegion",
            "com.live2d.cubism.doc.model.extension.textureInput.CTextureInputExtension",
            "com.live2d.cubism.doc.model.extension.textureInput.inputFilter.CLayerInputData",
            "com.live2d.cubism.doc.model.extension.textureInput.inputFilter.CLayerSelectorMap",
            "com.live2d.cubism.doc.model.extension.textureInput.inputFilter.ModelImageFilterEnv",
            "com.live2d.cubism.doc.model.extension.textureInput.inputFilter.ModelImageFilterSet",
            "com.live2d.graphics.filter.FilterEnv",
            "com.live2d.graphics.filter.FilterEnv$EnvValueSet",
            "com.live2d.graphics.filter.FilterSet",
            "com.live2d.graphics.filter.FilterSet$EnvConnection",
            "com.live2d.graphics.filter.FilterValue",
            "com.live2d.graphics.filter.AFilterDef",
            "com.live2d.graphics.filter.AValueConnector",
            "com.live2d.graphics.filter.filterInstance.FilterInstance",
            "com.live2d.graphics.filter.concreteConnector.ConstValueConnector",
            "com.live2d.graphics.filter.concreteConnector.EnvValueConnector",
            "com.live2d.graphics.filter.concreteConnector.FilterOutputValueConnector",
            "com.live2d.graphics.filter.concreteFilter.EmptyFilter",
            "com.live2d.graphics.filter.id.FilterInstanceId",
            "com.live2d.graphics.filter.id.FilterValueId",
            "com.live2d.cubism.doc.model.extension.warpBezier.CWarpDeformerBezierExtension",

            "com.live2d.cubism.doc.model.morphTarget.KeyFormMorphTarget",
            "com.live2d.cubism.doc.model.morphTarget.KeyFormMorphTargetSet",
            "com.live2d.cubism.doc.model.morphTarget.MorphTargetBlendWeightConstraint",
            "com.live2d.cubism.doc.model.morphTarget.MorphTargetBlendWeightConstraintSet",
            "com.live2d.cubism.doc.model.morphTarget.extendedInterpolation.ExtendedInterpolationSetting",
            "com.live2d.cubism.doc.model.morphTarget.extendedInterpolation.ExtendedKeyFormMorphTarget",
            "com.live2d.cubism.doc.model.morphTarget.extendedInterpolation.ExtendedKeyFormMorphTargetSet",

            "com.live2d.cubism.doc.model.motionSync.CMotionSyncSettingSource",
            "com.live2d.cubism.doc.model.motionSync.CMotionSyncSettingSourceSet",
            "com.live2d.cubism.doc.model.motionSync.MotionSyncMappingSetting",
            "com.live2d.cubism.doc.model.motionSync.MotionSyncPostProcSetting",
            "com.live2d.cubism.doc.model.motionSync.SettingType",
            "com.live2d.cubism.doc.model.motionSync.SyncType",
            "com.live2d.cubism.doc.model.motionSync.UseCaseType",
            "com.live2d.cubism.doc.model.motionSync.data.AMappingDetail",
            "com.live2d.cubism.doc.model.motionSync.data.InfluencyMappingDetail",
            "com.live2d.cubism.doc.model.motionSync.data.MappingItem",
            "com.live2d.cubism.doc.model.motionSync.data.ShapeMappingDetail",
            "com.live2d.cubism.doc.model.motionSync.data.SyncAudioParam",
            "com.live2d.cubism.doc.model.motionSync.data.SyncCubismParam",

            "com.live2d.cubism.doc.model.exporter.CMocExportFormat",
            "com.live2d.cubism.doc.model.exporter.CMocExportSetting",
            "com.live2d.cubism.doc.model.exporter.CMocExportType",
            "com.live2d.cubism.doc.model.exporter.CModelExportSettingDialogData",
            "com.live2d.cubism.doc.model.exporter.CModelExportSettingDialogData$FormatVersion",
            "com.live2d.cubism.doc.model.exporter.CModelJsonFormat",

            "com.live2d.cubism.doc.model.options.compatibility.CompatibilityOption_Cubism21to30",
            "com.live2d.cubism.doc.model.options.edition.EditorEdition",
            "com.live2d.cubism.doc.model.options.ModelOptionKey",

            "com.live2d.cubism.doc.gameData.physics.CPhysicsSettingsSourceSet",
            "com.live2d.cubism.doc.gameData.physics.CPhysicsSettingsSource",
            "com.live2d.cubism.doc.gameData.physics.CPhysicsInput",
            "com.live2d.cubism.doc.gameData.physics.CPhysicsOutput",
            "com.live2d.cubism.doc.gameData.physics.CPhysicsVertex",
            "com.live2d.cubism.doc.gameData.physics.CPhysicsController$CPhysicsSourceType",

            "com.live2d.cubism.doc.gameData.motions.CGameMotionSet",

            "com.live2d.cubism.doc.modeling.ui.viewer.ModelViewerSetting",
            "com.live2d.cubism.doc.modeling.ui.viewer.TrackCursorSetting",
            "com.live2d.cubism.doc.modeling.ui.viewer.TrackCursorSettingItemType",

            "com.live2d.cubism.doc.modeling.ui.guide.CGuidesSetting",

            "com.live2d.cubism.doc.model.randomPose.CRandomPoseSetting",
            "com.live2d.cubism.doc.model.randomPose.CRandomPoseSettingManager",

            "com.live2d.cubism.doc.model.texture.CTextureImage",
            "com.live2d.cubism.doc.model.texture.CTextureManager",
            "com.live2d.cubism.doc.model.texture.LayeredImageWrapper",
            "com.live2d.cubism.doc.model.texture.ModelImageList",
            "com.live2d.cubism.doc.model.texture.RawImageList",
            "com.live2d.cubism.doc.model.texture.TextureAtlasList",
            "com.live2d.cubism.doc.model.texture.TextureImageGroup",
            "com.live2d.cubism.doc.model.texture.modelImage.CModelImage",
            "com.live2d.cubism.doc.model.texture.modelImage.CModelImageGroup",
            "com.live2d.cubism.doc.model.texture.textureAtlas.CTextureAtlas",
            "com.live2d.cubism.doc.model.texture.textureAtlas.CTextureAtlas$ModelImageEntry",
            "com.live2d.graphics3d.component.GTransform2",

            "com.live2d.cubism.doc.resources.CLayeredImage",
            "com.live2d.cubism.doc.resources.CLayerGroup",
            "com.live2d.cubism.doc.resources.ACLayerGroup",
            "com.live2d.cubism.doc.resources.ACLayerEntry",
            "com.live2d.cubism.doc.resources.CLayer",
            "com.live2d.cubism.doc.resources.ACImageLayer",
            "com.live2d.cubism.doc.resources.CLayerIdentifier",
            "com.live2d.cubism.doc.resources.LayerSet",

            "com.live2d.graphics.psd.blend.ACBlend",
            "com.live2d.graphics.psd.blend.CBlend_Normal",
            "com.live2d.graphics.psd.blend.CBlend_LinearDodge",
            "com.live2d.graphics.psd.blend.CBlend_Multiply",
            "com.live2d.graphics.psd.blend.CBlend_Screen",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect()
    }
}
