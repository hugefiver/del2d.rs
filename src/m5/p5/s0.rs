use super::*;

pub(super) fn canvas(heap: &impl Allocation, width: i32, height: i32) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "CImageCanvas",
            heap.array([
                fld(heap, "pixelWidth", Value::Int(width))?,
                fld(heap, "pixelHeight", Value::Int(height))?,
                fld(heap, "background", color(heap, 255, 255, 255, 255)?)?,
            ])?,
        )
    })
}

pub(super) fn color(heap: &impl Allocation, r: i32, g: i32, b: i32, a: i32) -> BuildResult<Value> {
    heap.scope(0, || {
        obj_a(
            heap,
            "CColor",
            &[
                ("r", &heap.format(format_args!("{}", r))?),
                ("g", &heap.format(format_args!("{}", g))?),
                ("b", &heap.format(format_args!("{}", b))?),
                ("a", &heap.format(format_args!("{}", a))?),
            ],
            Vec::new(),
        )
    })
}

pub(super) fn rect(
    heap: &impl Allocation,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
) -> BuildResult<Value> {
    heap.scope(0, || {
        obj_a(
            heap,
            "GRectF",
            &[
                ("x", &fmt_f32(heap, x)?),
                ("y", &fmt_f32(heap, y)?),
                ("width", &fmt_f32(heap, width)?),
                ("height", &fmt_f32(heap, height)?),
            ],
            Vec::new(),
        )
    })
}

pub(super) fn guid(
    heap: &impl Allocation,
    class: &str,
    uuid: &str,
    note: &str,
) -> BuildResult<Value> {
    heap.scope(0, || {
        obj_a(heap, class, &[("uuid", uuid), ("note", note)], Vec::new())
    })
}

pub(super) fn f277(heap: &impl Allocation, class: &str, id: &str) -> BuildResult<Value> {
    heap.scope(0, || obj_a(heap, class, &[("idstr", id)], Vec::new()))
}

pub(super) fn f201(heap: &impl Allocation, class: &str, variant: &str) -> BuildResult<Value> {
    heap.scope(0, || {
        Ok(Value::Enum {
            class_name: heap.string(class)?,
            variant: heap.string(variant)?,
        })
    })
}

pub(super) fn fld(heap: &impl Allocation, name: &str, value: Value) -> BuildResult<T044> {
    heap.scope(value.payload(), move || {
        Ok(T044 {
            name: heap.string(name)?,
            value,
        })
    })
}

pub(super) fn obj(heap: &impl Allocation, class: &str, fields: Vec<T044>) -> BuildResult<Value> {
    heap.scope(fields.payload(), move || {
        Ok(Value::Object(T119 {
            class_name: heap.string(class)?,
            attributes: Vec::new(),
            fields,
        }))
    })
}

pub(super) fn obj_a(
    heap: &impl Allocation,
    class: &str,
    attrs: &[(&str, &str)],
    fields: Vec<T044>,
) -> BuildResult<Value> {
    heap.scope(fields.payload(), move || {
        Ok(Value::Object(T119 {
            class_name: heap.string(class)?,
            attributes: heap.collect(
                attrs
                    .iter()
                    .map(|(k, v)| heap.scope(0, || Ok((heap.string(k)?, heap.string(v)?)))),
            )?,
            fields,
        }))
    })
}

pub(super) fn shared(heap: &impl Allocation, id: &str, value: Value) -> BuildResult<T216> {
    heap.scope(value.payload(), move || {
        Ok(T216 {
            id: heap.string(id)?,
            value,
        })
    })
}

pub(super) fn sref(heap: &impl Allocation, class: &str, id: &str) -> BuildResult<Value> {
    heap.scope(0, || {
        Ok(Value::SharedRef(heap.boxed(T216 {
            id: heap.string(id)?,
            value: obj(heap, class, Vec::new())?,
        })?))
    })
}

pub(super) fn f383(heap: &impl Allocation, path: &Path) -> BuildResult<String> {
    let mut bytes = heap
        .format(format_args!("{}", path.display()))?
        .into_bytes();
    for byte in &mut bytes {
        if *byte == b'\\' {
            *byte = b'/';
        }
    }
    Ok(String::from_utf8(bytes).expect("ASCII separator replacement preserves UTF-8"))
}

