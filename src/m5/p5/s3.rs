use super::*;

pub(super) fn f240(
    heap: &impl Allocation,
    animation: &T049,
    ids: &T211,
    track_ids: &[T048],
) -> BuildResult<Value> {
    heap.scope(0, || {
        Ok({
            let global_entries = heap.collect(animation.tracks.iter().zip(track_ids).map(
                |(_, track_ids)| {
                    heap.scope(0, || {
                        Ok((
                            sref(heap, "CDrawableGuid", &track_ids.drawable_guid_shared_id)?,
                            sref(heap, "KeyFormsForArtMesh", &track_ids.key_forms_shared_id)?,
                        ))
                    })
                },
            ))?;
            obj(
                heap,
                "FormAnimationSet",
                heap.array([
                    fld(heap, "formMapOnGlobal", Value::Map(global_entries))?,
                    fld(heap, "formMapOnLocal", Value::Map(Vec::new()))?,
                    fld(
                        heap,
                        "trackSource",
                        sref(
                            heap,
                            "CMvTrack_Live2DModel_Source",
                            &ids.model_track_shared_id,
                        )?,
                    )?,
                ])?,
            )?
        })
    })
}

pub(super) fn f193(heap: &impl Allocation, ids: &T211) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "FormAnimationSet",
            heap.array([
                fld(heap, "formMapOnGlobal", Value::Map(Vec::new()))?,
                fld(heap, "formMapOnLocal", Value::Map(Vec::new()))?,
                fld(
                    heap,
                    "trackSource",
                    sref(
                        heap,
                        "CMvTrack_Live2DModel_Source",
                        &ids.model_track_shared_id,
                    )?,
                )?,
            ])?,
        )
    })
}

