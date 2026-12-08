use super::*;

pub(super) fn f319(
    heap: &impl Allocation,
    options: &T016,
    ids: &T211,
    parameter_group_guid: Option<&str>,
) -> BuildResult<Value> {
    heap.scope(0, || {
        Ok({
            let attr_refs = heap.collect(options.parameter_curves.iter().map(|curve| {
                heap.scope(0, || {
                    let attr_id = ids.f410(heap, &curve.parameter_id)?;
                    sref(heap, "CMvAttrF", &attr_id)
                })
            }))?;
            let attr_map = heap.collect(options.parameter_curves.iter().map(|curve| {
                heap.scope(0, || {
                    Ok((
                        f277(heap, "CAttrId", &f408(heap, &curve.parameter_id)?)?,
                        sref(heap, "CMvAttrF", &ids.f410(heap, &curve.parameter_id)?)?,
                    ))
                })
            }))?;
            obj(
                heap,
                "CMvEffect_Live2DParameter",
                heap.array([
                    fld(
                        heap,
                        "super",
                        obj(
                            heap,
                            "ICMvEffect",
                            heap.array([
                                fld(
                                    heap,
                                    "id",
                                    f277(
                                        heap,
                                        "CEffectId",
                                        &heap.format(format_args!(
                                            "param_{}",
                                            T215(&ids.model_track_guid)
                                        ))?,
                                    )?,
                                )?,
                                fld(heap, "isActive", Value::Bool(true))?,
                                fld(heap, "canDelete", Value::Bool(true))?,
                                fld(
                                    heap,
                                    "attrList",
                                    Value::TypedArray {
                                        item_type: heap.string("ICMvAttr")?,
                                        items: attr_refs,
                                    },
                                )?,
                                fld(heap, "attrMap", Value::Map(attr_map))?,
                                fld(
                                    heap,
                                    "track",
                                    sref(
                                        heap,
                                        "CMvTrack_Live2DModel_Source",
                                        &ids.model_track_shared_id,
                                    )?,
                                )?,
                            ])?,
                        )?,
                    )?,
                    fld(
                        heap,
                        "parameterGroupList",
                        Value::List(heap.array([f355(heap, parameter_group_guid)?])?),
                    )?,
                ])?,
            )?
        })
    })
}

pub(super) fn f411(heap: &impl Allocation, options: &T016, ids: &T211) -> BuildResult<Vec<T216>> {
    heap.scope(0, || {
        heap.collect(
            options
                .parameter_curves
                .iter()
                .map(|curve| heap.scope(0, || f409(heap, curve, ids))),
        )
    })
}

pub(super) fn f418(heap: &impl Allocation, options: &T016, ids: &T211) -> BuildResult<Vec<T216>> {
    heap.scope(0, || {
        heap.collect(
            options
                .part_opacity_curves
                .iter()
                .map(|curve| heap.scope(0, || f416(heap, curve, ids))),
        )
    })
}

pub(super) fn f218(heap: &impl Allocation, options: &T016, ids: &T211) -> BuildResult<Vec<T216>> {
    heap.scope(0, || {
        Ok(options
            .model_eye_blink_curve
            .as_ref()
            .map(|curve| {
                heap.scope(0, || {
                    heap.array([
                        shared(
                            heap,
                            &ids.eye_blink_effect_shared_id,
                            eye_blink_effect(heap, ids, &curve.parameter_ids)?,
                        )?,
                        f217(
                            heap,
                            &ids.attr_eye_open_shared_id,
                            "eyeOpen",
                            "Eye Open",
                            f154(
                                heap,
                                &curve.points,
                                "CMvAttrF",
                                &ids.attr_eye_open_shared_id,
                            )?,
                            0.0,
                            1.0,
                            ids,
                        )?,
                        f217(
                            heap,
                            &ids.attr_eye_effect_level_shared_id,
                            "effectLevel",
                            "Effect Level",
                            f696(heap, 100.0, &ids.attr_eye_effect_level_shared_id)?,
                            0.0,
                            100.0,
                            ids,
                        )?,
                    ])
                })
            })
            .transpose()?
            .unwrap_or_default())
    })
}