pub fn f103(heap: &impl Allocation, cmo3_path: &Path, output_path: &Path) -> BuildResult<String> {
    heap.scope(0, || {
        if !cmo3_path.is_absolute() {
            return f383(heap, cmo3_path);
        }
        let output_dir = output_path.parent().unwrap_or_else(|| Path::new("."));
        if !output_dir.is_absolute() {
            return f383(heap, cmo3_path);
        }
        let model_path = cmo3_path
            .canonicalize()
            .map(std::borrow::Cow::Owned)
            .unwrap_or(std::borrow::Cow::Borrowed(cmo3_path));
        let base_dir = output_dir
            .canonicalize()
            .map(std::borrow::Cow::Owned)
            .unwrap_or(std::borrow::Cow::Borrowed(output_dir));
        match f500(heap, &model_path, &base_dir)? {
            Some(path) => Ok(path),
            None => f383(heap, &model_path),
        }
    })
}
pub(super) fn f500(
    heap: &impl Allocation,
    path: &Path,
    base: &Path,
) -> BuildResult<Option<String>> {
    heap.scope(0, || {
        let (path_root, path_parts) = f422(heap, path)?;
        let (base_root, base_parts) = f422(heap, base)?;
        if !f554(&path_root, &base_root) {
            return Ok(None);
        }
        let mut common = 0;
        while common < path_parts.len()
            && common < base_parts.len()
            && f553(&path_parts[common], &base_parts[common])
        {
            common += 1;
        }
        let mut out = heap.capacity(base_parts.len() - common + path_parts.len() - common)?;
        for _ in common..base_parts.len() {
            heap.push(&mut out, "..")?;
        }
        for part in &path_parts[common..] {
            heap.push(&mut out, part.as_str())?;
        }
        if out.is_empty() {
            return path
                .file_name()
                .map(|name| {
                    heap.scope(0, || {
                        heap.format(format_args!("{}", Path::new(name).display()))
                    })
                })
                .transpose();
        }
        Ok(Some(heap.format(format_args!("{}", T066(&out)))?))
    })
}
pub(super) struct T066<'a>(&'a [&'a str]);
impl std::fmt::Display for T066<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (index, part) in self.0.iter().enumerate() {
            if index != 0 {
                f.write_str("/")?;
            }
            f.write_str(part)?;
        }
        Ok(())
    }
}
pub(super) fn f422(heap: &impl Allocation, path: &Path) -> BuildResult<(Vec<String>, Vec<String>)> {
    heap.scope(0, || {
        let mut root = Vec::new();
        let mut parts = Vec::new();
        for component in path.components() {
            match component {
                Component::Prefix(prefix) => heap.push(
                    &mut root,
                    heap.format(format_args!("{}", Path::new(prefix.as_os_str()).display()))?,
                )?,
                Component::RootDir => heap.push(&mut root, heap.string("/")?)?,
                Component::CurDir => {}
                Component::ParentDir => heap.push(&mut parts, heap.string("..")?)?,
                Component::Normal(value) => heap.push(
                    &mut parts,
                    heap.format(format_args!("{}", Path::new(value).display()))?,
                )?,
            }
        }
        Ok((root, parts))
    })
}
pub(super) fn f554(left: &[String], right: &[String]) -> bool {
    if cfg!(windows) {
        left.len() == right.len()
            && left
                .iter()
                .zip(right)
                .all(|(a, b)| a.eq_ignore_ascii_case(b))
    } else {
        left == right
    }
}
pub(super) fn f553(left: &str, right: &str) -> bool {
    if cfg!(windows) {
        left.eq_ignore_ascii_case(right)
    } else {
        left == right
    }
}
pub(super) fn fmt_f32(heap: &impl Allocation, v: f32) -> BuildResult<String> {
    heap.scope(0, || {
        Ok(if v.fract() == 0.0 && v.is_finite() {
            heap.format(format_args!("{v:.1}"))?
        } else {
            heap.format(format_args!("{}", v))?
        })
    })
}

pub(super) struct T061 {
    pub(super) resource_guid: String,
    pub(super) scene_blending_guid: String,
}

impl T061 {
    pub(super) fn new(heap: &impl Allocation) -> BuildResult<Self> {
        heap.scope(0, || {
            Ok(Self {
                resource_guid: make_uuid(heap, 0xca03, 3)?,
                scene_blending_guid: make_uuid(heap, 0xca03, 6)?,
            })
        })
    }
}