pub(super) fn f242(
    heap: &impl Allocation,
    animation: &T049,
    ids: &T211,
    track_ids: &[T048],
) -> BuildResult<Value> {
    heap.scope(0, || {
        Ok({
            let attr_refs = heap.collect(track_ids.iter().map(|track_ids| {
                heap.scope(0, || sref(heap, "CMvAttrF", &track_ids.attr_shared_id))
            }))?;
            let attr_map = heap.collect(animation.tracks.iter().zip(track_ids).map(
                |(_, track_ids)| {
                    heap.scope(0, || {
                        Ok((
                            sref(heap, "CAttrId", &track_ids.attr_id_shared_id)?,
                            sref(heap, "CMvAttrF", &track_ids.attr_shared_id)?,
                        ))
                    })
                },
            ))?;
            obj(
                heap,
                "CMvEffect_FormEdit",
                heap.array([
                    fld(
                        heap,
                        "super",
                        obj(
                            heap,
                            "ICMvEffect",
                            heap.array([
                                fld(heap, "id", f277(heap, "CEffectId", "live2DFormEdit_")?)?,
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
                    )?,
                    fld(heap, "isApplyEditResult", Value::Bool(true))?,
                    fld(heap, "isLocalFormAnimation", Value::Bool(false))?,
                    fld(heap, "isFlattenView", Value::Bool(false))?,
                    fld(heap, "partList", Value::List(Vec::new()))?,
                ])?,
            )?
        })
    })
}

pub(super) fn f241(
    heap: &impl Allocation,
    options: &T016,
    ids: &T211,
    track_ids: &[T048],
) -> BuildResult<Vec<T216>> {
    let Some(animation) = &options.form_animation else {
        return Ok(Vec::new());
    };
    heap.scope(0, || {
        let mut all = Vec::new();
        for (track, track_ids) in animation.tracks.iter().zip(track_ids) {
            let objects = heap.scope(0, || {
                let mut objects = heap.array([
                    shared(
                        heap,
                        &track_ids.attr_shared_id,
                        f244(heap, track, ids, track_ids)?,
                    )?,
                    shared(
                        heap,
                        &track_ids.drawable_guid_shared_id,
                        guid(heap, "CDrawableGuid", &track.art_mesh_guid, "")?,
                    )?,
                    shared(
                        heap,
                        &track_ids.form_guid_shared_id,
                        guid(heap, "CFormGuid", &track_ids.form_guid, "Key [  ]")?,
                    )?,
                    shared(
                        heap,
                        &track_ids.coord_type_shared_id,
                        obj(
                            heap,
                            "CoordType",
                            heap.array([fld(
                                heap,
                                "coordName",
                                Value::String(heap.string("DeformerLocal")?),
                            )?])?,
                        )?,
                    )?,
                ])?;

                let frames =
                    heap.collect(track.frames.iter().zip(&track_ids.frame_shared_ids).map(
                        |(frame, frame_shared_id)| {
                            shared(heap, frame_shared_id, f250(heap, frame, track, track_ids)?)
                        },
                    ))?;
                heap.append(&mut objects, frames)?;
                heap.push(
                    &mut objects,
                    shared(
                        heap,
                        &track_ids.attr_id_shared_id,
                        f277(heap, "CAttrId", &track_ids.attr_id)?,
                    )?,
                )?;
                heap.push(
                    &mut objects,
                    shared(
                        heap,
                        &track_ids.key_forms_shared_id,
                        f301(heap, track, track_ids)?,
                    )?,
                )?;

                Ok(objects)
            })?;
            heap.append(&mut all, objects)?;
        }
        Ok(all)
    })
}

pub(super) fn f301(heap: &impl Allocation, track: &T051, ids: &T048) -> BuildResult<Value> {
    heap.scope(0, || {
        Ok({
            let frame_refs = heap.collect(
                ids.frame_shared_ids
                    .iter()
                    .map(|id| heap.scope(0, || sref(heap, "FramePosAndForm", id))),
            )?;
            let frame_cache = heap.collect(track.frames.iter().zip(&ids.frame_shared_ids).map(
                |(frame, id)| {
                    heap.scope(0, || {
                        Ok((Value::Int(frame.frame), sref(heap, "FramePosAndForm", id)?))
                    })
                },
            ))?;
            obj(
                heap,
                "KeyFormsForArtMesh",
                heap.array([
                    fld(
                        heap,
                        "super",
                        obj(
                            heap,
                            "KeyFormsForObject",
                            heap.array([
                                fld(
                                    heap,
                                    "guid",
                                    sref(heap, "CDrawableGuid", &ids.drawable_guid_shared_id)?,
                                )?,
                                fld(
                                    heap,
                                    "nameForDebug",
                                    Value::String(heap.string(&track.name)?),
                                )?,
                                fld(heap, "framePosKeyformList", Value::ArrayList(frame_refs))?,
                                fld(heap, "cached_framePosKeyformMap", Value::Map(frame_cache))?,
                                fld(
                                    heap,
                                    "attrTimeRemapping",
                                    sref(heap, "CMvAttrF", &ids.attr_shared_id)?,
                                )?,
                                fld(heap, "parentDeformerGuid", Value::Null)?,
                                fld(heap, "parentDeformerTypeName", Value::Null)?,
                            ])?,
                        )?,
                    )?,
                    fld(heap, "indices", Value::IntArray(heap.copy(&track.indices)?))?,
                ])?,
            )?
        })
    })
}

pub(super) fn f250(
    heap: &impl Allocation,
    frame: &T050,
    track: &T051,
    ids: &T048,
) -> BuildResult<Value> {
    heap.scope(0, || {
        obj_a(
            heap,
            "FramePosAndForm",
            &[("framePos", &heap.format(format_args!("{}", frame.frame))?)],
            heap.array([
                fld(
                    heap,
                    "targetForm",
                    f022(heap, &frame.positions, frame.visual_state, ids)?,
                )?,
                fld(
                    heap,
                    "originalForm",
                    f022(
                        heap,
                        &track.original_positions,
                        track.original_visual_state,
                        ids,
                    )?,
                )?,
            ])?,
        )
    })
}

pub(super) fn f022(
    heap: &impl Allocation,
    positions: &[f32],
    visual_state: T052,
    ids: &T048,
) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "CArtMeshForm",
            heap.array([
                fld(
                    heap,
                    "super",
                    obj(
                        heap,
                        "ACDrawableForm",
                        heap.array([
                            fld(
                                heap,
                                "super",
                                obj(
                                    heap,
                                    "ACForm",
                                    heap.array([
                                        fld(
                                            heap,
                                            "guid",
                                            sref(heap, "CFormGuid", &ids.form_guid_shared_id)?,
                                        )?,
                                        fld(heap, "isAnimatedForm", Value::Bool(false))?,
                                        fld(heap, "isLocalAnimatedForm", Value::Bool(false))?,
                                        fld(heap, "_source", Value::Null)?,
                                        fld(heap, "name", Value::Null)?,
                                        fld(heap, "notes", Value::String(String::new()))?,
                                    ])?,
                                )?,
                            )?,
                            fld(heap, "drawOrder", Value::Int(visual_state.draw_order))?,
                            fld(heap, "opacity", Value::Float(visual_state.opacity))?,
                            fld(
                                heap,
                                "multiplyColor",
                                f237(
                                    heap,
                                    visual_state.multiply_color[0],
                                    visual_state.multiply_color[1],
                                    visual_state.multiply_color[2],
                                    visual_state.multiply_color[3],
                                )?,
                            )?,
                            fld(
                                heap,
                                "screenColor",
                                f237(
                                    heap,
                                    visual_state.screen_color[0],
                                    visual_state.screen_color[1],
                                    visual_state.screen_color[2],
                                    visual_state.screen_color[3],
                                )?,
                            )?,
                            fld(
                                heap,
                                "coordType",
                                sref(heap, "CoordType", &ids.coord_type_shared_id)?,
                            )?,
                        ])?,
                    )?,
                )?,
                fld(heap, "positions", Value::FloatArray(heap.copy(positions)?))?,
            ])?,
        )
    })
}