pub(super) fn f318(heap: &impl Allocation, options: &T016, ids: &T211) -> BuildResult<Vec<T216>> {
    heap.scope(0, || {
        Ok(options
            .model_lip_sync_curve
            .as_ref()
            .map(|curve| {
                heap.scope(0, || {
                    heap.array([
                        shared(
                            heap,
                            &ids.lip_sync_effect_shared_id,
                            lip_sync_effect(heap, ids, &curve.parameter_ids)?,
                        )?,
                        f217(
                            heap,
                            &ids.attr_sound_level_shared_id,
                            "soundLevel",
                            "Sound Level",
                            f154(
                                heap,
                                &curve.points,
                                "CMvAttrF",
                                &ids.attr_sound_level_shared_id,
                            )?,
                            0.0,
                            1.0,
                            ids,
                        )?,
                        f217(
                            heap,
                            &ids.attr_lip_sync_scale_shared_id,
                            "lipSyncScale",
                            "Lip Sync Scale",
                            f235(heap, 2.0, &ids.attr_lip_sync_scale_shared_id)?,
                            -4.0,
                            4.0,
                            ids,
                        )?,
                        f217(
                            heap,
                            &ids.attr_lip_sync_base_shared_id,
                            "lipSyncBase",
                            "Lip Sync Base",
                            f235(heap, 0.0, &ids.attr_lip_sync_base_shared_id)?,
                            0.0,
                            1.0,
                            ids,
                        )?,
                        f217(
                            heap,
                            &ids.attr_lip_sync_level_shared_id,
                            "lipSyncLevel",
                            "Lip Sync Level",
                            f235(heap, 100.0, &ids.attr_lip_sync_level_shared_id)?,
                            0.0,
                            100.0,
                            ids,
                        )?,
                    ])
                })
            })
            .transpose()?
            .unwrap_or_default())
    })
}

pub(super) fn f355(heap: &impl Allocation, group_guid: Option<&str>) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "CMvParameter_Group",
            heap.array([
                fld(
                    heap,
                    "guid",
                    guid(
                        heap,
                        "CParameterGroupGuid",
                        group_guid.unwrap_or(K072),
                        "generated model root parameter group",
                    )?,
                )?,
                fld(heap, "isShyMode", Value::Bool(false))?,
                fld(heap, "isFreezeMode", Value::Bool(false))?,
                fld(
                    heap,
                    "id",
                    f277(heap, "CMvParameterGroupId", "ParamGroupRoot")?,
                )?,
                fld(heap, "attrFrameStep", Value::Null)?,
            ])?,
        )
    })
}

pub(super) fn f320(heap: &impl Allocation, options: &T016, ids: &T211) -> BuildResult<Value> {
    heap.scope(0, || {
        Ok({
            let attr_refs = heap.collect(options.part_opacity_curves.iter().map(|curve| {
                heap.scope(0, || {
                    sref(heap, "CMvAttrF", &ids.f417(heap, &curve.part_id)?)
                })
            }))?;
            let attr_map = heap.collect(options.part_opacity_curves.iter().map(|curve| {
                heap.scope(0, || {
                    Ok((
                        f277(heap, "CAttrId", &f415(heap, &curve.part_id)?)?,
                        sref(heap, "CMvAttrF", &ids.f417(heap, &curve.part_id)?)?,
                    ))
                })
            }))?;
            obj(
                heap,
                "CMvEffect_Live2DPartsVisible",
                heap.array([fld(
                    heap,
                    "super",
                    obj(
                        heap,
                        "ICMvEffect",
                        heap.array([
                            fld(heap, "id", f277(heap, "CEffectId", "Live2DPartsVisible")?)?,
                            fld(heap, "isActive", Value::Bool(true))?,
                            fld(heap, "canDelete", Value::Bool(false))?,
                            fld(
                                heap,
                                "attrList",
                                Value::TypedArray {
                                    item_type: heap.string("ICMvAttr")?,
                                    items: attr_refs,
                                },
                            )?,
                            fld(heap, "attrMap", Value::Map(attr_map))?,
                            fld(
                                heap,
                                "track",
                                sref(
                                    heap,
                                    "CMvTrack_Live2DModel_Source",
                                    &ids.model_track_shared_id,
                                )?,
                            )?,
                        ])?,
                    )?,
                )?])?,
            )?
        })
    })
}