pub(super) struct T211 {
    pub(super) guid_base: usize,
    pub(super) scene_shared_id: String,
    pub(super) root_track_shared_id: String,
    pub(super) model_track_shared_id: String,
    pub(super) parameter_effect_shared_id: String,
    pub(super) visual_effect_shared_id: String,
    pub(super) parts_visible_effect_shared_id: String,
    pub(super) eye_blink_effect_shared_id: String,
    pub(super) lip_sync_effect_shared_id: String,
    pub(super) attr_xy_shared_id: String,
    pub(super) attr_scale_x_shared_id: String,
    pub(super) attr_scale_y_shared_id: String,
    pub(super) attr_rotate_shared_id: String,
    pub(super) attr_shear_shared_id: String,
    pub(super) attr_anchor_shared_id: String,
    pub(super) attr_opacity_shared_id: String,
    pub(super) attr_frame_step_shared_id: String,
    pub(super) attr_art_path_width_shared_id: String,
    pub(super) attr_eye_open_shared_id: String,
    pub(super) attr_eye_effect_level_shared_id: String,
    pub(super) attr_sound_level_shared_id: String,
    pub(super) attr_lip_sync_scale_shared_id: String,
    pub(super) attr_lip_sync_base_shared_id: String,
    pub(super) attr_lip_sync_level_shared_id: String,
    pub(super) scene_guid: String,
    pub(super) root_track_guid: String,
    pub(super) model_track_guid: String,
}

impl T211 {
    pub(super) fn new(heap: &impl Allocation, index: usize) -> BuildResult<Self> {
        heap.scope(0, || {
            Ok({
                let suffix = if index == 0 {
                    String::new()
                } else {
                    heap.format(format_args!("_{index}"))?
                };
                let guid_base = index.saturating_mul(1000);
                Self {
                    guid_base,
                    scene_shared_id: heap.format(format_args!("{ID_SCENE}{suffix}"))?,
                    root_track_shared_id: heap.format(format_args!("{ID_ROOT_TRACK}{suffix}"))?,
                    model_track_shared_id: heap.format(format_args!("{ID_MODEL_TRACK}{suffix}"))?,
                    parameter_effect_shared_id: heap
                        .format(format_args!("{ID_PARAMETER_EFFECT}{suffix}"))?,
                    visual_effect_shared_id: heap
                        .format(format_args!("{ID_VISUAL_EFFECT}{suffix}"))?,
                    parts_visible_effect_shared_id: heap
                        .format(format_args!("{ID_PARTS_VISIBLE_EFFECT}{suffix}"))?,
                    eye_blink_effect_shared_id: heap
                        .format(format_args!("{ID_EYE_BLINK_EFFECT}{suffix}"))?,
                    lip_sync_effect_shared_id: heap
                        .format(format_args!("{ID_LIP_SYNC_EFFECT}{suffix}"))?,
                    attr_xy_shared_id: heap.format(format_args!("{ID_ATTR_XY}{suffix}"))?,
                    attr_scale_x_shared_id: heap
                        .format(format_args!("{ID_ATTR_SCALE_X}{suffix}"))?,
                    attr_scale_y_shared_id: heap
                        .format(format_args!("{ID_ATTR_SCALE_Y}{suffix}"))?,
                    attr_rotate_shared_id: heap.format(format_args!("{ID_ATTR_ROTATE}{suffix}"))?,
                    attr_shear_shared_id: heap.format(format_args!("{ID_ATTR_SHEAR}{suffix}"))?,
                    attr_anchor_shared_id: heap.format(format_args!("{ID_ATTR_ANCHOR}{suffix}"))?,
                    attr_opacity_shared_id: heap
                        .format(format_args!("{ID_ATTR_OPACITY}{suffix}"))?,
                    attr_frame_step_shared_id: heap
                        .format(format_args!("{ID_ATTR_FRAME_STEP}{suffix}"))?,
                    attr_art_path_width_shared_id: heap
                        .format(format_args!("{ID_ATTR_ART_PATH_WIDTH}{suffix}"))?,
                    attr_eye_open_shared_id: heap
                        .format(format_args!("{ID_ATTR_EYE_OPEN}{suffix}"))?,
                    attr_eye_effect_level_shared_id: heap
                        .format(format_args!("{ID_ATTR_EYE_EFFECT_LEVEL}{suffix}"))?,
                    attr_sound_level_shared_id: heap
                        .format(format_args!("{ID_ATTR_SOUND_LEVEL}{suffix}"))?,
                    attr_lip_sync_scale_shared_id: heap
                        .format(format_args!("{ID_ATTR_LIP_SYNC_SCALE}{suffix}"))?,
                    attr_lip_sync_base_shared_id: heap
                        .format(format_args!("{ID_ATTR_LIP_SYNC_BASE}{suffix}"))?,
                    attr_lip_sync_level_shared_id: heap
                        .format(format_args!("{ID_ATTR_LIP_SYNC_LEVEL}{suffix}"))?,
                    scene_guid: make_uuid(heap, 0xca03, guid_base + 1)?,
                    root_track_guid: heap.string(K096)?,
                    model_track_guid: make_uuid(heap, 0xca03, guid_base + 3)?,
                }
            })
        })
    }