pub(super) fn f237(
    heap: &impl Allocation,
    red: f32,
    green: f32,
    blue: f32,
    alpha: f32,
) -> BuildResult<Value> {
    heap.scope(0, || {
        obj_a(
            heap,
            "CFloatColor",
            &[
                ("red", &fmt_f32(heap, red)?),
                ("green", &fmt_f32(heap, green)?),
                ("blue", &fmt_f32(heap, blue)?),
                ("alpha", &fmt_f32(heap, alpha)?),
            ],
            Vec::new(),
        )
    })
}

pub(super) fn f244(
    heap: &impl Allocation,
    track: &T051,
    scene_ids: &T211,
    ids: &T048,
) -> BuildResult<Value> {
    heap.scope(0, || {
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
                            fld(heap, "id", sref(heap, "CAttrId", &ids.attr_id_shared_id)?)?,
                            fld(heap, "name", Value::String(heap.string(&track.name)?))?,
                            fld(
                                heap,
                                "guid",
                                sref(heap, "CDrawableGuid", &ids.drawable_guid_shared_id)?,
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
                            fld(heap, "optionParam", Value::Map(Vec::new()))?,
                            fld(
                                heap,
                                "track",
                                sref(
                                    heap,
                                    "CMvTrack_Live2DModel_Source",
                                    &scene_ids.model_track_shared_id,
                                )?,
                            )?,
                        ])?,
                    )?,
                )?,
                fld(heap, "valueData", f247(heap, track, ids)?)?,
                fld(heap, "rangeMin", Value::Double(0.0))?,
                fld(heap, "rangeMax", Value::Double(f64::MAX))?,
                fld(heap, "isRepeat", Value::Bool(false))?,
                fld(heap, "repeatMin", Value::Double(-f64::MAX))?,
                fld(heap, "repeatMax", Value::Double(f64::MAX))?,
                fld(
                    heap,
                    "linked_keyFormsForObject",
                    sref(heap, "KeyFormsForArtMesh", &ids.key_forms_shared_id)?,
                )?,
            ])?,
        )
    })
}