pub(super) fn f695(heap: &impl Allocation, ids: &T211) -> BuildResult<Value> {
    heap.scope(0, || {
        Ok({
            let attrs = heap.array([
                sref(heap, "CMvAttrPt", &ids.attr_xy_shared_id)?,
                sref(heap, "CMvAttrF", &ids.attr_scale_x_shared_id)?,
                sref(heap, "CMvAttrF", &ids.attr_scale_y_shared_id)?,
                sref(heap, "CMvAttrF", &ids.attr_rotate_shared_id)?,
                sref(heap, "CMvAttrF", &ids.attr_shear_shared_id)?,
                sref(heap, "CMvAttrPt", &ids.attr_anchor_shared_id)?,
                sref(heap, "CMvAttrF", &ids.attr_opacity_shared_id)?,
                sref(heap, "CMvAttrF", &ids.attr_art_path_width_shared_id)?,
                sref(heap, "CMvAttrI", &ids.attr_frame_step_shared_id)?,
            ])?;
            let attr_map = heap.array([
                f034(heap, "xy", "CMvAttrPt", &ids.attr_xy_shared_id)?,
                f034(heap, "scalex", "CMvAttrF", &ids.attr_scale_x_shared_id)?,
                f034(heap, "scaley", "CMvAttrF", &ids.attr_scale_y_shared_id)?,
                f034(heap, "rotate", "CMvAttrF", &ids.attr_rotate_shared_id)?,
                f034(heap, "shear", "CMvAttrF", &ids.attr_shear_shared_id)?,
                f034(heap, "anchor", "CMvAttrPt", &ids.attr_anchor_shared_id)?,
                f034(heap, "opacity", "CMvAttrF", &ids.attr_opacity_shared_id)?,
                f034(
                    heap,
                    "artPathWidth",
                    "CMvAttrF",
                    &ids.attr_art_path_width_shared_id,
                )?,
                f034(
                    heap,
                    "frameStep",
                    "CMvAttrI",
                    &ids.attr_frame_step_shared_id,
                )?,
            ])?;

            obj(
                heap,
                "CMvEffect_VisualDefault",
                heap.array([
                    fld(
                        heap,
                        "super",
                        obj(
                            heap,
                            "ICMvEffect",
                            heap.array([
                                fld(heap, "id", f277(heap, "CEffectId", "VisualDefault")?)?,
                                fld(heap, "isActive", Value::Bool(true))?,
                                fld(heap, "canDelete", Value::Bool(false))?,
                                fld(
                                    heap,
                                    "attrList",
                                    Value::TypedArray {
                                        item_type: heap.string("ICMvAttr")?,
                                        items: attrs,
                                    },
                                )?,
                                fld(heap, "attrMap", Value::Map(attr_map))?,
                                fld(
                                    heap,
                                    "track",
                                    sref(
                                        heap,
                                        "CMvTrack_Live2DModel_Source",
                                        &ids.model_track_shared_id,
                                    )?,
                                )?,
                            ])?,
                        )?,
                    )?,
                    fld(
                        heap,
                        "attrXY",
                        sref(heap, "CMvAttrPt", &ids.attr_xy_shared_id)?,
                    )?,
                    fld(
                        heap,
                        "attrScaleX",
                        sref(heap, "CMvAttrF", &ids.attr_scale_x_shared_id)?,
                    )?,
                    fld(
                        heap,
                        "attrScaleY",
                        sref(heap, "CMvAttrF", &ids.attr_scale_y_shared_id)?,
                    )?,
                    fld(
                        heap,
                        "attrRotate",
                        sref(heap, "CMvAttrF", &ids.attr_rotate_shared_id)?,
                    )?,
                    fld(
                        heap,
                        "attrAnchorXY",
                        sref(heap, "CMvAttrPt", &ids.attr_anchor_shared_id)?,
                    )?,
                    fld(
                        heap,
                        "attrShear",
                        sref(heap, "CMvAttrF", &ids.attr_shear_shared_id)?,
                    )?,
                    fld(
                        heap,
                        "attrOpacity",
                        sref(heap, "CMvAttrF", &ids.attr_opacity_shared_id)?,
                    )?,
                    fld(
                        heap,
                        "attrFrameStep",
                        sref(heap, "CMvAttrI", &ids.attr_frame_step_shared_id)?,
                    )?,
                    fld(
                        heap,
                        "attrArtPathWidth",
                        sref(heap, "CMvAttrF", &ids.attr_art_path_width_shared_id)?,
                    )?,
                ])?,
            )?
        })
    })
}