    pub(super) fn f410(&self, heap: &impl Allocation, parameter_id: &str) -> BuildResult<String> {
        heap.scope(0, || {
            Ok(if self.scene_shared_id == ID_SCENE {
                heap.format(format_args!("live2dParam_{parameter_id}"))?
            } else {
                heap.format(format_args!(
                    "{}:live2dParam_{parameter_id}",
                    self.scene_shared_id
                ))?
            })
        })
    }

    pub(super) fn f417(&self, heap: &impl Allocation, part_id: &str) -> BuildResult<String> {
        heap.scope(0, || {
            Ok({
                let attr_id = f415(heap, part_id)?;
                if self.scene_shared_id == ID_SCENE {
                    attr_id
                } else {
                    heap.format(format_args!("{}:{attr_id}", self.scene_shared_id))?
                }
            })
        })
    }

    pub(super) fn form_track_ids(
        &self,
        heap: &impl Allocation,
        track_index: usize,
        frame_count: usize,
    ) -> BuildResult<T048> {
        heap.scope(0, || {
            Ok({
                let prefix = heap.format(format_args!(
                    "{}:global_form_{track_index}",
                    self.scene_shared_id
                ))?;
                T048 {
                    attr_shared_id: heap.format(format_args!("{prefix}:attr"))?,
                    drawable_guid_shared_id: heap.format(format_args!("{prefix}:drawable_guid"))?,
                    form_guid_shared_id: heap.format(format_args!("{prefix}:form_guid"))?,
                    coord_type_shared_id: heap.format(format_args!("{prefix}:coord_type"))?,
                    attr_id_shared_id: heap.format(format_args!("{prefix}:attr_id"))?,
                    key_forms_shared_id: heap.format(format_args!("{prefix}:key_forms"))?,
                    frame_shared_ids: heap.collect((0..frame_count).map(|frame_index| {
                        heap.scope(0, || {
                            heap.format(format_args!("{prefix}:frame_{frame_index}"))
                        })
                    }))?,
                    form_guid: make_uuid(
                        heap,
                        0xfa03,
                        ((self.guid_base / 1000) << 32).saturating_add(track_index + 1),
                    )?,
                    attr_id: heap.format(format_args!("live2DFormEditGlobal_{track_index:04}"))?,
                }
            })
        })
    }
}

pub(super) struct T048 {
    pub(super) attr_shared_id: String,
    pub(super) drawable_guid_shared_id: String,
    pub(super) form_guid_shared_id: String,
    pub(super) coord_type_shared_id: String,
    pub(super) attr_id_shared_id: String,
    pub(super) key_forms_shared_id: String,
    pub(super) frame_shared_ids: Vec<String>,
    pub(super) form_guid: String,
    pub(super) attr_id: String,
}