pub(super) fn f247(heap: &impl Allocation, track: &T051, ids: &T048) -> BuildResult<Value> {
    heap.scope(0, || {
        Ok({
            let frames = heap.collect(track.frames.iter().map(|frame| Ok(frame.frame)))?;
            let first = frames.first().copied().unwrap_or(0);
            let last = frames.last().copied().unwrap_or(0);
            obj(
                heap,
                "CMutableSequence",
                heap.array([
                    fld(
                        heap,
                        "super",
                        obj(
                            heap,
                            "ACValueSequence",
                            heap.array([
                                fld(heap, "curMin", Value::Double(f64::from(first)))?,
                                fld(heap, "curMax", Value::Double(f64::from(last)))?,
                                fld(heap, "posStart", Value::Int(0))?,
                                fld(heap, "keyPts2", Value::IntArray(heap.copy(&frames)?))?,
                                fld(heap, "keyMin", Value::Int(first))?,
                                fld(heap, "keyMax", Value::Int(last))?,
                                fld(heap, "lastValue", Value::Double(f64::NAN))?,
                                fld(heap, "lastPos", Value::Int(-1))?,
                                fld(heap, "attr", sref(heap, "CMvAttrF", &ids.attr_shared_id)?)?,
                                fld(heap, "baseValue", Value::Double(f64::from(first)))?,
                            ])?,
                        )?,
                    )?,
                    fld(
                        heap,
                        "points",
                        Value::TypedArray {
                            item_type: heap.string("CBezierPt")?,
                            items: heap.collect(frames.iter().enumerate().map(
                                |(index, &frame)| {
                                    heap.scope(0, || f246(heap, &frames, index, frame))
                                },
                            ))?,
                        },
                    )?,
                    fld(
                        heap,
                        "curveTypes",
                        Value::List(
                            heap.collect(
                                frames
                                    .iter()
                                    .map(|_| heap.scope(0, || f201(heap, "CCurveType", "LINEAR"))),
                            )?,
                        ),
                    )?,
                ])?,
            )?
        })
    })
}

pub(super) fn f246(
    heap: &impl Allocation,
    frames: &[i32],
    index: usize,
    frame: i32,
) -> BuildResult<Value> {
    heap.scope(0, || {
        Ok({
            let prev_pos = frames
                .get(index.wrapping_sub(1))
                .map(|previous| frame as f32 - (frame - previous) as f32 / 3.0)
                .unwrap_or(frame as f32);
            let next_pos = frames
                .get(index + 1)
                .map(|next| frame as f32 + (next - frame) as f32 / 3.0)
                .unwrap_or(frame as f32);
            obj(
                heap,
                "CBezierPt",
                heap.array([
                    fld(
                        heap,
                        "anchor",
                        obj(
                            heap,
                            "CSeqPt",
                            heap.array([
                                fld(heap, "isCorner", Value::Bool(false))?,
                                fld(heap, "pos", Value::Int(frame))?,
                                fld(heap, "doubleValue", Value::Double(f64::from(frame)))?,
                            ])?,
                        )?,
                    )?,
                    fld(heap, "next", f245(heap, next_pos, frame)?)?,
                    fld(heap, "prev", f245(heap, prev_pos, frame)?)?,
                ])?,
            )?
        })
    })
}

pub(super) fn f245(heap: &impl Allocation, pos: f32, value: i32) -> BuildResult<Value> {
    heap.scope(0, || {
        obj(
            heap,
            "CBezierCtrlPt",
            heap.array([
                fld(heap, "posF", Value::Float(pos))?,
                fld(heap, "pos", Value::Int(0))?,
                fld(heap, "doubleValue", Value::Double(f64::from(value)))?,
                fld(heap, "isPosOptimized", Value::Bool(false))?,
            ])?,
        )
    })
}