pub(super) fn f034(
    heap: &impl Allocation,
    id: &str,
    class_name: &str,
    attr_ref: &str,
) -> BuildResult<(Value, Value)> {
    heap.scope(0, || {
        Ok((
            f277(heap, "CAttrId", id)?,
            sref(heap, class_name, attr_ref)?,
        ))
    })
}

pub(super) fn f694(
    heap: &impl Allocation,
    id: &str,
    attr_id: &str,
    name: &str,
    value_data: Value,
    ids: &T211,
) -> BuildResult<T216> {
    heap.scope(value_data.payload(), move || {
        shared(
            heap,
            id,
            obj(
                heap,
                "CMvAttrF",
                heap.array([
                    fld(heap, "super", f691(heap, attr_id, name, ids)?)?,
                    fld(heap, "valueData", value_data)?,
                    fld(heap, "rangeMin", Value::Double(-1.7976931348623157E308_f64))?,
                    fld(heap, "rangeMax", Value::Double(f64::MAX))?,
                    fld(heap, "isRepeat", Value::Bool(false))?,
                    fld(
                        heap,
                        "repeatMin",
                        Value::Double(-1.7976931348623157E308_f64),
                    )?,
                    fld(heap, "repeatMax", Value::Double(f64::MAX))?,
                    fld(heap, "linked_keyFormsForObject", Value::Null)?,
                ])?,
            )?,
        )
    })
}

pub(super) fn f692(
    heap: &impl Allocation,
    id: &str,
    attr_id: &str,
    name: &str,
    base_value: i32,
    range_min: i32,
    range_max: i32,
    ids: &T211,
) -> BuildResult<T216> {
    heap.scope(0, || {
        shared(
            heap,
            id,
            obj(
                heap,
                "CMvAttrI",
                heap.array([
                    fld(heap, "super", f691(heap, attr_id, name, ids)?)?,
                    fld(heap, "valueData", f288(heap, base_value, id)?)?,
                    fld(heap, "rangeMin", Value::Int(range_min))?,
                    fld(heap, "rangeMax", Value::Int(range_max))?,
                ])?,
            )?,
        )
    })
}

pub(super) fn f693(
    heap: &impl Allocation,
    id: &str,
    attr_id: &str,
    name: &str,
    x: f32,
    y: f32,
    ids: &T211,
) -> BuildResult<T216> {
    heap.scope(0, || {
        shared(
            heap,
            id,
            obj(
                heap,
                "CMvAttrPt",
                heap.array([
                    fld(heap, "super", f691(heap, attr_id, name, ids)?)?,
                    fld(heap, "valueDataXY", f739(heap, x, y, id)?)?,
                ])?,
            )?,
        )
    })
}