pub(super) const K045: &str = "#animation";
pub(super) const ID_SCENE: &str = "#scene";
pub const ID_ROOT_TRACK: &str = "#root_track";
pub(super) const ID_MODEL_TRACK: &str = "#model_track";
pub(super) const ID_PARAMETER_EFFECT: &str = "#parameter_effect";
pub(super) const ID_VISUAL_EFFECT: &str = "#visual_effect";
pub(super) const ID_PARTS_VISIBLE_EFFECT: &str = "#parts_visible_effect";
pub(super) const ID_EYE_BLINK_EFFECT: &str = "#eye_blink_effect";
pub(super) const ID_LIP_SYNC_EFFECT: &str = "#lip_sync_effect";
pub(super) const ID_ATTR_XY: &str = "#visual_attr_xy";
pub(super) const ID_ATTR_SCALE_X: &str = "#visual_attr_scale_x";
pub(super) const ID_ATTR_SCALE_Y: &str = "#visual_attr_scale_y";
pub(super) const ID_ATTR_ROTATE: &str = "#visual_attr_rotate";
pub(super) const ID_ATTR_SHEAR: &str = "#visual_attr_shear";
pub(super) const ID_ATTR_ANCHOR: &str = "#visual_attr_anchor";
pub(super) const ID_ATTR_OPACITY: &str = "#visual_attr_opacity";
pub(super) const ID_ATTR_FRAME_STEP: &str = "#visual_attr_frame_step";
pub(super) const ID_ATTR_ART_PATH_WIDTH: &str = "#visual_attr_art_path_width";
pub(super) const ID_ATTR_EYE_OPEN: &str = "#eye_blink_attr_eye_open";
pub(super) const ID_ATTR_EYE_EFFECT_LEVEL: &str = "#eye_blink_attr_effect_level";
pub(super) const ID_ATTR_SOUND_LEVEL: &str = "#lip_sync_attr_sound_level";
pub(super) const ID_ATTR_LIP_SYNC_SCALE: &str = "#lip_sync_attr_scale";
pub(super) const ID_ATTR_LIP_SYNC_BASE: &str = "#lip_sync_attr_base";
pub(super) const ID_ATTR_LIP_SYNC_LEVEL: &str = "#lip_sync_attr_level";
pub(super) const K047: &str = "#resource_manager";
pub(super) const K046: &str = "#resource_data";
pub const K096: &str = "a769b6c2-a77d-4315-8545-66aa48c21cab";
pub const K095: &str = "2d05fd78-9ac1-4eb0-bb6a-5cf21147e7b7";
pub(super) const K072: &str = "e9fe6eff-953b-4ce2-be7c-4a7c3913686b";

pub(super) fn make_uuid(
    heap: &impl Allocation,
    category: u32,
    index: usize,
) -> BuildResult<String> {
    heap.scope(0, || {
        heap.format(format_args!(
            "{:08x}-{:04x}-4001-8000-{:012x}",
            category,
            ((index >> 32) & 0xffff) as u16,
            index & 0xffff_ffff_ffff
        ))
    })
}