pub(super) fn f409(heap: &impl Allocation, curve: &T128, ids: &T211) -> BuildResult<T216> {
    heap.scope(0, || {
        Ok({
            let parameter_label = curve
                .parameter_display_name
                .as_deref()
                .unwrap_or(&curve.parameter_id);
            let attr_id = f408(heap, &curve.parameter_id)?;
            let shared_id = ids.f410(heap, &curve.parameter_id)?;

            shared(
                heap,
                &shared_id,
                obj(
                    heap,
                    "CMvAttrF",
                    heap.array([
                        fld(
                            heap,
                            "super",
                            obj(
                                heap,
                                "ICMvAttr",
                                heap.array([
                                    fld(heap, "isShyMode", Value::Bool(false))?,
                                    fld(heap, "isFreezeMode", Value::Bool(false))?,
                                    fld(heap, "id", f277(heap, "CAttrId", &attr_id)?)?,
                                    fld(
                                        heap,
                                        "name",
                                        Value::String(heap.string(parameter_label)?),
                                    )?,
                                    fld(
                                        heap,
                                        "guid",
                                        curve
                                            .parameter_guid
                                            .as_deref()
                                            .map(|uuid| {
                                                heap.scope(0, || {
                                                    guid(
                                                        heap,
                                                        "CParameterGuid",
                                                        uuid,
                                                        "keyed model parameter",
                                                    )
                                                })
                                            })
                                            .transpose()?
                                            .unwrap_or(Value::Null),
                                    )?,
                                    fld(heap, "isActive", Value::Bool(true))?,
                                    fld(
                                        heap,
                                        "adaptType",
                                        obj(
                                            heap,
                                            "AdaptType",
                                            heap.array([fld(
                                                heap,
                                                "text",
                                                Value::String(heap.string("Absolute")?),
                                            )?])?,
                                        )?,
                                    )?,
                                    fld(
                                        heap,
                                        "optionParam",
                                        Value::Map(heap.array([
                                            (
                                                Value::String(heap.string("KEY_ATTR_FADE_OUT")?),
                                                Value::Int(curve.fade_out_msec.unwrap_or(-1)),
                                            ),
                                            (
                                                Value::String(heap.string("KEY_ATTR_FADE_IN")?),
                                                Value::Int(curve.fade_in_msec.unwrap_or(-1)),
                                            ),
                                            (
                                                Value::String(heap.string("KEY_PARAM_ID")?),
                                                Value::String(heap.string(&curve.parameter_id)?),
                                            ),
                                        ])?),
                                    )?,
                                    fld(
                                        heap,
                                        "track",
                                        sref(
                                            heap,
                                            "CMvTrack_Live2DModel_Source",
                                            &ids.model_track_shared_id,
                                        )?,
                                    )?,
                                ])?,
                            )?,
                        )?,
                        fld(
                            heap,
                            "valueData",
                            f154(heap, &curve.points, "CMvAttrF", &shared_id)?,
                        )?,
                        fld(heap, "rangeMin", Value::Double(-1.7976931348623157E308_f64))?,
                        fld(heap, "rangeMax", Value::Double(f64::MAX))?,
                        fld(heap, "isRepeat", Value::Bool(false))?,
                        fld(
                            heap,
                            "repeatMin",
                            Value::Double(-1.7976931348623157E308_f64),
                        )?,
                        fld(heap, "repeatMax", Value::Double(f64::MAX))?,
                        fld(heap, "linked_keyFormsForObject", Value::Null)?,
                    ])?,
                )?,
            )?
        })
    })
}

pub(super) fn f408(heap: &impl Allocation, parameter_id: &str) -> BuildResult<String> {
    heap.scope(0, || {
        heap.format(format_args!("live2dParam_{parameter_id}"))
    })
}

pub(super) fn f416(heap: &impl Allocation, curve: &T134, ids: &T211) -> BuildResult<T216> {
    heap.scope(0, || {
        Ok({
            let attr_id = f415(heap, &curve.part_id)?;
            let shared_id = ids.f417(heap, &curve.part_id)?;
            let name = curve.part_display_name.as_deref().unwrap_or(&curve.part_id);
            shared(
                heap,
                &shared_id,
                obj(
                    heap,
                    "CMvAttrF",
                    heap.array([
                        fld(
                            heap,
                            "super",
                            obj(
                                heap,
                                "ICMvAttr",
                                heap.array([
                                    fld(heap, "isShyMode", Value::Bool(false))?,
                                    fld(heap, "isFreezeMode", Value::Bool(false))?,
                                    fld(heap, "id", f277(heap, "CAttrId", &attr_id)?)?,
                                    fld(heap, "name", Value::String(heap.string(name)?))?,
                                    fld(
                                        heap,
                                        "guid",
                                        curve
                                            .part_guid
                                            .as_deref()
                                            .map(|uuid| {
                                                heap.scope(0, || {
                                                    guid(
                                                        heap,
                                                        "CPartGuid",
                                                        uuid,
                                                        "keyed model part",
                                                    )
                                                })
                                            })
                                            .transpose()?
                                            .unwrap_or(Value::Null),
                                    )?,
                                    fld(heap, "isActive", Value::Bool(true))?,
                                    fld(
                                        heap,
                                        "adaptType",
                                        obj(
                                            heap,
                                            "AdaptType",
                                            heap.array([fld(
                                                heap,
                                                "text",
                                                Value::String(heap.string("Absolute")?),
                                            )?])?,
                                        )?,
                                    )?,
                                    fld(
                                        heap,
                                        "optionParam",
                                        Value::Map(heap.array([(
                                            Value::String(heap.string("KEY_PARTS_VISIBLE_ID")?),
                                            Value::String(heap.string(&curve.part_id)?),
                                        )])?),
                                    )?,
                                    fld(
                                        heap,
                                        "track",
                                        sref(
                                            heap,
                                            "CMvTrack_Live2DModel_Source",
                                            &ids.model_track_shared_id,
                                        )?,
                                    )?,
                                ])?,
                            )?,
                        )?,
                        fld(
                            heap,
                            "valueData",
                            f154(heap, &curve.points, "CMvAttrF", &shared_id)?,
                        )?,
                        fld(heap, "rangeMin", Value::Double(0.0))?,
                        fld(heap, "rangeMax", Value::Double(1.0))?,
                        fld(heap, "isRepeat", Value::Bool(false))?,
                        fld(heap, "repeatMin", Value::Double(0.0))?,
                        fld(heap, "repeatMax", Value::Double(1.0))?,
                        fld(heap, "linked_keyFormsForObject", Value::Null)?,
                    ])?,
                )?,
            )?
        })
    })
}

pub(super) fn f415(heap: &impl Allocation, part_id: &str) -> BuildResult<String> {
    heap.scope(0, || {
        heap.format(format_args!("live2DPartsOpacity_{part_id}"))
    })
}

pub(super) fn eye_blink_effect(
    heap: &impl Allocation,
    ids: &T211,
    parameter_ids: &[String],
) -> BuildResult<Value> {
    heap.scope(0, || {
        Ok({
            let eye_open_id = f277(heap, "CAttrId", "eyeOpen")?;
            let effect_level_id = f277(heap, "CAttrId", "effectLevel")?;
            obj(
                heap,
                "CMvEffect_EyeBlink",
                heap.array([
                    fld(
                        heap,
                        "super",
                        obj(
                            heap,
                            "ICMvEffect",
                            heap.array([
                                fld(heap, "id", f277(heap, "CEffectId", "Effects_EyeBlink")?)?,
                                fld(heap, "isActive", Value::Bool(true))?,
                                fld(heap, "canDelete", Value::Bool(true))?,
                                fld(
                                    heap,
                                    "attrList",
                                    Value::TypedArray {
                                        item_type: heap.string("ICMvAttr")?,
                                        items: heap.array([
                                            sref(heap, "CMvAttrF", &ids.attr_eye_open_shared_id)?,
                                            sref(
                                                heap,
                                                "CMvAttrF",
                                                &ids.attr_eye_effect_level_shared_id,
                                            )?,
                                        ])?,
                                    },
                                )?,
                                fld(
                                    heap,
                                    "attrMap",
                                    Value::Map(heap.array([
                                        (
                                            heap.clone_value(&eye_open_id)?,
                                            sref(heap, "CMvAttrF", &ids.attr_eye_open_shared_id)?,
                                        ),
                                        (
                                            heap.clone_value(&effect_level_id)?,
                                            sref(
                                                heap,
                                                "CMvAttrF",
                                                &ids.attr_eye_effect_level_shared_id,
                                            )?,
                                        ),
                                    ])?),
                                )?,
                                fld(
                                    heap,
                                    "track",
                                    sref(
                                        heap,
                                        "CMvTrack_Live2DModel_Source",
                                        &ids.model_track_shared_id,
                                    )?,
                                )?,
                            ])?,
                        )?,
                    )?,
                    fld(
                        heap,
                        "effectParameterAttrIds",
                        Value::List(heap.collect(parameter_ids.iter().map(|parameter_id| {
                            heap.scope(0, || f277(heap, "CAttrId", &f408(heap, parameter_id)?))
                        }))?),
                    )?,
                    fld(heap, "invert", Value::Bool(false))?,
                    fld(heap, "relative", Value::Bool(true))?,
                ])?,
            )?
        })
    })
}