pub(super) fn import_list(
    heap: &impl Allocation,
    has_form_animation: bool,
    has_lip_sync: bool,
) -> BuildResult<Vec<String>> {
    heap.scope(0, || {
Ok({
    let mut imports = heap.collect([
        "com.live2d.cubism.CETargetVersion$Animation",
        "com.live2d.cubism.doc.animation.CAnimation",
        "com.live2d.cubism.doc.animation.CSceneSource",
        "com.live2d.cubism.doc.animation.formAnimation.FormAnimationSet",
        "com.live2d.cubism.doc.animation.movie.effect.attr.value.CFrameIndexType",
        "com.live2d.cubism.doc.animation.movie.core.CMvMovieInfo",
        "com.live2d.cubism.doc.animation.movie.effect.CMvEffect_EyeBlink",
        "com.live2d.cubism.doc.animation.movie.effect.CMvEffect_Live2DParameter",
        "com.live2d.cubism.doc.animation.movie.effect.CMvEffect_Live2DPartsVisible",
        "com.live2d.cubism.doc.animation.movie.effect.CMvEffect_VisualDefault",
        "com.live2d.cubism.doc.animation.movie.effect.CMvParameter_Group",
        "com.live2d.cubism.doc.animation.movie.effect.ICMvEffect",
        "com.live2d.cubism.doc.animation.movie.effect.attr.CMvAttrF",
        "com.live2d.cubism.doc.animation.movie.effect.attr.CMvAttrI",
        "com.live2d.cubism.doc.animation.movie.effect.attr.CMvAttrPt",
        "com.live2d.cubism.doc.animation.movie.effect.attr.ICMvAttr",
        "com.live2d.cubism.doc.animation.movie.effect.attr.ICMvAttr$AdaptType",
        "com.live2d.cubism.doc.animation.movie.effect.attr.value.ACValueSequence",
        "com.live2d.cubism.doc.animation.movie.effect.attr.value.CBezierCtrlPt",
        "com.live2d.cubism.doc.animation.movie.effect.attr.value.CBezierPt",
        "com.live2d.cubism.doc.animation.movie.effect.attr.value.CCurveType",
        "com.live2d.cubism.doc.animation.movie.effect.attr.value.CIntSequence",
        "com.live2d.cubism.doc.animation.movie.effect.attr.value.CMutableSequence",
        "com.live2d.cubism.doc.animation.movie.effect.attr.value.CSeqPt",
        "com.live2d.cubism.doc.animation.movie.effect.attr.xy.CPtTNS",
        "com.live2d.cubism.doc.animation.movie.effect.attr.xy.CXY_TNSSequence",
        "com.live2d.cubism.doc.animation.movie.res.ACResourceEntry",
        "com.live2d.cubism.doc.animation.movie.res.CResourceData",
        "com.live2d.cubism.doc.animation.movie.res.CResourceGroup",
        "com.live2d.cubism.doc.animation.movie.res.CResourceManager",
        "com.live2d.cubism.doc.animation.movie.track.CMvEffectManager",
        "com.live2d.cubism.doc.animation.movie.track.CMvTrack_Group_Source",
        "com.live2d.cubism.doc.animation.movie.track.CMvTrack_Live2DModel_Source",
        "com.live2d.cubism.doc.animation.movie.track.ICMvTrack_Linked",
        "com.live2d.cubism.doc.animation.movie.track.ICMvTrack_Source",
        "com.live2d.cubism.doc.animation.movie.track.resource.ACResource_File",
        "com.live2d.cubism.doc.animation.movie.track.resource.CResource_Linked_Model",
        "com.live2d.cubism.doc.model.options.edition.EditorEdition",
        "com.live2d.cubism.doc.modeling.ui.viewer.sceneBlending.viewerData_SceneBlending.CSceneBlendingSettingsSource",
        "com.live2d.cubism.doc.model.deformer.CTrackSourceSet",
        "com.live2d.cubism.doc.model.id.CAttrId",
        "com.live2d.cubism.doc.model.id.CEffectId",
        "com.live2d.cubism.doc.model.id.CMvParameterGroupId",
        "com.live2d.cubism.view.palette.scene.parameterBookmark.ParameterBookmarkLabelCarrierTrackSet",
        "com.live2d.cubism.view.palette.scene.parameterBookmark.ParameterBookmarkLabelSet",
        "com.live2d.graphics.CImageCanvas",
        "com.live2d.graphics3d.type.GRectF",
        "com.live2d.graphics3d.type.GVector2",
        "com.live2d.type.CColor",
        "com.live2d.type.CPartGuid",
        "com.live2d.type.CParameterGuid",
        "com.live2d.type.CParameterGroupGuid",
        "com.live2d.type.CResourceGroupGuid",
        "com.live2d.type.CResourceGuid",
        "com.live2d.type.CSceneBlendingSettingsGuid",
        "com.live2d.type.CSceneGuid",
        "com.live2d.type.CTrackGuid",
    ]
    .iter()
    .map(|s| heap.scope(0, || heap.string(s)))
    )?;
    if has_lip_sync {
        f283(heap,
            &mut imports,
            "com.live2d.cubism.doc.animation.movie.effect.attr.value.CFrameIndexType",
            &["com.live2d.cubism.doc.animation.movie.effect.attr.value.CFixedSequence"],
        )?;
        f283(heap,
            &mut imports,
            "com.live2d.cubism.doc.animation.movie.effect.CMvEffect_EyeBlink",
            &["com.live2d.cubism.doc.animation.movie.effect.CMvEffect_LipSync"],
        )?;
    }
    if has_form_animation {
        f283(heap,
            &mut imports,
            "com.live2d.cubism.doc.animation.formAnimation.FormAnimationSet",
            &[
                "com.live2d.cubism.doc.animation.formAnimation.FormAnimationSet$FramePosAndForm",
                "com.live2d.cubism.doc.animation.formAnimation.FormAnimationSet$KeyFormsForArtMesh",
                "com.live2d.cubism.doc.animation.formAnimation.FormAnimationSet$KeyFormsForObject",
            ],
        )?;
        f284(heap,
            &mut imports,
            "com.live2d.cubism.doc.animation.movie.effect.CMvEffect_EyeBlink",
            &["com.live2d.cubism.doc.animation.movie.effect.CMvEffect_FormEdit"],
        )?;
        f284(heap,
            &mut imports,
            "com.live2d.cubism.doc.model.deformer.CTrackSourceSet",
            &["com.live2d.cubism.doc.model.ACForm"],
        )?;
        f283(heap,
            &mut imports,
            "com.live2d.cubism.doc.model.deformer.CTrackSourceSet",
            &[
                "com.live2d.cubism.doc.model.drawable.ACDrawableForm",
                "com.live2d.cubism.doc.model.drawable.artMesh.CArtMeshForm",
            ],
        )?;
        f284(heap,
            &mut imports,
            "com.live2d.graphics.CImageCanvas",
            &["com.live2d.doc.CoordType"],
        )?;
        f283(heap,
            &mut imports,
            "com.live2d.type.CColor",
            &[
                "com.live2d.type.CDrawableGuid",
                "com.live2d.type.CFloatColor",
                "com.live2d.type.CFormGuid",
            ],
        )?;
    }
    imports
})
})
}