pub(super) fn lip_sync_effect(
    heap: &impl Allocation,
    ids: &T211,
    parameter_ids: &[String],
) -> BuildResult<Value> {
    heap.scope(0, || {
        Ok({
            let sound_level_id = f277(heap, "CAttrId", "soundLevel")?;
            let lip_sync_scale_id = f277(heap, "CAttrId", "lipSyncScale")?;
            let lip_sync_base_id = f277(heap, "CAttrId", "lipSyncBase")?;
            let lip_sync_level_id = f277(heap, "CAttrId", "lipSyncLevel")?;
            obj(
                heap,
                "CMvEffect_LipSync",
                heap.array([
                    fld(
                        heap,
                        "super",
                        obj(
                            heap,
                            "ICMvEffect",
                            heap.array([
                                fld(heap, "id", f277(heap, "CEffectId", "Effects_LipSync")?)?,
                                fld(heap, "isActive", Value::Bool(true))?,
                                fld(heap, "canDelete", Value::Bool(true))?,
                                fld(
                                    heap,
                                    "attrList",
                                    Value::TypedArray {
                                        item_type: heap.string("ICMvAttr")?,
                                        items: heap.array([
                                            sref(
                                                heap,
                                                "CMvAttrF",
                                                &ids.attr_sound_level_shared_id,
                                            )?,
                                            sref(
                                                heap,
                                                "CMvAttrF",
                                                &ids.attr_lip_sync_scale_shared_id,
                                            )?,
                                            sref(
                                                heap,
                                                "CMvAttrF",
                                                &ids.attr_lip_sync_base_shared_id,
                                            )?,
                                            sref(
                                                heap,
                                                "CMvAttrF",
                                                &ids.attr_lip_sync_level_shared_id,
                                            )?,
                                        ])?,
                                    },
                                )?,
                                fld(
                                    heap,
                                    "attrMap",
                                    Value::Map(heap.array([
                                        (
                                            sound_level_id,
                                            sref(
                                                heap,
                                                "CMvAttrF",
                                                &ids.attr_sound_level_shared_id,
                                            )?,
                                        ),
                                        (
                                            lip_sync_scale_id,
                                            sref(
                                                heap,
                                                "CMvAttrF",
                                                &ids.attr_lip_sync_scale_shared_id,
                                            )?,
                                        ),
                                        (
                                            lip_sync_base_id,
                                            sref(
                                                heap,
                                                "CMvAttrF",
                                                &ids.attr_lip_sync_base_shared_id,
                                            )?,
                                        ),
                                        (
                                            lip_sync_level_id,
                                            sref(
                                                heap,
                                                "CMvAttrF",
                                                &ids.attr_lip_sync_level_shared_id,
                                            )?,
                                        ),
                                    ])?),
                                )?,
                                fld(
                                    heap,
                                    "track",
                                    sref(
                                        heap,
                                        "CMvTrack_Live2DModel_Source",
                                        &ids.model_track_shared_id,
                                    )?,
                                )?,
                            ])?,
                        )?,
                    )?,
                    fld(
                        heap,
                        "effectParameterAttrIds",
                        Value::List(heap.collect(parameter_ids.iter().map(|parameter_id| {
                            heap.scope(0, || f277(heap, "CAttrId", &f408(heap, parameter_id)?))
                        }))?),
                    )?,
                    fld(heap, "syncTrackGuid", Value::Null)?,
                    fld(heap, "isInvert", Value::Bool(false))?,
                    fld(heap, "isRelative", Value::Bool(true))?,
                ])?,
            )?
        })
    })
}

pub(super) fn f217(
    heap: &impl Allocation,
    id: &str,
    attr_id: &str,
    name: &str,
    value_data: Value,
    range_min: f64,
    range_max: f64,
    ids: &T211,
) -> BuildResult<T216> {
    heap.scope(value_data.payload(), move || {
        shared(
            heap,
            id,
            obj(
                heap,
                "CMvAttrF",
                heap.array([
                    fld(heap, "super", f691(heap, attr_id, name, ids)?)?,
                    fld(heap, "valueData", value_data)?,
                    fld(heap, "rangeMin", Value::Double(range_min))?,
                    fld(heap, "rangeMax", Value::Double(range_max))?,
                    fld(heap, "isRepeat", Value::Bool(false))?,
                    fld(heap, "repeatMin", Value::Double(range_min))?,
                    fld(heap, "repeatMax", Value::Double(range_max))?,
                    fld(heap, "linked_keyFormsForObject", Value::Null)?,
                ])?,
            )?,
        )
    })
}