pub(super) fn f283(
    heap: &impl Allocation,
    imports: &mut Vec<String>,
    anchor: &str,
    additions: &[&str],
) -> BuildResult<()> {
    let index = imports
        .iter()
        .position(|import| import == anchor)
        .expect("CAN3 import anchor must exist")
        + 1;
    heap.reserve_vec(imports, additions.len())?;
    for (offset, import) in additions.iter().enumerate() {
        imports.insert(index + offset, heap.string(import)?);
    }
    Ok(())
}

pub(super) fn f284(
    heap: &impl Allocation,
    imports: &mut Vec<String>,
    anchor: &str,
    additions: &[&str],
) -> BuildResult<()> {
    let index = imports
        .iter()
        .position(|import| import == anchor)
        .expect("CAN3 import anchor must exist");
    heap.reserve_vec(imports, additions.len())?;
    for (offset, import) in additions.iter().enumerate() {
        imports.insert(index + offset, heap.string(import)?);
    }
    Ok(())
}

pub(super) fn f611(version: T003) -> &'static str {
    match version {
        T003::ForSdk => "FOR_SDK",
        T003::ForMovie => "FOR_MOVIE",
    }
}
pub(super) fn f157(kind: T031) -> &'static str {
    match kind {
        T031::Smooth => "SMOOTH",
        T031::Linear => "LINEAR",
        T031::Bezier => "BEZIER",
        T031::Step => "STEP",
        T031::InverseStep => "INVERSE_STEP",
    }
}

pub(super) struct T215<'a>(pub(super) &'a str);
impl std::fmt::Display for T215<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for part in self.0.split_inclusive('-') {
            if let Some(prefix) = part.strip_suffix('-') {
                f.write_str(prefix)?;
                f.write_str("_")?;
            } else {
                f.write_str(part)?;
            }
        }
        Ok(())
    }
}

impl T135 for T061 {
    fn payload(&self) -> usize {
        self.resource_guid.payload() + self.scene_blending_guid.payload()
    }
}

impl T135 for T211 {
    fn payload(&self) -> usize {
        self.scene_shared_id.payload()
            + self.root_track_shared_id.payload()
            + self.model_track_shared_id.payload()
            + self.parameter_effect_shared_id.payload()
            + self.visual_effect_shared_id.payload()
            + self.parts_visible_effect_shared_id.payload()
            + self.eye_blink_effect_shared_id.payload()
            + self.lip_sync_effect_shared_id.payload()
            + self.attr_xy_shared_id.payload()
            + self.attr_scale_x_shared_id.payload()
            + self.attr_scale_y_shared_id.payload()
            + self.attr_rotate_shared_id.payload()
            + self.attr_shear_shared_id.payload()
            + self.attr_anchor_shared_id.payload()
            + self.attr_opacity_shared_id.payload()
            + self.attr_frame_step_shared_id.payload()
            + self.attr_art_path_width_shared_id.payload()
            + self.attr_eye_open_shared_id.payload()
            + self.attr_eye_effect_level_shared_id.payload()
            + self.attr_sound_level_shared_id.payload()
            + self.attr_lip_sync_scale_shared_id.payload()
            + self.attr_lip_sync_base_shared_id.payload()
            + self.attr_lip_sync_level_shared_id.payload()
            + self.scene_guid.payload()
            + self.root_track_guid.payload()
            + self.model_track_guid.payload()
    }
}

impl T135 for T048 {
    fn payload(&self) -> usize {
        self.attr_shared_id.payload()
            + self.drawable_guid_shared_id.payload()
            + self.form_guid_shared_id.payload()
            + self.coord_type_shared_id.payload()
            + self.attr_id_shared_id.payload()
            + self.key_forms_shared_id.payload()
            + self.frame_shared_ids.payload()
            + self.form_guid.payload()
            + self.attr_id.payload()
    }
}
